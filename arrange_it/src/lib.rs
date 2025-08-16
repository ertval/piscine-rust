pub fn arrange_phrase(phrase: &str) -> String {
    if phrase.is_empty() {
        return String::new();
    }
    let words: Vec<&str> = phrase.split_whitespace().collect();
    let mut out: Vec<Option<String>> = vec![None; words.len()];
    for w in words {
        // find the digit in the word
        if let Some(ch) = w.chars().find(|c| c.is_ascii_digit()) {
            let idx = ch.to_digit(10).unwrap() as usize;
            if idx >= 1 && idx <= out.len() {
                // strip digits from the word
                let cleaned: String = w.chars().filter(|c| !c.is_ascii_digit()).collect();
                out[idx - 1] = Some(cleaned);
            }
        }
    }
    let mut res = String::new();
    let mut first = true;
    for opt in out.into_iter() {
        if let Some(word) = opt {
            if !first {
                res.push(' ');
            }
            res.push_str(&word);
            first = false;
        }
    }
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic() {
        assert_eq!(arrange_phrase("is2 Thi1s T4est 3a"), "This is a Test");
    }
}
