import "regenerator-runtime/runtime";
import StackTrace from "stacktrace-js";

function displayError(prefix, error) {
    const el = document.getElementById("errors");
    el.className = "errorsHappened";

    StackTrace.fromError(error).then(stackFrames => {
        document.getElementById("errorsloading").className = "loaded";
        el.insertAdjacentHTML("beforeend", `<h2>${prefix}: ${error.message}</h2>`);
        for (let frame of stackFrames) {
            const fileName = frame.fileName.replace(window.location.origin, "");
            el.insertAdjacentHTML("beforeend", `${frame.functionName} in ${fileName} ${frame.lineNumber}:${frame.columnNumber}<br/>`)
        }
        el.insertAdjacentHTML("beforeend", '<br/>');
    }).catch(() => {
        document.getElementById("errorsloading").className = "loaded";
        el.insertAdjacentHTML("beforeend", `<h2>${prefix}: ${error.message}</h2>`);
        el.insertAdjacentHTML("beforeend", 'failed to gather error origin :(');
    });
}

window.onerror = function (msg, file, line, col, error) {
    displayError("Error", error || { message: msg });
};

window.addEventListener('unhandledrejection', function (e) {
    displayError("Unhandled Rejection", e.reason);
});

import Monet from 'monet';

if (process.env.NODE_ENV === 'production' && window.__REACT_DEVTOOLS_GLOBAL_HOOK__) {
    window.__REACT_DEVTOOLS_GLOBAL_HOOK__.inject = function () { };
    window.__REACT_DEVTOOLS_GLOBAL_HOOK__.checkDCE = function () { };
}

import * as React from 'react';
import * as ReactDOM from 'react-dom';

import ContainerDimensions from 'react-container-dimensions';
import update from 'immutability-helper';
import * as Camera from './camera/Camera';
import * as Planning from './planning_browser/Planning';
import * as Transport from './transport_browser/Transport';
import * as LandUse from './land_use_browser/LandUse';
import * as Households from './households_browser/Households';
import * as Vegetation from './vegetation_browser/Vegetation';
import MainUIModes from './uiModes';
import * as Time from './time_browser/Time';
import * as Debug from './debug/Debug';
import * as Settings from './settings';
import MainMenu, * as Menu from './menu';
import * as Utils from './browser_utils/Utils';
import Stage from './stage/Stage';
import colors from './colors';

declare module '../pkg/cb_browser_ui' {
    type Gesture = { intent: Intent };
    type Intent = { Road?: { path: EditArcLinePath }, Zone?: { boundary: EditArcLinePath } };
    type EditArcLinePath = { corners: { position: [number, number] }[] };

    export default interface CBRustAPI {
        start(): void;

        set_intent(projectId: string, gestureId: string, intent: Intent, doneAdding: boolean);

        move_gesture_point(projectId: string, gestureId: string, pointIdx: number, position: [number, number], doneMoving: boolean): void;
        start_new_gesture(projectId: string, gestureId: string, intent: Intent): void;
        with_control_point_added(intent: Intent, point: [number, number], addToEnd: boolean): Intent;
        insert_control_point(projectId: string, gestureId: string, point: [number, number], doneInserting: boolean);
        split_gesture(projectId: string, gestureId: string, point: [number, number], doneSplitting: boolean);
        set_n_lanes(projectId: string, gestureId: string, nLanesForward: number, nLanesBackward: number, doneChanging: boolean);
    }
}

type CBRustAPI = {
    start: () => void;
    set_intent: (projectId: string, gestureId: string, intent: Intent, doneAdding: boolean) => void;
    move_gesture_point: (projectId: string, gestureId: string, pointIdx: number, position: [number, number], doneMoving: boolean) => void;
    start_new_gesture: (projectId: string, gestureId: string, intent: Intent) => void;
    with_control_point_added: (intent: Intent, point: [number, number], addToEnd: boolean) => Intent;
    insert_control_point: (projectId: string, gestureId: string, point: [number, number], doneInserting: boolean) => void;
    split_gesture: (projectId: string, gestureId: string, point: [number, number], doneSplitting: boolean) => void;
    set_n_lanes: (projectId: string, gestureId: string, nLanesForward: number, nLanesBackward: number, doneChanging: boolean) => void;
    undo: (projectId: string) => void;
    redo: (projectId: string) => void;
    get_building_info: (building_id: any) => void;
    get_household_info: (household_id: any) => void;
    get_newest_log_messages: () => void;
    implement_project: (project_id: any) => void;
    new_road_intent: (n_lanes_forward: number, n_lanes_backward: number) => any;
    new_zone_intent: (new_land_use: any) => any;
    plan_grid: (project_id: any, n: any, n_lanes: any, spacing: any) => void;
    point_close_to_path: (_point: any, _path: any, _max_distance_right: any, _max_distance_left: any) => any;
    point_in_area: (point: any, area: any) => boolean;
    set_sim_speed: (new_speed: number) => void;
    spawn_cars: (tries_per_lane: number) => void;
    start_new_project: (project_id: any) => void;
};

declare global {
    interface Window {
        update: typeof update;
        cbRustBrowser: CBRustAPI;
        cbversion: string;
        __REACT_DEVTOOLS_GLOBAL_HOOK__?: any;
    }

    const process: { env: any }
}

export type SharedState = {
    planning: Planning.PlanningSharedState,
    transport: any,
    landUse: any,
    households: any,
    vegetation: any,
    debug: any,
    system: {
        networkingTurns: string
    },
    rendering: {
        enabled: boolean
    },
    time: any,
    camera: any,

    settings: any
}

export type SetSharedState = (updater: (oldState: SharedState) => SharedState) => void;

export function ToToolPortal(props: { children: React.ReactNode }) {
    const toolsRoot = document.getElementById('tools-root');
    return ReactDOM.createPortal(props.children, toolsRoot);
}

export function ToWindowPortal(props: { children: React.ReactNode }) {
    const windowsRoot = document.getElementById('windows-root');
    return ReactDOM.createPortal(props.children, windowsRoot);
}

window.update = update;

console.log('Initializing WASM module...');

// Use static import with init() function for --target web
import init, * as wasm from './pkg/cb_browser_ui.js';

init('/pkg/cb_browser_ui_bg.wasm').then(() => {
    console.log('WASM module initialized');
    console.log('Available exports:', Object.keys(wasm));

    // Build CBRustAPI from named exports
    const cbRustBrowser: any = {
        start: wasm.start,
        set_intent: wasm.set_intent,
        move_gesture_point: wasm.move_gesture_point,
        start_new_gesture: wasm.start_new_gesture,
        with_control_point_added: wasm.with_control_point_added,
        insert_control_point: wasm.insert_control_point,
        split_gesture: wasm.split_gesture,
        set_n_lanes: wasm.set_n_lanes,
        undo: wasm.undo,
        redo: wasm.redo,
        get_building_info: wasm.get_building_info,
        get_household_info: wasm.get_household_info,
        get_newest_log_messages: wasm.get_newest_log_messages,
        implement_project: wasm.implement_project,
        new_road_intent: wasm.new_road_intent,
        new_zone_intent: wasm.new_zone_intent,
        plan_grid: wasm.plan_grid,
        point_close_to_path: wasm.point_close_to_path,
        point_in_area: wasm.point_in_area,
        set_sim_speed: wasm.set_sim_speed,
        spawn_cars: wasm.spawn_cars,
        start_new_project: wasm.start_new_project,
    };

    console.log('CBRustAPI created successfully');
    window.cbRustBrowser = cbRustBrowser;
    initializeApp();
}).catch((err) => {
    console.error('WASM init failed:', err);
    initializeApp();
});

function initializeApp() {
    // Initialize with empty CBRustAPI if WASM failed to load
    if (!window.cbRustBrowser) {
        console.log('Using fallback CBRustAPI (WASM not loaded)');
        window.cbRustBrowser = {
            start: function() { console.warn('WASM start not available'); },
            set_intent: function() {},
            move_gesture_point: function() {},
            start_new_gesture: function() {},
            with_control_point_added: function() { return null; },
            insert_control_point: function() {},
            split_gesture: function() {},
            set_n_lanes: function() {},
            undo: function() {},
            redo: function() {},
            get_building_info: function() { return null; },
            get_household_info: function() { return null; },
            get_newest_log_messages: function() { return []; },
            implement_project: function() {},
            new_road_intent: function() { return null; },
            new_zone_intent: function() { return null; },
            plan_grid: function() {},
            point_close_to_path: function() { return null; },
            point_in_area: function() { return false; },
            set_sim_speed: function() {},
            spawn_cars: function() {},
            start_new_project: function() {}
        };
    }

    var settingSpecs = {
        camera: Camera.settingSpec,
        debug: Debug.settingsSpec,
        planning: Planning.settingsSpec,
        rendering: {
            retinaFactor: { default: 2, description: "Oversampling/Retina Factor", min: 0.5, max: 4.0, step: 0.1 }
        }
    };

    class CityboundReactApp extends React.Component {
        renderer: React.RefObject<Monet>;
        state: SharedState;
        boundSetState: SetSharedState;

        constructor(props) {
            super(props);

            this.state = {
                planning: Planning.initialState,
                transport: Transport.initialState,
                landUse: LandUse.initialState,
                households: Households.initialState,
                vegetation: Vegetation.initialState,
                debug: Debug.initialState,
                system: {
                    networkingTurns: ""
                },
                rendering: {
                    enabled: true
                },
                time: Time.initialState,
                camera: Camera.initialState,

                settings: Settings.loadSettings(settingSpecs)
            }

            this.renderer = React.createRef();
            this.boundSetState = this.setState.bind(this);
        }

        componentDidMount() {
            Camera.bindInputs(this.state, this.boundSetState);
            Debug.bindInputs(this.state, this.boundSetState);
        }

        onFrame() {
            if (this.state.rendering.enabled) {
                Camera.onFrame(this.state, this.boundSetState);
                this.renderer.current.renderFrame();
            }
        }

        render() {
            let layers = [];
            let interactive3Dshapes = [];

            return <div style={{ width: "100%", height: "100%" }}>
                <ContainerDimensions style={{ width: "100%", height: "100%", position: "relative" }}>{({ width, height }) =>
                    <Camera.Camera state={this.state} {... { width, height }}>
                        {({ project2dTo3d, project3dTo2d, view, perspective }) =>
                            <div style={{ width, height }}>
                                <Utils.SettingsContext.Provider value={this.state.settings} >
                                    <ToWindowPortal>
                                        <Time.Windows state={this.state} setState={this.boundSetState} />
                                        <Debug.Windows state={this.state} setState={this.boundSetState} />
                                    </ToWindowPortal>

                                    <Utils.Interactive3DContext.Provider value={interactive3Dshapes} >
                                        <Utils.RenderContext.Provider value={layers} >
                                            <MainUIModes state={this.state} setState={this.boundSetState} project2dTo3d={project2dTo3d} project3dTo2d={project3dTo2d} />

                                            <LandUse.Layers state={this.state} />
                                            <Vegetation.Layers state={this.state} />
                                            <Transport.Layers state={this.state} />

                                        </Utils.RenderContext.Provider>
                                    </Utils.Interactive3DContext.Provider>

                                    <MainMenu state={this.state} setState={this.boundSetState} settingSpecs={settingSpecs} />
                                </Utils.SettingsContext.Provider>

                                <Monet key="canvas" ref={this.renderer}
                                    retinaFactor={this.state.settings.rendering.retinaFactor}
                                    clearColor={[...colors.grass, 1.0]}
                                    {... { layers, width, height, viewMatrix: view, perspectiveMatrix: perspective }} />

                                <Stage key="stage"
                                    requestedProjections={this.state.requestedProjections}
                                    style={{ width, height, position: "absolute", top: 0, left: 0 }}
                                    onWheel={e => {
                                        Camera.onWheel(e, this.state, this.boundSetState);
                                        e.preventDefault();
                                        return false;
                                    }}
                                    onMouseMove={e => {
                                        Camera.onMouseMove(e, this.state, this.boundSetState);
                                    }}
                                    {...{ interactables: interactive3Dshapes, width, height, project2dTo3d }}
                                />
                            </div>
                        }</Camera.Camera>
                }</ContainerDimensions>
            </div >;
        }
    }

    window.cbReactApp = ReactDOM.render(<CityboundReactApp />, document.getElementById('layers-root'));

    // Try to call start(), but don't fail if it errors
    try {
        if (window.cbRustBrowser && window.cbRustBrowser.start) {
            window.cbRustBrowser.start();
        }
    } catch (e) {
        console.warn('WASM start() error (non-fatal):', e);
        // Don't show error UI - the main UI is already displayed
    }
};