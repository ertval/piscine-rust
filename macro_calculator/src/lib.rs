use json::{object, JsonValue};

pub struct Food {
    pub name: String,
    pub calories: (String, String), // (kJ, kcal)
    pub fats: f64,
    pub carbs: f64,
    pub proteins: f64,
    pub nbr_of_portions: f64,
}

pub fn calculate_macros(foods: &[Food]) -> JsonValue {
    let mut total_cals = 0.0;
    let mut total_carbs = 0.0;
    let mut total_proteins = 0.0;
    let mut total_fats = 0.0;

    for food in foods {
        // Extract kcal value from the calories tuple
        let kcal_str = &food.calories.1; // Second element is kcal
        let kcal_value = extract_numeric_value(kcal_str);

        // Calculate totals considering number of portions
        total_cals += kcal_value * food.nbr_of_portions;
        total_carbs += food.carbs * food.nbr_of_portions;
        total_proteins += food.proteins * food.nbr_of_portions;
        total_fats += food.fats * food.nbr_of_portions;
    }

    // Round to 2 decimal places, then format to remove trailing zeros
    let cals = format_number(total_cals);
    let carbs = format_number(total_carbs);
    let proteins = format_number(total_proteins);
    let fats = format_number(total_fats);

    object! {
        "cals": cals,
        "carbs": carbs,
        "proteins": proteins,
        "fats": fats
    }
}

// Helper function to extract numeric value from strings like "510kcal"
fn extract_numeric_value(s: &str) -> f64 {
    let mut numeric_part = String::new();
    for c in s.chars() {
        if c.is_ascii_digit() || c == '.' {
            numeric_part.push(c);
        } else {
            break;
        }
    }
    numeric_part.parse::<f64>().unwrap_or(0.0)
}

// Helper function to format numbers according to the requirement:
// Round to 2 decimal places, but remove trailing zero if it ends in .x0
fn format_number(value: f64) -> f64 {
    // Round to 2 decimal places
    let rounded = (value * 100.0).round() / 100.0;

    // Convert to string to check if it ends with 0
    let formatted = format!("{:.2}", rounded);

    // If it ends with '0', parse it again to remove the trailing zero
    if formatted.ends_with('0') && !formatted.ends_with("00") {
        // Parse the string back but with only 1 decimal place
        format!("{:.1}", rounded).parse::<f64>().unwrap_or(rounded)
    } else {
        rounded
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_macros() {
        let foods = [
            Food {
                name: "big mac".to_owned(),
                calories: ("2133.84kJ".to_owned(), "510kcal".to_owned()),
                proteins: 27.,
                fats: 26.,
                carbs: 41.,
                nbr_of_portions: 2.,
            },
            Food {
                name: "pizza margherita".to_owned(),
                calories: ("1500.59kJ".to_owned(), "358.65kcal".to_owned()),
                proteins: 13.89,
                fats: 11.21,
                carbs: 49.07,
                nbr_of_portions: 4.9,
            },
        ];

        let result = calculate_macros(&foods);
        println!("{:#}", result);

        // Verify the values match the expected output
        assert_eq!(result["cals"], 2777.39);
        assert_eq!(result["carbs"], 322.44);
        assert_eq!(result["proteins"], 122.06);
        assert_eq!(result["fats"], 106.93);
    }

    #[test]
    fn test_format_number() {
        assert_eq!(format_number(12.294), 12.29);
        assert_eq!(format_number(12.295), 12.3); // 12.30 -> 12.3
        assert_eq!(format_number(10.00), 10.0); // 10.00 -> 10.0
        assert_eq!(format_number(10.10), 10.1); // 10.10 -> 10.1
    }

    #[test]
    fn test_extract_numeric_value() {
        assert_eq!(extract_numeric_value("510kcal"), 510.0);
        assert_eq!(extract_numeric_value("358.65kcal"), 358.65);
        assert_eq!(extract_numeric_value("2133.84kJ"), 2133.84);
    }
}
