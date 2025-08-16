pub fn rev_str(input: &str) -> String {
	// Reverse by Unicode scalar values. This handles multi-byte UTF-8 characters
	// correctly at the codepoint level (sufficient for this exercise).
	input.chars().rev().collect()
}


#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn reverses_ascii() {
		assert_eq!(rev_str("hello"), "olleh");
	}

	#[test]
	fn reverses_unicode() {
		assert_eq!(rev_str("héllo"), "olléh");
	}

	#[test]
	fn reverses_cjk() {
		assert_eq!(rev_str("日本語"), "語本日");
	}

	#[test]
	fn empty_string() {
		assert_eq!(rev_str(""), "");
	}
}