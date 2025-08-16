pub fn delete_and_backspace(s: &mut String) {
    let mut chars: Vec<Option<char>> = s.chars().map(Some).collect();
    let len = chars.len();
    for i in 0..len {
        if chars[i].is_none() {
            continue;
        }
        match chars[i].unwrap() {
            '-' => {
                // remove this operator
                chars[i] = None;
                // find previous character to remove
                let mut j = i as isize - 1;
                while j >= 0 {
                    if let Some(ch) = chars[j as usize] {
                        if ch != '-' && ch != '+' {
                            chars[j as usize] = None;
                            break;
                        }
                    }
                    j -= 1;
                }
            }
            '+' => {
                // remove this operator
                chars[i] = None;
                // find next character to remove
                let mut j = i + 1;
                while j < len {
                    if let Some(ch) = chars[j] {
                        if ch != '-' && ch != '+' {
                            chars[j] = None;
                            break;
                        }
                    }
                    j += 1;
                }
            }
            _ => {}
        }
    }
    let mut out = String::with_capacity(len);
    for opt in chars.into_iter() {
        if let Some(ch) = opt {
            if ch != '-' && ch != '+' {
                out.push(ch);
            }
        }
    }
    s.clear();
    s.push_str(&out);
}

pub fn do_operations(v: &mut [String]) {
    for s in v.iter_mut() {
        if let Some(pos) = s.find('+') {
            let left = s[..pos].parse::<i32>().unwrap_or(0);
            let right = s[pos + 1..].parse::<i32>().unwrap_or(0);
            *s = (left + right).to_string();
        } else if let Some(pos) = s.find('-') {
            let left = s[..pos].parse::<i32>().unwrap_or(0);
            let right = s[pos + 1..].parse::<i32>().unwrap_or(0);
            *s = (left - right).to_string();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let mut a = "bpp--o+er+++sskroi-++lcw".to_owned();
        delete_and_backspace(&mut a);
        assert_eq!(a, "borrow");

        let mut b = ["2+2".to_owned(), "3+2".to_owned(), "10-3".to_owned(), "5+5".to_owned()];
        do_operations(&mut b);
        assert_eq!(b, ["4".to_owned(), "5".to_owned(), "7".to_owned(), "10".to_owned()]);
    }
}
