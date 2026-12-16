//! Stalled runs must terminate without returning partial answers.
use super::*;

#[tokio::test]
async fn alternating_hidden_and_malformed_turns_stop() {
    let error = run(|i, _| {
        if i % 3 != 2 {
            return vec![Thinking("hidden".into())];
        }
        let id = i.to_string();
        vec![
            ToolCallStart {
                id: id.clone(),
                name: "rg".into(),
            },
            ToolCallDelta {
                id: id.clone(),
                arguments_delta: r#"{"path":"#.into(),
            },
            ToolCallEnd { id },
        ]
    })
    .await
    .unwrap_err();
    let stop = error
        .downcast_ref::<codetether_prompt_loop::response::NoProgress>()
        .unwrap_or_else(|| panic!("{error:?}"));
    assert_eq!((stop.steps, stop.tools, stop.files), (15, 0, 0));
}

#[tokio::test]
async fn repeated_clipping_fails_visibly() {
    let error = run(|i, _| {
        assert!(i < 2);
        vec![
            Text("partial".into()),
            StreamChunk::FinishReason(Reason::Length),
        ]
    })
    .await
    .unwrap_err();
    assert!(
        error.to_string().contains("output limit twice"),
        "{error:?}"
    );
}
