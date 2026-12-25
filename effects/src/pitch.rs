/// Plays every note higher or lower, like a Whammy pedal, and best with one note at a time.
///
/// It reads the last samples faster (higher) or slower (lower) than they arrive. So it runs out
/// of samples again and again, and then jumps to a place where the wave looks the same.
pub struct Pitch {
    buffer: Vec<f32>,
    position: usize,
    /// How far back the current place is, in samples.
    delay: f32,
    /// The place it came from, and how much of it is still heard.
    old_delay: f32,
    fade: f32,
}

/// The lowest D of a bass has a wave of 1307 samples. A jump must be able to skip a whole one.
const LONGEST_WAVE: usize = 1400;
const NEAREST: usize = 8;
const FADE: f32 = 256.0;

impl Pitch {
    #[allow(clippy::new_without_default)] // all effects are made with new
    pub fn new() -> Self {
        Self {
            buffer: vec![0.0; 4096], // a power of two, so finding a place is quick
            position: 0,
            delay: 300.0,
            old_delay: 300.0,
            fade: 0.0,
        }
    }

    /// How much faster to read: 12 half steps up are an octave, twice as fast.
    pub fn ratio(half_steps: f32) -> f32 {
        2.0_f32.powf(half_steps / 12.0)
    }

    fn whole(&self, delay: usize) -> f32 {
        self.buffer[(self.position + self.buffer.len() - delay) & (self.buffer.len() - 1)]
    }

    fn back(&self, delay: f32) -> f32 {
        let newer = delay as usize;
        let fraction = delay - newer as f32;
        self.whole(newer) * (1.0 - fraction) + self.whole(newer + 1) * fraction
    }

    /// How different the wave is at two places. Looks at 40 samples, spread over `40 * stride`.
    /// Gives up once it is more than `limit`, because then another place is already better.
    fn difference(&self, here: usize, there: usize, stride: usize, limit: f32) -> f32 {
        let mut sum = 0.0;
        for part in 0..5 {
            for i in part * 8..part * 8 + 8 {
                sum += (self.whole(here + i * stride) - self.whole(there + i * stride)).abs();
            }
            if sum >= limit {
                break;
            }
        }
        sum
    }

    /// The place between `first` and `last` where the wave looks most like it does `here`.
    fn same_wave(&self, here: usize, first: usize, last: usize) -> usize {
        let best = |places: &mut dyn Iterator<Item = usize>, stride| {
            let mut found = (first, f32::MAX);
            for there in places {
                let difference = self.difference(here, there, stride, found.1);
                if difference < found.1 {
                    found = (there, difference);
                }
            }
            found.0
        };
        let roughly = best(&mut (first..=last).step_by(12), 21);
        best(
            &mut (roughly.saturating_sub(12).max(first)..=(roughly + 12).min(last)),
            5,
        )
    }

    /// Call once per sample. `ratio` comes from [`Pitch::ratio`]. Returns only the shifted sound.
    pub fn process(&mut self, sample: f32, ratio: f32) -> f32 {
        self.buffer[self.position] = sample;

        let mut output = self.back(self.delay);
        if self.fade > 0.0 {
            let old = self.fade / FADE;
            output = output * (1.0 - old) + self.back(self.old_delay) * old;
            self.old_delay = (self.old_delay + 1.0 - ratio).max(0.0);
            self.fade -= 1.0;
        }
        self.delay += 1.0 - ratio;

        // Leave enough samples for the fade.
        let nearest = NEAREST as f32 + (ratio - 1.0).max(0.0) * FADE;
        let farthest = nearest + LONGEST_WAVE as f32 + 100.0;
        if self.fade <= 0.0 && (self.delay < nearest || self.delay > farthest) {
            let here = self.delay as usize;
            let there = if self.delay < nearest {
                self.same_wave(here, here + 300, here + LONGEST_WAVE)
            } else {
                self.same_wave(here, nearest as usize + 1, here - 300)
            };
            self.old_delay = self.delay;
            self.delay = there as f32 + self.delay.fract();
            self.fade = FADE;
        }

        self.position = (self.position + 1) & (self.buffer.len() - 1);
        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::TAU;

    /// A note with overtones, like a string, shifted by some half steps.
    fn shifted(hz: f32, half_steps: f32) -> Vec<f32> {
        let mut pitch = Pitch::new();
        let ratio = Pitch::ratio(half_steps);
        (0..96_000)
            .map(|i| {
                let turns = (i as f64 * hz as f64 / 48_000.0).fract() as f32 * TAU;
                let sample =
                    0.4 * turns.sin() + 0.2 * (2.0 * turns).sin() + 0.1 * (3.0 * turns).sin();
                pitch.process(sample, ratio)
            })
            .collect()
    }

    fn strength(sound: &[f32], hz: f64) -> f64 {
        let (mut sin, mut cos) = (0.0f64, 0.0f64);
        for (i, sample) in sound.iter().enumerate() {
            let angle = i as f64 * hz / 48_000.0 * std::f64::consts::TAU;
            sin += *sample as f64 * angle.sin();
            cos += *sample as f64 * angle.cos();
        }
        2.0 * (sin * sin + cos * cos).sqrt() / sound.len() as f64
    }

    #[test]
    fn every_bass_note_gets_the_right_pitch() {
        for hz in [36.7, 55.0, 73.4, 98.0, 146.8, 220.0] {
            for half_steps in [-12.0, 7.0, 12.0] {
                let sound = &shifted(hz, half_steps)[48_000..];
                let wanted = hz as f64 * 2.0_f64.powf(half_steps as f64 / 12.0);
                // Search near the wanted pitch, because every jump may be off by a little.
                let (found, level) = (-60..=60)
                    .map(|i| wanted * (1.0 + i as f64 * 0.0005))
                    .map(|hz| (hz, strength(sound, hz)))
                    .fold(
                        (0.0, 0.0),
                        |best, now| if now.1 > best.1 { now } else { best },
                    );
                assert!(
                    (found / wanted - 1.0).abs() < 0.006 && level > 0.3,
                    "{hz} Hz, {half_steps} half steps: found {found:.1} Hz with {level:.2}, wanted {wanted:.1} Hz with 0.4"
                );
            }
        }
    }

    #[test]
    fn has_no_clicks() {
        for half_steps in [-12.0, 7.0, 12.0] {
            let sound = shifted(73.4, half_steps);
            let step = sound[4800..]
                .windows(2)
                .fold(0.0f32, |max, w| max.max((w[1] - w[0]).abs()));
            assert!(step < 0.03, "{half_steps} half steps: a step of {step}");
        }
    }

    #[test]
    fn survives_any_sound() {
        for half_steps in [-12.0, 0.0, 12.0] {
            let mut pitch = Pitch::new();
            let mut noise = 1u32;
            for _ in 0..200_000 {
                noise = noise.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let out = pitch.process(
                    noise as i32 as f32 / 2_147_483_648.0,
                    Pitch::ratio(half_steps),
                );
                assert!(out.abs() <= 1.0);
            }
        }
    }
}
