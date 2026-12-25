use mmg_public_proto::graph::v1::{
    CommunityBrief, EdgeCertainty, EdgeConfidence, SemanticEdgeProposal, SemanticOverlay,
    UnknownEdgeMarker,
};
use mmg_public_proto::llm::v1::{
    CircuitBreakerPolicy, DataClass, FallbackMode, LlmRoutesConfig, Locality, LocalityPolicy,
    ModelTier, ProviderSpec, RouteRule, TransportKind, VendorKind,
};
use mmg_public_proto::trace::v1::{
    SessionSummary, TerminalEvent, TerminalOutcome, ToolEvent, TraceEvent, TracePayload, UsageEvent,
};
use prost::Message;
use std::path::PathBuf;
use std::process::Command;

#[test]
fn llm_routes_round_trip_prost_and_json() {
    let cfg = LlmRoutesConfig {
        routes_version: mmg_public_proto::LLM_ROUTES_VERSION,
        providers: vec![ProviderSpec {
            id: "antigravity-cli".into(),
            vendor: VendorKind::Antigravity as i32,
            locality: Locality::Cloud as i32,
            transport: TransportKind::Cli as i32,
            tier: ModelTier::Fast as i32,
            max_classification: DataClass::Internal as i32,
            command: "agy".into(),
            args: vec!["--quiet".into()],
            pass_env: vec![],
            base_url: String::new(),
            api_key_env: String::new(),
            model: String::new(),
            timeout_ms: 20_000,
            max_output_tokens: 1024,
        }],
        routes: vec![RouteRule {
            service: "nfrd".into(),
            capability: "nfrd.fact_distill".into(),
            enabled: false,
            locality_policy: LocalityPolicy::LocalFirst as i32,
            fallback_mode: FallbackMode::DossierOnly as i32,
            allowed_providers: vec!["antigravity-cli".into()],
            budget: Some(CircuitBreakerPolicy {
                max_tokens_per_call: 1024,
                max_calls_per_turn: 1,
                max_spend_ratio_bps: 500,
                friction_session_threshold: 3,
            }),
        }],
    };
    let bytes = cfg.encode_to_vec();
    let decoded = LlmRoutesConfig::decode(bytes.as_slice()).unwrap();
    assert_eq!(decoded, cfg);
    let json = serde_json::to_string(&cfg).unwrap();
    let from_json: LlmRoutesConfig = serde_json::from_str(&json).unwrap();
    assert_eq!(from_json, cfg);
}

#[test]
fn trace_events_round_trip_prost_and_json() {
    let events = [
        TraceEvent {
            payload: Some(TracePayload::Terminal(TerminalEvent {
                session_id: "s1".into(),
                step_id: "1".into(),
                command: "cargo test".into(),
                outcome: TerminalOutcome::Completed as i32,
            })),
        },
        TraceEvent {
            payload: Some(TracePayload::Tool(ToolEvent {
                session_id: "s1".into(),
                step_id: "2".into(),
                tool: "search".into(),
                completed: true,
            })),
        },
        TraceEvent {
            payload: Some(TracePayload::Usage(UsageEvent {
                session_id: "s1".into(),
                input_tokens: 100,
                output_tokens: 20,
                cache_input_tokens: 50,
                cache_create_tokens: 10,
                assist_tokens: 5,
                cost_usd: 0.0012,
            })),
        },
    ];
    for ev in events {
        let decoded = TraceEvent::decode(ev.encode_to_vec().as_slice()).unwrap();
        assert_eq!(decoded, ev);
        let from_json: TraceEvent =
            serde_json::from_str(&serde_json::to_string(&ev).unwrap()).unwrap();
        assert_eq!(from_json, ev);
    }
    let summary = SessionSummary {
        session_id: "s1".into(),
        project_dir: "/repo".into(),
        model_usage_count: 1,
        total_input_tokens: 100,
        total_output_tokens: 20,
        total_cache_input_tokens: 50,
        total_cache_create_tokens: 10,
        total_assist_tokens: 5,
        total_cost_usd: 0.0012,
    };
    assert_eq!(
        SessionSummary::decode(summary.encode_to_vec().as_slice()).unwrap(),
        summary
    );
}

#[test]
fn graph_overlay_round_trip_prost_and_json() {
    let overlay = SemanticOverlay {
        schema_version: mmg_public_proto::GRAPH_OVERLAY_SCHEMA_VERSION,
        generator: "test".into(),
        community_briefs: vec![CommunityBrief {
            community_id: 1,
            members_sha256: "a".repeat(64),
            summary: "Core routing module".into(),
        }],
        edge_proposals: vec![SemanticEdgeProposal {
            source: "a".into(),
            target: "b".into(),
            relation: "calls".into(),
            confidence_score: 0.6,
            source_file: "src/lib.rs".into(),
            line: 12,
            file_content_hash: "b".repeat(64),
            rationale: "Dynamic dispatch binding".into(),
        }],
    };
    let decoded = SemanticOverlay::decode(overlay.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded, overlay);
    let from_json: SemanticOverlay =
        serde_json::from_str(&serde_json::to_string(&overlay).unwrap()).unwrap();
    assert_eq!(from_json, overlay);

    let marker = UnknownEdgeMarker {
        kind: "dynamic_dispatch".into(),
        detail: "dyn Any".into(),
        line: 7,
    };
    assert_eq!(
        UnknownEdgeMarker::decode(marker.encode_to_vec().as_slice()).unwrap(),
        marker
    );
    assert_eq!(EdgeConfidence::Inferred as i32, 2);
    assert_eq!(EdgeCertainty::Unknown as i32, 2);
}

#[test]
fn protoc_compiles_canonical_protos_when_available() {
    let Ok(status) = Command::new("protoc").arg("--version").status() else {
        return;
    };
    assert!(status.success());
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let proto_root = manifest_dir.join("../../proto");
    let out_file = std::env::temp_dir().join("mmg_public_proto_test.desc");
    let out = Command::new("protoc")
        .arg("--include_imports")
        .arg(format!("--descriptor_set_out={}", out_file.display()))
        .arg("-I")
        .arg(&proto_root)
        .arg("mmg/llm/v1/routes.proto")
        .arg("mmg/trace/v1/trace.proto")
        .arg("mmg/graph/v1/overlay.proto")
        .output()
        .expect("run protoc");
    assert!(
        out.status.success(),
        "protoc failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let bytes = std::fs::read(&out_file).expect("read descriptor");
    let _ = std::fs::remove_file(&out_file);
    let text = String::from_utf8_lossy(&bytes);
    for symbol in [
        "LlmRoutesConfig",
        "ProviderSpec",
        "RouteRule",
        "CircuitBreakerPolicy",
        "TraceEvent",
        "SessionSummary",
        "SemanticOverlay",
        "CommunityBrief",
        "SemanticEdgeProposal",
    ] {
        assert!(text.contains(symbol), "descriptor missing {symbol}");
    }
}
