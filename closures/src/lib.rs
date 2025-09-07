pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }

    #[test]
    fn first_fifty_even_square_test() {
        let v = super::first_fifty_even_square();
        assert_eq!(v.len(), 50);
        assert_eq!(v.first(), Some(&4));
        assert_eq!(v.last(), Some(&10000));
    }
}

/// Returns the first 50 even numbers squared using iterators and closures.
pub fn first_fifty_even_square() -> Vec<i32> {
    // Start an infinite range of i32, filter even numbers with a closure,
    // map to their square with a closure, take first 50 and collect into Vec<i32>.
    (1i32..)
        .filter(|n| n % 2 == 0)
        .map(|n| n * n)
        .take(50)
        .collect()
}
