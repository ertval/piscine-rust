use chrono::{DateTime, Datelike, Utc};
use std::collections::HashMap;

pub fn commits_per_week(data: &json::JsonValue) -> HashMap<String, u32> {
    let mut week_counts = HashMap::new();

    if data.is_array() {
        for commit in data.members() {
            let commit_obj = &commit["commit"];
            let author = &commit_obj["author"];
            if let Some(date_str) = author["date"].as_str() {
                if let Ok(date) = DateTime::parse_from_rfc3339(date_str) {
                    let utc_date = date.with_timezone(&Utc);
                    let year = utc_date.year();
                    let week = utc_date.iso_week().week();
                    let week_key = format!("{}-W{}", year, week);

                    *week_counts.entry(week_key).or_insert(0) += 1;
                }
            }
        }
    }

    week_counts
}

pub fn commits_per_author(data: &json::JsonValue) -> HashMap<String, u32> {
    let mut author_counts = HashMap::new();

    if data.is_array() {
        for commit in data.members() {
            let author = &commit["author"];
            if let Some(login) = author["login"].as_str() {
                *author_counts.entry(login.to_string()).or_insert(0) += 1;
            }
        }
    }

    author_counts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_commits_per_author_empty() {
        let data = json::parse("[]").unwrap();
        let result = commits_per_author(&data);
        assert!(result.is_empty());
    }

    #[test]
    fn test_commits_per_week_empty() {
        let data = json::parse("[]").unwrap();
        let result = commits_per_week(&data);
        assert!(result.is_empty());
    }

    #[test]
    fn test_commits_per_author_basic() {
        let json_data = r#"[
            {
                "author": {
                    "login": "user1"
                }
            },
            {
                "author": {
                    "login": "user2"
                }
            },
            {
                "author": {
                    "login": "user1"
                }
            }
        ]"#;

        let data = json::parse(json_data).unwrap();
        let result = commits_per_author(&data);

        assert_eq!(result.get("user1"), Some(&2));
        assert_eq!(result.get("user2"), Some(&1));
    }

    #[test]
    fn test_commits_per_week_basic() {
        let json_data = r#"[
            {
                "commit": {
                    "author": {
                        "date": "2020-01-01T00:00:00Z"
                    }
                }
            },
            {
                "commit": {
                    "author": {
                        "date": "2020-01-02T00:00:00Z"
                    }
                }
            }
        ]"#;

        let data = json::parse(json_data).unwrap();
        let result = commits_per_week(&data);

        // Both dates should be in week 1 of 2020
        assert_eq!(result.get("2020-W1"), Some(&2));
    }
}
