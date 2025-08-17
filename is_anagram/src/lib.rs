pub fn is_anagram(s1: &str, s2: &str) -> bool {
    let s1_lower = s1.to_lowercase();
    let s2_lower = s2.to_lowercase();
    if s1_lower.len() != s2_lower.len() {
        return false;
    }
    let mut s1_chars: Vec<char> = s1_lower.chars().collect();
    let mut s2_chars: Vec<char> = s2_lower.chars().collect();
    s1_chars.sort_unstable();
    s2_chars.sort_unstable();
    s1_chars == s2_chars
}