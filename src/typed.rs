//! Typing input: a time entered as digits and at most one `.`.
//!
//! Without a dot the digits are hundredths of a second: `1234` is 12.34 and
//! `5` is 0.05. A dot says where the seconds end instead: `12.` is 12.00,
//! `.5` is 0.50 and `.123` is 0.12 (decimals beyond the second are cut off).

use crate::stats::fmt_cs;

/// What the clock shows while nothing has been typed.
pub const PLACEHOLDER: &str = "--.--";
/// Longest input accepted, in characters.
const MAX_LEN: usize = 9;
/// Largest time accepted: 9999.99 s.
const MAX_CS: u64 = 999_999;

/// The typed time in centiseconds; `None` for an empty input.
pub fn parse(input: &str) -> Option<u64> {
    if input.is_empty() {
        return None;
    }
    match input.split_once('.') {
        None => input.parse().ok(),
        Some((secs, frac)) => {
            let secs: u64 = if secs.is_empty() { 0 } else { secs.parse().ok()? };
            // first two decimals, padded on the right: "3" -> 30
            let cs: String = frac.chars().chain(['0', '0']).take(2).collect();
            Some(secs * 100 + cs.parse::<u64>().ok()?)
        }
    }
}

/// Add a typed character. Only digits and one `.` are accepted, and only while
/// the result stays a sensible time. Returns whether the character was taken.
pub fn push(input: &mut String, c: char) -> bool {
    let ok_char = c.is_ascii_digit() || (c == '.' && !input.contains('.'));
    if !ok_char || input.len() >= MAX_LEN {
        return false;
    }
    input.push(c);
    if parse(input).is_some_and(|cs| cs <= MAX_CS) {
        true
    } else {
        input.pop();
        false
    }
}

/// How the input is shown on the clock.
pub fn preview(input: &str) -> String {
    parse(input).map_or_else(|| PLACEHOLDER.to_string(), fmt_cs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digits_are_hundredths() {
        assert_eq!(parse(""), None);
        assert_eq!(parse("5"), Some(5));
        assert_eq!(parse("12"), Some(12));
        assert_eq!(parse("123"), Some(123));
        assert_eq!(parse("1234"), Some(1234));
    }

    #[test]
    fn a_dot_decides_where_the_seconds_end() {
        assert_eq!(parse("12."), Some(1200));
        assert_eq!(parse("."), Some(0));
        assert_eq!(parse(".5"), Some(50));
        assert_eq!(parse(".05"), Some(5));
        assert_eq!(parse(".123"), Some(12)); // cut, not rounded
        assert_eq!(parse("12.3"), Some(1230));
        assert_eq!(parse("12.345"), Some(1234));
        assert_eq!(parse("9.99"), Some(999));
    }

    #[test]
    fn push_only_takes_digits_and_one_dot() {
        let mut s = String::new();
        assert!(push(&mut s, '1'));
        assert!(!push(&mut s, 'x'));
        assert!(!push(&mut s, '-'));
        assert!(!push(&mut s, ' '));
        assert!(push(&mut s, '.'));
        assert!(!push(&mut s, '.'));
        assert!(push(&mut s, '5'));
        assert_eq!(s, "1.5");
    }

    #[test]
    fn push_refuses_absurd_times() {
        let mut s = String::new();
        for _ in 0..6 {
            assert!(push(&mut s, '9'));
        }
        assert_eq!(parse(&s), Some(999_999)); // 9999.99 s
        assert!(!push(&mut s, '9'));
        assert!(!push(&mut s, '.')); // would be 999999 s
        assert_eq!(s, "999999");

        let mut s = String::new();
        for _ in 0..9 {
            push(&mut s, '.');
            push(&mut s, '1');
        }
        assert!(s.len() <= MAX_LEN);
    }

    #[test]
    fn preview_shows_placeholder_or_the_formatted_time() {
        assert_eq!(preview(""), "--.--");
        assert_eq!(preview("1234"), "12.34");
        assert_eq!(preview("12."), "12.00");
        assert_eq!(preview(".123"), "0.12");
        assert_eq!(preview("6234"), "1:02.34");
    }
}
