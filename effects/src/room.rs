use crate::{Filter, SAMPLE_RATE, SAMPLE_TIME};

/// A small room around the bass: many short echoes that are too close to be heard one by one.
pub struct Room {
    /// For another sample rate, see [`crate::Rig`].
    scale: f32,
    /// Four walls. What comes back from each one goes on to all of them.
    walls: [Wall; 4],
    /// Low notes stay out, or it booms.
    muddy: f32,
    /// Walls swallow high notes.
    smooth: Filter,
}

struct Wall {
    buffer: Vec<f32>,
    position: usize,
    /// How much is left after one way.
    left: f32,
}

/// How long the sound takes to each wall. They share no common step, so that nothing rings.
const MILLISECONDS: [f32; 4] = [11.3, 15.1, 19.7, 25.3];
/// After so many seconds the room is 60 dB quieter.
const RING: f32 = 0.45;

impl Room {
    pub fn new(scale: f32) -> Self {
        Self {
            scale,
            walls: MILLISECONDS.map(|milliseconds| Wall {
                buffer: vec![0.0; (milliseconds / 1000.0 * SAMPLE_RATE / scale) as usize],
                position: 0,
                left: 0.001_f32.powf(milliseconds / 1000.0 / RING),
            }),
            muddy: 0.0,
            smooth: Filter::new(),
        }
    }

    /// Makes the room silent at once.
    pub fn clear(&mut self) {
        for wall in &mut self.walls {
            wall.buffer.fill(0.0);
        }
        self.muddy = 0.0;
        self.smooth = Filter::new();
    }

    /// Call once per sample. Returns only the room, without the bass itself.
    pub fn process(&mut self, sample: f32) -> f32 {
        let step = std::f32::consts::TAU * SAMPLE_TIME * self.scale;
        self.muddy += 150.0 * step * (sample - self.muddy);
        let input = self
            .smooth
            .process(sample - self.muddy, 3500.0 * self.scale, 0.0);

        let back = self
            .walls
            .each_ref()
            .map(|wall| wall.buffer[wall.position] * wall.left);
        let [a, b, c, d] = back;
        // Each wall gets a different mix, and together they are as loud as before.
        let mixes = [a + b + c + d, a - b + c - d, a + b - c - d, a - b - c + d];
        for (wall, mix) in self.walls.iter_mut().zip(mixes) {
            wall.buffer[wall.position] = input + 0.5 * mix;
            wall.position += 1;
            if wall.position == wall.buffer.len() {
                wall.position = 0;
            }
        }
        0.5 * (a - b + c - d)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The room after one short click, as loudness of each tenth of a second.
    fn click(scale: f32) -> Vec<f32> {
        let mut room = Room::new(scale);
        let rate = SAMPLE_RATE / scale;
        let sound: Vec<f32> = (0..(rate * 0.6) as usize)
            .map(|i| room.process(if i == 0 { 1.0 } else { 0.0 }))
            .collect();
        sound
            .chunks_exact((rate / 10.0) as usize)
            .map(|part| part.iter().map(|s| s * s).sum::<f32>().sqrt())
            .collect()
    }

    #[test]
    fn rings_shortly_and_gets_silent() {
        let room = click(1.0);
        assert!(room[0] > 0.1, "{room:?}");
        assert!(room.windows(2).all(|parts| parts[1] < parts[0]));
        assert!(room[5] < 0.003 * room[0], "{room:?}");
    }

    #[test]
    fn rings_as_long_at_another_sample_rate() {
        let (a, b) = (click(1.0), click(0.5));
        // The same click has half as much sound in it at twice the rate.
        let (a, b) = (a[2] / a[0], b[2] / b[0]);
        assert!((a / b - 1.0).abs() < 0.3, "{a} and {b}");
    }
}
