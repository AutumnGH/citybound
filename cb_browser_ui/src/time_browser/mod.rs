use kay::{World, ActorSystem, Actor, TypedID};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsValue;
use web_sys::wasm_bindgen::JsCast;
use js_sys::Reflect;
use crate::SYSTEM;
use browser_utils::{FrameListener, FrameListenerID};

use cb_time::actors::TimeID;
use cb_time::actors::ui::{TimeUI, TimeUIID};
use cb_time::units::{TimeOfDay, Instant};

#[wasm_bindgen]
pub fn set_sim_speed(new_speed: u16) {
    let system = unsafe { &mut *SYSTEM };
    let world = &mut system.world();
    TimeID::global_first(world).set_speed(new_speed, world);
}

#[derive(Compact, Clone)]
pub struct BrowserTimeUI {
    id: BrowserTimeUIID,
}

impl BrowserTimeUI {
    pub fn spawn(id: BrowserTimeUIID, _: &mut World) -> BrowserTimeUI {
        BrowserTimeUI { id }
    }
}

impl FrameListener for BrowserTimeUI {
    fn on_frame(&mut self, world: &mut World) {
        TimeID::global_first(world).get_info(self.id_as(), world);
    }
}

impl TimeUI for BrowserTimeUI {
    fn on_time_info(&mut self, current_instant: Instant, speed: u16, _world: &mut World) {
        let time_of_day = TimeOfDay::from(current_instant).hours_minutes();
        let time_val = serde_wasm_bindgen::to_value(&time_of_day).unwrap();

        // Build the update object manually using js_sys::Object
        let update_obj = js_sys::Object::new();

        // time: { ticks: { "$set": ... }, time: { "$set": ... }, speed: { "$set": ... } }
        let time_obj = js_sys::Object::new();
        Reflect::set(&time_obj, &JsValue::from_str("ticks"), &{
            let ticks_obj = js_sys::Object::new();
            Reflect::set(&ticks_obj, &JsValue::from_str("$set"), &JsValue::from_f64(current_instant.ticks() as f64));
            ticks_obj.into()
        }).unwrap();
        Reflect::set(&time_obj, &JsValue::from_str("time"), &{
            let time_set_obj = js_sys::Object::new();
            Reflect::set(&time_set_obj, &JsValue::from_str("$set"), &time_val);
            time_set_obj.into()
        }).unwrap();
        Reflect::set(&time_obj, &JsValue::from_str("speed"), &{
            let speed_obj = js_sys::Object::new();
            Reflect::set(&speed_obj, &JsValue::from_str("$set"), &JsValue::from_f64(speed as f64));
            speed_obj.into()
        }).unwrap();

        Reflect::set(&update_obj, &JsValue::from_str("time"), &time_obj).unwrap();

        let window = web_sys::window().expect("no global `window` exists");
        if let Ok(react_app) = Reflect::get(&window, &JsValue::from_str("cbReactApp")) {
            if let Ok(set_state) = Reflect::get(&react_app, &JsValue::from_str("boundSetState")) {
                if set_state.is_function() {
                    let set_state_fn = set_state.dyn_into::<js_sys::Function>().unwrap();
                    let _ = set_state_fn.call1(&react_app, &update_obj);
                }
            }
        }
    }
}

mod kay_auto;
pub use self::kay_auto::*;

pub fn setup(system: &mut ActorSystem) {
    system.register::<BrowserTimeUI>();
    auto_setup(system);
}

pub fn spawn(world: &mut World) {
    BrowserTimeUIID::spawn(world);
}
