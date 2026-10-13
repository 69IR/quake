use lazy_static::lazy_static;
use regex::Regex;

lazy_static! {
    static ref SPECIAL: Regex = Regex::new("[\\s_-]+").unwrap(); // swap any length of whitespace, underscore, hyphen characters with a single _
    static ref LEADING: Regex = Regex::new("^-+|-+$").unwrap();
}

pub fn slugify(text: &str) -> String {
    let lower = text.trim().to_lowercase();
    let result = SPECIAL.replace_all(lower.as_str(), "-").to_string();
    let mut result = LEADING.replace_all(result.as_str(), "").to_string();

    result = result
        .replace([' ', '?', '#', ':'], "-")
        .replace(',', "")
        .replace("-/-", "")
        .replace('/', "")
        .replace("--", "-");

    // The substitutions above can put a dash next to one SPECIAL already emitted,
    // so collapsing once is not enough - "a ? b" used to leave "a--b" behind.
    while result.contains("--") {
        result = result.replace("--", "-");
    }

    // The same substitutions can expose a dash at either edge, e.g. "#tag".
    LEADING.replace_all(&result, "").to_string()
}

#[cfg(test)]
mod tests {
    use crate::entry::slug::slugify;

    #[test]
    fn chinese_slug() {
        let string = slugify("你無可奈何asd fsadf+");
        assert_eq!("你無可奈何asd-fsadf+", string);
    }

    #[test]
    fn leading_slash() {
        let string = slugify("-love");
        assert_eq!("love", string);
    }

    #[test]
    fn separators_do_not_stack() {
        // Each substitution below the regex can introduce a new dash next to one
        // the regex already produced, so a single collapse pass was not enough:
        // "a ? b" used to come out as "a--b".
        let string = slugify("a ? b");
        assert_eq!("a-b", string);
    }

    #[test]
    fn repeated_separators_collapse() {
        let string = slugify("hello___world---again");
        assert_eq!("hello-world-again", string);
    }

    #[test]
    fn punctuation_edges_are_trimmed() {
        let string = slugify("#tag name:");
        assert_eq!("tag-name", string);
    }
}