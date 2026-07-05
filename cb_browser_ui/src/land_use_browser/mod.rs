use kay::{World, ActorSystem, TypedID};
use compact::{CVec, CHashMap, COption};
use wasm_bindgen::prelude::*;
use web_sys::wasm_bindgen::JsCast;
use js_sys::Reflect;
use wasm_bindgen::JsValue;
use js_sys::Object;
use serde::{Serialize, Deserialize};
use browser_utils::{to_js_mesh, flatten_instances};
use crate::SYSTEM;
use cb_util::config_manager::{Name, ConfigUser, ConfigUserID};
use ::std::collections::HashMap;
use ::land_use::buildings::{BuildingID, BuildingStyle};
use ::land_use::buildings::architecture::{build_building};
use ::land_use::buildings::architecture::language::ArchitectureRule;
use ::land_use::buildings::architecture::materials_and_props::{ALL_MATERIALS, ALL_PROP_TYPES};
use ::land_use::zone_planning::Lot;
use ::economy::households::HouseholdID;

#[wasm_bindgen]
pub fn get_building_info(building_id: JsValue) {
    let building_id: BuildingID = serde_wasm_bindgen::from_value(building_id).unwrap();
    let system = unsafe { &mut *SYSTEM };
    let world = &mut system.world();
    building_id
        .get_ui_info(BrowserLandUseUIID::local_first(world).into(), world);
}

#[derive(Compact, Clone)]
pub struct BrowserLandUseUI {
    id: BrowserLandUseUIID,
    architecture_rules: CHashMap<Name, ArchitectureRule>,
}

impl BrowserLandUseUI {
    pub fn spawn(id: BrowserLandUseUIID, world: &mut World) -> BrowserLandUseUI {
        {
            BuildingID::global_broadcast(world).get_render_info(id.into(), world);
        }

        let ui = BrowserLandUseUI {
            id,
            architecture_rules: CHashMap::new(),
        };
        ui.get_initial_config(world);
        ui
    }
}

impl ConfigUser<ArchitectureRule> for BrowserLandUseUI {
    fn local_cache(&mut self) -> &mut CHashMap<Name, ArchitectureRule> {
        &mut self.architecture_rules
    }

    fn on_config_change(
        &mut self,
        name: Name,
        maybe_value: &COption<ArchitectureRule>,
        world: &mut World,
    ) {
        // TODO: make this more specific
        BuildingID::global_broadcast(world).get_render_info(self.id.into(), world);

        self.apply_config_change(name, maybe_value, world);
    }
}

use land_use::ui::{LandUseUI, LandUseUIID};

impl LandUseUI for BrowserLandUseUI {
    fn on_building_constructed(
        &mut self,
        id: BuildingID,
        lot: &Lot,
        households: &CVec<HouseholdID>,
        style: BuildingStyle,
        world: &mut World,
    ) {
        let result = build_building(lot, style, &self.architecture_rules, households, world);
        match result {
            Ok(building_mesh) => {
                let mut material_updates: HashMap<String, HashMap<String, JsValue>> = HashMap::new();
                for (material, mesh) in building_mesh.meshes.into_iter() {
                    let mesh_js = to_js_mesh(&mesh);
                    let mut update_op: HashMap<String, JsValue> = HashMap::new();
                    update_op.insert("$set".to_string(), mesh_js);
                    material_updates.insert(material.to_string(), update_op);
                }

                let mut prop_updates: HashMap<String, HashMap<String, JsValue>> = HashMap::new();
                for (prop_type, instances) in building_mesh.props.into_iter() {
                    let instances_js = js_sys::Float32Array::from(flatten_instances(&instances));
                    let mut update_op: HashMap<String, JsValue> = HashMap::new();
                    update_op.insert("$set".to_string(), instances_js.into());
                    prop_updates.insert(prop_type.to_string(), update_op);
                }

                let id_val = serde_wasm_bindgen::to_value(&id).unwrap();
                let lot_center_val = serde_wasm_bindgen::to_value(&lot.center_point()).unwrap();
                let lot_area_val = serde_wasm_bindgen::to_value(&lot.area).unwrap();

                // Build update object using js_sys::Object + Reflect::set (JsValue doesn't implement Serialize)
                let update_obj = Object::new();
                let land_use_obj = Object::new();
                let rendering_obj = Object::new();

                // buildingMeshes
                let building_meshes_obj = Object::new();
                for (material, update_op) in material_updates {
                    let inner_obj = Object::new();
                    for (key, val) in update_op {
                        let _ = Reflect::set(&inner_obj, &JsValue::from_str(&key), &val);
                    }
                    let _ = Reflect::set(&building_meshes_obj, &JsValue::from_str(&material), &inner_obj);
                }
                let _ = Reflect::set(&rendering_obj, &JsValue::from_str("buildingMeshes"), &building_meshes_obj);

                // buildingProps
                let building_props_obj = Object::new();
                for (prop_type, update_op) in prop_updates {
                    let inner_obj = Object::new();
                    for (key, val) in update_op {
                        let _ = Reflect::set(&inner_obj, &JsValue::from_str(&key), &val);
                    }
                    let _ = Reflect::set(&building_props_obj, &JsValue::from_str(&prop_type), &inner_obj);
                }
                let _ = Reflect::set(&rendering_obj, &JsValue::from_str("buildingProps"), &building_props_obj);

                let _ = Reflect::set(&land_use_obj, &JsValue::from_str("rendering"), &rendering_obj);
                let _ = Reflect::set(&update_obj, &JsValue::from_str("landUse"), &land_use_obj);

                // households
                let households_obj = Object::new();

                // buildingPositions
                let building_positions_obj = Object::new();
                let building_positions_inner = Object::new();
                let _ = Reflect::set(&building_positions_inner, &JsValue::from_str("$set"), &lot_center_val);
                let _ = Reflect::set(&building_positions_obj, &id_val, &building_positions_inner);
                let _ = Reflect::set(&households_obj, &JsValue::from_str("buildingPositions"), &building_positions_obj);

                // buildingShapes
                let building_shapes_obj = Object::new();
                let building_shapes_inner = Object::new();
                let _ = Reflect::set(&building_shapes_inner, &JsValue::from_str("$set"), &lot_area_val);
                let _ = Reflect::set(&building_shapes_obj, &id_val, &building_shapes_inner);
                let _ = Reflect::set(&households_obj, &JsValue::from_str("buildingShapes"), &building_shapes_obj);

                let _ = Reflect::set(&update_obj, &JsValue::from_str("households"), &households_obj);

                let window = web_sys::window().expect("no global `window` exists");
                if let Ok(react_app) = Reflect::get(&window, &JsValue::from_str("cbReactApp")) {
                    if let Ok(set_state) = Reflect::get(&react_app, &JsValue::from_str("boundSetState")) {
                        if let Ok(set_state_fn) = set_state.dyn_into::<js_sys::Function>() {
                            let _ = set_state_fn.call1(&react_app, &update_obj);
                        }
                    }
                }
            }
            Err(reason) => {
                web_sys::console::error_1(&JsValue::from_str(&format!("Building geometry generation error: {:?}", reason)));
            }
        };
    }

    fn on_building_destructed(&mut self, id: BuildingID, _world: &mut World) {
        let id_str = id.as_raw_string();
        let mut unset_op: HashMap<String, JsValue> = HashMap::new();
        let unset_arr = js_sys::Array::new();
        unset_arr.push(&JsValue::from_str(&id_str));
        unset_op.insert("$unset".to_string(), unset_arr.into());

        let mut material_unsets: HashMap<String, HashMap<String, JsValue>> = HashMap::new();
        for material in ALL_MATERIALS.iter() {
            material_unsets.insert(material.to_string(), unset_op.clone());
        }

        let mut prop_unsets: HashMap<String, HashMap<String, JsValue>> = HashMap::new();
        for prop_type in ALL_PROP_TYPES.iter() {
            prop_unsets.insert(prop_type.to_string(), unset_op.clone());
        }

        let id_val = serde_wasm_bindgen::to_value(&id).unwrap();

        // Build update object using js_sys::Object + Reflect::set (JsValue doesn't implement Serialize)
        let update_obj = Object::new();
        let land_use_obj = Object::new();
        let rendering_obj = Object::new();

        // buildingMeshes
        let building_meshes_obj = Object::new();
        for (material, unset_op) in material_unsets {
            let inner_obj = Object::new();
            for (key, val) in unset_op {
                let _ = Reflect::set(&inner_obj, &JsValue::from_str(&key), &val);
            }
            let _ = Reflect::set(&building_meshes_obj, &JsValue::from_str(&material), &inner_obj);
        }
        let _ = Reflect::set(&rendering_obj, &JsValue::from_str("buildingMeshes"), &building_meshes_obj);

        // buildingProps
        let building_props_obj = Object::new();
        for (prop_type, unset_op) in prop_unsets {
            let inner_obj = Object::new();
            for (key, val) in unset_op {
                let _ = Reflect::set(&inner_obj, &JsValue::from_str(&key), &val);
            }
            let _ = Reflect::set(&building_props_obj, &JsValue::from_str(&prop_type), &inner_obj);
        }
        let _ = Reflect::set(&rendering_obj, &JsValue::from_str("buildingProps"), &building_props_obj);

        let _ = Reflect::set(&land_use_obj, &JsValue::from_str("rendering"), &rendering_obj);
        let _ = Reflect::set(&update_obj, &JsValue::from_str("landUse"), &land_use_obj);

        // households
        let households_obj = Object::new();
        let building_positions_obj = Object::new();
        let building_positions_inner = Object::new();
        let unset_arr = js_sys::Array::new();
        unset_arr.push(&id_val);
        let _ = Reflect::set(&building_positions_inner, &JsValue::from_str("$unset"), &unset_arr);
        let _ = Reflect::set(&building_positions_obj, &JsValue::from_str("buildingPositions"), &building_positions_inner);
        let _ = Reflect::set(&households_obj, &JsValue::from_str("buildingPositions"), &building_positions_obj);
        let _ = Reflect::set(&update_obj, &JsValue::from_str("households"), &households_obj);

        let window = web_sys::window().expect("no global `window` exists");
        if let Ok(react_app) = Reflect::get(&window, &JsValue::from_str("cbReactApp")) {
            if let Ok(set_state) = Reflect::get(&react_app, &JsValue::from_str("boundSetState")) {
                if let Ok(set_state_fn) = set_state.dyn_into::<js_sys::Function>() {
                    let _ = set_state_fn.call1(&react_app, &update_obj);
                }
            }
        }
    }

    fn on_building_ui_info(
        &mut self,
        _id: BuildingID,
        style: BuildingStyle,
        households: &CVec<HouseholdID>,
        _world: &mut World,
    ) {
        let households_val = serde_wasm_bindgen::to_value(households).unwrap();
        let style_val = serde_wasm_bindgen::to_value(&style).unwrap();

        // Build update object using js_sys::Object + Reflect::set (JsValue doesn't implement Serialize)
        let update_obj = Object::new();
        let households_obj = Object::new();
        let inspected_building_state_obj = Object::new();
        let set_obj = Object::new();
        let _ = Reflect::set(&set_obj, &JsValue::from_str("households"), &households_val);
        let _ = Reflect::set(&set_obj, &JsValue::from_str("style"), &style_val);
        let _ = Reflect::set(&inspected_building_state_obj, &JsValue::from_str("$set"), &set_obj);
        let _ = Reflect::set(&households_obj, &JsValue::from_str("inspectedBuildingState"), &inspected_building_state_obj);
        let _ = Reflect::set(&update_obj, &JsValue::from_str("households"), &households_obj);

        let window = web_sys::window().expect("no global `window` exists");
        if let Ok(react_app) = Reflect::get(&window, &JsValue::from_str("cbReactApp")) {
            if let Ok(set_state) = Reflect::get(&react_app, &JsValue::from_str("boundSetState")) {
                if let Ok(set_state_fn) = set_state.dyn_into::<js_sys::Function>() {
                    let _ = set_state_fn.call1(&react_app, &update_obj);
                }
            }
        }
    }
}

mod kay_auto;
pub use self::kay_auto::*;

pub fn setup(system: &mut ActorSystem) {
    system.register::<BrowserLandUseUI>();
    auto_setup(system);
}

pub fn spawn(world: &mut World) {
    BrowserLandUseUIID::spawn(world);
}
