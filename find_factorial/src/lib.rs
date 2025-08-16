pub fn factorial(num: u64) -> u64 {
	// 0! and 1! are both 1. For other n, compute iteratively to avoid recursion.
	if num == 0 || num == 1 {
		return 1;
	}

	let mut acc: u64 = 1;
	for i in 2..=num {
		acc = acc.saturating_mul(i);
	}
	acc
}


#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn factorial_of_0() {
		assert_eq!(factorial(0), 1);
	}

	#[test]
	fn factorial_of_1() {
		assert_eq!(factorial(1), 1);
	}

	#[test]
	fn factorial_of_5() {
		assert_eq!(factorial(5), 120);
	}

	#[test]
	fn factorial_of_10() {
		assert_eq!(factorial(10), 3628800);
	}

	#[test]
	fn factorial_of_19() {
		assert_eq!(factorial(19), 121645100408832000);
	}
}