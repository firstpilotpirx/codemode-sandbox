//! Turns the function list of `sources` into the component's own catalog.

use sources::{FunctionListResponse, FunctionResponse, UnavailableSourceResponse};

use super::schema_mapper::schema_from;
use crate::core::domain::function_catalog_value_object::{
    FunctionCatalogValueObject, UnavailableSourceValueObject,
};
use crate::core::domain::function_id_value_object::FunctionIdValueObject;
use crate::core::domain::function_value_object::FunctionValueObject;

pub(super) fn catalog_from(list: FunctionListResponse) -> FunctionCatalogValueObject {
    FunctionCatalogValueObject {
        functions: list.functions.into_iter().map(function_from).collect(),
        connected: list.connected,
        unavailable: list.unavailable.into_iter().map(unavailable_from).collect(),
    }
}

fn function_from(function: FunctionResponse) -> FunctionValueObject {
    FunctionValueObject {
        id: id_from(&function.id),
        description: function.description,
        parameters: function.input_schema.as_deref().map(schema_from),
        answer: function.output_schema.as_deref().map(schema_from),
    }
}

fn id_from(id: &str) -> FunctionIdValueObject {
    let (source, function) = id.split_once('.').unwrap_or(("", id));
    FunctionIdValueObject::new(source, function)
}

fn unavailable_from(source: UnavailableSourceResponse) -> UnavailableSourceValueObject {
    UnavailableSourceValueObject {
        name: source.source,
        reason: source.reason,
    }
}

#[cfg(test)]
#[path = "function_catalog_mapper_test.rs"]
mod function_catalog_mapper_test;
