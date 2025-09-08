/// Simple add function kept for compatibility with exercises.
pub fn add(left: i32, right: i32) -> i32 {
    left + right
}

/// Returns a closure that adds `a` to its argument.
pub fn add_curry(a: i32) -> impl Fn(i32) -> i32 {
    move |b: i32| a + b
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
    fn curry_adds() {
        let add10 = add_curry(10);
        assert_eq!(add10(5), 15);

        let add_neg = add_curry(-7);
        assert_eq!(add_neg(3), -4);
    }
}
