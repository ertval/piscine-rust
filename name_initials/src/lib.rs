pub fn initials(names: Vec<&str>) -> Vec<String> {
    let mut out = Vec::with_capacity(names.len());
    for name in names {
        let parts: Vec<&str> = name.split_whitespace().collect();
        let parts_count = parts.len();
        // each initial will be like "X." plus a separating space -> reserve 3*count
        let mut s = String::with_capacity(parts_count * 3);
        for (i, part) in parts.into_iter().enumerate() {
            if let Some(ch) = part.chars().next() {
                s.push(ch.to_ascii_uppercase());
                s.push('.');
                if i + 1 != parts_count {
                    s.push(' ');
                }
            }
        }
        out.push(s);
    }
    out
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic() {
        let names = vec!["Harry Potter", "Someone Else", "J. L.", "Barack Obama"];
        let res = initials(names);
    assert_eq!(res, vec!["H. P.", "S. E.", "J. L.", "B. O."]);
    }
}
