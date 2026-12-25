use crate::SAMPLE_RATE;

/// A delay whose time can change while playing. Its echoes have their own volume.
pub struct Echo {
    /// Whole numbers need half the memory, and the ESP32 has little.
    buffer: Vec<i16>,
    position: usize,
    /// How far back the echo is, in samples, now and before the last change.
    delay: usize,
    old_delay: usize,
    /// Goes from 0.0 (only the old delay) to 1.0 (only the new one).
    blend: f32,
}

impl Echo {
    pub fn new(longest_ms: f32) -> Self {
        let length = (longest_ms * SAMPLE_RATE / 1000.0).round() as usize + 1;
        Self {
            buffer: vec![0; length],
            position: 0,
            delay: length - 1,
            old_delay: length - 1,
            blend: 1.0,
        }
    }

    /// Changes the time between two echoes. Fades to the new one, so it does not click.
    /// Does nothing while the last change is still fading: call it again and again.
    pub fn set_time(&mut self, milliseconds: f32) {
        let delay = (milliseconds * SAMPLE_RATE / 1000.0).round() as usize;
        let delay = delay.clamp(1, self.buffer.len() - 1);
        if delay != self.delay && self.blend >= 1.0 {
            self.old_delay = self.delay;
            self.delay = delay;
            self.blend = 0.0;
        }
    }

    fn back(&self, delay: usize) -> f32 {
        let index = if self.position >= delay {
            self.position - delay
        } else {
            self.position + self.buffer.len() - delay
        };
        f32::from(self.buffer[index]) / 32_768.0
    }

    /// Call once per sample. `level` is the volume of the echoes, `feedback` goes from
    /// 0.0 (one echo) to 0.95 (many).
    pub fn process(&mut self, sample: f32, level: f32, feedback: f32) -> f32 {
        let mut echo = self.back(self.delay);
        if self.blend < 1.0 {
            echo = echo * self.blend + self.back(self.old_delay) * (1.0 - self.blend);
            self.blend += 1.0 / 960.0; // 20 ms
        }
        // "as" stops at the largest value instead of overflowing.
        self.buffer[self.position] = ((sample + echo * feedback) * 32_768.0) as i16;
        self.position += 1;
        if self.position >= self.buffer.len() {
            self.position = 0
        }
        sample + echo * level
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn click(echo: &mut Echo, length: usize, level: f32, feedback: f32) -> Vec<f32> {
        (0..length)
            .map(|i| echo.process(if i == 0 { 0.8 } else { 0.0 }, level, feedback))
            .collect()
    }

    /// An echo that has already faded to its time.
    fn ready(milliseconds: f32) -> Echo {
        let mut echo = Echo::new(1000.0);
        echo.set_time(milliseconds);
        click(&mut echo, 1000, 0.0, 0.0);
        (0..60_000).for_each(|_| {
            echo.process(0.0, 0.0, 0.0);
        });
        echo
    }

    #[test]
    fn level_and_feedback_are_independent() {
        for (level, feedback, first, second) in [
            (0.5, 0.0, 0.4, 0.0),
            (0.5, 0.5, 0.4, 0.2),
            (1.0, 0.25, 0.8, 0.2),
        ] {
            let out = click(&mut ready(100.0), 10_000, level, feedback);
            assert_eq!(out[0], 0.8);
            assert!((out[4800] - first).abs() < 0.001, "{}", out[4800]);
            assert!((out[9600] - second).abs() < 0.001, "{}", out[9600]);
        }
    }

    #[test]
    fn the_time_changes_without_a_click() {
        let mut echo = ready(300.0);
        let mut last = 0.0;
        for i in 0..96_000 {
            if i == 48_000 {
                echo.set_time(517.0);
            }
            let sample = 0.3 * (i as f32 * 0.01).sin();
            let out = echo.process(sample, 0.8, 0.3);
            assert!((out - last).abs() < 0.02, "jumps at {i}");
            last = out;
        }
        assert_eq!(echo.delay, 24_816);
    }

    #[test]
    fn stays_within_its_memory() {
        let mut echo = Echo::new(10.0);
        for milliseconds in [0.0, 10_000.0, 5.0] {
            echo.set_time(milliseconds);
            for _ in 0..2000 {
                // The sound plus one echo of at most 1.0.
                assert!(echo.process(0.9, 1.0, 0.95).abs() <= 1.9);
            }
        }
    }
}
