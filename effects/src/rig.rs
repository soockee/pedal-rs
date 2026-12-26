//! All effects joined to one rig, built like Justin Chancellor's: a clean amp and an amp with
//! all the pedals play the same bass at the same time.
//!
//! ```text
//! bass - compressor - tone filter - equalizer -+- clean amp ----------------------------------------+- volume
//!                                              +- tremolo - pitch - chorus - flanger - fuzz - delay -+
//! ```
//!
//! Between the amps and the volume is a small room, which both share.

use crate::{
    Amp, Compressor, Echo, Filter, Flanger, Gate, Pitch, Room, SAMPLE_RATE, SAMPLE_TIME, Tremolo,
};

/// How a knob is called and how far it can be turned.
pub struct KnobInfo {
    /// For files and the serial line.
    pub name: &'static str,
    /// For people.
    pub label: &'static str,
    pub unit: &'static str,
    pub min: f32,
    pub max: f32,
    pub step: f32,
    pub default: f32,
}

impl KnobInfo {
    /// The value for a knob that is turned this far, from 0.0 to 1.0. Frequencies double in even
    /// steps, because that is how the ear hears them.
    pub fn at(&self, travel: f32) -> f32 {
        if self.unit == " Hz" {
            self.min * (self.max / self.min).powf(travel)
        } else {
            self.min + (self.max - self.min) * travel
        }
    }

    /// The other way round: how far the knob is turned for this value.
    pub fn travel(&self, value: f32) -> f32 {
        if self.unit == " Hz" {
            (value / self.min).ln() / (self.max / self.min).ln()
        } else {
            (value - self.min) / (self.max - self.min)
        }
    }
}

macro_rules! knobs {
    ($($knob:ident $name:literal $label:literal $unit:literal $min:literal $max:literal $step:literal $default:literal;)*) => {
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub enum Knob { $($knob),* }

        /// In the order of [`Knob`].
        pub const KNOBS: &[KnobInfo] = &[$(KnobInfo {
            name: $name, label: $label, unit: $unit, min: $min, max: $max, step: $step, default: $default,
        }),*];

        const ALL: &[Knob] = &[$(Knob::$knob),*];
    };
}

knobs! {
    // Knob          name               label          unit    min     max    step  default
    Volume          "volume"           "Level"        ""      0.0     1.0    0.01  0.6;
    Clean           "clean"            "Clean"        ""      0.0     1.0    0.01  0.7;
    Effects         "effects"          "Effects"      ""      0.0     1.0    0.01  0.5;
    Compress        "compress"         "Compress"     ""      0.0     1.0    0.01  0.0;
    Deep            "deep"             "Deep"         " dB"   0.0    12.0    0.5   0.0;
    Bass            "bass"             "Bass"         " dB" -12.0    12.0    0.5   0.0;
    Middle          "middle"           "Middle"       " dB" -12.0    12.0    0.5   4.0;
    Treble          "treble"           "Treble"       " dB" -12.0    24.0    0.5   0.0;
    Presence        "presence"         "Presence"     " dB"   0.0    24.0    0.5   0.0;
    PresenceAt      "presence_at"      "Presence at"  " Hz" 500.0  5000.0   50.0   2300.0;
    Cutoff          "cutoff"           "Cutoff"       " Hz"  80.0  5000.0   10.0   5000.0;
    Resonance       "resonance"        "Resonance"    ""      0.0     1.0    0.01  0.0;
    Touch           "touch"            "Touch"        ""      0.0     1.0    0.01  0.0;
    Sweep           "sweep"            "Sweep"        ""      0.0     1.0    0.01  0.0;
    SweepRate       "sweep_rate"       "Sweep rate"   " Hz"   0.05    5.0    0.05  0.25;
    Fuzz            "fuzz"             "Fuzz"         ""      0.0     1.0    0.01  0.35;
    Split           "split"            "Drive above"  " Hz" 110.0  1000.0   10.0   110.0;
    Bite            "bite"             "Bite"         " Hz" 1000.0  5000.0   50.0  3500.0;
    Gate            "gate"             "Gate"         ""      0.0     1.0    0.01  0.35;
    TremoloRate     "tremolo_rate"     "Rate"         " Hz"   0.1    20.0    0.1   4.0;
    TremoloDepth    "tremolo_depth"    "Depth"        ""      0.0     1.0    0.01  0.0;
    PitchSteps      "pitch_steps"      "Half steps"   ""    -12.0    12.0    1.0   12.0;
    PitchLevel      "pitch_level"      "Level"        ""      0.0     1.0    0.01  0.0;
    PitchDry        "pitch_dry"        "Original"     ""      0.0     1.0    0.01  1.0;
    Chorus          "chorus"           "Chorus"       ""      0.0     1.0    0.01  0.0;
    FlangerRate     "flanger_rate"     "Rate"         " Hz"   0.05    5.0    0.01  0.3;
    FlangerDepth    "flanger_depth"    "Depth"        ""      0.0     1.0    0.01  0.0;
    FlangerFeedback "flanger_feedback" "Feedback"     ""      0.0     0.9    0.01  0.4;
    DelayTime       "delay_time"       "Time"         " ms"  20.0  1000.0    1.0   440.0;
    DelayLevel      "delay_level"      "Level"        ""      0.0     1.0    0.01  0.0;
    DelayFeedback   "delay_feedback"   "Feedback"     ""      0.0     0.9    0.01  0.3;
    RoomLevel       "room"             "Room"         ""      0.0     1.0    0.01  0.0;
}

const COUNT: usize = ALL.len();

/// Where every knob stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings([f32; COUNT]);

impl Default for Settings {
    fn default() -> Self {
        Self(std::array::from_fn(|i| KNOBS[i].default))
    }
}

impl Settings {
    /// The default with some knobs turned.
    pub fn with(changes: &[(Knob, f32)]) -> Self {
        let mut settings = Self::default();
        for &(knob, value) in changes {
            settings.set(knob, value);
        }
        settings
    }

    pub fn get(&self, knob: Knob) -> f32 {
        self.0[knob as usize]
    }

    /// The effects that can be heard, in the order in which the sound goes through them.
    pub fn used(&self) -> Vec<&'static str> {
        use Knob::*;
        let filter = self.get(Cutoff) < 5000.0;
        let effect = |knob| self.get(Effects) > 0.0 && self.get(knob) > 0.0;
        [
            (self.get(Compress) > 0.0, "Compressor"),
            (filter, "Tone filter"),
            (effect(TremoloDepth), "Tremolo"),
            (effect(PitchLevel), "Octave"),
            (effect(Chorus), "Chorus"),
            (effect(FlangerDepth), "Flanger"),
            (effect(Fuzz), "Drive"),
            (effect(DelayLevel), "Delay"),
            (self.get(RoomLevel) > 0.0, "Room"),
        ]
        .into_iter()
        .filter_map(|(used, name)| used.then_some(name))
        .collect()
    }

    /// Stays within the range of the knob.
    pub fn set(&mut self, knob: Knob, value: f32) {
        let info = &KNOBS[knob as usize];
        // Not a number: leave the knob where it is.
        if !value.is_nan() {
            self.0[knob as usize] = value.clamp(info.min, info.max);
        }
    }

    /// One line per knob, like "fuzz 0.35".
    pub fn to_text(&self) -> String {
        KNOBS
            .iter()
            .zip(self.0)
            .map(|(info, value)| format!("{} {value}\n", info.name))
            .collect()
    }

    /// Lines that are not about a knob change nothing, and missing knobs stay at their default.
    pub fn from_text(text: &str) -> Self {
        let mut settings = Self::default();
        for line in text.lines() {
            if let Some((name, value)) = line.trim().split_once(' ')
                && let (Some(knob), Ok(value)) = (Knob::from_name(name), value.parse())
            {
                settings.set(knob, value);
            }
        }
        settings
    }
}

impl Knob {
    pub fn from_name(name: &str) -> Option<Self> {
        let index = KNOBS.iter().position(|info| info.name == name)?;
        Some(ALL[index])
    }

    pub fn all() -> &'static [Self] {
        ALL
    }

    pub fn info(self) -> &'static KnobInfo {
        &KNOBS[self as usize]
    }
}

/// The knobs are looked at once per this many samples, which is a third of a millisecond.
const BLOCK: usize = 16;

fn loudness(decibels: f32) -> f32 {
    10.0_f32.powf(decibels / 20.0)
}

/// What follows from the knobs. Takes long to calculate, so only while one is being turned.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Turned {
    /// How much of the lowest notes is added.
    deep: f32,
    bass: f32,
    middle: f32,
    treble: f32,
    /// How much of the tones around the presence frequency is added.
    presence: f32,
    gain: f32,
    threshold: f32,
    match_loudness: f32,
    ratio: f32,
    bite: f32,
}

impl Turned {
    /// The knobs that [`Turned::new`] looks at.
    const KNOBS: [Knob; 9] = {
        use Knob::*;
        [
            Deep, Bass, Middle, Treble, Presence, Fuzz, Gate, PitchSteps, Bite,
        ]
    };

    fn new(now: &Settings, scale: f32) -> Self {
        use Knob::*;
        let gate = now.get(Gate);
        Self {
            deep: loudness(now.get(Deep)) - 1.0,
            bass: loudness(now.get(Bass)),
            middle: loudness(now.get(Middle)),
            treble: loudness(now.get(Treble)),
            presence: loudness(now.get(Presence)) - 1.0,
            gain: Amp::gain(now.get(Fuzz)),
            threshold: 0.04 * gate * gate,
            // Distortion makes everything loud, so turn it down to match the clean amp.
            match_loudness: 1.0 / (1.0 + 1.2 * now.get(Fuzz)),
            ratio: Pitch::ratio(now.get(PitchSteps)),
            bite: (now.get(Bite) * scale).min(5000.0),
        }
    }
}

pub struct Rig {
    /// The effects count in samples at 48,000 per second. At another rate, times and
    /// frequencies are multiplied so that they come out right.
    scale: f32,
    /// Where the knobs are now. They glide to where they should be, so that nothing clicks.
    now: Settings,
    turned: Turned,
    envelope: f32,
    sweep_phase: f32,
    compressor: Compressor,
    deepest: Filter,
    presence: Filter,
    tone: Filter,
    low: Filter,
    high: Filter,
    gate: Gate,
    tremolo: Tremolo,
    pitch: Pitch,
    chorus: Flanger,
    flanger: Flanger,
    amp: Amp,
    echo: Echo,
    room: Room,
}

impl Rig {
    pub fn new(sample_rate: f32) -> Self {
        let scale = SAMPLE_RATE / sample_rate;
        Self {
            scale,
            now: Settings::default(),
            turned: Turned::new(&Settings::default(), scale),
            envelope: 0.0,
            sweep_phase: 0.0,
            compressor: Compressor::new(scale),
            deepest: Filter::new(),
            presence: Filter::new(),
            tone: Filter::new(),
            low: Filter::new(),
            high: Filter::new(),
            gate: Gate::new(),
            tremolo: Tremolo::new(0.0),
            pitch: Pitch::new(),
            chorus: Flanger::new(0.8 * scale, 8.0 / scale, 11.0 / scale),
            flanger: Flanger::new(0.0, 1.1 / scale, 4.2 / scale),
            amp: Amp::new(scale),
            echo: Echo::new(Knob::DelayTime.info().max / scale),
            room: Room::new(scale),
        }
    }

    /// Puts the knobs there at once, without gliding. For a start, not while playing.
    pub fn jump_to(&mut self, settings: &Settings) {
        self.now = *settings;
        self.turned = Turned::new(settings, self.scale);
    }

    /// Plays a piece of sound through the rig. Needs no new memory, so an audio driver can call it.
    pub fn process(&mut self, samples: &mut [f32], goal: &Settings) {
        for block in samples.chunks_mut(BLOCK) {
            if self.now != *goal {
                let before = self.now;
                let had_room = before.get(Knob::RoomLevel) > 0.0;
                for ((now, goal), info) in self.now.0.iter_mut().zip(goal.0).zip(KNOBS) {
                    *now += (goal - *now) * 0.05;
                    // Arrive, instead of getting closer forever.
                    if (goal - *now).abs() < 0.0005 * (info.max - info.min) {
                        *now = goal;
                    }
                }
                // Or the old sound would wait in the room until it is turned up again.
                if had_room && self.now.get(Knob::RoomLevel) == 0.0 {
                    self.room.clear();
                }
                // The rocker moves all the time, and most of what it can control is not in here.
                if Turned::KNOBS
                    .iter()
                    .any(|&knob| self.now.get(knob) != before.get(knob))
                {
                    self.turned = Turned::new(&self.now, self.scale);
                }
            }
            self.process_block(block, goal);
        }
    }

    fn process_block(&mut self, block: &mut [f32], goal: &Settings) {
        use Knob::*;
        let scale = self.scale;
        let now = self.now;
        let knob = |knob| now.get(knob);
        let Turned {
            deep,
            bass,
            middle,
            treble,
            presence,
            gain,
            threshold,
            match_loudness,
            ratio,
            bite,
        } = self.turned;

        // The tone filter moves with the sweep and with how hard you play.
        let mut wanted = knob(Cutoff);
        if knob(Sweep) > 0.0 || knob(Touch) > 0.0 {
            self.sweep_phase += knob(SweepRate) * scale * block.len() as f32 * SAMPLE_TIME;
            if self.sweep_phase >= 1.0 {
                self.sweep_phase -= 1.0;
            }
            let sweep = 1.0 - (2.0 * self.sweep_phase - 1.0).abs();
            let touch = (self.envelope * 3.0).min(1.0);
            wanted *= 2.0_f32.powf(4.0 * (knob(Sweep) * sweep + knob(Touch) * touch));
        }
        let cutoff = (wanted * scale).min(5000.0);
        // Fully open means no filter at all.
        let filtered = ((5000.0 - wanted) * 0.001).clamp(0.0, 1.0);

        self.tremolo.set_rate(knob(TremoloRate) * scale);
        self.flanger.set_rate(knob(FlangerRate) * scale);
        self.echo.set_time(goal.get(DelayTime) / scale);

        let mut squeeze = self.compressor.gain(block, knob(Compress));
        let presence_at = (knob(PresenceAt) * scale).min(5000.0);

        for sample in block {
            self.envelope = (self.envelope * 0.9997).max(sample.abs());

            let mut input = *sample;
            if deep > 0.0 {
                input += deep * self.deepest.process(input, 110.0 * scale, 0.0);
            }
            if filtered > 0.0 {
                let tone = self.tone.process(input, cutoff, knob(Resonance));
                input += (tone - input) * filtered;
            }
            let low = self.low.process(input, 200.0 * scale, 0.0);
            let high = self.high.process_high(input, 2000.0 * scale);
            // No limit here: a hard cut would crackle, and the end of the rig has one.
            let mut input = low * bass + (input - low - high) * middle + high * treble;
            if presence > 0.0 {
                input += presence * self.presence.process_band(input, presence_at);
            }

            // Before both amps, so that hum and hiss stop in the clean amp too.
            let input = input * self.gate.process(input, threshold);
            // After the gate, or it would hear the hiss louder than it is.
            let input = input * squeeze();
            let mut wet = 0.0;
            if knob(Effects) > 0.0 {
                wet = self.tremolo.process(input, knob(TremoloDepth));
                if knob(PitchLevel) > 0.0 {
                    let shifted = self.pitch.process(wet, ratio);
                    wet = (wet * knob(PitchDry) + shifted * knob(PitchLevel)).clamp(-1.0, 1.0);
                }
                if knob(Chorus) > 0.0 {
                    wet = self.chorus.process(wet, 0.8 * knob(Chorus), 0.0);
                }
                if knob(FlangerDepth) > 0.0 {
                    wet = self
                        .flanger
                        .process(wet, knob(FlangerDepth), knob(FlangerFeedback));
                }
                wet = self.amp.process(wet, gain, bite, knob(Split)) * match_loudness;
            }
            // The delay always runs, so that old echoes never wait in it.
            let wet = self
                .echo
                .process(wet, knob(DelayLevel), knob(DelayFeedback));

            let mut output = input * knob(Clean) + wet * knob(Effects);
            if knob(RoomLevel) > 0.0 {
                output += self.room.process(output) * knob(RoomLevel);
            }
            *sample = (output * knob(Volume)).clamp(-1.0, 1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::TAU;

    fn note(hz: f32, level: f32, seconds: f32, rate: f32) -> Vec<f32> {
        (0..(seconds * rate) as usize)
            .map(|i| level * ((i as f64 * hz as f64 / rate as f64).fract() as f32 * TAU).sin())
            .collect()
    }

    fn play(sound: &[f32], settings: &Settings, rate: f32) -> Vec<f32> {
        let mut rig = Rig::new(rate);
        rig.jump_to(settings);
        let mut out = sound.to_vec();
        out.chunks_mut(64)
            .for_each(|part| rig.process(part, settings));
        out
    }

    fn rms(sound: &[f32]) -> f32 {
        (sound.iter().map(|s| s * s).sum::<f32>() / sound.len() as f32).sqrt()
    }

    /// Only the clean amp, nothing else.
    const PLAIN: [(Knob, f32); 5] = [
        (Knob::Gate, 0.0),
        (Knob::Volume, 1.0),
        (Knob::Clean, 1.0),
        (Knob::Effects, 0.0),
        (Knob::Middle, 0.0),
    ];

    #[test]
    fn plain_settings_change_nothing() {
        let sound = note(110.0, 0.5, 0.2, 48_000.0);
        let out = play(&sound, &Settings::with(&PLAIN), 48_000.0);
        for (out, sample) in out.iter().zip(&sound) {
            assert!((out - sample).abs() < 0.0001);
        }
    }

    #[test]
    fn every_knob_changes_the_sound() {
        // Loud, quiet, then silent, so that the gate and the echoes are heard too.
        let mut sound = note(110.0, 0.4, 0.5, 48_000.0);
        sound
            .iter_mut()
            .enumerate()
            .for_each(|(i, s)| *s += 0.1 * (i as f32 * 0.5).sin());
        sound.extend(note(110.0, 0.006, 0.5, 48_000.0));
        // With everything switched on, turn one knob after the other.
        let mut on = Settings::default();
        for (knob, value) in [
            (Knob::Cutoff, 400.0),
            (Knob::Resonance, 0.5),
            (Knob::Presence, 6.0),
            (Knob::Touch, 0.3),
            (Knob::Sweep, 0.3),
            (Knob::TremoloDepth, 0.5),
            (Knob::PitchLevel, 0.5),
            (Knob::Chorus, 0.5),
            (Knob::FlangerDepth, 0.5),
            (Knob::DelayLevel, 0.5),
            (Knob::DelayTime, 150.0),
        ] {
            on.set(knob, value);
        }
        let before = play(&sound, &on, 48_000.0);
        for &knob in Knob::all() {
            let mut turned = on;
            let info = knob.info();
            let to = if on.get(knob) > (info.min + info.max) / 2.0 {
                info.min
            } else {
                info.max
            };
            turned.set(knob, to);
            let after = play(&sound, &turned, 48_000.0);
            let change: Vec<f32> = before.iter().zip(&after).map(|(a, b)| a - b).collect();
            assert!(
                rms(&change) > 0.001,
                "{} changes only {}",
                info.name,
                rms(&change)
            );
        }
    }

    #[test]
    fn the_gate_silences_hiss_but_not_notes() {
        // As loud as the hum and hiss of a real bass with its treble up.
        let hiss = note(50.0, 0.003, 1.0, 48_000.0);
        let quiet_note = note(110.0, 0.03, 1.0, 48_000.0);
        let settings = Settings::with(&[(Knob::Clean, 0.5), (Knob::Fuzz, 0.4)]);
        assert!(rms(&play(&hiss, &settings, 48_000.0)[24_000..]) < 1e-5);
        assert!(rms(&play(&quiet_note, &settings, 48_000.0)[24_000..]) > 0.01);
    }

    #[test]
    fn the_compressor_brings_loud_and_quiet_notes_together() {
        let difference = |compress| {
            let settings = Settings::with(&[(Knob::Effects, 0.0), (Knob::Compress, compress)]);
            let loud = |level| {
                let sound = note(110.0, level, 1.0, 48_000.0);
                rms(&play(&sound, &settings, 48_000.0)[24_000..])
            };
            loud(0.3) / loud(0.05)
        };
        assert!((difference(0.0) - 6.0).abs() < 0.1);
        assert!(difference(1.0) < 2.5, "{}", difference(1.0));
    }

    #[test]
    fn no_old_sound_waits_in_the_room() {
        let (mut on, mut off) = (Settings::default(), Settings::default());
        on.set(Knob::RoomLevel, 1.0);
        off.set(Knob::RoomLevel, 0.0);
        let mut rig = Rig::new(SAMPLE_RATE);
        rig.jump_to(&on);
        rig.process(&mut note(110.0, 0.5, 0.5, SAMPLE_RATE), &on);
        rig.process(&mut vec![0.0; 48_000], &off);
        let mut after = vec![0.0; 24_000];
        rig.process(&mut after, &on);
        assert!(after.iter().all(|s| s.abs() < 1e-5), "{}", rms(&after));
    }

    #[test]
    fn presence_lifts_its_own_tones_and_leaves_low_ones() {
        let lift = |hz| {
            let with = |presence| {
                let settings = Settings::with(&[
                    (Knob::Effects, 0.0),
                    (Knob::Gate, 0.0),
                    (Knob::Presence, presence),
                    (Knob::PresenceAt, 2300.0),
                ]);
                let sound = note(hz, 0.02, 0.5, 48_000.0);
                rms(&play(&sound, &settings, 48_000.0)[12_000..])
            };
            with(12.0) / with(0.0)
        };
        assert!((lift(2300.0) - 4.0).abs() < 0.3, "{}", lift(2300.0));
        assert!((lift(80.0) - 1.0).abs() < 0.1, "{}", lift(80.0));
    }

    #[test]
    fn deep_adds_low_notes() {
        let sound = note(60.0, 0.05, 0.5, 48_000.0);
        let loud = |deep| {
            let settings = Settings::with(&[(Knob::Effects, 0.0), (Knob::Deep, deep)]);
            rms(&play(&sound, &settings, 48_000.0)[12_000..])
        };
        assert!(loud(12.0) > 1.5 * loud(0.0));
    }

    #[test]
    fn the_two_amps_do_not_cancel_each_other() {
        for fuzz in [0.0, 0.5] {
            for hz in [41.0, 60.0, 80.0, 110.0, 160.0, 220.0, 330.0, 500.0, 800.0] {
                let sound = note(hz, 0.2, 0.5, 48_000.0);
                let with = |clean, effects| {
                    let settings = Settings::with(&[
                        (Knob::Volume, 1.0),
                        (Knob::Middle, 0.0),
                        (Knob::Gate, 0.0),
                        (Knob::Fuzz, fuzz),
                        (Knob::Clean, clean),
                        (Knob::Effects, effects),
                    ]);
                    rms(&play(&sound, &settings, 48_000.0)[12_000..])
                };
                let (clean, both) = (with(0.5, 0.0), with(0.5, 0.5));
                assert!(
                    both > 0.8 * clean,
                    "{hz} Hz, fuzz {fuzz}: {clean} alone, {both} together"
                );
            }
        }
    }

    #[test]
    fn sounds_the_same_at_every_sample_rate() {
        // How loud the sound is in each twentieth of a second.
        let shape = |rate: f32| -> Vec<f32> {
            let mut sound = note(110.0, 0.4, 0.3, rate);
            sound.resize((1.5 * rate) as usize, 0.0);
            let settings = Settings::with(&[
                (Knob::Cutoff, 600.0),
                (Knob::DelayLevel, 0.8),
                (Knob::DelayTime, 350.0),
                (Knob::TremoloDepth, 0.5),
                (Knob::Fuzz, 0.5),
            ]);
            play(&sound, &settings, rate)
                .chunks_exact((rate / 20.0) as usize)
                .map(rms)
                .collect()
        };
        let expected = shape(48_000.0);
        for rate in [44_100.0, 96_000.0] {
            for (i, (a, b)) in expected.iter().zip(shape(rate)).enumerate() {
                assert!((a - b).abs() < 0.03, "{rate} Hz, part {i}: {a} and {b}");
            }
        }
    }

    #[test]
    fn wild_turning_never_breaks_it() {
        let mut rig = Rig::new(48_000.0);
        let mut random = 7u32;
        let mut next = || {
            random = random.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (random >> 8) as f32 / (1 << 24) as f32
        };
        for _ in 0..300 {
            let mut settings = Settings::default();
            for &knob in Knob::all() {
                let info = knob.info();
                settings.set(knob, info.min + (info.max - info.min) * next());
            }
            let mut sound: Vec<f32> = (0..1000).map(|_| 2.0 * next() - 1.0).collect();
            rig.process(&mut sound, &settings);
            assert!(sound.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
        }
        // And it calms down again.
        let mut silence = vec![0.0; 96_000];
        rig.process(&mut silence, &Settings::default());
        assert!(
            rms(&silence[90_000..]) < 0.0005,
            "{}",
            rms(&silence[90_000..])
        );
    }

    #[test]
    fn every_knob_arrives() {
        // A knob that never arrives costs the ESP32 a third of its time.
        for from in [0.0, 1.0] {
            let (mut rig, mut settings) = (Rig::new(48_000.0), Settings::default());
            for &knob in Knob::all() {
                let info = knob.info();
                settings.set(knob, info.min + (info.max - info.min) * from);
            }
            rig.process(&mut [0.0; 9600], &settings);
            assert_eq!(rig.now, settings);
            rig.process(&mut [0.0; 9600], &Settings::default());
            assert_eq!(rig.now, Settings::default());
        }
    }

    #[test]
    fn turning_one_knob_calculates_what_follows_from_it() {
        for &knob in Knob::all() {
            for value in [knob.info().min, knob.info().max] {
                let mut rig = Rig::new(48_000.0);
                let settings = Settings::with(&[(knob, value)]);
                rig.process(&mut [0.0; 9600], &settings);
                let expected = Turned::new(&settings, rig.scale);
                assert_eq!(rig.turned, expected, "{}", knob.info().name);
            }
        }
    }

    #[test]
    fn a_knob_can_be_turned_from_end_to_end() {
        for &knob in Knob::all() {
            let info = knob.info();
            assert_eq!((info.travel(info.min), info.travel(info.max)), (0.0, 1.0));
            for travel in [0.0, 0.2, 0.5, 1.0] {
                assert!((info.travel(info.at(travel)) - travel).abs() < 0.001);
            }
        }
        // The middle of 80 to 5000 Hz is three octaves from both ends.
        assert!((Knob::Cutoff.info().at(0.5) - 632.0).abs() < 1.0);
    }

    #[test]
    fn knobs_are_found_by_name_and_stay_in_range() {
        for &knob in Knob::all() {
            let info = knob.info();
            assert_eq!(Knob::from_name(info.name), Some(knob));
            assert!(
                info.min <= info.default && info.default <= info.max,
                "{}",
                info.name
            );
        }
        assert_eq!(Knob::from_name("reverb"), None);
        let mut settings = Settings::default();
        settings.set(Knob::Clean, 7.0);
        assert_eq!(settings.get(Knob::Clean), 1.0);
        settings.set(Knob::Clean, f32::NAN);
        assert_eq!(settings.get(Knob::Clean), 1.0);
    }
}
