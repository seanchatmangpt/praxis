//! v1 walking-skeleton integration test against the real Anthropic API.
//!
//! Exercises the full flow end to end: `load_task` -> `compile_task_prompt` ->
//! real `AnthropicClient::from_env()` model call -> `stage_fixture` +
//! `apply_model_output` -> `run_pipeline_for_task` -> chained receipt append.
//!
//! The test is `#[ignore]`d and runs only on request (`cargo test -- --ignored`)
//! with `ANTHROPIC_API_KEY` set; it returns early when the key is unset.

use std::path::{Path, PathBuf};

use rust_fable_testbed::model_client::{Message, MessageRequest, ModelClient};
use rust_fable_testbed::pipeline::run_pipeline_for_task;
use rust_fable_testbed::prompt::compile_task_prompt;
use rust_fable_testbed::receipt::{append_receipt, chain_receipt, genesis_chain_hash};
use rust_fable_testbed::sandbox::{apply_model_output, stage_fixture};
use rust_fable_testbed::spec::load_task;

/// Path to `tasks/function_bugfix_001.ttl`, resolved from the crate root so the
/// test works regardless of the process's current working directory.
fn task_ttl_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tasks/function_bugfix_001.ttl")
}

/// Same flow against a real `AnthropicClient::from_env()`, for manual
/// verification. Skips (does not panic) when `ANTHROPIC_API_KEY` is unset, so it
/// is safe to leave enabled in environments without the key — it just never runs
/// unless explicitly requested via `--ignored`.
#[test]
#[ignore = "hits the real Anthropic API; run with `cargo test -- --ignored` and ANTHROPIC_API_KEY set"]
fn walking_skeleton_runs_full_v1_flow_against_real_anthropic_api() {
    use rust_fable_testbed::model_client::AnthropicClient;

    if std::env::var("ANTHROPIC_API_KEY").is_err() {
        eprintln!("skipping walking_skeleton_runs_full_v1_flow_against_real_anthropic_api: ANTHROPIC_API_KEY not set");
        return;
    }

    let ttl_path = task_ttl_path();
    let task = load_task(&ttl_path).expect("load_task should succeed for function_bugfix_001");
    let compiled = compile_task_prompt(&task).expect("compile_task_prompt should succeed");

    let client = AnthropicClient::from_env()
        .expect("ANTHROPIC_API_KEY is set, so this should build a client");
    let request = MessageRequest {
        model: &task.model,
        max_tokens: 16_000,
        system: None,
        messages: vec![Message::user(compiled.content())],
        effort: None,
    };
    let response = client.send(&request).expect("real API call should succeed");
    let model_output = response
        .text()
        .expect("real response should yield text (or report a refusal)");

    let base_dir = ttl_path.parent().expect("ttl path has a parent directory");
    let fixture_dir = base_dir.join(&task.fixture);
    let staged = stage_fixture(&fixture_dir).expect("stage_fixture should succeed");
    apply_model_output(staged.path(), Path::new("src/lib.rs"), &model_output)
        .expect("apply_model_output should find a fenced rust block in the real response");

    let metrics = run_pipeline_for_task(staged.path(), Some(task.task_type));
    println!("real API run: {}", metrics.summary_line());

    let ledger_dir = tempfile::tempdir().expect("ledger tempdir should be creatable");
    let ledger_path = ledger_dir.path().join("testbed_receipts.jsonl");
    let receipt = chain_receipt(
        &genesis_chain_hash(),
        &task.id,
        compiled.hash(),
        &task.model,
        &metrics,
    )
    .expect("chain_receipt should succeed");
    append_receipt(&ledger_path, &receipt).expect("append_receipt should succeed");
}
