use chrono::{Datelike, NaiveDate, Weekday};

pub fn middle_day(year: u32) -> Option<Weekday> {
    // Check if it's a leap year
    let is_leap = (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0);

    // Calculate total days in the year
    let total_days = if is_leap { 366 } else { 365 };

    // If the year has an even number of days, there's no exact middle day
    if total_days % 2 == 0 {
        return None;
    }

    // Calculate the middle day (1-indexed)
    let middle_day_number = (total_days + 1) / 2;

    // Create a date for January 1st of the given year
    let jan_1 = NaiveDate::from_ymd_opt(year as i32, 1, 1)?;

    // Add the number of days to get to the middle day (subtract 1 because we start from day 1)
    let middle_date = jan_1.checked_add_days(chrono::Days::new((middle_day_number - 1) as u64))?;

    // Return the weekday
    Some(middle_date.weekday())
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Weekday;

    #[test]
    fn test_odd_year_days() {
        // Test year 1022 from the example (should be Tuesday)
        let result = middle_day(1022);
        assert!(result.is_some());
        // The example shows it should return Tuesday
        assert_eq!(result, Some(Weekday::Tue));
    }

    #[test]
    fn test_leap_year() {
        // 2024 is a leap year (366 days = even), should return None
        assert_eq!(middle_day(2024), None);
    }

    #[test]
    fn test_non_leap_year() {
        // 2023 is not a leap year (365 days = odd), should return Some
        let result = middle_day(2023);
        assert!(result.is_some());
    }

    #[test]
    fn test_century_year_not_leap() {
        // 1900 is divisible by 100 but not 400, so not a leap year (365 days)
        let result = middle_day(1900);
        assert!(result.is_some());
    }

    #[test]
    fn test_century_year_leap() {
        // 2000 is divisible by 400, so it's a leap year (366 days = even)
        assert_eq!(middle_day(2000), None);
    }
}
