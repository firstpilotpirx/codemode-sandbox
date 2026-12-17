//! What the unit tests of several layers share: short builders of domain values and one fake host.

pub(crate) mod fake_host_test;

use crate::core::domain::error_tail_value_object::ErrorTailValueObject;
use crate::core::domain::function_catalog_value_object::{
    FunctionCatalogValueObject, UnavailableSourceValueObject,
};
use crate::core::domain::function_id_value_object::FunctionIdValueObject;
use crate::core::domain::function_value_object::FunctionValueObject;
use crate::core::domain::printed_output_value_object::PrintedOutputValueObject;
use crate::core::domain::schema_value_object::SchemaValueObject;
use crate::core::domain::script_result_value_object::{ScriptEndingEnum, ScriptResultValueObject};

const RESULT_BYTES: usize = 64;

pub(crate) fn ended_with(ending: ScriptEndingEnum) -> ScriptResultValueObject {
    let mut printed = PrintedOutputValueObject::new(RESULT_BYTES);
    printed.push(b"17\n");
    ScriptResultValueObject {
        ending,
        printed,
        error_tail: ErrorTailValueObject::default(),
    }
}

pub(crate) fn function(name: &str, description: &str) -> FunctionValueObject {
    FunctionValueObject {
        id: FunctionIdValueObject::new("github", name),
        description: description.to_owned(),
        parameters: None,
        answer: None,
    }
}

pub(crate) fn two_sources() -> FunctionCatalogValueObject {
    FunctionCatalogValueObject {
        functions: vec![
            function("list_issues", "List issues"),
            function("search_issues", "Search issues"),
            FunctionValueObject {
                id: FunctionIdValueObject::new("tracker", "search_issues"),
                ..function("", "Search issues")
            },
        ],
        connected: vec!["github".to_owned(), "tracker".to_owned()],
        unavailable: vec![UnavailableSourceValueObject {
            name: "jira".to_owned(),
            reason: "command not found: jira-mcp".to_owned(),
        }],
    }
}

pub(crate) fn text(value: &str) -> SchemaValueObject {
    SchemaValueObject::Text(value.to_owned())
}

pub(crate) fn list(items: Vec<SchemaValueObject>) -> SchemaValueObject {
    SchemaValueObject::List(items)
}

pub(crate) fn object(members: Vec<(&str, SchemaValueObject)>) -> SchemaValueObject {
    SchemaValueObject::Object(
        members
            .into_iter()
            .map(|(name, value)| (name.to_owned(), value))
            .collect(),
    )
}

pub(crate) fn of_type(name: &str) -> SchemaValueObject {
    object(vec![("type", text(name))])
}
