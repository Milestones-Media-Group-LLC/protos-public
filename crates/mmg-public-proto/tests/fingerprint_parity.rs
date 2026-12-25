use mmg_public_proto::graph::v1::{
    BlockDelimiterStyle, CommentStyle, FingerprintBundle, LanguageFingerprint, LanguageProfile,
    ParamSyntaxStyle, RidgeFeature, RidgeKind, RidgeScoreCard, RidgeVector, SignalFusionResult,
    SignalLayer, StringDelimiterStyle, TieBreakerRule,
};
use prost::Message;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn sample_fingerprint() -> LanguageFingerprint {
    LanguageFingerprint {
        schema_version: mmg_public_proto::LANGUAGE_FINGERPRINT_SCHEMA_VERSION,
        language: "java".into(),
        extensions: vec!["java".into()],
        ambiguous_extensions: vec![],
        filenames: vec![],
        shebang_interpreters: vec![],
        ridges: vec![
            RidgeVector {
                kind: RidgeKind::LexicalKeywords as i32,
                custom_name: String::new(),
                precision_weight: 1.5,
                features: vec![
                    RidgeFeature {
                        key: "public class".into(),
                        weight: 0.9,
                    },
                    RidgeFeature {
                        key: "implements".into(),
                        weight: 0.6,
                    },
                ],
            },
            RidgeVector {
                kind: RidgeKind::StructuralGeometry as i32,
                custom_name: String::new(),
                precision_weight: 1.2,
                features: vec![RidgeFeature {
                    key: "semicolon_ratio".into(),
                    weight: 0.95,
                }],
            },
        ],
        profile: Some(LanguageProfile {
            comment_style: CommentStyle::CStyle as i32,
            preprocessor_hash: false,
            string_style: StringDelimiterStyle::DoubleWithCharSingle as i32,
            block_style: BlockDelimiterStyle::Braces as i32,
            param_style: ParamSyntaxStyle::TypeName as i32,
            catch_keywords: vec!["catch".into()],
            fn_keywords: vec![],
            type_keywords: vec![
                "class".into(),
                "interface".into(),
                "enum".into(),
                "record".into(),
            ],
            import_prefixes: vec!["import ".into()],
        }),
        tie_breakers: vec![TieBreakerRule {
            id: "java-vs-csharp-system-out".into(),
            competitor_languages: vec!["csharp".into(), "dart".into()],
            required_patterns: vec![],
            any_patterns: vec!["System.out.".into(), "throws ".into()],
            forbidden_patterns: vec!["Console.Write".into(), "namespace ".into()],
            boost: 0.25,
        }],
    }
}

fn sample_fusion_result() -> SignalFusionResult {
    SignalFusionResult {
        language: "java".into(),
        belief: 0.94,
        plausibility: 0.98,
        conflict_k: 0.03,
        margin: 0.42,
        quorum_count: 5,
        active_ridges: 5,
        abstained: false,
        runner_up_language: "csharp".into(),
        runner_up_score: 0.52,
        ridges: vec![RidgeScoreCard {
            kind: RidgeKind::LexicalKeywords as i32,
            custom_name: String::new(),
            similarity: 0.91,
            observability: 1.0,
            weighted_contribution: 0.45,
        }],
        decided_layer: SignalLayer::Fine as i32,
        layers_executed: vec![
            SignalLayer::Coarse as i32,
            SignalLayer::Medium as i32,
            SignalLayer::Fine as i32,
        ],
        applied_tie_breakers: vec!["java-vs-csharp-system-out".into()],
        coarse_candidate: String::new(),
    }
}

#[test]
fn fingerprint_and_signal_fusion_round_trip_prost_and_textproto() {
    let bundle = FingerprintBundle {
        schema_version: mmg_public_proto::LANGUAGE_FINGERPRINT_SCHEMA_VERSION,
        fingerprints: vec![sample_fingerprint()],
    };
    let decoded = FingerprintBundle::decode(bundle.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded, bundle);

    let tp = bundle.to_textproto();
    assert!(tp.contains("RIDGE_KIND_LEXICAL_KEYWORDS"));
    assert!(tp.contains("COMMENT_STYLE_C_STYLE"));
    assert!(tp.contains("PARAM_SYNTAX_STYLE_TYPE_NAME"));
    assert!(tp.contains("java-vs-csharp-system-out"));
    assert_eq!(FingerprintBundle::from_textproto(&tp).unwrap(), bundle);

    let single_tp = sample_fingerprint().to_textproto();
    assert_eq!(
        LanguageFingerprint::from_textproto(&single_tp).unwrap(),
        sample_fingerprint()
    );

    let fusion = sample_fusion_result();
    let fdec = SignalFusionResult::decode(fusion.encode_to_vec().as_slice()).unwrap();
    assert_eq!(fdec, fusion);
}

#[test]
fn protoc_bidirectional_textproto_and_wire_parity() {
    let Ok(status) = Command::new("protoc").arg("--version").status() else {
        return;
    };
    assert!(status.success());
    let proto_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../proto");

    let run_protoc = |flag: &str, input: &[u8]| -> Vec<u8> {
        let mut child = Command::new("protoc")
            .arg(flag)
            .arg("-I")
            .arg(&proto_root)
            .arg("mmg/graph/v1/fingerprint.proto")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawn protoc");
        child.stdin.as_mut().unwrap().write_all(input).unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(
            out.status.success(),
            "protoc {flag} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        out.stdout
    };

    let bundle = FingerprintBundle {
        schema_version: mmg_public_proto::LANGUAGE_FINGERPRINT_SCHEMA_VERSION,
        fingerprints: vec![sample_fingerprint()],
    };

    // Direction 1: Rust to_textproto() -> protoc --encode -> prost::Message::decode()
    let tp = bundle.to_textproto();
    let protoc_wire = run_protoc("--encode=mmg.graph.v1.FingerprintBundle", tp.as_bytes());
    let decoded_from_protoc = FingerprintBundle::decode(protoc_wire.as_slice()).unwrap();
    assert_eq!(decoded_from_protoc, bundle);

    // Direction 2: prost::Message::encode_to_vec() -> protoc --decode -> Rust from_textproto()
    let protoc_tp = String::from_utf8(run_protoc(
        "--decode=mmg.graph.v1.FingerprintBundle",
        &bundle.encode_to_vec(),
    ))
    .unwrap();
    let parsed_from_protoc = FingerprintBundle::from_textproto(&protoc_tp).unwrap();
    assert_eq!(parsed_from_protoc, bundle);

    // Direction 3: SignalFusionResult layered fields verified by protoc --decode
    let sf_txt = String::from_utf8(run_protoc(
        "--decode=mmg.graph.v1.SignalFusionResult",
        &sample_fusion_result().encode_to_vec(),
    ))
    .unwrap();
    assert!(sf_txt.contains("language: \"java\""));
    assert!(sf_txt.contains("decided_layer: SIGNAL_LAYER_FINE"));
    assert!(sf_txt.contains("layers_executed: SIGNAL_LAYER_COARSE"));
    assert!(sf_txt.contains("layers_executed: SIGNAL_LAYER_MEDIUM"));
    assert!(sf_txt.contains("layers_executed: SIGNAL_LAYER_FINE"));
    assert!(sf_txt.contains("applied_tie_breakers: \"java-vs-csharp-system-out\""));
}
