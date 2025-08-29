#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    NotEnoughPinsLeft,
    GameComplete,
}

pub struct BowlingGame {
    rolls: Vec<u32>,
}

impl BowlingGame {
    pub fn new() -> Self {
        BowlingGame { rolls: Vec::new() }
    }

    pub fn roll(&mut self, pins: u32) -> Result<(), Error> {
        if pins > 10 {
            return Err(Error::NotEnoughPinsLeft);
        }

        if self.is_game_complete() {
            return Err(Error::GameComplete);
        }

        if !self.is_valid_roll(pins) {
            return Err(Error::NotEnoughPinsLeft);
        }

        self.rolls.push(pins);
        Ok(())
    }

    pub fn score(&self) -> Option<u32> {
        if !self.is_game_complete() {
            return None;
        }

        let mut total_score = 0;
        let mut roll_index = 0;

        for _frame in 0..10 {
            if self.is_strike(roll_index) {
                total_score += 10 + self.strike_bonus(roll_index);
                roll_index += 1;
            } else if self.is_spare(roll_index) {
                total_score += 10 + self.spare_bonus(roll_index);
                roll_index += 2;
            } else {
                total_score += self.rolls[roll_index] + self.rolls[roll_index + 1];
                roll_index += 2;
            }
        }

        Some(total_score)
    }

    fn is_game_complete(&self) -> bool {
        let mut roll_index = 0;
        let mut frame = 0;

        // Process frames 1-9
        while frame < 9 {
            if roll_index >= self.rolls.len() {
                return false;
            }

            if self.is_strike(roll_index) {
                roll_index += 1;
            } else {
                if roll_index + 1 >= self.rolls.len() {
                    return false;
                }
                roll_index += 2;
            }
            frame += 1;
        }

        // Now we're at the 10th frame
        if roll_index >= self.rolls.len() {
            return false;
        }

        // 10th frame logic
        if self.is_strike(roll_index) {
            // Strike in 10th frame needs 2 more rolls
            return roll_index + 3 <= self.rolls.len();
        } else {
            if roll_index + 1 >= self.rolls.len() {
                return false;
            }

            if self.is_spare(roll_index) {
                // Spare in 10th frame needs 1 more roll
                return roll_index + 3 <= self.rolls.len();
            } else {
                // Regular frame in 10th frame needs just 2 rolls
                return roll_index + 2 <= self.rolls.len();
            }
        }
    }

    fn is_valid_roll(&self, pins: u32) -> bool {
        if pins > 10 {
            return false;
        }

        // If it's the first roll of the game, any number (0-10) is valid
        if self.rolls.is_empty() {
            return true;
        }

        let mut roll_index = 0;
        let mut frame = 0;

        // Find which frame and position we're in
        while frame < 9 {
            if roll_index >= self.rolls.len() {
                // We're at the start of a new frame
                break;
            }

            if self.is_strike(roll_index) {
                roll_index += 1;
                frame += 1;
            } else {
                if roll_index + 1 >= self.rolls.len() {
                    // We're in the middle of a frame (second roll)
                    let first_roll = self.rolls[roll_index];
                    return first_roll + pins <= 10;
                }
                roll_index += 2;
                frame += 1;
            }
        }

        if frame < 9 {
            // We're in frames 1-9, this is a new frame's first roll
            return true;
        } else {
            // We're in the 10th frame
            return self.is_valid_tenth_frame_roll(roll_index, pins);
        }
    }

    fn is_valid_tenth_frame_roll(&self, tenth_frame_start: usize, pins: u32) -> bool {
        if tenth_frame_start > self.rolls.len() {
            return false;
        }

        let rolls_in_tenth = self.rolls.len() - tenth_frame_start;

        match rolls_in_tenth {
            0 => true, // First roll of 10th frame
            1 => {
                let first_roll = self.rolls[tenth_frame_start];
                if first_roll == 10 {
                    // Strike on first roll, second roll can be anything
                    true
                } else {
                    // Not a strike, second roll must not exceed remaining pins
                    first_roll + pins <= 10
                }
            }
            2 => {
                let first_roll = self.rolls[tenth_frame_start];
                let second_roll = self.rolls[tenth_frame_start + 1];

                if first_roll == 10 {
                    // Strike on first roll
                    if second_roll == 10 {
                        // Strike on second roll, third can be anything
                        true
                    } else {
                        // No strike on second roll, third must not exceed remaining pins
                        second_roll + pins <= 10
                    }
                } else if first_roll + second_roll == 10 {
                    // Spare on first two rolls, third can be anything
                    true
                } else {
                    // Should not reach here in a valid game state
                    false
                }
            }
            _ => false, // More than 3 rolls in 10th frame is invalid
        }
    }

    fn is_strike(&self, roll_index: usize) -> bool {
        roll_index < self.rolls.len() && self.rolls[roll_index] == 10
    }

    fn is_spare(&self, roll_index: usize) -> bool {
        roll_index + 1 < self.rolls.len()
            && self.rolls[roll_index] + self.rolls[roll_index + 1] == 10
            && self.rolls[roll_index] != 10
    }

    fn strike_bonus(&self, roll_index: usize) -> u32 {
        self.rolls[roll_index + 1] + self.rolls[roll_index + 2]
    }

    fn spare_bonus(&self, roll_index: usize) -> u32 {
        self.rolls[roll_index + 2]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_perfect_game() {
        let mut game = BowlingGame::new();
        for _ in 0..12 {
            assert!(game.roll(10).is_ok());
        }
        assert_eq!(game.score(), Some(300));
    }

    #[test]
    fn test_all_gutter_balls() {
        let mut game = BowlingGame::new();
        for _ in 0..20 {
            assert!(game.roll(0).is_ok());
        }
        assert_eq!(game.score(), Some(0));
    }

    #[test]
    fn test_all_spares() {
        let mut game = BowlingGame::new();
        for _ in 0..21 {
            // 20 rolls for frames + 1 bonus roll
            assert!(game.roll(5).is_ok());
        }
        assert_eq!(game.score(), Some(150));
    }

    #[test]
    fn test_not_enough_pins_left() {
        let mut game = BowlingGame::new();
        assert!(game.roll(5).is_ok());
        assert_eq!(game.roll(6), Err(Error::NotEnoughPinsLeft));
    }

    #[test]
    fn test_game_complete_error() {
        let mut game = BowlingGame::new();
        // Roll all gutter balls to complete the game
        for _ in 0..20 {
            assert!(game.roll(0).is_ok());
        }
        // Try to roll after game is complete
        assert_eq!(game.roll(1), Err(Error::GameComplete));
    }

    #[test]
    fn test_spare_in_tenth_frame() {
        let mut game = BowlingGame::new();
        // 9 frames of gutter balls
        for _ in 0..18 {
            assert!(game.roll(0).is_ok());
        }
        // 10th frame: spare + bonus roll
        assert!(game.roll(5).is_ok());
        assert!(game.roll(5).is_ok());
        assert!(game.roll(3).is_ok());
        assert_eq!(game.score(), Some(13));
    }

    #[test]
    fn test_strike_in_tenth_frame() {
        let mut game = BowlingGame::new();
        // 9 frames of gutter balls
        for _ in 0..18 {
            assert!(game.roll(0).is_ok());
        }
        // 10th frame: strike + two bonus rolls
        assert!(game.roll(10).is_ok());
        assert!(game.roll(3).is_ok());
        assert!(game.roll(4).is_ok());
        assert_eq!(game.score(), Some(17));
    }

    #[test]
    fn test_example_game() {
        let mut game = BowlingGame::new();
        game.roll(0).unwrap(); // frame 1
        game.roll(10).unwrap(); // frame 1: spare
        game.roll(10).unwrap(); // frame 2: strike
        game.roll(5).unwrap(); // frame 3
        game.roll(5).unwrap(); // frame 3: spare
        game.roll(10).unwrap(); // frame 4: strike
        game.roll(10).unwrap(); // frame 5: strike
        game.roll(10).unwrap(); // frame 6: strike
        game.roll(10).unwrap(); // frame 7: strike
        game.roll(10).unwrap(); // frame 8: strike
        game.roll(10).unwrap(); // frame 9: strike
        game.roll(10).unwrap(); // frame 10: strike
        game.roll(2).unwrap(); // fill ball 1
        game.roll(8).unwrap(); // fill ball 2
        assert_eq!(game.score(), Some(252));
    }
}
