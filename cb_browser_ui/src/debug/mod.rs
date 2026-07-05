use kay::TypedID;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use js_sys::Reflect;
use serde::{Serialize, Deserialize};
use serde_json;
use serde_wasm_bindgen;
use crate::SYSTEM;

use cb_planning::GestureID;
use cb_planning::plan_manager::ProjectID;
use planning::{CBPlanManagerID, CBGestureIntent};
use transport::transport_planning::RoadLaneConfig;
use descartes::{Corner};

#[wasm_bindgen]
pub fn plan_grid(project_id: JsValue, n: JsValue, n_lanes: JsValue, spacing: JsValue) {
    let project_id: ProjectID = serde_wasm_bindgen::from_value(project_id).unwrap();
    let n: isize = serde_wasm_bindgen::from_value(n).unwrap();
    let n_lanes: u8 = serde_wasm_bindgen::from_value(n_lanes).unwrap();
    let spacing: f32 = serde_wasm_bindgen::from_value(spacing).unwrap();

    let system = unsafe { &mut *SYSTEM };
    let world = &mut system.world();

    let plan_manager = CBPlanManagerID::global_first(world);

    use ::transport::transport_planning::RoadIntent;
    use ::descartes::P2;

    for x in -n / 2..n / 2 {
        let id = GestureID::new();
        let p1 = P2::new(x as f32 * spacing, (-n / 2) as f32 * spacing);
        let p2 = P2::new(x as f32 * spacing, (n / 2) as f32 * spacing);
        let d = (p2 - p1).normalize();
        plan_manager.start_new_gesture(
            project_id,
            id,
            CBGestureIntent::Road(RoadIntent::new(
                vec![Corner::new(p1, Some(d), Some(d)), Corner::new(p2, Some(d), Some(d))],
                RoadLaneConfig {
                    n_lanes_forward: n_lanes,
                    n_lanes_backward: n_lanes
                }
            )),
            world,
        );
    }

    for y in -n / 2..n / 2 {
        let id = GestureID::new();
        let p1 = P2::new((-n / 2) as f32 * spacing, y as f32 * spacing);
        let p2 = P2::new((n / 2) as f32 * spacing, y as f32 * spacing);
        let d = (p2 - p1).normalize();
        plan_manager.start_new_gesture(
            project_id,
            id,
            CBGestureIntent::Road(RoadIntent::new(
                vec![Corner::new(p1, Some(d), Some(d)), Corner::new(p2, Some(d), Some(d))],
                RoadLaneConfig {
                    n_lanes_forward: n_lanes,
                    n_lanes_backward: n_lanes
                }
            )),
            world,
        );
    }
}

#[wasm_bindgen]
pub fn spawn_cars(tries_per_lane: usize) {
    let system = unsafe { &mut *SYSTEM };
    let world = &mut system.world();
    for _ in 0..tries_per_lane {
        ::transport::lane::LaneID::global_broadcast(world).manually_spawn_car_add_lane(world);
    }
}

use kay::{World, ActorSystem};
use compact::{CVec, CString};
use cb_util::log::{LogID, LogRecipient, LogRecipientID, Entry};

#[derive(Compact, Clone)]
pub struct LogUI {
    id: LogUIID,
}

impl LogUI {
    pub fn spawn(id: LogUIID, _: &mut World) -> LogUI {
        LogUI { id }
    }
}

impl LogRecipient for LogUI {
    fn receive_newest_logs(
        &mut self,
        entries: &CVec<Entry>,
        text: &CString,
        effective_last: u32,
        effective_text_start: u32,
        _: &mut World,
    ) {
        let window = web_sys::window().expect("no global `window` exists");
        let cb_react_app = Reflect::get(&window, &JsValue::from_str("cbReactApp")).expect("no cbReactApp");

        let entries_val = serde_wasm_bindgen::to_value(entries).unwrap();
        let text_val = serde_wasm_bindgen::to_value(text).unwrap();
        let entries_len = entries.len() as u32;

        let current_log_last = Reflect::get(&cb_react_app, &JsValue::from_str("state"))
            .ok()
            .and_then(|s| Reflect::get(&s, &JsValue::from_str("debug")).ok())
            .and_then(|d| Reflect::get(&d, &JsValue::from_str("logLastEntry")).ok())
            .and_then(|v| v.as_f64())
            .map(|v| v as u32)
            .unwrap_or(0);

        // Build the update object manually since serde_json::json! doesn't work well with closures and JsValue
        let update_obj = js_sys::Object::new();
        let debug_obj = js_sys::Object::new();

        if current_log_last == effective_last {
            // $apply case - need to handle differently
            let log_last_entry = js_sys::Object::new();
            Reflect::set(&log_last_entry, &JsValue::from_str("$apply"), &JsValue::from_str(&format!("(n) => n + {}", entries_len))).unwrap();
            Reflect::set(&debug_obj, &JsValue::from_str("logLastEntry"), &log_last_entry).unwrap();

            let log_entries = js_sys::Object::new();
            Reflect::set(&log_entries, &JsValue::from_str("$push"), &entries_val).unwrap();
            Reflect::set(&debug_obj, &JsValue::from_str("logEntries"), &log_entries).unwrap();

            // For text, we'll use $set since $apply with string is complex
            let log_text = js_sys::Object::new();
            Reflect::set(&log_text, &JsValue::from_str("$set"), &text_val).unwrap();
            Reflect::set(&debug_obj, &JsValue::from_str("logText"), &log_text).unwrap();
        } else {
            let log_last_entry = js_sys::Object::new();
            Reflect::set(&log_last_entry, &JsValue::from_str("$set"), &JsValue::from(effective_last + entries_len)).unwrap();
            Reflect::set(&debug_obj, &JsValue::from_str("logLastEntry"), &log_last_entry).unwrap();

            let log_text_start = js_sys::Object::new();
            Reflect::set(&log_text_start, &JsValue::from_str("$set"), &JsValue::from(effective_text_start)).unwrap();
            Reflect::set(&debug_obj, &JsValue::from_str("logTextStart"), &log_text_start).unwrap();

            let log_first_entry = js_sys::Object::new();
            Reflect::set(&log_first_entry, &JsValue::from_str("$set"), &JsValue::from(effective_last)).unwrap();
            Reflect::set(&debug_obj, &JsValue::from_str("logFirstEntry"), &log_first_entry).unwrap();

            let log_entries = js_sys::Object::new();
            Reflect::set(&log_entries, &JsValue::from_str("$set"), &entries_val).unwrap();
            Reflect::set(&debug_obj, &JsValue::from_str("logEntries"), &log_entries).unwrap();

            let log_text = js_sys::Object::new();
            Reflect::set(&log_text, &JsValue::from_str("$set"), &text_val).unwrap();
            Reflect::set(&debug_obj, &JsValue::from_str("logText"), &log_text).unwrap();
        }

        Reflect::set(&update_obj, &JsValue::from_str("debug"), &debug_obj).unwrap();

        if let Ok(set_state) = Reflect::get(&cb_react_app, &JsValue::from_str("boundSetState")) {
            if set_state.is_function() {
                let set_state_fn = set_state.dyn_into::<js_sys::Function>().unwrap();
                let _ = set_state_fn.call1(&cb_react_app, &update_obj);
            }
        }
    }
}

#[wasm_bindgen]
pub fn get_newest_log_messages() {
    let system = unsafe { &mut *SYSTEM };
    let world = &mut system.world();

    let window = web_sys::window().expect("no global `window` exists");
    let cb_react_app = Reflect::get(&window, &JsValue::from_str("cbReactApp")).expect("no cbReactApp");

    let last_log_entry: u32 = Reflect::get(&cb_react_app, &JsValue::from_str("state"))
        .ok()
        .and_then(|s| Reflect::get(&s, &JsValue::from_str("debug")).ok())
        .and_then(|d| Reflect::get(&d, &JsValue::from_str("logLastEntry")).ok())
        .and_then(|v| v.as_f64())
        .map(|v| v as u32)
        .unwrap_or(0);

    LogID::global_broadcast(world).get_after(
        last_log_entry,
        500,
        LogUIID::local_first(world).into(),
        world,
    );
}

mod kay_auto;
pub use self::kay_auto::*;

pub fn setup(system: &mut ActorSystem) {
    system.register::<LogUI>();
    auto_setup(system);
}

pub fn spawn(world: &mut World) {
    LogUIID::spawn(world);
}
