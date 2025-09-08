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
        // If already finished or zero, no more items
        if self.v == 0 {
            return None;
        }

        // Capture current value to return
        let current = self.v;

        // If current is 1, yield it and mark iterator finished on next call
        if current == 1 {
            self.v = 0;
            return Some(Collatz { v: current });
        }

        // Otherwise, compute next state and return the current state
        if current % 2 == 0 {
            self.v = current / 2;
        } else {
            self.v = current * 3 + 1;
        }

        Some(Collatz { v: current })
    }
}

pub fn collatz(n: u64) -> usize {
    if n == 0 {
        return 0;
    }
    let cnt = Collatz::new(n).count();
    // iterator yields the starting value and includes 1, so steps = count - 1
    cnt.saturating_sub(1)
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
}