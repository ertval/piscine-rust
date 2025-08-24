pub fn stars(n: u32) -> String {
    "*".repeat(2_u32.pow(n) as usize)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stars() {
        assert_eq!(stars(1), "**");
        assert_eq!(stars(4), "****************");
        assert_eq!(stars(5), "********************************");
        assert_eq!(stars(0), "*");
        assert_eq!(stars(3), "********");
    }
}
