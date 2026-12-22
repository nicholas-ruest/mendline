#![forbid(unsafe_code)]
use wasm_bindgen::prelude::*;
#[wasm_bindgen(start)]
pub fn start() {
    console_error_panic_hook::set_once();
}
#[wasm_bindgen]
pub fn demo_case() -> String {
    mend_app::demo_case()
}
#[wasm_bindgen]
pub fn compile_case(input: &str) -> Result<String, JsValue> {
    let result = mend_app::compile(input).map_err(|e| JsValue::from_str(&e))?;
    serde_json::to_string(&result).map_err(|e| JsValue::from_str(&e.to_string()))
}
#[wasm_bindgen]
pub fn restore_pack(input: &str) -> Result<String, JsValue> {
    mend_app::restore(input).map_err(|e| JsValue::from_str(&e))
}
