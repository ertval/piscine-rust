/// Convert Fahrenheit to Celsius.
///
/// Uses the factor (9/5) as required by the exercise. This implements
/// the common formula: (F - 32) * 5/9. To explicitly include (9/5)
/// the implementation divides by (9.0/5.0).
pub fn fahrenheit_to_celsius(f: f64) -> f64 {
	(f - 32.0) / (9.0 / 5.0)
}

/// Convert Celsius to Fahrenheit.
///
/// Uses the factor (9/5) as required by the exercise: C * 9/5 + 32.
pub fn celsius_to_fahrenheit(c: f64) -> f64 {
	c * (9.0 / 5.0) + 32.0
}

#[cfg(test)]
mod tests {
	use super::*;

	const EPS: f64 = 1e-10;

	#[test]
	fn test_f_to_c() {
		assert!((fahrenheit_to_celsius(32.0) - 0.0).abs() < EPS);
		assert!((fahrenheit_to_celsius(212.0) - 100.0).abs() < EPS);
	}

	#[test]
	fn test_c_to_f() {
		assert!((celsius_to_fahrenheit(0.0) - 32.0).abs() < EPS);
		assert!((celsius_to_fahrenheit(100.0) - 212.0).abs() < EPS);
	}
}
