use std::cmp::{Ord, Ordering};
use std::fmt::{self, Debug};
use std::str::FromStr;

#[derive(Debug, PartialEq, Eq, Clone, PartialOrd, Ord, Copy)]
pub enum Antigen {
    A,
    AB,
    B,
    O,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub enum RhFactor {
    Positive,
    Negative,
}

#[derive(PartialEq, Eq, PartialOrd, Clone)]
pub struct BloodType {
    pub antigen: Antigen,
    pub rh_factor: RhFactor,
}

impl FromStr for Antigen {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_uppercase().as_str() {
            "A" => Ok(Antigen::A),
            "AB" => Ok(Antigen::AB),
            "B" => Ok(Antigen::B),
            "O" => Ok(Antigen::O),
            _ => Err(format!("Invalid antigen: {}", s)),
        }
    }
}

impl FromStr for RhFactor {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "+" => Ok(RhFactor::Positive),
            "-" => Ok(RhFactor::Negative),
            _ => Err(format!("Invalid Rh factor: {}", s)),
        }
    }
}

impl FromStr for BloodType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.len() < 2 {
            return Err("Blood type string too short".to_string());
        }

        let rh_char = s.chars().last().unwrap();
        let antigen_str = &s[..s.len() - 1];

        let antigen = antigen_str.parse::<Antigen>()?;
        let rh_factor = rh_char.to_string().parse::<RhFactor>()?;

        Ok(BloodType { antigen, rh_factor })
    }
}

impl Ord for BloodType {
    fn cmp(&self, other: &Self) -> Ordering {
        self.antigen
            .cmp(&other.antigen)
            .then_with(|| self.rh_factor.cmp(&other.rh_factor))
    }
}

impl Debug for BloodType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let antigen_str = match self.antigen {
            Antigen::A => "A",
            Antigen::AB => "AB",
            Antigen::B => "B",
            Antigen::O => "O",
        };

        let rh_str = match self.rh_factor {
            RhFactor::Positive => "+",
            RhFactor::Negative => "-",
        };

        write!(f, "{}{}", antigen_str, rh_str)
    }
}

impl BloodType {
    pub fn can_receive_from(&self, other: &Self) -> bool {
        // Check Rh compatibility: can only receive from same or negative
        let rh_compatible = match (self.rh_factor, other.rh_factor) {
            (RhFactor::Positive, _) => true, // Positive can receive from both + and -
            (RhFactor::Negative, RhFactor::Negative) => true, // Negative can only receive from -
            (RhFactor::Negative, RhFactor::Positive) => false,
        };

        if !rh_compatible {
            return false;
        }

        // Check antigen compatibility
        match (self.antigen, other.antigen) {
            // O can only receive from O
            (Antigen::O, Antigen::O) => true,
            (Antigen::O, _) => false,

            // A can receive from A and O
            (Antigen::A, Antigen::A) => true,
            (Antigen::A, Antigen::O) => true,
            (Antigen::A, _) => false,

            // B can receive from B and O
            (Antigen::B, Antigen::B) => true,
            (Antigen::B, Antigen::O) => true,
            (Antigen::B, _) => false,

            // AB can receive from all
            (Antigen::AB, _) => true,
        }
    }

    pub fn donors(&self) -> Vec<Self> {
        let all_types = [
            BloodType {
                antigen: Antigen::O,
                rh_factor: RhFactor::Negative,
            },
            BloodType {
                antigen: Antigen::O,
                rh_factor: RhFactor::Positive,
            },
            BloodType {
                antigen: Antigen::A,
                rh_factor: RhFactor::Negative,
            },
            BloodType {
                antigen: Antigen::A,
                rh_factor: RhFactor::Positive,
            },
            BloodType {
                antigen: Antigen::B,
                rh_factor: RhFactor::Negative,
            },
            BloodType {
                antigen: Antigen::B,
                rh_factor: RhFactor::Positive,
            },
            BloodType {
                antigen: Antigen::AB,
                rh_factor: RhFactor::Negative,
            },
            BloodType {
                antigen: Antigen::AB,
                rh_factor: RhFactor::Positive,
            },
        ];

        all_types
            .into_iter()
            .filter(|donor| self.can_receive_from(donor))
            .collect()
    }

    pub fn recipients(&self) -> Vec<BloodType> {
        let all_types = [
            BloodType {
                antigen: Antigen::AB,
                rh_factor: RhFactor::Positive,
            },
            BloodType {
                antigen: Antigen::O,
                rh_factor: RhFactor::Positive,
            },
            BloodType {
                antigen: Antigen::A,
                rh_factor: RhFactor::Positive,
            },
            BloodType {
                antigen: Antigen::B,
                rh_factor: RhFactor::Positive,
            },
            BloodType {
                antigen: Antigen::AB,
                rh_factor: RhFactor::Negative,
            },
            BloodType {
                antigen: Antigen::O,
                rh_factor: RhFactor::Negative,
            },
            BloodType {
                antigen: Antigen::A,
                rh_factor: RhFactor::Negative,
            },
            BloodType {
                antigen: Antigen::B,
                rh_factor: RhFactor::Negative,
            },
        ];

        all_types
            .into_iter()
            .filter(|recipient| recipient.can_receive_from(self))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_blood_type_parsing() {
        let a_pos: BloodType = "A+".parse().unwrap();
        assert_eq!(a_pos.antigen, Antigen::A);
        assert_eq!(a_pos.rh_factor, RhFactor::Positive);

        let o_neg: BloodType = "O-".parse().unwrap();
        assert_eq!(o_neg.antigen, Antigen::O);
        assert_eq!(o_neg.rh_factor, RhFactor::Negative);
    }

    #[test]
    fn test_blood_type_debug() {
        let a_pos: BloodType = "A+".parse().unwrap();
        assert_eq!(format!("{:?}", a_pos), "A+");

        let ab_neg: BloodType = "AB-".parse().unwrap();
        assert_eq!(format!("{:?}", ab_neg), "AB-");
    }

    #[test]
    fn test_can_receive_from() {
        let o_pos: BloodType = "O+".parse().unwrap();
        let a_neg: BloodType = "A-".parse().unwrap();

        assert!(!o_pos.can_receive_from(&a_neg));

        let ab_pos: BloodType = "AB+".parse().unwrap();
        assert!(ab_pos.can_receive_from(&a_neg));
    }

    #[test]
    fn test_donors_and_recipients() {
        let o_pos: BloodType = "O+".parse().unwrap();
        let donors = o_pos.donors();

        // O+ can receive from O+ and O-
        assert_eq!(donors.len(), 2);
        assert!(donors.contains(&"O+".parse().unwrap()));
        assert!(donors.contains(&"O-".parse().unwrap()));

        let recipients = o_pos.recipients();
        // O+ can donate to O+, A+, B+, AB+
        assert_eq!(recipients.len(), 4);
    }
}
