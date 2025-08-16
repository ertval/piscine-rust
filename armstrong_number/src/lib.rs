pub fn is_armstrong_number(nb: u32) -> Option<u32> {
    let s = nb.to_string();
    let len = s.len() as u32;
    let mut sum: u32 = 0;
    for ch in s.chars() {
        if let Some(d) = ch.to_digit(10) {
            sum = sum.wrapping_add(d.pow(len));
        }
    }
    if sum == nb {
        Some(nb)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basics() {
        assert_eq!(is_armstrong_number(0), Some(0));
        assert_eq!(is_armstrong_number(1), Some(1));
        assert_eq!(is_armstrong_number(153), Some(153));
        assert_eq!(is_armstrong_number(370), Some(370));
        assert_eq!(is_armstrong_number(371), Some(371));
        assert_eq!(is_armstrong_number(407), Some(407));
        assert_eq!(is_armstrong_number(400), None);
        assert_eq!(is_armstrong_number(198), None);
    }
}
