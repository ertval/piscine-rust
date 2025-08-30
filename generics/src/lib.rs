pub fn identity<T>(v: T) -> T {
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_identity_string() {
        let result = identity("Hello, world!");
        assert_eq!(result, "Hello, world!");
    }

    #[test]
    fn test_identity_integer() {
        let result = identity(3);
        assert_eq!(result, 3);
    }

    #[test]
    fn test_identity_bool() {
        let result = identity(true);
        assert_eq!(result, true);
    }

    #[test]
    fn test_identity_float() {
        let result = identity(3.14);
        assert_eq!(result, 3.14);
    }
}
