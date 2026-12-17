use std::sync::Arc;

use serde_json::json;

use super::super::mod_test::{arguments, texts};
use super::{AgentTool, DescribeFunctionsTool, DescribeFunctionsUseCase, ToolRefusal};
use crate::core::application::mod_test::FakeHost;
use crate::core::mod_test::two_sources;

fn tool() -> DescribeFunctionsTool {
    let host = FakeHost {
        catalog: Ok(two_sources()),
        ..FakeHost::default()
    };
    DescribeFunctionsTool {
        use_case: DescribeFunctionsUseCase::new(Arc::new(host)),
        settings_path: "settings.toml".to_owned(),
    }
}

#[tokio::test]
async fn describes_the_named_function() {
    let request = arguments(json!({ "names": ["github.list_issues"] }));

    let answer = tool().call(request).await.unwrap();

    let text = texts(&answer)[0];
    assert!(text.starts_with("sdk.github.list_issues("), "{text}");
}

#[tokio::test]
async fn no_name_at_all_is_refused() {
    let refusal = tool().call(arguments(json!({ "names": [] }))).await;

    assert_eq!(
        refusal,
        Err(ToolRefusal("name 1 to 20 functions, not 0".to_owned()))
    );
}
