//! The name a script calls a function by.

use crate::core::domain::schema_value_object::quoted;

const PYTHON_KEYWORDS: [&str; 35] = [
    "False", "None", "True", "and", "as", "assert", "async", "await", "break", "class", "continue",
    "def", "del", "elif", "else", "except", "finally", "for", "from", "global", "if", "import",
    "in", "is", "lambda", "nonlocal", "not", "or", "pass", "raise", "return", "try", "while",
    "with", "yield",
];

/// `source.function`, such as `github.search_issues`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct FunctionIdValueObject(String);

impl FunctionIdValueObject {
    #[must_use]
    pub fn new(source: &str, function: &str) -> Self {
        Self(format!("{source}.{function}"))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    #[must_use]
    pub fn source(&self) -> &str {
        self.parts().0
    }

    #[must_use]
    pub fn function(&self) -> &str {
        self.parts().1
    }

    fn parts(&self) -> (&str, &str) {
        self.0.split_once('.').unwrap_or(("", &self.0))
    }

    /// How a Python script reaches the function.
    #[must_use]
    pub fn python_path(&self) -> String {
        [self.source(), self.function()]
            .into_iter()
            .fold("sdk".to_owned(), |path, name| {
                if is_python_name(name) {
                    format!("{path}.{name}")
                } else {
                    format!("getattr({path}, {})", quoted(name))
                }
            })
    }
}

/// Whether Python accepts the text as a name.
pub(crate) fn is_python_name(text: &str) -> bool {
    has_name_letters(text) && !PYTHON_KEYWORDS.contains(&text)
}

fn has_name_letters(text: &str) -> bool {
    let begins_well = text.chars().next().is_some_and(may_begin_name);
    begins_well && text.chars().all(may_stand_in_name)
}

const fn may_begin_name(character: char) -> bool {
    character.is_ascii_alphabetic() || character == '_'
}

const fn may_stand_in_name(character: char) -> bool {
    character.is_ascii_alphanumeric() || character == '_'
}

#[cfg(test)]
#[path = "function_id_value_object_test.rs"]
mod function_id_value_object_test;
