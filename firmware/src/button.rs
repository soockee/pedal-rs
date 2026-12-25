/// Turns the shaky contact of a push button into single presses.
#[derive(Default)]
pub struct Button {
    down: bool,
    wait: u32,
    held: u32,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Press {
    /// The button has just gone down.
    Down,
    /// The button has been down for a while. Comes after `Down`.
    Held,
}

impl Button {
    /// How many calls are ignored after a change: 20 ms at one call per 1.3 ms buffer.
    const WAIT: u32 = 15;

    /// How many calls until a button counts as held: 0.7 s.
    const HOLD: u32 = 525;

    /// Call this once per buffer.
    pub fn pressed(&mut self, down: bool) -> Option<Press> {
        if self.down {
            self.held += 1;
            if self.held == Self::HOLD {
                return Some(Press::Held);
            }
        }
        if self.wait > 0 {
            self.wait -= 1;
            return None;
        }
        if down == self.down {
            return None;
        }
        self.down = down;
        self.held = 0;
        self.wait = Self::WAIT;
        down.then_some(Press::Down)
    }
}

#[cfg(test)]
mod tests {
    use super::{Button, Press};

    #[test]
    fn a_shaky_press_counts_once_and_the_next_one_again() {
        let mut button = Button::default();
        let shaky = [true, false, true, false, true];
        let release = [false, true, false];
        for _ in 0..2 {
            let held = shaky.into_iter().chain([true; 100]);
            assert_eq!(held.filter_map(|down| button.pressed(down)).count(), 1);
            let let_go = release.into_iter().chain([false; 100]);
            assert_eq!(let_go.filter_map(|down| button.pressed(down)).count(), 0);
        }
    }

    #[test]
    fn holding_is_reported_once() {
        let mut button = Button::default();
        let presses: Vec<_> = (0..5000).filter_map(|_| button.pressed(true)).collect();
        assert!(presses == [Press::Down, Press::Held]);
    }
}
