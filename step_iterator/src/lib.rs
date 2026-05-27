use std::ops::Add;

pub struct StepIterator<T> {
    current: Option<T>,
    end: T,
    step: T,
}

impl<T> StepIterator<T>
where
    T: Copy + PartialOrd + Add<Output = T>,
{
    pub fn new(beg: T, end: T, step: T) -> Self {
        let current = if beg <= end { Some(beg) } else { None };

        Self { current, end, step }
    }
}

impl<T> Iterator for StepIterator<T>
where
    T: Copy + PartialOrd + Add<Output = T>,
{
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        let current = self.current?;

        if current > self.end {
            self.current = None;
            return None;
        }

        let next_value = current + self.step;
        if next_value <= self.end {
            self.current = Some(next_value);
        } else {
            self.current = None;
        }

        Some(current)
    }
}

#[cfg(test)]
mod tests {
    use super::StepIterator;

    #[test]
    fn iterates_in_steps_including_end() {
        let values: Vec<i32> = StepIterator::new(0, 100, 10).collect();
        assert_eq!(values, vec![0, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100]);
    }

    #[test]
    fn stops_on_last_inferior_value() {
        let values: Vec<i32> = StepIterator::new(0, 100, 12).collect();
        assert_eq!(values, vec![0, 12, 24, 36, 48, 60, 72, 84, 96]);
    }
}
