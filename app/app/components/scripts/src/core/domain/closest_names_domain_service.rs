//! The names a misspelled function may have meant.

use crate::core::domain::function_id_value_object::FunctionIdValueObject;

/// The most names offered for one misspelled name.
pub const MAX_CLOSEST: usize = 3;

/// Compares names by the number of letters to change.
#[derive(Debug)]
pub struct ClosestNamesDomainService;

impl ClosestNamesDomainService {
    /// The closest names, best first, at most [`MAX_CLOSEST`]; none when nothing is close.
    #[must_use]
    pub fn closest<'a>(
        known: impl IntoIterator<Item = &'a FunctionIdValueObject>,
        wanted: &str,
    ) -> Vec<FunctionIdValueObject> {
        let wanted = wanted.to_lowercase();
        let mut ranked: Vec<_> = known
            .into_iter()
            .filter_map(|id| ranked_by_distance(id, &wanted))
            .collect();
        ranked.sort();
        ranked
            .into_iter()
            .take(MAX_CLOSEST)
            .map(|(_, id)| id.clone())
            .collect()
    }
}

fn ranked_by_distance<'a>(
    id: &'a FunctionIdValueObject,
    wanted: &str,
) -> Option<(usize, &'a FunctionIdValueObject)> {
    distance_to(id, wanted).map(|distance| (distance, id))
}

/// The letters to change, with or without the source; `None` when that is more than half of them.
fn distance_to(id: &FunctionIdValueObject, wanted: &str) -> Option<usize> {
    [id.as_str(), id.function()]
        .into_iter()
        .filter_map(|name| {
            let distance = edit_distance(&name.to_lowercase(), wanted);
            (distance * 2 <= name.chars().count()).then_some(distance)
        })
        .min()
}

/// The fewest letters to add, drop or replace that turn one text into the other.
fn edit_distance(from: &str, to: &str) -> usize {
    let mut row: Vec<usize> = (0..=to.chars().count()).collect();
    for (line, from_letter) in from.chars().enumerate() {
        let mut diagonal = line;
        let mut left = line + 1;
        row[0] = left;
        for (cell, to_letter) in row.iter_mut().skip(1).zip(to.chars()) {
            let replaced = diagonal + usize::from(from_letter != to_letter);
            diagonal = *cell;
            left = replaced.min(diagonal + 1).min(left + 1);
            *cell = left;
        }
    }
    row.last().copied().unwrap_or_default()
}

#[cfg(test)]
#[path = "closest_names_domain_service_test.rs"]
mod closest_names_domain_service_test;
