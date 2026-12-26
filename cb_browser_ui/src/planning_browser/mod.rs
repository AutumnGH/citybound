use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::*;
use web_sys::wasm_bindgen::JsCast;
use js_sys::Reflect;
use serde::{Serialize, Deserialize};
use serde_json;
use serde_wasm_bindgen;
use kay::{World, Actor, External, ActorSystem, TypedID};
use compact::{CHashMap};
use std::collections::HashMap;
use descartes::{LinePath, P2, EditArcLinePath, ResolutionStrategy, Closedness};
use michelangelo::{MeshGrouper};
use cb_planning::{
    Project, GestureID, PrototypeID, PlanHistory, PlanResult, PlanHistoryUpdate, ProjectUpdate,
    PlanResultUpdate, ActionGroups,
};
use cb_planning::plan_manager::ProjectID;
use cb_planning::plan_manager::ui::{PlanningUI, PlanningUIID};
use planning::{CBPlanningLogic, CBPlanManagerID, CBGestureIntent, CBPrototypeKind};
use land_use::zone_planning::{LandUse, LAND_USES, ZoneIntent, ZoneConfig};
use browser_utils::{updated_groups_to_js, to_js_mesh, FrameListener, FrameListenerID};
use crate::SYSTEM;

#[wasm_bindgen]
pub fn start_new_gesture(
    project_id: JsValue,
    gesture_id: JsValue,
    intent: JsValue,
) {
    let project_id: ProjectID = serde_wasm_bindgen::from_value(project_id).unwrap();
    let gesture_id: GestureID = serde_wasm_bindgen::from_value(gesture_id).unwrap();
    let intent: CBGestureIntent = serde_wasm_bindgen::from_value(intent).unwrap();

    let system = unsafe { &mut *SYSTEM };
    let world = &mut system.world();
    CBPlanManagerID::global_first(world).start_new_gesture(
        project_id,
        gesture_id,
        intent,
        world,
    )
}

use descartes::{Corner};

#[wasm_bindgen]
pub fn with_control_point_added(
    intent: JsValue,
    point: JsValue,
    add_to_end: bool,
) -> JsValue {
    let intent: CBGestureIntent = serde_wasm_bindgen::from_value(intent).unwrap();
    let point: P2 = serde_wasm_bindgen::from_value(point).unwrap();

    let result = match intent {
        CBGestureIntent::Road(road_intent) => CBGestureIntent::Road(RoadIntent {
            path: road_intent
                .path
                .with_corner_added(add_to_end, Corner::new(point, None, None)),
            ..road_intent
        }),
        CBGestureIntent::Zone(zone_intent) => CBGestureIntent::Zone(ZoneIntent {
            boundary: zone_intent
                .boundary
                .with_corner_added(add_to_end, Corner::new(point, None, None)),
            ..zone_intent
        }),
        other => other,
    };

    serde_wasm_bindgen::to_value(&result).unwrap()
}

#[wasm_bindgen]
pub fn set_intent(
    project_id: JsValue,
    gesture_id: JsValue,
    intent: JsValue,
    commit: bool,
) {
    let project_id: ProjectID = serde_wasm_bindgen::from_value(project_id).unwrap();
    let gesture_id: GestureID = serde_wasm_bindgen::from_value(gesture_id).unwrap();
    let intent: CBGestureIntent = serde_wasm_bindgen::from_value(intent).unwrap();

    let system = unsafe { &mut *SYSTEM };
    let world = &mut system.world();
    CBPlanManagerID::global_first(world).set_intent(
        project_id,
        gesture_id,
        intent,
        commit,
        world,
    )
}

#[wasm_bindgen]
pub fn split_gesture(
    project_id: JsValue,
    gesture_id: JsValue,
    point: JsValue,
    done_splitting: bool,
) {
    let project_id: ProjectID = serde_wasm_bindgen::from_value(project_id).unwrap();
    let gesture_id: GestureID = serde_wasm_bindgen::from_value(gesture_id).unwrap();
    let point: P2 = serde_wasm_bindgen::from_value(point).unwrap();
    let system = unsafe { &mut *SYSTEM };
    let world = &mut system.world();
    CBPlanManagerID::global_first(world).split_gesture(
        project_id,
        gesture_id,
        point,
        done_splitting,
        world,
    )
}

#[wasm_bindgen]
pub fn undo(project_id: JsValue) {
    let project_id: ProjectID = serde_wasm_bindgen::from_value(project_id).unwrap();
    let system = unsafe { &mut *SYSTEM };
    let world = &mut system.world();
    CBPlanManagerID::global_first(world).undo(project_id, world)
}

#[wasm_bindgen]
pub fn redo(project_id: JsValue) {
    let project_id: ProjectID = serde_wasm_bindgen::from_value(project_id).unwrap();
    let system = unsafe { &mut *SYSTEM };
    let world = &mut system.world();
    CBPlanManagerID::global_first(world).redo(project_id, world)
}

#[wasm_bindgen]
pub fn implement_project(project_id: JsValue) {
    let project_id: ProjectID = serde_wasm_bindgen::from_value(project_id).unwrap();
    let system = unsafe { &mut *SYSTEM };
    let world = &mut system.world();
    CBPlanManagerID::global_first(world).implement(project_id, world);
}

#[wasm_bindgen]
pub fn start_new_project(project_id: JsValue) {
    let project_id: ProjectID = serde_wasm_bindgen::from_value(project_id).unwrap();
    let system = unsafe { &mut *SYSTEM };
    let world = &mut system.world();
    CBPlanManagerID::global_first(world).start_new_project(project_id, world);
}

use transport::transport_planning::{RoadIntent, RoadLaneConfig};

#[wasm_bindgen]
pub fn new_road_intent(n_lanes_forward: usize, n_lanes_backward: usize) -> JsValue {
    let intent = RoadIntent::new(
        vec![],
        RoadLaneConfig {
            n_lanes_forward: n_lanes_forward as u8,
            n_lanes_backward: n_lanes_backward as u8,
        },
    );
    serde_wasm_bindgen::to_value(&intent).unwrap()
}

#[wasm_bindgen]
pub fn new_zone_intent(new_land_use: JsValue) -> JsValue {
    let new_land_use: LandUse = serde_wasm_bindgen::from_value(new_land_use).unwrap();
    let intent = ZoneIntent {
        boundary: EditArcLinePath::new(
            vec![],
            ResolutionStrategy::AssumeLines,
            Closedness::AlwaysClosed,
        ),
        config: ZoneConfig {
            land_use: new_land_use,
            max_height: None,
            set_back: None,
        },
    };
    serde_wasm_bindgen::to_value(&intent).unwrap()
}

#[derive(Compact, Clone)]
pub struct BrowserPlanningUI {
    id: BrowserPlanningUIID,
    state: External<BrowserPlanningUINonPersistedState>,
}

impl ::std::ops::Deref for BrowserPlanningUI {
    type Target = BrowserPlanningUINonPersistedState;

    fn deref(&self) -> &BrowserPlanningUINonPersistedState {
        &self.state
    }
}

impl ::std::ops::DerefMut for BrowserPlanningUI {
    fn deref_mut(&mut self) -> &mut BrowserPlanningUINonPersistedState {
        &mut self.state
    }
}

pub struct BrowserPlanningUINonPersistedState {
    // TODO: replace these with only known states and store them in JS only
    master_plan: PlanHistory<CBGestureIntent>,
    projects: HashMap<ProjectID, Project<CBGestureIntent>>,
    result_preview: PlanResult<CBPrototypeKind>,
    actions_preview: ActionGroups,
    awaiting_preview_update: bool,

    // planning geometry
    lanes_to_construct_grouper: MeshGrouper<PrototypeID>,
    lanes_to_construct_marker_grouper: MeshGrouper<PrototypeID>,
    lanes_to_construct_marker_gaps_grouper: MeshGrouper<PrototypeID>,
    zone_groupers: HashMap<LandUse, MeshGrouper<PrototypeID>>,
    zone_outline_groupers: HashMap<LandUse, MeshGrouper<PrototypeID>>,
    building_outlines_grouper: MeshGrouper<PrototypeID>,
}

use descartes::ArcLinePath;
use michelangelo::{Mesh};
use dimensions::CONTROL_POINT_HANDLE_RADIUS;

pub fn static_meshes() -> Vec<(&'static str, Mesh)> {
    let dot_mesh = Mesh::from_path_as_band(
        &ArcLinePath::circle(P2::new(0.0, 0.0), CONTROL_POINT_HANDLE_RADIUS)
            .unwrap()
            .to_line_path(),
        0.3,
        0.2,
    );

    let split_mesh = Mesh::from_path_as_band(
        &LinePath::new(vec![P2::new(0.0, -10.0), P2::new(0.0, 10.0)].into()).unwrap(),
        0.3,
        0.2,
    );

    let change_n_lanes_mesh = Mesh::from_path_as_band(
        &LinePath::new(vec![P2::new(-3.0, 0.0), P2::new(3.0, 0.0)].into()).unwrap(),
        0.3,
        0.2,
    );

    vec![
        ("GestureDot", dot_mesh),
        ("GestureSplit", split_mesh),
        ("GestureChangeNLanes", change_n_lanes_mesh),
    ]
}

impl BrowserPlanningUI {
    pub fn spawn(id: BrowserPlanningUIID, _world: &mut World) -> BrowserPlanningUI {
        {
            for (name, mesh) in static_meshes() {
                let mesh_js = to_js_mesh(&mesh);

                // Build the update object manually since mesh_js is JsValue
                let static_meshes_obj = js_sys::Object::new();
                let mesh_set_obj = js_sys::Object::new();
                Reflect::set(&mesh_set_obj, &JsValue::from_str("$set"), &mesh_js).unwrap();
                Reflect::set(&static_meshes_obj, &JsValue::from_str(name), &mesh_set_obj).unwrap();

                let rendering_obj = js_sys::Object::new();
                Reflect::set(&rendering_obj, &JsValue::from_str("staticMeshes"), &static_meshes_obj).unwrap();

                let planning_obj = js_sys::Object::new();
                Reflect::set(&planning_obj, &JsValue::from_str("rendering"), &rendering_obj).unwrap();

                let update_obj = js_sys::Object::new();
                Reflect::set(&update_obj, &JsValue::from_str("planning"), &planning_obj).unwrap();

                let window = web_sys::window().expect("no global `window` exists");
                let cb_react_app_result = Reflect::get(&window, &JsValue::from_str("cbReactApp"));
                if let Ok(react_app) = cb_react_app_result {
                    let set_state_result = Reflect::get(&react_app, &JsValue::from_str("boundSetState"));
                    if let Ok(set_state) = set_state_result {
                        if set_state.is_function() {
                            let set_state_fn: js_sys::Function = set_state.dyn_into().unwrap();
                            let _ = set_state_fn.call1(&react_app, &update_obj);
                        }
                    }
                }
            }
        }

        BrowserPlanningUI {
            id,
            state: External::new(BrowserPlanningUINonPersistedState {
                master_plan: PlanHistory::new(),
                projects: HashMap::new(),
                result_preview: PlanResult::new(),
                actions_preview: ActionGroups::new(),
                awaiting_preview_update: false,
                lanes_to_construct_grouper: MeshGrouper::new(50000),
                lanes_to_construct_marker_grouper: MeshGrouper::new(50000),
                lanes_to_construct_marker_gaps_grouper: MeshGrouper::new(50000),
                zone_groupers: LAND_USES
                    .iter()
                    .map(|land_use| (*land_use, MeshGrouper::new(50000)))
                    .collect(),
                zone_outline_groupers: LAND_USES
                    .iter()
                    .map(|land_use| (*land_use, MeshGrouper::new(50000)))
                    .collect(),
                building_outlines_grouper: MeshGrouper::new(50000),
            }),
        }
    }
}

impl FrameListener for BrowserPlanningUI {
    fn on_frame(&mut self, world: &mut World) {
        CBPlanManagerID::global_first(world).get_all_plans(
            self.id_as(),
            self.master_plan.as_known_state(),
            self.projects
                .iter()
                .map(|(project_id, project)| (*project_id, project.as_known_state()))
                .collect(),
            world,
        );

        let window = web_sys::window().expect("no global `window` exists");
        let cb_react_app = Reflect::get(&window, &JsValue::from_str("cbReactApp")).expect("no cbReactApp");

        let state = Reflect::get(&cb_react_app, &JsValue::from_str("state")).ok();
        let ui_mode = state.as_ref()
            .and_then(|s| Reflect::get(s, &JsValue::from_str("uiMode")).ok())
            .and_then(|v| v.as_string())
            .unwrap_or_default();

        let current_project = state.as_ref()
            .and_then(|s| Reflect::get(s, &JsValue::from_str("planning")).ok())
            .and_then(|p| Reflect::get(&p, &JsValue::from_str("currentProject")).ok());

        if ui_mode == "planning" {
            if let Some(current_project_js) = current_project {
                if !self.awaiting_preview_update {
                    if let Ok(current_project_id) = serde_wasm_bindgen::from_value::<ProjectID>(current_project_js) {
                        CBPlanManagerID::global_first(world).get_project_preview_update(
                            self.id_as(),
                            current_project_id,
                            self.result_preview.as_known_state(),
                            world,
                        );
                        self.awaiting_preview_update = true;
                    }
                }
            }
        }
    }
}

impl PlanningUI<CBPlanningLogic> for BrowserPlanningUI {
    fn on_plans_update(
        &mut self,
        master_update: &PlanHistoryUpdate<CBGestureIntent>,
        project_updates: &CHashMap<ProjectID, ProjectUpdate<CBGestureIntent>>,
        _world: &mut World,
    ) {
        if !master_update.is_empty() {
            self.master_plan.apply_update(master_update);

            let update_obj = serde_json::json!({
                "planning": {
                    "master": { "$set": self.master_plan }
                }
            });
            let update_obj = serde_wasm_bindgen::to_value(&update_obj).unwrap();

            let window = web_sys::window().expect("no global `window` exists");
            let cb_react_app_result = Reflect::get(&window, &JsValue::from_str("cbReactApp"));
            if let Ok(react_app) = cb_react_app_result {
                let set_state_result = Reflect::get(&react_app, &JsValue::from_str("boundSetState"));
                if let Ok(set_state) = set_state_result {
                    if set_state.is_function() {
                        let set_state_fn: js_sys::Function = set_state.dyn_into().unwrap();
                        let _ = set_state_fn.call1(&react_app, &update_obj);
                    }
                }
            }
            web_sys::console::log_1(&JsValue::from_str("Got master plan update"));
        }

        for (project_id, project_update) in project_updates.pairs() {
            match project_update {
                ProjectUpdate::None => {}
                ProjectUpdate::ChangedOngoing(new_ongoing) => {
                    // Build the update object manually since project_id is a JsValue type
                    let project_id_val = serde_wasm_bindgen::to_value(project_id).unwrap();
                    let ongoing_val = serde_wasm_bindgen::to_value(new_ongoing).unwrap();

                    let project_update = js_sys::Object::new();
                    Reflect::set(&project_update, &JsValue::from_str("$set"), &ongoing_val).unwrap();

                    let projects_update = js_sys::Object::new();
                    Reflect::set(&projects_update, &project_id_val, &project_update).unwrap();

                    let planning_update = js_sys::Object::new();
                    Reflect::set(&planning_update, &JsValue::from_str("projects"), &projects_update).unwrap();

                    let update_obj = js_sys::Object::new();
                    Reflect::set(&update_obj, &JsValue::from_str("planning"), &planning_update).unwrap();

                    let window = web_sys::window().expect("no global `window` exists");
                    let cb_react_app_result = Reflect::get(&window, &JsValue::from_str("cbReactApp"));
                    if let Ok(react_app) = cb_react_app_result {
                        let set_state_result = Reflect::get(&react_app, &JsValue::from_str("boundSetState"));
                        if let Ok(set_state) = set_state_result {
                            if set_state.is_function() {
                                let set_state_fn: js_sys::Function = set_state.dyn_into().unwrap();
                                let _ = set_state_fn.call1(&react_app, &update_obj);
                            }
                        }
                    }
                    web_sys::console::log_1(&JsValue::from_str("Changed ongoing project"));

                    self.projects
                        .get_mut(project_id)
                        .expect("Should already have project")
                        .set_ongoing_step(new_ongoing.clone());
                }
                ProjectUpdate::ChangedCompletely(new_project) => {
                    // Build the update object manually since project_id is a JsValue type
                    let project_id_val = serde_wasm_bindgen::to_value(project_id).unwrap();
                    let project_val = serde_wasm_bindgen::to_value(new_project).unwrap();

                    let project_update = js_sys::Object::new();
                    Reflect::set(&project_update, &JsValue::from_str("$set"), &project_val).unwrap();

                    let projects_update = js_sys::Object::new();
                    Reflect::set(&projects_update, &project_id_val, &project_update).unwrap();

                    let planning_update = js_sys::Object::new();
                    Reflect::set(&planning_update, &JsValue::from_str("projects"), &projects_update).unwrap();

                    let update_obj = js_sys::Object::new();
                    Reflect::set(&update_obj, &JsValue::from_str("planning"), &planning_update).unwrap();

                    let window = web_sys::window().expect("no global `window` exists");
                    let cb_react_app_result = Reflect::get(&window, &JsValue::from_str("cbReactApp"));
                    if let Ok(react_app) = cb_react_app_result {
                        let set_state_result = Reflect::get(&react_app, &JsValue::from_str("boundSetState"));
                        if let Ok(set_state) = set_state_result {
                            if set_state.is_function() {
                                let set_state_fn: js_sys::Function = set_state.dyn_into().unwrap();
                                let _ = set_state_fn.call1(&react_app, &update_obj);
                            }
                        }
                    }
                    web_sys::console::log_1(&JsValue::from_str("Replaced ongoing project"));
                    self.projects.insert(*project_id, new_project.clone());
                }
                ProjectUpdate::Removed => {
                    let project_id_val = serde_wasm_bindgen::to_value(project_id).unwrap();
                    let unset_arr = js_sys::Array::new();
                    unset_arr.push(&project_id_val);

                    // Build the update object manually since we need to use JsValue in the structure
                    let projects_update = js_sys::Object::new();
                    Reflect::set(&projects_update, &JsValue::from_str("$unset"), &unset_arr).unwrap();

                    let planning_update = js_sys::Object::new();
                    Reflect::set(&planning_update, &JsValue::from_str("projects"), &projects_update).unwrap();

                    let update_obj = js_sys::Object::new();
                    Reflect::set(&update_obj, &JsValue::from_str("planning"), &planning_update).unwrap();

                    let window = web_sys::window().expect("no global `window` exists");
                    let cb_react_app_result = Reflect::get(&window, &JsValue::from_str("cbReactApp"));
                    if let Ok(react_app) = cb_react_app_result {
                        let set_state_result = Reflect::get(&react_app, &JsValue::from_str("boundSetState"));
                        if let Ok(set_state) = set_state_result {
                            if set_state.is_function() {
                                let set_state_fn: js_sys::Function = set_state.dyn_into().unwrap();
                                let _ = set_state_fn.call1(&react_app, &update_obj);
                            }
                        }
                    }
                    web_sys::console::log_1(&JsValue::from_str("Removed ongoing project"));
                    self.projects.remove(project_id);
                }
            }
        }
    }

    fn on_project_preview_update(
        &mut self,
        _project_id: ProjectID,
        effective_history: &PlanHistory<CBGestureIntent>,
        result_update: &PlanResultUpdate<CBPrototypeKind>,
        new_actions: &ActionGroups,
        _world: &mut World,
    ) {
        use transport::transport_planning::{
            RoadPrototype, LanePrototype, SwitchLanePrototype, IntersectionPrototype,
        };
        use transport::ui::{lane_mesh, marker_mesh, switch_marker_gap_mesh};
        use land_use::zone_planning::{LotPrototype, LotOccupancy};

        let mut lanes_to_construct_add = Vec::new();
        let mut lanes_to_construct_rem = Vec::new();

        let mut lanes_to_construct_marker_add = Vec::new();
        let mut lanes_to_construct_marker_rem = Vec::new();

        let mut lanes_to_construct_marker_gaps_add = Vec::new();
        let mut lanes_to_construct_marker_gaps_rem = Vec::new();

        let mut zones_add: HashMap<LandUse, _> = LAND_USES
            .iter()
            .map(|land_use| (*land_use, Vec::new()))
            .collect();
        let mut zones_rem: HashMap<LandUse, _> = LAND_USES
            .iter()
            .map(|land_use| (*land_use, Vec::new()))
            .collect();

        let mut zone_outlines_add: HashMap<LandUse, _> = LAND_USES
            .iter()
            .map(|land_use| (*land_use, Vec::new()))
            .collect();
        let mut zone_outlines_rem: HashMap<LandUse, _> = LAND_USES
            .iter()
            .map(|land_use| (*land_use, Vec::new()))
            .collect();

        let mut building_outlines_add = Vec::new();
        let mut building_outlines_rem = Vec::new();

        for prototype_id in &result_update.prototypes_to_drop {
            let prototype = self
                .result_preview
                .prototypes
                .get(*prototype_id)
                .expect("Should have prototype about to be dropped");

            let corresponding_action = self.actions_preview.corresponding_action(*prototype_id);
            match prototype.kind {
                CBPrototypeKind::Road(RoadPrototype::Lane(_)) => match corresponding_action {
                    Some(ref action) if action.is_construct() => {
                        lanes_to_construct_rem.push(*prototype_id);
                        lanes_to_construct_marker_rem.push(*prototype_id);
                    }
                    _ => {}
                },
                CBPrototypeKind::Road(RoadPrototype::SwitchLane(_)) => match corresponding_action {
                    Some(ref action) if action.is_construct() => {
                        lanes_to_construct_marker_gaps_rem.push(*prototype_id);
                    }
                    _ => {}
                },
                CBPrototypeKind::Road(RoadPrototype::Intersection(_)) => match corresponding_action
                {
                    Some(ref action) if action.is_construct() => {
                        lanes_to_construct_rem.push(*prototype_id);
                    }
                    _ => {}
                },
                CBPrototypeKind::Lot(LotPrototype {
                    ref lot, occupancy, ..
                }) => {
                    if let LotOccupancy::Occupied(_) = occupancy {
                        building_outlines_rem.push(*prototype_id)
                    }
                    for config in &lot.zone_configs {
                        zones_rem
                            .get_mut(&config.land_use)
                            .expect("Should have land use to update removes")
                            .push(*prototype_id);
                        zone_outlines_rem
                            .get_mut(&config.land_use)
                            .expect("Should have land use to update removes")
                            .push(*prototype_id);
                    }
                }
                _ => {}
            }
        }

        for new_prototype in &result_update.new_prototypes {
            let corresponding_action = new_actions.corresponding_action(new_prototype.id);
            match new_prototype.kind {
                CBPrototypeKind::Road(RoadPrototype::Lane(LanePrototype(ref lane_path, _))) => {
                    match corresponding_action {
                        Some(ref action) if action.is_construct() => {
                            lanes_to_construct_add.push((new_prototype.id, lane_mesh(lane_path)));
                            let marker = marker_mesh(lane_path);
                            lanes_to_construct_marker_add
                                .push((new_prototype.id, marker.0 + marker.1));
                        }
                        _ => {}
                    }
                }
                CBPrototypeKind::Road(RoadPrototype::SwitchLane(SwitchLanePrototype(
                    ref lane_path,
                ))) => match corresponding_action {
                    Some(ref action) if action.is_construct() => {
                        lanes_to_construct_marker_gaps_add
                            .push((new_prototype.id, switch_marker_gap_mesh(lane_path)));
                    }
                    _ => {}
                },
                CBPrototypeKind::Road(RoadPrototype::Intersection(IntersectionPrototype {
                    ref connecting_lanes,
                    ..
                })) => match corresponding_action {
                    Some(ref action) if action.is_construct() => {
                        let mut intersection_mesh = Mesh::empty();
                        for &LanePrototype(ref lane_path, _) in
                            connecting_lanes.values().flat_map(|lanes| lanes)
                        {
                            intersection_mesh += lane_mesh(lane_path);
                        }
                        lanes_to_construct_add.push((new_prototype.id, intersection_mesh))
                    }
                    _ => {}
                },
                CBPrototypeKind::Lot(LotPrototype {
                    ref lot, occupancy, ..
                }) => {
                    let mesh = Mesh::from_area(&lot.area);
                    let outline_mesh = Mesh::from_path_as_band_asymmetric(
                        lot.area.primitives[0].boundary.path(),
                        1.5,
                        -0.5,
                        0.0,
                    );
                    if let LotOccupancy::Occupied(_) = occupancy {
                        let thin_outline_mesh = Mesh::from_path_as_band_asymmetric(
                            lot.area.primitives[0].boundary.path(),
                            0.75,
                            -0.25,
                            0.0,
                        );
                        building_outlines_add.push((new_prototype.id, thin_outline_mesh))
                    }
                    for config in &lot.zone_configs {
                        zones_add
                            .get_mut(&config.land_use)
                            .expect("Should have land use to update adds")
                            .push((new_prototype.id, mesh.clone()));
                        zone_outlines_add
                            .get_mut(&config.land_use)
                            .expect("Should have land use to update adds")
                            .push((new_prototype.id, outline_mesh.clone()));
                    }
                }
                _ => {}
            }
        }

        let updated_lanes_to_construct_groups = self
            .lanes_to_construct_grouper
            .update(lanes_to_construct_rem, lanes_to_construct_add);

        let updated_lanes_to_construct_marker_groups = self
            .lanes_to_construct_marker_grouper
            .update(lanes_to_construct_marker_rem, lanes_to_construct_marker_add);

        let updated_lanes_to_construct_marker_gaps_groups =
            self.lanes_to_construct_marker_gaps_grouper.update(
                lanes_to_construct_marker_gaps_rem,
                lanes_to_construct_marker_gaps_add,
            );

        let mut updated_zones_all_groups: HashMap<String, HashMap<String, JsValue>> = HashMap::new();
        for (land_use, grouper) in self.zone_groupers.iter_mut() {
            let rem = zones_rem
                .remove(land_use)
                .expect("Should have land use removes");
            let add = zones_add
                .remove(land_use)
                .expect("Should have land use adds");
            let updated_groups_js = updated_groups_to_js(grouper.update(rem, add));
            let mut add_op: HashMap<String, JsValue> = HashMap::new();
            add_op.insert("$add".to_string(), updated_groups_js);
            updated_zones_all_groups.insert(land_use.to_string(), add_op);
        }

        let mut updated_zones_all_outline_groups: HashMap<String, HashMap<String, JsValue>> = HashMap::new();
        for (land_use, grouper) in self.zone_outline_groupers.iter_mut() {
            let rem = zone_outlines_rem
                .remove(land_use)
                .expect("Should have land use removes");
            let add = zone_outlines_add
                .remove(land_use)
                .expect("Should have land use adds");
            let updated_groups_js = updated_groups_to_js(grouper.update(rem, add));
            let mut add_op: HashMap<String, JsValue> = HashMap::new();
            add_op.insert("$add".to_string(), updated_groups_js);
            updated_zones_all_outline_groups.insert(land_use.to_string(), add_op);
        }

        let updated_building_outlines_groups = self
            .building_outlines_grouper
            .update(building_outlines_rem, building_outlines_add);

        #[derive(Serialize, Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct RoadInfo {
            center_line: LinePath,
            outline: LinePath,
            n_lanes_forward: usize,
            n_lanes_backward: usize,
        }

        let road_infos: HashMap<GestureID, RoadInfo> =
            ::transport::transport_planning::gesture_intent_smooth_paths(effective_history)
                .into_iter()
                .map(|(gesture_id, _, road_intent, path)| {
                    (
                        gesture_id,
                        RoadInfo {
                            outline: ::descartes::Band::new_asymmetric(
                                path.clone(),
                                f32::from(road_intent.n_lanes_backward)
                                    * ::dimensions::LANE_DISTANCE
                                    + 0.4 * ::dimensions::LANE_DISTANCE,
                                f32::from(road_intent.n_lanes_forward)
                                    * ::dimensions::LANE_DISTANCE
                                    + 0.4 * ::dimensions::LANE_DISTANCE,
                            )
                            .outline()
                            .0,
                            center_line: path,
                            n_lanes_forward: road_intent.n_lanes_forward as usize,
                            n_lanes_backward: road_intent.n_lanes_backward as usize,
                        },
                    )
                })
                .collect();

        let road_infos_val = serde_wasm_bindgen::to_value(&road_infos).unwrap();

        // Build the update object manually since we have JsValue fields
        let update_obj = js_sys::Object::new();

        let planning_obj = js_sys::Object::new();
        let rendering_obj = js_sys::Object::new();
        let current_preview_obj = js_sys::Object::new();

        // Set lanesToConstructGroups
        let lanes_groups_obj = js_sys::Object::new();
        Reflect::set(&lanes_groups_obj, &JsValue::from_str("$add"), &updated_groups_to_js(updated_lanes_to_construct_groups)).unwrap();
        Reflect::set(&current_preview_obj, &JsValue::from_str("lanesToConstructGroups"), &lanes_groups_obj).unwrap();

        // Set lanesToConstructMarkerGroups
        let lanes_marker_groups_obj = js_sys::Object::new();
        Reflect::set(&lanes_marker_groups_obj, &JsValue::from_str("$add"), &updated_groups_to_js(updated_lanes_to_construct_marker_groups)).unwrap();
        Reflect::set(&current_preview_obj, &JsValue::from_str("lanesToConstructMarkerGroups"), &lanes_marker_groups_obj).unwrap();

        // Set lanesToConstructMarkerGapsGroups
        let lanes_marker_gaps_groups_obj = js_sys::Object::new();
        Reflect::set(&lanes_marker_gaps_groups_obj, &JsValue::from_str("$add"), &updated_groups_to_js(updated_lanes_to_construct_marker_gaps_groups)).unwrap();
        Reflect::set(&current_preview_obj, &JsValue::from_str("lanesToConstructMarkerGapsGroups"), &lanes_marker_gaps_groups_obj).unwrap();

        // Set zoneGroups
        let zone_groups_obj = js_sys::Object::new();
        for (land_use, add_op) in updated_zones_all_groups.iter() {
            let land_use_obj = js_sys::Object::new();
            for (key, value) in add_op.iter() {
                Reflect::set(&land_use_obj, &JsValue::from_str(key), value).unwrap();
            }
            Reflect::set(&zone_groups_obj, &JsValue::from_str(land_use), &land_use_obj).unwrap();
        }
        Reflect::set(&current_preview_obj, &JsValue::from_str("zoneGroups"), &zone_groups_obj).unwrap();

        // Set zoneOutlineGroups
        let zone_outline_groups_obj = js_sys::Object::new();
        for (land_use, add_op) in updated_zones_all_outline_groups.iter() {
            let land_use_obj = js_sys::Object::new();
            for (key, value) in add_op.iter() {
                Reflect::set(&land_use_obj, &JsValue::from_str(key), value).unwrap();
            }
            Reflect::set(&zone_outline_groups_obj, &JsValue::from_str(land_use), &land_use_obj).unwrap();
        }
        Reflect::set(&current_preview_obj, &JsValue::from_str("zoneOutlineGroups"), &zone_outline_groups_obj).unwrap();

        // Set buildingOutlinesGroup
        let building_outlines_group_obj = js_sys::Object::new();
        Reflect::set(&building_outlines_group_obj, &JsValue::from_str("$add"), &updated_groups_to_js(updated_building_outlines_groups)).unwrap();
        Reflect::set(&current_preview_obj, &JsValue::from_str("buildingOutlinesGroup"), &building_outlines_group_obj).unwrap();

        Reflect::set(&rendering_obj, &JsValue::from_str("currentPreview"), &current_preview_obj).unwrap();

        // Set roadInfos
        let road_infos_obj = js_sys::Object::new();
        Reflect::set(&road_infos_obj, &JsValue::from_str("$set"), &road_infos_val).unwrap();
        Reflect::set(&rendering_obj, &JsValue::from_str("roadInfos"), &road_infos_obj).unwrap();

        Reflect::set(&planning_obj, &JsValue::from_str("rendering"), &rendering_obj).unwrap();
        Reflect::set(&update_obj, &JsValue::from_str("planning"), &planning_obj).unwrap();

        let window = web_sys::window().expect("no global `window` exists");
        let cb_react_app_result = Reflect::get(&window, &JsValue::from_str("cbReactApp"));
        if let Ok(react_app) = cb_react_app_result {
            let set_state_result = Reflect::get(&react_app, &JsValue::from_str("boundSetState"));
            if let Ok(set_state) = set_state_result {
                if set_state.is_function() {
                    let set_state_fn: js_sys::Function = set_state.dyn_into().unwrap();
                    let _ = set_state_fn.call1(&react_app, &update_obj);
                }
            }
        }

        self.result_preview.apply_update(result_update);
        self.actions_preview = new_actions.clone();
        self.awaiting_preview_update = false;
    }
}

mod kay_auto;
pub use self::kay_auto::*;

pub fn setup(system: &mut ActorSystem) {
    system.register::<BrowserPlanningUI>();
    auto_setup(system);
}

pub fn spawn(world: &mut World) {
    BrowserPlanningUIID::spawn(world);
}
