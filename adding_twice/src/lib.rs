/// Simple add function kept for compatibility.
pub fn add(left: i32, right: i32) -> i32 {
    left + right
}

/// Curry helper: returns a closure that adds `a` to its argument.
pub fn add_curry(a: i32) -> impl Fn(i32) -> i32 {
    move |b: i32| a + b
}

/// `twice` takes a function `f: Fn(i32) -> i32` (or closure) and returns
/// a new closure that applies `f` twice: x -> f(f(x)).
pub fn twice<F>(f: F) -> impl Fn(i32) -> i32
where
    F: Fn(i32) -> i32,
{
    move |x: i32| f(f(x))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works_add() {
        assert_eq!(add(2, 2), 4);
    }

    #[test]
    fn twice_works_with_add_curry() {
        let add10 = add_curry(10);
        let value = twice(add10);
        assert_eq!(value(7), 27); // 7 + 10 + 10

        let add_neg = add_curry(-32);
        let value = twice(add_neg);
        assert_eq!(value(7), -57); // 7 -32 -32
    }
}
