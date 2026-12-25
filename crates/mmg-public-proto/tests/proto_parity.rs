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
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn sample_llm_routes() -> LlmRoutesConfig {
    LlmRoutesConfig {
        routes_version: mmg_public_proto::LLM_ROUTES_VERSION,
        providers: vec![
            ProviderSpec {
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
            },
            ProviderSpec {
                id: "openai-nano".into(),
                vendor: VendorKind::OpenAi as i32,
                locality: Locality::Cloud as i32,
                transport: TransportKind::Api as i32,
                tier: ModelTier::Unspecified as i32,
                max_classification: DataClass::Unspecified as i32,
                command: String::new(),
                args: vec![],
                pass_env: vec![],
                base_url: "https://api.openai.com/v1".into(),
                api_key_env: "OPENAI_API_KEY".into(),
                model: "gpt-4.1-nano".into(),
                timeout_ms: 0,
                max_output_tokens: 0,
            },
        ],
        routes: vec![
            RouteRule {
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
            },
            RouteRule {
                service: "lattice".into(),
                capability: "lattice.community_brief".into(),
                enabled: false,
                locality_policy: LocalityPolicy::Unspecified as i32,
                fallback_mode: FallbackMode::Unspecified as i32,
                allowed_providers: vec![],
                budget: None,
            },
        ],
    }
}

fn sample_overlay() -> SemanticOverlay {
    SemanticOverlay {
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
    }
}

#[test]
fn llm_routes_round_trip_prost_and_json_schema_shape() {
    let cfg = sample_llm_routes();
    let bytes = cfg.encode_to_vec();
    let decoded = LlmRoutesConfig::decode(bytes.as_slice()).unwrap();
    assert_eq!(decoded, cfg);

    let val = serde_json::to_value(&cfg).unwrap();
    let p0 = &val["providers"][0];
    assert_eq!(p0["vendor"], "antigravity");
    assert_eq!(p0["locality"], "cloud");
    assert_eq!(p0["transport"], "cli");
    assert_eq!(p0["tier"], "fast");
    assert_eq!(p0["max_classification"], "internal");
    assert!(p0.get("base_url").is_none());
    assert!(p0.get("api_key_env").is_none());
    assert!(p0.get("pass_env").is_none());

    let p1 = &val["providers"][1];
    assert_eq!(p1["vendor"], "openai");
    assert_eq!(p1["transport"], "api");
    assert!(p1.get("tier").is_none());
    assert!(p1.get("max_classification").is_none());
    assert!(p1.get("timeout_ms").is_none());
    assert!(p1.get("max_output_tokens").is_none());

    let r0 = &val["routes"][0];
    assert_eq!(r0["locality_policy"], "local-first");
    assert_eq!(r0["fallback_mode"], "dossier-only");
    let r1 = &val["routes"][1];
    assert!(r1.get("budget").is_none());
    assert!(r1.get("locality_policy").is_none());
    assert!(r1.get("fallback_mode").is_none());

    let from_json: LlmRoutesConfig = serde_json::from_value(val).unwrap();
    assert_eq!(from_json, cfg);
}

#[test]
fn trace_events_round_trip_prost_and_flat_json_schema_shape() {
    let terminal = TraceEvent {
        payload: Some(TracePayload::Terminal(TerminalEvent {
            session_id: "s1".into(),
            step_id: "1".into(),
            command: "cargo test".into(),
            outcome: TerminalOutcome::Completed as i32,
        })),
    };
    let tool = TraceEvent {
        payload: Some(TracePayload::Tool(ToolEvent {
            session_id: "s1".into(),
            step_id: String::new(),
            tool: "search".into(),
            completed: true,
        })),
    };
    let usage = TraceEvent {
        payload: Some(TracePayload::Usage(UsageEvent {
            session_id: "s1".into(),
            input_tokens: 100,
            output_tokens: 20,
            cache_input_tokens: 50,
            cache_create_tokens: 10,
            assist_tokens: 5,
            cost_usd: 0.0012,
        })),
    };

    let tval = serde_json::to_value(&terminal).unwrap();
    assert_eq!(tval["kind"], "terminal");
    assert_eq!(tval["command"], "cargo test");
    assert_eq!(tval["outcome"], "completed");
    assert!(tval.get("payload").is_none());

    let tool_val = serde_json::to_value(&tool).unwrap();
    assert_eq!(tool_val["kind"], "tool");
    assert_eq!(tool_val["tool"], "search");
    assert!(tool_val.get("step_id").is_none());

    let uval = serde_json::to_value(&usage).unwrap();
    assert_eq!(uval["kind"], "usage");
    assert_eq!(uval["input_tokens"], 100);

    for ev in [terminal, tool, usage] {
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
    let overlay = sample_overlay();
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

fn protoc_decode(proto_root: &PathBuf, proto_file: &str, msg_type: &str, wire: &[u8]) -> String {
    let mut child = Command::new("protoc")
        .arg(format!("--decode={msg_type}"))
        .arg("-I")
        .arg(proto_root)
        .arg(proto_file)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn protoc --decode");
    child.stdin.take().unwrap().write_all(wire).unwrap();
    let out = child.wait_with_output().expect("wait protoc --decode");
    assert!(
        out.status.success(),
        "protoc --decode={msg_type} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).expect("utf8 textproto")
}

#[test]
fn protoc_compiles_and_decodes_prost_wire_bytes_when_available() {
    let Ok(status) = Command::new("protoc").arg("--version").status() else {
        return;
    };
    assert!(status.success());
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let proto_root = manifest_dir.join("../../proto");
    let out_file =
        std::env::temp_dir().join(format!("mmg_public_proto_test_{}.desc", std::process::id()));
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
    let _ = std::fs::remove_file(&out_file);

    let llm_txt = protoc_decode(
        &proto_root,
        "mmg/llm/v1/routes.proto",
        "mmg.llm.v1.LlmRoutesConfig",
        &sample_llm_routes().encode_to_vec(),
    );
    assert!(llm_txt.contains("VENDOR_KIND_OPENAI"));
    assert!(llm_txt.contains("LOCALITY_POLICY_LOCAL_FIRST"));
    assert!(llm_txt.contains("FALLBACK_MODE_DOSSIER_ONLY"));

    let trace_ev = TraceEvent {
        payload: Some(TracePayload::Terminal(TerminalEvent {
            session_id: "s1".into(),
            step_id: "1".into(),
            command: "cargo test".into(),
            outcome: TerminalOutcome::Completed as i32,
        })),
    };
    let trace_txt = protoc_decode(
        &proto_root,
        "mmg/trace/v1/trace.proto",
        "mmg.trace.v1.TraceEvent",
        &trace_ev.encode_to_vec(),
    );
    assert!(trace_txt.contains("TERMINAL_OUTCOME_COMPLETED"));
    assert!(trace_txt.contains("cargo test"));

    let graph_txt = protoc_decode(
        &proto_root,
        "mmg/graph/v1/overlay.proto",
        "mmg.graph.v1.SemanticOverlay",
        &sample_overlay().encode_to_vec(),
    );
    assert!(graph_txt.contains("Core routing module"));
    assert!(graph_txt.contains("Dynamic dispatch binding"));
}
