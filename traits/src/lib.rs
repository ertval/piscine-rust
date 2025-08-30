use std::fmt;

#[derive(Debug)]
pub struct Player {
    pub name: String,
    pub strength: f64,
    pub score: i32,
    pub money: i32,
    pub weapons: Vec<String>,
}

pub struct Fruit {
    pub weight_in_kg: f64,
}

pub struct Meat {
    pub weight_in_kg: f64,
    pub fat_content: f64,
}

pub trait Food {
    fn gives(&self) -> f64;
}

impl Player {
    pub fn eat<T: Food>(&mut self, food: T) {
        self.strength += food.gives();
    }
}

impl Food for Fruit {
    fn gives(&self) -> f64 {
        // Fruit: 4 units of strength per kilogram
        self.weight_in_kg * 4.0
    }
}

impl Food for Meat {
    fn gives(&self) -> f64 {
        // Calculate fat weight
        let fat_weight = self.weight_in_kg * self.fat_content;
        // Calculate protein weight (remaining weight that is not fat)
        let protein_weight = self.weight_in_kg - fat_weight;

        // Fat gives 9 units per kg, protein gives 4 units per kg
        (fat_weight * 9.0) + (protein_weight * 4.0)
    }
}

impl fmt::Display for Player {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // First line: player name
        writeln!(f, "{}", self.name)?;
        // Second line: strength, score, and money
        writeln!(
            f,
            "Strength: {}, Score: {}, Money: {}",
            self.strength, self.score, self.money
        )?;
        // Third line: weapons list
        write!(f, "Weapons: {:?}", self.weapons)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fruit_gives_strength() {
        let apple = Fruit { weight_in_kg: 1.0 };
        assert_eq!(apple.gives(), 4.0);

        let orange = Fruit { weight_in_kg: 2.5 };
        assert_eq!(orange.gives(), 10.0);
    }

    #[test]
    fn test_meat_gives_strength() {
        // Pure fat meat (100% fat)
        let pure_fat = Meat {
            weight_in_kg: 1.0,
            fat_content: 1.0,
        };
        assert_eq!(pure_fat.gives(), 9.0); // 1kg * 1.0 fat * 9 units = 9

        // Pure protein meat (0% fat)
        let pure_protein = Meat {
            weight_in_kg: 1.0,
            fat_content: 0.0,
        };
        assert_eq!(pure_protein.gives(), 4.0); // 1kg * 1.0 protein * 4 units = 4

        // Mixed meat (50% fat, 50% protein)
        let mixed_meat = Meat {
            weight_in_kg: 2.0,
            fat_content: 0.5,
        };
        // Fat: 2.0 * 0.5 = 1.0kg fat -> 1.0 * 9 = 9 units
        // Protein: 2.0 - 1.0 = 1.0kg protein -> 1.0 * 4 = 4 units
        // Total: 9 + 4 = 13 units
        assert_eq!(mixed_meat.gives(), 13.0);
    }

    #[test]
    fn test_player_eat() {
        let mut player = Player {
            name: String::from("TestPlayer"),
            strength: 1.0,
            score: 0,
            money: 0,
            weapons: vec![String::from("sword")],
        };

        let apple = Fruit { weight_in_kg: 1.0 };
        player.eat(apple);
        assert_eq!(player.strength, 5.0); // 1.0 + 4.0

        let steak = Meat {
            weight_in_kg: 1.0,
            fat_content: 1.0,
        };
        player.eat(steak);
        assert_eq!(player.strength, 14.0); // 5.0 + 9.0
    }

    #[test]
    fn test_player_display() {
        let player = Player {
            name: String::from("player1"),
            strength: 14.0,
            score: 0,
            money: 0,
            weapons: vec![String::from("knife")],
        };

        let output = format!("{}", player);
        let expected = "player1\nStrength: 14, Score: 0, Money: 0\nWeapons: [\"knife\"]";
        assert_eq!(output, expected);
    }
}
