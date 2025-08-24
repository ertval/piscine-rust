pub fn search(array: &[i32], key: i32) -> Option<usize> {
    // Iterate through the array from right to left (reverse) to find the last occurrence
    array
        .iter()
        .enumerate()
        .rev()
        .find(|(_, &value)| value == key)
        .map(|(index, _)| index)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_search_last_occurrence() {
        let ar = [1, 3, 4, 6, 8, 9, 11, 8];
        assert_eq!(search(&ar, 8), Some(7)); // Last occurrence of 8 is at index 7
    }

    #[test]
    fn test_search_single_occurrence() {
        let ar = [1, 3, 4, 6, 8, 9, 11];
        assert_eq!(search(&ar, 8), Some(4)); // Only occurrence of 8 is at index 4
    }

    #[test]
    fn test_search_not_found() {
        let ar = [1, 3, 4, 6, 8, 9, 11];
        assert_eq!(search(&ar, 10), None); // 10 is not in the array
    }

    #[test]
    fn test_search_empty_array() {
        let ar: [i32; 0] = [];
        assert_eq!(search(&ar, 8), None); // Empty array returns None
    }

    #[test]
    fn test_search_first_element() {
        let ar = [8, 3, 4, 6, 1, 9, 11];
        assert_eq!(search(&ar, 8), Some(0)); // First element
    }

    #[test]
    fn test_search_multiple_occurrences() {
        let ar = [8, 3, 8, 6, 8, 9, 11];
        assert_eq!(search(&ar, 8), Some(4)); // Last occurrence of 8 is at index 4
    }

    #[test]
    fn test_search_all_same_elements() {
        let ar = [5, 5, 5, 5, 5];
        assert_eq!(search(&ar, 5), Some(4)); // Last occurrence is at the last index
    }
}
