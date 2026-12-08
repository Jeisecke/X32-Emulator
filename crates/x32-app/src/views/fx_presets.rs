use x32_core::{FxSlot, FxType};

#[derive(Clone, Copy)]
pub struct FxPreset {
    pub name: &'static str,
    pub hint: &'static str,
    pub apply: fn(&mut FxSlot),
}

pub fn presets_for_fx(fx_type: FxType) -> &'static [FxPreset] {
    match fx_type {
        FxType::HallReverb => &[
            FxPreset {
                name: "Standard (Init)",
                hint: "Ausgewogener Konzertsaal-Hall (1.8 s)",
                apply: |s| {
                    s.rev_pre_delay_ms = 24.0;
                    s.rev_decay_s = 1.8;
                    s.rev_size = 0.80;
                    s.rev_mod_depth = 0.25;
                    s.rev_damp_hz = 6000.0;
                    s.rev_low_cut_hz = 130.0;
                },
            },
            FxPreset {
                name: "Vocal Ballade",
                hint: "Großer, samtiger Saal für gefühlvollen Gesang",
                apply: |s| {
                    s.rev_pre_delay_ms = 35.0;
                    s.rev_decay_s = 2.6;
                    s.rev_size = 0.95;
                    s.rev_mod_depth = 0.35;
                    s.rev_damp_hz = 5200.0;
                    s.rev_low_cut_hz = 160.0;
                },
            },
            FxPreset {
                name: "Chor & Streicher",
                hint: "Breiter Konzertsaal für Ensembles",
                apply: |s| {
                    s.rev_pre_delay_ms = 28.0;
                    s.rev_decay_s = 3.2;
                    s.rev_size = 1.10;
                    s.rev_mod_depth = 0.30;
                    s.rev_damp_hz = 7000.0;
                    s.rev_low_cut_hz = 120.0;
                },
            },
        ],
        FxType::VintageReverb => &[
            FxPreset {
                name: "Standard (Init)",
                hint: "Klassischer EMT250 Allrounder (1.6 s)",
                apply: |s| {
                    s.rev_pre_delay_ms = 22.0;
                    s.rev_decay_s = 1.6;
                    s.rev_size = 0.70;
                    s.rev_mod_depth = 0.25;
                    s.rev_damp_hz = 6500.0;
                    s.rev_low_cut_hz = 120.0;
                },
            },
            FxPreset {
                name: "Live Lead Vocal",
                hint: "Durchsetzungsstarker Hall für Hauptgesang im Band-Mix",
                apply: |s| {
                    s.rev_pre_delay_ms = 30.0;
                    s.rev_decay_s = 1.8;
                    s.rev_size = 0.75;
                    s.rev_mod_depth = 0.30;
                    s.rev_damp_hz = 5500.0;
                    s.rev_low_cut_hz = 150.0;
                },
            },
            FxPreset {
                name: "Retro Snare",
                hint: "Dichter EMT250 Punch für Rock-Snare",
                apply: |s| {
                    s.rev_pre_delay_ms = 12.0;
                    s.rev_decay_s = 1.2;
                    s.rev_size = 0.65;
                    s.rev_mod_depth = 0.15;
                    s.rev_damp_hz = 7500.0;
                    s.rev_low_cut_hz = 180.0;
                },
            },
        ],
        FxType::PlateReverb => &[
            FxPreset {
                name: "Standard (Init)",
                hint: "Klassische EMT140 Stahlplatte (2.0 s)",
                apply: |s| {
                    s.rev_pre_delay_ms = 16.0;
                    s.rev_decay_s = 2.0;
                    s.rev_size = 0.70;
                    s.rev_mod_depth = 0.20;
                    s.rev_damp_hz = 8500.0;
                    s.rev_low_cut_hz = 150.0;
                },
            },
            FxPreset {
                name: "Pop Vocal Bright",
                hint: "Seidig-helle Platte, hält die Stimme vorne",
                apply: |s| {
                    s.rev_pre_delay_ms = 24.0;
                    s.rev_decay_s = 2.2;
                    s.rev_size = 0.75;
                    s.rev_mod_depth = 0.28;
                    s.rev_damp_hz = 10500.0;
                    s.rev_low_cut_hz = 180.0;
                },
            },
            FxPreset {
                name: "Drum Plate Tight",
                hint: "Direkter Plattenhall für Snare & Toms",
                apply: |s| {
                    s.rev_pre_delay_ms = 8.0;
                    s.rev_decay_s = 1.1;
                    s.rev_size = 0.60;
                    s.rev_mod_depth = 0.12;
                    s.rev_damp_hz = 7200.0;
                    s.rev_low_cut_hz = 160.0;
                },
            },
        ],
        FxType::VintageRoom => &[
            FxPreset {
                name: "Standard (Init)",
                hint: "Natürlicher Quantec-Aufnahmeraum (0.8 s)",
                apply: |s| {
                    s.rev_pre_delay_ms = 8.0;
                    s.rev_decay_s = 0.8;
                    s.rev_size = 0.55;
                    s.rev_mod_depth = 0.15;
                    s.rev_damp_hz = 6500.0;
                    s.rev_low_cut_hz = 110.0;
                },
            },
            FxPreset {
                name: "Drum Kit Room",
                hint: "Verbindet nahe Drum-Miks zu einem echten Studio-Kit",
                apply: |s| {
                    s.rev_pre_delay_ms = 4.0;
                    s.rev_decay_s = 0.75;
                    s.rev_size = 0.65;
                    s.rev_mod_depth = 0.10;
                    s.rev_damp_hz = 5800.0;
                    s.rev_low_cut_hz = 100.0;
                },
            },
            FxPreset {
                name: "Bläser & Gitarren",
                hint: "Lebendiger Bühnenraum ohne Hallfahne",
                apply: |s| {
                    s.rev_pre_delay_ms = 12.0;
                    s.rev_decay_s = 0.95;
                    s.rev_size = 0.60;
                    s.rev_mod_depth = 0.18;
                    s.rev_damp_hz = 7000.0;
                    s.rev_low_cut_hz = 140.0;
                },
            },
        ],
        FxType::Ambience => &[
            FxPreset {
                name: "Standard (Init)",
                hint: "Dezente frühe Raumreflexionen (0.5 s)",
                apply: |s| {
                    s.rev_pre_delay_ms = 4.0;
                    s.rev_decay_s = 0.5;
                    s.rev_size = 0.45;
                    s.rev_mod_depth = 0.10;
                    s.rev_damp_hz = 7500.0;
                    s.rev_low_cut_hz = 140.0;
                },
            },
            FxPreset {
                name: "IEM In-Ear Raum",
                hint: "Öffnet sterile Kopfhörer-/In-Ear-Mixe unauffällig",
                apply: |s| {
                    s.rev_pre_delay_ms = 2.0;
                    s.rev_decay_s = 0.42;
                    s.rev_size = 0.50;
                    s.rev_mod_depth = 0.12;
                    s.rev_damp_hz = 8200.0;
                    s.rev_low_cut_hz = 150.0;
                },
            },
            FxPreset {
                name: "Sprache & Akustik",
                hint: "Natürliche Präsenz für Moderation und Akustiksets",
                apply: |s| {
                    s.rev_pre_delay_ms = 6.0;
                    s.rev_decay_s = 0.55;
                    s.rev_size = 0.42;
                    s.rev_mod_depth = 0.08;
                    s.rev_damp_hz = 6500.0;
                    s.rev_low_cut_hz = 170.0;
                },
            },
        ],
        FxType::GatedReverb => &[
            FxPreset {
                name: "Standard (Init)",
                hint: "80s Snare Gate-Hall mit sauberem Abriss",
                apply: |s| {
                    s.rev_pre_delay_ms = 6.0;
                    s.rev_decay_s = 1.6;
                    s.rev_size = 0.70;
                    s.rev_mod_depth = 0.30;
                    s.rev_damp_hz = 8000.0;
                    s.rev_low_cut_hz = 140.0;
                },
            },
            FxPreset {
                name: "80s Power Snare",
                hint: "Fetter Explosions-Hall, reißt vor dem nächsten Schlag ab",
                apply: |s| {
                    s.rev_pre_delay_ms = 4.0;
                    s.rev_decay_s = 2.0;
                    s.rev_size = 0.85;
                    s.rev_mod_depth = 0.36;
                    s.rev_damp_hz = 9500.0;
                    s.rev_low_cut_hz = 160.0;
                },
            },
            FxPreset {
                name: "Toms Short Slam",
                hint: "Kurzes Gate-Window für tiefe Standtoms",
                apply: |s| {
                    s.rev_pre_delay_ms = 2.0;
                    s.rev_decay_s = 1.3;
                    s.rev_size = 0.65;
                    s.rev_mod_depth = 0.20;
                    s.rev_damp_hz = 6500.0;
                    s.rev_low_cut_hz = 120.0;
                },
            },
        ],
        FxType::StereoDelay => &[
            FxPreset {
                name: "Standard (Init)",
                hint: "Klassisches L/R Stereo-Echo (360 / 480 ms)",
                apply: |s| {
                    s.dly_time_l_ms = 360.0;
                    s.dly_time_r_ms = 480.0;
                    s.dly_feedback = 0.32;
                    s.dly_cross_fb = 0.15;
                    s.dly_hi_cut_hz = 5500.0;
                },
            },
            FxPreset {
                name: "Vocal Slapback",
                hint: "Kurzes Rock/Country-Echo für fette Präsenz",
                apply: |s| {
                    s.dly_time_l_ms = 98.0;
                    s.dly_time_r_ms = 114.0;
                    s.dly_feedback = 0.12;
                    s.dly_cross_fb = 0.05;
                    s.dly_hi_cut_hz = 4200.0;
                },
            },
            FxPreset {
                name: "Ping-Pong (120 BPM)",
                hint: "1/4 links & punkt. 1/8 rechts im Ping-Pong",
                apply: |s| {
                    s.dly_time_l_ms = 500.0;
                    s.dly_time_r_ms = 375.0;
                    s.dly_feedback = 0.38;
                    s.dly_cross_fb = 0.35;
                    s.dly_hi_cut_hz = 3800.0;
                },
            },
        ],
        FxType::ThreeTapDelay => &[
            FxPreset {
                name: "Standard (Init)",
                hint: "Dreifach-Echo mit mittigem Triolen-Tap",
                apply: |s| {
                    s.dly_time_l_ms = 360.0;
                    s.dly_time_r_ms = 480.0;
                    s.dly_feedback = 0.34;
                    s.dly_cross_fb = 0.18;
                    s.dly_hi_cut_hz = 5000.0;
                    s.dly_tap3_factor = 0.67;
                },
            },
            FxPreset {
                name: "Dub / Groove Echo",
                hint: "Dichte rhythmische Echos für Gitarre & Snare",
                apply: |s| {
                    s.dly_time_l_ms = 420.0;
                    s.dly_time_r_ms = 560.0;
                    s.dly_feedback = 0.48;
                    s.dly_cross_fb = 0.28;
                    s.dly_hi_cut_hz = 3400.0;
                    s.dly_tap3_factor = 0.50;
                },
            },
        ],
        FxType::ModulationDelay => &[
            FxPreset {
                name: "Standard (Init)",
                hint: "Tape/Chorus-Echo mit sanfter Modulation",
                apply: |s| {
                    s.dly_time_l_ms = 380.0;
                    s.dly_time_r_ms = 510.0;
                    s.dly_feedback = 0.35;
                    s.dly_cross_fb = 0.15;
                    s.dly_hi_cut_hz = 4000.0;
                    s.dly_tap3_factor = 0.40;
                },
            },
            FxPreset {
                name: "Ambient Guitar",
                hint: "Breite, schwebende Bandecho-Fahne",
                apply: |s| {
                    s.dly_time_l_ms = 450.0;
                    s.dly_time_r_ms = 620.0;
                    s.dly_feedback = 0.52;
                    s.dly_cross_fb = 0.25;
                    s.dly_hi_cut_hz = 3200.0;
                    s.dly_tap3_factor = 0.65;
                },
            },
        ],
        FxType::DelayChamber => &[
            FxPreset {
                name: "Standard (Init)",
                hint: "50/50 Stereo-Delay + Chamber-Hall für Vocals",
                apply: |s| {
                    s.dly_time_l_ms = 320.0;
                    s.dly_time_r_ms = 440.0;
                    s.dly_feedback = 0.30;
                    s.dly_cross_fb = 0.18;
                    s.dly_hi_cut_hz = 4500.0;
                    s.rev_decay_s = 1.6;
                    s.fx_mix = 0.50;
                },
            },
            FxPreset {
                name: "Club All-in-One",
                hint: "Kompaktes Echo + kurzer Raum bei engen Slots",
                apply: |s| {
                    s.dly_time_l_ms = 260.0;
                    s.dly_time_r_ms = 360.0;
                    s.dly_feedback = 0.24;
                    s.dly_hi_cut_hz = 4200.0;
                    s.rev_decay_s = 1.2;
                    s.fx_mix = 0.60;
                },
            },
        ],
        FxType::VintageChorus => &[
            FxPreset {
                name: "Standard (Init)",
                hint: "SDD-320 Dimension D Stereo-Verbreiterung",
                apply: |s| {
                    s.cho_rate_hz = 0.55;
                    s.cho_depth = 0.55;
                    s.cho_mix = 0.85;
                },
            },
            FxPreset {
                name: "Warm E-Piano",
                hint: "Breiter Vintage-Glanz für Keys & Clean-Gitarre",
                apply: |s| {
                    s.cho_rate_hz = 0.42;
                    s.cho_depth = 0.68;
                    s.cho_mix = 0.65;
                },
            },
            FxPreset {
                name: "Backing Vocal Wide",
                hint: "Macht Background-Stimmen ohne Hall breiter",
                apply: |s| {
                    s.cho_rate_hz = 0.72;
                    s.cho_depth = 0.45;
                    s.cho_mix = 1.00;
                },
            },
        ],
        FxType::StereoFlanger => &[
            FxPreset {
                name: "Standard (Init)",
                hint: "Sanfter Stereo-Kammfilter-Sweep",
                apply: |s| {
                    s.cho_rate_hz = 0.35;
                    s.cho_depth = 0.60;
                    s.mod_feedback = 0.35;
                    s.cho_mix = 0.45;
                },
            },
            FxPreset {
                name: "Classic Jet Sweep",
                hint: "Markanter 70er/80er Rock-Jet-Flanger",
                apply: |s| {
                    s.cho_rate_hz = 0.22;
                    s.cho_depth = 0.85;
                    s.mod_feedback = 0.72;
                    s.cho_mix = 0.65;
                },
            },
        ],
        FxType::StereoPhaser => &[
            FxPreset {
                name: "Standard (Init)",
                hint: "Warmer 4-Stage Allpass-Phaser",
                apply: |s| {
                    s.cho_rate_hz = 0.45;
                    s.cho_depth = 0.60;
                    s.mod_feedback = 0.40;
                    s.mod_tone_hz = 3200.0;
                    s.cho_mix = 0.60;
                },
            },
            FxPreset {
                name: "Funk Rhodes",
                hint: "Klassischer schwebender E-Piano/Gitarren-Groove",
                apply: |s| {
                    s.cho_rate_hz = 0.65;
                    s.cho_depth = 0.75;
                    s.mod_feedback = 0.55;
                    s.mod_tone_hz = 4400.0;
                    s.cho_mix = 0.65;
                },
            },
        ],
        FxType::TremoloPanner => &[
            FxPreset {
                name: "Standard (Init)",
                hint: "Rhythmisches Stereo-Tremolo",
                apply: |s| {
                    s.cho_rate_hz = 3.2;
                    s.cho_depth = 0.55;
                    s.mod_feedback = 0.0;
                    s.cho_mix = 0.85;
                },
            },
            FxPreset {
                name: "Auto-Panner (L <-> R)",
                hint: "Wandert gleichmäßig zwischen links und rechts",
                apply: |s| {
                    s.cho_rate_hz = 1.6;
                    s.cho_depth = 0.75;
                    s.mod_feedback = 1.0;
                    s.cho_mix = 0.90;
                },
            },
        ],
        FxType::StereoPitch => &[
            FxPreset {
                name: "Standard (Init)",
                hint: "Micro-Detune (±12 ct) für breite Vocals & Gitarren",
                apply: |s| {
                    s.pitch_semitones = 0.0;
                    s.pitch_cents = 12.0;
                    s.cho_mix = 0.50;
                },
            },
            FxPreset {
                name: "Rock Vocal Doubler",
                hint: "Fettes Studio-Detune (±10 ct) als Send (100% Mix)",
                apply: |s| {
                    s.pitch_semitones = 0.0;
                    s.pitch_cents = 10.0;
                    s.cho_mix = 1.00;
                },
            },
            FxPreset {
                name: "Oktave Unten (-12 st)",
                hint: "Fette Unteroktave zum Dazumischen",
                apply: |s| {
                    s.pitch_semitones = -12.0;
                    s.pitch_cents = 4.0;
                    s.cho_mix = 0.35;
                },
            },
        ],
        FxType::RotarySpeaker => &[
            FxPreset {
                name: "Standard (Slow Chorale)",
                hint: "Sanft rotierendes Leslie-Kabinett für Orgelflächen",
                apply: |s| {
                    s.cho_rate_hz = 0.85;
                    s.cho_depth = 0.70;
                    s.dyn_extra = 0.30;
                    s.cho_mix = 0.90;
                },
            },
            FxPreset {
                name: "Fast Tremolo + Dirt",
                hint: "Schnelles Rock-Leslie mit Röhrensättigung",
                apply: |s| {
                    s.cho_rate_hz = 5.6;
                    s.cho_depth = 0.85;
                    s.dyn_extra = 0.65;
                    s.cho_mix = 0.95;
                },
            },
        ],
        FxType::MoodFilter => &[
            FxPreset {
                name: "Standard (Init)",
                hint: "24-dB-Ladder-Filter mit sanftem Envelope & LFO",
                apply: |s| {
                    s.mod_tone_hz = 900.0;
                    s.mod_feedback = 0.45;
                    s.dyn_extra = 0.55;
                    s.cho_rate_hz = 0.65;
                    s.cho_depth = 0.35;
                    s.cho_mix = 0.85;
                },
            },
            FxPreset {
                name: "Funk Bass Auto-Wah",
                hint: "Anschlag-gesteuertes Filter für Bass & Clavinet",
                apply: |s| {
                    s.mod_tone_hz = 320.0;
                    s.mod_feedback = 0.65;
                    s.dyn_extra = 0.85;
                    s.cho_rate_hz = 0.30;
                    s.cho_depth = 0.10;
                    s.cho_mix = 0.90;
                },
            },
        ],
        FxType::UltimoComp => &[
            FxPreset {
                name: "Standard (Init)",
                hint: "Klassischer 1176 4:1 für Vocals & Instrumente",
                apply: |s| {
                    s.dyn_input_db = 0.0;
                    s.dyn_threshold_db = -10.0;
                    s.dyn_attack = 0.45;
                    s.dyn_release = 0.65;
                    s.dyn_ratio = 4.0;
                    s.dyn_output_db = 0.0;
                },
            },
            FxPreset {
                name: "Lead Vocal Front",
                hint: "Bringt Gesang durchsetzungsstark ganz nach vorn",
                apply: |s| {
                    s.dyn_input_db = 4.0;
                    s.dyn_threshold_db = -14.0;
                    s.dyn_attack = 0.40;
                    s.dyn_release = 0.78;
                    s.dyn_ratio = 4.0;
                    s.dyn_output_db = 2.5;
                },
            },
            FxPreset {
                name: "Drum Room (ALL)",
                hint: "Legendärer British-All-Buttons-In Crunch",
                apply: |s| {
                    s.dyn_input_db = 8.0;
                    s.dyn_threshold_db = -18.0;
                    s.dyn_attack = 0.65;
                    s.dyn_release = 0.85;
                    s.dyn_ratio = 100.0;
                    s.dyn_output_db = 4.0;
                },
            },
        ],
        FxType::LeisureComp => &[
            FxPreset {
                name: "Standard (Init)",
                hint: "Seidiger LA-2A Opto-Leveler",
                apply: |s| {
                    s.dyn_input_db = 4.0;
                    s.dyn_threshold_db = -12.0;
                    s.dyn_output_db = 2.0;
                    s.dyn_knee_or_bias = 0.0;
                    s.fx_mix = 1.0;
                },
            },
            FxPreset {
                name: "Warm Vocal Smooth",
                hint: "Samtige Kontrolle ohne hörbares Pumpen",
                apply: |s| {
                    s.dyn_input_db = 6.5;
                    s.dyn_threshold_db = -15.0;
                    s.dyn_output_db = 3.5;
                    s.dyn_knee_or_bias = 0.0;
                    s.fx_mix = 1.0;
                },
            },
            FxPreset {
                name: "E-Bass Leveling",
                hint: "Hält den Bass konstant tragfähig",
                apply: |s| {
                    s.dyn_input_db = 7.5;
                    s.dyn_threshold_db = -14.0;
                    s.dyn_output_db = 3.0;
                    s.dyn_knee_or_bias = 1.0;
                    s.fx_mix = 1.0;
                },
            },
        ],
        FxType::FairComp => &[
            FxPreset {
                name: "Standard (Init)",
                hint: "Vari-Mu Röhren-Buskompressor",
                apply: |s| {
                    s.dyn_input_db = 2.0;
                    s.dyn_threshold_db = -10.0;
                    s.dyn_ratio = 6.0;
                    s.dyn_release = 0.40;
                    s.dyn_output_db = 0.0;
                },
            },
            FxPreset {
                name: "Main Mix Glue",
                hint: "Sanftes 2-3 dB Summen-Verschweißen für Main LR",
                apply: |s| {
                    s.dyn_input_db = 1.5;
                    s.dyn_threshold_db = -11.0;
                    s.dyn_ratio = 4.0;
                    s.dyn_release = 0.55;
                    s.dyn_output_db = 1.0;
                },
            },
        ],
        FxType::Combinator => &[
            FxPreset {
                name: "Standard (Init)",
                hint: "5-Band Multiband-Kompressor ausgewogen",
                apply: |s| {
                    s.dyn_input_db = 0.0;
                    s.dyn_threshold_db = -12.0;
                    s.dyn_ratio = 3.5;
                    s.dyn_knee_or_bias = 0.5;
                    s.dyn_output_db = 2.0;
                    s.fx_mix = 1.0;
                },
            },
            FxPreset {
                name: "FOH Master Polish",
                hint: "Kontrolliert Dröhnen & grelle Höhen auf Main LR",
                apply: |s| {
                    s.dyn_input_db = 1.0;
                    s.dyn_threshold_db = -14.0;
                    s.dyn_ratio = 2.8;
                    s.dyn_knee_or_bias = 0.55;
                    s.dyn_output_db = 2.5;
                    s.fx_mix = 1.0;
                },
            },
        ],
        FxType::PrecisionLimiter => &[
            FxPreset {
                name: "Standard (Init)",
                hint: "Transparenter Peak-Schutz (-0.3 dB Ceiling)",
                apply: |s| {
                    s.dyn_input_db = 0.0;
                    s.dyn_threshold_db = -6.0;
                    s.dyn_output_db = -0.3;
                    s.fx_mix = 1.0;
                },
            },
            FxPreset {
                name: "Stream / Broadcast",
                hint: "Dichtere Lautheit mit sicherem -1.0 dB Limit",
                apply: |s| {
                    s.dyn_input_db = 3.5;
                    s.dyn_threshold_db = -8.0;
                    s.dyn_output_db = -1.0;
                    s.fx_mix = 1.0;
                },
            },
        ],
        FxType::DeEsser => &[
            FxPreset {
                name: "Standard (Init)",
                hint: "Ausgewogener De-Esser (6.2 kHz)",
                apply: |s| {
                    s.mod_tone_hz = 6200.0;
                    s.dyn_threshold_db = -18.0;
                    s.dyn_ratio = 8.0;
                },
            },
            FxPreset {
                name: "Weibliche Vocals",
                hint: "Zielt etwas höher (~7.2 kHz) gegen feines Zischen",
                apply: |s| {
                    s.mod_tone_hz = 7200.0;
                    s.dyn_threshold_db = -20.0;
                    s.dyn_ratio = 7.5;
                },
            },
            FxPreset {
                name: "Männliche Vocals",
                hint: "Zielt tiefer (~5.2 kHz) gegen harte S-/T-Laute",
                apply: |s| {
                    s.mod_tone_hz = 5200.0;
                    s.dyn_threshold_db = -19.0;
                    s.dyn_ratio = 8.0;
                },
            },
        ],
        FxType::DualGeq31 | FxType::TruEq31 => &[
            FxPreset {
                name: "Standard (Flat 0 dB)",
                hint: "Alle 31 Bänder neutral auf 0.0 dB",
                apply: |s| {
                    s.geq_left = [0.0; 31];
                    s.geq_right = [0.0; 31];
                },
            },
            FxPreset {
                name: "Wedge Monitor Basis",
                hint: "Typische Ausgangskurve: Sub-Cut & Mulm/Präsenz-Kerbe",
                apply: |s| {
                    let mut c = [0.0_f32; 31];
                    c[0] = -12.0; // 20Hz
                    c[1] = -9.0;  // 25Hz
                    c[2] = -6.0;  // 31.5Hz
                    c[3] = -3.0;  // 40Hz
                    c[11] = -2.5; // 250Hz
                    c[12] = -2.0; // 315Hz
                    c[21] = -2.0; // 2.5kHz
                    c[22] = -2.5; // 3.15kHz
                    s.geq_left = c;
                    s.geq_right = c;
                },
            },
            FxPreset {
                name: "Warm Smile FOH",
                hint: "Leicht stützender Bass & seidige Luft für PA",
                apply: |s| {
                    let mut c = [0.0_f32; 31];
                    c[4] = 2.0;  // 50Hz
                    c[5] = 2.5;  // 63Hz
                    c[6] = 1.5;  // 80Hz
                    c[12] = -1.5; // 315Hz
                    c[27] = 1.5; // 10k
                    c[28] = 2.0; // 12.5k
                    s.geq_left = c;
                    s.geq_right = c;
                },
            },
        ],
        FxType::XtecEq1 => &[
            FxPreset {
                name: "Standard (Init)",
                hint: "Sanfter Pultec Studio-EQ (60 Hz / 10 kHz)",
                apply: |s| {
                    s.rev_low_cut_hz = 60.0;
                    s.dyn_input_db = 3.0;
                    s.dyn_extra = 0.25;
                    s.dyn_attack = 0.5;
                    s.mod_tone_hz = 10000.0;
                    s.dyn_output_db = 2.5;
                    s.dyn_knee_or_bias = 0.1;
                },
            },
            FxPreset {
                name: "Kick Pultec-Trick (60Hz)",
                hint: "Boost +6 dB & Atten 45% für massiven Sub & klaren Punch",
                apply: |s| {
                    s.rev_low_cut_hz = 60.0;
                    s.dyn_input_db = 6.5;
                    s.dyn_extra = 0.45;
                    s.dyn_attack = 0.4;
                    s.mod_tone_hz = 5000.0;
                    s.dyn_output_db = 4.0;
                    s.dyn_knee_or_bias = 0.0;
                },
            },
            FxPreset {
                name: "Vocal Air (12 kHz)",
                hint: "Teurer Studio-Seidenglanz ganz oben + warmes Fundament",
                apply: |s| {
                    s.rev_low_cut_hz = 100.0;
                    s.dyn_input_db = 2.0;
                    s.dyn_extra = 0.15;
                    s.dyn_attack = 0.70;
                    s.mod_tone_hz = 12000.0;
                    s.dyn_output_db = 4.5;
                    s.dyn_knee_or_bias = 0.05;
                },
            },
        ],
        FxType::XtecEq5 => &[
            FxPreset {
                name: "Standard (Init)",
                hint: "MEQ-5 Passiv-Mitten-Sculpting",
                apply: |s| {
                    s.rev_low_cut_hz = 300.0;
                    s.dyn_input_db = 2.0;
                    s.mod_tone_hz = 1000.0;
                    s.dyn_threshold_db = -2.5;
                    s.rev_damp_hz = 3000.0;
                    s.dyn_output_db = 2.5;
                },
            },
            FxPreset {
                name: "Gitarre Klarheit",
                hint: "Räumt nasale 1 kHz auf und holt Pick & Fundament vor",
                apply: |s| {
                    s.rev_low_cut_hz = 250.0;
                    s.dyn_input_db = 3.0;
                    s.mod_tone_hz = 1200.0;
                    s.dyn_threshold_db = -4.0;
                    s.rev_damp_hz = 3500.0;
                    s.dyn_output_db = 3.5;
                },
            },
        ],
        FxType::WaveDesigner => &[
            FxPreset {
                name: "Standard (Neutral)",
                hint: "Neutralstellung Attack 0% / Sustain 0%",
                apply: |s| {
                    s.dyn_extra = 0.5;
                    s.dyn_knee_or_bias = 0.5;
                    s.dyn_output_db = 0.0;
                    s.fx_mix = 1.0;
                },
            },
            FxPreset {
                name: "Snare Tight & Snap",
                hint: "Mehr Anschlagknall (+35%), kürzeres Nachdröhnen (-35%)",
                apply: |s| {
                    s.dyn_extra = 0.68;
                    s.dyn_knee_or_bias = 0.32;
                    s.dyn_output_db = 0.0;
                    s.fx_mix = 1.0;
                },
            },
            FxPreset {
                name: "Toms Trocknen",
                hint: "Schneidet Raum-Wummern sauber ab (-50% Sustain)",
                apply: |s| {
                    s.dyn_extra = 0.60;
                    s.dyn_knee_or_bias = 0.25;
                    s.dyn_output_db = 0.0;
                    s.fx_mix = 1.0;
                },
            },
        ],
        FxType::StereoExciter => &[
            FxPreset {
                name: "Standard (Init)",
                hint: "Dezente Hochton-Obertöne",
                apply: |s| {
                    s.dyn_extra = 0.35;
                    s.mod_tone_hz = 5500.0;
                    s.fx_mix = 0.65;
                },
            },
            FxPreset {
                name: "Akustikgitarre Glanz",
                hint: "Frischt dumpfe Piezo-Pickups spürbar auf",
                apply: |s| {
                    s.dyn_extra = 0.48;
                    s.mod_tone_hz = 6500.0;
                    s.fx_mix = 0.75;
                },
            },
        ],
        FxType::TubeStage => &[
            FxPreset {
                name: "Standard (Warmth)",
                hint: "Sanfte Trioden-Wärme",
                apply: |s| {
                    s.dyn_extra = 0.35;
                    s.mod_tone_hz = 5000.0;
                    s.dyn_knee_or_bias = 0.58;
                    s.dyn_output_db = 0.0;
                    s.fx_mix = 0.80;
                },
            },
            FxPreset {
                name: "DI Bass Grit",
                hint: "Gibt direkt gespieltem E-Bass Amp-Knurren & Durchsetzung",
                apply: |s| {
                    s.dyn_extra = 0.60;
                    s.mod_tone_hz = 3800.0;
                    s.dyn_knee_or_bias = 0.65;
                    s.dyn_output_db = -1.0;
                    s.fx_mix = 0.85;
                },
            },
        ],
        FxType::SubOctaver => &[
            FxPreset {
                name: "Standard (Init)",
                hint: "Dezente -1 Oktave bei vollem Direct-Signal",
                apply: |s| {
                    s.dyn_extra = 0.28;
                    s.dyn_knee_or_bias = 0.05;
                    s.fx_mix = 1.0;
                },
            },
            FxPreset {
                name: "Subwoofer Kick Boost",
                hint: "Kräftiger Subbauch unterhalb einer dünnen Kick",
                apply: |s| {
                    s.dyn_extra = 0.42;
                    s.dyn_knee_or_bias = 0.15;
                    s.fx_mix = 1.0;
                },
            },
        ],
        FxType::StereoImager => &[
            FxPreset {
                name: "Standard (Neutral 100%)",
                hint: "Unveränderte Stereobreite (WIDTH 50%)",
                apply: |s| {
                    s.dyn_extra = 0.50;
                    s.dyn_knee_or_bias = 0.50;
                    s.dyn_output_db = 0.0;
                },
            },
            FxPreset {
                name: "Keys & Pads Breit",
                hint: "Verbreitert Stereo-Teppiche und räumt die Mitte frei",
                apply: |s| {
                    s.dyn_extra = 0.72;
                    s.dyn_knee_or_bias = 0.50;
                    s.dyn_output_db = 0.0;
                },
            },
        ],
        FxType::Bypass => &[FxPreset {
            name: "Bypass",
            hint: "Unbearbeiteter Durchgang",
            apply: |_| {},
        }],
    }
}

/// Lädt die Standard-Werksvorgabe (Index 0) des aktuell gewählten Effekts.
pub fn apply_fx_default(slot: &mut FxSlot) {
    if let Some(p) = presets_for_fx(slot.fx_type).first() {
        (p.apply)(slot);
    }
}
