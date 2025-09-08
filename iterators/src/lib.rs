#[derive(Copy, Clone, Debug)]
pub struct Collatz {
    pub v: u64,
}

impl Collatz {
    pub fn new(n: u64) -> Self {
        Collatz { v: n }
    }
}

impl Iterator for Collatz {
    type Item = Collatz;

    fn next(&mut self) -> Option<Self::Item> {
        if self.v == 0 {
            return None;
        }

        let current = Collatz { v: self.v };
        
        // Prepare next value for the next call
        if self.v == 1 {
            self.v = 0; // Mark as finished
        } else if self.v % 2 == 0 {
            self.v = self.v / 2;
        } else {
            self.v = self.v * 3 + 1;
        }

        Some(current)
    }
}

pub fn collatz(n: u64) -> usize {
    if n == 0 {
        return 0;
    }
    Collatz::new(n).count().saturating_sub(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(collatz(0), 0);
        assert_eq!(collatz(1), 0);
        assert_eq!(collatz(4), 2);
        assert_eq!(collatz(5), 5);
        assert_eq!(collatz(6), 8);
        assert_eq!(collatz(7), 16);
        assert_eq!(collatz(12), 9);
    }

    #[test]
    fn test_iterator_behavior() {
        // Test that the iterator yields Collatz structs with the complete sequence including starting value
        let values: Vec<Collatz> = Collatz::new(16).collect();
        let expected_values = vec![16, 8, 4, 2, 1];
        assert_eq!(values.len(), expected_values.len());
        for (i, value) in values.iter().enumerate() {
            assert_eq!(value.v, expected_values[i]);
        }
        
        // Test that for n=16, we get 4 steps (transitions)
        assert_eq!(collatz(16), 4);
        
        // Test the iterator count for various values - steps should be count - 1
        assert_eq!(Collatz::new(1).count(), 1);  // [Collatz{v: 1}], 0 steps
        assert_eq!(collatz(1), 0);  // 0 steps
        assert_eq!(Collatz::new(2).count(), 2);  // [Collatz{v: 2}, Collatz{v: 1}], 1 step
        assert_eq!(collatz(2), 1);  // 1 step
        assert_eq!(Collatz::new(4).count(), 3);  // [Collatz{v: 4}, Collatz{v: 2}, Collatz{v: 1}], 2 steps
        assert_eq!(collatz(4), 2);  // 2 steps
    }
}