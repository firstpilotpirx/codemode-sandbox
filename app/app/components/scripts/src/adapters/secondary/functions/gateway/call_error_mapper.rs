//! Turns the errors of `sources` into those of a script's call.

use sources::{FunctionCallError, FunctionCallErrorKindEnum as SourceKind};

use crate::core::domain::function_call_value_object::{CallError, CallErrorKindEnum};

const KINDS: [(SourceKind, CallErrorKindEnum); 6] = [
    (SourceKind::Settings, CallErrorKindEnum::Settings),
    (
        SourceKind::UnknownFunction,
        CallErrorKindEnum::UnknownFunction,
    ),
    (SourceKind::InvalidArguments, CallErrorKindEnum::BadRequest),
    (
        SourceKind::SourceUnavailable,
        CallErrorKindEnum::SourceUnavailable,
    ),
    (SourceKind::SourceTimeout, CallErrorKindEnum::NoAnswer),
    (SourceKind::SourceError, CallErrorKindEnum::Refused),
];

pub(super) fn call_error_from(error: FunctionCallError) -> CallError {
    CallError {
        kind: kind_from(error.kind),
        function: error.function,
        message: error.message,
    }
}

fn kind_from(kind: SourceKind) -> CallErrorKindEnum {
    KINDS
        .iter()
        .find(|(source_kind, _)| *source_kind == kind)
        .map_or(CallErrorKindEnum::Refused, |(_, own_kind)| *own_kind)
}

#[cfg(test)]
#[path = "call_error_mapper_test.rs"]
mod call_error_mapper_test;
