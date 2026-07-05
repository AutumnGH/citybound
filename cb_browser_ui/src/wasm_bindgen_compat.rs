// Helper module for wasm-bindgen compatibility with stdweb API
use wasm_bindgen::JsValue;
use js_sys::Reflect;

// Helper function to get property from object (stdweb-style .get())
pub fn get_property(obj: &JsValue, key: &str) -> Result<JsValue, JsValue> {
    Reflect::get(obj, &JsValue::from_str(key))
}

// Helper function to set property on object
pub fn set_property(obj: &JsValue, key: &str, value: &JsValue) -> Result<(), JsValue> {
    Reflect::set(obj, &JsValue::from_str(key), value)?;
    Ok(())
}

// Helper function to check if JsValue is a function
pub fn is_function(val: &JsValue) -> bool {
    val.is_function()
}

// Helper function to check if JsValue is undefined
pub fn is_undefined(val: &JsValue) -> bool {
    val.is_undefined()
}

// Helper function to check if JsValue is null
pub fn is_null(val: &JsValue) -> bool {
    val.is_null()
}
