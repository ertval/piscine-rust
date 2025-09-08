/// Given a vector `arr`, returns a vector where each element at index `i`
/// is the product of all elements of `arr` except `arr[i]`.
///
/// Uses prefix and suffix products to run in O(n) time and O(n) extra space.
pub fn get_products(arr: Vec<usize>) -> Vec<usize> {
    let n = arr.len();
    // If there are fewer than 2 elements there are no "other" products to compute
    if n <= 1 {
        return Vec::new();
    }

    // prefix[i] = product of arr[0..i]
    let mut prefix = vec![1usize; n];
    for i in 1..n {
        prefix[i] = prefix[i - 1] * arr[i - 1];
    }

    // suffix product on the fly to avoid allocating suffix array
    let mut result = vec![1usize; n];
    let mut suffix = 1usize;
    for i in (0..n).rev() {
        result[i] = prefix[i] * suffix;
        suffix *= arr[i];
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_products_example() {
        let arr = vec![1usize, 7, 3, 4];
        let out = get_products(arr);
        assert_eq!(out, vec![84, 12, 28, 21]);
    }

    #[test]
    fn test_empty_and_single() {
        assert_eq!(get_products(vec![]), vec![]);
        // For a single-element input there are no "other" elements, return empty
        assert_eq!(get_products(vec![5]), vec![]);
    }
}
