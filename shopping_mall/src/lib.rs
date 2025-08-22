pub mod mall;
pub use mall::*;
use std::collections::HashMap;
use edit_distance::edit_distance;

/// Returns the Store with the most square_meters
pub fn biggest_store(mall: &Mall) -> (&str, &Store) {
    let mut biggest_name = "";
    let mut biggest_store = None;
    let mut max_size = 0;

    for floor in mall.floors.values() {
        for (store_name, store) in &floor.stores {
            if store.square_meters > max_size {
                max_size = store.square_meters;
                biggest_name = store_name;
                biggest_store = Some(store);
            }
        }
    }

    (biggest_name, biggest_store.unwrap())
}

/// Returns a vector containing the Employee(s) with the highest salary
pub fn highest_paid_employee(mall: &Mall) -> Vec<(&str, &Employee)> {
    let mut max_salary = 0.0;
    let mut highest_paid = Vec::new();

    // First pass: find the maximum salary
    for floor in mall.floors.values() {
        for store in floor.stores.values() {
            for employee in store.employees.values() {
                if employee.salary > max_salary {
                    max_salary = employee.salary;
                }
            }
        }
    }

    // Second pass: collect all employees with the maximum salary
    for floor in mall.floors.values() {
        for store in floor.stores.values() {
            for (employee_name, employee) in &store.employees {
                if (employee.salary - max_salary).abs() < f64::EPSILON {
                    highest_paid.push((employee_name.as_str(), employee));
                }
            }
        }
    }

    highest_paid
}

/// Returns the number of employees and guards as a usize
pub fn nbr_of_employees(mall: &Mall) -> usize {
    let mut count = 0;

    // Count employees
    for floor in mall.floors.values() {
        for store in floor.stores.values() {
            count += store.employees.len();
        }
    }

    // Count guards
    count += mall.guards.len();

    count
}

/// If there is not at least 1 guard for every 200 square meters of total floor size,
/// a guard should be added to the Mall.guards
pub fn check_for_securities(mall: &mut Mall, guards_to_add: HashMap<String, Guard>) {
    // Calculate total floor size using floor size limits
    let total_square_meters: u64 = mall.floors.values().map(|floor| floor.size_limit).sum();

    // Calculate required number of guards: 1 guard per 200 square meters (ceiling)
    let required_guards = ((total_square_meters + 199) / 200) as usize;
    let current_guards = mall.guards.len();

    if current_guards < required_guards {
        let guards_needed = required_guards - current_guards;

        for (name, guard) in guards_to_add.into_iter().take(guards_needed) {
            mall.guards.insert(name, guard);
        }
    }
}

/// For each employee, the salary will be raised by 10% if they work for 10 hours or more,
/// else their salary will be decreased by 10%. Guards are not employees of the mall.
pub fn cut_or_raise(mall: &mut Mall) {
    for floor in mall.floors.values_mut() {
        for store in floor.stores.values_mut() {
            for employee in store.employees.values_mut() {
                let working_hours = employee.working_hours.1 - employee.working_hours.0;

                if working_hours >= 10 {
                    // Raise salary by 10%
                    employee.salary = (employee.salary * 1.1 * 10000.0).round() / 10000.0;
                } else {
                    // Decrease salary by 10%
                    employee.salary = (employee.salary * 0.9 * 10000.0).round() / 10000.0;
                }
            }
        }
    }
}

// Returns Some("NN%") if compared is similar enough to expected, otherwise None.
pub fn expected_variable(compared: &str, expected: &str) -> Option<String> {
    // Helper: detect snake_case (contains '_' and no spaces) or camel case (no '_' and has uppercase letters)
    fn is_snake_case(s: &str) -> bool {
        if s.is_empty() { return false; }
        if s.contains(' ') { return false; }
        // must contain at least one underscore
        if !s.contains('_') { return false; }
        // allow lowercase letters, digits and underscores
        s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
    }

    fn is_camel_case(s: &str) -> bool {
        if s.is_empty() { return false; }
        if s.contains('_') || s.contains(' ') { return false; }
        // must contain at least one uppercase letter (Pascal or camel)
        s.chars().any(|c| c.is_ascii_uppercase())
    }

    // Check casing
    if !(is_snake_case(compared) || is_camel_case(compared)) {
        return None;
    }

    if expected.is_empty() {
        return None;
    }

    // Case-insensitive: compare lowered forms
    let comp_lower = compared.to_lowercase();
    let expected_lower = expected.to_lowercase();

    let dist = edit_distance(&comp_lower, &expected_lower) as isize;
    let expected_len = expected_lower.chars().count() as isize;

    if expected_len == 0 { return None; }

    // similarity percent = ((expected_len - dist) / expected_len) * 100
    let mut similarity = ((expected_len - dist) * 100) as f64 / (expected_len as f64);
    if similarity < 0.0 { similarity = 0.0; }

    let percent = similarity.round() as i64; // round to nearest integer

    if percent as f64 <= 50.0 {
        None
    } else {
        Some(format!("{}%", percent))
    }
}
