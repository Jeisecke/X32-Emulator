use x32_core::FxType;

/// Strukturierter Praxisführer für den FX-Browser und die Detailansicht jedes X32-Effekts.
#[derive(Clone, Copy)]
pub struct FxGuide {
    pub title: &'static str,
    pub heritage: &'static str,
    pub routing_hint: &'static str,
    pub what_it_does: &'static str,
    pub when_to_use: &'static str,
    pub quick_start: &'static str,
    pub pro_tip: &'static str,
    pub search_tags: &'static str,
}

pub fn fx_guide(fx_type: FxType) -> FxGuide {
    match fx_type {
        FxType::HallReverb => FxGuide {
            title: "Hall Reverb",
            heritage: "Inspiriert vom Lexicon 480L Studio-Konzertsaal",
            routing_hint: "Send / Return (FX 1-4 über Bus 13-16)",
            what_it_does: "Simuliert einen großen, dichten Konzertsaal mit weicher, räumlicher Hallfahne und fein verteilten Reflexionen. Hüllt trockene Signale ein, ohne sie künstlich klingen zu lassen.",
            when_to_use: "Balladen-Vocals, Chöre, Streicher, Bläser, Synthesizer, große Akustik-Snares in langsameren bis mittelschnellen Songs.",
            quick_start: "Pre-Delay 25–40 ms | Decay 1.8–2.6 s | Size 0.85 | Mod 25% | Hi Damp 5.5 kHz | Low Cut 140 Hz",
            pro_tip: "Immer den Kanal-Send Post-Fader fahren! Drehe Low Cut hoch (~150 Hz), damit Bass und Kick nicht mit verhallen, und gib 30 ms Pre-Delay, damit der Gesang direkt vor dem Hall steht.",
            search_tags: "hall reverb raum gesang vocal chor ballade streicher konzertsaal 480l",
        },
        FxType::VintageReverb => FxGuide {
            title: "Vintage Reverb",
            heritage: "Emulation des legendären EMT 250 Electronic Reverberator (1976)",
            routing_hint: "Send / Return (FX 1-4)",
            what_it_does: "Der erste bekannte Digitalhall der Welt: extrem musikalisch, transparent und warm mit leichtem Retro-Glanz, der sich nie mit dem Direktsignal beißt.",
            when_to_use: "Universeller Haupt-Hall für Live-Vocals, Snare, Akustikgitarre und Saxophon — der X32-Allrounder für fast jedes Konzert.",
            quick_start: "Pre-Delay 20 ms | Decay 1.5–1.9 s | Size 0.70 | Mod 30% | Hi Damp 6.0 kHz | Low Cut 130 Hz",
            pro_tip: "Wenn ein Mix voll klingt und Hall schnell alles zukleistert, wähle Vintage Reverb mit kurzer Hi-Damp-Einstellung (~5 kHz) — sitzt sofort perfekt im Hintergrund.",
            search_tags: "vintage reverb emt 250 gesang vocal snare gitarre allrounder live hall",
        },
        FxType::PlateReverb => FxGuide {
            title: "Plate Reverb",
            heritage: "Emulation der EMT 140 Stahlplatten-Hallkammer",
            routing_hint: "Send / Return (FX 1-4)",
            what_it_does: "Mechanische Stahlplatten besitzen keine frühen Raumwände — der Hall setzt dicht, hell und seidig sofort ein und trägt Stimmen sowie Snare-Schläge weit nach vorne.",
            when_to_use: "Pop/Rock-Lead-Vocals, Snare Drum, Toms, Percussions und Bläser, wenn direkte Präsenz statt tiefer Distanz gefragt ist.",
            quick_start: "Pre-Delay 12–22 ms | Decay 1.2–2.2 s | Size 0.65 | Mod 20% | Hi Damp 8.5 kHz | Low Cut 160 Hz",
            pro_tip: "Kombiniere einen kurzen Plate Reverb auf der Snare mit einem Hall Reverb auf Vocals, um Schlagzeug und Gesang klar voneinander zu trennen.",
            search_tags: "plate platte emt 140 snare vocal drums pop rock hell",
        },
        FxType::VintageRoom => FxGuide {
            title: "Vintage Room",
            heritage: "Inspiriert vom Quantec QRS Room Simulator",
            routing_hint: "Send / Return (FX 1-4)",
            what_it_does: "Erzeugt glaubwürdige akustische Studio- und Bühnenräume, indem Direktschall und frühe Wandreflexionen natürlich verschmelzen.",
            when_to_use: "Schlagzeug-Kit (Overheads, Toms, Kick-Raum), trockene E-Gitarren-Amps, Bläsersatz und akustische Ensembles.",
            quick_start: "Pre-Delay 5–12 ms | Decay 0.6–1.0 s | Size 0.50 | Mod 15% | Hi Damp 6.5 kHz | Low Cut 120 Hz",
            pro_tip: "Schicke mehrere nahe mikrofonierten Instrumente leicht auf denselben Vintage Room — plötzlich klingen sie, als stünden sie gemeinsam in einem edlen Aufnahmeraum.",
            search_tags: "room raum quantec drums schlagzeug gitarre bläser natur",
        },
        FxType::Ambience => FxGuide {
            title: "Ambience",
            heritage: "Early-Reflection Raumprozessor ohne lange Hallfahne",
            routing_hint: "Send / Return (FX 1-4)",
            what_it_does: "Erzeugt ausschließlich dichte frühe Raumreflexionen (<0.6 s) ohne nachlaufenden Hallschweif — verleiht Tiefe und Stereo-Größe völlig ohne Verwaschen.",
            when_to_use: "In-Ear-Monitoring (IEM, gegen trockenes „Kopf-Gefühl“!), Moderation/Sprache, trockene Studio-Stems und Acoustic-Sets.",
            quick_start: "Pre-Delay 0–8 ms | Decay 0.4–0.6 s | Size 0.45 | Mod 10% | Hi Damp 7.5 kHz | Low Cut 150 Hz",
            pro_tip: "Beim Mischen mit Kopfhörern oder In-Ears wirkt eine trockene Band oft steril: 15% Ambience auf Bus 16 öffnet den Raum spürbar ohne Hallfahne.",
            search_tags: "ambience iem in-ear kopfhörer sprache early reflections trocken raum",
        },
        FxType::GatedReverb => FxGuide {
            title: "Gated Reverb",
            heritage: "80er Jahre Noise-Gated Drum Reverb (AMS RMX16 Stil)",
            routing_hint: "Send / Return (FX 1-4)",
            what_it_does: "Ein dichter, explosiver Raumhall, dessen Hallfahne nach der eingestellten HOLD-Zeit durch ein elektronisches Gate schlagartig abgeschnitten wird.",
            when_to_use: "Druckvolle 80er-Snare, Power-Balladen-Drums, Stand-Toms und große Fill-Ins.",
            quick_start: "Pre-Delay 5 ms | Decay 1.8 s | HOLD 25–40% | Hi Damp 8.0 kHz | Low Cut 140 Hz",
            pro_tip: "Wichtig: HOLD genau so kurz drehen, dass der Hall vor dem nächsten Snare-Schlag abreißt — dann knallt es riesig, ohne dass der Groove verschmiert!",
            search_tags: "gated reverb 80s snare drums toms gate schlagzeug punch",
        },
        FxType::StereoDelay => FxGuide {
            title: "Stereo Delay",
            heritage: "Präzises X32 Dual-Echo mit L/R Cross-Feedback",
            routing_hint: "Send / Return (FX 1-4)",
            what_it_does: "Verzögert linken und rechten Kanal unabhängig voneinander und erlaubt kreuzendes Ping-Pong-Feedback sowie Höhendämpfung jeder Wiederholung.",
            when_to_use: "Lead-Vocals (Slapback oder Viertel/Achtel-Echo), Gitarrensoli, Synth-Melodien — oft sauberer als Hall im lauten Live-Mix!",
            quick_start: "Time L 360 ms | Time R 480 ms | Feedback 28% | Cross FB 18% | Hi Cut 4.2 kHz",
            pro_tip: "Faustformel: 60.000 / Song-BPM = Viertelnote in ms (bei 120 BPM = 500 ms). Links Viertel, Rechts punktierte Achtel (375 ms) klingt sofort breit!",
            search_tags: "stereo delay echo slapback ping pong vocal gitarre tempo bpm",
        },
        FxType::ThreeTapDelay => FxGuide {
            title: "3-Tap Delay",
            heritage: "Rhythmisches Dreifach-Echo (Links / Center-Tap / Rechts)",
            routing_hint: "Send / Return (FX 1-4)",
            what_it_does: "Fügt zwischen linkem und rechtem Echo einen zusätzlichen Mitten-Tap (TAP 3 Faktor) ein, was komplexe rhythmische Groove-Muster erzeugt.",
            when_to_use: "Gitarren-Arpeggios, Dub/Reggae-Snares, atmosphärische Vocal-Throws und Pop-Keys.",
            quick_start: "Time L 400 ms | Time R 530 ms | TAP 3 = 0.50 oder 0.67 | Feedback 35% | Hi Cut 4.5 kHz",
            pro_tip: "Mit TAP 3 = 0.67 (Triole) entstehen rhythmisch lebendige Wiederholungen, die Lücken zwischen Gesangszeilen musikalisch füllen.",
            search_tags: "3-tap triple delay echo rhythmus groove gitarre dub",
        },
        FxType::ModulationDelay => FxGuide {
            title: "Modulation Delay",
            heritage: "Digital Delay mit Chorus-Modulation in der Echofahne",
            routing_hint: "Send / Return (FX 1-4)",
            what_it_does: "Bewegt die Verzögerungszeit der Echos sanft durch einen LFO, wodurch jede Wiederholung weich verstimmt und wie ein altes Bandecho schwebt.",
            when_to_use: "Clean-Gitarren, Balladen-Gesang, Worship/Ambient-Pads und E-Pianos.",
            quick_start: "Time L 380 ms | Time R 510 ms | Feedback 35% | Mod Depth 35–50% | Hi Cut 3.8 kHz",
            pro_tip: "Sobald Mod Depth über 30% steht und Hi Cut bei ca. 3.5 kHz liegt, verschmelzen die Echos unauffällig mit dem Hall.",
            search_tags: "modulation delay tape chorus echo ambient gitarre ballade",
        },
        FxType::DelayChamber => FxGuide {
            title: "Delay + Chamber",
            heritage: "X32 Hybrid-Effekt: Stereo Delay seriell/parallel in Chamber-Hall",
            routing_hint: "Send / Return (FX 1-4 — spart einen kompletten FX-Slot!)",
            what_it_does: "Kombiniert ein Stereo-Echo direkt mit einer warmen Hallkammer (Chamber), sodass die Echos selbst sanft verhallt werden.",
            when_to_use: "Perfekt für kleine Club-Mixes oder wenn nur noch 1 FX-Slot frei ist — klassische Lead-Vocal-Kombination aus Echo + Raum.",
            quick_start: "Time L/R 320/440 ms | Feedback 30% | Decay 1.6 s | Hi Cut 4.5 kHz | Mix 50%",
            pro_tip: "Drehe FX MIX im Effekt auf ca. 45–60%: Links sitzt der Mix näher am reinen Delay, rechts dominiert der weiche Chamber-Hall.",
            search_tags: "delay chamber kombi hybrid vocal hall echo platzsparend",
        },
        FxType::VintageChorus => FxGuide {
            title: "Dimensional Chorus",
            heritage: "Emulation des Roland SDD-320 Dimension D BBD-Chorus",
            routing_hint: "Send / Return oder Stereo-Insert",
            what_it_does: "Analoger Eimerketten-Chorus mit sanften gegenläufigen LFO-Phasen. Verbreitert Signale räumlich, ohne dass man das typische „Eiern“ stark hört.",
            when_to_use: "Backing-Vocals, E-Piano/Keys, cleane Rhythmusgitarren, Fretless/80s-Bass.",
            quick_start: "Rate 0.45–0.75 Hz | Depth 45–65% | Mix 50% (Insert) oder 100% (Send)",
            pro_tip: "Schicke Backing-Vocals leicht auf Dimensional Chorus statt auf viel Hall — sie werden sofort breit und sitzen links/rechts neben der Lead-Stimme.",
            search_tags: "chorus dimension d sdd320 breite backing vocals gitarre keys piano",
        },
        FxType::StereoFlanger => FxGuide {
            title: "Stereo Flanger",
            heritage: "Klassischer Kammfilter-Jet-Sweep Flanger",
            routing_hint: "Insert oder Send / Return",
            what_it_does: "Kombiniert das Signal mit einer extrem kurz verzögerten (0.6–7 ms) Kopie — es entstehen wandernde Kammfilter-Auslöschungen bis zum Jet-Triebwerk.",
            when_to_use: "Spezialeffekte auf E-Gitarren, Drum-Overheads in Breaks, Synths oder Psychedelic-Parts.",
            quick_start: "Rate 0.25 Hz | Depth 65% | Feedback 35–65% | Mix 40%",
            pro_tip: "Für sanftes „Wasser-Schimmern“ Feedback niedrig (<25%) halten; für dramatische Rock-Sweeps Feedback auf 65–80% ziehen.",
            search_tags: "flanger jet sweep kammfilter effekt gitarre overheads synth",
        },
        FxType::StereoPhaser => FxGuide {
            title: "Stereo Phaser",
            heritage: "4-Stage Optical Allpass Phaser (70s Vintage Stil)",
            routing_hint: "Insert oder Send / Return",
            what_it_does: "Verschiebt mit 4 Allpass-Stufen gezielt Phasenwinkel quer durch das Spektrum und lässt schwebende Kerben auf und ab wandern.",
            when_to_use: "Funk-Gitarren, Fender Rhodes / Clavinet, fette Synth-Pads und Soli.",
            quick_start: "Rate 0.4 Hz | Depth 60% | Feedback 40% | Sweep Hz 3.2 kHz | Mix 55%",
            pro_tip: "Mit SWEEP HZ bestimmst du, wie hell der Effekt schimmert: tiefere Werte (1.5 kHz) klingen warm-vintagemäßig, hohe brillant und modern.",
            search_tags: "phaser rhodes funk gitarre keys allpass 70er",
        },
        FxType::TremoloPanner => FxGuide {
            title: "Tremolo / AutoPanner",
            heritage: "Analog-Bias LFO Lautstärke- & Panorama-Modulation",
            routing_hint: "Stereo-Insert oder Send",
            what_it_does: "Moduliert rhythmisch die Lautstärke (Tremolo) oder lässt das Signal bei versetztem PAN PHASE rhythmisch zwischen Links und Rechts pendeln.",
            when_to_use: "Wurlitzer/Rhodes, Indie/Surf-Gitarren, Percussions oder effektvolle Vocal-Intros.",
            quick_start: "Rate 2.5–4.5 Hz | Depth 55% | PAN PHASE 0% (Tremolo) / 100% (Auto-Pan) | Mix 85%",
            pro_tip: "PAN PHASE = 100% verwandelt eine steife Keyboard-Fläche sofort in einen hypnotisch durch den Raum wandernden Stereo-Sound.",
            search_tags: "tremolo panner autopan wurlitzer rhodes gitarre lfo",
        },
        FxType::StereoPitch => FxGuide {
            title: "Stereo Pitch Shifter",
            heritage: "Eventide H910/H3000 Micro-Pitch & Harmonizer",
            routing_hint: "Send / Return (Mikro-Detune) oder Insert",
            what_it_does: "Verschiebt die Tonhöhe in Halbtönen (SEMI) und Feinstimmung in Cents (DETUNE) für links/rechts gegensätzlich — ohne die Geschwindigkeit zu ändern.",
            when_to_use: "Berühmter Studio-Trick für fette Rock-Vocals & Lead-Gitarren: SEMI = 0, DETUNE = ±10..15 ct!",
            quick_start: "Semi 0 st | Detune ±12 ct | Mix 100% (Send) / 35% (Insert)",
            pro_tip: "Statt Chorus auf Rock-Stimmen: Pitch Shifter per Send leicht untermischen (+9/-9 ct). Macht die Stimme sofort gigantisch breit ohne „Chorus-Eiern“!",
            search_tags: "pitch shifter harmonizer eventide detune dopplung vocal gitarre oktave",
        },
        FxType::RotarySpeaker => FxGuide {
            title: "Rotary Speaker (Leslie)",
            heritage: "Emulation eines rotierenden Leslie-Orgel-Kabinetts",
            routing_hint: "Insert auf Keys/Orgel/Gitarre",
            what_it_does: "Teilt das Signal bei 800 Hz in Tiefton-Trommel und Hochton-Horn auf, rotiert beide unterschiedlich schnell (Doppler-Effekt) und färbt sanft mit Röhrensättigung.",
            when_to_use: "Hammond B3 / Orgel-Keys, cleane Blues-Gitarren, E-Piano oder kreative Backing-Vocals.",
            quick_start: "Slow/Speed 0.8 Hz (Chorale) oder 5.5 Hz (Tremolo) | Depth 70% | Tube Drive 35% | Mix 90%",
            pro_tip: "Drehe RATE bei Orgel-Soli von ~0.8 Hz hoch auf 5–6 Hz — genau wie beim echten Leslie-Schalter zwischen Slow und Fast!",
            search_tags: "rotary leslie orgel hammond keys gitarre doppler horn",
        },
        FxType::MoodFilter => FxGuide {
            title: "Mood Filter (Moog VCF)",
            heritage: "Analoger 24-dB-Ladder-Synthesizer-Filter mit LFO & Envelope-Follower",
            routing_hint: "Insert auf Bass, Synth, Gitarre oder Bus-Effekt",
            what_it_does: "Resonanter Tiefpass-Filter (Moog-Leiterfilter), der sowohl automatisch vom Spielanschlag (Envelope) als auch rhythmisch vom LFO bewegt wird.",
            when_to_use: "Auto-Wah / Funk-Bass, schwebende Synth-Sweeps, Lo-Fi-Intro-Effekt auf ganzer Band/Drums.",
            quick_start: "Cutoff 650 Hz | Reso 45% | Env Depth 55% | Rate 0.6 Hz | Depth 35% | Mix 85%",
            pro_tip: "Für Funk-Auto-Wah: Depth (LFO) runter auf 10%, Env Depth hoch auf 75% und Reso auf 55% — dann öffnet jeder Anschlag den Filter!",
            search_tags: "mood filter moog vcf wah auto-wah synth bass effekt resonance",
        },
        FxType::UltimoComp => FxGuide {
            title: "Ultimo Compressor (1176LN)",
            heritage: "Emulation des Urei 1176LN Class-A FET-Limiters",
            routing_hint: "Insert (FX 1-8) auf Vocal, Snare, Bass",
            what_it_does: "Ultraschneller FET-Kompressor mit markantem Mitten-Punch, harmonischer Färbung und legendärem 'ALL'-Button-Modus (British Mode).",
            when_to_use: "Rock/Pop Lead-Vocals, druckvolle Snare, Bassgitarre und aggressive Raum-Mikrofone.",
            quick_start: "Input 0..+6 dB | Thresh -12 dB | Ratio 4:1 oder 8:1 | Attack 0.45 | Release 0.70 | Out 0 dB",
            pro_tip: "Beim echten 1176 dreht eine schnellere Attack/Release nach rechts! Probiere auf dem Drum-Room-Bus den Button 'ALL' für explosiven Rock-Sound.",
            search_tags: "ultimo 1176 kompressor fet vocal snare bass rock british all buttons",
        },
        FxType::LeisureComp => FxGuide {
            title: "Leisure Compressor (LA-2A)",
            heritage: "Emulation des Teletronix LA-2A Röhren-Opto-Kompressors",
            routing_hint: "Insert auf Gesang, Bass, Akustikgitarre, Bläser",
            what_it_does: "Sehr weicher, musikalischer Opto-Kompressor mit Program-abhängiger T4-Fotozelle — bügelt Dynamik extrem unauffällig und seidig glatt.",
            when_to_use: "Erste Wahl für gefühlvolle Vocals, runden E-Bass, Akustikgitarre, Cello und Bläser.",
            quick_start: "Peak Red +4..+8 dB | Thresh -12 dB | Mode COMP | Gain +2..+4 dB | Mix 100%",
            pro_tip: "Der Klassiker in der Tontechnik: Erst Kanal-Kompressor/LA-2A für gleichmäßige Lautstärke, dahinter (optional) 1176 für Spitzen-Kontrolle!",
            search_tags: "leisure la-2a opto röhre kompressor vocal gesang bass warm",
        },
        FxType::FairComp => FxGuide {
            title: "Fair Compressor (670)",
            heritage: "Emulation des Fairchild 670 Vari-Mu Röhrenkompressors",
            routing_hint: "Insert auf Subgruppen (Drums, Vocals) oder Main LR",
            what_it_does: "Röhren-Vari-Mu-Kompression passt die Ratio dynamisch weich an das Signal an und verleiht dichten analogen „Mix-Glue“.",
            when_to_use: "Drum-Subgruppe, Vocal-Bus, Stereo-Summe (Main LR) oder Klavier.",
            quick_start: "Input +2 dB | Thresh -10 dB | Bias 5.0 | Time Const 0.45 | Output 0 dB",
            pro_tip: "Auf dem Master-Bus (Main LR) reichen schon 2–3 dB Ausschlag im VU-Meter, um den kompletten Mix spürbar größer und zusammenhängender zu machen.",
            search_tags: "fair fairchild 670 vari-mu bus summe master glue drums",
        },
        FxType::Combinator => FxGuide {
            title: "Combinator (5-Band Multiband)",
            heritage: "X32 5-Band Multiband-Kompressor mit Spectral Balance (SBC)",
            routing_hint: "Insert auf Main LR, Vocal-Bus oder kritischem Live-Bass",
            what_it_does: "Teilt das Spektrum in 5 Bänder (LO / L-M / MID / H-M / HI) und komprimiert jedes unabhängig — fette Bässe pumpen keine Stimmen oder Becken mehr weg.",
            when_to_use: "Live-FOH Main LR (schützt vor wummernden Bässen/stechenden Höhen), schwieriger Slap/Finger-Bass, Broadcast.",
            quick_start: "Thresh -14 dB | Ratio 3.0:1 | Spectral 0.50 | Makeup +2 dB | Mix 100%",
            pro_tip: "Beobachte die 5 GR-Balken! Mit SPECTRAL leicht rechts (>0.55) zähmst du aggressive Präsenzhöhen; leicht links stützt den Bass.",
            search_tags: "combinator multiband kompressor 5-band master main lr bass broadcast",
        },
        FxType::PrecisionLimiter => FxGuide {
            title: "Precision Limiter",
            heritage: "Transparenter Peak- & Mastering-Ceiling-Limiter",
            routing_hint: "Insert am Ende von Main LR / Recording- / Stream-Bus",
            what_it_does: "Fängt harte Pegelspitzen blitzschnell ab und garantiert, dass der Ausgangspegel niemals den gewählten CEILING-Wert überschreitet.",
            when_to_use: "Schutz vor digitalem Clipping bei Live-Livestreams, Mitschnitten oder als Sicherheits-Bremse auf In-Ear-Bussen.",
            quick_start: "Input 0..+3 dB | Thresh -4 dB | Ceiling -0.5 dB | Mix 100%",
            pro_tip: "Im Live-Konzert lieber einen konservativen Ceiling (-0.5 bis -1.0 dB) fahren und kaum dauerhafte GR (>3 dB) erzeugen, sonst verliert der FOH-Sound Dynamik.",
            search_tags: "precision limiter mastering ceiling schutz clipping stream record",
        },
        FxType::DeEsser => FxGuide {
            title: "Dual De-Esser",
            heritage: "Frequenzselektive dynamische Zischlaut-Reduktion",
            routing_hint: "Insert auf Lead-Vocals, Sprache oder Overheads",
            what_it_does: "Überwacht über einen schmalen Detektor ausschließlich den Zisch-Bereich (2.2–11 kHz) und regelt nur dann ein High-Shelf ab, wenn ein scharfes 'S'/'Sch' auftritt.",
            when_to_use: "Unverzichtbar bei hellen Kondensator-Gesangsmikros, Ansteck-/Headset-Mikros und spitzem Blech.",
            quick_start: "Freq 6.2 kHz (Frau ~7 kHz / Mann ~5 kHz) | Thresh -18 dB | Max Cut 8 dB",
            pro_tip: "Wenn die Stimme bei normalen Sätzen dumpf klingt oder lispelt: Threshold wieder leicht anheben und Max Cut auf maximal 6–8 dB begrenzen.",
            search_tags: "deesser de-esser zischlaut sibilance s-laut gesang vocal headset",
        },
        FxType::DualGeq31 => FxGuide {
            title: "Dual GEQ 31",
            heritage: "Klark Teknik DN360 — 2×31-Band 1/3-Oktav-Grafik-EQ",
            routing_hint: "Insert auf Monitor-Bussen (Wedges!) oder Main LR",
            what_it_does: "31 feste Terzband-Filter (20 Hz bis 20 kHz) mit konstanter Güte Q = 4.3. Ideal für schnelle, direkte Eingriffe gegen Rückkopplungen (Feedback) und zur Raumkorrektur.",
            when_to_use: "Bühnenmonitore (Wedges einpfeifen!), PA-Raumeinmessung oder schnelle klangliche Grobkorrektur auf Bussen.",
            quick_start: "Für Monitor-Wedges: L=R LINK ausschalten (DUAL A/B), damit ein Stereo-Slot zwei verschiedene Wedges steuert!",
            pro_tip: "Klicke/ziehe über die Bänder und nutze die Live-RTA-Balken im Hintergrund: Schlägt beim Mikrofon-Test ein Band extrem aus -> genau dort -4 bis -8 dB ziehen!",
            search_tags: "dual geq 31 grafik eq terzband feedback monitor wedge raum korrektur",
        },
        FxType::TruEq31 => FxGuide {
            title: "TruEQ 31 (Proportional-Q)",
            heritage: "Klark Teknik DN370/X32 TruEQ mit musikalischem Proportional-Q",
            routing_hint: "Insert auf Main LR PA oder anspruchsvollen Monitoren",
            what_it_does: "Wie Dual GEQ 31, aber bei kleinen Korrekturen (±3 dB) bleiben die Filter breit und phasenfreundlich; erst bei tiefen Absenkungen (-9..-15 dB) werden sie extrem schmal für chirugische Feedback-Notches.",
            when_to_use: "Als hochwertigerer FOH-System-EQ auf Main LR oder wenn ein Monitor trotz EQ-Eingriff möglichst natürlich klingen muss.",
            quick_start: "Große Raumkorrekturen sanft (±3 dB), Feedback-Frequenzen mutig (-6..-12 dB) — bleibt klanglich viel offener als ein fester GEQ.",
            pro_tip: "Kombiniere TruEQ auf Main LR mit Dual GEQ 31 auf den Bühnenmonitoren — genau so nutzen viele Profis das X32 auf Tour!",
            search_tags: "trueq 31 geq proportional q foh main lr monitor feedback",
        },
        FxType::XtecEq1 => FxGuide {
            title: "XTEC-EQ1 (Pultec EQP-1A)",
            heritage: "Emulation des berühmtesten Passiv-Röhren-EQs der Welt (Pultec EQP-1A)",
            routing_hint: "Insert auf Kick, Bass, Vocals, Akustikgitarre oder Main LR",
            what_it_does: "Passiver Röhrenequalizer mit gleichzeitiger Bass-Anhebung (BOOST) und -Absenkung (ATTEN) sowie glänzendem Höhenband — erzeugt das legendäre, aufgeräumte „Pultec-Low-End“.",
            when_to_use: "Berühmter Pultec-Trick auf Kick & Bass: LO BOOST +5 dB UND LO ATTEN +4 dB bei 60 Hz! Gibt massiven Druck unterhalb von 80 Hz und räumt gleichzeitig den Mulm bei ~120 Hz auf.",
            quick_start: "Lo Freq 60 Hz | Lo Boost +5 dB | Lo Atten 35% | Hi Freq 10–12 kHz | Hi Boost +3 dB",
            pro_tip: "Keine Angst vor gleichzeitigem Boost & Atten auf demselben Bassband — genau diese Kurvenüberlagerung macht diesen EQ seit 1951 berühmt!",
            search_tags: "xtec eq1 pultec eqp-1a bass kick vocal röhre trick",
        },
        FxType::XtecEq5 => FxGuide {
            title: "XTEC-EQ5 (Pultec MEQ-5)",
            heritage: "Emulation des Pultec MEQ-5 Passiv-Mitten-EQs",
            routing_hint: "Insert auf E-Gitarren, Snare, Vocals oder Subgruppen",
            what_it_does: "Spezialist ausschließlich für das kritische Mittenband: verbindet Wärme-Boost unten, sanften Nasen-/Härte-Dip in der Mitte und Präsenz-Boost oben.",
            when_to_use: "Wenn E-Gitarren im Mix beißen, Gesang mehr Mittenkörper braucht oder eine Snare gleichzeitig pfundig (200–300 Hz) und knackig (3–4 kHz) werden soll.",
            quick_start: "Lo Peak 300 Hz (+3 dB) | Mid Dip 1.0 kHz (-3 dB) | Hi Peak 3.0 kHz (+3 dB)",
            pro_tip: "Kombiniere XTEC-EQ1 und XTEC-EQ5 im Studio/Mix-Stil für seidenweiche Summenbearbeitung ohne digitale Härte.",
            search_tags: "xtec eq5 pultec meq-5 mitten gitarre vocal snare wärme",
        },
        FxType::WaveDesigner => FxGuide {
            title: "Wave Designer",
            heritage: "Emulation des SPL Transient Designers",
            routing_hint: "Insert auf Kick, Snare, Toms, Akustikgitarre",
            what_it_does: "Verändert unabhängig vom Signalpegel den ersten Schlagimpuls (ATTACK) und die Ausklangdauer (SUSTAIN), ohne wie ein Kompressor zu pumpen.",
            when_to_use: "Wenn eine Kick zu weich klingt (Attack +30%), eine Snare in halligen Hallen zu lange dröhnt (Sustain -35%) oder Toms trockener werden sollen.",
            quick_start: "Attack +25% | Sustain -25% | Gain 0 dB | Mix 100%",
            pro_tip: "Im Live-Konzert ist SUSTAIN negativ (-20 bis -45%) ein Geheimwaffe gegen dröhnende Standtoms — wirkt wie ein supermusikalisches Gate!",
            search_tags: "wave designer spl transient attack sustain kick snare toms drums",
        },
        FxType::StereoExciter => FxGuide {
            title: "Stereo Exciter",
            heritage: "Emulation des Aphex Aural Exciter Typ C",
            routing_hint: "Insert oder Send auf dumpfen Spuren / Konserve / Akustikgitarre",
            what_it_does: "Erzeugt in hohen Frequenzen harmonische Obertöne hinzu — bringt Brillanz und Luftigkeit zurück, wo ein normaler EQ nur Zischen anheben würde.",
            when_to_use: "Stumpfe Akustikgitarren, veraltete MP3-Backingtracks, entfernte Chöre oder matte Subgruppen.",
            quick_start: "Drive 25–40% | Tone 4.5–7.0 kHz | Mix 50–80%",
            pro_tip: "Immer wieder kurz auf Bypass schalten: Sobald man den Effekt direkt „hört“, ist es zu viel — man soll nur merken, dass ohne ihn Frische fehlt!",
            search_tags: "exciter aphex brillanz obertöne gitarre hell dumpf",
        },
        FxType::TubeStage => FxGuide {
            title: "Tube / Tape Stage",
            heritage: "Analoge Trioden-Röhren- & Bandsättigungsstufe",
            routing_hint: "Insert auf E-Bass, Kick, Vocals oder Subgruppen",
            what_it_does: "Fügt angenehme weiche Übersteuerung (tanh-Kurve + asymmetrischer Bias) hinzu und rundet scharfe digitale Transienten warm ab.",
            when_to_use: "Direct-In (DI) E-Bass ohne echten Verstärker, kalte Digital-Synths, Drums oder Rock-Stimmen.",
            quick_start: "Drive 30–50% | Tone 4.5 kHz | Bias 0..+20% | Output 0 dB | Mix 75%",
            pro_tip: "Ein direkter E-Bass (DI) setzt sich über kleine PA-Boxen plötzlich mühelos durch, wenn Tube Stage ihm sanfte Obertöne um 1–3 kHz mitgibt.",
            search_tags: "tube tape stage röhre sättigung overdrive bass kick wärme analog",
        },
        FxType::SubOctaver => FxGuide {
            title: "Sub Octaver",
            heritage: "Subharmonischer Bass-Synthesizer (-1 & -2 Oktave)",
            routing_hint: "Insert auf Kick Drum, E-Bass, Cajon oder Beatbox",
            what_it_does: "Analysiert die Grundschwingung des Signals und synthetisiert künstlich saubere Sub-Töne exakt eine (-1 OCT) und zwei (-2 OCT) Oktaven darunter.",
            when_to_use: "Dünne Bassdrum in kleinen Clubs oder auf großen Open-Air-Subwoofern für fühlbaren Bauch-Druck.",
            quick_start: "-1 OCT 25% | -2 OCT 0–10% | Direct 100%",
            pro_tip: "-2 OCT nur extrem vorsichtig benutzen und Kanal vorher mit Highpass bei 30 Hz schützen, sonst klaut Sub-Infraschall deinen Endstufen alle Reserven!",
            search_tags: "sub octaver bass kick cajon subwoofer druck tiefbass",
        },
        FxType::StereoImager => FxGuide {
            title: "Stereo Imager",
            heritage: "Mid/Side (M/S) Basisbreiten- & Balance-Prozessor",
            routing_hint: "Insert auf Stereo-Keys, Overheads, FX-Return oder Master",
            what_it_does: "Wandelt L/R in Mitte (M = L+R) und Seite (S = L-R) und skaliert das Seitensignal von Mono (0%) bis extrem breit (200%).",
            when_to_use: "Stereo-Flächen links/rechts aus dem Weg räumen, damit in der Mitte Platz für Lead-Vocal & Kick bleibt — oder ein zu breites Playback einengen.",
            quick_start: "Width 65–80% (130–160% Breite) | Balance Mitte (0) | Output 0 dB",
            pro_tip: "Auf dem TFT-Oben-Links gelegentlich MONO testen: Wenn bei >150% Breite im Mono-Check Gitarren/Keys verschwinden, Width wieder zurücknehmen!",
            search_tags: "stereo imager mid side m/s breite keys pads mono kompatibilität",
        },
        FxType::Bypass => FxGuide {
            title: "Bypass",
            heritage: "Leer-Einschub / Signal läuft unbearbeitet durch",
            routing_hint: "Effekt-Slot inaktiv",
            what_it_does: "Kein Algorithmus aktiv — das Audiosignal wird 1:1 unverändert durchgereicht und verbraucht keine Effekt-Bearbeitung.",
            when_to_use: "Wenn ein Slot frei bleiben soll oder für schnellen Vorher/Nachher-Vergleich.",
            quick_start: "Oben auf '[Effekt wählen]' klicken oder rechts im Display über den Encoder 'Type' einen Effekt laden.",
            pro_tip: "Mit dem Bypass-Vergleich hörst du objektiv, ob ein Effekt den Mix wirklich besser macht oder nur lauter.",
            search_tags: "bypass leer off aus",
        },
    }
}

/// Formatierte Kurz-Übersicht für Hover-Tooltips über Rack-Karten und Titelzeilen.
pub fn fx_overview_tooltip(fx_type: FxType) -> String {
    let g = fx_guide(fx_type);
    format!(
        "{} ({})\n• Einsatz: {}\n• Was macht er: {}\n• Richtwert: {}\n• Tipp: {}",
        g.title, g.heritage, g.when_to_use, g.what_it_does, g.quick_start, g.pro_tip
    )
}

/// Detaillierte Regler-Erklärung ("Was macht er?" + "Wann & wie einstellen?") je Effekt und Parameter.
pub fn fx_param_tooltip(fx_type: FxType, key: &str) -> &'static str {
    match key {
        // --- Globale Rack-Bedienelemente ---
        "MODE_SEND_INSERT" => {
            "BETRIEBSART: SEND/RTN vs. INSERT\n\
             • Was macht das: Bestimmt, ob das Effektgerät parallel (über MixBus 13–16 -> FX Return) oder seriell direkt im Signalweg eines Kanals/Busses arbeitet.\n\
             • Wann SEND/RTN: Ideal für Hall, Delay, Pitch-Doubling & Chorus, damit mehrere Kanäle denselben Raum anteilig mitbenutzen.\n\
             • Wann INSERT: Für Kompressoren, GEQ/TruEQ, Pultec, DeEsser, Limiter & Enhancer direkt in einem Kanal/Bus."
        }
        "BUS_SOURCE" => {
            "FX SEND BUS QUELLE (Bus 13–16)\n\
             • Was macht das: Wählt, welcher der 4 internen Effekt-Send-Busse diesen Slot speist.\n\
             • Praxis: Im gewünschten Kanal unter SENDS den Send-Pegel auf Bus 13–16 (Post-Fader) hochdrehen und den Effekt-Anteil links über den Layer 'FX RTN' dazuregeln."
        }
        "VU_GR" => {
            "ANALOGES GAIN-REDUCTION VU-METER\n\
             • Was macht das: Zeigt in Echtzeit an, um wie viele Dezibel (dB) der Kompressor/Limiter gerade leiser regelt.\n\
             • Ablesen: Nadel ruht rechts bei 0 dB. Je weiter sie nach links ausschlägt (-3, -6, -10 dB), desto stärker arbeitet die Kompression."
        }
        "BAND_METERS" => {
            "5-BAND GAIN-REDUCTION ANZEIGE (LO / L-M / MID / H-M / HI)\n\
             • Was macht das: Zeigt für jedes der 5 Frequenzbänder (Trennfrequenzen 120 Hz, 500 Hz, 2 kHz, 8 kHz) getrennt, wie stark es gerade komprimiert wird.\n\
             • Praxis: Wenn nur LO stark ausschlägt, dröhnt der Bass; schlagen H-M/HI stark aus, sind Stimmen oder Becken dominant."
        }

        // --- REVERB ---
        "PRE DLY" => {
            "PRE-DELAY (0–150 ms)\n\
             • Was macht er: Wartet die eingestellte Zeitspanne nach dem trockenen Ton ab, bevor die erste Hallreflexion einsetzt.\n\
             • Wann & wie benutzen: Bei Lead-Vocals und Snare 15–45 ms einstellen! Unser Ohr trennt dadurch das direkte Wort sauber von der Hallfahne — die Stimme bleibt ganz vorne und trotzdem groß."
        }
        "DECAY" => {
            "DECAY / NACHHALLZEIT (0.3–6.0 s)\n\
             • Was macht er: Bestimmt, wie lange die Hallfahne nachklingt, bis sie um 60 dB abgeklungen ist (RT60).\n\
             • Wann & wie benutzen: Schnelle Up-Tempo Songs: 0.7–1.3 s (sonst matscht es). Mid-Tempo Pop/Rock: 1.4–2.0 s. Balladen: 2.2–3.5 s. Ambient/Pads: >3.5 s."
        }
        "SIZE" => {
            "ROOM SIZE (Raumgröße 0.3–1.3)\n\
             • Was macht er: Skaliert die gedachten Wände und den zeitlichen Abstand der frühen Reflexionen.\n\
             • Wann & wie benutzen: Klein (0.35–0.60) für enge Proberäume und direkte Drums; groß (0.85–1.20) für breite Kathedral- oder Konzertsaal-Tiefe."
        }
        "MOD" => {
            "HALL-MODULATION (0–100%)\n\
             • Was macht er: Verstimmt die internen Hall-Verzögerungsleitungen minimal wie einen leichten Choruseffekt.\n\
             • Wann & wie benutzen: 15–35% bricht metallische Stehwellen im Hall auf und lässt langes Vocal-Reverb weich und samtig schimmern."
        }
        "HOLD" => {
            "GATE HOLD-ZEIT (Gated Reverb 0–100%)\n\
             • Was macht er: Hält den Hall nach dem Anschlag auf voller Lautstärke und schneidet ihn danach sofort hart ab.\n\
             • Wann & wie benutzen: Unbedingt ans Songtempo anpassen! Der Hall muss komplett zu sein, bevor der nächste Schlag (Kick/Snare) folgt — typisch 20–45%."
        }
        "HI DAMP" => {
            "HI DAMP / HÖHENDÄMPFUNG (1–18 kHz)\n\
             • Was macht er: Filtert bei jedem Durchlauf in der Hallschleife die Höhen ab, sodass helle Anteile schneller verklingen als warme Mitten.\n\
             • Wann & wie benutzen: Zischeln S-Laute oder Becken im Hall? Hi Damp auf 4–6.5 kHz runterziehen! Für modernen strahlenden Pop-Plate-Sound weiter öffnen (9–14 kHz)."
        }
        "LOW CUT" => match fx_type {
            FxType::XtecEq1 => {
                "LOW BOOST / ATTEN FREQUENZ (20–120 Hz)\n\
                 • Was macht er: Wählt den Ansatzpunkt des berühmten Pultec-Bassreglers (klassisch 30, 60 oder 100 Hz).\n\
                 • Wann & wie benutzen: 60 Hz für Kick & E-Bass (gibt satten Bauch und räumt um 100 Hz auf); 100 Hz für Gitarren oder warme Stimmen."
            }
            FxType::XtecEq5 => {
                "LOW PEAK FREQUENZ (200–1000 Hz)\n\
                 • Was macht er: Bestimmt das Zentrum der unteren Mittenanhebung des MEQ-5.\n\
                 • Wann & wie benutzen: 200–300 Hz verleiht Snare/Gitarre Fundament; 500–700 Hz füllt dünne Stimmen oder Bläser."
            }
            _ => {
                "LOW CUT / TRITTSCHALLFILTER (20–500 Hz)\n\
                 • Was macht er: Entfernt tiefe Frequenzen vollständig aus dem Hall-Eingang.\n\
                 • Wann & wie benutzen: Live praktisch IMMER auf 110–220 Hz einstellen! Hall unter 120 Hz ist im Raum nur schwammiger Bass-Brei und raubt der Kick Drum jeden Druck."
            }
        },

        // --- DELAY & CHAMBER ---
        "TIME L" => {
            "DELAY TIME LINKS (10–1500 ms)\n\
             • Was macht er: Verzögerungszeit des linken Echos in Millisekunden (Takt-Formel: 60.000 / BPM = 1 Viertelnote).\n\
             • Wann & wie benutzen: 85–130 ms für Rockabilly/Gitarren-Slapback; 300–550 ms für musikalische Live-Vocal-Echos."
        }
        "TIME R" => {
            "DELAY TIME RECHTS (10–1500 ms)\n\
             • Was macht er: Unabhängige Verzögerungszeit rechts.\n\
             • Wann & wie benutzen: Verschieden von TIME L wählen (z. B. 350 ms links und 475 ms rechts = Viertel/punktierte Achtel). Dadurch springt das Echo breit aus den Lautsprechern!"
        }
        "FEEDBACK" => match fx_type {
            FxType::StereoFlanger => {
                "FLANGER FEEDBACK (0–85%)\n\
                 • Was macht er: Führt den Flanger-Ausgang phasenverschoben auf den Eingang zurück und schärft die Kammfilter-Spitzen.\n\
                 • Wann & wie benutzen: 15–30% für sanftes Stereo-Gleiten; 60–80% für den typischen schneidenden Jet-Triebwerk-Sound."
            }
            FxType::StereoPhaser => {
                "PHASER RESONANCE / FEEDBACK (0–85%)\n\
                 • Was macht er: Macht die wandernden Allpass-Kerben tiefer und singender.\n\
                 • Wann & wie benutzen: 25–45% für klassischen Rhodes/Funk-Groove; >65% für spacige Synth-Sweeps."
            }
            FxType::MoodFilter => {
                "VCF RESONANCE (0–85%)\n\
                 • Was macht er: Betont die Frequenzen genau an der Cutoff-Grenze (klassisches Moog-Filter-'Quaken').\n\
                 • Wann & wie benutzen: 20–40% für warmes Filter-Blending; 55–80% für stark sprechende Auto-Wah- und Synth-Bass-Sounds."
            }
            _ => {
                "ECHO FEEDBACK / WIEDERHOLUNGEN (0–88%)\n\
                 • Was macht er: Bestimmt, wie viel Prozent des Echos wieder zurück in den Eingang geschickt werden (= Anzahl der Wiederholungen).\n\
                 • Wann & wie benutzen: 0–10% für einzelnes Slapback; 25–40% für normale Songs (3–4 Wiederholungen); >60% für lange Dub-/Solofahnen."
            }
        },
        "CROSS FB" => {
            "CROSS FEEDBACK / PING-PONG (0–55%)\n\
             • Was macht er: Routet das rechte Echo über Kreuz in den linken Delay-Eingang und umgekehrt.\n\
             • Wann & wie benutzen: Auf 15–40% aufdrehen, damit Echo-Silben lebendig zwischen linker und rechter Box hin- und herspringen."
        }
        "HI CUT" => {
            "HI CUT / ECHO-DÄMPFUNG (0.8–16 kHz)\n\
             • Was macht er: Beschneidet hohe Frequenzen in jeder Wiederholung wie bei alten Bandecho-Geräten.\n\
             • Wann & wie benutzen: Auf 2.5–4.5 kHz stellen! So bleiben die Echos warm im Hintergrund und überdecken nicht die frischen Konsonanten der Live-Stimme."
        }
        "TAP 3" => {
            "CENTER TAP 3 POSITION (0.15–0.95)\n\
             • Was macht er: Platziert ein drittes Echo genau in der Stereo-Mitte als Faktor zwischen 15% und 95% von Time L/R.\n\
             • Wann & wie benutzen: 0.50 (genau halb) oder 0.67 (Triolen-Feeling) erzeugt ein sehr dichtes, grooviges Echobett."
        }
        "MOD DEPTH" => {
            "TAPE / CHORUS MODULATION IM DELAY (0–100%)\n\
             • Was macht er: Moduliert die Tonhöhe der Echofahne sanft wie alternde Tonbandschleifen.\n\
             • Wann & wie benutzen: 25–50% für gefühlvolle Gitarren-Cleanparts und große Balladen-Delays."
        }
        "DLY<>CHM" => {
            "BALANCE DELAY <-> CHAMBER (0–100%)\n\
             • Was macht er: Mischt das Verhältnis zwischen rhythmischem Stereo-Echo (links) und der angeschlossenen Hallkammer (rechts).\n\
             • Wann & wie benutzen: 35–55% liefert den perfekten All-in-One Vocal-Raum für kleine Pulte oder enge FX-Slots."
        }

        // --- MODULATION & ROTARY & MOOD & PITCH ---
        "RATE" => match fx_type {
            FxType::RotarySpeaker => {
                "ROTOR-GESCHWINDIGKEIT SLOW <-> FAST (0.08–8.0 Hz)\n\
                 • Was macht er: Steuert die Drehgeschwindigkeit von Hochton-Horn und Tiefton-Trommel.\n\
                 • Wann & wie benutzen: 0.5–1.1 Hz = gemütliches 'Chorale' (Fläche); 4.5–6.5 Hz = intensives 'Tremolo' (Orgel-Solo & Höhepunkte!)."
            }
            FxType::TremoloPanner => {
                "LFO-MODULATIONSTEMPO (0.08–8.0 Hz)\n\
                 • Was macht er: Gibt das Tempo der Lautstärke- oder Panorama-Bewegung vor.\n\
                 • Wann & wie benutzen: 1.5–3 Hz für ruhige E-Piano-Akkorde; 4–7 Hz für schnelles Surf-/Rock-Tremolo."
            }
            _ => {
                "LFO-GESCHWINDIGKEIT (0.08–8.0 Hz)\n\
                 • Was macht er: Bestimmt, wie schnell sich Chorus-, Flanger- oder Phaser-Kurve bewegen.\n\
                 • Wann & wie benutzen: Langsam (0.2–0.7 Hz) für unauffällige Breite; schnell (>2 Hz) für deutliche Effektschwingung."
            }
        },
        "DEPTH" => match fx_type {
            FxType::RotarySpeaker => {
                "DOPPLER- & STEREO-TIEFE (0–100%)\n\
                 • Was macht er: Regelt die Intensität von Tonhöhen-Doppler und Raum-Panning des rotierenden Horns.\n\
                 • Wann & wie benutzen: 55–80% für authentischen Holz-Kabinett-Charakter; darunter für dezentere E-Pianos."
            }
            _ => {
                "MODULATIONS-TIEFE (0–100%)\n\
                 • Was macht er: Wie stark der LFO die Tonhöhe, Filterfrequenz oder Lautstärke auslenkt.\n\
                 • Wann & wie benutzen: 30–55% veredelt Instrumente musikalisch; >75% für markante Spezial-Effekte."
            }
        },
        "PAN PHASE" => {
            "STEREO PAN PHASE (0–100%)\n\
             • Was macht er: Verschiebt den Takt zwischen linkem und rechtem Kanal.\n\
             • Wann & wie benutzen: 0% = klassisches Mono-Tremolo (beide Seiten gleichzeitig leiser/lauter). 100% = Auto-Panner (Signal wandert durchs Panorama)."
        }
        "SWEEP HZ" => {
            "PHASER OBERSCHWELLE (0.8–6 kHz)\n\
             • Was macht er: Höchster Frequenzpunkt des Phaser-Sweeps.\n\
             • Wann & wie benutzen: 1.5–2.5 kHz klingt warm-retro; 3.5–5.5 kHz für strahlende Funk-Gitarren."
        }
        "CUTOFF" => {
            "VCF FILTER CUTOFF (80 Hz – 12 kHz)\n\
             • Was macht er: Grundfrequenz des 24-dB-Tiefpasses — oberhalb werden Obertöne steil abgeschnitten.\n\
             • Wann & wie benutzen: 250–700 Hz für Auto-Wah-Startpunkt oder dumpfen Radio/Club-Intro-Effekt; per ENV/LFO wandert er dynamisch aufwärts."
        }
        "ENV DEPTH" => {
            "ENVELOPE FOLLOWER EMPFINDLICHKEIT (0–100%)\n\
             • Was macht er: Je lauter der Spieler anschlägt, desto weiter reißt der Filter nach oben auf (Auto-Wah!).\n\
             • Wann & wie benutzen: Für Funk-Bass oder Synthesizer auf 50–85% drehen; bei reinem LFO-Filter-Sweep auf 0% lassen."
        }
        "SEMI" => {
            "HALBTON-VERSCHIEBUNG (-12 bis +12 st)\n\
             • Was macht er: Transponiert die Tonhöhe in festen Halbtonschritten.\n\
             • Wann & wie benutzen: 0 st für unmerkliches Vocal-Doubling (nur DETUNE nutzen); +12/-12 st für fette Oktav-Layer; +7 für Quinte."
        }
        "DETUNE" => {
            "MICRO-DETUNE FEINSTIMMUNG (-50 bis +50 ct)\n\
             • Was macht er: Verstimmt Links nach oben und Rechts nach unten in Hundertstel-Halbtönen (Cents).\n\
             • Wann & wie benutzen: ±8 bis ±16 ct (bei SEMI = 0) sorgt bei Lead-Vocals & Gitarren für extrem breiten Studio-Klang ohne halligen Matsch."
        }

        // --- DYNAMICS FX & XTEC ---
        "INPUT" => match fx_type {
            FxType::UltimoComp => {
                "INPUT DRIVE (-12 bis +24 dB)\n\
                 • Was macht er: Beim 1176 ist der Threshold fest — je höher INPUT, desto stärker drückt das Signal in die FET-Begrenzung.\n\
                 • Wann & wie benutzen: Hochdrehen, bis im VU-Meter bei Spitzen -5 bis -10 dB GR stehen; danach mit OUTPUT die Lautstärke ausgleichen."
            }
            FxType::FairComp => {
                "VARI-MU INPUT (-12 bis +20 dB)\n\
                 • Was macht er: Steuert die Ansteuerung der Röhren-Regelstufe.\n\
                 • Wann & wie benutzen: So einstellen, dass auf der Summe musikalische 2–4 dB GR arbeiten."
            }
            FxType::PrecisionLimiter => {
                "INPUT PUSH (-12 bis +24 dB)\n\
                 • Was macht er: Erhöht den Pegel vor dem Limiter für mehr Durchschnitts-Lautheit.\n\
                 • Wann & wie benutzen: Vorsichtig anheben (+1 bis +4 dB) — sobald die GR dauerhaft >6 dB steht, wird das Signal flach."
            }
            FxType::XtecEq1 => {
                "LOW BOOST (0..+12 dB)\n\
                 • Was macht er: Breite, seidige Röhrentiefbass-Anhebung bei der gewählten LOW CUT/BOOST Frequenz.\n\
                 • Wann & wie benutzen: Zusammen mit LO ATTEN auf Kick & E-Bass auf +3..+7 dB drehen -> maximaler Druck ohne Mulm!"
            }
            FxType::XtecEq5 => {
                "LOW PEAK (+0..+10 dB)\n\
                 • Was macht er: Hebt die unteren Mitten (200–1000 Hz) musikalisch an.\n\
                 • Wann & wie benutzen: Gibt dünnen Gitarren, Snares oder Stimmen sofort Brustvolumen und analoge Wärme."
            }
            _ => "INPUT GAIN: Pegel vor dem Effektprozessor.",
        },
        "PEAK RED" => {
            "PEAK REDUCTION (-12 bis +24 dB)\n\
             • Was macht er: Steuert wie beim Original-LA-2A die Helligkeit der Leuchtfolie auf der optischen Fotozelle (mehr = stärkere Kompression).\n\
             • Wann & wie benutzen: Auf Vocals oder Bass drehen, bis die Nadel gleichmäßig zwischen -3 und -7 dB schwingt."
        }
        "THRESH" => match fx_type {
            FxType::DeEsser => {
                "DE-ESSER THRESHOLD (-42 bis 0 dB)\n\
                 • Was macht er: Pegelschwelle speziell im S-Laut-Detektorband.\n\
                 • Wann & wie benutzen: Herunterziehen, bis NUR bei scharfen 'S', 'Z' und 'Sch'-Lauten Gain Reduction ausschlägt, aber nicht bei normalen Vokalen."
            }
            FxType::Combinator => {
                "GLOBALER THRESHOLD (-36 bis 0 dB)\n\
                 • Was macht er: Arbeitsschwelle für alle 5 Frequenzbänder gemeinsam.\n\
                 • Wann & wie benutzen: Für Live-Master/Subgruppen auf 1–4 dB moderate GR in den Balken achten."
            }
            _ => {
                "THRESHOLD (Schwellwert)\n\
                 • Was macht er: Ab dieser Lautstärke beginnt die Dynamikreduktion.\n\
                 • Wann & wie benutzen: Tiefer setzen = gleichmäßiger, dichter; höher = fängt nur laute Ausreißer ab."
            }
        },
        "MID DIP" => {
            "MID DIP (0 bis -10 dB)\n\
             • Was macht er: Senkt exakt die gewählte kritische Mittenfrequenz ab.\n\
             • Wann & wie benutzen: Um 400–800 Hz gegen „pappige“ Karton-Resonanzen oder bei 1.5–2.5 kHz gegen schneidende E-Gitarren-Härte ziehen."
        }
        "LO ATTEN" => {
            "LOW ATTENUATION (Pultec Bass-Absenkung 0..100%)\n\
             • Was macht er: Senkt oberhalb der gewählten Low-Frequenz leicht ab — dadurch entsteht der berühmte „Pultec-Trick“ (Boost + Dip gleichzeitig!).\n\
             • Wann & wie benutzen: Bei gleichzeitigem LOW BOOST auf 25–45% drehen: extrem fetter Subbass bei völlig aufgeräumtem Oberbass!"
        }
        "HI ATTEN" => {
            "HIGH ATTENUATION (10 kHz Höhenabsenkung 0..100%)\n\
             • Was macht er: Rundet harte digitale Schärfe oberhalb von 10 kHz mit passivem Röhrenfilter weich ab.\n\
             • Wann & wie benutzen: Ideal bei schrillen Becken, scharfen digitalen Synthesizern oder spitzen Gesangsmikros."
        }
        "BANDWIDTH" => {
            "HIGH BOOST BANDWIDTH (Schmal <-> Breit)\n\
             • Was macht er: Bestimmt die Güte (Q) der Pultec-Höhenanhebung.\n\
             • Wann & wie benutzen: Links (schmal/spitz) für gezieltes Herausarbeiten von Gitarren-Pick oder Snare-Teppich; rechts (breit/seidig) für Gesang & Master."
        }
        "HIGH FREQ" => {
            "HIGH PEAK FREQUENZ (1.5–5.0 kHz / 3–16 kHz)\n\
             • Was macht er: Zielbereich für die seidige Höhenanhebung.\n\
             • Wann & wie benutzen: Auf Vocals 10–12 kHz für teuren Studio-Glanz ('Air'); auf Akustikgitarre/Snare 4–8 kHz für Klarheit."
        }
        "MID FREQ" => {
            "MID DIP FREQUENZ (200 Hz – 7 kHz)\n\
             • Was macht er: Zentrum der Mittenabsenkung im XTEC-EQ5.\n\
             • Wann & wie benutzen: Zwischen 400 Hz (Mulm) und 2.5 kHz (Beiß-Frequenzen) durchsweepen, bis das Signal offen und angenehm atmet."
        }
        "ATTACK" => match fx_type {
            FxType::WaveDesigner => {
                "TRANSIENT ATTACK (-100% bis +100%)\n\
                 • Was macht er: Formt direkt das erste Anschlag-Ereignis jedes Tons, egal wie laut er gespielt wird.\n\
                 • Wann & wie benutzen: +20..+50% holt Kick-Klick und Snare-Knall ohne EQ nach vorn; negative Werte nehmen zu harten Attack (z. B. spitzes Plektrum) zurück."
            }
            _ => {
                "1176 ATTACK (0.0 .. 1.0)\n\
                 • Was macht er: Regelt die Einschwinggeschwindigkeit der FET-Schaltung (höher = noch schneller).\n\
                 • Wann & wie benutzen: Mittlere Stellung (0.3–0.5) lässt Schlagzeug-/Vocal-Transienten atmen; voll aufgedreht macht die Stimme extrem kompakt und fest."
            }
        },
        "SUSTAIN" => {
            "TRANSIENT SUSTAIN (-100% bis +100%)\n\
             • Was macht er: Hebt die Ausklangphase an (+) oder kürzt dröhnenden Raum/Nachklang radikal ab (-).\n\
             • Wann & wie benutzen: -25 bis -60% auf Stand-Toms und Snare wirkt besser als ein hartes Gate — Drums werden blitzsauber und trocken!"
        },
        "RELEASE" => {
            "RELEASE (0.0 .. 1.0)\n\
             • Was macht er: Wie schnell der Kompressor nach einer Spitze wieder aufmacht.\n\
             • Wann & wie benutzen: Schneller (0.6–0.9) bringt Energie und Präsenz in Live-Vocals; langsamer (0.2–0.4) vermeidet Pumpen bei Bass & akustischem Spiel."
        },
        "TIME CONST" => {
            "FAIRCHILD TIME CONSTANT (0.0 .. 1.0)\n\
             • Was macht er: Kombiniert Attack/Release von flinkem Peak-Catching bis zum seidenweichen Summen-Leveling.\n\
             • Wann & wie benutzen: Auf dem Main- oder Drum-Bus Werte um 0.3–0.55 testen, bis der Groove richtig „atmet“."
        },
        "BIAS" => match fx_type {
            FxType::TubeStage => {
                "RÖHREN-BIAS (-100% bis +100%)\n\
                 • Was macht er: Arbeitspunkt der Triodenröhre (symmetrisch vs. asymmetrisch).\n\
                 • Wann & wie benutzen: Leicht aus der Mitte gedreht erzeugt warme, ungeradzahlige & geradzahlige Röhrenoobtöne für druckvollen Bass/Gesang."
            }
            _ => {
                "VARI-MU DC BIAS (2..16)\n\
                 • Was macht er: Ändert Knie-Härte und Kompressionsstärke des Fairchild 670.\n\
                 • Wann & wie benutzen: Kleinere Werte (3–6) für dezentes Master-Glue; höhere (10–14) für kräftigen Drum-Bus-Charakter."
            }
        },
        "SPECTRAL" => {
            "SPECTRAL BALANCE CONTROL (-100% bis +100%)\n\
             • Was macht er: Gewichtet die Bänder des Combinators — verschiebt den tonalen Fokus zwischen Bass und Höhen.\n\
             • Wann & wie benutzen: Steht ein Saal basslastig? Leicht links/rechts ausbalancieren, bis der Gesamtsound aus den Bässen heraus aufgeräumt klingt."
        },
        "CEILING" => {
            "LIMITER OUTPUT CEILING (-12.0 bis 0.0 dB)\n\
             • Was macht er: Harte digitale Obergrenze — kein Sample am Ausgang darf lauter werden.\n\
             • Wann & wie benutzen: Für Aufnahme, Stream & Schutz von PA-Systemen immer auf -0.3 bis -1.0 dB lassen."
        },
        "OUTPUT" | "GAIN" | "MAKEUP" => {
            "OUTPUT / MAKEUP GAIN (-12 bis +18 dB)\n\
             • Was macht er: Gleicht die Lautstärke nach der Effekt- oder Kompressor-Bearbeitung aus.\n\
             • Wann & wie benutzen: Unbedingt auf gleiche gefühlte Lautstärke wie im Bypass abgleichen — nur so hörst du ehrlich, ob die Bearbeitung hilft!"
        },
        "RATIO" => {
            "MULTIBAND RATIO (1.2 bis 10.0:1)\n\
             • Was macht er: Regelverhältnis für alle 5 Frequenzbänder.\n\
             • Wann & wie benutzen: 2.0–3.5:1 für natürliche Summenbearbeitung; 5.0–8.0:1 für maximal kompaktes Broadcast-Master."
        },
        "RATIO_4" => "4:1 — Der goldene Standard des 1176: knackig und musikalisch für Lead-Vocals, Bass & Akustikgitarre.",
        "RATIO_8" => "8:1 — Stramme, präsente Rock-Kompression für durchsetzungsstarke Stimmen & Snare.",
        "RATIO_12" => "12:1 — Harte Spitzenkontrolle für extrem dynamische Sänger oder Bass-Slaps.",
        "RATIO_20" => "20:1 — Schneller FET-Limiter gegen unkontrollierte Lautstärkesprünge.",
        "RATIO_ALL" => "ALL BUTTONS IN ('British Mode') — Alle 4 Tasten gleichzeitig gedrückt! Erzeugt aggressives Pumpen, Crunch und explosive Raum-Energie (perfekt für Drum-Room & Rock-Snare!).",
        "MODE_LIMIT" => {
            "LA-2A MODUS: COMP (3:1) vs. LIMIT (10:1+)\n\
             • Was macht er: Schaltet die optische Zelle auf stärkere Peak-Begrenzung um.\n\
             • Wann & wie benutzen: COMP für flüssige Stimmführung; LIMIT als musikalische Sicherheitsbremse bei starken Schreiern/Bläsern."
        }
        "FREQ" => {
            "DE-ESSER ZIELFREQUENZ (2.2–11 kHz)\n\
             • Was macht er: Frequenzband, auf das der Zischlaut-Detektor hört.\n\
             • Wann & wie benutzen: Männerstimmen meist 4.5–5.8 kHz; Frauenstimmen 6.0–8.0 kHz; scharfe Overheads 8–10 kHz."
        }
        "MAX CUT" => {
            "MAXIMALER S-CUT (1–18 dB)\n\
             • Was macht er: Begrenzt die maximale Absenkung im Höhenband.\n\
             • Wann & wie benutzen: Auf 6–10 dB begrenzen, damit starke Zischlaute gezähmt werden, aber niemand künstlich lispelt."
        }

        // --- GEQ & TRUEQ ---
        "L=R LINK" => {
            "STEREO LINK (L=R LINK vs. DUAL A/B)\n\
             • Was macht er: Koppelt linken und rechten 31-Band-EQ synchron.\n\
             • Wann & wie benutzen: AN (L=R) für Stereo-Summe (Main LR) oder Stereo-In-Ears. AUS (DUAL A/B), wenn Seite A Monitor 1 und Seite B Monitor 2 unabhängig entzerrt!"
        }
        "EDIT CH" => {
            "DUAL A/B KANAL-UMSCHALTER\n\
             • Was macht er: Schaltet die 31 Regler bei getrenntem Dual-Betrieb zwischen Kanal A (Wedge 1) und Kanal B (Wedge 2) um."
        }
        "FLAT" => {
            "FLAT 0 dB RESET\n\
             • Was macht er: Stellt alle 31 Fader des aktuellen Kanals sofort auf neutral 0.0 dB zurück — perfekter Startpunkt bei neuem Bühnenaufbau."
        }

        // --- ENHANCER / SUB / IMAGER ---
        "DRIVE" => match fx_type {
            FxType::StereoExciter => {
                "HARMONICS DRIVE (0–100%)\n\
                 • Was macht er: Mischt künstlich generierte Brillanz-Obertöne hinzu.\n\
                 • Wann & wie benutzen: 20–40% verleiht dumpfen Spuren Glanz — im Blindtest so weit zurückdrehen, dass es frisch statt schrill klingt."
            }
            FxType::RotarySpeaker => {
                "LESLIE TUBE DRIVE (0–100%)\n\
                 • Was macht er: Fährt den virtuellen Orgel-Röhrenamp an.\n\
                 • Wann & wie benutzen: 15–35% für klassischen warmen Hammond-Schmutz; >60% für Rock-Orgel (Deep Purple Stil!)."
            }
            _ => {
                "TUBE / TAPE DRIVE (0–100%)\n\
                 • Was macht er: Grad der analogen Röhrensättigung & Kompression.\n\
                 • Wann & wie benutzen: 25–55% auf DI-Bass, Kick oder Drum-Bus sorgt für mehr subjektiven Druck bei gleichem Peak-Pegel."
            }
        },
        "TONE" => {
            "KLANGFARBE / EINSATZFREQUENZ (1.2–12 kHz)\n\
             • Was macht er: Wählt den Frequenzschwerpunkt für Oberton-Glanz bzw. Sättigungs-Dämpfung.\n\
             • Wann & wie benutzen: Tiefer (2.5–4 kHz) für bissige Mitten-Präsenz; höher (7–11 kHz) für seidigen Höhen-Glanz."
        }
        "-1 OCT" => {
            "SUBHARMONISCHE -1 OKTAVE (0–100%)\n\
             • Was macht er: Synthetisiert einen fetten Sub-Ton eine Oktave unter dem Signal.\n\
             • Wann & wie benutzen: Sparsam (15–35%) auf Kick Drum oder E-Bass mischen — wirkt nur mit echten Subwoofern!"
        }
        "-2 OCT" => {
            "ULTRA-TIEF -2 OKTAVE (0–100%)\n\
             • Was macht er: Generiert eine zweite noch tiefere Sub-Oktave (<40 Hz).\n\
             • Wann & wie benutzen: Extrem vorsichtig (0–15%), da kleine Tops und Endstufen sonst sofort ins Clipping fahren!"
        }
        "DIRECT" => {
            "DIRECT SIGNAL ANTEIL (0–100%)\n\
             • Was macht er: Pegel des Originalsignals neben dem Sub-Synthesizer.\n\
             • Wann & wie benutzen: Im Insert auf 100% lassen; bei reinem Sub-Effektweg (Send) auf 0% drehen."
        }
        "WIDTH" => {
            "STEREO-BREITE M/S (0–200%)\n\
             • Was macht er: Skaliert das Seitensignal: 0% = komplett Mono, 50% = neutral (100% Original), 100% = doppelte Breite (200%).\n\
             • Wann & wie benutzen: Keys & Pads etwas breiter (60–80%) ziehen, um die Mitte für Gesang frei zu machen."
        }
        "BALANCE" => {
            "L/R STEREO-BALANCE\n\
             • Was macht er: Verlagert die Stereomitte feinfühlig nach links oder rechts.\n\
             • Wann & wie benutzen: Zum exakten Zentrieren leicht ungleicher Stereo-Overheads oder Keyboards."
        }
        "MIX" => {
            "DRY / WET MIX (0–100%)\n\
             • Was macht er: Mischt trockenes Original (0%) und bearbeitetes Effektsignal (100%).\n\
             • Goldene Regel: Im SEND/RETURN-Modus immer auf 100% lassen (Sonst gibt es Phasen-Kammfilter im Kanal)! Im INSERT nach Geschmack (20–80%) mischen."
        }

        _ => "Regler des aktiven X32-FX-Moduls (Ziehen / Scrollen, Shift = Fein, Doppelklick = Standardwert).",
    }
}

/// Praxis-Tooltip für jedes einzelne der 31 ISO-Terzbänder des Dual GEQ / TruEQ.
pub fn geq_band_tooltip(freq_hz: f32) -> &'static str {
    if freq_hz <= 63.0 {
        "Sub-Bass (20–63 Hz): Rumpeln, Wind & Sub-Schub. Live unter 35–40 Hz meist rausziehen (spart Endstufen-Leistung!), bei Bedarf um 50–63 Hz leicht stützen."
    } else if freq_hz <= 160.0 {
        "Bass / Fundament (80–160 Hz): Kick-Punch & E-Bass-Wärme. Dröhnt der Raum oder Wedge? Oft hilft genau bei 100–125 Hz ein Cut von -3 bis -6 dB."
    } else if freq_hz <= 500.0 {
        "Untere Mitten / Mulm (200–500 Hz): Häufigster Bereich für 'pappigen' oder wummernden Monitor-Klang. Bei 250–400 Hz schmal absenken bringt sofort Klarheit!"
    } else if freq_hz <= 1600.0 {
        "Mitten / Stimme (630 Hz – 1.6 kHz): Körper von Gesang, Gitarre & Snare. Kritisch für 'Telefon/Nasal'-Klang und typische Monitor-Feedbacks bei 800 Hz – 1.25 kHz."
    } else if freq_hz <= 5000.0 {
        "Präsenz / Feedback-Hotspot (2–5 kHz): Sprachverständlichkeit — gleichzeitig der häufigste Pfeifbereich auf Bühnenmonitoren (besonders 2.5, 3.15 und 4 kHz)!"
    } else if freq_hz <= 10000.0 {
        "Brillanz / Schärfe (6.3–10 kHz): S-Laute und scharfe Hochtöner. Bei pfeifendem Kondensatormikro oder beißendem Horn genau dort sanft dämpfen."
    } else {
        "Air / Superhochton (12.5–20 kHz): Luftigkeit über der PA. Auf lauten Monitoren meist leicht -2 bis -4 dB absenken für extra Feedback-Reserve."
    }
}
