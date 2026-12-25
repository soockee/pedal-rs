use effects::Knob::{self, *};
use effects::Settings;

/// What the four buttons switch: the name of the effect, the knob that makes it silent at 0, and
/// where that knob goes when the sound does not use the effect.
pub const SWITCHES: [(&str, Knob, f32); 4] = [
    ("drive", Fuzz, 0.5),
    ("tremolo", TremoloDepth, 0.8),
    ("delay", DelayLevel, 0.4),
    ("flanger", FlangerDepth, 0.7),
];

/// The sound on the pedal, and which of its effects are switched on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Board {
    pub sound: Settings,
    /// In the order of [`SWITCHES`].
    pub on: [bool; SWITCHES.len()],
}

impl Default for Board {
    /// For a pedal that never got a sound: all four effects are off.
    fn default() -> Self {
        let silent = SWITCHES.map(|(_, knob, _)| (knob, 0.0));
        let mut board = Self::with(Settings::with(&silent));
        board.sound.set(Clean, 0.5);
        board.sound.set(Effects, 0.7);
        board
    }
}

impl Board {
    /// Takes a new sound. The effects that it uses are on.
    pub fn with(mut sound: Settings) -> Self {
        let on = SWITCHES.map(|(_, knob, start)| {
            let used = sound.get(knob) > 0.0;
            if !used {
                sound.set(knob, start);
            }
            used
        });
        Self { sound, on }
    }

    pub fn press(&mut self, button: usize) {
        self.on[button] = !self.on[button];
    }

    /// Makes the effects silent that are switched off.
    pub fn apply(&self, mut settings: Settings) -> Settings {
        for ((_, knob, _), on) in SWITCHES.iter().zip(self.on) {
            if !on {
                settings.set(*knob, 0.0);
            }
        }
        settings
    }

    /// What the pedal tells the computer, for example "on: drive, delay".
    pub fn report(&self) -> String {
        let on = SWITCHES.iter().zip(self.on).filter(|(_, on)| *on);
        let names: Vec<_> = on.map(|((name, ..), _)| *name).collect();
        format!("on: {}", names.join(", "))
    }
}

/// Reads [`Board::report`]. None for any other line.
pub fn read_report(line: &str) -> Option<[bool; SWITCHES.len()]> {
    let names = line.trim().strip_prefix("on:")?.trim();
    let names: Vec<&str> = names.split(", ").filter(|name| !name.is_empty()).collect();
    let known = |name: &&str| SWITCHES.iter().any(|(switch, ..)| switch == name);
    names
        .iter()
        .all(known)
        .then(|| SWITCHES.map(|(switch, ..)| names.contains(&switch)))
}

/// All knobs in one line, for the serial port and the flash.
pub fn settings_line(settings: &Settings) -> String {
    settings.to_text().trim().replace('\n', " ")
}

pub fn settings_from_line(line: &str) -> Settings {
    let words: Vec<&str> = line.split_whitespace().collect();
    let lines: Vec<String> = words.chunks(2).map(|pair| pair.join(" ")).collect();
    Settings::from_text(&lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_with_all_four_effects_off_but_ready() {
        let mut board = Board::default();
        assert_eq!(board.on, [false; 4]);
        assert_eq!(board.apply(board.sound).get(DelayLevel), 0.0);
        board.press(2);
        assert_eq!(board.on, [false, false, true, false]);
        let settings = board.apply(board.sound);
        assert_eq!((settings.get(DelayLevel), settings.get(Fuzz)), (0.4, 0.0));
        board.press(2);
        assert_eq!(board, Board::default());
    }

    #[test]
    fn a_new_sound_is_heard_exactly_as_it_was_sent() {
        let sound = Settings::with(&[(Fuzz, 0.06), (DelayLevel, 0.7), (Cutoff, 2350.0)]);
        let mut board = Board::with(sound);
        assert_eq!(board.on, [true, false, true, false]);
        assert_eq!(board.apply(board.sound), sound);
        // Off and on again brings back the amount of the sound, not the one to start with.
        board.press(2);
        board.press(2);
        assert_eq!(board.apply(board.sound), sound);
        // An effect that the sound does not use can still be switched on.
        board.press(3);
        assert_eq!(board.apply(board.sound).get(FlangerDepth), 0.7);
    }

    #[test]
    fn the_computer_understands_the_pedal() {
        for on in [[false; 4], [true, false, false, true], [true; 4]] {
            let board = Board {
                on,
                ..Board::default()
            };
            assert_eq!(read_report(&board.report()), Some(on));
        }
        // The last two are from an older program on the pedal.
        for other in ["", "on: reverb", "input peak -9 dB", "drive on", "song 1 0"] {
            assert_eq!(read_report(other), None, "{other}");
        }
    }

    #[test]
    fn settings_travel_in_one_line() {
        let settings = Settings::with(&[(Fuzz, 0.4), (Cutoff, 300.0)]);
        let line = settings_line(&settings);
        assert!(!line.contains('\n') && line.len() < 1000);
        assert_eq!(settings_from_line(&line), settings);
    }
}
