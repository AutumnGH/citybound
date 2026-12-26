# Citybound 完整系统架构

## 一、总览

```
┌────────────────────────────────────────────────────────────────────┐
│                     Citybound 系统架构                               │
├────────────────────────────────────────────────────────────────────┤
│                                                                    │
│  ┌─────────────┐     ┌──────────────────────────────┐            │
│  │ 浏览器 WASM │ ←→ │ Rust 服务器 (Actor System)     │            │
│  │ (React+TS)  │ WSS │                              │            │
│  │             │     │ ┌────────┐ ┌────────┐        │            │
│  │ Planning UI │     │ │Planning│ │Economy │        │            │
│  │ Transport UI│     │ │ Actor  │ │ Actor  │        │            │
│  │ LandUse UI  │     │ └───┬────┘ └───┬────┘        │            │
│  │ Debug UI    │     │     │          │              │            │
│  └─────────────┘     │ ┌───▼──────────▼────┐        │            │
│                      │ │ Transport │ Land  │        │            │
│                      │ │  Actor    │ Use   │        │            │
│                      │ └───────────┴───────┘        │            │
│                      │ ┌─────────┐ ┌────────────┐   │            │
│                      │ │  Time   │ │ Environment│   │            │
│                      │ │  Actor  │ │   Actor    │   │            │
│                      │ └─────────┘ └────────────┘   │            │
│                      └──────────────────────────────┘            │
└────────────────────────────────────────────────────────────────────┘
```

### Crate 结构

| Crate | 功能 | 编译目标 |
|-------|------|---------|
| `cb_server` | 主服务器二进制 + HTTP 资产服务 | Windows/Linux/Mac |
| `cb_simulation` | 核心仿真引擎 (交通/经济/地块/环境) | Server + WASM |
| `cb_planning` | 规划系统 (手势/原型/施工) | Server + WASM |
| `cb_browser_ui` | WebAssembly 浏览器前端 | WASM only |
| `cb_time` | 时间管理与Actor | Server + WASM |
| `cb_util` | 日志/配置/随机数工具 | Server + WASM |

---

## 二、Actor 系统 & 时间驱动

### Kay Actor 框架

```
ActorSystem (kay crate)
├── 基于 mmap 的透明持久化
├── Trait-based 消息传递 (Temporal, Sleeper, 自定义 Trait)
├── 自动代码生成 (kay_codegen → kay_auto.rs)
└── 全局广播 + 按ID发送 + 按类型获取首个实例
```

### 消息发送模式

```rust
// 全局广播 - 向所有实现某 Trait 的 Actor 发消息
TemporalID::global_broadcast(world).tick(dt, instant, world);

// 获取第一个存在的实例
CBPlanManagerID::global_first(world);

// 向特定ID发送
world.send(actor_id, message);

// 唤醒预约
TimeID::local_first(world).wake_up_in(ticks, sleeper_id, world);
```

### 两个关键 Trait

```rust
// 需要每帧更新的 Actor
pub trait Temporal {
    fn tick(&mut self, dt: f32, current_instant: Instant, world: &mut World);
}

// 需要延迟执行的 Actor
pub trait Sleeper {
    fn wake(&mut self, current_instant: Instant, world: &mut World);
}
```

### 实现这两个 Trait 的 Actor

| Temporal | Sleeper |
|----------|---------|
| Lane, SwitchLane | TripCreator |
| Family, Bakery, GrainFarm, Mill | ImmigrationManager |
| CowFarm, GroceryShop | DevelopmentManager |
| VegetableFarm, NeighboringTownTrade | HouseholdCore (via Time) |
| TaskEndScheduler | ConfigFileWatcher |
| Construction\<PK\> | - |
| ConfigFileWatcher\<CD\> | - |

### 仿真主循环 (cb_server/main.rs)

```
while running {
    1. process_all_messages()         // 处理网络消息
    2. time.progress(world)           // 推进仿真时间
       ├── global_broadcast tick()    // 通知所有 Temporal Actor
       └── 处理到期 Sleeper          // 唤醒延迟任务
    3. process_all_messages()         // 处理tick产生的消息
    4. networking_send_and_receive()  // 网络同步
    5. networking_finish_turn() + 跳帧优化
    6. sleep_if_faster_than(120fps)
}
```

### 时间单位

```rust
const TICKS_PER_SIM_SECOND: u32 = 3;       // 1秒 = 3 ticks
const TICKS_PER_SIM_MINUTE: u32 = 180;     // 1分钟 = 180 ticks
const MICROTRAFFIC_UNREALISTIC_SLOWDOWN: f32 = 6.0; // 交通慢速可视
```

### 持久化机制

```rust
// 基于内存映射文件的透明持久化
ActorSystem::new_mmap_persisted(networking, &city_folder, tuning)
// 所有 Actor 状态自动序列化到 ./city/ 目录
// 重启时自动恢复
```

### 启动初始化顺序

```rust
// cb_simulation/src/lib.rs - setup_common()
setup_fn(system) 按顺序:
  1. cb_time::actors::setup          // 时间系统
  2. cb_util::log::setup             // 日志
  3. cb_planning::plan_manager::setup // 规划管理
  4. cb_planning::construction::setup // 建造系统
  5. transport::setup                // 交通
  6. economy::setup                  // 经济
  7. land_use::setup                 // 土地利用
  8. environment::setup              // 环境

// spawn_for_server(world) - 新建世界
  1. cb_util::log::spawn
  2. cb_time::actors::spawn → TimeID
  3. cb_planning::plan_manager::spawn → PlanManagerID
  4. cb_planning::construction::spawn
  5. land_use::spawn
  6. transport::spawn (needs TimeID)
  7. economy::spawn (needs TimeID, PlanManagerID)
  8. environment::vegetation::spawn (needs PlanManagerID)
```

---

## 三、规划系统 (Planning)

### 完整流程

```
用户输入 → Gesture → Plan → Project → implement()
    │          │        │        │            │
    ▼          ▼        ▼        ▼            ▼
 GestureCanvas Gesture  Plan   Project   PlanManager
 (鼠标/键盘) (意图) (步骤) (历史)
                                          │
                                          ▼
                                    calculate_result()
                                          │
                                    ┌─────┴─────┐
                                    │ PlanResult │
                                    │ (原型网格)  │
                                    └─────┬─────┘
                                          │ actions_to()
                                          ▼
                                    ┌────────────┐
                                    │ActionGroups│
                                    │D→M→C 顺序  │
                                    └─────┬─────┘
                                          │ Construction::implement()
                                          ▼
                                    ┌────────────┐
                                    │ Building   │
                                    │ Road       │
                                    │ Plant      │
                                    └────────────┘
```

### 核心数据结构 (cb_planning/src/lib.rs)

```rust
Gesture<GI: GestureIntent>        // 用户手势 (道路/区域/建筑/植物)
Plan<GI: GestureIntent>           // 一个步骤中的手势集合
Project<GI: GestureIntent>        // undoable + ongoing + redoable 历史
PlanHistory<GI: GestureIntent>    // 主规划历史 (已实现的)
PlanResult<PK: PrototypeKind>     // 空间网格中的原型集合

Prototype<PK: PrototypeKind> {    // 单个可构建的原型
    id: PrototypeID,              // 基于影响因素的哈希ID
    kind: PK,                     // Road/Lot/Plant
    representative_position: P2,
}

Action::Construct(id)             // 新建
Action::Morph(old, new)           // 变形 (保留状态)
Action::Destruct(id)              // 拆除
```

### Key Traits

```rust
// 手势意图
pub trait GestureIntent: Compact + 'static {}

// 原型种类 (Road/Lot/Plant都实现这个)
pub trait PrototypeKind: Compact + 'static {
    fn construct(&self, id, report_to, world) -> CVec<ConstructableID<Self>>;
    fn morphable_from(&self, other: &Self) -> bool;
}

// 可建造的对象 (Building, Lane, Plant)
pub trait Constructable<PK: PrototypeKind> {
    fn morph(&mut self, new_prototype, report_to, world);
    fn destruct(&mut self, report_to, world) -> Fate;
}

// 规划逻辑 (核心协调器)
pub trait PlanningLogic: Compact + 'static {
    type GestureIntent: GestureIntent;
    type PrototypeKind: PrototypeKind;
    fn planning_step_functions() -> &'static [PlanningStepFn<Self>];
}
```

### 规划步骤计算 (cb_simulation/src/planning/mod.rs)

```
CBPlanningLogic::planning_step_functions() = [
    1. transport_planning::calculate_prototypes   // 道路
    2. zone_planning::calculate_prototypes        // 地块 + 建筑
    3. vegetation::calculate_prototypes           // 植被
]
```

### 手势类型 (CBGestureIntent)

```rust
enum CBGestureIntent {
    Road(RoadIntent),            // 道路 { path, lane_config }
    Zone(ZoneIntent),            // 区域 { boundary, land_use }
    Building(BuildingIntent),    // 建筑 { building_style, lot }
    Plant(PlantIntent),          // 植物 { plant_type, position }
}
```

### 原型类型 (CBPrototypeKind)

```rust
enum CBPrototypeKind {
    Road(RoadPrototype),     // 道路原型
    Lot(LotPrototype),       // 地块原型 (Vacant or Occupied)
    Plant(PlantPrototype),   // 植物原型
}
```

### Action 执行顺序

```
ActionGroups = [
    IndependentActions(to_be_destructed),   // 1. 先拆除
    IndependentActions(to_be_morphed),       // 2. 再变形
    IndependentActions(to_be_constructed),   // 3. 最后新建
]
```

---

## 四、交通系统 (Transport)

### 组件架构

```
┌──────────────────────────────────────────────────────────────┐
│                      Transport System                        │
│                                                              │
│  ┌─────────────┐    ┌──────────────────┐                    │
│  │ Trip (行程)  │───▶│ Lane (车道)       │                    │
│  │ source→dest │    │ ├── Construction   │                    │
│  └──────┬──────┘    │ ├── Connectivity   │                    │
│         │           │ ├── Microtraffic    │                    │
│  ┌──────▼──────┐    │ └── PathfindingCore│                    │
│  │TripCreator  │    └────────┬───────────┘                    │
│  │(随机/经济)   │           │                                 │
│  └─────────────┘    ┌───────▼──────────┐                    │
│                     │ SwitchLane       │                    │
│                     │ (变道/路口)       │                    │
│                     └──────────────────┘                    │
│                                                              │
│  ┌──────────────────────────────────────────┐              │
│  │ Pathfinding (分布式路由)                   │              │
│  │ ├── Landmark 选举 (≥3 incoming)          │              │
│  │ ├── 路由传播 (≤3 hops from landmark)     │              │
│  │ ├── 路由遗忘 (timeout机制)               │              │
│  │ └── 跳数限制 (IDEAL_LANDMARK_RADIUS=3)   │              │
│  └──────────────────────────────────────────┘              │
└──────────────────────────────────────────────────────────────┘
```

### 车辆生命周期

```
TripCreator.wake() / Household.start_trip()
    │
    ▼
Trip::spawn(source, dest)
    ├── resolve_as_location(source)     // RoughLocation → 精确车道位置
    ├── resolve_as_location(dest)
    └── Lane.add_car(LaneCar{...})
        │
        ▼
    Microtraffic.tick() 每帧:
        ├── intelligent_acceleration(car, obstacle)  // IDM安全跟车
        ├── car.position += dt * velocity            // 位置更新
        ├── car.velocity += dt * acceleration         // 速度更新
        ├── 碰撞避免 (按位置排序)
        ├── 路口处理 (Switch/Next/Conflicting)
        └── 到达目的地 → Trip.finish(Success)
```

### 核心数据结构

```rust
Lane {
    construction: ConstructionInfo,       // 几何信息 (LinePath)
    connectivity: ConnectivityInfo,      // 连接关系 (Interaction)
    microtraffic: Microtraffic,          // 交通状态
    pathfinding: PathfindingCore,        // 路由表
}

Microtraffic {
    obstacles: CVec<(Obstacle, LaneLikeID)>, // 障碍物 (前车来自哪个车道)
    cars: CVec<LaneCar>,                     // 行驶中的车辆
    timings: CVec<bool>,                     // 信号灯时序
    green: bool,                              // 当前绿灯?
}

LaneCar {
    trip: TripID,
    as_obstacle: Obstacle{ position, velocity, max_velocity },
    acceleration: f32,
    destination: PreciseLocation,
    next_hop_interaction: Option<u8>,  // 下一跳交互索引
}

PathfindingCore {
    location: Option<Location>,        // 地标位置
    routes: CHashMap<Location, StoredRoutingEntry>,  // 路由表
    hops_from_landmark: u8,            // 距地标跳数
}

PathfindingCore {
    location: Option<Location>,                    // 地标位置
    routes: CHashMap<Location, StoredRoutingEntry>, // 路由表
    hops_from_landmark: u8,                        // 距地标跳数
}
```

### TripFate - 行程结果

```rust
enum TripFate {
    Success(Instant),                     // 到达
    SourceOrDestinationNotResolvable,     // 起点/终点无法解析
    NoRoute,                              // 无路径
    RouteForgotten,                       // 路由被遗忘
    HopDisconnected,                      // 链路断开
    LaneUnbuilt,                          // 车道未建设
    ForceStopped,                         // 强制停止
}
```

### 两种流量来源

| 类型 | 来源 | 目的地 | 触发方式 |
|------|------|--------|---------|
| 随机测试流量 | TripCreator | 随机配对车道 | 每50ticks唤醒 |
| 经济驱动流量 | Household | 市场报价提供者 | 家庭决策 |

### 分布式路由协议

```
路由传播:
  Landmark → 向后继广播位置 → 后继更新路由表
  Lane → 检测路由变化 → 向前驱传播新路由
  路由Timeout → 级联遗忘 (tell_to_forget_next_tick)

Landmark 选举条件:
  - 至少 3 个前驱连接 (MIN_LANDMARK_INCOMING)
  - 未连接到任何已存在的地标
```

---

## 五、经济系统 (Economy)

### 整体架构

```
┌───────────────────────────────────────────────────────────────┐
│                      经济系统                                   │
│                                                               │
│  ImmigrationManager (每10s)                                   │
│  ├── 随机选择类型 (Family 100%, GroceryShop 20%, Farm 20-30%)│
│  ├── BuildingID::try_offer_unit() 找空房                     │
│  └── 找不到 → DevelopmentManager::try_develop() 自动开发       │
│                                                               │
│  Market (市场)                                                │
│  ├── offers_by_resource: CDict<Resource, CVec<OfferID>>      │
│  ├── register/resign/search 接口                             │
│  └── TripCostEstimator 路径成本计算                           │
│                                                               │
│  Household (家庭/企业)                                        │
│  ├── HouseholdCore { resources, tasks, decision_state }      │
│  ├── 决策循环: 需求 → 搜索 → 评估 → 执行                      │
│  └── Trip 创建 + 监听                                         │
└───────────────────────────────────────────────────────────────┘
```

### 家庭类型与资源链

```
Family (居民: 住宅)
  ├── 拥有: Wakefulness, Satiety
  └── 需求: Groceries, Money
        │
        ▼ 去杂货店购物
GroceryShop (杂货店: 商业)
  ├── 产出: Groceries
  └── 需求: Produce, Meat, DairyGoods, BakedGoods
        │                       │
        ▼                       ▼
VegetableFarm    CowFarm       Bakery (面包店: 商业)
(菜园: 农业)    (奶牛: 农业)     ├── 产出: BakedGoods
 产出: Produce   产出: Meat,     └── 需求: Flour, Money
                 DairyGoods              │
                                        ▼
                                   Mill (磨坊: 商业)
                                   产出: Flour
                                   需求: Grain
                                         │
                                         ▼
                                   GrainFarm (谷仓: 农业)
                                   产出: Grain
```

### 决策循环

```
Household 每4秒:
1. Update Core (资源衰减)
2. Find Task (计算资源"严重度")
3. Market::search(resource) → 等待异步报价
4. EvaluateResults:
    usefulness = 资源严重度改善 / 交易持续时间
5. Choose Best Deal → 创建 Trip
6. Trip Success → 完成交易, 获得资源
   Trip Fail → 回滚, 重试
```

### 资源系统

```rust
enum Resource {
    Wakefulness, Satiety,    // 个人 (member-level)
    Money,                    // 共享 (household-level)
    Groceries, Produce,       // 商品
    Grain, Flour, BakedGoods, // 加工链
    Meat, DairyGoods,
}

// 资源配置规则
fn is_shared(r: Resource) -> bool      // 家庭共享 vs 成员私有
fn supplier_shared(r: Resource) -> bool // 供应商归属
```

### 移民/开发系统

```rust
const IMMIGRATION_PACE: Duration = Duration(10); // 每10秒检查

// 按权重随机选择家庭类型
family_share = 1.0;     grocery_share = 0.2;
cow_farm_share = 0.3;   veg_farm_share = 0.26;
grain_farm_share = 0.2; mill_share = 0.2;
bakery_share = 0.2;

流程:
1. 随机选择类型 → 查找空房
2. 找到 → FamilyID::move_into() 入住
3. 找不到 → DevelopmentManager 自动开发空地
```

---

## 六、地块 & 建筑系统 (Land Use)

### 区域规划

```rust
enum LandUse {
    Residential,     // 住宅区 → FamilyHouse
    Commercial,      // 商业区 → GroceryShop, Mill, Bakery
    Industrial,      // 工业区 (未实现)
    Agricultural,    // 农业区 → Field
    Recreational,    // 休闲区 (未实现)
    Administrative,  // 行政区 (未实现)
}
```

### 区域到建筑的转换

```
Zone Gesture → AreaEmbedding (空间嵌入算法)
    ├── 插入已铺设区域 (Paved)
    ├── 插入建筑手势区域 (Building)
    └── 插入区域手势 (Zone)
        │
        ▼
空闲地块 = 区域Area - (Paved + Building)
    │
    ▼
Lot::split_for() 递归分割
    ├── 检查宽/深/紧凑度 vs 建筑理想尺寸
    └── 匹配 → 分配地块 / 太宽 → 递归分割
        │
        ▼
Building::spawn(style, lot)
    ├── architecture::build_building() 生成几何
    └── units: Vec<Unit> (UnitType::Dwelling/Retail/...)
```

### 空闲地块分割逻辑 (vacant_lots/mod.rs)

```rust
// Lot::split_for() 递归分割
// 1. 计算宽/深/紧凑度
// 2. 与 ideal_lot_shape 比较
// 3. 比例合适 (0.5~2.0) 且紧凑度足够 → 分配
// 4. 太宽 → 递归左右分割
```

### 建筑风格

```rust
enum BuildingStyle {
    FamilyHouse,        // 独栋 20x30m
    GroceryShop,        // 店铺 15x20m
    Field,              // 田地 50x100m
    Mill,               // 磨坊 20x30m
    Bakery,             // 面包店 20x30m
    NeighboringTownConnection, // 邻镇连接 5x5m
}
```

### 建筑 → 户型对应

| BuildingStyle | 可建区域 | UnitType |
|---------------|---------|----------|
| FamilyHouse | Residential | Dwelling |
| GroceryShop | Commercial | Retail |
| Mill | Commercial | Mill |
| Bakery | Commercial | Bakery |
| Field | Agricultural | Agriculture |

### 程序化建筑几何

```
architecture::build_building()
  ├── generate_house_footprint() → (主体, 入口)
  ├── 按 BuildingStyle 选择理想尺寸
  ├── Rust 随机数驱动参数变化
  └── 输出 BuildingGeometry { meshes, props }
```

---

## 七、环境系统 (Environment)

### 植被生成

```
calculate_prototypes (每次计划实现):
│
├── 方式1: 用户放置 (PlantIntent::Individual)
│   └── 直接创建 PlantPrototype
│
└── 方式2: 自然生长 (PlantIntent::NaturalGrowth) - 只在初次
    ├── Simplex Noise (BasicMulti, 9 octaves)
    ├── 100×100 网格 (每格10m, ±10m随机抖动)
    ├── 阈值 > 0.12 → 创建植物
    └── 绕数检查 → 排除建筑/道路/田地内部
```

```rust
enum VegetationType {
    Shrub,        // 灌木
    Bush,         // 丛林
    SmallTree,    // 小树
    MediumTree,   // 中树
    LargeTree,    // 大树
}
```

---

## 八、浏览器 UI 架构

### 前端技术栈

```
React 16 + TypeScript 3 + LESS
    │
    ▼ Parcel v1 打包
    │
    ▼
静态文件 (dist/*.html, *.js, *.css, *.wasm)
    │
    ▼ RustEmbed 嵌入服务器
    │
    ▼ 浏览器加载
    │
    ▼
WASM 启动 (cb_browser_ui::start)
    │
    ├── kay::ActorSystem (浏览器端)
    ├── WebSocket 连接服务器 (端口9999)
    ├── setup_common() + spawn 浏览器端 Actor
    └── MainLoop (requestAnimationFrame)
        ├── 处理消息
        ├── FrameListener::on_frame()
        └── boundSetState() → React 重渲染
```

### 渲染管线

```
PlanResultUpdate (从服务器)
    │
    ▼ BrowserPlanningUI::on_project_preview_update()
    │
    ├── 差分新旧原型 → add/remove 列表
    │
    ▼ MeshGrouper::update()
    │
    ├── 增量构建 Mesh
    ├── 分批 (每个Group最多 50000 顶点)
    │
    ▼ → React State (updated_groups_to_js)
    │
    ▼ Stage.js + WebGL 渲染
```

### 前端模块

| 模块 | 功能 |
|------|------|
| `planning_browser` | 规划交互UI, 手势画布, 控制点 |
| `transport_browser` | 道路渲染, 车辆渲染 |
| `land_use_browser` | 建筑渲染, 程序化几何 |
| `vegetation_browser` | 植被渲染 |
| `households_browser` | 家庭信息窗口 |
| `debug` | 调试信息显示 |
| `camera` | 相机控制 (平移/缩放/旋转) |

### WASM 导出的 JS 函数

```rust
#[js_export]
start_new_gesture(project_id, gesture_id, intent)
with_control_point_added(intent, point, add_to_end) → intent
split_gesture(project_id, gesture_id, point, done_splitting)
set_intent(project_id, gesture_id, intent, commit)
undo(project_id)
redo(project_id)
implement_project(project_id)
start_new_project(project_id)
new_road_intent(n_lanes_forward, n_lanes_backward) → RoadIntent
new_zone_intent(land_use) → ZoneIntent
```

### 资产服务

```rust
// cb_server/browser_ui_server.rs
#[derive(RustEmbed)]
#[folder = "cb_browser_ui/dist/"]
struct Asset;

// 所有静态文件编译时嵌入服务器二进制
// 路由 / → index.html (注入版本号和网络配置)
// 路由 /* → 直接服务嵌入的资产
```

---

## 九、维度常量

```rust
// dimensions.rs - 所有尺寸的唯一真源
LANE_WIDTH                    = 3.9     // 车道宽度 (~12.8ft)
LANE_DISTANCE                 = 3.12    // 车道中心间距
CENTER_LANE_DISTANCE          = 3.432   // 跨中线中心间距
LANE_MARKER_WIDTH             = 0.3     // 车道标线宽度 (视觉放大)
LANE_MARKER_DASH_GAP          = 3.0     // 标线虚线间隙
LANE_MARKER_DASH_LENGTH       = 2.0     // 标线虚线长度
LOT_OUTLINE_WIDTH             = 0.2     // 地块轮廓线宽度
CONTROL_POINT_HANDLE_RADIUS   = 1.5     // UI控制点尺寸
LANE_CONNECTION_TOLERANCE     = 0.1     // 车道连接容差
MAX_SWITCHING_LANE_DISTANCE   = 1.872   // 最大变道距离
MIN_SWITCHING_LANE_LENGTH     = 6.0     // 最小变道长度
SWITCHING_LANE_OVERLAP_TOLERANCE = 0.3  // 变道重叠容差
PROTO_SPATIAL_GRID_CELL_SIZE  = 100.0   // 空间网格单元大小
```

---

## 十、数据流全景图

```
┌─────────────┐     WebSocket     ┌──────────────┐
│   Browser   │ ←───────────────→ │    Server    │
│   (WASM)    │                   │   (Rust)     │
└──────┬──────┘                   └──────┬───────┘
       │                                 │
       │ Planning Actions (via WASM)     │ Simulation Loop
       │                                 │
       ▼                                 ▼
┌──────────────┐                ┌──────────────┐
│ PlanManager  │───────────────▶│ PlanManager  │
│ (Browser UI) │  消息同步       │ (Server)    │
└──────┬───────┘                └──────┬───────┘
       │                               │
       │ on_project_preview_update     │ implement()
       │                               ▼
       ▼                        ┌──────────────┐
┌──────────────┐                │ Construction │
│ MeshGrouper  │◀──────────────│  (D→M→C)     │
│ + React      │  渲染更新      └──────┬───────┘
│   State      │                       │
└──────────────┘                       ▼
                               ┌──────────────┐
                               │ Building     │
                               │ Lane         │
                               │ Plant        │
                               └──────┬───────┘
                                      │
                       ┌──────────────┼──────────────┐
                       ▼              ▼              ▼
                  ┌────────┐   ┌────────┐    ┌──────────┐
                  │Transport│   │Economy │    │Land Use  │
                  │Actor   │   │Actor  │    │Actor     │
                  └────────┘   └────────┘    └──────────┘
```

---

## 十一、关键文件索引

### 规划系统
| 文件 | 作用 |
|------|------|
| `cb_planning/src/lib.rs` | 核心数据结构 (Gesture, Plan, Project, Prototype, Action) |
| `cb_planning/src/plan_manager/mod.rs` | PlanManager Actor (项目管理, implement) |
| `cb_planning/src/plan_manager/interaction/mod.rs` | 手势/意图交互处理 |
| `cb_planning/src/construction/mod.rs` | Construction Actor (D→M→C 执行) |
| `cb_simulation/src/planning/mod.rs` | CBPlanningLogic, 规划步骤函数注册 |

### 交通系统
| 文件 | 作用 |
|------|------|
| `cb_simulation/src/transport/mod.rs` | 交通系统入口 |
| `cb_simulation/src/transport/lane/mod.rs` | Lane + SwitchLane Actor |
| `cb_simulation/src/transport/microtraffic/mod.rs` | 微观交通 (车辆运动, 信号灯) |
| `cb_simulation/src/transport/microtraffic/intelligent_acceleration.rs` | IDM 安全跟车算法 |
| `cb_simulation/src/transport/pathfinding/mod.rs` | 分布式路由协议 |
| `cb_simulation/src/transport/pathfinding/trip/mod.rs` | Trip + TripCreator Actor |
| `cb_simulation/src/transport/transport_planning/mod.rs` | 道路原型计算 |
| `cb_simulation/src/transport/transport_planning/intersection_connections.rs` | 交叉口连接 |

### 经济系统
| 文件 | 作用 |
|------|------|
| `cb_simulation/src/economy/mod.rs` | 经济系统入口 |
| `cb_simulation/src/economy/resources.rs` | Resource 枚举, Inventory |
| `cb_simulation/src/economy/market/mod.rs` | Market Actor (报价索引) |
| `cb_simulation/src/economy/households/mod.rs` | Household Trait, 决策循环 |
| `cb_simulation/src/economy/households/offers/mod.rs` | Offer 报价结构 |
| `cb_simulation/src/economy/households/tasks/mod.rs` | Task 任务系统 |
| `cb_simulation/src/economy/immigration_and_development/mod.rs` | 移民和开发管理 |

### 地块 & 建筑
| 文件 | 作用 |
|------|------|
| `cb_simulation/src/land_use/mod.rs` | 地块系统入口 |
| `cb_simulation/src/land_use/zone_planning/mod.rs` | 区域规划原型 (AreaEmbedding) |
| `cb_simulation/src/land_use/buildings/mod.rs` | Building Actor |
| `cb_simulation/src/land_use/buildings/architecture/mod.rs` | 程序化建筑几何 |
| `cb_simulation/src/land_use/vacant_lots/mod.rs` | 空闲地块分割 |
| `cb_simulation/src/land_use/construction/mod.rs` | 地块施工实现 |

### 时间 & Actor
| 文件 | 作用 |
|------|------|
| `cb_time/src/units.rs` | 时间单位定义 |
| `cb_time/src/actors/mod.rs` | Time Actor (tick 驱动, Sleeper 队列) |
| `cb_simulation/src/lib.rs` | setup_common, spawn_for_server |

### 浏览器 UI
| 文件 | 作用 |
|------|------|
| `cb_browser_ui/src/lib.rs` | WASM 入口, MainLoop |
| `cb_browser_ui/src/planning_browser/mod.rs` | BrowserPlanningUI, WASM JS导出 |
| `cb_browser_ui/src/planning_browser/GestureCanvas.tsx` | 手势画布交互 |
| `cb_browser_ui/src/planning_browser/PlanningMenu.tsx` | 规划菜单 |
| `cb_browser_ui/src/camera/Camera.js` | 相机控制 |
| `cb_browser_ui/src/citybound.tsx` | React 应用入口 |
| `cb_server/browser_ui_server.rs` | HTTP 资产服务 |
| `cb_server/main.rs` | 服务器主循环 |

### 维度 & 工具
| 文件 | 作用 |
|------|------|
| `cb_simulation/src/dimensions.rs` | 所有物理维度常量 |
| `cb_util/src/random.rs` | 随机数种子工具 |
| `cb_util/src/config_manager/mod.rs` | 配置文件监听 |
