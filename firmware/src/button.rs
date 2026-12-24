/// Turns the shaky contact of a push button into single presses.
#[derive(Default)]
pub struct Button {
    down: bool,
    wait: u32,
}

impl Button {
    /// How many calls are ignored after a change: 20 ms at one call per 1.3 ms buffer.
    const WAIT: u32 = 15;

    /// Call this once per buffer. It returns true once for every press.
    pub fn pressed(&mut self, down: bool) -> bool {
        if self.wait > 0 {
            self.wait -= 1;
            return false;
        }
        if down == self.down {
            return false;
        }
        self.down = down;
        self.wait = Self::WAIT;
        down
    }
}

#[cfg(test)]
mod tests {
    use super::Button;

    #[test]
    fn a_shaky_press_counts_once_and_the_next_one_again() {
        let mut button = Button::default();
        let shaky = [true, false, true, false, true];
        let release = [false, true, false];
        for _ in 0..2 {
            let held = shaky.into_iter().chain([true; 100]);
            assert_eq!(held.filter(|&down| button.pressed(down)).count(), 1);
            let let_go = release.into_iter().chain([false; 100]);
            assert_eq!(let_go.filter(|&down| button.pressed(down)).count(), 0);
        }
    }
}
