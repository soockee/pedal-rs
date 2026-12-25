/// A plucked D string of a bass, to try the effects without a bass: a ring buffer that
/// smooths its own sound a little with every round.
pub struct Pluck {
    string: [f32; Self::LENGTH],
    position: usize,
}

impl Pluck {
    /// One wave of the open D string, 73.4 Hz.
    const LENGTH: usize = 654;

    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self {
            string: [0.0; Self::LENGTH],
            position: 0,
        }
    }

    /// Plucks near one end, as a pick does.
    pub fn pluck(&mut self) {
        // In two steps, because the ESP32 compiler crashes when one line picks 1.0 or -0.18.
        self.string.fill(-0.18);
        self.string[..100].fill(1.0);
    }

    pub fn next_sample(&mut self) -> f32 {
        let here = self.position;
        self.position = if here + 1 == Self::LENGTH {
            0
        } else {
            here + 1
        };
        let sample = self.string[here];
        self.string[here] = 0.4985 * (sample + self.string[self.position]);
        0.35 * sample
    }
}
