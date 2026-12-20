//! Module 6: lifetimes. Elision, explicit annotations, and structs that
//! hold references.
//!
//! Lesson: `08-lifetimes.md`.
//!
//! The signatures are given. Before you write each body, say out loud
//! which input each output borrows from. That is what the lifetimes
//! encode.
#![allow(unused_variables, dead_code)]

/// Exercise 6.1: elision.
///
/// Difficulty: ★☆☆
///
/// Split a `key = value` line at the first `=`. Trim both sides. Return
/// `None` if there is no `=` or the key is empty. The value may be empty.
///
/// ```text
/// split_key_value("  rest = 90s ") == Some(("rest", "90s"))
/// split_key_value("a=b=c")         == Some(("a", "b=c"))
/// split_key_value("no equals")     == None
/// split_key_value(" = 5")          == None
/// ```
///
/// No lifetime is written. Elision rule 2 applies: one input reference,
/// so both output references borrow from `line`. No allocation.
pub fn split_key_value(line: &str) -> Option<(&str, &str)> {
    todo!()
}

/// Exercise 6.2: an explicit lifetime that is *not* the slice's.
///
/// Difficulty: ★★☆
///
/// Return the longest common prefix of all words, as a sub-slice of the
/// first word. Return `""` for an empty list. Compare bytes; assume ASCII.
///
/// ```text
/// longest_common_prefix(&["squat", "squeeze", "square"]) == "squ"
/// longest_common_prefix(&["row"])                        == "row"
/// longest_common_prefix(&["a", "b"])                     == ""
/// ```
///
/// Note the signature. The result borrows from the *strings* (`'a`), not
/// from the slice that holds them. So the result may outlive the `Vec` or
/// array you passed in. A test checks this.
pub fn longest_common_prefix<'a>(words: &[&'a str]) -> &'a str {
    todo!()
}

/// A tokenizer for a tiny command language. It borrows its input.
///
/// Tokens are runs of non-whitespace characters, except that `(`, `)`,
/// and `,` are always tokens on their own.
///
/// ```text
/// "log(squat, 100kg)" -> "log", "(", "squat", ",", "100kg", ")"
/// ```
#[derive(Debug, Clone)]
pub struct Tokenizer<'a> {
    input: &'a str,
    pos: usize,
}

impl<'a> Tokenizer<'a> {
    /// Exercise 6.3 (part 1): constructor.
    ///
    /// Difficulty: ★★★
    pub fn new(input: &'a str) -> Self {
        todo!()
    }
}

/// Exercise 6.3 (part 2): an iterator of borrowed slices.
///
/// `Item = &'a str`: each token borrows from the *input*, not from the
/// tokenizer. So tokens stay valid after the tokenizer is dropped.
/// Writing `Item = &str` would not compile here. Try it and read the
/// error.
///
/// Track your position as a byte offset. Use `char_indices` or byte
/// checks for ASCII delimiters. No allocation.
impl<'a> Iterator for Tokenizer<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        todo!()
    }
}

/// A read-only view over `key = value` config text. It owns a `Vec`, but
/// every string in it borrows from the source text.
#[derive(Debug)]
pub struct ConfigView<'a> {
    entries: Vec<(&'a str, &'a str)>,
}

impl<'a> ConfigView<'a> {
    /// Exercise 6.4 (part 1): build the view.
    ///
    /// Difficulty: ★★☆
    ///
    /// Use `split_key_value` on every line. Skip lines where it returns
    /// `None`. If a key repeats, keep both entries; `get` returns the
    /// last one.
    pub fn parse(source: &'a str) -> Self {
        todo!()
    }

    /// Exercise 6.4 (part 2): look up a key.
    ///
    /// Note the return type: `&'a str`, not `&str`. With plain `&str`,
    /// elision would tie the result to `&self` (rule 3), and the value
    /// could not outlive the view. A test checks that it can.
    pub fn get(&self, key: &str) -> Option<&'a str> {
        todo!()
    }

    /// Exercise 6.4 (part 3): all keys, in source order, without
    /// duplicates removed.
    pub fn keys(&self) -> impl Iterator<Item = &'a str> {
        // Replace this whole body.
        std::iter::from_fn(|| todo!())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex6_1_split_key_value() {
        assert_eq!(split_key_value("  rest = 90s "), Some(("rest", "90s")));
        assert_eq!(split_key_value("a=b=c"), Some(("a", "b=c")));
        assert_eq!(split_key_value("note ="), Some(("note", "")));
        assert_eq!(split_key_value("no equals"), None);
        assert_eq!(split_key_value(" = 5"), None);
    }

    #[test]
    fn ex6_1_returns_sub_slices_of_input() {
        let line = String::from("k=v");
        let (k, _) = split_key_value(&line).unwrap();
        assert!(line.as_ptr() == k.as_ptr(), "must borrow, not copy");
    }

    #[test]
    fn ex6_2_common_prefix() {
        assert_eq!(
            longest_common_prefix(&["squat", "squeeze", "square"]),
            "squ"
        );
        assert_eq!(longest_common_prefix(&["row"]), "row");
        assert_eq!(longest_common_prefix(&["a", "b"]), "");
        assert_eq!(longest_common_prefix(&["press", "pre", "prefix"]), "pre");
        assert_eq!(longest_common_prefix(&[]), "");
    }

    #[test]
    fn ex6_2_result_outlives_the_slice() {
        let text = String::from("deadlift deadbug");
        let prefix;
        {
            let words: Vec<&str> = text.split(' ').collect();
            prefix = longest_common_prefix(&words);
            // `words` is dropped here.
        }
        assert_eq!(prefix, "dead");
    }

    #[test]
    fn ex6_3_tokenize() {
        let tokens: Vec<&str> = Tokenizer::new("log(squat, 100kg)").collect();
        assert_eq!(tokens, vec!["log", "(", "squat", ",", "100kg", ")"]);
    }

    #[test]
    fn ex6_3_whitespace_and_empty() {
        assert_eq!(Tokenizer::new("").count(), 0);
        assert_eq!(Tokenizer::new("   \n\t ").count(), 0);
        let tokens: Vec<&str> = Tokenizer::new("  a  bb\n(c)").collect();
        assert_eq!(tokens, vec!["a", "bb", "(", "c", ")"]);
    }

    #[test]
    fn ex6_3_unicode_words() {
        let tokens: Vec<&str> = Tokenizer::new("übung(größe)").collect();
        assert_eq!(tokens, vec!["übung", "(", "größe", ")"]);
    }

    #[test]
    fn ex6_3_tokens_outlive_tokenizer() {
        let input = String::from("a, b");
        let first = {
            let mut t = Tokenizer::new(&input);
            t.next().unwrap()
            // `t` is dropped here.
        };
        assert_eq!(first, "a");
    }

    #[test]
    fn ex6_4_config_view() {
        let text = "sets = 5\nreps=3\n\n# comment without equals\nsets = 4";
        let view = ConfigView::parse(text);
        assert_eq!(view.get("reps"), Some("3"));
        assert_eq!(view.get("sets"), Some("4"));
        assert_eq!(view.get("rest"), None);
        assert_eq!(
            view.keys().collect::<Vec<_>>(),
            vec!["sets", "reps", "sets"]
        );
    }

    #[test]
    fn ex6_4_values_outlive_view() {
        let text = String::from("load = 100kg");
        let load = {
            let view = ConfigView::parse(&text);
            view.get("load").unwrap()
            // `view` is dropped here.
        };
        assert_eq!(load, "100kg");
    }
}
