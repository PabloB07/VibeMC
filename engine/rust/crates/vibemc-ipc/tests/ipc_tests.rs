use vibemc_ipc::*;

#[test]
fn envelopes_serialize_with_expected_shape() {
    let request = RequestEnvelope {
        protocol: "v1".to_owned(),
        request_id: "req-1".to_owned(),
        payload: serde_json::json!({ "config": {} }),
    };
    let json = serde_json::to_string(&request).unwrap();
    assert!(json.contains("\"protocol\":\"v1\""));
    assert!(json.contains("\"request_id\":\"req-1\""));

    let ok: ResponseEnvelope<serde_json::Value, EngineError> = ResponseEnvelope::Ok {
        request_id: "req-1".to_owned(),
        payload: serde_json::json!({ "files": 12 }),
    };
    let json = serde_json::to_string(&ok).unwrap();
    assert!(json.contains("\"kind\":\"Ok\""));

    let err: ResponseEnvelope<serde_json::Value, EngineError> = ResponseEnvelope::Err {
        request_id: "req-2".to_owned(),
        error: EngineError {
            code: "version_unknown".to_owned(),
            message: "1.99.99 no está en el registro".to_owned(),
            recoverable: true,
        },
    };
    let json = serde_json::to_string(&err).unwrap();
    assert!(json.contains("\"kind\":\"Err\""));
    assert!(json.contains("\"recoverable\":true"));
}

#[test]
fn progress_event_bounds() {
    let event = ProgressEvent {
        task_id: "build-1".to_owned(),
        stage: "compile".to_owned(),
        percent: 0,
        message: "inicio".to_owned(),
    };
    let json = serde_json::to_string(&event).unwrap();
    assert!(json.contains("\"percent\":0"), "{json}");
    // el contrato documenta 0..=100
    let max = serde_json::to_string(&ProgressEvent {
        percent: 100,
        ..event
    })
    .unwrap();
    assert!(max.contains("\"percent\":100"), "{max}");
}

#[test]
fn allowlist_is_explicit_and_has_no_glob() {
    assert!(!ALLOWED_COMMANDS.is_empty());
    for command in ALLOWED_COMMANDS {
        assert!(
            !command.contains('*'),
            "la allowlist no admite comodines: {command}"
        );
        assert_eq!(
            command.split('.').count(),
            2,
            "formato grupo.acción: {command}"
        );
    }
    assert!(ALLOWED_COMMANDS.contains(&"generate.project"));
    assert!(ALLOWED_COMMANDS.contains(&"build.run"));
}

#[test]
fn findings_round_trip() {
    let finding = FindingPayload {
        severity: "error".to_owned(),
        code: "java_version_below_minimum".to_owned(),
        field: "build.java_version".to_owned(),
        message: "Java 21 es inferior al mínimo verificado (Java 25)".to_owned(),
    };
    let json = serde_json::to_string(&finding).unwrap();
    let back: FindingPayload = serde_json::from_str(&json).unwrap();
    assert_eq!(back, finding);
}
