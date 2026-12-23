//! The pedal's effects. They only do maths on samples from -1.0 to 1.0, so they
//! can be tested on a computer and run unchanged on the ESP32.

/// Distorts a sample. `amount` goes from 0.0 (clean) to 1.0 (heavy).
pub fn drive(sample: f32, amount: f32) -> f32 {
    // Exercise 1: make the tests below pass. Until then the sound stays clean.
    let _ = amount;
    sample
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
}
