use std::collections::BTreeSet;

use super::{
    function_id_value_object::FunctionIdValueObject, function_value_object::FunctionValueObject,
    source_name_value_object::SourceNameValueObject, tool_value_object::ToolValueObject,
};

const SECOND: usize = 2;

/// The functions of one source, each under its own id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FunctionCatalogValueObject(Vec<FunctionValueObject>);

impl FunctionCatalogValueObject {
    /// Gives every tool an id, in the order the source lists them. An id that is taken gets the
    /// next free number, from `_2` on.
    pub(crate) fn of_tools(source: &SourceNameValueObject, tools: Vec<ToolValueObject>) -> Self {
        let mut taken = BTreeSet::new();
        let mut functions = Vec::with_capacity(tools.len());
        for tool in tools {
            let plain = FunctionIdValueObject::of_tool(source, &tool.name);
            let mut id = plain.clone();
            let mut number = SECOND;
            while !taken.insert(id.clone()) {
                id = plain.numbered(number);
                number += 1;
            }
            functions.push(FunctionValueObject { id, tool });
        }
        Self(functions)
    }

    pub(crate) fn find(&self, id: &FunctionIdValueObject) -> Option<&FunctionValueObject> {
        self.0.iter().find(|function| &function.id == id)
    }

    pub(crate) fn functions(&self) -> &[FunctionValueObject] {
        &self.0
    }
}

#[cfg(test)]
#[path = "function_catalog_value_object_test.rs"]
mod function_catalog_value_object_test;
