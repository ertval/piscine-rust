pub enum Security {
    Unknown,
    Message,
    Warning,
    NotFound,
    UnexpectedUrl,
}

pub fn fetch_data(server: Result<&str, &str>, security_level: Security) -> String {
    match security_level {
        Security::Unknown => {
            match server {
                Ok(url) => url.to_string(),
                Err(_) => panic!(), // Panics with no custom message
            }
        }
        Security::Message => {
            match server {
                Ok(url) => url.to_string(),
                Err(_) => panic!("ERROR: program stops"), // Panics with custom message
            }
        }
        Security::Warning => {
            match server {
                Ok(url) => url.to_string(),
                Err(_) => "WARNING: check the server".to_string(), // Returns warning message
            }
        }
        Security::NotFound => {
            match server {
                Ok(url) => url.to_string(),
                Err(error_msg) => format!("Not found: {}", error_msg), // Returns formatted error
            }
        }
        Security::UnexpectedUrl => {
            match server {
                Ok(url) => panic!("{}", url), // Panics with the server URL as message
                Err(error_msg) => error_msg.to_string(), // Returns the error message
            }
        }
    }
}
