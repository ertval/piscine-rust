pub mod mall;
pub use mall::*;
use std::collections::HashMap;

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
    // Calculate total floor size
    let total_square_meters: u64 = mall
        .floors
        .values()
        .flat_map(|floor| floor.stores.values())
        .map(|store| store.square_meters)
        .sum();

    // Calculate required number of guards (1 guard per 200 square meters)
    let required_guards = (total_square_meters + 199) / 200; // Integer ceiling division
    let current_guards = mall.guards.len();

    if current_guards < required_guards as usize {
        let guards_needed = required_guards as usize - current_guards;

        // Add guards from the provided map until we have enough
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
