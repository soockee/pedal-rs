//! The pedal's effects. They only do maths on samples from -1.0 to 1.0, so they
//! can be tested on a computer and run unchanged on the ESP32.

const SAMPLE_RATE: f32 = 48_000.0;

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

    /// Call once per sample. `depth` goes from 0.0 (no effect) to 1.0 (down to silence).
    pub fn process(&mut self, sample: f32, depth: f32) -> f32 {
        self.phase += self.rate_hz / SAMPLE_RATE;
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
}

impl Flanger {
    /// The shortest and the longest delay in samples: 1 ms and 5 ms.
    const SHORTEST: f32 = 48.0;
    const LONGEST: f32 = 240.0;

    pub fn new(rate_hz: f32) -> Self {
        Self {
            rate_hz,
            phase: 0.0,
            // Two spare places, so that the longest delay never reaches the newest sample.
            buffer: vec![0.0; Self::LONGEST as usize + 2],
            position: 0,
        }
    }

    /// Changes the rate while playing, without a click.
    pub fn set_rate(&mut self, rate_hz: f32) {
        self.rate_hz = rate_hz;
    }

    /// Call once per sample. `depth` goes from 0.0 (no copy) to 1.0 (copy as loud as the sound).
    pub fn process(&mut self, sample: f32, depth: f32) -> f32 {
        self.phase += self.rate_hz / SAMPLE_RATE;
        if self.phase >= 1.0 {
            self.phase = 0.0
        }

        let sweep = if self.phase <= 0.5 {
            self.phase * 2.0
        } else {
            2.0 * (1.0 - self.phase)
        };

        let delay_in_samples = Self::SHORTEST + sweep * (Self::LONGEST - Self::SHORTEST);

        let fraction = delay_in_samples % 1.0;
        // The delay usually falls between two samples, so blend both neighbours.
        let older_index = (self.position + self.buffer.len() - delay_in_samples.ceil() as usize)
            % self.buffer.len();
        let newer_index = (self.position + self.buffer.len() - delay_in_samples.floor() as usize)
            % self.buffer.len();

        let copy =
            self.buffer[older_index] * fraction + self.buffer[newer_index] * (1.0 - fraction);

        let output = (sample + (copy * depth)).clamp(-1.0, 1.0);
        self.buffer[self.position] = sample;
        self.position += 1;
        if self.position >= self.buffer.len() {
            self.position = 0
        }
        output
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
        let mut flanger = Flanger::new(2.0);
        let input = |i: usize| i as f32 / 96_000.0;
        (0..48_000)
            .map(|i| {
                let copy = flanger.process(input(i), 1.0) - input(i);
                (input(i) - copy) * 96_000.0
            })
            .collect()
    }

    /// One short click of 0.8, then silence.
    fn click(depth: f32) -> Vec<f32> {
        let mut flanger = Flanger::new(0.5);
        (0..2000)
            .map(|i| flanger.process(if i == 0 { 0.8 } else { 0.0 }, depth))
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
    fn never_gets_too_loud() {
        for sample in [0.9, -0.9] {
            let mut flanger = Flanger::new(2.0);
            assert!((0..5000).all(|_| flanger.process(sample, 1.0).abs() <= 1.0));
        }
    }
}
