//! The three knobs and the rocker on the pedal: what the readings of their potentiometers mean.

use effects::{Knob, Settings};

/// The firmware reads them in this order.
const NAMES: [&str; 4] = ["knob1", "knob2", "knob3", "rocker"];
const ROCKER: usize = 3;

/// The highest reading. The lowest is 0.
const FULL: f32 = 4095.0;
/// Readings shake by a few steps. Only what goes beyond this moves a knob, because a knob that
/// never rests keeps the rig calculating.
const SHAKE: f32 = 12.0;
/// The rocker only uses the middle of its potentiometer, about 1300 to 2300. Below this, its
/// cable is not plugged in.
const UNPLUGGED: u16 = 300;
/// Above this, the toe switch is pressed. That reads about 3500 and not 4095, because of the
/// resistor that protects the cable.
const TOE: u16 = 2900;
/// The two ends of the rocker must be at least this far apart.
const SHORTEST: f32 = 200.0;
/// A change of the rocker's state counts after this many readings in a row: 16 ms.
const SURE: u32 = 3;

/// While the rocker moves the cutoff, the resonance is at least this, because without it there is
/// no wah to hear. 0.85 makes the notes at the cutoff about 8 dB louder. To be tuned by ear: more
/// is a stronger wah, up to 1.0.
const WAH_RESONANCE: f32 = 0.85;

/// How far something is moved between its two ends, from 0.0 to 1.0. The ends lie a little
/// inside, so that shaky readings still reach them.
fn travel(reading: f32, from: f32, to: f32) -> f32 {
    ((reading - from) / (to - from) * 1.06 - 0.03).clamp(0.0, 1.0)
}

/// What a potentiometer can control.
#[derive(Clone, Copy, PartialEq)]
enum Target {
    /// How loud everything is: from silent to the volume of the sound on the pedal. It
    /// is the same for every sound, so it never has to be taken over.
    Master,
    /// One value of the sound.
    Value(Knob),
}

impl Target {
    fn from_name(name: &str) -> Option<Self> {
        match name {
            "master" => Some(Self::Master),
            _ => Knob::from_name(name).map(Self::Value),
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Master => "master",
            Self::Value(knob) => knob.info().name,
        }
    }
}

#[derive(Default)]
struct Pot {
    /// None means it is switched off.
    target: Option<Target>,
    reading: u16,
    /// None before the first reading.
    average: Option<f32>,
    /// The average without its shaking.
    steady: f32,
    /// It has passed the stored value, so now it decides.
    taken: bool,
}

impl Pot {
    fn read(&mut self, reading: u16) {
        let reading = f32::from(reading);
        let average = self.average.get_or_insert(reading);
        *average += (reading - *average) * 0.25;
        self.steady = self.steady.clamp(*average - SHAKE, *average + SHAKE);
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
enum Rocker {
    #[default]
    Unplugged,
    Moving,
    /// The toe switch is pressed, so the reading does not tell where the rocker is.
    Toe,
}

pub struct Controls {
    pots: [Pot; 4],
    /// The readings at both ends of the rocker. They are equal until it is calibrated.
    heel: u16,
    toe: u16,
    /// The heel of a calibration that waits for the toe switch.
    new_heel: Option<f32>,
    rocker: Rocker,
    /// How many readings in a row say that `rocker` is wrong.
    doubt: u32,
    /// The rocker decides, instead of the stored value.
    on: bool,
}

impl Default for Controls {
    /// A pin without a potentiometer reads anything, so the knobs start switched off. The rocker
    /// waits for its calibration.
    fn default() -> Self {
        let mut pots: [Pot; 4] = Default::default();
        pots[ROCKER].target = Some(Target::Value(Knob::Cutoff));
        Self {
            pots,
            heel: 0,
            toe: 0,
            new_heel: None,
            rocker: Rocker::default(),
            doubt: 0,
            on: false,
        }
    }
}

impl Controls {
    /// Takes one reading, from 0 to 4095. A knob that has passed the stored value changes it in
    /// `section`. When a calibration ends, returns whether it worked.
    pub fn read(&mut self, number: usize, reading: u16, section: &mut Settings) -> Option<bool> {
        self.pots[number].reading = reading;
        if number == ROCKER {
            return self.read_rocker(reading);
        }
        let pot = &mut self.pots[number];
        let first = pot.average.is_none();
        let before = pot.steady;
        pot.read(reading);
        let Some(Target::Value(knob)) = pot.target else {
            return None;
        };
        if first || pot.steady == before {
            return None;
        }
        let (before, now) = (travel(before, 0.0, FULL), travel(pot.steady, 0.0, FULL));
        if !pot.taken {
            let stored = knob.info().travel(section.get(knob));
            pot.taken = before.min(now) <= stored && stored <= before.max(now);
        }
        if pot.taken {
            section.set(knob, knob.info().at(now));
        }
        None
    }

    fn read_rocker(&mut self, reading: u16) -> Option<bool> {
        let rocker = if reading < UNPLUGGED {
            Rocker::Unplugged
        } else if reading > TOE {
            Rocker::Toe
        } else {
            self.pots[ROCKER].read(reading);
            Rocker::Moving
        };
        if rocker == self.rocker {
            self.doubt = 0;
            return None;
        }
        self.doubt += 1;
        if self.doubt < SURE {
            return None;
        }
        self.doubt = 0;
        self.rocker = rocker;
        match rocker {
            Rocker::Moving => None,
            Rocker::Unplugged => {
                self.pots[ROCKER].average = None;
                self.new_heel = None;
                self.on = false;
                None
            }
            Rocker::Toe => {
                let Some(heel) = self.new_heel.take() else {
                    self.on = !self.on;
                    return None;
                };
                let toe = self.pots[ROCKER].average.unwrap_or(heel);
                let worked = (toe - heel).abs() >= SHORTEST;
                if worked {
                    (self.heel, self.toe) = (heel.round() as u16, toe.round() as u16);
                }
                Some(worked)
            }
        }
    }

    /// Call this when there is a new sound: the knobs wait again until they pass its values.
    pub fn release(&mut self) {
        self.pots.iter_mut().for_each(|pot| pot.taken = false);
    }

    /// The settings to play: with the master volume, and with the rocker if it is on.
    pub fn apply(&self, mut settings: Settings) -> Settings {
        let mut master = 1.0;
        for (number, pot) in self.pots.iter().enumerate() {
            let Some(travel) = self.travel(number) else {
                continue;
            };
            match pot.target {
                Some(Target::Master) => master *= travel,
                // The knobs have already changed the sound.
                Some(Target::Value(knob)) if number == ROCKER => {
                    settings.set(knob, knob.info().at(travel));
                    if knob == Knob::Cutoff {
                        let resonance = settings.get(Knob::Resonance).max(WAH_RESONANCE);
                        settings.set(Knob::Resonance, resonance);
                    }
                }
                _ => {}
            }
        }
        settings.set(Knob::Volume, settings.get(Knob::Volume) * master);
        settings
    }

    /// How far a knob is turned, or the rocker if it is on.
    fn travel(&self, number: usize) -> Option<f32> {
        if number == ROCKER {
            return (self.on && self.heel != self.toe).then(|| self.rocker_travel());
        }
        let pot = &self.pots[number];
        pot.average.map(|_| travel(pot.steady, 0.0, FULL))
    }

    fn rocker_travel(&self) -> f32 {
        travel(self.pots[ROCKER].steady, self.heel.into(), self.toe.into())
    }

    /// Call this while the heel is down. The next press of the toe switch ends the calibration.
    /// Returns false when there is no rocker to calibrate.
    pub fn calibrate(&mut self) -> bool {
        self.on = false;
        self.new_heel = match self.rocker {
            Rocker::Moving => self.pots[ROCKER].average,
            _ => None,
        };
        self.new_heel.is_some()
    }

    /// What has to be stored, for example "knob1 master knob2 off knob3 off rocker cutoff heel
    /// 1300 toe 2300".
    pub fn line(&self) -> String {
        let mut line = String::new();
        for (name, pot) in NAMES.iter().zip(&self.pots) {
            line += &format!("{name} {} ", pot.target.map_or("off", Target::name));
        }
        line + &format!("heel {} toe {}", self.heel, self.toe)
    }

    /// Takes over a part of [`Controls::line`]. Returns false at the first thing it does not know.
    pub fn listen(&mut self, line: &str) -> bool {
        let words: Vec<&str> = line.split_whitespace().collect();
        words.chunks(2).all(|pair| self.set(pair).is_some())
    }

    fn set(&mut self, pair: &[&str]) -> Option<()> {
        let &[name, value] = pair else { return None };
        match name {
            "heel" => self.heel = value.parse().ok()?,
            "toe" => self.toe = value.parse().ok()?,
            _ => {
                let number = NAMES.iter().position(|known| *known == name)?;
                self.pots[number].target = match value {
                    "off" => None,
                    _ => Some(Target::from_name(value)?),
                };
                self.pots[number].taken = false;
            }
        }
        Some(())
    }

    /// For testing the parts, for example "knob1 2048 on, knob2 17 waits, knob3 0 off, rocker
    /// 1800 50 % on". Short, because a long line would hold up the sound.
    pub fn readings(&self) -> String {
        let mut text = String::new();
        for (name, pot) in NAMES.iter().zip(&self.pots).take(ROCKER) {
            let state = match pot.target {
                None => "off",
                Some(target) if pot.taken || target == Target::Master => "on",
                Some(_) => "waits",
            };
            text += &format!("{name} {} {state}, ", pot.reading);
        }
        text += &format!("rocker {} ", self.pots[ROCKER].reading);
        text + &match self.rocker {
            Rocker::Unplugged => "not plugged in".to_string(),
            Rocker::Toe => "toe pressed".to_string(),
            Rocker::Moving if self.heel == self.toe => "not calibrated".to_string(),
            Rocker::Moving => format!(
                "{:.0} % {}",
                100.0 * self.rocker_travel(),
                if self.on { "on" } else { "off" }
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use effects::{Pluck, Rig};

    /// Reads the same value for a fifth of a second. Returns the last answer.
    fn hold(
        controls: &mut Controls,
        number: usize,
        reading: u16,
        section: &mut Settings,
    ) -> Option<bool> {
        (0..40)
            .filter_map(|_| controls.read(number, reading, section))
            .last()
    }

    /// The first knob controls the fuzz, which is stored as 0.5.
    fn fuzz_knob() -> (Controls, Settings) {
        let mut controls = Controls::default();
        assert!(controls.listen("knob1 fuzz"));
        (controls, Settings::with(&[(Knob::Fuzz, 0.5)]))
    }

    /// A rocker with these readings at its ends. It is off.
    fn calibrated(heel: u16, toe: u16) -> Controls {
        let mut controls = Controls::default();
        let section = &mut Settings::default();
        hold(&mut controls, ROCKER, heel, section);
        assert!(controls.calibrate());
        hold(&mut controls, ROCKER, toe, section);
        assert_eq!(hold(&mut controls, ROCKER, 3500, section), Some(true));
        controls
    }

    #[test]
    fn a_knob_waits_until_it_passes_the_stored_value() {
        let (mut controls, mut section) = fuzz_knob();
        let stored = section;
        // Switched on with the knob far up: no jump, and no jump while it comes closer.
        for reading in [3500, 3000, 2300] {
            hold(&mut controls, 0, reading, &mut section);
            assert_eq!(section, stored);
        }
        hold(&mut controls, 0, 1500, &mut section);
        assert!((section.get(Knob::Fuzz) - 0.36).abs() < 0.01);
        // Now it follows in both directions.
        hold(&mut controls, 0, 3000, &mut section);
        assert!((section.get(Knob::Fuzz) - 0.75).abs() < 0.01);

        // The next section has its own value, so the knob waits again.
        section = stored;
        controls.release();
        hold(&mut controls, 0, 3300, &mut section);
        assert_eq!(section, stored);
    }

    #[test]
    fn a_knob_reaches_both_ends() {
        let (mut controls, mut section) = fuzz_knob();
        hold(&mut controls, 0, 1000, &mut section);
        for (reading, value) in [(4095, 1.0), (0, 0.0), (4060, 1.0), (30, 0.0)] {
            hold(&mut controls, 0, reading, &mut section);
            assert_eq!(section.get(Knob::Fuzz), value);
        }
    }

    #[test]
    fn a_knob_with_shaky_readings_comes_to_rest() {
        let (mut controls, mut section) = fuzz_knob();
        hold(&mut controls, 0, 4095, &mut section);
        let mut last = section;
        for i in 0..1000 {
            controls.read(0, [990, 1015, 1000, 985, 1010][i % 5], &mut section);
            assert!(i < 100 || section == last, "after half a second");
            last = section;
        }
        assert!((section.get(Knob::Fuzz) - 0.23).abs() < 0.01);
    }

    #[test]
    fn a_knob_that_is_off_or_on_an_empty_pin_changes_nothing() {
        let mut section = Settings::default();
        let mut controls = Controls::default();
        for i in 0..4000u32 {
            let anything = (i.wrapping_mul(2_654_435_761) >> 20) as u16;
            controls.read(i as usize % 4, anything, &mut section);
            assert_eq!(controls.apply(section), Settings::default());
        }
        // A pin connected to ground never passes a stored value.
        let mut controls = Controls::default();
        assert!(controls.listen("knob1 volume knob2 fuzz knob3 middle"));
        for number in 0..4 {
            hold(&mut controls, number, 0, &mut section);
        }
        assert_eq!(controls.apply(section), Settings::default());
    }

    #[test]
    fn the_toe_switch_turns_the_rocker_on_and_off() {
        // The potentiometer may be connected either way round.
        for (heel, toe) in [(1300, 2300), (2300, 1300)] {
            let mut controls = calibrated(heel, toe);
            let mut section = Settings::with(&[(Knob::Cutoff, 1000.0)]);
            let mut cutoff = |controls: &mut Controls, reading| {
                hold(controls, ROCKER, reading, &mut section);
                controls.apply(section).get(Knob::Cutoff)
            };
            assert_eq!(cutoff(&mut controls, toe), 1000.0);
            // Still pressed: the rocker stays where it was, at the end.
            assert!((cutoff(&mut controls, 3500) - 5000.0).abs() < 1.0);
            assert_eq!(cutoff(&mut controls, heel), 80.0);
            assert!((cutoff(&mut controls, 1800) - 632.0).abs() < 50.0);
            assert_eq!(cutoff(&mut controls, 3500), 1000.0);
            assert_eq!(cutoff(&mut controls, 1800), 1000.0);
        }
    }

    #[test]
    fn the_master_volume_works_at_once_and_only_makes_it_quieter() {
        let mut controls = Controls::default();
        let mut section = Settings::with(&[(Knob::Volume, 0.4)]);
        assert!(controls.listen("knob1 master"));
        assert_eq!(controls.apply(section), section, "before the first reading");
        for (reading, volume) in [(4095, 0.4), (2048, 0.2), (0, 0.0)] {
            hold(&mut controls, 0, reading, &mut section);
            controls.release(); // a new section changes nothing about it
            let heard = controls.apply(section).get(Knob::Volume);
            assert!((heard - volume).abs() < 0.01, "{reading}: {heard}");
        }
        assert_eq!(section.get(Knob::Volume), 0.4);
        assert!(controls.listen("knob1 off"));
        assert_eq!(controls.apply(section), section);
    }

    #[test]
    fn the_wah_has_enough_resonance_only_while_it_is_on() {
        let mut controls = calibrated(1300, 2300);
        for (stored, heard) in [(0.0, WAH_RESONANCE), (1.0, 1.0)] {
            let mut section = Settings::with(&[(Knob::Resonance, stored)]);
            hold(&mut controls, ROCKER, 1800, &mut section);
            assert_eq!(controls.apply(section).get(Knob::Resonance), stored);
            hold(&mut controls, ROCKER, 3500, &mut section);
            assert_eq!(controls.apply(section).get(Knob::Resonance), heard);
            hold(&mut controls, ROCKER, 1800, &mut section);
            hold(&mut controls, ROCKER, 3500, &mut section);
        }
    }

    #[test]
    fn the_wah_is_not_too_loud() {
        let mut controls = calibrated(1300, 2300);
        hold(&mut controls, ROCKER, 2300, &mut Settings::default());
        hold(&mut controls, ROCKER, 3500, &mut Settings::default());
        // Without distortion, with a lot of it, and with much bass.
        let sounds = [
            Settings::with(&[(Knob::Fuzz, 0.0)]),
            Settings::with(&[(Knob::Fuzz, 0.8), (Knob::Effects, 0.7)]),
            Settings::with(&[(Knob::Bass, 5.0), (Knob::Treble, 7.0)]),
        ];
        for reading in [1300, 1500, 1800, 2300] {
            hold(&mut controls, ROCKER, reading, &mut Settings::default());
            for (number, sound) in sounds.iter().enumerate() {
                let mut string = Pluck::new();
                string.pluck();
                let mut samples: Vec<f32> = (0..24_000).map(|_| string.next_sample()).collect();
                Rig::new(48_000.0).process(&mut samples, &controls.apply(*sound));
                let peak = samples[4800..]
                    .iter()
                    .fold(0.0f32, |max, s| max.max(s.abs()));
                assert!(peak < 0.95, "sound {number} at {reading}: {peak}");
            }
        }
    }

    #[test]
    fn a_shaky_toe_switch_counts_once() {
        let mut controls = calibrated(1300, 2300);
        let section = &mut Settings::default();
        hold(&mut controls, ROCKER, 2300, section);
        for reading in [
            3500, 2300, 3500, 3500, 2300, 3500, 3500, 3500, 3500, 2300, 3500,
        ] {
            controls.read(ROCKER, reading, section);
        }
        hold(&mut controls, ROCKER, 3500, section);
        assert!(controls.on);
    }

    #[test]
    fn unplugging_the_rocker_brings_the_stored_value_back() {
        let mut controls = calibrated(1300, 2300);
        let section = &mut Settings::default();
        hold(&mut controls, ROCKER, 2000, section);
        hold(&mut controls, ROCKER, 3500, section);
        assert_ne!(controls.apply(*section), *section);
        hold(&mut controls, ROCKER, 0, section);
        assert_eq!(controls.apply(*section), *section);
        assert!(!controls.calibrate());
    }

    #[test]
    fn a_calibration_without_movement_changes_nothing() {
        let mut controls = calibrated(1300, 2300);
        let section = &mut Settings::default();
        hold(&mut controls, ROCKER, 2000, section);
        assert!(controls.calibrate());
        assert_eq!(hold(&mut controls, ROCKER, 3500, section), Some(false));
        assert_eq!((controls.heel, controls.toe), (1300, 2300));
    }

    #[test]
    fn the_line_brings_everything_back() {
        let mut controls = calibrated(2310, 1290);
        assert!(controls.listen("knob1 master rocker pitch_steps"));
        let line = controls.line();
        assert_eq!(
            line,
            "knob1 master knob2 off knob3 off rocker pitch_steps heel 2310 toe 1290"
        );
        let mut restarted = Controls::default();
        assert!(restarted.listen(&line));
        assert_eq!(restarted.line(), line);
        for wrong in ["knob4 fuzz", "knob1 reverb", "knob1", "heel -3", "toe x"] {
            assert!(!restarted.listen(wrong), "{wrong}");
        }
        assert_eq!(restarted.line(), line);
    }

    #[test]
    fn the_readings_fit_into_the_serial_buffer() {
        let mut controls = calibrated(1300, 2300);
        controls.listen("knob1 master knob2 fuzz knob3 middle");
        for number in 0..3 {
            controls.read(number, 4095, &mut Settings::default());
        }
        for reading in [0, 2300, 3500] {
            hold(&mut controls, ROCKER, reading, &mut Settings::default());
            let text = controls.readings();
            assert!(text.len() < 100, "{text}");
        }
    }
}
