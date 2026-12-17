//! Finding functions by words.

use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use crate::core::application::functions_service::FunctionsService;
use crate::core::application::port_errors::SettingsError;
use crate::core::domain::function_catalog_value_object::UnavailableSourceValueObject;
use crate::core::domain::function_search_domain_service::FunctionSearchDomainService;
use crate::core::domain::function_value_object::FunctionValueObject;

/// The words, and the one source to search when the agent names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchFunctionsQuery {
    pub words: String,
    pub source: Option<String>,
}

/// What a search found, and where it looked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionMatchesValueObject {
    /// The best match first.
    pub functions: Vec<FunctionValueObject>,
    pub connected: Vec<String>,
    pub unavailable: Vec<UnavailableSourceValueObject>,
    /// The settings name no source at all.
    pub has_no_sources: bool,
}

/// Searches the functions of all sources.
pub struct SearchFunctionsUseCase {
    functions: Arc<dyn FunctionsService>,
}

impl SearchFunctionsUseCase {
    #[must_use]
    pub const fn new(functions: Arc<dyn FunctionsService>) -> Self {
        Self { functions }
    }

    /// Searches once, with the settings of this moment.
    ///
    /// # Errors
    /// The settings cannot be used.
    pub async fn execute(
        &self,
        query: SearchFunctionsQuery,
    ) -> Result<FunctionMatchesValueObject, SettingsError> {
        let catalog = self.functions.list().await?;
        let source = query.source.as_deref();
        let searched = catalog
            .functions
            .iter()
            .filter(|function| is_from(function, source));
        let functions = FunctionSearchDomainService::search(searched, &query.words)
            .into_iter()
            .cloned()
            .collect();
        Ok(FunctionMatchesValueObject {
            functions,
            has_no_sources: catalog.has_no_sources(),
            connected: catalog.connected,
            unavailable: catalog.unavailable,
        })
    }
}

/// Whether the function belongs to the named source, or no source is named.
fn is_from(function: &FunctionValueObject, source: Option<&str>) -> bool {
    source.is_none_or(|source| function.id.source() == source)
}

impl Debug for SearchFunctionsUseCase {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SearchFunctionsUseCase")
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
#[path = "search_functions_use_case_test.rs"]
mod search_functions_use_case_test;
