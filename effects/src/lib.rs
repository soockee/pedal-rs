//! The pedal's effects. They only do maths on samples from -1.0 to 1.0, so they
//! can be tested on a computer and run unchanged on the ESP32.

mod amp;
mod compressor;
mod echo;
mod pitch;
mod pluck;
mod rig;
mod room;

pub use amp::{Amp, Gate};
pub use compressor::Compressor;
pub use echo::Echo;
pub use pitch::Pitch;
pub use pluck::Pluck;
pub use rig::{KNOBS, Knob, KnobInfo, Rig, Settings};
pub use room::Room;

pub(crate) const SAMPLE_RATE: f32 = 48_000.0;
/// Multiplying is much faster than dividing on the ESP32.
pub(crate) const SAMPLE_TIME: f32 = 1.0 / SAMPLE_RATE;

/// Distorts a sample. `amount` goes from 0.0 (clean) to 1.0 (heavy).
pub fn drive(sample: f32, amount: f32) -> f32 {
    (sample * (1.0 + amount)).clamp(-1.0, 1.0)
}

/// Makes the sound get quieter and louder over and over.
pub struct Tremolo {
    /// How many times per second the sound gets quiet.
    rate_hz: f32,
    /// Where we are in the current cycle: 0.0 is the start, 1.0 is the end.
    phase: f32,
}

impl Tremolo {
    pub fn new(rate_hz: f32) -> Self {
        Self {
            rate_hz,
            phase: 0.0,
        }
    }

    /// Changes the rate while playing, without a click.
    pub fn set_rate(&mut self, rate_hz: f32) {
        self.rate_hz = rate_hz;
    }

    /// Call once per sample. `depth` goes from 0.0 (no effect) to 1.0 (down to silence).
    pub fn process(&mut self, sample: f32, depth: f32) -> f32 {
        self.phase += self.rate_hz * SAMPLE_TIME;
        if self.phase >= 1.0 {
            self.phase = 0.0
        }
        let dip = if self.phase <= 0.5 {
            self.phase * 2.0
        } else {
            2.0 * (1.0 - self.phase)
        };
        sample * (1.0 - depth * dip)
    }
}

/// Repeats the sound after a while, like an echo.
pub struct Delay {
    /// The last samples, one for each step of the delay time.
    buffer: Vec<f32>,
    /// The place in the buffer that is used next.
    position: usize,
}

impl Delay {
    /// `milliseconds` is the time between two echoes.
    pub fn new(milliseconds: f32) -> Self {
        let length = (milliseconds / 1000.0 * SAMPLE_RATE).round() as usize;
        Self {
            buffer: vec![0.0; length],
            position: 0,
        }
    }

    /// Call once per sample. `feedback` goes from 0.0 (no echo) to 1.0 (echoes never fade).
    pub fn process(&mut self, sample: f32, feedback: f32) -> f32 {
        let echo = self.buffer[self.position];
        let output = (sample + echo).clamp(-1.0, 1.0);
        self.buffer[self.position] = output * feedback;
        self.position += 1;
        if self.position >= self.buffer.len() {
            self.position = 0
        }
        output
    }
}

/// Mixes the sound with a copy whose delay slowly glides back and forth.
pub struct Flanger {
    /// How many times per second the delay glides from short to long and back.
    rate_hz: f32,
    /// Where we are in the current cycle: 0.0 is the start, 1.0 is the end.
    phase: f32,
    /// The last samples, enough for the longest delay.
    buffer: Vec<f32>,
    /// The place in the buffer that is written next.
    position: usize,
    /// The shortest and the longest delay in samples.
    shortest: f32,
    longest: f32,
}

impl Flanger {
    /// The delay glides between `shortest_ms` and `longest_ms`. About 1 to 5 ms is a flanger,
    /// about 8 to 12 ms is a chorus.
    pub fn new(rate_hz: f32, shortest_ms: f32, longest_ms: f32) -> Self {
        let (shortest, longest) = (
            shortest_ms * SAMPLE_RATE / 1000.0,
            longest_ms * SAMPLE_RATE / 1000.0,
        );
        Self {
            rate_hz,
            phase: 0.0,
            // Two spare places, so that the longest delay never reaches the newest sample.
            buffer: vec![0.0; longest.ceil() as usize + 2],
            position: 0,
            shortest,
            longest,
        }
    }

    /// Changes the rate while playing, without a click.
    pub fn set_rate(&mut self, rate_hz: f32) {
        self.rate_hz = rate_hz;
    }

    /// Call once per sample. `depth` goes from 0.0 (no copy) to 1.0 (copy as loud as the sound).
    /// `feedback` goes from 0.0 (one copy) to 0.9 (copies of copies, a hollow, singing sound).
    pub fn process(&mut self, sample: f32, depth: f32, feedback: f32) -> f32 {
        self.phase += self.rate_hz * SAMPLE_TIME;
        if self.phase >= 1.0 {
            self.phase = 0.0
        }

        let sweep = if self.phase <= 0.5 {
            self.phase * 2.0
        } else {
            2.0 * (1.0 - self.phase)
        };

        // Slower at both ends, like the flanger on the recording of Forty Six & 2.
        let sweep = sweep * sweep * (3.0 - 2.0 * sweep);
        let delay_in_samples = self.shortest + sweep * (self.longest - self.shortest);

        // Whole numbers and only additions: the ESP32 needs very long for divisions.
        let whole = delay_in_samples as usize;
        let fraction = delay_in_samples - whole as f32;
        let mut newer_index = self.position + self.buffer.len() - whole;
        if newer_index >= self.buffer.len() {
            newer_index -= self.buffer.len();
        }
        let older_index = if newer_index == 0 {
            self.buffer.len() - 1
        } else {
            newer_index - 1
        };

        let copy =
            self.buffer[older_index] * fraction + self.buffer[newer_index] * (1.0 - fraction);

        let output = (sample + (copy * depth)).clamp(-1.0, 1.0);
        self.buffer[self.position] = (sample + copy * feedback).clamp(-1.0, 1.0);
        self.position += 1;
        if self.position >= self.buffer.len() {
            self.position = 0
        }
        output
    }
}

/// Lets low notes through and holds back high ones.
pub struct Filter {
    /// The output so far. It always moves towards the sample.
    low: f32,
    /// How fast `low` is moving right now, and in which direction.
    speed: f32,
}

impl Filter {
    #[allow(clippy::new_without_default)] // all effects are made with new
    pub fn new() -> Self {
        Self {
            low: 0.0,
            speed: 0.0,
        }
    }

    /// Call once per sample. `cutoff_hz` goes from 50.0 to 5000.0: higher notes get quieter.
    /// `resonance` goes from 0.0 (even) to 1.0 (notes at the cutoff get much louder).
    pub fn process(&mut self, sample: f32, cutoff_hz: f32, resonance: f32) -> f32 {
        // How much can change within one sample. A higher cutoff lets `low` move faster.
        let step = std::f32::consts::TAU * SAMPLE_TIME * cutoff_hz;
        // The brake. With little of it, `low` swings past the sample, and that is the resonance.
        let damping = 1.4 - 1.2 * resonance;

        let pull = sample - self.low - damping * self.speed;
        self.speed += step * pull;
        self.low += step * self.speed;
        self.low.clamp(-1.0, 1.0)
    }

    /// The opposite: lets high notes through and holds back low ones.
    pub fn process_high(&mut self, sample: f32, cutoff_hz: f32) -> f32 {
        let step = std::f32::consts::TAU * SAMPLE_TIME * cutoff_hz;
        let high = sample - self.low - 1.4 * self.speed;
        self.speed += step * high;
        self.low += step * self.speed;
        high
    }

    /// Only the tones around `hz`, as loud as they are.
    pub fn process_band(&mut self, sample: f32, hz: f32) -> f32 {
        const DAMPING: f32 = 1.0;
        let step = std::f32::consts::TAU * SAMPLE_TIME * hz;
        self.speed += step * (sample - self.low - DAMPING * self.speed);
        self.low += step * self.speed;
        self.speed * DAMPING
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence_stays_silent() {
        assert_eq!(drive(0.0, 1.0), 0.0);
    }

    #[test]
    fn clean_at_zero() {
        assert!((drive(0.1, 0.0) - 0.1).abs() < 0.01);
    }

    #[test]
    fn more_drive_makes_quiet_sounds_louder() {
        assert!(drive(0.1, 1.0) > drive(0.1, 0.5));
        assert!(drive(0.1, 0.5) > drive(0.1, 0.0));
    }

    #[test]
    fn never_gets_too_loud() {
        for sample in [-1.0, -0.5, 0.5, 1.0] {
            assert!(drive(sample, 1.0).abs() <= 1.0);
        }
    }

    #[test]
    fn treats_both_halves_of_the_wave_the_same() {
        assert_eq!(drive(-0.3, 0.7), -drive(0.3, 0.7));
    }

    #[test]
    fn faint_noise_stays_faint() {
        assert!(drive(0.0001, 0.5).abs() < 0.1);
    }
}

#[cfg(test)]
mod tremolo_tests {
    use super::*;

    /// One second of a constant 0.5 through the tremolo, so only the volume change is left.
    fn one_second(rate_hz: f32, depth: f32) -> Vec<f32> {
        let mut tremolo = Tremolo::new(rate_hz);
        (0..48_000).map(|_| tremolo.process(0.5, depth)).collect()
    }

    #[test]
    fn no_depth_changes_nothing() {
        assert!(
            one_second(5.0, 0.0)
                .iter()
                .all(|out| (out - 0.5).abs() < 0.001)
        );
    }

    #[test]
    fn full_depth_goes_from_silent_to_full_volume() {
        let out = one_second(5.0, 1.0);
        assert!(out.iter().any(|out| out.abs() < 0.01), "never gets silent");
        assert!(
            out.iter().any(|out| *out > 0.49),
            "never reaches full volume"
        );
    }

    #[test]
    fn half_depth_never_gets_silent() {
        let out = one_second(5.0, 0.5);
        assert!(out.iter().any(|out| *out < 0.3), "does not get quieter");
        assert!(out.iter().all(|out| *out > 0.2), "gets too quiet");
    }

    #[test]
    fn never_louder_than_the_input_and_never_flipped() {
        assert!(
            one_second(5.0, 1.0)
                .iter()
                .all(|out| (-0.001..=0.501).contains(out))
        );
    }

    #[test]
    fn repeats_at_the_chosen_rate() {
        for rate_hz in [4.0, 10.0] {
            let out = one_second(rate_hz, 1.0);
            // Count how often the volume falls below half.
            let dips = out
                .windows(2)
                .filter(|w| w[0] >= 0.25 && w[1] < 0.25)
                .count();
            assert!(
                (dips as f32 - rate_hz).abs() <= 1.0,
                "{dips} dips at {rate_hz} Hz"
            );
        }
    }

    #[test]
    fn changes_smoothly_without_clicks() {
        let out = one_second(5.0, 1.0);
        assert!(out.windows(2).all(|w| (w[1] - w[0]).abs() < 0.001));
    }
}

#[cfg(test)]
mod delay_tests {
    use super::*;

    /// A delay of 10 milliseconds is 480 samples long.
    const LENGTH: usize = 480;

    /// One short click of 0.8, then silence, through a delay of 480 samples.
    fn click(feedback: f32) -> Vec<f32> {
        let mut delay = Delay::new(10.0);
        (0..2000)
            .map(|i| delay.process(if i == 0 { 0.8 } else { 0.0 }, feedback))
            .collect()
    }

    fn assert_close(actual: f32, expected: f32) {
        assert!(
            (actual - expected).abs() < 0.001,
            "expected {expected}, got {actual}"
        );
    }

    #[test]
    fn the_original_sound_comes_through_at_once() {
        assert_close(click(0.5)[0], 0.8);
    }

    #[test]
    fn no_feedback_means_no_echo() {
        assert!(click(0.0)[1..].iter().all(|out| *out == 0.0));
    }

    #[test]
    fn the_echo_comes_after_the_delay_time() {
        let out = click(0.5);
        assert!(
            out[1..LENGTH].iter().all(|out| *out == 0.0),
            "the echo comes too early"
        );
        assert_close(out[LENGTH], 0.4);
    }

    #[test]
    fn the_echoes_repeat_and_fade() {
        let out = click(0.5);
        assert_close(out[2 * LENGTH], 0.2);
        assert_close(out[3 * LENGTH], 0.1);
    }

    #[test]
    fn every_sample_gets_its_own_echo() {
        let mut delay = Delay::new(10.0);
        // Rises from 0.0 to 0.48, then silence.
        let input = |i: usize| if i < LENGTH { i as f32 / 1000.0 } else { 0.0 };
        let out: Vec<f32> = (0..2 * LENGTH)
            .map(|i| delay.process(input(i), 0.5))
            .collect();
        for i in 0..LENGTH {
            assert_close(out[LENGTH + i], 0.5 * input(i));
        }
    }

    #[test]
    fn never_gets_too_loud() {
        for sample in [0.9, -0.9] {
            let mut delay = Delay::new(10.0);
            assert!((0..5000).all(|_| delay.process(sample, 0.9).abs() <= 1.0));
        }
    }
}

#[cfg(test)]
mod flanger_tests {
    use super::*;

    /// The delay of the copy, in samples, for each moment of one second at 2 Hz.
    /// The input rises steadily, so how far the copy lags behind shows its delay.
    fn delays() -> Vec<f32> {
        let mut flanger = Flanger::new(2.0, 1.0, 5.0);
        let input = |i: usize| i as f32 / 96_000.0;
        (0..48_000)
            .map(|i| {
                let copy = flanger.process(input(i), 1.0, 0.0) - input(i);
                (input(i) - copy) * 96_000.0
            })
            .collect()
    }

    /// One short click of 0.8, then silence.
    fn click(depth: f32) -> Vec<f32> {
        let mut flanger = Flanger::new(0.5, 1.0, 5.0);
        (0..2000)
            .map(|i| flanger.process(if i == 0 { 0.8 } else { 0.0 }, depth, 0.0))
            .collect()
    }

    #[test]
    fn no_depth_changes_nothing() {
        let out = click(0.0);
        assert_eq!(out[0], 0.8);
        assert!(out[1..].iter().all(|out| *out == 0.0));
    }

    #[test]
    fn the_original_sound_comes_through_at_once() {
        assert!((click(0.5)[0] - 0.8).abs() < 0.001);
    }

    #[test]
    fn one_copy_comes_after_the_shortest_delay() {
        let out = click(0.5);
        // The copy may be shared by two neighbouring samples.
        let copy: f32 = out[46..52].iter().sum();
        assert!((copy - 0.4).abs() < 0.01, "expected 0.4, got {copy}");
        let rest = out[1..46].iter().chain(&out[52..]);
        assert!(
            rest.into_iter().all(|out| *out == 0.0),
            "more than one copy"
        );
    }

    #[test]
    fn the_delay_goes_from_short_to_long_and_back() {
        let delays = delays();
        // At 2 Hz, one cycle is 24,000 samples.
        for (moment, expected) in [
            (6_000, 144.0),
            (12_000, 240.0),
            (18_000, 144.0),
            (24_000, 48.0),
            (36_000, 240.0),
        ] {
            let delay = delays[moment];
            assert!(
                (delay - expected).abs() < 2.0,
                "sample {moment}: expected a delay of {expected}, got {delay}"
            );
        }
    }

    #[test]
    fn the_delay_glides_without_steps() {
        // At the very start, the copy still comes from the empty buffer.
        for (i, pair) in delays().windows(2).enumerate().skip(300) {
            let step = (pair[1] - pair[0]).abs();
            assert!(step < 0.1, "the delay jumps by {step} at sample {i}");
        }
    }

    #[test]
    fn feedback_adds_copies_of_the_copy() {
        let mut flanger = Flanger::new(0.0, 1.0, 5.0);
        let out: Vec<f32> = (0..200)
            .map(|i| flanger.process(if i == 0 { 0.8 } else { 0.0 }, 0.5, 0.5))
            .collect();
        for (moment, expected) in [(48, 0.4), (96, 0.2), (144, 0.1)] {
            assert!((out[moment] - expected).abs() < 0.001, "sample {moment}");
        }
    }

    #[test]
    fn never_gets_too_loud() {
        for sample in [0.9, -0.9] {
            let mut flanger = Flanger::new(2.0, 1.0, 5.0);
            assert!((0..5000).all(|_| flanger.process(sample, 1.0, 0.9).abs() <= 1.0));
        }
    }
}

#[cfg(test)]
mod filter_tests {
    use super::*;

    /// How loud a note comes out: 1.0 means unchanged, 0.5 means half as loud.
    fn loudness(note_hz: f32, cutoff_hz: f32, resonance: f32) -> f32 {
        let mut filter = Filter::new();
        let out: Vec<f32> = (0..48_000)
            .map(|i| {
                let turns = (i as f32 * note_hz / 48_000.0).fract();
                let sample = 0.1 * (turns * std::f32::consts::TAU).sin();
                filter.process(sample, cutoff_hz, resonance)
            })
            .collect();
        // The first half is left out, because the filter needs a moment to settle.
        out[24_000..]
            .iter()
            .fold(0.0, |max, out| out.abs().max(max))
            / 0.1
    }

    fn assert_loudness(actual: f32, expected: f32) {
        assert!(
            (actual - expected).abs() < 0.1 * expected,
            "expected a loudness of {expected}, got {actual}"
        );
    }

    #[test]
    fn follows_a_sound_that_stands_still() {
        let mut filter = Filter::new();
        let out: Vec<f32> = (0..4800).map(|_| filter.process(0.5, 500.0, 0.0)).collect();
        assert!(out[0] < 0.1, "jumps to the sample at once: {}", out[0]);
        assert!(
            (out[4799] - 0.5).abs() < 0.001,
            "expected 0.5 in the end, got {}",
            out[4799]
        );
    }

    #[test]
    fn low_notes_pass_unchanged() {
        for resonance in [0.0, 1.0] {
            assert_loudness(loudness(50.0, 1000.0, resonance), 1.0);
        }
    }

    #[test]
    fn high_notes_get_quieter() {
        // Two octaves above the cutoff, 16 times quieter.
        assert_loudness(loudness(2000.0, 500.0, 0.0), 1.0 / 16.0);
    }

    #[test]
    fn the_cutoff_is_in_hz() {
        for cutoff_hz in [100.0, 1000.0] {
            assert_loudness(loudness(cutoff_hz, cutoff_hz, 0.0), 1.0 / 1.4);
        }
    }

    #[test]
    fn resonance_makes_notes_at_the_cutoff_louder() {
        assert_loudness(loudness(500.0, 500.0, 0.5), 1.0 / 0.8);
        assert_loudness(loudness(500.0, 500.0, 1.0), 1.0 / 0.2);
    }

    #[test]
    fn stays_calm_at_every_setting() {
        for cutoff_hz in [50.0, 5000.0] {
            for resonance in [0.0, 1.0] {
                let mut filter = Filter::new();
                // The harshest sound there is, then silence.
                for i in 0..4800 {
                    let sample = if i % 2 == 0 { 1.0 } else { -1.0 };
                    filter.process(sample, cutoff_hz, resonance);
                }
                let rest = (0..48_000).fold(0.0, |_, _| filter.process(0.0, cutoff_hz, resonance));
                assert!(
                    rest.abs() < 0.001,
                    "{cutoff_hz} Hz, resonance {resonance}: still {rest} after a second of silence"
                );
            }
        }
    }

    #[test]
    fn never_gets_too_loud() {
        let mut filter = Filter::new();
        for i in 0..48_000 {
            // A note at the cutoff, where the resonance is strongest.
            let sample = 0.9 * (i as f32 * 500.0 / 48_000.0 * std::f32::consts::TAU).sin();
            let out = filter.process(sample, 500.0, 1.0);
            assert!(out.abs() <= 1.0, "got {out} at sample {i}");
        }
    }
}
