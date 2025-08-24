pub fn talking(text: &str) -> &str {
    // Check if the text is empty
    if text.trim().is_empty() {
        return "Just say something!";
    }

    // Check if all alphabetic characters are uppercase (yelling)
    let has_letters = text.chars().any(|c| c.is_alphabetic());
    let is_yelling = has_letters
        && text
            .chars()
            .filter(|c| c.is_alphabetic())
            .all(|c| c.is_uppercase());

    // Check if it's a question (ends with '?')
    let is_question = text.trim().ends_with('?');

    match (is_yelling, is_question) {
        (true, true) => "Quiet, I am thinking!", // Yelling a question
        (true, false) => "There is no need to yell, calm down!", // Just yelling
        (false, true) => "Sure.",                // Asking without yelling
        (false, false) => "Interesting",         // Anything else
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_yelling_statement() {
        assert_eq!(
            talking("JUST DO IT!"),
            "There is no need to yell, calm down!"
        );
        assert_eq!(
            talking("LEAVE ME ALONE!"),
            "There is no need to yell, calm down!"
        );
    }

    #[test]
    fn test_question_without_yelling() {
        assert_eq!(talking("Hello how are you?"), "Sure.");
        assert_eq!(talking("Is everything ok with you?"), "Sure.");
    }

    #[test]
    fn test_yelling_question() {
        assert_eq!(talking("WHAT'S GOING ON?"), "Quiet, I am thinking!");
        assert_eq!(talking("HOW ARE YOU?"), "Quiet, I am thinking!");
    }

    #[test]
    fn test_normal_statement() {
        assert_eq!(talking("something"), "Interesting");
        assert_eq!(talking("Hello there"), "Interesting");
    }

    #[test]
    fn test_empty_input() {
        assert_eq!(talking(""), "Just say something!");
        assert_eq!(talking("   "), "Just say something!");
    }

    #[test]
    fn test_numbers_and_symbols() {
        // Numbers and symbols only - should be "Interesting"
        assert_eq!(talking("123456"), "Interesting");
        assert_eq!(talking("!@#$%^&*()"), "Interesting");

        // Mixed with letters
        assert_eq!(talking("HELLO123!"), "There is no need to yell, calm down!");
        assert_eq!(talking("hello123?"), "Sure.");
    }
}
