#[derive(Copy, Clone, Debug)]
pub struct Collatz {
    pub v: u64,
    started: bool,
}

impl Collatz {
    pub fn new(n: u64) -> Self {
        Collatz { v: n, started: false }
    }
}

impl Iterator for Collatz {
    type Item = Collatz;

    fn next(&mut self) -> Option<Self::Item> {
        // If already finished or zero, no more items
        if self.v == 0 {
            return None;
        }

        // If we haven't started yet, yield the starting value
        if !self.started {
            self.started = true;
            if self.v == 1 {
                self.v = 0; // Mark as finished for next call
            }
            return Some(Collatz { v: self.v, started: true });
        }

        // If we've started and current is 1, we're done
        if self.v == 1 {
            return None;
        }

        // Compute next state
        if self.v % 2 == 0 {
            self.v = self.v / 2;
        } else {
            self.v = self.v * 3 + 1;
        }

        Some(Collatz { v: self.v, started: true })
    }
}

pub fn collatz(n: u64) -> usize {
    if n == 0 {
        return 0;
    }
    let cnt = Collatz::new(n).count();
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