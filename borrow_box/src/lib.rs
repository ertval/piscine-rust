#[derive(Debug, Clone, Eq, PartialEq)]
pub struct GameSession {
    pub id: u32,
    pub p1: (String, u32),
    pub p2: (String, u32),
    pub nb_games: u32,
}

impl GameSession {
    pub fn new(id: u32, p1_name: String, p2_name: String, nb_games: u32) -> GameSession {
        GameSession {
            id,
            p1: (p1_name, 0),
            p2: (p2_name, 0),
            nb_games,
        }
    }

    pub fn read_winner(&self) -> Option<&(String, u32)> {
        match self.p1.1.cmp(&self.p2.1) {
            std::cmp::Ordering::Greater => Some(&self.p1),
            std::cmp::Ordering::Less => Some(&self.p2),
            std::cmp::Ordering::Equal => None,
        }
    }

    pub fn update_score(&mut self, user_name: &str) {
        // Check if the game is already finished (someone has reached the winning threshold)
        let games_to_win = (self.nb_games / 2) + 1;
        if self.p1.1 >= games_to_win || self.p2.1 >= games_to_win {
            return;
        }

        // Update score for the matching player
        if self.p1.0 == user_name {
            self.p1.1 += 1;
        } else if self.p2.0 == user_name {
            self.p2.1 += 1;
        }
        // If user_name doesn't match any player, do nothing
    }

    pub fn delete(self) -> String {
        format!("game deleted: id -> {}", self.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_game_session() {
        let game = GameSession::new(1, "Alice".to_string(), "Bob".to_string(), 5);
        assert_eq!(game.id, 1);
        assert_eq!(game.p1, ("Alice".to_string(), 0));
        assert_eq!(game.p2, ("Bob".to_string(), 0));
        assert_eq!(game.nb_games, 5);
    }

    #[test]
    fn test_winner_logic() {
        let mut game = GameSession::new(0, "Joao".to_string(), "Susana".to_string(), 5);

        // No winner initially
        assert_eq!(game.read_winner(), None);

        // Add some scores - player 1 leads
        game.p1.1 = 2;
        game.p2.1 = 1;
        assert_eq!(game.read_winner(), Some(&("Joao".to_string(), 2)));

        // Tie again
        game.p2.1 = 2;
        assert_eq!(game.read_winner(), None);

        // Player 2 leads
        game.p2.1 = 3;
        assert_eq!(game.read_winner(), Some(&("Susana".to_string(), 3)));
    }

    #[test]
    fn test_update_score() {
        let mut game = GameSession::new(0, "Joao".to_string(), "Susana".to_string(), 5);

        game.update_score("Joao");
        assert_eq!(game.p1.1, 1);

        game.update_score("Susana");
        assert_eq!(game.p2.1, 1);

        // Non-existent player
        game.update_score("Unknown");
        assert_eq!(game.p1.1, 1);
        assert_eq!(game.p2.1, 1);
    }

    #[test]
    fn test_game_finished_no_more_updates() {
        let mut game = GameSession::new(0, "Joao".to_string(), "Susana".to_string(), 5);

        // Make player 1 reach winning threshold (3 out of 5)
        game.p1.1 = 3;

        // Try to update scores after game is finished
        game.update_score("Susana");
        assert_eq!(game.p2.1, 0); // Should not change

        // Try to update the winning player's score too
        game.update_score("Joao");
        assert_eq!(game.p1.1, 3); // Should not change
    }

    #[test]
    fn test_delete() {
        let game = GameSession::new(42, "Alice".to_string(), "Bob".to_string(), 7);
        let result = game.delete();
        assert_eq!(result, "game deleted: id -> 42");
    }
}
