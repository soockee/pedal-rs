use crate::songs::{SONGS, SWITCHES};
use crate::{Knob, Settings};

/// What is chosen on the pedal: the song, its section, and for the first song the effects.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Board {
    pub song: usize,
    pub section: usize,
    /// Which effects are on in the first song, in the order of [`SWITCHES`].
    pub on: [bool; SWITCHES.len()],
}

impl Board {
    /// A short press on one of the four buttons. Returns whether that changed anything.
    pub fn press(&mut self, button: usize) -> bool {
        if self.song == 0 {
            self.on[button] = !self.on[button];
            return true;
        }
        self.choose(self.song, button)
    }

    /// The first button was held: back to the last song. The fourth: on to the next song.
    pub fn hold(&mut self, button: usize) -> bool {
        let step = match button {
            0 => SONGS.len() - 1,
            3 => 1,
            _ => return false,
        };
        // A button works as soon as it goes down, so take back what that did.
        if self.song == 0 {
            self.press(button);
        }
        self.choose((self.song + step) % SONGS.len(), 0)
    }

    pub fn choose(&mut self, song: usize, section: usize) -> bool {
        let exists = SONGS
            .get(song)
            .is_some_and(|song| section < song.sections.len());
        if exists {
            (self.song, self.section) = (song, section);
        }
        exists
    }

    /// The LEDs: the effects that are on in the first song, otherwise the section.
    pub fn lights(&self) -> [bool; 4] {
        if self.song == 0 {
            self.on
        } else {
            std::array::from_fn(|led| led == self.section)
        }
    }

    /// Shows which song it is: the LEDs count 1, 2, 4 and 8, and the lit ones are added.
    pub fn song_lights(&self) -> [bool; 4] {
        std::array::from_fn(|led| (self.song >> led) & 1 == 1)
    }

    /// The settings of the chosen section, without the effects that are switched off.
    pub fn apply(&self, mut settings: Settings) -> Settings {
        if self.song == 0 {
            for ((_, knob), on) in SWITCHES.iter().zip(self.on) {
                if !on {
                    settings.set(*knob, 0.0);
                }
            }
        }
        settings
    }

    /// What the pedal tells the computer, for example "song 3 1" and "drive on".
    pub fn report(&self) -> String {
        let mut text = format!("song {} {}\n", self.song, self.section);
        for ((name, _), on) in SWITCHES.iter().zip(self.on) {
            text += &format!("{name} {}\n", if on { "on" } else { "off" });
        }
        text
    }

    /// Takes over one line of [`Board::report`]. Returns false for any other line.
    pub fn listen(&mut self, line: &str) -> bool {
        let Some((name, value)) = line.trim().split_once(' ') else {
            return false;
        };
        if name == "song" {
            return song_and_section(value)
                .is_some_and(|(song, section, _)| self.choose(song, section));
        }
        let Some(switch) = SWITCHES.iter().position(|(switch, _)| *switch == name) else {
            return false;
        };
        self.on[switch] = value == "on";
        value == "on" || value == "off"
    }
}

/// Reads "3 1 and the rest" as song 3, section 1 and the rest. The section must exist.
pub fn song_and_section(text: &str) -> Option<(usize, usize, &str)> {
    let mut parts = text.trim().splitn(3, ' ');
    let song = parts.next()?.parse().ok()?;
    let section = parts.next()?.parse().ok()?;
    Board::default()
        .choose(song, section)
        .then(|| (song, section, parts.next().unwrap_or("")))
}

/// The name under which a changed section is stored. It does not depend on the order of the songs.
pub fn storage_key(song: usize, section: usize) -> String {
    let name = SONGS[song].name.chars().filter(char::is_ascii_alphanumeric);
    // The flash of the ESP32 allows 15 letters.
    let name: String = name.take(13).collect();
    format!("{name}-{section}")
}

/// One line per knob, or all in one line for the serial port.
pub fn settings_line(settings: &Settings) -> String {
    settings.to_text().trim().replace('\n', " ")
}

pub fn settings_from_line(line: &str) -> Settings {
    let words: Vec<&str> = line.split_whitespace().collect();
    let lines: Vec<String> = words.chunks(2).map(|pair| pair.join(" ")).collect();
    Settings::from_text(&lines.join("\n"))
}

/// The knob that makes an effect silent when it is 0, by the name of its button.
pub fn switch_knob(name: &str) -> Option<Knob> {
    SWITCHES
        .iter()
        .find(|(switch, _)| *switch == name)
        .map(|(_, knob)| *knob)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buttons_switch_effects_in_the_first_song() {
        let mut board = Board::default();
        assert!(board.press(2));
        assert_eq!(board.lights(), [false, false, true, false]);
        let settings = board.apply(SONGS[0].sections[0].settings());
        assert!(settings.get(Knob::DelayLevel) > 0.0);
        assert_eq!(settings.get(Knob::Fuzz), 0.0);
        board.press(2);
        assert_eq!(board, Board::default());
    }

    #[test]
    fn buttons_choose_the_section_in_other_songs() {
        let mut board = Board::default();
        board.choose(2, 0);
        assert!(board.press(1));
        assert_eq!(
            (board.section, board.lights()),
            (1, [false, true, false, false])
        );
        assert!(!board.press(3), "Forty Six & 2 has only three sections");
        assert_eq!(board.section, 1);
    }

    #[test]
    fn holding_a_button_changes_the_song_and_nothing_else() {
        let mut board = Board::default();
        for song in (1..SONGS.len()).chain([0]) {
            board.press(3); // it goes down first
            board.hold(3);
            assert_eq!((board.song, board.section, board.on), (song, 0, [false; 4]));
        }
        board.press(0);
        board.hold(0);
        assert_eq!((board.song, board.on), (SONGS.len() - 1, [false; 4]));
        assert_eq!(board.song_lights(), [false, true, true, true]); // 14 = 2 + 4 + 8
        assert!(!board.hold(1));
    }

    #[test]
    fn the_computer_understands_the_pedal() {
        let mut pedal = Board::default();
        pedal.press(0);
        pedal.press(3);
        pedal.choose(4, 2);
        let mut computer = Board::default();
        assert!(pedal.report().lines().all(|line| computer.listen(line)));
        assert_eq!(computer, pedal);
        for other in [
            "",
            "song",
            "song 99 0",
            "song 1 9",
            "song x",
            "input peak -9 dB",
            "drive maybe",
            "mode p",
        ] {
            assert!(!computer.clone().listen(other), "{other}");
        }
    }

    #[test]
    fn settings_travel_in_one_line() {
        let settings = SONGS[7].sections[3].settings();
        let line = format!("7 3 {}", settings_line(&settings));
        let (song, section, rest) = song_and_section(&line).unwrap();
        assert_eq!((song, section, settings_from_line(rest)), (7, 3, settings));
    }

    #[test]
    fn every_section_has_its_own_storage_key() {
        let mut keys = std::collections::HashSet::new();
        for (index, song) in SONGS.iter().enumerate() {
            for section in 0..song.sections.len() {
                let key = storage_key(index, section);
                assert!(key.len() <= 15 && keys.insert(key));
            }
        }
    }
}
