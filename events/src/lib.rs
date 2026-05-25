use colored::*;
use std::{fmt, time::Duration};

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Position {
    Top,
    Bottom,
    Center,
}

#[derive(Debug, PartialEq, Clone)]
pub struct Notification {
    pub size: u32,
    pub color: (u8, u8, u8),
    pub position: Position,
    pub content: String,
}

#[derive(Clone, Copy)]
pub enum Event<'a> {
    Remainder(&'a str),
    Registration(Duration),
    Appointment(&'a str),
    Holiday,
}

impl fmt::Display for Notification {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Force colored output so tests capture ANSI color codes.
        colored::control::set_override(true);
        let (r, g, b) = self.color;
        let colored = self.content.as_str().truecolor(r, g, b);
        write!(f, "({:?}, {}, {})", self.position, self.size, colored)
    }
}

use Event::*;

impl Event<'_> {
    pub fn notify(self) -> Notification {
        match self {
            Remainder(text) => Notification {
                size: 50,
                color: (50, 50, 50),
                position: Position::Bottom,
                content: text.to_string(),
            },
            Registration(duration) => {
                let total_secs = duration.as_secs();
                let hours = total_secs / 3600;
                let minutes = (total_secs % 3600) / 60;
                let seconds = total_secs % 60;
                let content = format!(
                    "You have {}H:{}M:{}S left before the registration ends",
                    hours, minutes, seconds
                );
                Notification {
                    size: 30,
                    color: (255, 2, 22),
                    position: Position::Top,
                    content,
                }
            }
            Appointment(text) => Notification {
                size: 100,
                color: (200, 200, 3),
                position: Position::Center,
                content: text.to_string(),
            },
            Holiday => Notification {
                size: 25,
                color: (0, 255, 0),
                position: Position::Top,
                content: "Enjoy your holiday".to_string(),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn sample_output() {
        let remainder = Remainder("Go to the doctor");
        assert_eq!(
            format!("{}", remainder.notify()),
            format!(
                "(Bottom, 50, {})",
                "Go to the doctor".truecolor(50, 50, 50)
            )
        );
        let registration = Registration(Duration::from_secs(49094));
        let reg = registration.notify();
        assert_eq!(
            reg.content,
            "You have 13H:38M:14S left before the registration ends"
        );
    }
}
