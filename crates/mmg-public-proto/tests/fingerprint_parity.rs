use mmg_public_proto::graph::v1::{
    BlockDelimiterStyle, CommentStyle, FingerprintBundle, LanguageFingerprint, LanguageProfile,
    ParamSyntaxStyle, RidgeFeature, RidgeKind, RidgeScoreCard, RidgeVector, SignalFusionResult,
    StringDelimiterStyle,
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
    }
}

#[test]
fn fingerprint_and_signal_fusion_round_trip_prost_and_json() {
    let bundle = FingerprintBundle {
        schema_version: mmg_public_proto::LANGUAGE_FINGERPRINT_SCHEMA_VERSION,
        fingerprints: vec![sample_fingerprint()],
    };
    let decoded = FingerprintBundle::decode(bundle.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded, bundle);

    let bval = serde_json::to_value(&bundle).unwrap();
    assert_eq!(bval["fingerprints"][0]["language"], "java");
    assert_eq!(
        bval["fingerprints"][0]["ridges"][0]["kind"],
        "lexical-keywords"
    );
    assert_eq!(
        bval["fingerprints"][0]["profile"]["comment_style"],
        "c-style"
    );
    assert_eq!(bval["fingerprints"][0]["profile"]["block_style"], "braces");
    assert_eq!(
        bval["fingerprints"][0]["profile"]["param_style"],
        "type-name"
    );
    assert_eq!(
        serde_json::from_value::<FingerprintBundle>(bval).unwrap(),
        bundle
    );

    let fusion = sample_fusion_result();
    let fdec = SignalFusionResult::decode(fusion.encode_to_vec().as_slice()).unwrap();
    assert_eq!(fdec, fusion);
    let fval = serde_json::to_value(&fusion).unwrap();
    assert_eq!(fval["language"], "java");
    assert!(fval.get("abstained").is_none());
    assert_eq!(fval["ridges"][0]["kind"], "lexical-keywords");
    assert_eq!(
        serde_json::from_value::<SignalFusionResult>(fval).unwrap(),
        fusion
    );
}

#[test]
fn protoc_decodes_fingerprint_wire_bytes_when_available() {
    let Ok(status) = Command::new("protoc").arg("--version").status() else {
        return;
    };
    assert!(status.success());
    let proto_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../proto");

    let run_decode = |msg: &str, bytes: &[u8]| -> String {
        let mut child = Command::new("protoc")
            .arg(format!("--decode={msg}"))
            .arg("-I")
            .arg(&proto_root)
            .arg("mmg/graph/v1/fingerprint.proto")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawn protoc");
        child.stdin.as_mut().unwrap().write_all(bytes).unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(
            out.status.success(),
            "protoc --decode={msg} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    };

    let fp_txt = run_decode(
        "mmg.graph.v1.LanguageFingerprint",
        &sample_fingerprint().encode_to_vec(),
    );
    assert!(fp_txt.contains("RIDGE_KIND_LEXICAL_KEYWORDS"));
    assert!(fp_txt.contains("COMMENT_STYLE_C_STYLE"));
    assert!(fp_txt.contains("PARAM_SYNTAX_STYLE_TYPE_NAME"));

    let sf_txt = run_decode(
        "mmg.graph.v1.SignalFusionResult",
        &sample_fusion_result().encode_to_vec(),
    );
    assert!(sf_txt.contains("language: \"java\""));
    assert!(sf_txt.contains("quorum_count: 5"));
}
