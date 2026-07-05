use kay::{World};
use wasm_bindgen::JsValue;

pub trait FrameListener {
    fn on_frame(&mut self, world: &mut World);
}

pub fn flatten_vertices(vertices: &[::michelangelo::Vertex]) -> &[f32] {
    let new_len = vertices.len() * 3;
    unsafe { ::std::slice::from_raw_parts(vertices.as_ptr() as *const f32, new_len) }
}

pub fn flatten_instances(instances: &[::michelangelo::Instance]) -> &[f32] {
    let new_len = instances.len() * 8;
    unsafe { ::std::slice::from_raw_parts(instances.as_ptr() as *const f32, new_len) }
}

pub fn to_js_mesh(mesh: &::michelangelo::Mesh) -> JsValue {
    let vertices_arr = js_sys::Float32Array::from(flatten_vertices(&mesh.vertices));
    let indices_arr = js_sys::Uint16Array::from(&*mesh.indices);

    let obj = js_sys::Object::new();
    js_sys::Reflect::set(&obj, &JsValue::from_str("vertices"), &vertices_arr).unwrap();
    js_sys::Reflect::set(&obj, &JsValue::from_str("indices"), &indices_arr).unwrap();

    obj.into()
}

pub fn updated_groups_to_js(group_changes: Vec<::michelangelo::GroupChange>) -> JsValue {
    let arr = js_sys::Array::new();
    for change in group_changes.iter() {
        let inner_arr = js_sys::Array::new();
        inner_arr.push(&JsValue::from(change.group_id as u32));
        inner_arr.push(&to_js_mesh(&change.new_group_mesh));
        arr.push(&inner_arr);
    }
    arr.into()
}

mod kay_auto;
pub use self::kay_auto::*;
