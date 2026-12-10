/// Who is signed in, as the account menu shows them: a name, and a line beneath it such as
/// their email.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Account {
    pub(crate) name: String,
    pub(crate) detail: Option<String>,
}

impl Account {
    /// An account shown as `name`.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            detail: None,
        }
    }

    /// Adds a line beneath the name, such as an email address.
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// Up to two letters for the avatar: the first letters of the first and last words of the
    /// name, or the first letter alone for a one-word name.
    pub(crate) fn initials(&self) -> String {
        let words: Vec<&str> = self
            .name
            .split(|c: char| c.is_whitespace() || matches!(c, '.' | '_' | '-' | '@'))
            .filter(|word| !word.is_empty())
            .collect();

        let first = |word: &str| word.chars().next().into_iter().flat_map(char::to_uppercase);

        match words.as_slice() {
            [] => String::new(),
            [only] => first(only).collect(),
            [head, .., tail] => first(head).chain(first(tail)).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn initials(name: &str) -> String {
        Account::new(name).initials()
    }

    #[test]
    fn takes_the_first_and_last_words() {
        assert_eq!(initials("Gus"), "G");
        assert_eq!(initials("Gus Walsh"), "GW");
        assert_eq!(initials("Mary Jane van Dyke"), "MD");
    }

    #[test]
    fn handles_usernames_and_case() {
        assert_eq!(initials("gus.walsh"), "GW");
        assert_eq!(initials("gus@example.com"), "GC");
        assert_eq!(initials("élodie roux"), "ÉR");
    }

    #[test]
    fn is_empty_without_a_name() {
        assert_eq!(initials("   "), "");
    }
}
