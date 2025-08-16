pub fn capitalize_first(input: &str) -> String {
    let mut chars = input.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => first.to_uppercase().to_string() + chars.as_str(),
    }
}

pub fn title_case(input: &str) -> String {
    input.split(' ').map(capitalize_first).collect::<Vec<String>>().join(" ")
}

pub fn change_case(input: &str) -> String {
    input.chars().map(|c| {
        if c.is_uppercase() {
            c.to_lowercase().to_string()
        } else {
            c.to_uppercase().to_string()
        }
    }).collect()
}