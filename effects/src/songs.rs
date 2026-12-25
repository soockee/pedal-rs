//! Which knobs to turn for which song.
//!
//! Interviews and gear lists tell which effects Justin Chancellor uses where, but almost never
//! how the knobs stand. So the values here are starting points: change them by ear.

use crate::Knob::{self, *};
use crate::Settings;

pub struct Song {
    pub name: &'static str,
    /// What is known about its sound, and what is only a guess.
    pub about: &'static str,
    /// At most four, because the board has four buttons.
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

/// The first song is for free playing: there, the buttons switch these effects on and off
/// by setting the knob to 0.
pub const SWITCHES: [(&str, Knob); 4] = [
    ("drive", Fuzz),
    ("tremolo", TremoloDepth),
    ("delay", DelayLevel),
    ("flanger", FlangerDepth),
];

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
        about: "Main riff and Intro chords are measured: this bass was compared with the recording. Octave up and Heavy are a guess.",
        sections: &[
            section(
                "Main riff",
                // Hardly any middle and a strong peak at 2500 Hz, as from the filter of his bass.
                &[&[
                    (Cutoff, 2550.0),
                    (Resonance, 1.0),
                    (Bass, 5.0),
                    (Middle, -9.0),
                    (Treble, 7.0),
                    (Fuzz, 0.5),
                    (Bite, 5000.0),
                    (Clean, 0.0),
                    (Effects, 0.65),
                    (Volume, 0.65),
                ]],
            ),
            section("Octave up", &[CLEAN, MIDDLE_UP, OCTAVE_UP]),
            section("Heavy", &[HEAVY, MIDDLE_UP]),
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
                "Heavy",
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
        about: "In the intro he turns the tone knob of his bass by hand. Here the filter moves by itself: set Sweep to 0 to turn Cutoff yourself.",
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
                    ],
                ],
            ),
            section("Verse", &[CLEAN]),
            section("Heavy", &[HEAVY]),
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
            section("Heavy", &[HEAVY]),
        ],
    },
    Song {
        name: "Disposition",
        about: "Gear lists name a delay and a harmony a fifth or an octave up. Time and amounts are a guess.",
        sections: &[
            section(
                "Fifth up",
                &[
                    CLEAN,
                    FIFTH_UP,
                    &[(DelayTime, 440.0), (DelayLevel, 0.5), (DelayFeedback, 0.4)],
                ],
            ),
            section(
                "Octave up",
                &[
                    CLEAN,
                    OCTAVE_UP,
                    &[(DelayTime, 440.0), (DelayLevel, 0.5), (DelayFeedback, 0.4)],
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
            section("Heavy", &[HEAVY]),
        ],
    },
    Song {
        name: "The Pot",
        about: "Known: a wah with fuzz near the end, and an octave up. Here the wah follows how hard you play.",
        sections: &[
            section("Main riff", &[CLEAN]),
            section("Octave up", &[CLEAN, OCTAVE_UP]),
            section("Heavy", &[HEAVY]),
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
        about: "Gear lists name a tremolo and a harmony a fifth up. Rate and amounts are a guess.",
        sections: &[
            section(
                "Intro",
                &[CLEAN, FIFTH_UP, &[(TremoloRate, 5.0), (TremoloDepth, 0.6)]],
            ),
            section("Verse", &[CLEAN]),
            section("Heavy", &[HEAVY]),
        ],
    },
    Song {
        name: "Opiate (live)",
        about: "A fan's tab of the live intro names a delay of 425 ms with a feedback of 35 and a flanger in the middle.",
        sections: &[
            section(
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
            ),
            section("Heavy", &[HEAVY]),
        ],
    },
    Song {
        name: "Fear Inoculum",
        about: "He named delay and flanger himself. The time is half a beat at 88 beats per minute, which is a guess.",
        sections: &[
            section(
                "Intro",
                &[
                    CLEAN,
                    FLANGED,
                    &[(DelayTime, 341.0), (DelayLevel, 0.6), (DelayFeedback, 0.4)],
                ],
            ),
            section("Heavy", &[HEAVY]),
        ],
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
                "Heavy",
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
        about: "He named delay, flanger, chorus, distortion and an octave for the middle part. The amounts are a guess.",
        sections: &[
            section("Main riff", &[CLEAN]),
            section(
                "Middle",
                &[
                    HEAVY,
                    OCTAVE_UP,
                    FLANGED,
                    &[
                        (Fuzz, 0.6),
                        (DelayTime, 400.0),
                        (DelayLevel, 0.4),
                        (DelayFeedback, 0.3),
                    ],
                ],
            ),
            section("Heavy", &[HEAVY]),
        ],
    },
    Song {
        name: "Culling Voices",
        about: "He played it clean, on another bass and without effects.",
        sections: &[
            section("Clean", &[&[(Clean, 1.0), (Effects, 0.0), (Middle, 0.0)]]),
            section("Heavy", &[HEAVY]),
        ],
    },
    Song {
        name: "Descending",
        about: "He used another bass here, and his Wal for the distorted parts. The amounts are a guess.",
        sections: &[
            section("Clean", &[CLEAN, MIDDLE_UP, &[(Middle, 2.0)]]),
            section("Heavy", &[HEAVY]),
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Pluck, Rig};

    #[test]
    fn songs_fit_the_board() {
        assert_eq!(SONGS[0].sections.len(), 1);
        assert!(SONGS.len() <= 16, "four LEDs can show 0 to 15");
        for song in SONGS {
            assert!((1..=4).contains(&song.sections.len()), "{}", song.name);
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
