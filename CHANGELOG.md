# Changelog

Alle wesentlichen Änderungen an diesem Projekt werden gemäß [Semantic Versioning 2.0.0](https://semver.org/) und [Keep a Changelog](https://keepachangelog.com/) in dieser Datei dokumentiert.

## [0.1.0] - 2026-12-08

### Hinzugefügt
- **Cargo-Workspace** mit fünf getrennten Crates: `x32-core`, `x32-dsp`, `x32-audio`, `x32-learn` und `x32-app`.
- **X32 Compact Zustandsmodell (`x32-core`)**: 32 Input-Kanäle, 8 Aux/USB-Kanäle, 4 Stereo-FX-Returns, 16 Mix-Busse, 6 Matrizen, Main LR & M/C, 8 DCAs, 6 Mute-Gruppen, 8 FX-Slots, 8er-Block-Input/Card-Routing, Out 1–16, Szenen/Presets (JSON) und physisches Patchbay-Modell.
- **Echtzeit-48-kHz-DSP-Engine (`x32-dsp`)**: RBJ-Biquad-Filter (LCut, LShv, PEQ, VEQ, HShv, HCut), Noise Gate/Expander/Ducker, Soft-Knee Peak/RMS-Kompressor, Reverb/Delay/Chorus/31-Band-Dual-GEQ/Limiter, 2048-Punkt-31-Band-RTA, `+48V`-Kondensatormikrofon-Prüfung, PFL/AFL-Monitorbus und schützender Soft-Limiter.
- **Multitrack-Audio & Backend (`x32-audio`)**: WAV/MP3/FLAC-Decoder (`symphonia`) mit Resampling auf 48.000 Hz, synchronisierter Multitrack-Transport inkl. 4-Spur-Testsignal sowie dynamisches PipeWire/PulseAudio-Backend (`libpulse-simple.so.0` via `libloading`) mit `NullAudioBackend`-Fallback.
- **Interaktiver Lernmodus (`x32-learn`)**: 6 deutschsprachige Missionen mit automatischer Echtzeit-Validierung von Kabeln, Gain Staging, Channel Strip, Sends on Fader, FX-Routing und Virtual Soundcheck.
- **Native X32 Compact GUI (`x32-app`)**: 17 animierte Motor-Fader, LED-Kranz-Encoder, RGB-Scribble-Strips, 7"-TFT-Display mit interaktivem EQ+RTA-Plot, drag-and-drop Bezier-Kabel-Patchbay, Multitrack-Loader und Lernmodus-Seitenleiste.
