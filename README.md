# Behringer X32 Compact Emulator (v0.1.0)

Ein nativer **Desktop-Emulator für das Behringer X32 Compact** Digitalmischpult in **Rust** — mit vollständiger Hardware-Oberfläche, interner X32-Software & Echtzeit-48-kHz-DSP-Engine, virtuellem Kabel-Patchbay, Multitrack-Player (WAV/MP3/FLAC) und einem interaktiven Lernmodus für Live-Mixing.

---

## Features (v0.1.0)

- **Authentische X32 Compact Hardware-Oberfläche (`eframe`/`egui`)**:
  - **17 motorisierte Fader** (8 Kanal-Fader links mit Layer-Umschaltung `CH 1-8` / `9-16` / `17-24` / `25-32` / `AUX/USB` / `FX RTN` / `BUS 1-8` / `BUS 9-16`, 8 Gruppen-/Bus-Fader rechts `DCA 1-8` / `BUS 1-8` / `BUS 9-16` / `MTX / M/C`, plus dediziertem **Main LR Fader**) inkl. sanfter Motor-Animation und Doppelklick-Unity (`0.0 dB`).
  - **Physischer Channel Strip mit durchgängigen `VIEW`-Tastern**: Preamp Gain (`-12..+60 dB`), `+48V`, `Ø Phase`, Low-Cut (`20..400 Hz`), Gate (`0..120 ms` Attack, `0.02..2000 ms` Hold), Dynamics/Compressor (**0–40 dB Soft-Knee-Range (`Knee 0..5`)**, `1.1..100:1` Ratio-Spektrum inkl. Limiter & GR-Metern), 4-Band-PEQ, Bus Sends 1–16, Pan & Main Assign — jede der 6 Sektionen öffnet per `VIEW`-Taste direkt ihre jeweilige Display-Seite.
  - **7"-TFT-Display (X32 Firmware 4.x / X32-Edit 4.4-Stil)** mit den **11 Hauptseiten** (`HOME`, `METERS` mit 32 Input-Kanälen & erweitertem `In/Out`/`RTA Peak Hold`, `ROUTING`, `SETUP` inkl. `LCR Pan Mode`, `Stereo-Link Prefs`, 5 `Bus Pre-Config`-Presets, `DCA Groups` & `Scribble-Icons`, `LIBRARY` inkl. FX-/Routing-User-Presets, `EFFECTS`, `MUTE GRP`, `SCENES` inkl. `Skip`, `Undo` & granularen `Parameter`/`Channel Safes`, **`MONITOR`** (`Monitor Source`, `Delay ms/m/ft`, `Talkback A/B`, `Dual-Freq Oscillator`), **`ASSIGN`** (Sets `A`/`B`/`C` à 4 Encoder + 8 Buttons) sowie **`USB REC`** (echter **48 kHz / 16-bit PCM Stereo WAV Recorder & Tape Deck** mit Wiedergabe auf Aux 7/8)).
  - **Ausgebautes 19"-FX-Rack (40 authentische X32-Effekte + Bypass) inkl. 40 maßgeschneiderter Hardware-Frontplatten, Dual-Insert L/R, GEQ on Faders & Effekt-Browser**: Visuelle 8-Slot-Rack-Übersicht (`home`) mit Live-Insert-Patch-Badges und originalgetreue skeuomorphe 19"-Hardware-Faceplates (`FX1..FX8`) für **alle 40 Effekte** — inkl. *Reverse Reverb*, *Chorus + Chamber*, *Flanger + Chamber*, *Delay + Chorus*, *Delay + Flanger*, unabhängigem **`L (A)` / `R (B)` / `ST` Dual-Insert-Routing** (Pre/Post EQ + Konflikt-Warnung & Main-M/C-Insert), **31-Band Dual GEQ & nachbarbandkompensiertem TruEQ 31 mit Master Gain & `GEQ ON FADERS`** (Bank-Paging auf der rechten Fader-Bank), Werkspresets (`Preset ▾`) & deutschen Praxis-Tooltips.
  - **Sends on Fader**, **6 Mute-Gruppen**, **8 DCA-Gruppen (inkl. `SOLO` & `DCA Group AFL`)**, **Per-Channel Source Override**, **Channel Stereo-Link mit Link-Prefs**, **LCR Pan Law**, **Sidechain `Key Solo`**, **Monitor Matrix / Talkback A+B Auto-Dim / Dual-Freq-Oszillator**, **Assign Sets A/B/C**, **kontext-sensitives `UTILITY` (selektives Copy/Paste)**, **Clear Solo**, **Channel Presets** und **Show/Szenen-Speicher (JSON)**.
- **Virtuelles Kabel-Patchbay & Rückseite**:
  - Kabel per Drag & Drop oder Klick-zu-Klick zwischen **Bühnen-Stems / Live-Mikrofon-In / PC-Multitrack-USB**, der **X32 Compact Rückseite** (`Local In 1..16`, `Aux In 1..6`, `XLR Out 1..8`, `Monitor L/R`, `X-USB Card`, `AES50 A/B`), der **virtuellen Behringer S16 Stagebox** (`S16 In 1..16`, `S16 Out 1..8`, `S16 AES50 A` per Cat5e für volle 32 Mic-Preamps) und **PA / 4 Bühnenmonitoren (Wedges)** ziehen.
  - Realistisches `+48V`-Verhalten für Kondensatormikrofone, umschaltbarer **Hörpunkt** (`Main PA`, `Kopfhörer Solo`, `Stage Wedge 1..4`) und **Feedback-Simulator** zum Üben von Monitor-EQ-Notches.
- **Multitrack-Player, Demo-Band & Live-Audio-Input**:
  - Einzelne Spuren oder komplette Stem-Ordner (WAV, MP3, FLAC) über den nativen Dateidialog laden; automatisches Resampling auf **48.000 Hz** und synchroner Transport (Play, Pause, Stop, Loop, Scrubbing) + **eingebaute 9-Spur-Demo-Band** (*Kick, Snare, HiHat, OH L/R, Bass, E-Gitarre, Keys EP, Lead Vox*) + **Live-Audio-Interface / Mikrofon-Input** über PipeWire/PulseAudio (`PA_STREAM_RECORD`) + 4-Spur-Testsignal.
- **OSC- & MIDI-Fernsteuerung**:
  - Eingebauter **X32-kompatibler OSC-UDP-Server** (Port `10023` für *X32-Edit*, *Mixing Station* etc.) sowie **Linux-RawMIDI-Unterstützung** (`/dev/snd/midi*`) für Hardware-Faderboxen.
- **Interaktiver Lernmodus**:
  - 6 praxisnahe Live-Mixing-Missionen (*Kabel & Signalfluss*, *Gain Staging & +48V*, *Gate/EQ/Kompressor*, *Monitor-Mix mit Sends on Fader*, *FX-Routing*, *Virtueller Soundcheck & DCA*) mit automatischer Echtzeit-Überprüfung.

---

## Voraussetzungen & Starten

### Voraussetzungen (Linux & macOS)
- Rust & Cargo (getestet mit Rust `1.94.1`)
- **macOS:** Natives **CoreAudio** (`AudioToolbox.framework`, automatisch über `DefaultOutput` AudioUnit inkl. Samplerate-Konvertierung — keine Zusatzpakete nötig!).
- **Linux:** Laufendes PipeWire / PulseAudio (`libpulse-simple.so.0` — keine `-dev`-Pakete nötig!) sowie OpenGL/X11/Wayland-Laufzeitbibliotheken.

### Bauen, Testen & Starten
```bash
# Alle Unit- & DSP-Integrationstests ausführen
cargo test --workspace

# Emulator im Release-Modus starten (empfohlen für Echtzeit-DSP)
cargo run --release -p x32-app
```

---

## Kurzanleitung: Erste Schritte

1. **Stems laden:** Wechsle auf den Tab **`STEMS / TRANSPORT`**, lade einen Ordner mit WAV/MP3/FLAC-Einzelspuren (oder schalte zum Testen **`Testsignal (4-Spur)`** ein) und drücke **`PLAY`**.
2. **Kabel prüfen:** Im Tab **`PATCHBAY / RÜCKSEITE`** ist standardmäßig bereits eine Live-Verkabelung gesteckt (Stems 1–16 -> `Local In 1–16`, `XLR Out 7/8` -> `Main PA L/R`, `XLR Out 1–4` -> `Stage Wedge 1–4`, `PC USB` -> `X-USB Card`). Mit *Alle Kabel ziehen* kannst du jederzeit komplett von Null starten.
3. **Mischen:** Ziehe im Tab **`KONSOLE`** die gewünschten Kanal-Fader hoch, regle Gain/EQ/Kompressor, oder starte rechts den **`LERNMODUS`** für geführte Übungen.
4. **Abhörpunkt wechseln:** Oben in der Werkzeugleiste kannst du jederzeit zwischen **Main PA (FOH)**, **Kopfhörer (Solo)** und **Stage Wedge 1–4** umschalten.

---

## Roadmap (Abgeschlossen für v0.1.0)

- [x] **Eingebaute Demo-Band:** Synthetisch generierte 9-Spur-Live-Band (*Kick, Snare, HiHat, OH L/R, Bass, E-Gitarre, Keys EP, Lead Vox*) zum sofortigen Losmischen ohne eigene Audiodateien.
- [x] **Live-Audio-Interface / Mikrofon-Input:** Direktes Einspeisen realer Soundkarten-/Mikrofonkanäle (`PA_STREAM_RECORD`) in das virtuelle Patchbay.
- [x] **Virtuelle Behringer S16 Stagebox:** Erweiterung des Patchbays über virtuelle AES50-Cat5e-Kabel für volle 32 physische Mic-Preamps (`S16 In 1–16`, `S16 Out 1–8`).
- [x] **OSC- & MIDI-Support:** Steuerung über X32-kompatiblen OSC-UDP-Server (`10023`, z. B. X32-Edit / Mixing Station) sowie Linux RawMIDI (`/dev/snd/midi*`) für Hardware-Faderboxen.
