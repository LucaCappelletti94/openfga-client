use openfga_client_types::{AuthorizationModel, Tuple};

fn test_authorization_model_serde(schema: &str) {
    let schema_json: serde_json::Value = schema.parse().unwrap();
    let schema: AuthorizationModel = serde_json::from_value(schema_json.clone()).unwrap();
    let value = serde_json::to_value(&schema).unwrap();
    assert_eq!(schema_json, value);
}

#[test]
fn test_serde_custom_roles() {
    test_authorization_model_serde(include_str!("sample-store/custom-roles/schema.json"));
}

#[test]
fn test_serde_entitlements() {
    test_authorization_model_serde(include_str!("sample-store/entitlements/schema.json"));
}

#[test]
fn test_serde_expenses() {
    test_authorization_model_serde(include_str!("sample-store/expenses/schema.json"));
}

#[test]
fn test_serde_gdrive() {
    test_authorization_model_serde(include_str!("sample-store/gdrive/schema.json"));
}

#[test]
fn test_serde_github() {
    test_authorization_model_serde(include_str!("sample-store/github/schema.json"));
}

#[test]
fn test_serde_iot() {
    test_authorization_model_serde(include_str!("sample-store/iot/schema.json"));
}

#[test]
fn test_serde_modular() {
    test_authorization_model_serde(include_str!("sample-store/modular/schema.json"));
}

#[test]
fn test_serde_slack() {
    test_authorization_model_serde(include_str!("sample-store/slack/schema.json"));
}

#[test]
fn test_serde_well_known_types() {
    let tuple_json = serde_json::json!({
        "key": {
            "user": "user:anne",
            "relation": "viewer",
            "object": "document:roadmap",
            "condition": {
                "name": "in_office_hours",
                "context": {
                    "start": "09:00",
                    "weekdays": [1.0, 2.0, 3.0, 4.0, 5.0],
                    "remote": false,
                    "manager": null,
                    "limits": { "daily": 8.5 }
                }
            }
        },
        "timestamp": "2026-12-02T10:00:00.500Z"
    });
    let tuple: Tuple = serde_json::from_value(tuple_json.clone()).unwrap();
    let timestamp = tuple.timestamp.as_ref().unwrap();
    assert_eq!(
        (timestamp.seconds, timestamp.nanos),
        (1_796_205_600, 500_000_000)
    );
    assert_eq!(serde_json::to_value(&tuple).unwrap(), tuple_json);
}
