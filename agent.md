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
    │       ├── fx.rs           # FxRack (8 Slots), FxCategory, 36 FxType-Varianten (35 FX + Bypass) inkl. Hardware-FX-Parametern, ISO_31_BANDS_HZ
    │       ├── routing.rs      # InputBlockSource, OutputBlockSource, XlrOutBlockSource, Out 1-16, P16, AES50, Monitor/Osc
    │       ├── patchbay.rs     # JackId (inkl. S16 Stagebox & LiveAudioIn), Cable, CableKind, MicType, PatchbayState, ListenPoint
    │       ├── osc.rs          # OSC 1.0 Binär-Codec & X32-Adress-Handler (/xinfo, /ch, /bus, /dca, /main, /fxrtn, Solo)
    │       ├── midi.rs         # Stateful RawMIDI Stream-Parser (Running Status) & X32-CC-Mapping (Fader/Mute/Pan)
    │       ├── scene.rs        # Scene, RecallSafes, ShowFile (JSON), ChannelPreset, initialize_console()
    │       └── meters.rs       # MeterSnapshot (Peak/GR-Pegel, Live-FX-I/O & GR-Meter, Live-In-Pegel, 31-Band RTA)
    ├── x32-dsp/                # Lock-free 48 kHz Echtzeit-DSP-Engine
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs          # Re-Exports & DSP-Signalfluss-/Null-/EQ-/Dynamics-/FX-Integrationstests
    │       ├── biquad.rs       # RBJ Biquad + Sidechain-Key-Filter (LC6/12, HC6/12, BP Q1..10) + magnitude_db_at()
    │       ├── dynamics.rs     # GateProcessor (Gate/Exp/Ducker + Hold) & CompressorProcessor (0-40 dB Soft Knee, LOG/LIN, Auto-Gain)
    │       ├── fx_dsp.rs       # 35 X32-Effektalgorithmen (EMT 250, Quantec QRS, Delays+Chamber, Rotary/MoodFilter, 1176/LA-2A/670/Combinator+SBC/Precision Limiter, GEQ/TruEQ/XTEC, Wave Designer/Sound Maxer/Enhancer/Guitar Amp/Tube Stage/Sub Octaver)
    │       ├── rta.rs          # 2048-Punkt Hann-FFT 31-Band ISO Real-Time Analyzer (rustfft)
    │       └── engine.rs       # DspEngine (128-Sample-Blöcke, Patchbay/+48V, Routing, Channel/Bus/FX/PA/Solo)
    ├── x32-audio/              # Multitrack-Decoder, Transport & Audio-Backend
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs          # Re-Exports & WAV-Decoder-/Resampling-Tests
    │       ├── decoder.rs      # symphonia WAV/MP3/FLAC Decoder + 48 kHz Linear-Resampler
    │       ├── demo_band.rs    # Synthetischer 9-Spur-Live-Band-Generator (Kick..Lead Vox, 120 BPM Loop)
    │       ├── live_input.rs   # PipeWire/PulseAudio Live-Mikrofon-/Interface-Aufnahme (PA_STREAM_RECORD)
    │       ├── recorder.rs     # USB 2-Track Stereo WAV Recorder & Tape Deck (Aux 7/8)
    │       ├── transport.rs    # MultitrackTransport & lock-free TransportAudioProvider (inkl. Live-In & Testsignal)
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
            ├── app.rs          # X32EmulatorApp (Top-Bar, Hörpunkt, OSC/MIDI-Fenster, Audio/DSP-Sync, Show Save/Load)
            ├── remote.rs       # RemoteControlServer (non-blocking UDP OSC Server & Linux RawMIDI Reader)
            ├── widgets/
            │   ├── mod.rs
            │   ├── fader.rs    # 100mm Motorfader mit dB-Skala, 3D-Kappe, Live-Drag-HUD & Doppelklick-Unity
            │   ├── knob.rs     # 13-LED-Kranz-Encoder (`rotary_knob`, `rotary_knob_bipolar`), TFT-Plain-Encoder (`rotary_knob_hardware_plain`) & X32-Edit Regler
            │   ├── led_button.rs # Hinterleuchtete X32-Gummi-Taster mit Glow & Druck-Feedback
            │   ├── meter.rs    # Segmentierte LED-Meter mit Peak-Hold, Kanal-Status-LEDs & TFT Main L/R + M/C Meter-Bridge
            │   └── scribble.rs # Farbige X32-LCD-Scribble-Strips inkl. Glyphen & DCA/MG-Badges
            └── views/
                ├── mod.rs
                ├── console.rs    # 4-Zonen X32 Compact Hardware-Oberfläche (Monitor/USB-Bar, grüne/amber Layer, CLR SOLO, SCENES UNDO/GO, anpassbare ASSIGN 1-8 + Tap Tempo, 2x3 Mute Groups)
                ├── fx_faceplates.rs # 15 maßgeschneiderte skeuomorphe 19"-Hardware-Faceplates (LA-2A, 1176, Fair 670, Combinator, Precision Limiter, EMT 250, Quantec Room, XTEC-EQ1/5, Wave Designer, Sound Maxer, Enhancer, Guitar Amp, Tube Stage, Sub Octaver)
                ├── fx_hw_widgets.rs # Wiederverwendbare 3D-Hardware-Widgets (Bakelite/Dot/Tick-Knobs, Chicken-Head-Schalter, Kippschalter, Vertikalfader, 3-Pos-Schiebeschalter, 7-Segment-Displays, Silber-Encoder, VU-Meter, Rack-Griffe/Schrauben)
                ├── fx_help.rs    # Ausführliche deutsche FX-Guides (FxGuide für Browser) & Hover-Erklärungen für alle 35 FX, Regler & 31 GEQ-Bänder
                ├── fx_presets.rs # Werkspresets (Standard/Init + Live-Mixing-Presets) für alle 35 FX-Effekte & Bypass
                ├── fx_rack.rs    # Skeuomorphe 19"-Effects-Rack-Ansicht (2x4 Rack, Such-Browser, Presets, 1-reihiger 31-Band GEQ/TruEQ, Live-Visualisierer, duplikationsfreie Bottom-Encoder)
                ├── tft_screen.rs # X32 Firmware 4.x 7" TFT-Display (permanente L/R+M/C Meter-Bridge, Uhr/Statusbar, Signal-Flow-Home + Busses-Stack, 240pt EQ + RTA, duplikationsfreie Plain-Encoder)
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
