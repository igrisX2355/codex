use codex_api::OpenAiVerbosity;
use codex_api::ResponsesApiRequest;
use codex_api::TextControls;
use codex_api::create_text_param_for_request;
use codex_models_manager::model_info::model_info_from_slug;
use codex_protocol::config_types::ServiceTier;
use codex_protocol::models::FunctionCallOutputPayload;
use codex_protocol::models::ImageDetail;
use codex_protocol::models::ImageReference;
use pretty_assertions::assert_eq;
use serde_json::value::RawValue;
use std::sync::Arc;

use super::*;

#[test]
fn standalone_context_projection_preserves_history_text_and_tool_pairs() {
    let mut standalone = serde_json::from_value::<ResponseItem>(serde_json::json!({
        "type": "function_call_output",
        "id": "fco_goal",
        "name": "goal_objective",
        "namespace": "agent",
        "output": "\n exact objective \t\n"
    }))
    .unwrap();
    if let ResponseItem::FunctionCallOutput { output, .. } = &mut standalone {
        output.success = Some(false);
    }
    let paired = serde_json::from_value::<ResponseItem>(serde_json::json!({
        "type": "function_call_output",
        "call_id": "call_from_model",
        "output": "completed"
    }))
    .unwrap();
    let original = vec![standalone, paired.clone()];
    let ids = codex_thread_context_ids::ThreadContextIds::for_thread()
        .request_ids(codex_protocol::ThreadId::new());
    let mut projected = original.clone();
    project_standalone_tool_outputs(&mut projected, &ids).unwrap();
    assert_eq!(projected[1], paired);
    let ResponseItem::Message {
        role, content, id, ..
    } = &projected[0]
    else {
        panic!("standalone context should be projected as a message");
    };
    assert_eq!(role, "user");
    assert!(id.as_ref().unwrap().to_string().starts_with("msg_"));
    let ContentItem::InputText { text } = &content[0] else {
        panic!("context should retain its text");
    };
    let encoded = text
        .split("<external_tool_context>\n")
        .nth(1)
        .unwrap()
        .strip_suffix("\n</external_tool_context>")
        .unwrap();
    let decoded: serde_json::Value = serde_json::from_str(encoded).unwrap();
    assert_eq!(decoded["output"], "\n exact objective \t\n");
    assert_eq!(decoded["namespace"], "agent");
    assert_eq!(decoded["name"], "goal_objective");
    assert_eq!(decoded["success"], false);
    let mut replay = original.clone();
    project_standalone_tool_outputs(&mut replay, &ids).unwrap();
    assert_eq!(replay, projected);
    project_standalone_tool_outputs(&mut replay, &ids).unwrap();
    assert_eq!(replay, projected);
    assert!(matches!(
        original[0],
        ResponseItem::FunctionCallOutput { call_id: None, .. }
    ));
}

#[test]
fn standalone_context_projection_rejects_media_without_dropping_it() {
    let original = serde_json::from_value::<ResponseItem>(serde_json::json!({
        "type": "function_call_output",
        "name": "ambient_image",
        "output": [{"type": "input_text", "text": "keep this structure"}]
    }))
    .unwrap();
    let mut input = vec![original.clone()];
    let ids = codex_thread_context_ids::ThreadContextIds::for_thread()
        .request_ids(codex_protocol::ThreadId::new());
    assert!(project_standalone_tool_outputs(&mut input, &ids).is_err());
    assert_eq!(input, vec![original]);
}

#[test]
fn standalone_context_projection_distinguishes_repeated_context_and_preserves_prefix_ids() {
    let context: ResponseItem = serde_json::from_value(serde_json::json!({
        "type": "function_call_output", "name": "goal_objective", "output": "same objective"
    }))
    .unwrap();
    let ids = codex_thread_context_ids::ThreadContextIds::for_thread()
        .request_ids(codex_protocol::ThreadId::new());
    let mut prefix = vec![context.clone()];
    project_standalone_tool_outputs(&mut prefix, &ids).unwrap();
    let mut extended = vec![context.clone(), context];
    project_standalone_tool_outputs(&mut extended, &ids).unwrap();
    assert_eq!(prefix[0], extended[0]);
    assert_ne!(extended[0].id(), extended[1].id());
}

#[test]
fn standalone_context_projection_ids_include_unserialized_success_metadata() {
    let context: ResponseItem = serde_json::from_value(serde_json::json!({
        "type": "function_call_output", "name": "goal_objective", "output": "objective"
    }))
    .unwrap();
    let mut succeeded = vec![context.clone()];
    let mut failed = vec![context];
    if let ResponseItem::FunctionCallOutput { output, .. } = &mut succeeded[0] {
        output.success = Some(true);
    }
    if let ResponseItem::FunctionCallOutput { output, .. } = &mut failed[0] {
        output.success = Some(false);
    }
    let ids = codex_thread_context_ids::ThreadContextIds::for_thread()
        .request_ids(codex_protocol::ThreadId::new());
    project_standalone_tool_outputs(&mut succeeded, &ids).unwrap();
    project_standalone_tool_outputs(&mut failed, &ids).unwrap();
    assert_ne!(succeeded[0].id(), failed[0].id());
}

fn empty_tools() -> Arc<RawValue> {
    Arc::from(RawValue::from_string("[]".to_string()).expect("valid tool JSON"))
}

fn prompt_with_image_outputs(detail: Option<ImageDetail>) -> Prompt {
    Prompt {
        input: vec![
            ResponseItem::Message {
                status: None,
                encrypted_content: None,
                id: None,
                role: "user".to_string(),
                content: vec![
                    ContentItem::InputText {
                        text: "Describe this image.".to_string(),
                    },
                    ContentItem::InputImage {
                        image: ImageReference::Inline {
                            image_url: Arc::from("https://example.com/image.png"),
                        },
                        detail,
                    },
                ],
                phase: None,
                internal_chat_message_metadata_passthrough: None,
            },
            ResponseItem::FunctionCallOutput {
                id: None,
                call_id: Some("function-call".to_string()),
                name: None,
                namespace: None,
                output: FunctionCallOutputPayload::from_content_items(vec![
                    FunctionCallOutputContentItem::InputImage {
                        image: ImageReference::Inline {
                            image_url: Arc::from("data:image/png;base64,function"),
                        },
                        detail,
                    },
                ]),
                internal_chat_message_metadata_passthrough: None,
            },
            ResponseItem::CustomToolCallOutput {
                id: None,
                call_id: "custom-call".to_string(),
                name: None,
                output: FunctionCallOutputPayload::from_content_items(vec![
                    FunctionCallOutputContentItem::InputImage {
                        image: ImageReference::Inline {
                            image_url: Arc::from("data:image/png;base64,custom"),
                        },
                        detail,
                    },
                ]),
                internal_chat_message_metadata_passthrough: None,
            },
        ],
        ..Default::default()
    }
}

#[test_case::test_case(Some(ImageDetail::Original), Some(ImageDetail::High); "original")]
#[test_case::test_case(Some(ImageDetail::High), Some(ImageDetail::High); "high")]
#[test_case::test_case(Some(ImageDetail::Auto), Some(ImageDetail::Auto); "auto")]
#[test_case::test_case(Some(ImageDetail::Low), Some(ImageDetail::Low); "low")]
#[test_case::test_case(None, None; "unspecified")]
fn request_copies_project_image_details_for_receiving_model(
    detail: Option<ImageDetail>,
    unsupported_detail: Option<ImageDetail>,
) {
    let prompt = prompt_with_image_outputs(detail);
    let original = prompt.input.clone();
    let mut model_info = model_info_from_slug("gpt-5.4");
    model_info.use_responses_lite = false;
    model_info.supports_image_detail_original = true;
    assert_eq!(
        prompt.get_formatted_input_for_request(&model_info),
        original
    );

    model_info.supports_image_detail_original = false;
    assert_eq!(
        prompt.get_formatted_input_for_request(&model_info),
        prompt_with_image_outputs(unsupported_detail).input
    );

    model_info.use_responses_lite = true;
    for supports_original in [false, true] {
        model_info.supports_image_detail_original = supports_original;
        assert_eq!(
            prompt.get_formatted_input_for_request(&model_info),
            prompt_with_image_outputs(/*detail*/ None).input
        );
    }
    assert_eq!(prompt.input, original);
}

#[test]
fn serializes_text_verbosity_when_set() {
    let input: Vec<ResponseItem> = vec![];
    let req = ResponsesApiRequest {
        request_country: Default::default(),
        model: "gpt-5.4".to_string(),
        input,
        tools: Some(empty_tools().into()),
        tool_choice: "auto".to_string(),
        parallel_tool_calls: true,
        reasoning: None,
        store: false,
        stream: true,
        stream_options: None,
        include: vec![],
        prompt_cache_key: None,
        prompt_cache_options: None,
        service_tier: None,
        text: Some(TextControls {
            verbosity: Some(OpenAiVerbosity::Low),
            format: None,
        }),
        client_metadata: None,
        access_programs: None,
    };

    let v = serde_json::to_value(&req).expect("json");
    assert_eq!(
        v.get("text")
            .and_then(|t| t.get("verbosity"))
            .and_then(|s| s.as_str()),
        Some("low")
    );
}

#[test]
fn serializes_text_schema_with_strict_format() {
    let input: Vec<ResponseItem> = vec![];
    let schema = serde_json::json!({
        "type": "object",
        "properties": {
            "answer": {"type": "string"}
        },
        "required": ["answer"],
    });
    let text_controls = create_text_param_for_request(
        /*verbosity*/ None,
        &Some(schema.clone()),
        /*output_schema_strict*/ true,
    )
    .expect("text controls");

    let req = ResponsesApiRequest {
        request_country: Default::default(),
        model: "gpt-5.4".to_string(),
        input,
        tools: Some(empty_tools().into()),
        tool_choice: "auto".to_string(),
        parallel_tool_calls: true,
        reasoning: None,
        store: false,
        stream: true,
        stream_options: None,
        include: vec![],
        prompt_cache_key: None,
        prompt_cache_options: None,
        service_tier: None,
        text: Some(text_controls),
        client_metadata: None,
        access_programs: None,
    };

    let v = serde_json::to_value(&req).expect("json");
    let text = v.get("text").expect("text field");
    assert!(text.get("verbosity").is_none());
    let format = text.get("format").expect("format field");

    assert_eq!(
        format.get("name"),
        Some(&serde_json::Value::String("codex_output_schema".into()))
    );
    assert_eq!(
        format.get("type"),
        Some(&serde_json::Value::String("json_schema".into()))
    );
    assert_eq!(format.get("strict"), Some(&serde_json::Value::Bool(true)));
    assert_eq!(format.get("schema"), Some(&schema));
}

#[test]
fn serializes_text_schema_with_non_strict_format() {
    let schema = serde_json::json!({
        "type": "object",
        "properties": {
            "answer": {"type": "string"},
            "rationale": {"type": "string"}
        },
        "required": ["answer"],
        "additionalProperties": false
    });
    let text_controls = create_text_param_for_request(
        /*verbosity*/ None,
        &Some(schema.clone()),
        /*output_schema_strict*/ false,
    )
    .expect("text controls");

    let format = text_controls.format.expect("format field");
    assert!(!format.strict);
    assert_eq!(format.schema, schema);
}

#[test]
fn omits_text_when_not_set() {
    let input: Vec<ResponseItem> = vec![];
    let req = ResponsesApiRequest {
        request_country: Default::default(),
        model: "gpt-5.4".to_string(),
        input,
        tools: Some(empty_tools().into()),
        tool_choice: "auto".to_string(),
        parallel_tool_calls: true,
        reasoning: None,
        store: false,
        stream: true,
        stream_options: None,
        include: vec![],
        prompt_cache_key: None,
        prompt_cache_options: None,
        service_tier: None,
        text: None,
        client_metadata: None,
        access_programs: None,
    };

    let v = serde_json::to_value(&req).expect("json");
    assert!(v.get("text").is_none());
}

#[test]
fn serializes_flex_service_tier_when_set() {
    let req = ResponsesApiRequest {
        request_country: Default::default(),
        model: "gpt-5.4".to_string(),
        input: vec![],
        tools: Some(empty_tools().into()),
        tool_choice: "auto".to_string(),
        parallel_tool_calls: true,
        reasoning: None,
        store: false,
        stream: true,
        stream_options: None,
        include: vec![],
        prompt_cache_key: None,
        prompt_cache_options: None,
        service_tier: Some(ServiceTier::Flex.to_string()),
        text: None,
        client_metadata: None,
        access_programs: None,
    };

    let v = serde_json::to_value(&req).expect("json");
    assert_eq!(
        v.get("service_tier").and_then(|tier| tier.as_str()),
        Some("flex")
    );
}
