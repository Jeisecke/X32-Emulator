# Behringer X32 Compact Emulator (v0.1.0)

Ein nativer **Desktop-Emulator für das Behringer X32 Compact** Digitalmischpult in **Rust** — mit vollständiger Hardware-Oberfläche, interner X32-Software & Echtzeit-48-kHz-DSP-Engine, virtuellem Kabel-Patchbay, Multitrack-Player (WAV/MP3/FLAC) und einem interaktiven Lernmodus für Live-Mixing.

---

## Features (v0.1.0)

- **Authentische X32 Compact Hardware-Oberfläche (`eframe`/`egui`)**:
  - **17 motorisierte Fader** (8 Kanal-Fader links mit Layer-Umschaltung `CH 1-8` / `9-16` / `17-24` / `25-32` / `AUX/USB` / `FX RTN` / `BUS 1-8` / `BUS 9-16`, 8 Gruppen-/Bus-Fader rechts `DCA 1-8` / `BUS 1-8` / `BUS 9-16` / `MTX / M/C`, plus dediziertem **Main LR Fader**) inkl. sanfter Motor-Animation und Doppelklick-Unity (`0.0 dB`).
  - **Physischer Channel Strip** (Preamp Gain `-12..+60 dB`, `+48V`, `Ø Phase`, Low-Cut `20..400 Hz`, Gate, Dynamics/Compressor mit GR-Metern, 4-Band-PEQ, Bus Sends 1–16, Pan & Main Assign).
  - **7"-TFT-Display** mit den echten Seitenmenüs (`HOME`, `METERS`, `ROUTING`, `SETUP`, `LIBRARY`, `EFFECTS`, `MUTE GRP`, `SCENES`), interaktiver EQ-Kurve mit Live-31-Band-RTA-Overlay, 8er-Block-Routing und 31-Band Dual-GEQ.
  - **Sends on Fader**, **6 Mute-Gruppen**, **8 DCA-Gruppen**, **Solo PFL/AFL**, **Clear Solo**, **Channel Presets** und **Show/Szenen-Speicher (JSON)**.
- **Virtuelles Kabel-Patchbay & Rückseite**:
  - Kabel per Drag & Drop oder Klick-zu-Klick zwischen **Bühnen-Stems / PC-Multitrack-USB**, der **X32 Compact Rückseite** (`Local In 1..16`, `Aux In 1..6`, `XLR Out 1..8`, `Monitor L/R`, `X-USB Card`, `AES50 A/B`) und **PA / 4 Bühnenmonitoren (Wedges)** ziehen.
  - Realistisches `+48V`-Verhalten für Kondensatormikrofone, umschaltbarer **Hörpunkt** (`Main PA`, `Kopfhörer Solo`, `Stage Wedge 1..4`) und **Feedback-Simulator** zum Üben von Monitor-EQ-Notches.
- **Multitrack-Player (WAV, MP3, FLAC)**:
  - Einzelne Spuren oder komplette Stem-Ordner über den nativen Dateidialog laden; automatisches Resampling auf **48.000 Hz** und synchroner Transport (Play, Pause, Stop, Loop, Scrubbing) + eingebautes 4-Spur-Testsignal.
- **Interaktiver Lernmodus**:
  - 6 praxisnahe Live-Mixing-Missionen (*Kabel & Signalfluss*, *Gain Staging & +48V*, *Gate/EQ/Kompressor*, *Monitor-Mix mit Sends on Fader*, *FX-Routing*, *Virtueller Soundcheck & DCA*) mit automatischer Echtzeit-Überprüfung.

---

## Voraussetzungen & Starten

### Voraussetzungen (Linux)
- Rust & Cargo (getestet mit Rust `1.94.1`)
- Laufendes PipeWire / PulseAudio (`libpulse-simple.so.0` — keine `-dev`-Pakete nötig!) sowie OpenGL/X11/Wayland-Laufzeitbibliotheken.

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

## Roadmap (TODO für zukünftige Versionen)

- [ ] **Eingebaute Demo-Band:** Synthetisch generierte Live-Band-Multitrack-Stems zum sofortigen Losmischen ohne eigene Audiodateien.
- [ ] **Live-Audio-Interface / Mikrofon-Input:** Direktes Einspeisen realer Soundkarten-/Mikrofonkanäle in das virtuelle Patchbay.
- [ ] **Virtuelle Behringer S16 Stagebox:** Erweiterung des Patchbays über virtuelle AES50-Cat5e-Kabel für volle 32 physische Mic-Preamps.
- [ ] **OSC- & MIDI-Support:** Steuerung über X32-Edit, Mixing Station oder Hardware-Faderboxen.
