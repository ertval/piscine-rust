#[derive(Debug)]
pub struct Numbers<'a> {
    numbers: &'a [u32],
}

impl<'a> Numbers<'a> {
    pub fn new(numbers: &'a [u32]) -> Self {
        Numbers { numbers }
    }

    pub fn list(&self) -> &'a [u32] {
        self.numbers
    }

    pub fn latest(&self) -> Option<u32> {
        self.numbers.last().cloned()
    }

    pub fn highest(&self) -> Option<u32> {
        self.numbers.iter().max().cloned()
    }

    pub fn highest_three(&self) -> Vec<u32> {
        let mut nums = self.numbers.to_vec();
        nums.sort_unstable_by(|a, b| b.cmp(a));
        nums.truncate(3);
        nums
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let expected = [30, 500, 20, 70];
        let n = Numbers::new(&expected);
        assert_eq!(n.list(), &[30, 500, 20, 70]);
        assert_eq!(n.highest(), Some(500));
        assert_eq!(n.latest(), Some(70));
        assert_eq!(n.highest_three(), vec![500, 70, 30]);
    }
}