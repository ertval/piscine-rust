#[derive(Debug, PartialEq)]
pub struct CipherError {
    pub expected: String,
}

pub fn cipher(original: &str, ciphered: &str) -> Result<(), CipherError> {
    let expected_cipher = atbash_encode(original);

    if expected_cipher == ciphered {
        Ok(())
    } else {
        Err(CipherError {
            expected: expected_cipher,
        })
    }
}

fn atbash_encode(text: &str) -> String {
    text.chars()
        .map(|c| {
            match c {
                'a'..='z' => {
                    let offset = c as u8 - b'a';
                    (b'z' - offset) as char
                }
                'A'..='Z' => {
                    let offset = c as u8 - b'A';
                    (b'Z' - offset) as char
                }
                _ => c, // Non-alphabetic characters remain unchanged
            }
        })
        .collect()
}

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
