//! Finding functions by words.

use crate::core::domain::function_value_object::FunctionValueObject;

/// The most functions one search answers with.
pub const MAX_MATCHES: usize = 20;

/// How much more a word in the name counts than one in the description.
const NAME_WEIGHT: u32 = 3;

/// The fewest letters by which two words may begin the same.
const SHORTEST_BEGINNING: usize = 3;

/// Compares the words of a query with the names and descriptions of functions.
#[derive(Debug)]
pub struct FunctionSearchDomainService;

impl FunctionSearchDomainService {
    /// The matching functions, best first, at most [`MAX_MATCHES`].
    #[must_use]
    pub fn search<'a>(
        functions: impl IntoIterator<Item = &'a FunctionValueObject>,
        query: &str,
    ) -> Vec<&'a FunctionValueObject> {
        let wanted = words(query);
        let mut ranked: Vec<_> = functions
            .into_iter()
            .map(|function| (score(function, &wanted), function))
            .filter(|(score, _)| *score > 0)
            .collect();
        ranked.sort_by(|(score, function), (other_score, other)| {
            other_score
                .cmp(score)
                .then_with(|| function.id.cmp(&other.id))
        });
        ranked
            .into_iter()
            .take(MAX_MATCHES)
            .map(|(_, function)| function)
            .collect()
    }
}

/// How well the function fits: each wanted word counts once, at its best place.
fn score(function: &FunctionValueObject, wanted: &[String]) -> u32 {
    let name = words(function.id.function());
    let source = words(function.id.source());
    let description = words(&function.description);
    wanted
        .iter()
        .map(|word| {
            let around = closeness(word, &source).max(closeness(word, &description));
            (closeness(word, &name) * NAME_WEIGHT).max(around)
        })
        .sum()
}

/// 2 for the word itself, 1 for a word that begins the same (`issue`, `issues`), else 0.
fn closeness(wanted: &str, words: &[String]) -> u32 {
    if words.iter().any(|word| word == wanted) {
        return 2;
    }
    let begins_the_same = |word: &String| {
        wanted.chars().count().min(word.chars().count()) >= SHORTEST_BEGINNING
            && (word.starts_with(wanted) || wanted.starts_with(word.as_str()))
    };
    u32::from(words.iter().any(begins_the_same))
}

/// The words in lower case, split at every mark and where a capital begins a word.
fn words(text: &str) -> Vec<String> {
    let characters: Vec<char> = text.chars().collect();
    let mut words = vec![String::new()];
    for (index, &character) in characters.iter().enumerate() {
        let previous = index.checked_sub(1).map(|before| characters[before]);
        let next = characters.get(index + 1);
        let begins_word = character.is_uppercase()
            && (previous.is_some_and(char::is_lowercase) || next.is_some_and(|c| c.is_lowercase()));
        if begins_word || !character.is_alphanumeric() {
            words.push(String::new());
        }
        if character.is_alphanumeric()
            && let Some(word) = words.last_mut()
        {
            word.extend(character.to_lowercase());
        }
    }
    words.retain(|word| !word.is_empty());
    words
}

#[cfg(test)]
#[path = "function_search_domain_service_test.rs"]
mod function_search_domain_service_test;
