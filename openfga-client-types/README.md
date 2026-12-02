# OpenFGA Client Types

[![Crates.io](https://img.shields.io/crates/v/openfga-client-types)](https://crates.io/crates/openfga-client-types)
[![License](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](https://opensource.org/licenses/Apache-2.0)

The messages of the OpenFGA `openfga.v1` protobuf package, with their protobuf encoding from `prost` and OpenFGA's JSON encoding from `serde`. The crate is `no_std` and needs only `alloc`, so it also builds for `wasm32-unknown-unknown` and embedded targets. Protobuf maps are `BTreeMap`s, and the well-known types come from `prost-wkt-types`.

[openfga-client](https://crates.io/crates/openfga-client) re-exports these types next to its gRPC client.

```rust
use openfga_client_types::AuthorizationModel;

let model: AuthorizationModel = serde_json::from_str(
    r#"{
        "schema_version": "1.1",
        "type_definitions": [
            { "type": "user" },
            {
                "type": "document",
                "relations": { "viewer": { "this": {} } },
                "metadata": {
                    "relations": {
                        "viewer": { "directly_related_user_types": [{ "type": "user" }] }
                    }
                }
            }
        ]
    }"#,
)?;
assert!(model.type_definitions[1].relations.contains_key("viewer"));
# Ok::<(), serde_json::Error>(())
```
