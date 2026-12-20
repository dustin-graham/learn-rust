//! Module 3: `String`, `&str`, UTF-8, and string slices.
//!
//! Lesson: `05-strings.md`.
#![allow(unused_variables)]

/// Exercise 3.1: the first word.
///
/// Difficulty: ★☆☆
///
/// Return the first whitespace-separated word as a slice of `s`.
/// Skip leading whitespace. Return `""` if there is no word.
///
/// ```text
/// first_word("bench press") == "bench"
/// first_word("  deadlift ") == "deadlift"
/// first_word("   ")         == ""
/// ```
///
/// Constraint: do not allocate. Return a slice of the input.
pub fn first_word(s: &str) -> &str {
    todo!()
}

/// Exercise 3.2: count vowels.
///
/// Difficulty: ★☆☆
///
/// Count the ASCII vowels `a e i o u`, upper or lower case.
///
/// ```text
/// count_vowels("Overhead Press") == 5
/// count_vowels("rhythm")         == 0
/// ```
pub fn count_vowels(s: &str) -> usize {
    todo!()
}

/// Exercise 3.3: capitalize every word.
///
/// Difficulty: ★★☆
///
/// Split on whitespace. Uppercase the first character of each word and
/// lowercase the rest. Join the words with a single space.
///
/// ```text
/// capitalize_words("romanian  DEADLIFT") == "Romanian Deadlift"
/// capitalize_words("élan vital")          == "Élan Vital"
/// capitalize_words("")                    == ""
/// ```
///
/// Hint: `char::to_uppercase` returns an iterator, not a `char`.
pub fn capitalize_words(s: &str) -> String {
    todo!()
}

/// Exercise 3.4: truncate to a number of characters.
///
/// Difficulty: ★★☆
///
/// Return the first `max_chars` characters (Unicode scalar values) of
/// `s` as a slice. If `s` is shorter, return all of it.
///
/// ```text
/// truncate_chars("squat", 3)  == "squ"
/// truncate_chars("héllo", 2)  == "hé"   // "é" is 2 bytes
/// truncate_chars("row", 10)   == "row"
/// ```
///
/// Constraint: do not allocate. `&s[..max_chars]` is wrong: it counts
/// bytes and can panic on a character boundary. Find the byte index
/// with `char_indices`.
pub fn truncate_chars(s: &str, max_chars: usize) -> &str {
    todo!()
}

/// Exercise 3.5: palindrome check.
///
/// Difficulty: ★★☆
///
/// Ignore every character that is not alphanumeric. Compare letters
/// case-insensitively (`to_lowercase`). Empty input is a palindrome.
///
/// ```text
/// is_palindrome("A man, a plan, a canal: Panama") == true
/// is_palindrome("race a car")                     == false
/// ```
///
/// Target: O(n) time. Use two indexes that move toward each other
/// (see `fundamentals.md`, two pointers).
pub fn is_palindrome(s: &str) -> bool {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_word_basic() {
        assert_eq!(first_word("bench press"), "bench");
    }

    #[test]
    fn first_word_leading_whitespace() {
        assert_eq!(first_word("  deadlift "), "deadlift");
        assert_eq!(first_word("\tpull\nup"), "pull");
    }

    #[test]
    fn first_word_empty() {
        assert_eq!(first_word(""), "");
        assert_eq!(first_word("   "), "");
    }

    #[test]
    fn first_word_is_a_slice_of_input() {
        let s = String::from("dip station");
        assert_eq!(first_word(&s).as_ptr(), s.as_ptr());
    }

    #[test]
    fn vowels_mixed_case() {
        assert_eq!(count_vowels("Overhead Press"), 5);
        assert_eq!(count_vowels("AEIOU aeiou"), 10);
    }

    #[test]
    fn vowels_none() {
        assert_eq!(count_vowels("rhythm"), 0);
        assert_eq!(count_vowels(""), 0);
    }

    #[test]
    fn vowels_ignores_non_ascii() {
        assert_eq!(count_vowels("éa"), 1);
    }

    #[test]
    fn capitalize_basic() {
        assert_eq!(capitalize_words("romanian  DEADLIFT"), "Romanian Deadlift");
    }

    #[test]
    fn capitalize_unicode() {
        assert_eq!(capitalize_words("élan vital"), "Élan Vital");
    }

    #[test]
    fn capitalize_empty_and_spaces() {
        assert_eq!(capitalize_words(""), "");
        assert_eq!(capitalize_words("   "), "");
    }

    #[test]
    fn capitalize_single_letters() {
        assert_eq!(capitalize_words(" a b  c "), "A B C");
    }

    #[test]
    fn truncate_ascii() {
        assert_eq!(truncate_chars("squat", 3), "squ");
        assert_eq!(truncate_chars("squat", 0), "");
    }

    #[test]
    fn truncate_multibyte() {
        assert_eq!(truncate_chars("héllo", 2), "hé");
        assert_eq!(truncate_chars("🏋️lift", 1), "🏋");
    }

    #[test]
    fn truncate_longer_than_input() {
        assert_eq!(truncate_chars("row", 10), "row");
        assert_eq!(truncate_chars("row", 3), "row");
        assert_eq!(truncate_chars("", 5), "");
    }

    #[test]
    fn palindrome_sentence() {
        assert!(is_palindrome("A man, a plan, a canal: Panama"));
    }

    #[test]
    fn palindrome_negative() {
        assert!(!is_palindrome("race a car"));
        assert!(!is_palindrome("ab"));
    }

    #[test]
    fn palindrome_trivial() {
        assert!(is_palindrome(""));
        assert!(is_palindrome("x"));
        assert!(is_palindrome(".,!"));
    }

    #[test]
    fn palindrome_unicode() {
        assert!(is_palindrome("Ésé"));
        assert!(is_palindrome("été"));
    }
}
