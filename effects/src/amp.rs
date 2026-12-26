use crate::{Filter, SAMPLE_TIME};

/// A distorted bass amp with its speaker.
pub struct Amp {
    /// For another sample rate, see [`crate::Rig`].
    scale: f32,
    /// The lowest notes, which stay out of the distortion, or it sounds muddy.
    muddy: f32,
    /// What is too low for the speaker.
    too_low: f32,
    smooth: Filter,
    speaker_high: Filter,
    speaker_middle: Filter,
}

impl Amp {
    pub fn new(scale: f32) -> Self {
        Self {
            scale,
            muddy: 0.0,
            too_low: 0.0,
            smooth: Filter::new(),
            speaker_high: Filter::new(),
            speaker_middle: Filter::new(),
        }
    }

    /// Turns the knob from 0.0 to 1.0 into how many times louder the sound gets before it is cut.
    /// Our ears hear steps like 2, 4, 8 as equal, so the knob works that way too.
    pub fn gain(fuzz: f32) -> f32 {
        100.0_f32.powf(fuzz)
    }

    /// Call once per sample. `gain` comes from [`Amp::gain`]; 1.0 leaves the sound clean.
    /// `bite_hz` goes from 1000.0 (dark) to 5000.0 (bright). Only tones above `split_hz` are
    /// distorted, from 110.0 (thick) to 1000.0 (only the metallic part).
    pub fn process(&mut self, sample: f32, gain: f32, bite_hz: f32, split_hz: f32) -> f32 {
        // Two very gentle filters: a stronger one would shift low notes so much that they
        // cancel the clean amp.
        let step = std::f32::consts::TAU * SAMPLE_TIME * self.scale;
        self.muddy += split_hz * step * (sample - self.muddy);
        let tight = sample - self.muddy;
        let bent = bend(tight * gain);
        // Fade the distortion in, so that a gain of 1.0 is really clean.
        let amount = ((gain - 1.0) * 0.5).min(1.0);
        let output = sample + (bent - sample) * amount;

        // The speaker: nothing very low, nothing very high, and a bump in the middle.
        self.too_low += 40.0 * step * (output - self.too_low);
        let output = output - self.too_low;
        let smooth = self.smooth.process(output, bite_hz, 0.0);
        let speaker = self.speaker_high.process(smooth, bite_hz, 0.3);
        let middle = self
            .speaker_middle
            .process_high(speaker, 700.0 * self.scale);
        (speaker + 0.4 * middle).clamp(-1.0, 1.0)
    }
}

/// Squeezes any loudness softly between -1.0 and 1.0.
fn bend(loud: f32) -> f32 {
    // A little to one side, because real distortion treats the two halves differently.
    let pushed = loud + 0.15;
    pushed / (1.0 + pushed.abs()) - 0.15 / 1.15
}

/// Closes when you do not play, because distortion makes hum and hiss loud.
pub struct Gate {
    loudness: f32,
    open: f32,
}

impl Gate {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self {
            loudness: 0.0,
            open: 1.0,
        }
    }

    /// Call once per sample. Returns 0.0 (closed) to 1.0 (open).
    /// Below the loudness `threshold` the gate closes. At 0.0 it never does.
    pub fn process(&mut self, sample: f32, threshold: f32) -> f32 {
        // Goes up at once and down slowly, within about 40 ms.
        self.loudness = (self.loudness * 0.9995).max(sample.abs());
        let goal = if self.loudness >= threshold { 1.0 } else { 0.0 };
        let speed = if goal > self.open { 0.02 } else { 0.0005 };
        self.open += (goal - self.open) * speed;
        self.open
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::TAU;

    fn note(hz: f32, level: f32) -> impl Iterator<Item = f32> {
        (0..48_000).map(move |i| level * ((i as f32 * hz / 48_000.0).fract() * TAU).sin())
    }

    /// The strength of one frequency in the second half of the sound.
    fn strength(sound: &[f32], hz: f32) -> f32 {
        let half = &sound[24_000..];
        let (mut sin, mut cos) = (0.0f64, 0.0f64);
        for (i, sample) in half.iter().enumerate() {
            let angle = i as f64 * hz as f64 / 48_000.0 * std::f64::consts::TAU;
            sin += *sample as f64 * angle.sin();
            cos += *sample as f64 * angle.cos();
        }
        (2.0 * (sin * sin + cos * cos).sqrt() / half.len() as f64) as f32
    }

    fn play(hz: f32, level: f32, fuzz: f32) -> Vec<f32> {
        let mut amp = Amp::new(1.0);
        note(hz, level)
            .map(|sample| amp.process(sample, Amp::gain(fuzz), 4000.0, 110.0))
            .collect()
    }

    #[test]
    fn no_fuzz_adds_no_overtones() {
        let sound = play(300.0, 0.3, 0.0);
        assert!(strength(&sound, 300.0) > 0.2);
        for overtone in [600.0, 900.0, 1500.0] {
            assert!(strength(&sound, overtone) < 0.001, "{overtone} Hz");
        }
    }

    #[test]
    fn more_fuzz_adds_more_overtones() {
        let overtones = |fuzz| {
            let sound = play(200.0, 0.3, fuzz);
            strength(&sound, 600.0) / strength(&sound, 200.0)
        };
        assert!(overtones(0.3) > 0.03);
        assert!(overtones(0.6) > overtones(0.3));
        assert!(overtones(1.0) > overtones(0.6));
    }

    #[test]
    fn quiet_notes_ring_longer() {
        // Ten times quieter in, but far less than ten times quieter out.
        let ratio =
            strength(&play(200.0, 0.5, 0.8), 200.0) / strength(&play(200.0, 0.05, 0.8), 200.0);
        assert!(ratio < 3.0, "{ratio}");
    }

    #[test]
    fn makes_no_false_tones() {
        // Overtones above 24,000 Hz fold back to where no overtone belongs.
        let sound = play(1210.0, 0.5, 0.8);
        let loudest = strength(&sound, 1210.0);
        for folded in [
            48_000.0 - 21.0 * 1210.0,
            48_000.0 - 23.0 * 1210.0,
            48_000.0 - 37.0 * 1210.0,
        ] {
            assert!(strength(&sound, folded) < 0.01 * loudest, "{folded} Hz");
        }
    }

    #[test]
    fn never_gets_too_loud_and_calms_down() {
        let mut amp = Amp::new(1.0);
        for sample in note(700.0, 1.0) {
            assert!(amp.process(sample, 100.0, 5000.0, 110.0).abs() <= 1.0);
        }
        let rest = (0..48_000).fold(0.0, |_, _| amp.process(0.0, 100.0, 5000.0, 110.0));
        assert!(rest.abs() < 0.001, "{rest}");
    }

    #[test]
    fn the_gate_stops_hiss_but_not_notes() {
        let mut gate = Gate::new();
        assert!(
            note(100.0, 0.001)
                .map(|s| gate.process(s, 0.004))
                .last()
                .unwrap()
                < 0.01
        );
        assert!(
            note(100.0, 0.1)
                .map(|s| gate.process(s, 0.004))
                .last()
                .unwrap()
                > 0.99
        );
        assert!(
            note(100.0, 0.001)
                .map(|s| gate.process(s, 0.004))
                .last()
                .unwrap()
                < 0.01
        );
    }
}
