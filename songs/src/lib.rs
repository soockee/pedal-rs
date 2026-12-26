//! Which knobs to turn for which song. Only data: the effects and the pedal do not know it.
//!
//! Interviews and gear lists tell which effects Justin Chancellor uses where, but almost never
//! how the knobs stand. So the values here are starting points: change them by ear.

use effects::Knob::{self, *};
use effects::Settings;

pub struct Song {
    pub name: &'static str,
    /// What is known about its sound, and what is only a guess.
    pub about: &'static str,
    pub sections: &'static [Section],
}

pub struct Section {
    pub name: &'static str,
    /// Later knobs win over earlier ones.
    sound: &'static [&'static [(Knob, f32)]],
}

impl Section {
    pub fn settings(&self) -> Settings {
        Settings::with(&self.sound.concat())
    }
}

const fn section(name: &'static str, sound: &'static [&'static [(Knob, f32)]]) -> Section {
    Section { name, sound }
}

/// The bass itself with a little dirt. The tone is the one measured on the main riff of Schism:
/// hardly any middle and a strong peak at 2500 Hz.
const CLEAN: &[(Knob, f32)] = &[
    (Cutoff, 2550.0),
    (Resonance, 1.0),
    (Bass, 5.0),
    (Middle, -9.0),
    (Treble, 7.0),
    (Clean, 0.8),
    (Effects, 0.4),
    (Fuzz, 0.25),
];
/// The second amp with full distortion and the same tone. The clean amp keeps the low end.
/// Made up, so no song has it as a section of its own.
const HEAVY: &[(Knob, f32)] = &[
    (Cutoff, 2550.0),
    (Resonance, 1.0),
    (Bass, 5.0),
    (Middle, -9.0),
    (Treble, 7.0),
    (Clean, 0.6),
    (Effects, 0.7),
    (Fuzz, 0.7),
];
/// Undoes that tone, for sections that need the middle: a wah has nothing to move without it.
const MIDDLE_UP: &[(Knob, f32)] = &[
    (Cutoff, 5000.0),
    (Resonance, 0.0),
    (Bass, 0.0),
    (Middle, 5.0),
    (Treble, 0.0),
];
/// The BF-2 as the MusicStrive guide sets it for Forty Six & 2: resonance and depth in the
/// middle, a slow rate. The chorus stays on next to it.
const FLANGED: &[(Knob, f32)] = &[
    (Effects, 0.7),
    (Clean, 0.5),
    (FlangerDepth, 0.7),
    (FlangerFeedback, 0.5),
    (FlangerRate, 0.25),
    (Chorus, 0.3),
];
/// Measured on the intro of Forty Six & 2: deep, hardly any middle, a peak near 2500 Hz.
const FORTY_SIX: &[(Knob, f32)] = &[
    (Cutoff, 3400.0),
    (Resonance, 0.85),
    (Deep, 8.0),
    (Bass, 2.5),
    (Middle, -11.0),
    (Treble, 4.0),
    (Fuzz, 0.4),
    (Bite, 4800.0),
    (Clean, 0.0),
    (Effects, 1.0),
    (Gate, 0.75),
];
/// Measured on the main riff of Pneuma: very deep, a peak near 2300 Hz, almost no distortion.
const PNEUMA: &[(Knob, f32)] = &[
    (Cutoff, 2350.0),
    (Resonance, 0.95),
    (Deep, 9.5),
    (Bass, 9.5),
    (Middle, -9.0),
    (Treble, -4.0),
    (Fuzz, 0.06),
    (Bite, 4500.0),
    (Clean, 0.0),
    (Effects, 1.0),
    (Volume, 0.4),
];
/// Only the chorus. The amounts are a guess.
const CHORUS: &[(Knob, f32)] = &[(Effects, 0.7), (Clean, 0.5), (Chorus, 0.6)];
const OCTAVE_UP: &[(Knob, f32)] = &[
    (Effects, 0.7),
    (PitchSteps, 12.0),
    (PitchLevel, 0.7),
    (PitchDry, 0.7),
];
const FIFTH_UP: &[(Knob, f32)] = &[
    (Effects, 0.7),
    (PitchSteps, 7.0),
    (PitchLevel, 0.7),
    (PitchDry, 0.8),
];

/// The first one is for free playing.
pub const SONGS: &[Song] = &[
    Song {
        name: "Own sound",
        about: "Switch the effects and turn the knobs as you like.",
        sections: &[section(
            "Board",
            &[&[
                (Clean, 0.5),
                (Effects, 0.7),
                (Fuzz, 0.5),
                (TremoloDepth, 0.8),
                (DelayLevel, 0.4),
                (FlangerDepth, 0.7),
            ]],
        )],
    },
    Song {
        name: "Schism",
        about: "Main riff was tuned on a real bass, picked hard near the bridge, and chosen by ear next to the recording. Played softly it is duller. Intro chords are measured with a calculated bass. Octave up is a guess.",
        sections: &[
            section(
                "Main riff",
                // Mostly the bass itself: an even clean amp, and beside it a little drive with chorus.
                &[&[
                    (Compress, 0.68),
                    (Deep, 11.0),
                    (Bass, 6.0),
                    (Middle, -1.0),
                    (Treble, 8.5),
                    (Presence, 1.0),
                    (PresenceAt, 2250.0),
                    (Cutoff, 4680.0),
                    (Resonance, 0.24),
                    (Clean, 1.0),
                    (Effects, 0.37),
                    (Fuzz, 0.29),
                    (Split, 150.0),
                    (Bite, 4500.0),
                    (Chorus, 0.26),
                    (RoomLevel, 0.35),
                    (Volume, 0.52),
                ]],
            ),
            section("Octave up", &[CLEAN, MIDDLE_UP, OCTAVE_UP]),
            section(
                "Intro chords",
                &[&[
                    (Cutoff, 2650.0),
                    (Resonance, 0.35),
                    (Deep, 9.5),
                    (Bass, -3.5),
                    (Middle, -3.0),
                    (Treble, 5.0),
                    (Fuzz, 0.25),
                    (Bite, 1000.0),
                    (Clean, 1.0),
                    (Effects, 0.25),
                    (Volume, 1.0),
                ]],
            ),
        ],
    },
    Song {
        name: "Forty Six & 2",
        about: "The intro is measured on the recording, with its flanger: one sweep in 3.7 seconds. Verse and Heavy use the same tone, the amounts are a guess.",
        sections: &[
            section(
                "Intro",
                &[
                    FORTY_SIX,
                    &[
                        (FlangerDepth, 1.0),
                        (FlangerFeedback, 0.3),
                        (FlangerRate, 0.27),
                        (Volume, 0.5),
                    ],
                ],
            ),
            section("Verse", &[FORTY_SIX]),
            section(
                "Heavy (guess)",
                &[
                    FORTY_SIX,
                    &[
                        (Cutoff, 3800.0),
                        (Resonance, 0.9),
                        (Deep, 6.0),
                        (Bass, 2.0),
                        (Middle, -6.0),
                        (Treble, 7.0),
                        (Fuzz, 0.6),
                        (Bite, 4400.0),
                        (Clean, 0.5),
                        (Effects, 0.7),
                    ],
                ],
            ),
        ],
    },
    Song {
        name: "The Patient",
        about: "In the intro he turns the tone knob of his bass by hand, through a flanger. Here the filter moves by itself: set Sweep to 0 to turn Cutoff yourself. The tab names the flanger and an echo after 400 ms, the amounts are a guess.",
        sections: &[
            section(
                "Intro",
                &[
                    CLEAN,
                    MIDDLE_UP,
                    &[
                        (Cutoff, 180.0),
                        (Resonance, 0.6),
                        (Sweep, 0.8),
                        (SweepRate, 0.1),
                        (FlangerDepth, 0.5),
                        (FlangerFeedback, 0.3),
                        (FlangerRate, 0.25),
                    ],
                ],
            ),
            section("Verse", &[CLEAN]),
            section(
                "Echo",
                &[
                    CLEAN,
                    &[(DelayTime, 400.0), (DelayLevel, 0.5), (DelayFeedback, 0.3)],
                ],
            ),
        ],
    },
    Song {
        name: "Lateralus",
        about: "Gear lists name the flanger and the octave up. The amounts are a guess.",
        sections: &[
            section(
                "Main riff",
                &[
                    CLEAN,
                    FLANGED,
                    &[(FlangerDepth, 0.35), (FlangerFeedback, 0.3)],
                ],
            ),
            section("Octave up", &[CLEAN, OCTAVE_UP]),
        ],
    },
    Song {
        name: "Disposition",
        about: "The tab names an echo after 330 ms, and a harmony a fifth and an octave up at once. This pedal has only one of them at a time. The amounts are a guess.",
        sections: &[
            section(
                "Echo",
                &[
                    CLEAN,
                    &[(DelayTime, 330.0), (DelayLevel, 0.5), (DelayFeedback, 0.4)],
                ],
            ),
            section("Fifth up", &[CLEAN, FIFTH_UP]),
            section(
                "Fifth up + echo",
                &[
                    CLEAN,
                    FIFTH_UP,
                    &[(DelayTime, 330.0), (DelayLevel, 0.5), (DelayFeedback, 0.4)],
                ],
            ),
            section(
                "Octave up",
                &[
                    CLEAN,
                    OCTAVE_UP,
                    &[(DelayTime, 330.0), (DelayLevel, 0.5), (DelayFeedback, 0.4)],
                ],
            ),
        ],
    },
    Song {
        name: "Vicarious",
        about: "Gear lists name a harmony an octave up. The amounts are a guess.",
        sections: &[
            section("Clean", &[CLEAN]),
            section("Octave up", &[CLEAN, OCTAVE_UP]),
        ],
    },
    Song {
        name: "The Pot",
        about: "Known: a wah with fuzz near the end, and an octave up. Here the wah follows how hard you play.",
        sections: &[
            section("Main riff", &[CLEAN]),
            section("Octave up", &[CLEAN, OCTAVE_UP]),
            section(
                "Wah + fuzz",
                &[
                    HEAVY,
                    MIDDLE_UP,
                    &[(Cutoff, 300.0), (Resonance, 0.7), (Touch, 0.7), (Fuzz, 0.8)],
                ],
            ),
        ],
    },
    Song {
        name: "Right in Two",
        about: "Gear lists name a tremolo and a harmony a fifth up, the tab also a chorus. Rate and amounts are a guess.",
        sections: &[
            section(
                "Intro",
                &[CLEAN, FIFTH_UP, &[(TremoloRate, 5.0), (TremoloDepth, 0.6)]],
            ),
            section("Verse", &[CLEAN]),
            section("Fifth up + chorus", &[CLEAN, FIFTH_UP, &[(Chorus, 0.6)]]),
        ],
    },
    Song {
        name: "Opiate (live)",
        about: "A fan's tab of the live intro names a delay of 425 ms with a feedback of 35 and a flanger in the middle.",
        sections: &[section(
            "Intro",
            &[
                CLEAN,
                FLANGED,
                &[
                    (DelayTime, 425.0),
                    (DelayLevel, 0.6),
                    (DelayFeedback, 0.35),
                    (FlangerDepth, 0.5),
                    (Chorus, 0.0),
                ],
            ],
        )],
    },
    Song {
        name: "Fear Inoculum",
        about: "He named delay and flanger himself. The time of the echo is measured on the recording, the rest is a guess.",
        sections: &[section(
            "Intro",
            &[
                CLEAN,
                FLANGED,
                &[(DelayTime, 335.0), (DelayLevel, 0.6), (DelayFeedback, 0.4)],
            ],
        )],
    },
    Song {
        name: "Pneuma",
        about: "Main riff is measured on the recording at 1:19: one echo after 539 ms, almost as loud as the note. Heavy and Flanger use the same tone, their amounts are a guess.",
        sections: &[
            section(
                "Main riff",
                &[
                    PNEUMA,
                    &[(DelayTime, 539.0), (DelayLevel, 0.7), (DelayFeedback, 0.0)],
                ],
            ),
            section(
                "Heavy (guess)",
                &[
                    PNEUMA,
                    &[
                        (Deep, 6.0),
                        (Bass, 4.0),
                        (Middle, -6.0),
                        (Treble, 2.0),
                        (Fuzz, 0.45),
                        (Clean, 0.5),
                        (Effects, 0.7),
                        (Volume, 0.6),
                    ],
                ],
            ),
            section(
                "Flanger",
                &[
                    PNEUMA,
                    &[
                        (FlangerDepth, 1.0),
                        (FlangerFeedback, 0.3),
                        (FlangerRate, 0.27),
                        (DelayTime, 539.0),
                        (DelayLevel, 0.7),
                        (DelayFeedback, 0.0),
                        (Volume, 0.3),
                    ],
                ],
            ),
        ],
    },
    Song {
        name: "Invincible",
        about: "Main riff is measured on the recording at 2:22, with an echo after 406 ms. For the middle part he named delay, flanger, chorus, distortion and an octave, and those amounts are a guess.",
        sections: &[
            section(
                "Main riff",
                &[&[
                    (Cutoff, 2000.0),
                    (Resonance, 1.0),
                    (Deep, 9.0),
                    (Bass, 5.0),
                    (Middle, -11.5),
                    (Treble, 2.5),
                    (Fuzz, 0.6),
                    (Bite, 4850.0),
                    (Clean, 0.0),
                    (Effects, 1.0),
                    (DelayTime, 406.0),
                    (DelayLevel, 1.0),
                    (DelayFeedback, 0.0),
                    (Volume, 0.35),
                ]],
            ),
            section(
                "Middle",
                &[
                    HEAVY,
                    OCTAVE_UP,
                    FLANGED,
                    &[
                        (Fuzz, 0.6),
                        (DelayTime, 406.0),
                        (DelayLevel, 0.4),
                        (DelayFeedback, 0.3),
                    ],
                ],
            ),
        ],
    },
    Song {
        name: "Culling Voices",
        about: "He played it clean, on another bass and without effects.",
        sections: &[section(
            "Clean",
            &[&[(Clean, 1.0), (Effects, 0.0), (Middle, 0.0)]],
        )],
    },
    Song {
        name: "Descending",
        about: "He used another bass here, and his Wal for the distorted parts. The tab names chorus and whammy, but not how far the whammy goes: an octave is a guess, and so are the amounts.",
        sections: &[
            section("Clean", &[CLEAN, MIDDLE_UP, &[(Middle, 2.0)]]),
            section("Chorus", &[CLEAN, MIDDLE_UP, CHORUS, &[(Middle, 2.0)]]),
            section("Octave up", &[HEAVY, OCTAVE_UP]),
        ],
    },
    Song {
        name: "Opiate²",
        about: "The tab names an echo after 390 ms, and an octave up with it before the end. The amounts are a guess.",
        sections: &[
            section("Clean", &[CLEAN]),
            section(
                "Echo",
                &[
                    CLEAN,
                    &[(DelayTime, 390.0), (DelayLevel, 0.6), (DelayFeedback, 0.3)],
                ],
            ),
            section(
                "Octave up + echo",
                &[
                    CLEAN,
                    OCTAVE_UP,
                    &[(DelayTime, 390.0), (DelayLevel, 0.6), (DelayFeedback, 0.3)],
                ],
            ),
        ],
    },
    Song {
        name: "Jerk Off (Live)",
        about: "The tab of the live version names chorus, and octave up, distortion and an echo together. The time of the echo and the amounts are a guess.",
        sections: &[
            section("Clean", &[CLEAN]),
            section("Chorus", &[CLEAN, CHORUS]),
            section(
                "Octave up + echo",
                &[
                    HEAVY,
                    OCTAVE_UP,
                    &[(DelayTime, 400.0), (DelayLevel, 0.4), (DelayFeedback, 0.3)],
                ],
            ),
        ],
    },
    Song {
        name: "H.",
        about: "The tabs name distortion, a chorus in between and an echo after 160 ms. The amounts are a guess.",
        sections: &[
            section("Chorus", &[CLEAN, CHORUS]),
            section(
                "Chorus + echo",
                &[
                    CLEAN,
                    CHORUS,
                    &[(DelayTime, 160.0), (DelayLevel, 0.4), (DelayFeedback, 0.2)],
                ],
            ),
            section("Heavy", &[HEAVY]),
        ],
    },
    Song {
        name: "Eulogy",
        about: "The tab names a harmony a fifth or sixth up at the start and then a flanger. The amounts are a guess.",
        sections: &[
            section("Flanger", &[CLEAN, FLANGED, &[(Chorus, 0.0)]]),
            section("Fifth up", &[CLEAN, FIFTH_UP]),
        ],
    },
    Song {
        name: "Jimmy",
        about: "The tab names a flanger near the end. The amounts are a guess.",
        sections: &[
            section("Clean", &[CLEAN]),
            section("Flanger", &[CLEAN, FLANGED, &[(Chorus, 0.0)]]),
        ],
    },
    Song {
        name: "Ænema",
        about: "The tab names a chorus for three bars. The amounts are a guess.",
        sections: &[
            section("Clean", &[CLEAN]),
            section("Chorus", &[CLEAN, CHORUS]),
        ],
    },
    Song {
        name: "Pushit",
        about: "The tab names an echo after 400 ms in the quiet part, and there a flanger with a fifth up. The amounts are a guess.",
        sections: &[
            section("Clean", &[CLEAN]),
            section(
                "Echo",
                &[
                    CLEAN,
                    &[(DelayTime, 400.0), (DelayLevel, 0.5), (DelayFeedback, 0.3)],
                ],
            ),
            section(
                "Fifth up + flanger",
                &[
                    CLEAN,
                    FIFTH_UP,
                    &[
                        (FlangerDepth, 0.7),
                        (FlangerFeedback, 0.4),
                        (FlangerRate, 0.25),
                    ],
                    &[(DelayTime, 400.0), (DelayLevel, 0.5), (DelayFeedback, 0.3)],
                ],
            ),
        ],
    },
    Song {
        name: "The Grudge",
        about: "The tab names an echo after 310 ms. The tone is the one of Schism, and the amounts are a guess.",
        sections: &[
            section("Main riff", &[CLEAN]),
            section(
                "Echo",
                &[
                    CLEAN,
                    &[(DelayTime, 310.0), (DelayLevel, 0.5), (DelayFeedback, 0.3)],
                ],
            ),
        ],
    },
    Song {
        name: "Parabol / Parabola",
        about: "The tab names a flanger with reverb in Parabol and fuzz in Parabola. This pedal has no reverb. The amounts are a guess.",
        sections: &[
            section("Clean", &[CLEAN]),
            section("Flanger", &[CLEAN, FLANGED, &[(Chorus, 0.0)]]),
            section("Fuzz", &[HEAVY, &[(Fuzz, 0.8)]]),
        ],
    },
    Song {
        name: "Reflection",
        about: "The tab names distortion twice. The amounts are a guess.",
        sections: &[section("Clean", &[CLEAN]), section("Heavy", &[HEAVY])],
    },
    Song {
        name: "Jambi",
        about: "The tab names an echo after 380 ms with a flanger, and a second bass with whammy and distortion. The octave and the amounts are a guess.",
        sections: &[
            section("Main riff", &[CLEAN]),
            section(
                "Flanger + echo",
                &[
                    CLEAN,
                    FLANGED,
                    &[(Chorus, 0.0)],
                    &[(DelayTime, 380.0), (DelayLevel, 0.5), (DelayFeedback, 0.3)],
                ],
            ),
            section("Octave up + fuzz", &[HEAVY, OCTAVE_UP]),
        ],
    },
    Song {
        name: "Wings for Marie (Pt 1)",
        about: "The tab names flanger and echo for one part. The time and the amounts are a guess.",
        sections: &[
            section("Clean", &[CLEAN]),
            section(
                "Flanger + echo",
                &[
                    CLEAN,
                    FLANGED,
                    &[(Chorus, 0.0)],
                    &[(DelayTime, 400.0), (DelayLevel, 0.5), (DelayFeedback, 0.3)],
                ],
            ),
        ],
    },
    Song {
        name: "10,000 Days (Wings Pt 2)",
        about: "The tab names an echo for one part. The time and the amounts are a guess.",
        sections: &[
            section("Clean", &[CLEAN]),
            section(
                "Echo",
                &[
                    CLEAN,
                    &[(DelayTime, 400.0), (DelayLevel, 0.5), (DelayFeedback, 0.3)],
                ],
            ),
        ],
    },
    Song {
        name: "Rosetta Stoned",
        about: "The tab names chorus, an echo after 340 ms and a wah. Here the wah follows how hard you play. The amounts are a guess.",
        sections: &[
            section("Clean", &[CLEAN]),
            section("Chorus", &[CLEAN, CHORUS]),
            section(
                "Chorus + echo",
                &[
                    CLEAN,
                    CHORUS,
                    &[(DelayTime, 340.0), (DelayLevel, 0.5), (DelayFeedback, 0.3)],
                ],
            ),
            section(
                "Wah",
                &[
                    CLEAN,
                    MIDDLE_UP,
                    &[(Cutoff, 300.0), (Resonance, 0.7), (Touch, 0.7)],
                ],
            ),
        ],
    },
    Song {
        name: "No Quarter",
        about: "The tab names an echo with a flanger. The time and the amounts are a guess.",
        sections: &[
            section("Clean", &[CLEAN]),
            section(
                "Flanger + echo",
                &[
                    CLEAN,
                    FLANGED,
                    &[(Chorus, 0.0)],
                    &[(DelayTime, 400.0), (DelayLevel, 0.5), (DelayFeedback, 0.3)],
                ],
            ),
        ],
    },
    Song {
        name: "Any song",
        about: "Made up, not the sound of a certain song: a clean amp and a distorted amp together, as he plays, with a lot of distortion.",
        sections: &[section("Heavy", &[HEAVY])],
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use effects::{Pluck, Rig};

    #[test]
    fn every_name_is_there_only_once() {
        let mut names = std::collections::HashSet::new();
        for song in SONGS {
            assert!(!song.sections.is_empty(), "{}", song.name);
            for section in song.sections {
                assert!(names.insert((song.name, section.name)));
            }
        }
    }

    #[test]
    fn sections_are_about_equally_loud() {
        for song in SONGS {
            for section in song.sections {
                let mut string = Pluck::new();
                string.pluck();
                let mut sound: Vec<f32> = (0..96_000).map(|_| string.next_sample()).collect();
                Rig::new(48_000.0).process(&mut sound, &section.settings());
                let sound = &sound[4800..];
                let rms = (sound.iter().map(|s| s * s).sum::<f32>() / sound.len() as f32).sqrt();
                let peak = sound.iter().fold(0.0f32, |max, s| max.max(s.abs()));
                println!("{rms:.3} {peak:.2} {} / {}", song.name, section.name);
                assert!(
                    (0.05..0.2).contains(&rms),
                    "{} / {}: {rms}",
                    song.name,
                    section.name
                );
                assert!(
                    peak < 0.95,
                    "{} / {} gets cut off: {peak}",
                    song.name,
                    section.name
                );
            }
        }
    }

    #[test]
    fn settings_survive_being_written_as_text() {
        for section in SONGS.iter().flat_map(|song| song.sections) {
            let settings = section.settings();
            assert_eq!(Settings::from_text(&settings.to_text()), settings);
        }
        // An old or broken file must not break anything.
        let text = "fuzz 9\nreverb 1\nclean loud\nmiddle\n\n";
        assert_eq!(Settings::from_text(text), Settings::with(&[(Fuzz, 1.0)]));
    }
}
