//! Finding functions by words.

use std::cmp::Reverse;

use crate::core::domain::function_id_value_object::FunctionIdValueObject;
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
            .filter_map(|function| scored(function, &wanted))
            .collect();
        ranked.sort_by_key(best_first);
        ranked
            .into_iter()
            .take(MAX_MATCHES)
            .map(|(_, function)| function)
            .collect()
    }
}

/// The function with its score, when any word fits.
fn scored<'a>(
    function: &'a FunctionValueObject,
    wanted: &[String],
) -> Option<(u32, &'a FunctionValueObject)> {
    let score = score(function, wanted);
    (score > 0).then_some((score, function))
}

/// The order of the answer: the highest score, then the alphabet.
const fn best_first<'a>(
    &(score, function): &(u32, &'a FunctionValueObject),
) -> (Reverse<u32>, &'a FunctionIdValueObject) {
    (Reverse(score), &function.id)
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

/// How close the closest of the words is.
fn closeness(wanted: &str, words: &[String]) -> u32 {
    words
        .iter()
        .map(|word| closeness_of(wanted, word))
        .max()
        .unwrap_or_default()
}

/// 2 for the word itself, 1 for a word that begins the same (`issue`, `issues`), else 0.
fn closeness_of(wanted: &str, word: &str) -> u32 {
    if wanted == word {
        2
    } else {
        u32::from(begin_the_same(wanted, word))
    }
}

fn begin_the_same(one: &str, other: &str) -> bool {
    let shorter = one.chars().count().min(other.chars().count());
    shorter >= SHORTEST_BEGINNING && (one.starts_with(other) || other.starts_with(one))
}

/// The words in lower case, split at every mark and where a capital begins a word.
fn words(text: &str) -> Vec<String> {
    let characters: Vec<char> = text.chars().collect();
    let spaced: String = (0..characters.len())
        .map(|index| spaced_letter(&characters, index))
        .collect();
    spaced.split_whitespace().map(str::to_owned).collect()
}

/// One character in lower case: a mark becomes a space, the first letter of a word gets one.
fn spaced_letter(characters: &[char], index: usize) -> String {
    let character = characters[index];
    if !character.is_alphanumeric() {
        return " ".to_owned();
    }
    let space = if begins_word(characters, index) {
        " "
    } else {
        ""
    };
    format!("{space}{}", character.to_lowercase())
}

/// Whether the character is a capital beside a small letter.
fn begins_word(characters: &[char], index: usize) -> bool {
    let after = characters.len().min(index + 2);
    let around = &characters[index.saturating_sub(1)..after];
    characters[index].is_uppercase() && around.iter().any(|beside| beside.is_lowercase())
}

#[cfg(test)]
#[path = "function_search_domain_service_test.rs"]
mod function_search_domain_service_test;
