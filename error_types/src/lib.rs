use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Eq, PartialEq)]
pub struct FormError {
    pub form_values: (&'static str, String),
    pub date: String,
    pub err: &'static str,
}

impl FormError {
    pub fn new(field_name: &'static str, field_value: String, err: &'static str) -> Self {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        // Convert to a simple date format (this is a simplified version)
        // In a real application, you'd use a proper date library
        let date = format_timestamp(now);

        FormError {
            form_values: (field_name, field_value),
            date,
            err,
        }
    }
}

#[derive(Debug, Eq, PartialEq)]
pub struct Form {
    pub name: String,
    pub password: String,
}

impl Form {
    pub fn validate(&self) -> Result<(), FormError> {
        // Validate name
        if self.name.is_empty() {
            return Err(FormError::new(
                "name",
                self.name.clone(),
                "Username is empty",
            ));
        }

        // Validate password length
        if self.password.len() < 8 {
            return Err(FormError::new(
                "password",
                self.password.clone(),
                "Password should be at least 8 characters long",
            ));
        }

        // Validate password composition
        if !is_valid_password(&self.password) {
            return Err(FormError::new(
                "password",
                self.password.clone(),
                "Password should be a combination of ASCII numbers, letters and symbols",
            ));
        }

        Ok(())
    }
}

fn is_valid_password(password: &str) -> bool {
    let mut has_letter = false;
    let mut has_number = false;
    let mut has_symbol = false;

    for c in password.chars() {
        if c.is_ascii_alphabetic() {
            has_letter = true;
        } else if c.is_ascii_digit() {
            has_number = true;
        } else if c.is_ascii_punctuation()
            || c.is_ascii() && !c.is_alphanumeric() && !c.is_whitespace()
        {
            has_symbol = true;
        }
    }

    has_letter && has_number && has_symbol
}

fn format_timestamp(timestamp: u64) -> String {
    // This is a simplified timestamp formatter
    // For production code, use chrono or time crate
    let days_since_epoch = timestamp / 86400;
    let epoch_date = 719163; // Days from year 1 to Unix epoch (1970-01-01)
    let _total_days = epoch_date + days_since_epoch;

    // Simple approximation - in real code use proper date library
    let year = 1970 + (days_since_epoch / 365);
    let day_of_year = days_since_epoch % 365;
    let month = (day_of_year / 30) + 1;
    let day = (day_of_year % 30) + 1;

    let seconds_today = timestamp % 86400;
    let hours = seconds_today / 3600;
    let minutes = (seconds_today % 3600) / 60;
    let seconds = seconds_today % 60;

    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        year, month, day, hours, minutes, seconds
    )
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
