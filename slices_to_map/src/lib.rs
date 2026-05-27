use std::collections::HashMap;

pub fn slices_to_map<'a, T: Eq + std::hash::Hash, U>(
    keys: &'a [T],
    values: &'a [U],
) -> HashMap<&'a T, &'a U> {
    keys.iter().zip(values.iter()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_map_with_min_len() {
        let keys = ["Olivia", "Liam", "Emma", "Noah", "James"];
        let values = [1, 3, 23];
        let result = slices_to_map(&keys, &values);

        assert_eq!(result.len(), 3);
        assert_eq!(result.get(&"Olivia"), Some(&1));
        assert_eq!(result.get(&"Liam"), Some(&3));
        assert_eq!(result.get(&"Emma"), Some(&23));
    }
}
