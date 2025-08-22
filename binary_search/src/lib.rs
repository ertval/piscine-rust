pub fn binary_search(sorted_list: &[i32], target: i32) -> Option<usize> {
    let mut left = 0;
    let mut right = sorted_list.len();

    while left < right {
        let mid = left + (right - left) / 2;

        match sorted_list[mid].cmp(&target) {
            std::cmp::Ordering::Equal => return Some(mid),
            std::cmp::Ordering::Greater => right = mid,
            std::cmp::Ordering::Less => left = mid + 1,
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_binary_search_found() {
        let sorted_list = vec![1, 3, 5, 7, 9, 11, 13];
        assert_eq!(binary_search(&sorted_list, 7), Some(3));
        assert_eq!(binary_search(&sorted_list, 1), Some(0));
        assert_eq!(binary_search(&sorted_list, 13), Some(6));
        assert_eq!(binary_search(&sorted_list, 5), Some(2));
    }

    #[test]
    fn test_binary_search_not_found() {
        let sorted_list = vec![1, 3, 5, 7, 9, 11, 13];
        assert_eq!(binary_search(&sorted_list, 2), None);
        assert_eq!(binary_search(&sorted_list, 0), None);
        assert_eq!(binary_search(&sorted_list, 15), None);
        assert_eq!(binary_search(&sorted_list, 8), None);
    }

    #[test]
    fn test_binary_search_empty_list() {
        let sorted_list: Vec<i32> = vec![];
        assert_eq!(binary_search(&sorted_list, 5), None);
    }

    #[test]
    fn test_binary_search_single_element() {
        let sorted_list = vec![42];
        assert_eq!(binary_search(&sorted_list, 42), Some(0));
        assert_eq!(binary_search(&sorted_list, 41), None);
    }
}
