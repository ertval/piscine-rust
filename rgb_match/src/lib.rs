#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub fn swap(mut self, first: u8, second: u8) -> Color {
        // Find which fields contain the first and second values
        let mut first_field = None;
        let mut second_field = None;

        // Check each field to see if it matches first or second value
        if self.r == first {
            first_field = Some('r');
        } else if self.r == second {
            second_field = Some('r');
        }

        if self.g == first {
            first_field = Some('g');
        } else if self.g == second {
            second_field = Some('g');
        }

        if self.b == first {
            first_field = Some('b');
        } else if self.b == second {
            second_field = Some('b');
        }

        if self.a == first {
            first_field = Some('a');
        } else if self.a == second {
            second_field = Some('a');
        }

        // Perform the swap if both values were found
        if let (Some(first_pos), Some(second_pos)) = (first_field, second_field) {
            match (first_pos, second_pos) {
                ('r', 'g') | ('g', 'r') => {
                    let temp = self.r;
                    self.r = self.g;
                    self.g = temp;
                }
                ('r', 'b') | ('b', 'r') => {
                    let temp = self.r;
                    self.r = self.b;
                    self.b = temp;
                }
                ('r', 'a') | ('a', 'r') => {
                    let temp = self.r;
                    self.r = self.a;
                    self.a = temp;
                }
                ('g', 'b') | ('b', 'g') => {
                    let temp = self.g;
                    self.g = self.b;
                    self.b = temp;
                }
                ('g', 'a') | ('a', 'g') => {
                    let temp = self.g;
                    self.g = self.a;
                    self.a = temp;
                }
                ('b', 'a') | ('a', 'b') => {
                    let temp = self.b;
                    self.b = self.a;
                    self.a = temp;
                }
                _ => {} // Same field, no swap needed
            }
        }

        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_swaps() {
        let c = Color {
            r: 255,
            g: 200,
            b: 10,
            a: 30,
        };

        // Test r and b swap
        let result = c.swap(c.r, c.b);
        assert_eq!(
            result,
            Color {
                r: 10,
                g: 200,
                b: 255,
                a: 30
            }
        );

        // Test r and g swap
        let result = c.swap(c.r, c.g);
        assert_eq!(
            result,
            Color {
                r: 200,
                g: 255,
                b: 10,
                a: 30
            }
        );

        // Test r and a swap
        let result = c.swap(c.r, c.a);
        assert_eq!(
            result,
            Color {
                r: 30,
                g: 200,
                b: 10,
                a: 255
            }
        );
    }

    #[test]
    fn test_reverse_order_swaps() {
        let c = Color {
            r: 255,
            g: 200,
            b: 10,
            a: 30,
        };

        // Test that order of parameters doesn't matter
        let result1 = c.swap(c.r, c.b);
        let result2 = c.swap(c.b, c.r);
        assert_eq!(result1, result2);
    }

    #[test]
    fn test_all_combinations() {
        let c = Color {
            r: 255,
            g: 200,
            b: 10,
            a: 30,
        };

        // Test g swaps
        assert_eq!(
            c.swap(c.g, c.r),
            Color {
                r: 200,
                g: 255,
                b: 10,
                a: 30
            }
        );
        assert_eq!(
            c.swap(c.g, c.b),
            Color {
                r: 255,
                g: 10,
                b: 200,
                a: 30
            }
        );
        assert_eq!(
            c.swap(c.g, c.a),
            Color {
                r: 255,
                g: 30,
                b: 10,
                a: 200
            }
        );

        // Test b swaps
        assert_eq!(
            c.swap(c.b, c.r),
            Color {
                r: 10,
                g: 200,
                b: 255,
                a: 30
            }
        );
        assert_eq!(
            c.swap(c.b, c.g),
            Color {
                r: 255,
                g: 10,
                b: 200,
                a: 30
            }
        );
        assert_eq!(
            c.swap(c.b, c.a),
            Color {
                r: 255,
                g: 200,
                b: 30,
                a: 10
            }
        );

        // Test a swaps
        assert_eq!(
            c.swap(c.a, c.r),
            Color {
                r: 30,
                g: 200,
                b: 10,
                a: 255
            }
        );
        assert_eq!(
            c.swap(c.a, c.b),
            Color {
                r: 255,
                g: 200,
                b: 30,
                a: 10
            }
        );
        assert_eq!(
            c.swap(c.a, c.g),
            Color {
                r: 255,
                g: 30,
                b: 10,
                a: 200
            }
        );
    }

    #[test]
    fn test_no_swap_when_values_not_found() {
        let c = Color {
            r: 255,
            g: 200,
            b: 10,
            a: 30,
        };

        // Test with values not in the struct
        let result = c.swap(100, 150);
        assert_eq!(result, c); // Should remain unchanged
    }

    #[test]
    fn test_same_value_swap() {
        let c = Color {
            r: 100,
            g: 100,
            b: 10,
            a: 30,
        };

        // Test swapping when two fields have the same value
        let result = c.swap(100, 100);
        // Since both r and g are 100, it should swap them
        assert_eq!(
            result,
            Color {
                r: 100,
                g: 100,
                b: 10,
                a: 30
            }
        );
    }
}
