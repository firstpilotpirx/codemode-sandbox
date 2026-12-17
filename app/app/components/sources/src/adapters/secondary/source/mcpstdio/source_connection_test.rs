use rmcp::model::{CustomResult, EmptyResult, ServerResult};
use serde_json::json;

use super::list_of;

#[test]
fn a_list_the_library_does_not_know_is_still_a_list() {
    let page = json!({ "tools": [{ "name": "ping" }] });

    let list = list_of(ServerResult::CustomResult(CustomResult(page.clone())));

    assert_eq!(list, Ok(page));
}

#[test]
fn an_answer_without_a_list_is_refused() {
    let list = list_of(ServerResult::EmptyResult(EmptyResult {}));

    assert_eq!(
        list,
        Err("it did not answer with a list of functions".to_owned())
    );
}
