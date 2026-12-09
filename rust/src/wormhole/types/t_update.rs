use crate::api::{Events, Value};

pub struct TUpdate {
    pub event: Events,
    // Spelled out with its path: flutter_rust_bridge 2.13 maps a bare
    // `Value` to serde_json::Value, which would make this `Object?` in Dart.
    pub value: crate::wormhole::types::value::Value,
}

impl TUpdate {
    pub fn new(event: Events, value: Value) -> TUpdate {
        TUpdate { event, value }
    }
}
