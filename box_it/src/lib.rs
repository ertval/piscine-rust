pub fn parse_into_boxed(s: String) -> Vec<Box<u32>> {
    s.split_whitespace()
        .map(|token| {
            let value = if let Some(number_str) = token.strip_suffix('k') {
                // Remove the 'k' suffix and parse as f64, then multiply by 1000
                let number: f64 = number_str.parse().unwrap();
                (number * 1000.0) as u32
            } else {
                // Parse as f64 and convert to u32
                let number: f64 = token.parse().unwrap();
                number as u32
            };
            Box::new(value)
        })
        .collect()
}

pub fn into_unboxed(a: Vec<Box<u32>>) -> Vec<u32> {
    a.into_iter().map(|boxed| *boxed).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_into_boxed() {
        let s = "5.5k 8.9k 32".to_owned();
        let boxed = parse_into_boxed(s);

        assert_eq!(*boxed[0], 5500);
        assert_eq!(*boxed[1], 8900);
        assert_eq!(*boxed[2], 32);
    }

    #[test]
    fn test_into_unboxed() {
        let boxed = vec![Box::new(5500u32), Box::new(8900u32), Box::new(32u32)];
        let unboxed = into_unboxed(boxed);

        assert_eq!(unboxed[0], 5500);
        assert_eq!(unboxed[1], 8900);
        assert_eq!(unboxed[2], 32);
    }
}
