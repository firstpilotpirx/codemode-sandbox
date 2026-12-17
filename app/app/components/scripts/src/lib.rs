//! The scripts: the agent's entry, running a script in its own microVM, preparing the runtime.
// WHY: the futures of microsandbox nest deeper than the usual 128; a release build fails without this.
#![recursion_limit = "256"]

mod adapters;
mod core;
mod scripts_config;

pub use crate::adapters::primary::agent::mcpstdio::agent_server::{AgentServer, AgentServerError};
pub use crate::adapters::primary::preparation::cli::setup_command::SetupCommand;
pub use crate::adapters::primary::preparation::cli::setup_screen::SetupScreen;
pub use crate::adapters::primary::preparation::cli::terminal_style::TerminalStyle;
pub use crate::adapters::secondary::channel::vsock::vsock_channel_service::VsockChannelService;
pub use crate::adapters::secondary::clock::system::system_clock_service::SystemClockService;
pub use crate::adapters::secondary::functions::gateway::functions_gateway_client::FunctionsGatewayClient;
pub use crate::adapters::secondary::runtime::home_folder::{HomeFolder, HomeFolderTooLongError};
pub use crate::adapters::secondary::runtime::http::http_runtime_client::HttpRuntimeClient;
pub use crate::adapters::secondary::runtime::http::runtime_pins_record::RuntimePinsRecord;
pub use crate::adapters::secondary::sandbox::microsandbox::microsandbox_sandbox_service::MicrosandboxSandboxService;
pub use crate::core::application::call_handler_service::CallHandlerService;
pub use crate::core::application::channel_service::ChannelService;
pub use crate::core::application::clean_up_sandboxes_use_case::CleanUpSandboxesUseCase;
pub use crate::core::application::clock_service::ClockService;
pub use crate::core::application::describe_functions_use_case::{
    DescribeFunctionsError, DescribeFunctionsQuery, DescribeFunctionsUseCase,
    DescribedFunctionsValueObject, MAX_DESCRIBED, UnknownFunctionValueObject,
};
pub use crate::core::application::functions_service::FunctionsService;
pub use crate::core::application::port_errors::{
    ChannelError, RuntimeFilesError, SandboxError, SettingsError,
};
pub use crate::core::application::preparation_progress_service::PreparationProgressService;
pub use crate::core::application::prepare_runtime_use_case::{
    PreparationOutcomeEnum, PrepareRuntimeError, PrepareRuntimeUseCase,
};
pub use crate::core::application::run_script_use_case::{
    RunScriptCommand, RunScriptError, RunScriptUseCase,
};
pub use crate::core::application::runtime_service::RuntimeService;
pub use crate::core::application::sandbox_service::SandboxService;
pub use crate::core::application::script_value_object::ScriptValueObject;
pub use crate::core::application::search_functions_use_case::{
    FunctionMatchesValueObject, SearchFunctionsQuery, SearchFunctionsUseCase,
};
pub use crate::core::domain::closest_names_domain_service::{
    ClosestNamesDomainService, MAX_CLOSEST,
};
pub use crate::core::domain::error_tail_value_object::{ERROR_TAIL_BYTES, ErrorTailValueObject};
pub use crate::core::domain::function_call_value_object::{
    CallError, CallErrorKindEnum, FunctionCallValueObject,
};
pub use crate::core::domain::function_catalog_value_object::{
    FunctionCatalogValueObject, UnavailableSourceValueObject,
};
pub use crate::core::domain::function_description_value_object::{
    FunctionDescriptionValueObject, ParameterDescriptionValueObject,
};
pub use crate::core::domain::function_id_value_object::FunctionIdValueObject;
pub use crate::core::domain::function_search_domain_service::{
    FunctionSearchDomainService, MAX_MATCHES,
};
pub use crate::core::domain::function_value_object::FunctionValueObject;
pub use crate::core::domain::limits_value_object::{LimitsValueObject, TimeLimitTooLongError};
pub use crate::core::domain::preparation_step_enum::{
    PreparationStepEnum, RuntimeVersionsValueObject,
};
pub use crate::core::domain::printed_output_value_object::PrintedOutputValueObject;
pub use crate::core::domain::python_type_value_object::PythonTypeValueObject;
pub use crate::core::domain::sandbox_value_object::{SandboxSpecValueObject, SandboxValueObject};
pub use crate::core::domain::schema_value_object::SchemaValueObject;
pub use crate::core::domain::script_result_value_object::{
    ScriptEndingEnum, ScriptResultValueObject,
};
pub use crate::scripts_config::{ScriptsConfig, ScriptsConfigError};

#[cfg(test)]
#[path = "lib_test.rs"]
mod lib_test;
