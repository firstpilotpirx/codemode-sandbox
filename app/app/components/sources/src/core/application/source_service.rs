use async_trait::async_trait;

use crate::core::domain::{
    function_call_error::FunctionCallError, function_call_value_object::FunctionCallValueObject,
    json_text_value_object::JsonTextValueObject,
    source_functions_value_object::SourceFunctionsValueObject,
    source_settings_value_object::SourceSettingsValueObject,
};

/// The connected sources. A source starts at the first need and again after it died.
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub(crate) trait SourceService: Send + Sync {
    /// Ends every source that is not in `sources` with the same entry.
    async fn keep_only(&self, sources: &[SourceSettingsValueObject]);

    /// Asks every source for its functions, all at once.
    async fn functions(
        &self,
        sources: &[SourceSettingsValueObject],
    ) -> Vec<SourceFunctionsValueObject>;

    /// Passes one call to its source.
    async fn call(
        &self,
        source: &SourceSettingsValueObject,
        call: FunctionCallValueObject,
    ) -> Result<JsonTextValueObject, FunctionCallError>;

    /// Ends every source and starts none again.
    async fn close(&self);
}
