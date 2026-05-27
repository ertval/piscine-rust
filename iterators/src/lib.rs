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
        if self.v <= 1 {
            return None;
        }

        self.v = if self.v % 2 == 0 {
            self.v / 2
        } else {
            self.v * 3 + 1
        };

        Some(Collatz { v: self.v })
    }
}

pub fn collatz(n: u64) -> usize {
    if n == 0 {
        0
    } else {
        Collatz::new(n).count()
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
        let values: Vec<Collatz> = Collatz::new(16).collect();
        let expected_values = vec![8, 4, 2, 1];

        assert_eq!(values.len(), expected_values.len());
        for (i, value) in values.iter().enumerate() {
            assert_eq!(value.v, expected_values[i]);
        }

        assert_eq!(collatz(16), 4);
        assert_eq!(Collatz::new(1).count(), 0);
        assert_eq!(collatz(1), 0);
        assert_eq!(Collatz::new(2).count(), 1);
        assert_eq!(collatz(2), 1);
        assert_eq!(Collatz::new(4).count(), 2);
        assert_eq!(collatz(4), 2);
    }

    #[test]
    fn test_comprehensive_iterator_count() {
        for n in 1..=20 {
            let iter_count = Collatz::new(n).count();
            let collatz_steps = collatz(n);

            assert_eq!(collatz_steps, iter_count);
        }
    }

    #[test]
    fn test_specific_sequences() {
        let seq3: Vec<u64> = Collatz::new(3).map(|c| c.v).collect();
        assert_eq!(seq3, vec![10, 5, 16, 8, 4, 2, 1]);
        assert_eq!(collatz(3), 7);

        let seq5: Vec<u64> = Collatz::new(5).map(|c| c.v).collect();
        assert_eq!(seq5, vec![16, 8, 4, 2, 1]);
        assert_eq!(collatz(5), 5);

        let seq6: Vec<u64> = Collatz::new(6).map(|c| c.v).collect();
        assert_eq!(seq6, vec![3, 10, 5, 16, 8, 4, 2, 1]);
        assert_eq!(collatz(6), 8);

        let seq7: Vec<u64> = Collatz::new(7).map(|c| c.v).collect();
        assert_eq!(seq7.len(), 16);
        assert_eq!(collatz(7), 16);
    }

    #[test]
    fn test_iterator_vs_function_consistency() {
        for n in 1..=50 {
            let iter_count = Collatz::new(n).count();
            let function_result = collatz(n);

            assert_eq!(function_result, iter_count, "Mismatch for n={}: iterator count={}, function result={}", n, iter_count, function_result);
        }
    }
}
