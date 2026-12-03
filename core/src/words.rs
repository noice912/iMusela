//! Small helpers for comparing names that are written in different ways.

/// The text with everything in round or square brackets taken out.
pub fn without_brackets(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut depth = 0usize;
    for c in text.chars() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    out
}

/// The letters and digits of `text`, in words one space apart.
pub fn letters_and_digits(text: &str) -> String {
    // Apostrophes vanish rather than split a word: "don't" is "dont".
    let joined = text
        .chars()
        .filter(|c| !matches!(c, '\'' | '\u{2019}' | '\u{2018}'))
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect::<String>();
    joined.split_whitespace().collect::<Vec<_>>().join(" ")
}
