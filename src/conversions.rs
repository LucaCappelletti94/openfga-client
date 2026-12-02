use crate::client::{AuthorizationModel, WriteAuthorizationModelRequest};

/// Builds the request that writes `model` into the store `store_id`.
pub(crate) fn write_authorization_model_request(
    model: AuthorizationModel,
    store_id: String,
) -> WriteAuthorizationModelRequest {
    WriteAuthorizationModelRequest {
        store_id,
        type_definitions: model.type_definitions,
        schema_version: model.schema_version,
        conditions: model.conditions,
    }
}
