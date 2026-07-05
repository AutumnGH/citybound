use kay::{World, ActorSystem, TypedID};
use wasm_bindgen::prelude::*;
use web_sys::wasm_bindgen::JsCast;
use js_sys::Reflect;
// Remove unused Object import - we'll use js_sys::Object::new() directly
use wasm_bindgen::JsValue;
use serde::{Serialize, Deserialize};
use crate::SYSTEM;

#[wasm_bindgen]
pub fn get_household_info(household_id: JsValue) {
    let household_id: ::economy::households::HouseholdID = serde_wasm_bindgen::from_value(household_id).unwrap();
    let system = unsafe { &mut *SYSTEM };
    let world = &mut system.world();
    household_id
        .get_ui_info(BrowserHouseholdUIID::local_first(world).into(), world);
}

#[derive(Compact, Clone)]
pub struct BrowserHouseholdUI {
    id: BrowserHouseholdUIID,
}

impl BrowserHouseholdUI {
    pub fn spawn(id: BrowserHouseholdUIID, _: &mut World) -> BrowserHouseholdUI {
        BrowserHouseholdUI { id }
    }
}

use economy::households::ui::{HouseholdUI, HouseholdUIID};

impl HouseholdUI for BrowserHouseholdUI {
    fn on_household_ui_info(
        &mut self,
        id: ::economy::households::HouseholdID,
        core: &::economy::households::HouseholdCore,
        _world: &mut World,
    ) {
        // TODO: horrible workaround for Compact mis-serialising the best_offer COption (probably
        // because it's inside a CDict)
        let decision_state_workaround = match core.decision_state {
            ::economy::households::DecisionState::Choosing(m, i, ref rsrc, _) => {
                ::economy::households::DecisionState::Choosing(
                    m,
                    i,
                    rsrc.clone(),
                    ::compact::CDict::new(),
                )
            }
            ref other => other.clone(),
        };

        let id_val = serde_wasm_bindgen::to_value(&id).unwrap();
        let resources_val = serde_wasm_bindgen::to_value(&core.resources).unwrap();
        let member_resources_val = serde_wasm_bindgen::to_value(&core.member_resources).unwrap();
        let member_tasks_val = serde_wasm_bindgen::to_value(&core.member_tasks).unwrap();
        let decision_state_val = serde_wasm_bindgen::to_value(&decision_state_workaround).unwrap();
        let used_offers_val = serde_wasm_bindgen::to_value(&core.used_offers).unwrap();
        let member_used_offers_val = serde_wasm_bindgen::to_value(&core.member_used_offers).unwrap();
        let provided_offers_val = serde_wasm_bindgen::to_value(&core.provided_offers).unwrap();

        // Build the update object using js_sys::Object
        let core_obj = js_sys::Object::new();
        let _ = Reflect::set(&core_obj, &JsValue::from_str("resources"), &resources_val);
        let _ = Reflect::set(&core_obj, &JsValue::from_str("member_resources"), &member_resources_val);
        let _ = Reflect::set(&core_obj, &JsValue::from_str("member_tasks"), &member_tasks_val);
        let _ = Reflect::set(&core_obj, &JsValue::from_str("decision_state"), &decision_state_val);
        let _ = Reflect::set(&core_obj, &JsValue::from_str("used_offers"), &used_offers_val);
        let _ = Reflect::set(&core_obj, &JsValue::from_str("member_used_offers"), &member_used_offers_val);
        let _ = Reflect::set(&core_obj, &JsValue::from_str("provided_offers"), &provided_offers_val);

        let set_obj = js_sys::Object::new();
        let _ = Reflect::set(&set_obj, &JsValue::from_str("core"), &core_obj);

        let id_nested_obj = js_sys::Object::new();
        let _ = Reflect::set(&id_nested_obj, &JsValue::from_str("$set"), &set_obj);

        let household_info_obj = js_sys::Object::new();
        let _ = Reflect::set(&household_info_obj, &id_val, &id_nested_obj);

        let households_obj = js_sys::Object::new();
        let _ = Reflect::set(&households_obj, &JsValue::from_str("householdInfo"), &household_info_obj);

        let update_obj = js_sys::Object::new();
        let _ = Reflect::set(&update_obj, &JsValue::from_str("households"), &households_obj);

        let window = web_sys::window().expect("no global `window` exists");
        if let Ok(react_app) = Reflect::get(&window, &JsValue::from_str("cbReactApp")) {
            if let Ok(set_state) = Reflect::get(&react_app, &JsValue::from_str("boundSetState")) {
                if set_state.is_function() {
                    let set_state_fn: js_sys::Function = js_sys::Function::unchecked_from_js(set_state);
                    let _ = set_state_fn.call1(&react_app, &update_obj);
                }
            }
        }
    }
}

mod kay_auto;
pub use self::kay_auto::*;

pub fn setup(system: &mut ActorSystem) {
    system.register::<BrowserHouseholdUI>();
    auto_setup(system);
}

pub fn spawn(world: &mut World) {
    BrowserHouseholdUIID::spawn(world);
}
