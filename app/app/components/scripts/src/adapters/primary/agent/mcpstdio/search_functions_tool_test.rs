use std::sync::Arc;

use serde_json::json;

use super::super::mod_test::{arguments, texts};
use super::{AgentTool, SearchFunctionsTool, SearchFunctionsUseCase, ToolRefusal};
use crate::core::application::mod_test::FakeHost;
use crate::core::application::port_errors::SettingsError;
use crate::core::mod_test::two_sources;

fn tool(host: FakeHost) -> SearchFunctionsTool {
    SearchFunctionsTool {
        use_case: SearchFunctionsUseCase::new(Arc::new(host)),
        settings_path: "settings.toml".to_owned(),
    }
}

#[tokio::test]
async fn searches_only_the_named_source() {
    let host = FakeHost {
        catalog: Ok(two_sources()),
        ..FakeHost::default()
    };

    let request = arguments(json!({ "query": "issues", "source": "tracker" }));
    let answer = tool(host).call(request).await.unwrap();

    let text = texts(&answer)[0];
    assert!(text.starts_with("tracker.search_issues"), "{text}");
    assert!(!text.contains("github"), "{text}");
}

#[tokio::test]
async fn a_mistake_in_the_settings_is_told() {
    let host = FakeHost {
        catalog: Err(SettingsError("line 2: wrong".to_owned())),
        ..FakeHost::default()
    };

    let refusal = tool(host).call(arguments(json!({ "query": "x" }))).await;

    assert_eq!(refusal, Err(ToolRefusal("line 2: wrong".to_owned())));
}
