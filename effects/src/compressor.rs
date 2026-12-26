use crate::SAMPLE_TIME;

/// Makes loud notes quieter and quiet ones louder, so that they ring longer.
pub struct Compressor {
    /// For another sample rate, see [`crate::Rig`].
    scale: f32,
    /// How loud the bass was lately.
    loudness: f32,
    gain: f32,
}

/// Notes as loud as this stay as they are.
const MIDDLE: f32 = 0.05;
/// Anything quieter than this gets no louder than it, or a dying note would turn into hiss.
const QUIETEST: f32 = 0.008;

impl Compressor {
    pub fn new(scale: f32) -> Self {
        Self {
            scale,
            loudness: 0.0,
            gain: 1.0,
        }
    }

    /// How many times louder each sample of this piece should get. `amount` goes from 0.0 (off) to
    /// 1.0 (strong). Listens to every sample, but calculates only once, because powers are slow.
    pub fn gain(&mut self, block: &[f32], amount: f32) -> impl FnMut() -> f32 + use<> {
        // Fast enough for a loud note, but slow enough to let the click of the pick through.
        let (up, down) = (
            SAMPLE_TIME * self.scale / 0.012,
            SAMPLE_TIME * self.scale / 0.16,
        );
        for sample in block {
            let more = sample.abs() - self.loudness;
            self.loudness += more * if more > 0.0 { up } else { down };
        }
        let goal = if amount > 0.0 {
            (self.loudness.max(QUIETEST) / MIDDLE).powf(-0.7 * amount)
        } else {
            1.0
        };
        // Glides there within this piece, so that nothing clicks.
        let step = (goal - self.gain) / block.len().max(1) as f32;
        let mut gain = self.gain;
        self.gain = goal;
        move || {
            gain += step;
            gain
        }
    }
}
