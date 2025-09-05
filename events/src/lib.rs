use chrono::Duration;
use colored::*;

#[derive(Debug, Eq, PartialEq)]
pub enum Position {
    Top,
    Bottom,
    Center,
}

#[derive(Debug, Eq, PartialEq)]
pub struct Notification {
    pub size: u32,
    pub color: (u8, u8, u8),
    pub position: Position,
    pub content: String,
}

#[derive(Debug)]
pub enum Event<'a> {
    Remainder(&'a str),
    Registration(Duration),
    Appointment(&'a str),
    Holiday,
}

use std::fmt;

impl fmt::Display for Notification {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    // Force colored output (emit ANSI escape sequences) so the Display
    // always contains the color codes regardless of terminal detection.
    colored::control::set_override(true);
    let (r, g, b) = self.color;
    let colored = self.content.as_str().truecolor(r, g, b);
    write!(f, "({:?}, {}, {})", self.position, self.size, colored)
    }
}

use Event::*;

impl Event<'_> {
    pub fn notify(&self) -> Notification {
        match self {
            Remainder(text) => Notification {
                size: 50,
                color: (50, 50, 50),
                position: Position::Bottom,
                content: text.to_string(),
            },
            Registration(duration) => {
                // Format duration as H:M:S (hours, minutes, seconds)
                let secs = duration.num_seconds();
                let hours = secs / 3600;
                let minutes = (secs % 3600) / 60;
                let seconds = secs % 60;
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
    use chrono::Duration;

    #[test]
    fn sample_output() {
        let remainder = Remainder("Go to the doctor");
        assert_eq!(
            format!("{}", remainder.notify()),
            format!("(Bottom, 50, {} )", "Go to the doctor".truecolor(50,50,50))
        );
        let registration = Registration(Duration::seconds(49094));
        let reg = registration.notify();
        // 49094 seconds -> 13h 38m 14s
        assert!(reg.content.contains("13H:38M:14S"));
    }
}
