# Projektstruktur & Architekturübersicht (`agent.md`)

Dieses Dokument dient als technisches Nachschlagewerk für die Struktur, Crates und Dateien des **Behringer X32 Compact Emulators**.

## Verzeichnisstruktur

```text
X32-Emulator/
├── Cargo.toml                  # Cargo Workspace (version 0.1.0, edition 2021)
├── README.md                   # Bedienungsanleitung, Build-Infos & Roadmap
├── CHANGELOG.md                # SemVer Changelog
├── agent.md                    # Projektstruktur & Datei-Inhalte (diese Datei)
└── crates/
    ├── x32-core/               # Hardware-/Software-Zustand, Routing, Patchbay, Szenen
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs          # ConsoleState, ConsoleCommand, SelectedStrip, Unit-Tests
    │       ├── channel.rs      # X32 Fader-Taper, InputChannel (32), AuxChannel (8), FxReturn (4), EQ/Gate/Dyn (inkl. 0-40 dB Soft-Knee-Transfer)
    │       ├── bus.rs          # MixBus (16), MatrixBus (6), MainBus (LR + M/C), DcaGroup (8), MuteGroup (6)
    │       ├── fx.rs           # FxRack (8 Slots), FxCategory, 33 FxType-Varianten (32 FX + Bypass), ISO_31_BANDS_HZ
    │       ├── routing.rs      # InputBlockSource, OutputBlockSource, XlrOutBlockSource, Out 1-16, P16, AES50, Monitor/Osc
    │       ├── patchbay.rs     # JackId, Cable, CableKind, MicType, PatchbayState, ListenPoint
    │       ├── scene.rs        # Scene, ShowFile (JSON), ChannelPreset, initialize_console()
    │       └── meters.rs       # MeterSnapshot (Peak/GR-Pegel, Live-FX-I/O & GR-Meter, 31-Band RTA)
    ├── x32-dsp/                # Lock-free 48 kHz Echtzeit-DSP-Engine
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs          # Re-Exports & DSP-Signalfluss-/Null-/EQ-/Dynamics-/FX-Integrationstests
    │       ├── biquad.rs       # RBJ Biquad + Sidechain-Key-Filter (LC6/12, HC6/12, BP Q1..10) + magnitude_db_at()
    │       ├── dynamics.rs     # GateProcessor (Gate/Exp/Ducker + Hold) & CompressorProcessor (0-40 dB Soft Knee, LOG/LIN, Auto-Gain)
    │       ├── fx_dsp.rs       # 32 X32-Effektalgorithmen (Reverbs, Delays+Chamber, Rotary/MoodFilter, 1176/LA-2A/670/Combinator, GEQ/TruEQ/XTEC, Enhancer)
    │       ├── rta.rs          # 2048-Punkt Hann-FFT 31-Band ISO Real-Time Analyzer (rustfft)
    │       └── engine.rs       # DspEngine (128-Sample-Blöcke, Patchbay/+48V, Routing, Channel/Bus/FX/PA/Solo)
    ├── x32-audio/              # Multitrack-Decoder, Transport & Audio-Backend
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs          # Re-Exports & WAV-Decoder-/Resampling-Tests
    │       ├── decoder.rs      # symphonia WAV/MP3/FLAC Decoder + 48 kHz Linear-Resampler
    │       ├── transport.rs    # MultitrackTransport & lock-free TransportAudioProvider + Testsignal
    │       ├── coreaudio.rs    # Natives macOS CoreAudio-Backend (AudioToolbox / DefaultOutput AudioUnit)
    │       └── backend.rs      # AudioBackend Trait, CoreAudio/PulseSimple Dispatch, NullAudioBackend
    ├── x32-learn/              # Interaktiver Lernmodus & Live-Validierung
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs          # LearningSession & Tests aller 6 Missionen
    │       └── missions.rs     # 6 strukturierte Live-Mixing-Missionen mit Live-Prüffunktionen
    └── x32-app/                # Native Desktop-GUI (eframe / egui)
        ├── Cargo.toml
        └── src/
            ├── main.rs         # Desktop-Einstiegspunkt (eframe NativeOptions)
            ├── app.rs          # X32EmulatorApp (Top-Bar, Hörpunkt, Audio/DSP-Sync, Show Save/Load)
            ├── widgets/
            │   ├── mod.rs
            │   ├── fader.rs    # 100mm Motorfader (responsiv) mit Lerp-Animation & Doppelklick-Unity
            │   ├── knob.rs     # LED-Kranz-Encoder (`rotary_knob`, `discrete_knob`) & X32-Edit Regler (`x32_dial`, `x32_mini_fader`, `x32_geq_fader`, `x32_compact_bar`)
            │   ├── led_button.rs # Hinterleuchtete X32-Taster (inkl. Blinken)
            │   ├── meter.rs    # Segmentierte LED-Pegel- & Gain-Reduction-Meter
            │   └── scribble.rs # Farbige X32-LCD-Scribble-Strips
            └── views/
                ├── mod.rs
                ├── console.rs    # Hart-partitionierte X32 Compact Oberfläche (durchgängige VIEW-Taster, 8 FX-Return L/R Fader, Sends on Fader)
                ├── fx_help.rs    # Ausführliche deutsche FX-Guides (FxGuide für Browser) & Hover-Erklärungen für alle 32 FX, Regler & 31 GEQ-Bänder
                ├── fx_presets.rs # Werkspresets (Standard/Init + Live-Mixing-Presets) für alle 32 FX-Effekte & Bypass
                ├── fx_rack.rs    # Skeuomorphe 19"-Effects-Rack-Ansicht (2x4 Rack, Such-Browser, Presets, 1-reihiger 31-Band GEQ/TruEQ, Live-Visualisierer, duplikationsfreie Bottom-Encoder)
                ├── tft_screen.rs # X32 Firmware 4.x / X32-Edit 4.4 7" TFT-Display (240pt EQ + RTA-Spektrum, gerahmtes Comp/Gate+Sidechain, Channel-Presets, duplikationsfreie Encoder)
                ├── patchbay.rs   # Exakt ausgerichtetes Raster-Patchbay + Kompakte Patch-Matrix ohne Überlauf
                ├── transport.rs  # Multitrack-Datei-/Ordner-Loader & Transportleiste
                └── tutor.rs      # Dockbare Lernmodus-Seitenleiste
```

## Wichtige Design-Konventionen
- **Abtastrate & Blockgröße**: Fest auf `48_000.0 Hz` und `128 Samples` (~2.67 ms pro Block).
- **Audio-Backends**:
  - **macOS**: Natives `AudioToolbox.framework` (`CoreAudioBackend` über `DefaultOutput` AudioUnit, automatisch auf Standard-Ausgabegerät & Hardware-Samplerate angepasst).
  - **Linux**: `libpulse-simple.so.0` wird dynamisch über `libloading` eingebunden, sodass keine `-dev`-Header-Pakete benötigt werden.
- **Zustands-Synchronisation**: UI hält die autoritative Kopie von `ConsoleState` und `PatchbayState` und sendet Änderungen über einen bounded `crossbeam_channel` an `DspEngine`; `DspEngine` sendet ~45x/s `MeterSnapshot` zurück.
