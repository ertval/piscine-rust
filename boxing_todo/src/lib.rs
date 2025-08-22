mod err;

pub use err::{ParseErr, ReadErr};
use std::error::Error;
use std::fs;

#[derive(Debug, Eq, PartialEq)]
pub struct Task {
    pub id: u32,
    pub description: String,
    pub level: u32,
}

#[derive(Debug, Eq, PartialEq)]
pub struct TodoList {
    pub title: String,
    pub tasks: Vec<Task>,
}

impl TodoList {
    pub fn get_todo(path: &str) -> Result<TodoList, Box<dyn Error>> {
        // Read the file
        let content = match fs::read_to_string(path) {
            Ok(content) => content,
            Err(e) => {
                return Err(Box::new(ReadErr {
                    child_err: Box::new(e),
                }))
            }
        };

        // Parse the JSON
        let parsed = match json::parse(&content) {
            Ok(parsed) => parsed,
            Err(e) => return Err(Box::new(ParseErr::Malformed(Box::new(e)))),
        };

        // Extract title
        let title = match parsed["title"].as_str() {
            Some(title) => title.to_string(),
            None => {
                return Err(Box::new(ParseErr::Malformed(Box::new(
                    std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        "Missing or invalid title field",
                    ),
                ))))
            }
        };

        // Extract tasks
        let tasks_array = if parsed["tasks"].is_array() {
            &parsed["tasks"]
        } else {
            return Err(Box::new(ParseErr::Malformed(Box::new(
                std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "Missing or invalid tasks field",
                ),
            ))));
        };

        // Check if tasks array is empty
        if tasks_array.len() == 0 {
            return Err(Box::new(ParseErr::Empty));
        }

        // Parse each task
        let mut tasks = Vec::new();
        for i in 0..tasks_array.len() {
            let task_json = &tasks_array[i];

            let id = match task_json["id"].as_u32() {
                Some(id) => id,
                None => {
                    return Err(Box::new(ParseErr::Malformed(Box::new(
                        std::io::Error::new(
                            std::io::ErrorKind::InvalidData,
                            "Missing or invalid id field in task",
                        ),
                    ))))
                }
            };

            let description = match task_json["description"].as_str() {
                Some(desc) => desc.to_string(),
                None => {
                    return Err(Box::new(ParseErr::Malformed(Box::new(
                        std::io::Error::new(
                            std::io::ErrorKind::InvalidData,
                            "Missing or invalid description field in task",
                        ),
                    ))))
                }
            };

            let level = match task_json["level"].as_u32() {
                Some(level) => level,
                None => {
                    return Err(Box::new(ParseErr::Malformed(Box::new(
                        std::io::Error::new(
                            std::io::ErrorKind::InvalidData,
                            "Missing or invalid level field in task",
                        ),
                    ))))
                }
            };

            tasks.push(Task {
                id,
                description,
                level,
            });
        }

        Ok(TodoList { title, tasks })
    }
}
