#![recursion_limit = "256"]
#![feature(custom_inner_attributes)]

extern crate wasm_bindgen;
extern crate web_sys;
#[macro_use]
extern crate serde;
extern crate js_sys;
#[macro_use]
extern crate serde_json;
extern crate serde_wasm_bindgen;

use wasm_bindgen::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsValue;
use web_sys::wasm_bindgen::JsCast;
use serde::{Serialize, Deserialize};
use js_sys::Reflect;

extern crate kay;
use kay::{ActorSystem, TypedID};

#[macro_use]
extern crate compact_macros;

extern crate cb_simulation;
pub use cb_simulation::*;

extern crate cb_util;
extern crate cb_time;
extern crate cb_planning;

use std::panic;

pub mod planning_browser;
pub mod debug;
pub mod time_browser;
pub mod households_browser;
pub mod transport_browser;
pub mod land_use_browser;
pub mod vegetation_browser;
pub mod browser_utils;

// TODO: not thread safe for now
static mut SYSTEM: *mut ActorSystem = 0 as *mut ActorSystem;

#[wasm_bindgen(start)]
pub fn start() {
    panic::set_hook(Box::new(|info| {
        web_sys::console::error_1(&JsValue::from(format!("Rust WASM error: {}", info)));
    }));

    web_sys::console::log_1(&JsValue::from_str("Before setup"));

    let window = web_sys::window().expect("no global `window` exists");
    let server_host = window.location().hostname().unwrap_or_default();

    // Use Reflect for getting properties (wasm-bindgen approach)
    let cb_network_settings_obj = Reflect::get(&window, &JsValue::from_str("cbNetworkSettings"))
        .expect("no cbNetworkSettings");

    // Get each property directly using Reflect
    let batch_message_bytes = Reflect::get(&cb_network_settings_obj, &JsValue::from_str("batchMessageBytes"))
        .map(|v| v.as_f64().unwrap_or(0.0) as usize)
        .unwrap_or(0);
    let acceptable_turn_distance = Reflect::get(&cb_network_settings_obj, &JsValue::from_str("acceptableTurnDistance"))
        .map(|v| v.as_f64().unwrap_or(0.0) as usize)
        .unwrap_or(0);
    let skip_turns_per_turn_ahead = Reflect::get(&cb_network_settings_obj, &JsValue::from_str("skipTurnsPerTurnAhead"))
        .map(|v| v.as_f64().unwrap_or(0.0) as usize)
        .unwrap_or(0);

    let mut system = kay::ActorSystem::new(kay::Networking::new(
        1,
        vec![format!("{}:{}", server_host, 9999), "ws-client".to_owned()],
        batch_message_bytes,
        acceptable_turn_distance,
        skip_turns_per_turn_ahead,
    ), kay::Tuning::default());

    setup_common(&mut system);
    debug::setup(&mut system);
    browser_utils::auto_setup(&mut system);
    planning_browser::setup(&mut system);
    transport_browser::setup(&mut system);
    time_browser::setup(&mut system);
    land_use_browser::setup(&mut system);
    households_browser::setup(&mut system);
    vegetation_browser::setup(&mut system);

    let type_id_mapping = system.get_actor_type_id_to_name_mapping();
    // Use Reflect for setting properties (wasm-bindgen approach)
    Reflect::set(&window, &JsValue::from_str("cbTypeIdMapping"), &serde_wasm_bindgen::to_value(&type_id_mapping).unwrap())
        .expect("failed to set cbTypeIdMapping");

    system.networking_connect();

    debug::spawn(&mut system.world());
    planning_browser::spawn(&mut system.world());
    transport_browser::spawn(&mut system.world());
    time_browser::spawn(&mut system.world());
    land_use_browser::spawn(&mut system.world());
    households_browser::spawn(&mut system.world());
    vegetation_browser::spawn(&mut system.world());

    system.process_all_messages();

    web_sys::console::log_1(&JsValue::from_str("After setup"));

    let mut main_loop = MainLoop { skip_turns: 0 };

    unsafe { SYSTEM = Box::into_raw(Box::new(system)) };

    main_loop.frame();
}

#[derive(Copy, Clone)]
struct MainLoop {
    skip_turns: usize,
}

impl MainLoop {
    fn frame(&mut self) {
        let system = unsafe { &mut *SYSTEM };
        let world = &mut system.world();

        system.networking_send_and_receive();

        if self.skip_turns == 0 {
            system.process_all_messages();

            browser_utils::FrameListenerID::local_broadcast(world).on_frame(world);
            system.process_all_messages();

            system.networking_send_and_receive();
            system.process_all_messages();
        }

        let networking_turns = system.networking_debug_all_n_turns();
        let queue_lengths = system.get_queue_lengths();
        let message_stats = system.get_message_statistics();

        let window = web_sys::window().expect("no global `window` exists");
        // Use Reflect for getting properties (wasm-bindgen approach)
        let cb_react_app_result = Reflect::get(&window, &JsValue::from_str("cbReactApp"));

        if let Ok(cb_react_app) = cb_react_app_result {
            if !cb_react_app.is_undefined() && !cb_react_app.is_null() {
                let react_app = cb_react_app.dyn_into::<js_sys::Object>().expect("failed to cast to Object");
                let update_obj = serde_json::json!({
                    "system": {
                        "networkingTurns": networking_turns,
                        "queueLengths": queue_lengths,
                        "messageStats": message_stats,
                    }
                });
                let update_obj = serde_wasm_bindgen::to_value(&update_obj).unwrap();

                // Use Reflect for getting properties
                let set_state_result = Reflect::get(&react_app, &JsValue::from_str("boundSetState"));
                if let Ok(set_state) = set_state_result {
                    if !set_state.is_undefined() && set_state.is_function() {
                        let set_state_fn: js_sys::Function = set_state.unchecked_into();
                        let _ = set_state_fn.call1(&react_app, &update_obj);
                    }
                }

                let on_frame_result = Reflect::get(&react_app, &JsValue::from_str("onFrame"));
                if let Ok(on_frame) = on_frame_result {
                    if !on_frame.is_undefined() && on_frame.is_function() {
                        let on_frame_fn: js_sys::Function = on_frame.unchecked_into();
                        let _ = on_frame_fn.call0(&react_app);
                    }
                }
            }
        }

        if self.skip_turns == 0 {
            system.reset_message_statistics();
        }

        let mut next = *self;

        if self.skip_turns > 0 {
            next.skip_turns -= 1;
        } else {
            let maybe_should_skip = system.networking_finish_turn();
            if let Some(should_skip) = maybe_should_skip {
                next.skip_turns = should_skip
            }
        }

        let window = web_sys::window().expect("no global `window` exists");
        let closure = Closure::once(Box::new(move || {
            next.frame();
        }) as Box<dyn FnMut()>);
        window.request_animation_frame(closure.as_ref().unchecked_ref()).expect("should register `requestAnimationFrame` OK");
        closure.forget();
    }
}

#[wasm_bindgen]
pub fn point_in_area(point: JsValue, area: JsValue) -> bool {
    use ::descartes::PointContainer;
    let point: descartes::P2 = serde_wasm_bindgen::from_value(point).unwrap();
    let area: descartes::Area = serde_wasm_bindgen::from_value(area).unwrap();
    area.contains(point)
}

#[wasm_bindgen]
pub fn point_close_to_path(
    _point: JsValue,
    _path: JsValue,
    _max_distance_right: JsValue,
    _max_distance_left: JsValue,
) -> JsValue {
    // TODO: fix descartes API migration
    JsValue::NULL
}
