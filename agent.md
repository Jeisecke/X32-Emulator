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
    │       ├── channel.rs      # X32 Fader-Taper, InputChannel (32), AuxChannel (8), FxReturn (4), EQ/Gate/Dyn
    │       ├── bus.rs          # MixBus (16), MatrixBus (6), MainBus (LR + M/C), DcaGroup (8), MuteGroup (6)
    │       ├── fx.rs           # FxRack (8 Slots), FxType, ISO_31_BANDS_HZ
    │       ├── routing.rs      # InputBlockSource (8er-Blöcke), OutputAssignment (Out 1-16), MonitorConfig/Osc
    │       ├── patchbay.rs     # JackId, Cable, CableKind, MicType, PatchbayState, ListenPoint
    │       ├── scene.rs        # Scene, ShowFile (JSON), ChannelPreset, initialize_console()
    │       └── meters.rs       # MeterSnapshot (Peak/GR-Pegel & 31-Band RTA)
    ├── x32-dsp/                # Lock-free 48 kHz Echtzeit-DSP-Engine
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs          # Re-Exports & DSP-Signalfluss-/Null-/EQ-/FX-Integrationstests
    │       ├── biquad.rs       # RBJ Biquad Filter + analytische magnitude_db_at()-Kurvenberechnung
    │       ├── dynamics.rs     # GateProcessor (Gate/Exp/Ducker) & CompressorProcessor (Peak/RMS, Soft Knee)
    │       ├── fx_dsp.rs       # ReverbProcessor, StereoDelayProcessor, ChorusProcessor, DualGeq31Processor, Limiter
    │       ├── rta.rs          # 2048-Punkt Hann-FFT 31-Band ISO Real-Time Analyzer (rustfft)
    │       └── engine.rs       # DspEngine (128-Sample-Blöcke, Patchbay/+48V, Routing, Channel/Bus/FX/PA/Solo)
    ├── x32-audio/              # Multitrack-Decoder, Transport & Audio-Backend
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs          # Re-Exports & WAV-Decoder-/Resampling-Tests
    │       ├── decoder.rs      # symphonia WAV/MP3/FLAC Decoder + 48 kHz Linear-Resampler
    │       ├── transport.rs    # MultitrackTransport & lock-free TransportAudioProvider + Testsignal
    │       └── backend.rs      # AudioBackend Trait, PulseSimpleBackend (libloading), NullAudioBackend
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
            │   ├── fader.rs    # 100mm Motorfader mit Lerp-Animation & Doppelklick-Unity
            │   ├── knob.rs     # Dreh-Encoder mit 13-LED-Kranz
            │   ├── led_button.rs # Hinterleuchtete X32-Taster (inkl. Blinken)
            │   ├── meter.rs    # Segmentierte LED-Pegel- & Gain-Reduction-Meter
            │   └── scribble.rs # Farbige X32-LCD-Scribble-Strips
            └── views/
                ├── mod.rs
                ├── console.rs    # X32 Compact Oberfläche (Channel Strip, Layer, 17 Fader, Mute Groups)
                ├── tft_screen.rs # 7" TFT-Display (HOME/EQ+RTA, METERS, ROUTING, EFFECTS, LIBRARY, SETUP, SCENES)
                ├── patchbay.rs   # Virtuelle Rückseite & Bühne mit Bezier-Kabel-Patching
                ├── transport.rs  # Multitrack-Datei-/Ordner-Loader & Transportleiste
                └── tutor.rs      # Dockbare Lernmodus-Seitenleiste
```

## Wichtige Design-Konventionen
- **Abtastrate & Blockgröße**: Fest auf `48_000.0 Hz` und `128 Samples` (~2.67 ms pro Block).
- **Audio-Backend unter Linux**: `libpulse-simple.so.0` wird dynamisch über `libloading` eingebunden, sodass keine `-dev`-Header-Pakete benötigt werden.
- **Zustands-Synchronisation**: UI hält die autoritative Kopie von `ConsoleState` und `PatchbayState` und sendet Änderungen über einen bounded `crossbeam_channel` an `DspEngine`; `DspEngine` sendet ~45x/s `MeterSnapshot` zurück.
