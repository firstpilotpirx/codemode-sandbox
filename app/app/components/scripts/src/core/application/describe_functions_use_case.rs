//! Reading the full description of chosen functions.

use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use crate::core::application::functions_service::FunctionsService;
use crate::core::application::port_errors::SettingsError;
use crate::core::domain::closest_names_domain_service::ClosestNamesDomainService;
use crate::core::domain::function_catalog_value_object::UnavailableSourceValueObject;
use crate::core::domain::function_description_value_object::FunctionDescriptionValueObject;
use crate::core::domain::function_id_value_object::FunctionIdValueObject;

/// The most functions described at once.
pub const MAX_DESCRIBED: usize = 20;

/// The names of the functions to describe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DescribeFunctionsQuery {
    pub names: Vec<String>,
}

/// A name no function has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownFunctionValueObject {
    pub name: String,
    pub closest: Vec<FunctionIdValueObject>,
}

/// The descriptions, in the order of the names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DescribedFunctionsValueObject {
    pub found: Vec<FunctionDescriptionValueObject>,
    pub unknown: Vec<UnknownFunctionValueObject>,
    pub unavailable: Vec<UnavailableSourceValueObject>,
    /// The settings name no source at all.
    pub has_no_sources: bool,
}

/// Why nothing was described.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DescribeFunctionsError {
    #[error(transparent)]
    Settings(#[from] SettingsError),
    #[error("name 1 to {MAX_DESCRIBED} functions, not {0}")]
    WrongCount(usize),
}

/// Describes the functions the agent names and no other.
pub struct DescribeFunctionsUseCase {
    functions: Arc<dyn FunctionsService>,
}

impl DescribeFunctionsUseCase {
    #[must_use]
    pub const fn new(functions: Arc<dyn FunctionsService>) -> Self {
        Self { functions }
    }

    /// Describes once, with the settings of this moment.
    ///
    /// # Errors
    /// The settings cannot be used, or the number of names is out of range.
    pub async fn execute(
        &self,
        query: DescribeFunctionsQuery,
    ) -> Result<DescribedFunctionsValueObject, DescribeFunctionsError> {
        if !(1..=MAX_DESCRIBED).contains(&query.names.len()) {
            return Err(DescribeFunctionsError::WrongCount(query.names.len()));
        }
        let catalog = self.functions.list().await?;
        let mut described = DescribedFunctionsValueObject {
            found: Vec::new(),
            unknown: Vec::new(),
            has_no_sources: catalog.has_no_sources(),
            unavailable: catalog.unavailable,
        };
        for name in query.names {
            let mut functions = catalog.functions.iter();
            if let Some(function) = functions.find(|function| function.id.as_str() == name) {
                let description = FunctionDescriptionValueObject::of(function);
                described.found.push(description);
            } else {
                let known = catalog.functions.iter().map(|function| &function.id);
                let closest = ClosestNamesDomainService::closest(known, &name);
                let unknown = UnknownFunctionValueObject { name, closest };
                described.unknown.push(unknown);
            }
        }
        Ok(described)
    }
}

impl Debug for DescribeFunctionsUseCase {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("DescribeFunctionsUseCase")
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
#[path = "describe_functions_use_case_test.rs"]
mod describe_functions_use_case_test;
