//! The tool list an agent pays for on every request (#64): fewer, sharper
//! tools. Size counts what a model is sent: names, descriptions, input
//! schemas and the server instructions.

use onto_testkit::fixture::ods_available;
use onto_testkit::{Fixture, Session};
use serde_json::json;

/// 9,040 characters before #64 (eight tools); 8,417 after it.
const MAX_TOOL_CHARS: usize = 8_500;

#[tokio::test]
async fn the_tool_list_is_short() {
    let fixture = Fixture::new("shop").unwrap();
    let session = Session::start(&fixture).await.unwrap();
    let tools = session.tools().await.unwrap();
    let mut names: Vec<String> = tools.iter().map(|t| t.name.to_string()).collect();
    names.sort();
    // ontology_path stays one release as a deprecated alias of ontology_context's paths.
    assert_eq!(names, ["ontology_context", "ontology_entity", "ontology_overview", "ontology_path", "ontology_propose", "ontology_search", "ontology_status"]);
    let seen = |t: &rmcp::model::Tool| t.name.len() + t.description.as_deref().map_or(0, str::len) + serde_json::to_string(&t.input_schema).unwrap().len();
    let size: usize = tools.iter().map(seen).sum::<usize>() + session.instructions().unwrap_or_default().len();
    assert!(size <= MAX_TOOL_CHARS, "the tool list grew to {size} characters");
    session.close().await.unwrap();
}

/// What `response_format: concise` saves on a real project's answers.
#[tokio::test]
async fn concise_answers_are_shorter_on_the_pilot() {
    if !ods_available() {
        return;
    }
    let fixture = Fixture::new("saas").unwrap();
    let mut session = Session::start(&fixture).await.unwrap();
    let mut sizes = [0usize; 2];
    for (i, format) in ["detailed", "concise"].into_iter().enumerate() {
        for ids in [vec!["model.acme.rpt_board_metrics", "model.acme.dim_accounts"], vec!["concept:mrr"], vec!["model.acme.fct_subscriptions"]] {
            let (ok, context) =
                session.call("ontology_context", json!({ "ids": ids, "depth": 2, "max_chars": 20000, "response_format": format })).await.unwrap();
            assert!(ok, "{context}");
            sizes[i] += context.to_string().len();
        }
    }
    println!("detailed {} concise {} ({:.0}%)", sizes[0], sizes[1], 100.0 * sizes[1] as f64 / sizes[0] as f64);
    // 10,197 against 8,927 characters when written: about an eighth less.
    assert!(sizes[1] * 100 < sizes[0] * 92, "{sizes:?}");
    session.close().await.unwrap();
}
