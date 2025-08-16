use rand::Rng;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Suit {
    Heart,
    Diamond,
    Spade,
    Club,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rank {
    Ace,
    King,
    Queen,
    Jack,
    Number(u8),
}

impl Suit {
    pub fn random() -> Suit {
        match rand::thread_rng().gen_range(1..=4) {
            1 => Suit::Heart,
            2 => Suit::Diamond,
            3 => Suit::Spade,
            _ => Suit::Club,
        }
    }

    pub fn translate(value: u8) -> Suit {
        match value {
            1 => Suit::Heart,
            2 => Suit::Diamond,
            3 => Suit::Spade,
            4 => Suit::Club,
            _ => panic!("Suit translate: value must be 1..=4"),
        }
    }
}

impl Rank {
    pub fn random() -> Rank {
        match rand::thread_rng().gen_range(1..=13) {
            1 => Rank::Ace,
            11 => Rank::Jack,
            12 => Rank::Queen,
            13 => Rank::King,
            n => Rank::Number(n as u8),
        }
    }

    pub fn translate(value: u8) -> Rank {
        match value {
            1 => Rank::Ace,
            11 => Rank::Jack,
            12 => Rank::Queen,
            13 => Rank::King,
            2..=10 => Rank::Number(value),
            _ => panic!("Rank translate: value must be 1..=13"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Card {
    pub suit: Suit,
    pub rank: Rank,
}

pub fn winner_card(card: &Card) -> bool {
    card.suit == Suit::Spade && matches!(card.rank, Rank::Ace)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translate_suit() {
        assert_eq!(Suit::translate(1), Suit::Heart);
        assert_eq!(Suit::translate(2), Suit::Diamond);
        assert_eq!(Suit::translate(3), Suit::Spade);
        assert_eq!(Suit::translate(4), Suit::Club);
    }

    #[test]
    fn translate_rank() {
        assert!(matches!(Rank::translate(1), Rank::Ace));
        assert!(matches!(Rank::translate(11), Rank::Jack));
        assert!(matches!(Rank::translate(12), Rank::Queen));
        assert!(matches!(Rank::translate(13), Rank::King));
        assert!(matches!(Rank::translate(5), Rank::Number(5)));
    }

    #[test]
    fn winner_check() {
        let winning = Card { suit: Suit::Spade, rank: Rank::Ace };
        let not_winning = Card { suit: Suit::Club, rank: Rank::Ace };
        assert!(winner_card(&winning));
        assert!(!winner_card(&not_winning));
    }
}
