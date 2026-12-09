//! Android reports no native keyboard layout: the workbench falls back to its own DOM-code mapping.

use serde_json::{Map, Value};

use super::KeyEvent;

pub fn current_key_event() -> Option<KeyEvent> {
    None
}

pub fn current_layout_info() -> Value {
    Value::Null
}

pub fn current_raw_mapping() -> Value {
    Value::Object(Map::new())
}
