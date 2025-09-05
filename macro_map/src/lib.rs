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
}

// Macro to create a HashMap like the `vec!` macro creates a Vec.
// Supports empty maps, trailing commas, and an optional leading comma.
#[macro_export]
macro_rules! hash_map {
    // empty map: `hash_map!()` or `hash_map!(,)`
    () => {
        ::std::collections::HashMap::new()
    };
    (,) => {
        ::std::collections::HashMap::new()
    };

    // leading comma variant: `hash_map!(, k => v, ...)`
    ( , $($key:expr => $value:expr),+ $(,)? ) => {
        $crate::hash_map!($($key => $value),+)
    };

    // normal variant: one or more key => value pairs, optional trailing comma
    ( $($key:expr => $value:expr),+ $(,)? ) => {
        {
            let mut _map = ::std::collections::HashMap::new();
            $( _map.insert($key, $value); )+
            _map
        }
    };
}

#[cfg(test)]
mod macro_tests {
    use std::collections::HashMap;

    #[test]
    fn empty_map() {
        let m: HashMap<u32, u32> = hash_map!();
        assert!(m.is_empty());
        let m2: HashMap<u32, u32> = hash_map!(,);
        assert!(m2.is_empty());
    }

    #[test]
    fn basic_map() {
        let m = hash_map!('a' => 22, 'b' => 1, 'c' => 10);
        assert_eq!(m.get(&'a'), Some(&22));
        assert_eq!(m.get(&'b'), Some(&1));
        assert_eq!(m.get(&'c'), Some(&10));
    }

    #[test]
    fn nested_map() {
        let nested = hash_map!(
            "first" => hash_map!(
                "Rob" => 32.2,
                "Gen" => 44.1,
                "Chris" => 10.,
            ),
            "second" => hash_map!()
        );

        let second = nested.get("second").unwrap();
        assert!(second.is_empty());
        let first = nested.get("first").unwrap();
        assert_eq!(first.get("Rob"), Some(&32.2));
    }

    #[test]
    fn leading_comma() {
        let m = hash_map!(, 'x' => 5, 'y' => 7,);
        assert_eq!(m.get(&'x'), Some(&5));
        assert_eq!(m.get(&'y'), Some(&7));
    }
}
