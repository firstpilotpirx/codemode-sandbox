use crate::core::domain::{
    function_value_object::FunctionValueObject, json_text_value_object::JsonTextValueObject,
    source_functions_value_object::SourceFunctionsValueObject,
    source_name_value_object::SourceNameValueObject,
};

/// What all sources of the settings offer now.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FunctionListResponse {
    /// The functions of every connected source, in the order of the sources.
    pub functions: Vec<FunctionResponse>,
    /// The names of the connected sources.
    pub connected: Vec<String>,
    /// The sources that offer nothing now.
    pub unavailable: Vec<UnavailableSourceResponse>,
}

/// One function a script can call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionResponse {
    /// The name of its source.
    pub source: String,
    /// What a script writes after `sdk.`.
    pub id: String,
    /// The source's own text; empty when it gives none.
    pub description: String,
    /// The JSON Schema of the parameters, as JSON text.
    pub input_schema: Option<String>,
    /// The JSON Schema of the answer, as JSON text.
    pub output_schema: Option<String>,
}

/// A source that cannot be used now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnavailableSourceResponse {
    /// The name of the source.
    pub source: String,
    /// Why, in a few words.
    pub reason: String,
}

impl FunctionListResponse {
    pub(crate) fn from_sources(sources: Vec<SourceFunctionsValueObject>) -> Self {
        let mut list = Self::default();
        for SourceFunctionsValueObject { source, functions } in sources {
            match functions {
                Ok(functions) => {
                    let functions = functions
                        .into_iter()
                        .map(|function| FunctionResponse::of_source(&source, function));
                    list.functions.extend(functions);
                    list.connected.push(source.to_string());
                }
                Err(reason) => list.unavailable.push(UnavailableSourceResponse {
                    source: source.to_string(),
                    reason: reason.to_string(),
                }),
            }
        }
        list
    }
}

impl FunctionResponse {
    fn of_source(source: &SourceNameValueObject, function: FunctionValueObject) -> Self {
        Self {
            source: source.to_string(),
            id: function.id.to_string(),
            description: function.tool.description,
            input_schema: function
                .tool
                .input_schema
                .map(JsonTextValueObject::into_text),
            output_schema: function
                .tool
                .output_schema
                .map(JsonTextValueObject::into_text),
        }
    }
}

#[cfg(test)]
#[path = "function_list_response_test.rs"]
mod function_list_response_test;
