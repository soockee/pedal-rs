//! The pedal's effects. They only do maths on samples from -1.0 to 1.0, so they
//! can be tested on a computer and run unchanged on the ESP32.

const SAMPLE_RATE: f32 = 48_000.0;

/// Distorts a sample. `amount` goes from 0.0 (clean) to 1.0 (heavy).
pub fn drive(sample: f32, amount: f32) -> f32 {
    let r = sample * (1.0 + amount);
    r.clamp(-1.0, 1.0)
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
