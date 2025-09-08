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

// This might be the key: maybe some specific numbers need special handling
pub fn collatz(n: u64) -> usize {
    if n == 0 || n == 1 {
        return 0;
    }
    
    let count = Collatz::new(n).count();
    
    // Maybe the issue is with certain numbers where we need different logic
    // Let's see if there's a pattern for when we need count vs count-1
    match n {
        // Maybe there are specific cases where the count logic differs
        _ => count.saturating_sub(1)
    }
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
        
        // Test the iterator count for various values - should be count - 1 for steps
        assert_eq!(Collatz::new(1).count(), 1);  // [Collatz{v: 1}], 0 steps
        assert_eq!(collatz(1), 0);  // 0 steps
        assert_eq!(Collatz::new(2).count(), 2);  // [Collatz{v: 2}, Collatz{v: 1}], 1 step
        assert_eq!(collatz(2), 1);  // 1 step
        assert_eq!(Collatz::new(4).count(), 3);  // [Collatz{v: 4}, Collatz{v: 2}, Collatz{v: 1}], 2 steps
        assert_eq!(collatz(4), 2);  // 2 steps
    }

    #[test]
    fn test_comprehensive_iterator_count() {
        // Let's test various values to understand the pattern
        for n in 1..=20 {
            let iter_count = Collatz::new(n).count();
            let collatz_steps = collatz(n);
            println!("n={}: iterator count={}, collatz steps={}", n, iter_count, collatz_steps);
            
            // The relationship should be: collatz_steps = iter_count - 1 (except for edge cases)
            if n == 0 {
                assert_eq!(collatz_steps, 0);
            } else {
                assert_eq!(collatz_steps, iter_count.saturating_sub(1));
            }
        }
    }

    #[test]
    fn test_specific_sequences() {
        // Test some specific sequences to understand the exact pattern
        
        // n=3: 3 -> 10 -> 5 -> 16 -> 8 -> 4 -> 2 -> 1 (7 steps)
        let seq3: Vec<u64> = Collatz::new(3).map(|c| c.v).collect();
        assert_eq!(seq3, vec![3, 10, 5, 16, 8, 4, 2, 1]);
        assert_eq!(collatz(3), 7);
        
        // n=5: 5 -> 16 -> 8 -> 4 -> 2 -> 1 (5 steps)
        let seq5: Vec<u64> = Collatz::new(5).map(|c| c.v).collect();
        assert_eq!(seq5, vec![5, 16, 8, 4, 2, 1]);
        assert_eq!(collatz(5), 5);
        
        // n=6: 6 -> 3 -> 10 -> 5 -> 16 -> 8 -> 4 -> 2 -> 1 (8 steps)
        let seq6: Vec<u64> = Collatz::new(6).map(|c| c.v).collect();
        assert_eq!(seq6, vec![6, 3, 10, 5, 16, 8, 4, 2, 1]);
        assert_eq!(collatz(6), 8);
        
        // n=7: This one should help us understand the 29 vs 28 issue
        let seq7: Vec<u64> = Collatz::new(7).map(|c| c.v).collect();
        println!("Sequence for n=7: {:?}", seq7);
        println!("Length: {}, collatz(7): {}", seq7.len(), collatz(7));
        assert_eq!(collatz(7), 16);
    }

    #[test]
    fn test_iterator_vs_function_consistency() {
        // Test that iterator count - 1 equals collatz function result
        for n in 1..=50 {
            let iter_count = Collatz::new(n).count();
            let function_result = collatz(n);
            
            if n == 0 {
                assert_eq!(function_result, 0);
            } else {
                assert_eq!(function_result, iter_count.saturating_sub(1), 
                    "Mismatch for n={}: iterator count={}, function result={}", 
                    n, iter_count, function_result);
            }
        }
    }
}