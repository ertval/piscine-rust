#[derive(Copy, Clone, Debug)]
pub struct Collatz {
    pub v: u64,
    first: bool,
}

impl Collatz {
    pub fn new(n: u64) -> Self {
        Collatz { v: n, first: true }
    }
}

impl Iterator for Collatz {
    type Item = Collatz;

    fn next(&mut self) -> Option<Self::Item> {
        if self.v == 0 {
            return None;
        }

        // Skip the first value (starting value)
        if self.first {
            self.first = false;
            if self.v == 1 {
                return None; // If starting with 1, no steps
            }
            // Compute first step
            if self.v % 2 == 0 {
                self.v = self.v / 2;
            } else {
                self.v = self.v * 3 + 1;
            }
        }

        let current = Collatz { v: self.v, first: false };
        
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
    if n == 0 || n == 1 {
        return 0;
    }
    Collatz::new(n).count()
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
        // Test that the iterator yields Collatz structs with the sequence after the starting value
        let values: Vec<Collatz> = Collatz::new(16).collect();
        let expected_values = vec![8, 4, 2, 1];
        assert_eq!(values.len(), expected_values.len());
        for (i, value) in values.iter().enumerate() {
            assert_eq!(value.v, expected_values[i]);
        }
        
        // Test that for n=16, we get 4 steps (transitions)
        assert_eq!(collatz(16), 4);
        
        // Test the iterator count for various values
        assert_eq!(Collatz::new(1).count(), 0);  // No steps for 1
        assert_eq!(Collatz::new(2).count(), 1);  // [Collatz{v: 1}]
        assert_eq!(Collatz::new(4).count(), 2);  // [Collatz{v: 2}, Collatz{v: 1}]
    }
}