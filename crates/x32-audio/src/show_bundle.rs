use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use x32_core::{ShowAudioManifest, ShowAudioStemEntry, ShowFile};
use x32_dsp::SAMPLE_RATE;

use crate::decoder::{load_audio_file, resample_linear, AudioStem};
use crate::recorder::UsbRecorder;
use crate::transport::MultitrackTransport;

const ZIP_LOCAL_SIG: u32 = 0x0403_4b50;
const ZIP_CENTRAL_SIG: u32 = 0x0201_4b50;
const ZIP_EOCD_SIG: u32 = 0x0605_4b50;
const ZIP_UTF8_FLAG: u16 = 0x0800;
const ZIP_METHOD_STORE: u16 = 0;
const ZIP_VERSION_20: u16 = 20;
const MAX_EOCD_SEARCH: u64 = 65_557; // 22-byte EOCD + 65535 max comment

const SHOW_JSON_ARCHIVE_PATH: &str = "show.json";
const USB_PLAYBACK_ARCHIVE_PATH: &str = "audio/usb_playback.wav";

/// Summary returned after saving a show file or `.x32show` bundle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SaveShowSummary {
    pub embedded_stems: usize,
    pub embedded_usb_track: bool,
    pub is_bundle: bool,
}

/// Result returned after loading a show file or `.x32show` bundle.
#[derive(Debug, Clone)]
pub struct LoadedShow {
    pub show: ShowFile,
    pub loaded_stems: usize,
    pub loaded_usb_track: bool,
    pub is_bundle: bool,
}

/// Computes IEEE 802.3 CRC-32 checksum without external dependencies.
fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFF_u32;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            if (crc & 1) != 0 {
                crc = (crc >> 1) ^ 0xEDB8_8320;
            } else {
                crc >>= 1;
            }
        }
    }
    !crc
}

struct ZipWrittenEntry {
    name: String,
    crc: u32,
    size: u32,
    local_header_offset: u32,
}

/// Minimal pure-Rust ZIP writer using STORE (method 0) for fast, lossless bundling.
struct ZipStoreWriter<W: Write> {
    writer: W,
    offset: u64,
    entries: Vec<ZipWrittenEntry>,
}

impl<W: Write> ZipStoreWriter<W> {
    fn new(writer: W) -> Self {
        Self {
            writer,
            offset: 0,
            entries: Vec::new(),
        }
    }

    fn write_entry(&mut self, name: &str, data: &[u8]) -> Result<(), String> {
        let name_bytes = name.as_bytes();
        if name_bytes.len() > u16::MAX as usize {
            return Err(format!("Archiv-Pfad zu lang: {name}"));
        }
        let local_offset = u32::try_from(self.offset)
            .map_err(|_| "Show-Archiv überschreitet das 4-GB-ZIP-Limit".to_string())?;
        let data_len = u32::try_from(data.len())
            .map_err(|_| format!("Eintrag zu groß für ZIP-Archiv: {name}"))?;
        let next_offset = self
            .offset
            .checked_add(30)
            .and_then(|v| v.checked_add(name_bytes.len() as u64))
            .and_then(|v| v.checked_add(data.len() as u64))
            .ok_or_else(|| "Show-Archiv überschreitet das 4-GB-ZIP-Limit".to_string())?;
        if next_offset > u32::MAX as u64 {
            return Err("Show-Archiv überschreitet das 4-GB-ZIP-Limit".to_string());
        }

        let crc = crc32(data);
        let name_len = name_bytes.len() as u16;

        let map_io = |e: std::io::Error| format!("ZIP-Schreibfehler: {e}");
        self.writer.write_all(&ZIP_LOCAL_SIG.to_le_bytes()).map_err(map_io)?;
        self.writer.write_all(&ZIP_VERSION_20.to_le_bytes()).map_err(map_io)?;
        self.writer.write_all(&ZIP_UTF8_FLAG.to_le_bytes()).map_err(map_io)?;
        self.writer.write_all(&ZIP_METHOD_STORE.to_le_bytes()).map_err(map_io)?;
        self.writer.write_all(&0_u16.to_le_bytes()).map_err(map_io)?; // mod time
        self.writer.write_all(&0_u16.to_le_bytes()).map_err(map_io)?; // mod date
        self.writer.write_all(&crc.to_le_bytes()).map_err(map_io)?;
        self.writer.write_all(&data_len.to_le_bytes()).map_err(map_io)?; // compressed
        self.writer.write_all(&data_len.to_le_bytes()).map_err(map_io)?; // uncompressed
        self.writer.write_all(&name_len.to_le_bytes()).map_err(map_io)?;
        self.writer.write_all(&0_u16.to_le_bytes()).map_err(map_io)?; // extra len
        self.writer.write_all(name_bytes).map_err(map_io)?;
        self.writer.write_all(data).map_err(map_io)?;

        self.offset = next_offset;
        self.entries.push(ZipWrittenEntry {
            name: name.to_string(),
            crc,
            size: data_len,
            local_header_offset: local_offset,
        });
        Ok(())
    }

    fn finish(mut self) -> Result<W, String> {
        let cd_offset = u32::try_from(self.offset)
            .map_err(|_| "Show-Archiv überschreitet das 4-GB-ZIP-Limit".to_string())?;
        let entry_count = u16::try_from(self.entries.len())
            .map_err(|_| "Zu viele Dateien im Show-Archiv".to_string())?;

        let map_io = |e: std::io::Error| format!("ZIP-Schreibfehler: {e}");
        let mut cd_size_u64 = 0_u64;

        for entry in &self.entries {
            let name_bytes = entry.name.as_bytes();
            let name_len = name_bytes.len() as u16;
            self.writer.write_all(&ZIP_CENTRAL_SIG.to_le_bytes()).map_err(map_io)?;
            self.writer.write_all(&ZIP_VERSION_20.to_le_bytes()).map_err(map_io)?; // made by
            self.writer.write_all(&ZIP_VERSION_20.to_le_bytes()).map_err(map_io)?; // needed
            self.writer.write_all(&ZIP_UTF8_FLAG.to_le_bytes()).map_err(map_io)?;
            self.writer.write_all(&ZIP_METHOD_STORE.to_le_bytes()).map_err(map_io)?;
            self.writer.write_all(&0_u16.to_le_bytes()).map_err(map_io)?; // mod time
            self.writer.write_all(&0_u16.to_le_bytes()).map_err(map_io)?; // mod date
            self.writer.write_all(&entry.crc.to_le_bytes()).map_err(map_io)?;
            self.writer.write_all(&entry.size.to_le_bytes()).map_err(map_io)?;
            self.writer.write_all(&entry.size.to_le_bytes()).map_err(map_io)?;
            self.writer.write_all(&name_len.to_le_bytes()).map_err(map_io)?;
            self.writer.write_all(&0_u16.to_le_bytes()).map_err(map_io)?; // extra len
            self.writer.write_all(&0_u16.to_le_bytes()).map_err(map_io)?; // comment len
            self.writer.write_all(&0_u16.to_le_bytes()).map_err(map_io)?; // disk start
            self.writer.write_all(&0_u16.to_le_bytes()).map_err(map_io)?; // internal attrs
            self.writer.write_all(&0_u32.to_le_bytes()).map_err(map_io)?; // external attrs
            self.writer.write_all(&entry.local_header_offset.to_le_bytes()).map_err(map_io)?;
            self.writer.write_all(name_bytes).map_err(map_io)?;
            cd_size_u64 += 46 + name_bytes.len() as u64;
        }

        let cd_size = u32::try_from(cd_size_u64)
            .map_err(|_| "Show-Archiv überschreitet das 4-GB-ZIP-Limit".to_string())?;
        if self.offset + cd_size_u64 + 22 > u32::MAX as u64 {
            return Err("Show-Archiv überschreitet das 4-GB-ZIP-Limit".to_string());
        }

        self.writer.write_all(&ZIP_EOCD_SIG.to_le_bytes()).map_err(map_io)?;
        self.writer.write_all(&0_u16.to_le_bytes()).map_err(map_io)?; // disk num
        self.writer.write_all(&0_u16.to_le_bytes()).map_err(map_io)?; // cd disk
        self.writer.write_all(&entry_count.to_le_bytes()).map_err(map_io)?;
        self.writer.write_all(&entry_count.to_le_bytes()).map_err(map_io)?;
        self.writer.write_all(&cd_size.to_le_bytes()).map_err(map_io)?;
        self.writer.write_all(&cd_offset.to_le_bytes()).map_err(map_io)?;
        self.writer.write_all(&0_u16.to_le_bytes()).map_err(map_io)?; // comment len
        self.writer.flush().map_err(map_io)?;
        Ok(self.writer)
    }
}

struct ZipEntryMeta {
    crc: u32,
    size: u32,
    method: u16,
    local_header_offset: u64,
}

/// Minimal pure-Rust ZIP reader supporting STORE entries.
struct ZipStoreReader<R: Read + Seek> {
    reader: R,
    entries: HashMap<String, ZipEntryMeta>,
}

fn read_u16_le(buf: &[u8], off: usize) -> Result<u16, String> {
    let slice = buf
        .get(off..off + 2)
        .ok_or_else(|| "Ungültiges ZIP-Archiv (abgeschnitten)".to_string())?;
    Ok(u16::from_le_bytes([slice[0], slice[1]]))
}

fn read_u32_le(buf: &[u8], off: usize) -> Result<u32, String> {
    let slice = buf
        .get(off..off + 4)
        .ok_or_else(|| "Ungültiges ZIP-Archiv (abgeschnitten)".to_string())?;
    Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

impl<R: Read + Seek> ZipStoreReader<R> {
    fn open(mut reader: R) -> Result<Self, String> {
        let map_io = |e: std::io::Error| format!("ZIP-Lesefehler: {e}");
        let file_len = reader.seek(SeekFrom::End(0)).map_err(map_io)?;
        if file_len < 22 {
            return Err("Datei ist kein gültiges .x32show-Archiv (zu klein)".to_string());
        }

        let search_len = file_len.min(MAX_EOCD_SEARCH);
        let search_start = file_len - search_len;
        reader.seek(SeekFrom::Start(search_start)).map_err(map_io)?;
        let mut tail = vec![0_u8; search_len as usize];
        reader.read_exact(&mut tail).map_err(map_io)?;

        let mut eocd_pos = None;
        for i in (0..=tail.len() - 22).rev() {
            if read_u32_le(&tail, i)? == ZIP_EOCD_SIG {
                let comment_len = read_u16_le(&tail, i + 20)? as usize;
                if i + 22 + comment_len == tail.len() {
                    eocd_pos = Some(i);
                    break;
                }
            }
        }
        let eocd = eocd_pos.ok_or_else(|| "ZIP-Inhaltsverzeichnis (EOCD) nicht gefunden".to_string())?;
        let total_entries = read_u16_le(&tail, eocd + 10)? as usize;
        let cd_size = read_u32_le(&tail, eocd + 12)? as usize;
        let cd_offset = read_u32_le(&tail, eocd + 16)? as u64;

        if cd_offset + cd_size as u64 > file_len {
            return Err("ZIP-Inhaltsverzeichnis liegt außerhalb der Datei".to_string());
        }

        reader.seek(SeekFrom::Start(cd_offset)).map_err(map_io)?;
        let mut cd_buf = vec![0_u8; cd_size];
        reader.read_exact(&mut cd_buf).map_err(map_io)?;

        let mut entries = HashMap::with_capacity(total_entries);
        let mut pos = 0_usize;
        for _ in 0..total_entries {
            if pos + 46 > cd_buf.len() || read_u32_le(&cd_buf, pos)? != ZIP_CENTRAL_SIG {
                return Err("Beschädigter Eintrag im ZIP-Inhaltsverzeichnis".to_string());
            }
            let method = read_u16_le(&cd_buf, pos + 10)?;
            let crc = read_u32_le(&cd_buf, pos + 16)?;
            let comp_size = read_u32_le(&cd_buf, pos + 20)?;
            let uncomp_size = read_u32_le(&cd_buf, pos + 24)?;
            let name_len = read_u16_le(&cd_buf, pos + 28)? as usize;
            let extra_len = read_u16_le(&cd_buf, pos + 30)? as usize;
            let comment_len = read_u16_le(&cd_buf, pos + 32)? as usize;
            let local_header_offset = read_u32_le(&cd_buf, pos + 42)? as u64;

            let name_end = pos + 46 + name_len;
            let entry_end = name_end + extra_len + comment_len;
            if entry_end > cd_buf.len() {
                return Err("ZIP-Eintrag abgeschnitten".to_string());
            }
            if comp_size != uncomp_size && method == ZIP_METHOD_STORE {
                return Err("Inkonsistente Dateigröße im ZIP-Archiv".to_string());
            }
            let name = std::str::from_utf8(&cd_buf[pos + 46..name_end])
                .map_err(|_| "Ungültiger UTF-8-Dateiname im ZIP-Archiv".to_string())?
                .to_string();
            entries.insert(
                name,
                ZipEntryMeta {
                    crc,
                    size: uncomp_size,
                    method,
                    local_header_offset,
                },
            );
            pos = entry_end;
        }

        Ok(Self { reader, entries })
    }

    fn read_entry(&mut self, name: &str) -> Result<Vec<u8>, String> {
        let meta = self
            .entries
            .get(name)
            .ok_or_else(|| format!("Datei fehlt im .x32show-Archiv: {name}"))?;
        if meta.method != ZIP_METHOD_STORE {
            return Err(format!(
                "Nicht unterstützte ZIP-Kompression ({}) für {name}",
                meta.method
            ));
        }

        let map_io = |e: std::io::Error| format!("ZIP-Lesefehler ({name}): {e}");
        self.reader
            .seek(SeekFrom::Start(meta.local_header_offset))
            .map_err(map_io)?;
        let mut lfh = [0_u8; 30];
        self.reader.read_exact(&mut lfh).map_err(map_io)?;
        if read_u32_le(&lfh, 0)? != ZIP_LOCAL_SIG {
            return Err(format!("Ungültiger Local Header für {name}"));
        }
        let name_len = read_u16_le(&lfh, 26)? as u64;
        let extra_len = read_u16_le(&lfh, 28)? as u64;
        self.reader
            .seek(SeekFrom::Current((name_len + extra_len) as i64))
            .map_err(map_io)?;

        let mut data = vec![0_u8; meta.size as usize];
        self.reader.read_exact(&mut data).map_err(map_io)?;
        let actual_crc = crc32(&data);
        if actual_crc != meta.crc {
            return Err(format!("CRC-32-Prüfsummenfehler bei {name}"));
        }
        Ok(data)
    }
}

/// Encodes mono `f32` audio samples as a standard 16-bit PCM RIFF/WAVE buffer.
pub fn encode_wav_pcm16_mono(samples: &[f32], sample_rate: u32) -> Vec<u8> {
    let num_frames = samples.len();
    let channels = 1_u16;
    let bits_per_sample = 16_u16;
    let block_align = channels * (bits_per_sample / 8);
    let byte_rate = sample_rate * block_align as u32;
    let data_bytes = (num_frames * block_align as usize) as u32;

    let mut out = Vec::with_capacity(44 + data_bytes as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16_u32.to_le_bytes());
    out.extend_from_slice(&1_u16.to_le_bytes()); // PCM
    out.extend_from_slice(&channels.to_le_bytes());
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&byte_rate.to_le_bytes());
    out.extend_from_slice(&block_align.to_le_bytes());
    out.extend_from_slice(&bits_per_sample.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_bytes.to_le_bytes());

    for &s in samples {
        let pcm = (s.clamp(-1.0, 1.0) * 32767.0) as i16;
        out.extend_from_slice(&pcm.to_le_bytes());
    }
    out
}

/// Encodes stereo `f32` audio samples as a standard 16-bit PCM RIFF/WAVE buffer.
pub fn encode_wav_pcm16_stereo(left: &[f32], right: &[f32], sample_rate: u32) -> Vec<u8> {
    let num_frames = left.len().min(right.len());
    let channels = 2_u16;
    let bits_per_sample = 16_u16;
    let block_align = channels * (bits_per_sample / 8);
    let byte_rate = sample_rate * block_align as u32;
    let data_bytes = (num_frames * block_align as usize) as u32;

    let mut out = Vec::with_capacity(44 + data_bytes as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16_u32.to_le_bytes());
    out.extend_from_slice(&1_u16.to_le_bytes()); // PCM
    out.extend_from_slice(&channels.to_le_bytes());
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&byte_rate.to_le_bytes());
    out.extend_from_slice(&block_align.to_le_bytes());
    out.extend_from_slice(&bits_per_sample.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_bytes.to_le_bytes());

    for i in 0..num_frames {
        let sl = (left[i].clamp(-1.0, 1.0) * 32767.0) as i16;
        let sr = (right[i].clamp(-1.0, 1.0) * 32767.0) as i16;
        out.extend_from_slice(&sl.to_le_bytes());
        out.extend_from_slice(&sr.to_le_bytes());
    }
    out
}

/// Decodes a RIFF/WAVE buffer (16-bit PCM or 32-bit float, mono or stereo) and resamples to 48 kHz.
pub fn decode_wav_pcm(bytes: &[u8]) -> Result<(Vec<f32>, Option<Vec<f32>>, u32), String> {
    if bytes.len() < 12 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err("Ungültiges WAV-Format im Show-Archiv".to_string());
    }

    let mut pos = 12_usize;
    let mut audio_format = 0_u16;
    let mut channels = 0_u16;
    let mut sample_rate = 0_u32;
    let mut bits_per_sample = 0_u16;
    let mut data_slice: Option<&[u8]> = None;

    while pos + 8 <= bytes.len() {
        let chunk_id = &bytes[pos..pos + 4];
        let chunk_size = read_u32_le(bytes, pos + 4)? as usize;
        let chunk_start = pos + 8;
        let chunk_end = chunk_start.saturating_add(chunk_size).min(bytes.len());

        if chunk_id == b"fmt " {
            if chunk_end - chunk_start < 16 {
                return Err("Ungültiger WAV fmt-Chunk".to_string());
            }
            let fmt = &bytes[chunk_start..chunk_end];
            audio_format = read_u16_le(fmt, 0)?;
            channels = read_u16_le(fmt, 2)?;
            sample_rate = read_u32_le(fmt, 4)?;
            bits_per_sample = read_u16_le(fmt, 14)?;
        } else if chunk_id == b"data" {
            data_slice = Some(&bytes[chunk_start..chunk_end]);
        }

        // RIFF chunks are word-aligned (padded to an even byte boundary)
        pos = chunk_start + chunk_size + (chunk_size & 1);
    }

    let data = data_slice.ok_or_else(|| "WAV-Datei enthält keinen data-Chunk".to_string())?;
    if channels == 0 || channels > 2 {
        return Err(format!("Nicht unterstützte WAV-Kanalzahl: {channels}"));
    }
    if sample_rate == 0 {
        return Err("Ungültige WAV-Samplerate: 0".to_string());
    }

    let sample_bytes = match (audio_format, bits_per_sample) {
        (1, 16) => 2_usize,
        (3, 32) => 4_usize,
        _ => {
            return Err(format!(
                "Nicht unterstütztes WAV-Format (format={audio_format}, bits={bits_per_sample})"
            ));
        }
    };
    let frame_bytes = sample_bytes * channels as usize;
    let num_frames = data.len() / frame_bytes;

    let read_sample = |off: usize| -> f32 {
        if audio_format == 1 {
            let v = i16::from_le_bytes([data[off], data[off + 1]]);
            v as f32 / 32768.0
        } else {
            f32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]])
        }
    };

    let mut left = Vec::with_capacity(num_frames);
    let mut right = if channels == 2 {
        Some(Vec::with_capacity(num_frames))
    } else {
        None
    };

    for i in 0..num_frames {
        let base = i * frame_bytes;
        left.push(read_sample(base));
        if let Some(ref mut r) = right {
            r.push(read_sample(base + sample_bytes));
        }
    }

    let target_sr = SAMPLE_RATE as u32;
    let left_rs = resample_linear(&left, sample_rate, target_sr);
    let right_rs = right.map(|r| resample_linear(&r, sample_rate, target_sr));
    Ok((left_rs, right_rs, sample_rate))
}

fn sanitize_stem_filename(name: &str) -> String {
    let mut out = String::new();
    for ch in name.chars() {
        if out.len() >= 40 {
            break;
        }
        if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' {
            out.push(ch);
        } else if ch.is_whitespace() && !out.ends_with('_') && !out.is_empty() {
            out.push('_');
        }
    }
    let trimmed = out.trim_matches('_');
    if trimmed.is_empty() {
        "stem".to_string()
    } else {
        trimmed.to_string()
    }
}

/// Saves a show as either a self-contained `.x32show` ZIP bundle (default, includes all audio)
/// or a plain `.json` file (when `path` ends in `.json`, metadata only).
pub fn save_show_file(
    path: &Path,
    show: &mut ShowFile,
    transport: &MultitrackTransport,
    usb_recorder: &UsbRecorder,
) -> Result<SaveShowSummary, String> {
    let stem_snapshot = transport.snapshot_stems();
    let (loop_start_secs, loop_end_secs) = transport.loop_range_seconds();
    let usb_track = usb_recorder.snapshot_playback();

    let mut manifest = ShowAudioManifest {
        stems: Vec::new(),
        loop_enabled: transport.is_loop(),
        loop_start_secs,
        loop_end_secs,
        usb_playback_archive_path: None,
        usb_playback_name: None,
    };

    for (slot, maybe_stem) in stem_snapshot.iter().enumerate() {
        if let Some(stem) = maybe_stem {
            let safe = sanitize_stem_filename(&stem.name);
            let archive_path = format!("audio/stem_{:02}_{safe}.wav", slot + 1);
            manifest.stems.push(ShowAudioStemEntry {
                slot,
                name: stem.name.clone(),
                archive_path,
                original_path: stem.path.as_ref().map(|p| p.to_string_lossy().into_owned()),
                original_sample_rate: stem.original_sample_rate,
                original_channels: stem.original_channels,
            });
        }
    }

    if let Some((ref track_name, _, _)) = usb_track {
        manifest.usb_playback_archive_path = Some(USB_PLAYBACK_ARCHIVE_PATH.to_string());
        manifest.usb_playback_name = Some(track_name.clone());
    }

    show.audio = manifest;

    let is_plain_json = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("json"))
        .unwrap_or(false);

    if is_plain_json {
        let json = show.to_json_pretty().map_err(|e| format!("JSON-Fehler: {e}"))?;
        std::fs::write(path, json).map_err(|e| format!("Speichern fehlgeschlagen: {e}"))?;
        return Ok(SaveShowSummary {
            embedded_stems: 0,
            embedded_usb_track: false,
            is_bundle: false,
        });
    }

    let file = File::create(path).map_err(|e| format!("Datei konnte nicht erstellt werden: {e}"))?;
    let mut zip = ZipStoreWriter::new(BufWriter::new(file));

    let json = show.to_json_pretty().map_err(|e| format!("JSON-Fehler: {e}"))?;
    zip.write_entry(SHOW_JSON_ARCHIVE_PATH, json.as_bytes())?;

    let target_sr = SAMPLE_RATE as u32;
    let mut embedded_stems = 0_usize;
    for entry in &show.audio.stems {
        if let Some(stem) = stem_snapshot.get(entry.slot).and_then(|s| s.as_ref()) {
            let wav = encode_wav_pcm16_mono(&stem.samples, target_sr);
            zip.write_entry(&entry.archive_path, &wav)?;
            embedded_stems += 1;
        }
    }

    let mut embedded_usb_track = false;
    if let Some((_, left, right)) = usb_track {
        let wav = encode_wav_pcm16_stereo(&left, &right, target_sr);
        zip.write_entry(USB_PLAYBACK_ARCHIVE_PATH, &wav)?;
        embedded_usb_track = true;
    }

    zip.finish()?;

    Ok(SaveShowSummary {
        embedded_stems,
        embedded_usb_track,
        is_bundle: true,
    })
}

/// Loads either a self-contained `.x32show` ZIP bundle or a legacy plain `.json` show file.
pub fn load_show_file(
    path: &Path,
    transport: &MultitrackTransport,
    usb_recorder: &UsbRecorder,
) -> Result<LoadedShow, String> {
    let mut magic = [0_u8; 4];
    let is_zip = {
        let mut f = File::open(path).map_err(|e| format!("Datei konnte nicht geöffnet werden: {e}"))?;
        let n = f
            .read(&mut magic)
            .map_err(|e| format!("Lesefehler: {e}"))?;
        n == 4 && magic == ZIP_LOCAL_SIG.to_le_bytes()
    };

    if is_zip {
        let file = File::open(path).map_err(|e| format!("Datei konnte nicht geöffnet werden: {e}"))?;
        let mut zip = ZipStoreReader::open(BufReader::new(file))?;

        let json_bytes = zip.read_entry(SHOW_JSON_ARCHIVE_PATH)?;
        let json_str = std::str::from_utf8(&json_bytes)
            .map_err(|_| "show.json im Archiv ist kein gültiges UTF-8".to_string())?;
        let show = ShowFile::from_json(json_str).map_err(|e| format!("JSON-Fehler: {e}"))?;

        transport.stop();
        usb_recorder.stop_playback();
        transport.clear_all();

        let mut loaded_stems = 0_usize;
        for entry in &show.audio.stems {
            if entry.slot >= 32 {
                continue;
            }
            let wav_bytes = zip.read_entry(&entry.archive_path)?;
            let (samples, _, _) = decode_wav_pcm(&wav_bytes)?;
            let stem = AudioStem {
                name: entry.name.clone(),
                path: entry.original_path.as_ref().map(PathBuf::from),
                samples,
                original_sample_rate: entry.original_sample_rate,
                original_channels: entry.original_channels,
            };
            transport.set_stem(entry.slot, stem);
            loaded_stems += 1;
        }

        transport.set_loop(show.audio.loop_enabled);
        transport.set_test_signal(false);
        if show.audio.loop_end_secs > show.audio.loop_start_secs {
            transport.set_loop_range_seconds(show.audio.loop_start_secs, show.audio.loop_end_secs);
        } else {
            transport.reset_loop_range();
        }
        transport.seek_seconds(0.0);

        let mut loaded_usb_track = false;
        if let Some(ref usb_path) = show.audio.usb_playback_archive_path {
            let wav_bytes = zip.read_entry(usb_path)?;
            let (left, right_opt, _) = decode_wav_pcm(&wav_bytes)?;
            let right = right_opt.unwrap_or_else(|| left.clone());
            let name = show
                .audio
                .usb_playback_name
                .clone()
                .unwrap_or_else(|| "USB Track.wav".to_string());
            usb_recorder.set_playback_samples(name, left, right);
            loaded_usb_track = true;
        }

        return Ok(LoadedShow {
            show,
            loaded_stems,
            loaded_usb_track,
            is_bundle: true,
        });
    }

    // Legacy / metadata-only plain JSON path
    let txt = std::fs::read_to_string(path).map_err(|e| format!("Lesefehler: {e}"))?;
    let show = ShowFile::from_json(&txt).map_err(|e| format!("JSON-Fehler: {e}"))?;

    let mut loaded_stems = 0_usize;
    if !show.audio.stems.is_empty() {
        let has_existing_file = show.audio.stems.iter().any(|e| {
            e.original_path
                .as_ref()
                .map(|p| Path::new(p).exists())
                .unwrap_or(false)
        });
        if has_existing_file {
            transport.stop();
            transport.clear_all();
            for entry in &show.audio.stems {
                if entry.slot >= 32 {
                    continue;
                }
                if let Some(ref orig) = entry.original_path {
                    let orig_path = Path::new(orig);
                    if orig_path.exists() {
                        if let Ok(mut decoded) = load_audio_file(orig_path, false) {
                            if let Some(mut stem) = decoded.drain(..).next() {
                                stem.name = entry.name.clone();
                                transport.set_stem(entry.slot, stem);
                                loaded_stems += 1;
                            }
                        }
                    }
                }
            }
            transport.set_loop(show.audio.loop_enabled);
            if show.audio.loop_end_secs > show.audio.loop_start_secs {
                transport
                    .set_loop_range_seconds(show.audio.loop_start_secs, show.audio.loop_end_secs);
            } else {
                transport.reset_loop_range();
            }
            transport.seek_seconds(0.0);
        }
    }

    Ok(LoadedShow {
        show,
        loaded_stems,
        loaded_usb_track: false,
        is_bundle: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::demo_band::generate_demo_band;
    use x32_core::{ConsoleState, PatchbayState, Scene};

    #[test]
    fn show_bundle_roundtrip_with_stems_and_usb_track() {
        let bundle_path = std::env::temp_dir().join("x32_emu_test_bundle.x32show");
        let _ = std::fs::remove_file(&bundle_path);

        let transport = MultitrackTransport::new();
        let recorder = UsbRecorder::new();

        let demo = generate_demo_band();
        let test_slots = [(0, &demo[0]), (5, &demo[1]), (11, &demo[2])];
        for (slot, spec) in test_slots {
            transport.set_stem(slot, spec.stem.clone());
        }
        transport.set_loop(true);
        transport.set_loop_range_seconds(2.5, 9.0);

        let usb_len = 4800;
        let usb_l: Vec<f32> = (0..usb_len)
            .map(|i| (i as f32 * 0.05).sin() * 0.4)
            .collect();
        let usb_r: Vec<f32> = (0..usb_len)
            .map(|i| (i as f32 * 0.09).cos() * 0.35)
            .collect();
        recorder.set_playback_samples("Intro.wav".to_string(), usb_l.clone(), usb_r.clone());

        let mut console = ConsoleState::default();
        console.channels[0].scribble.name = "KICK TEST".to_string();
        console.channels[0].fader = 0.62;
        let patchbay = PatchbayState::default();
        let mut show = ShowFile::new("Bundle Test", console.clone(), patchbay);
        show.scenes.push(Scene {
            name: "Verse".to_string(),
            notes: "Test scene".to_string(),
            skip: false,
            state: Box::new(console),
        });

        let summary = save_show_file(&bundle_path, &mut show, &transport, &recorder)
            .expect("bundle save should succeed");
        assert!(summary.is_bundle);
        assert_eq!(summary.embedded_stems, 3);
        assert!(summary.embedded_usb_track);

        // Clear live state before reload
        transport.clear_all();
        recorder.set_playback_samples("(leer)".to_string(), Vec::new(), Vec::new());

        let loaded = load_show_file(&bundle_path, &transport, &recorder)
            .expect("bundle load should succeed");
        let _ = std::fs::remove_file(&bundle_path);

        assert!(loaded.is_bundle);
        assert_eq!(loaded.loaded_stems, 3);
        assert!(loaded.loaded_usb_track);
        assert_eq!(loaded.show.current_state.channels[0].scribble.name, "KICK TEST");
        assert!((loaded.show.current_state.channels[0].fader - 0.62).abs() < 1e-6);
        assert_eq!(loaded.show.scenes.len(), 1);
        assert_eq!(loaded.show.scenes[0].name, "Verse");

        let reloaded_stems = transport.snapshot_stems();
        for (slot, spec) in test_slots {
            let s = reloaded_stems[slot]
                .as_ref()
                .expect("stem should be restored in exact slot");
            assert_eq!(s.name, spec.stem.name);
            assert_eq!(s.samples.len(), spec.stem.samples.len());
            let max_diff = s
                .samples
                .iter()
                .zip(spec.stem.samples.iter())
                .map(|(a, b)| (a - b).abs())
                .fold(0.0_f32, f32::max);
            assert!(
                max_diff < 1e-3,
                "slot {slot} PCM16 max diff too high: {max_diff}"
            );
        }

        let (ls, le) = transport.loop_range_seconds();
        assert!((ls - 2.5).abs() < 0.01, "loop start mismatch: {ls}");
        assert!((le - 9.0).abs() < 0.01, "loop end mismatch: {le}");
        assert!(transport.is_loop());

        let (usb_name, rl, rr) = recorder
            .snapshot_playback()
            .expect("usb playback track should be restored");
        assert_eq!(usb_name, "Intro.wav");
        assert_eq!(rl.len(), usb_len);
        assert_eq!(rr.len(), usb_len);
        let max_l = rl
            .iter()
            .zip(usb_l.iter())
            .map(|(a, b)| (a - b).abs())
            .fold(0.0_f32, f32::max);
        let max_r = rr
            .iter()
            .zip(usb_r.iter())
            .map(|(a, b)| (a - b).abs())
            .fold(0.0_f32, f32::max);
        assert!(max_l < 1e-3 && max_r < 1e-3);
    }

    #[test]
    fn legacy_json_show_loads_without_wiping_stems() {
        let json_path = std::env::temp_dir().join("x32_emu_test_legacy.json");
        let _ = std::fs::remove_file(&json_path);

        let transport = MultitrackTransport::new();
        let recorder = UsbRecorder::new();

        transport.set_stem(
            0,
            AudioStem {
                name: "Existing Kick".to_string(),
                path: None,
                samples: vec![0.1, 0.2, 0.3],
                original_sample_rate: 48_000,
                original_channels: 1,
            },
        );

        let mut legacy = ShowFile::new("Legacy", ConsoleState::default(), PatchbayState::default());
        legacy.audio = ShowAudioManifest::default();
        let raw_json = legacy.to_json_pretty().unwrap();
        // Strip the `"audio"` field to simulate an older show file format
        let stripped = if let Some(idx) = raw_json.rfind(",\n  \"audio\"") {
            format!("{}\n}}", &raw_json[..idx])
        } else {
            raw_json
        };
        std::fs::write(&json_path, stripped).unwrap();

        let loaded = load_show_file(&json_path, &transport, &recorder)
            .expect("legacy json should load");
        let _ = std::fs::remove_file(&json_path);

        assert!(!loaded.is_bundle);
        assert_eq!(loaded.loaded_stems, 0);
        assert_eq!(transport.loaded_count(), 1);
        assert_eq!(
            transport.snapshot_stems()[0].as_ref().unwrap().name,
            "Existing Kick"
        );
    }
}
