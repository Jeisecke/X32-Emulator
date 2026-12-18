# Behringer X32 Compact Emulator (v0.1.0)

Ein nativer **Desktop-Emulator für das Behringer X32 Compact** Digitalmischpult in **Rust** — mit vollständiger Hardware-Oberfläche, interner X32-Software & Echtzeit-48-kHz-DSP-Engine, virtuellem Kabel-Patchbay, Multitrack-Player (WAV/MP3/FLAC) und einem interaktiven Lernmodus für Live-Mixing.

---

## Features (v0.1.0)

- **Authentische X32 Compact Hardware-Oberfläche (`eframe`/`egui`)**:
  - **17 motorisierte Fader** (8 Kanal-Fader links mit Layer-Umschaltung `CH 1-8` / `9-16` / `17-24` / `25-32` / `AUX/USB` / `FX RTN` / `BUS 1-8` / `BUS 9-16`, 8 Gruppen-/Bus-Fader rechts `DCA 1-8` / `BUS 1-8` / `BUS 9-16` / `MTX / M/C`, plus dediziertem **Main LR Fader**) inkl. sanfter Motor-Animation und Doppelklick-Unity (`0.0 dB`).
  - **Physischer Channel Strip mit durchgängigen `VIEW`-Tastern**: Preamp Gain (`-12..+60 dB`), `+48V`, `Ø Phase`, Low-Cut (`20..400 Hz`), Gate (`0..120 ms` Attack, `0.02..2000 ms` Hold), Dynamics/Compressor (**0–40 dB Soft-Knee-Range (`Knee 0..5`)**, `1.1..100:1` Ratio-Spektrum inkl. Limiter & GR-Metern), 4-Band-PEQ, Bus Sends 1–16, Pan & Main Assign — jede der 6 Sektionen öffnet per `VIEW`-Taste direkt ihre jeweilige Display-Seite.
  - **7"-TFT-Display (X32 Firmware 4.x / X32-Edit 4.4-Stil)** mit den echten Seitenmenüs (`HOME`, `METERS`, `ROUTING`, `SETUP`, `LIBRARY`, `EFFECTS`, `MUTE GRP`, `SCENES`), virtuellen Drehreglern (`x32_dial`) mit LED-Bogen & Digital-Anzeige statt generischer Schieberegler, klar gerahmten X32-Edit-Sektionen (`GATE / EXPANDER`, `DYNAMICS`, `KEY / SIDECHAIN FILTER`), **Werkspresets (`Preset ▾`) + `↺`-Standard-Reset für Gate, Dynamics, EQ und alle Effekte**, hochauflösenden Live-Transferkurven für Gate (`EXP2/3/4/GATE/DUCK`) und Kompressor/Expander inkl. schattierter Soft-Knee-Übergangszone (`0..40 dB`), echten 6/12-dB/Okt- & Bandpass-Sidechain-Key-Filtern (`LC6/12`, `HC6/12`, `BP Q=1..10`), 2×8 Bus-Send-Fadern, **fein aufgelöster 240-Punkt-EQ-Kurve mit farbcodierten Bändern + umschaltbarem Live-RTA-Spektrum (`Aus / Balken / Kurve`)**, **duplikationsfreien Bottom-Hardware-Encodern** (Slot-/Preset-/Routing-/Mode-Schnellzugriffe statt doppelter Regler) sowie 8er-Block-Routing.
  - **Ausgebautes 19"-FX-Rack (35 authentische X32-Effekte + Bypass) inkl. 15 maßgeschneiderter Hardware-Frontplatten, Werkspresets & Effekt-Browser**: Visuelle 8-Slot-Rack-Übersicht (`home`) und originalgetreue skeuomorphe 19"-Hardware-Faceplates (`FX1..FX8`) mit direktem **`Preset ▾`-Menü & `↺`-Standard-Reset** (autom. sinnvolle Startwerte beim Effektwechsel), beleuchteten VU-Nadelmetern, Quantec-7-Segment-LED-Displays & Silber-Encoder, EMT-250-Hebeln mit Layer-1/2-LEDs, Precision-Limiter-Vertikalfadern, Combinator-5-Band-GR-Metern, Pultec-Chicken-Head-Schaltern, Dual-A/B-Kanälen sowie **1-reihigem 31-Band Dual GEQ & Proportional-Q TruEQ 31 mit Live-RTA-Overlay & Summenkurve**. Enthaltene Effekte: *Hall / Vintage Reverb (EMT 250) / Plate / Vintage Room (Quantec QRS) / Ambience / Gated Reverb*, *Stereo / 3-Tap / Mod / Delay+Chamber*, *Dimensional Chorus / Flanger / Phaser / Tremolo / Pitch / Rotary Speaker / Mood Filter*, *Ultimo 1176 / Leisure LA-2A / Fair Comp 670 / Stereo Combinator / Precision Limiter / Dual DeEsser*, *Dual GEQ 31 / TruEQ 31 / XTEC-EQ1 (EQP-1A) / XTEC-EQ5 (MEQ-5)* sowie *Wave Designer / Stereo Exciter / Stereo Enhancer / Sound Maxer (BBE) / Guitar Amp / Dual Tube Stage / Sub Octaver / Stereo Imager*. Im Effekt-Browser (`Suchen & Info`) und per Maus-Hover auf jedem Regler erscheinen ausführliche deutsche Praxiserklärungen (*„Was macht er? / Wann & wie benutzen?“*).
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

## Roadmap (TODO für zukünftige Versionen)

- [ ] **Eingebaute Demo-Band:** Synthetisch generierte Live-Band-Multitrack-Stems zum sofortigen Losmischen ohne eigene Audiodateien.
- [ ] **Live-Audio-Interface / Mikrofon-Input:** Direktes Einspeisen realer Soundkarten-/Mikrofonkanäle in das virtuelle Patchbay.
- [ ] **Virtuelle Behringer S16 Stagebox:** Erweiterung des Patchbays über virtuelle AES50-Cat5e-Kabel für volle 32 physische Mic-Preamps.
- [ ] **OSC- & MIDI-Support:** Steuerung über X32-Edit, Mixing Station oder Hardware-Faderboxen.
