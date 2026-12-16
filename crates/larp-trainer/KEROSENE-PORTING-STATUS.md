# Kerosene → zlarp trainer 能力与 Rust 重写清单

## 基线与状态

本地 `E:/Sources/gta6/trainer/Kerosene`：已 fetch 到 `fa6cc9a`（`origin/main`，版本 `0.12.0-alpha`：Training Levels、Spawn by Hash、Spooner、Sandbox、NPC 服装 Extra Pieces、Restore Character (Failsafe)、Reset Kerosene、Swap Character、可消费的 BuckMe、27 类行人）。上一轮基线为 `9bdbe08` / `0.11.1-alpha`，再之前为 `e185d44` / `0.11.0-alpha`。清单参照 `docs/FEATURES.md`、各模块菜单和运行循环，包含 README 未展开的能力。

**0.12.0 本轮状态：C++ 备用后端已整树同步到 0.12.0-alpha 并真实链接通过；Rust 原生后端已落地 Training Levels / Health & Fitness（`training.rs`）、Spawn by Hash（`hashspawn.rs`）、Ctrl+V 文本粘贴、BuckMe 交易入账、Restore Character (Failsafe)（`failsafe.rs`，`restore_point.ini`）与 Reset Kerosene（`reset.rs`，设置备份与主角复位），并同步了数据目录（2,540 行人 / 27 分类）与分类排序。其余 0.12 新功能（Spooner、Sandbox、Extra Pieces、Props）在 Rust 侧仍是「待移植」，见文末「0.12.0 增量」一节。**

**Rust 已是默认主后端，但尚未全量替代 Kerosene。** 旧文档把“有类似功能”“C++ 源码保留”和“Rust 完整移植”合并为“已整合”，不准确；本版分开记录。标记：

- **原生**：Rust 有对应入口与处理实现，不表示已经逐项游戏内实测。
- **待移植**：完整实现目前只在 C++ 备用源码中，Rust 不会自动调用。
- **上游限制**：Kerosene 本身标为 EXP、N/A 或未实现。

各表的“C++ 保留”表示相关功能源码已编译、菜单与 tick 接入备用后端，不表示宿主适配和游戏内行为全部已验证。SDK 的 `spawnVehicle` / `spawnPed` / `spawnObject` 备用导出仍返回失败；正常生成使用 Kerosene 自带 `vspawn` 异步任务，不能把上述导出记成额外可用的生成回退。

## 后端、构建、数据与宿主约定

默认使用 Rust 菜单、Rust 功能 tick 与 Rust 设置，核心功能不通过 C++ FFI 执行。启动前设置 `LARP_TRAINER_BACKEND=cpp` 可切换整个 trainer 至 C++ 兼容后端，需要重启；两个后端不会同时修改玩家、天气或背包，也不会在单次操作失败后暗中切换。

默认 Cargo feature `cpp-backend` 保留备用实现。`cargo check -p larp-trainer --no-default-features` 检查不编译、不链接 C++ 后端的 Rust 版本。该构建若指定 `cpp`，会明确报告未编译备用后端。

`cargo check` 不链接，所以备用后端的符号完整性只能靠真实构建验证（`cargo build --release -p larp`）。0.11.1 的 `wearlook.cpp`、`remember.cpp` 调用了 `perflog::on/add` 与 `util::Ini::saveSoon`，这两个在 9bdbe08 里分别定义于 `main.cpp`（被宿主入口替代）和 `util.cpp`（内置副本落后一版）。补齐方式：新增 `native/kerosene/src/perflog.cpp`（`on()` 返回 false，`add()` 空实现——本构建没有 Kerosene 自己的帧循环可计时，`wearlook` 的计时调用都有 `timed` 守卫，行为不变），并在内置 `util.cpp` 补 `Ini::saveSoon`（直接同步写盘：本构建是宿主进程内的静态库，上游那种"短命线程 + `FreeLibraryAndExitThread`"不适用）。

Rust 数据在 trainer 数据目录，含 `trainer.ini`、`loadouts.txt`、人物/服装记录。C++ 使用其下独立的 `features/`，addon 可放在 `features/addons/`。内置目录不覆盖已有文件。两套配置目前没有全量自动转换；切换后端不等于迁移存档。

两者共享 zlarp 语言、宿主键盘/控制器与面板渲染。Rust 新页与 trainer/F9 面板一致，C++ 原始图片菜单和独立窗口不运行。F10 仍是宿主设置，F8 联机入口不挪用；trainer 默认 F4，可配置打开菜单按键，遵守宿主保留键。

## 完整功能对照

### 载具目录、生成与改装

| 能力 | Rust | C++ | 差异/实现 |
| --- | --- | --- | --- |
| 327 载具、类别、20 警用/军用/海警/出租版本 | 原生 | 保留 | `spawn.rs`、载具/版本数据；目录存在不保证所有模型均已成功加载。行显示游戏自带英文名，搜索同时命中模型标识。 |
| 异步模型加载、游戏任务生成和失败处理 | 原生 | 保留 | `scriptspawn.rs`、`spawn.rs`；短轮询，不在菜单渲染线程等待。 |
| 普通生成失败回退无追踪器预设 | 原生 | 保留 | `spawn.rs`、`vehicle_tracker.rs`。 |
| 避让、清除点间距、贴地、上车、Despawn Previous | 原生 | 保留 | Rust 有包围盒、落点与数量处理；逐模型摆放效果未游戏内逐一验证。 |
| Beside / Road 放置策略、可调间距和并排停车上限 | 原生 | 保留 | `vehicle_spawn.rs` 提供 Road/ Beside、0.5–5 m 间距、1–50 上限、Despawn Previous 与上车选项；落点按车辆包围盒避让。 |
| No Trackers 默认开、移除当前车追踪器 | 原生 | 保留 | `vehicle_tracker.rs`，含状态恢复和预设生成。 |
| No Key Needed 默认开、Unlock (No Key) | 原生 | 保留 | `vehicle_key.rs`。 |
| Refuel、Infinite Fuel、修理/自动修理、无敌、洁净/脏污 | 原生 | 保留 | `car.rs`、`toggles.rs`。 |
| 车辆组件/版本/外观保存和恢复 | 原生 | 保留 | `vehicle_archive.rs` 保存套件、版本组合及完整部件哈希集合；读取成功但没有改装部件的原厂外观也能保存并恢复。
| 自定义 RGB、约 4,000 漆色、13 漆面、恢复原漆 | 原生 | 保留 | `vehicle_custom.rs` 使用游戏漆色目录、13 种预设、RGB/Live Paint、Apply、Secondary Same 与原漆恢复。 |
| 引擎功率 1–50、极速 0–100%、最大性能、抓地力、加速/急停 | 原生 | 保留 | Rust 对齐 8 档功率、极速步进、抓地力范围与加速/急停；最大性能包含修车、补满引擎/车身/油箱健康并清洗。换车或停用时释放临时功率覆盖。 |
| 随机外观组合、涂装、贴花、额外组件 | 原生 | 保留 | `spawn::randomize` 按车辆 kit 的有效槽位组合外观/涂装；固定不可随机槽位，并由生成菜单提供普通与完整随机组合。 |
| Nitro / Infinite Nitro | 原生 | 保留 | Rust 车辆与开关处理。 |
| Grip 1x–5x、道路车辆过滤与速度/质量下压力 | 原生 | 保留 | `car.rs`。 |
| Vehicle Jump 1–10 m、司机/落地检查、冷却、可配键/手柄 | 原生 | 保留 | 按目标高度计算冲量；默认不额外占 J。 |
| 四种 Police Siren 内部物品定义 | 原生 | 保留 | `vehmods.rs` 将四种警笛部件定义加入车辆部件目录并按游戏目录校验。 |
| Flip Upright、Fix Tyres | 原生 | 保留 | `vehicle_custom.rs` 添加翻正与逐轮修复入口；轮胎槽位按 Kerosene 的 0–7 范围处理。 |
| 车辆装甲与全部燃油/钥匙附属选项 | 原生 | 保留 | 车辆无敌/自动修理/燃油/钥匙已由 `toggles.rs`、`vehicle_key.rs` 与车辆选项页覆盖；物理装甲升级属于上游 N/A。 |
| 独立部件升级（上游 N/A） | 上游限制 | N/A | 不以最大性能冒充不存在的部件升级。 |

### 自动驾驶与传送

| 能力 | Rust | C++ | 差异/实现 |
| --- | --- | --- | --- |
| 自动驾驶至地图标记 | 原生 | 保留 | `car.rs`。 |
| 驶至保存位置/命名地点、跟随行人 | 原生 | 保留 | `autodrive.rs` 与菜单提供 waypoint、保存位置、命名地点、跟随目标和漫游入口。 |
| 巡航 30–200 km/h、4 风格、到达/交通/卡住恢复、手动接管 | 原生 | 保留 | `autodrive.rs` 保存速度/风格，处理重定向、卡住重试、倒车脱困和手动接管。 |
| 船/飞机专门驾驶 | 原生 | 保留 | 自动驾驶按车辆类型分派汽车、船、直升机与飞机任务。 |
| 地图标记/任务点/前移/抬升、地面/水面定位 | 原生 | 保留 | `menu.rs`、`spawn.rs`。 |
| 1,414 命名地点和地区 | 原生 | 保留 | `locations.rs` 与目录。 |
| 保存坐标和朝向 | 原生 | 保留 | `positions.rs` 当前 10 槽。 |
| 200 命名书签、重命名/覆盖/删除、XY/XYZ 编辑、Undo | 原生 | 保留 | `bookmarks.rs` 与菜单实现 200 条记录、坐标/名称编辑、替换、删除、传送和撤销。 |
| 传送/撤销/自动驾驶独立快捷键 | 原生 | 保留 | trainer 快捷动作与 30 条任意菜单行绑定共用宿主键盘/手柄输入和冲突检查。 |

### 行人、模型与动物

| 能力 | Rust | C++ | 差异/实现 |
| --- | --- | --- | --- |
| 2,535 行人、310 动物、类别/栖息地 | 原生 | 保留 | `people.rs` 和目录。 |
| 生成、数量、默认服装、模型外观应用 | 原生 | 保留 | `people.rs`、`outfit.rs`。 |
| Become、Play as Nearest/Selected、Copy Nearest、返回自己 | 原生 | 保留 | `swap.rs`、`people.rs`。 |
| Saved NPCs 衣物记录与重生 | 原生 | 保留 | `appearance.rs` 支持扩展至 200 槽，记录模型、服装、套装及组件外观。 |
| Saved Character Looks、150 收藏、生成或变身 | 原生 | 保留 | `appearance.rs` 持久化 150 个模型/外观索引，菜单支持生成、变身和取消收藏。 |
| 0.11 Wear Their Look、Match Their Body、隐藏外观重建 | 原生 | 保留 | `wearlook.rs` 保存两名主角的原始/所选/预期组件，按身体匹配并以受限周期重建。 |
| Phone Guard、Fight Like Player、健康/武器/标志转移恢复 | 原生 | 保留 | `swap.rs` 监测借用角色的手机并安全返回；`asplayer.rs` 转移并在离开时恢复健康上限、阵营/人格/战斗风格、武器、阻挡标志及可选完整 flags。 |
| 原角色跨重启恢复与持久角色记录重建 | 原生 | 保留 | `swap.rs` 将原主角身份/模型与会话内实体句柄写入恢复记录；重启后丢弃过期句柄，按持久角色身份重建原角色并返回。 |
| 动物键盘/控制器、输入边沿和抑制 | 原生 | 保留 | `animals.rs`、`input.rs`，接宿主合并输入。 |
| 鸟类自主飞行循环、起降、相机方向、悬停 | 原生 | 保留 | Rust 逐帧状态处理。 |
| 攻击/扑击/击退/伤害、跳跃、叫声 | 原生 | 保留 | 有对应调用与行为分支。 |
| 水生动物与狗的专门分支 | 原生 | 保留 | 模型必须具有相应游戏动作。 |
| 保镖跟随/同乘/驻守/攻击/武装、不背叛 | 原生 | 保留 | `bodyguards.rs` 有 7 人队伍、关系/编队重建、威胁与玩家射击协助、同乘、受击/背叛检测及恢复。 |
| 警察服装不作为保镖 | 上游限制 | 保留限制 | 游戏关系行为约束。 |

### 玩家、档案、关系、武器与装备

| 能力 | Rust | C++ | 差异/实现 |
| --- | --- | --- | --- |
| God、隐身、伤害防护、No Ragdoll/爆炸硬直、无跌落伤害 | 原生 | 保留 | `player.rs`、`toggles.rs`。 |
| Unlimited Focus / Refill Focus | 原生 | 保留 | `abilities.rs` 以 250 ms 周期补充 Focus，并提供独立 Refill；按角色能力状态读写。 |
| 快速回血：1.5 s 延迟、每 0.5 s 4% | 原生 | 保留 | `abilities.rs` 按上游间隔、受伤延迟和 4% 最大生命值步进恢复。 |
| 护甲/背心档位读数、跑速至 5x、Super Jump 2–50/前冲 | 原生 | 保留 | `abilities.rs` 提供护甲读数/补满、5x 跑速、2–50 m 跳高、前冲及落地保护。 |
| Noclip、第一人称、自由飞行 | 原生 | 保留 | Rust 自有运行时实现。 |
| Wanted 0–6、锁星、Never Wanted | 原生 | 保留 | `wanted.rs`、`toggles.rs`。 |
| Clear Heat 三种身份图标记录 | 原生 | 保留 | `heat.rs` 记录并恢复衣物、外观和载具身份图标，含支持版本校验。 |
| 现金/银行、上限、Lock Cash / Lock BuckMe | 原生 | 保留 | `wallet.rs`，仍受游戏数值限制。 |
| Jason/Lucia 独立犯罪档案、-100..10 分数 | 原生 | 保留 | 新 `progress.rs`，沿用阈值与 condition 规则。 |
| 档案锁捕获实际分数/condition、编辑重捕获、周期恢复 | 原生 | 保留 | 不只锁显示选项。 |
| 关系 0–100、等级阈值、受阻状态、临时上下界恢复 | 原生 | 保留 | 临时写后恢复，延迟等级更新绑定同一对象。 |
| 关系锁和周期恢复 | 原生 | 保留 | 与旧粗粒度关系开关互斥，避免争写。 |
| 逐项武器名/分类/有效性筛选/发放 | 原生 | 保留 | `weapons.rs`。 |
| Refill/Remove All、Infinite Ammo、No Reload | 原生 | 保留 | 当前武器/弹种容量处理和持续 tick。 |
| 六种 Impact：Off/爆炸/燃烧/传送/删除/推力 | 原生 | 保留 | 射击/命中处理。 |
| Explosion Type 0–80、Size 0.1–10、Sound、One-Hit | 原生 | 保留 | 菜单、双向调节、配置保存完整接线。 |
| Drop Current Weapon | 原生 | 保留 | 游戏原生调用。 |
| 六身体槽：2 长枪/2 手枪/1 近战/1 投掷物 | 原生 | 保留 | 读取 carry class，按类规划/清理、保留未选槽。 |
| 预设、当前列表、Builder、Equip、From Current、Clear | 原生 | 保留 | 新 `feature_menu.rs`，正常 trainer 面板内完成。 |
| 装备保存/编辑/覆盖/另存/重命名/删除 | 原生 | 保留 | 32 个装备；Unicode 名称按字符限长，删除确认。 |
| 实际完成/部分失败提示、工作中持续显示 | 原生 | 保留 | 等待背包事务完成，报告成功/失败/超出槽位项。 |

### 服装、Character Looks、Body Shape

| 能力 | Rust | C++ | 差异/实现 |
| --- | --- | --- | --- |
| 6,311 件服装、43 分类、性别筛选、未拥有物品 | 原生 | 保留 | 内置 TSV 目录接入角色/所选 NPC 衣柜、分类与性别筛选、搜索及未拥有物品装备。 |
| 任意 NPC 当前衣服读取、穿脱、Take Off Everything/Put Back | 原生 | 保留 | `outfit.rs`，保留现有模型/有效目标过滤。 |
| Stay Undressed、身体细节、玩家/NPC 拷贝外观 | 原生 | 保留 | `wardrobe.rs`、`appearance.rs` 保存原始外观并重建可恢复的服装组合；Inspector 支持双向复制。 |
| 保存 outfit、200 槽、全部物品单次构建恢复 | 原生 | 保留 | outfit 持久化、扩展槽和组件/物品级恢复由 `appearance.rs`、`metaped.rs`、`wardrobe.rs` 实现。 |
| Character Looks 全部模型自带/未自然出现的外观 | 原生 | 保留 | `appearance.rs`、`wearlook.rs` 提供模型 look 枚举、150 收藏、应用、生成和变身联动。 |
| Jason/Lucia Body Fat、Muscle、体型 | 原生 | 保留 | `body.rs` 的游戏体型/等级路径。 |
| 36 身体滑块、部位 Fat/Muscle、原值与抗覆盖 | 原生 | 保留 | `bodyshape_data.rs`、`bodyshape.rs` 实现六组滑块、基准值捕获、周期写回和恢复。 |
| Body Size 至 125%、30 面部滑块 | 原生 | 保留 | `bodyshape.rs` 提供体型与面部页，并校验当前支持的游戏签名。 |
| Clothes Fit、Bounce、站姿、两角色独立保存 | 原生 | 保留 | `bodyshape.rs` 按 Jason/Lucia 分开保存 fit、bounce、站姿；`bodyshape_pose.rs` 处理骨骼姿态。 |
| Body Shape EXP、版本/签名约束和退出恢复 | 上游限制 | 保留 | 原实现也依赖特定游戏版本，不承诺跨版本。 |

### NPC Inspector、导演、世界与显示

| 能力 | Rust | C++ | 差异/实现 |
| --- | --- | --- | --- |
| 扫描/选择/标记、冻结/克隆/删除/武装 | 原生 | 保留 | `inspector.rs` 提供半径扫描、排序选择、地图标记、锁定任务及全部目标操作。 |
| 所选 NPC 换衣/完整衣柜/Character Looks/Play As | 原生 | 保留 | 所选 ped 与玩家共用衣柜、外观、look 和变身入口。 |
| 逃跑/攻击/举手、1,424 scenario、目标/方法/停止 | 原生 | 保留 | Inspector 动作、scenario 目录和运行/停止入口均已接入。 |
| 独立 animation dict/clip 播放 | 上游限制 | N/A | scenario 目录不等于独立 clip 播放。 |
| Freecam、速度/FOV、脱离相机回退 | 原生 | 保留 | `director.rs` 管理相机候选、速度/FOV、失败回退和可逆恢复。 |
| Ghost Observer 冻结/隐身/忽略/恢复 | 原生 | 保留 | 与 freecam 状态组合，并记录/恢复玩家与实体状态。 |
| Clean Recording/Hide From Capture/OBS/HUD 隐藏 | 原生 | 保留 | 宿主捕获排除/显隐；C++ HUD 图元已接宿主绘制。 |
| 时间、冻结时间、慢动作 | 原生 | 保留 | Rust 时间与 timescale 基础路径。 |
| timescale 精细调节/全部预设 | 原生 | 保留 | `world_controls.rs` 保存并以 0.05 步进调节 0.05–1.0 倍时间倍率。 |
| 166 天气（主列表/Classic/四季/Mission） | 原生 | 保留 | 新 `weather.rs`、`data/kerosene-weather.tsv`；按实际源码条目数。 |
| 立即应用/云层、Keep、游戏 remap 跟随 | 原生 | 保留 | 上游 7-cell 参数、500 ms 检查，避免逐帧重复施加。 |
| Rain 模块、六档 Wind、Snow/Blizzard/Snow Day、闪电 | 原生 | 保留 | 雨雪互斥；hail 时间周期及签名约束雪覆盖值；仍属 EXP。 |
| 恢复天气循环/先前天气/风/自有 timecycle | 原生 | 保留 | 不清其他脚本持有的 modifier。 |
| Clear Area 类别/半径/Spare Story/Keep Clear 每 1.5 s | 原生 | 保留 | `world_controls.rs` 提供范围、目标类别、保护剧情角色及持续清理。 |
| Reveal Map | 原生 | 保留 | `map_reveal.rs`，增量任务可取消。 |
| 密度/冻结交通、Riots/Flee/No Police/重力 | 原生 | 保留 | `world_controls.rs` 提供交通/行人密度、冻结、逃跑、无随机警察、暴乱和重力控制。 |
| Force Mission Fail | 原生 | 保留/EXP | 有单独强制失败操作并带二次确认。 |
| 直接 Skip Mission | 上游限制 | N/A | zlarp 自有功能不冒充 Kerosene 已实现项。 |
| 速度表 km/h、mph | 原生 | 保留 | Rust 基础速度表，C++ HUD 接宿主。 |
| 其他单位、峰值、距离/位置编辑 | 原生 | 保留 | `speedometer.rs` 支持 mph/km/h/m/s、三种位置、峰值与重置、移动速度回退读数。 |
| Visuals 类型/范围/数量/颜色、Waypoint/Crosshair/Radar/Info/Blips | 原生 | 保留 | `visuals.rs` 暴露 ESP、雷达、信息栏、准星、地图 blip、分类过滤、颜色与样式设置。 |

### Addon、输入、设置与语言

| 能力 | Rust | C++ | 差异/实现 |
| --- | --- | --- | --- |
| 本地 ASI/DLL 识别 `kerosene_addon_init`、加载/重扫 | 原生 | 保留 | `addons.rs`；C++ loader 改为每 3 s 重扫。 |
| 总开关/单独启用、菜单页/子页/动作/数值/列表 | 原生 | 保留 | 对应 ABI 与菜单接线。 |
| Addon 按菜单行保存值、初始化后分帧延迟恢复 | 原生 | 保留 | `addons.rs` 按菜单/行保存显式标记的 toggle、int、float、list、text；init 后排队调用 typed callback，每 tick 限量恢复，不重放 action。 |
| `add_data` 载具/人物/scenario/地点、`add_location` | 原生 | 保留 | 进入目录与菜单构建，不再是 `NOT_ACTIVE` stub。 |
| tick、实体事件、typed 设置和可见状态 | 原生 | 保留 | Rust ABI 提供分帧 tick、限额队列事件、typed 值回调、状态标志与通知；菜单开合、清空效果、数据重载、载具/行人生成、落地传送、Play As 和清洁模式均有对应事件。 |
| 每次调用 SEH、累计错误隔离、ABI 1.1 回调边界 | 原生 | 保留 | `foreign.rs` 为每个外部回调提供 SEH 边界，`addons.rs` 按 60 秒窗口累计故障并自动停用；ABI 函数表与结构布局沿用公开头文件。 |
| Addon ABI 字符串/列表逐项上限 | 原生 | 保留 | `addons.rs` 按公开 ABI 逐项限制 ID、标签、说明、选项、选项数与文本；UTF-8 截断不破坏字符边界，列表越界/空指针按无效句柄失败。 |
| Addon ABI 可配置资源限额与超限语义 | 原生 | 保留 | Addon Settings 提供 Kerosene 对应的 12 项限额及步进；运行时接通每 addon 作业/全局队列、每页活动条目与 4096 累积槽位、页数、订阅、排队事件、目录数据、通知节流、日志速率、故障窗口/次数、慢回调告警和保存值开关。事件负载另限 64 KiB。 |
| 键鼠、Xbox/PS/Switch 宿主合并输入 | 原生 | 保留 | `input.rs`、HLE GameInput。 |
| 打开菜单/第一人称/车辆跳跃可配按键与手柄 | 原生 | 保留 | 遵守宿主保留键。 |
| 30 任意菜单行绑定、修饰键/上下文/Keep Game Input/Try | 原生 | 保留 | `bindings.rs` 支持 30 条持久绑定、组合键/手柄键、上下文、保留游戏输入和试用。 |
| Remember Options、忘记配置与不重放破坏性动作 | 原生 | 保留 | 所有内置可配置项经 `remember` 门控写入类型化设置文件；关闭记忆会停止读写，忘记会清除配置且保留当前会话值，重新开启建立新周期。Addon 的 toggle/int/float/list/text 行按 ABI 显式保存，并在初始化后分帧延迟恢复；action 不保存也不重放。 |
| zlarp 共享语言策略 | 原生 | 接宿主 | `larp_core::i18n`，不增加第二套语言选择器。 |
| 静态标签/帮助/状态、动态目录名 | 原生接线 | 接宿主 | `lang.rs`、`locales/*.json`；已有上游译文保留，缺译文用共享英文回退。意/波/繁中等不能算全部人工译完。 |
| 0.11.1 新文案进入共享语言目录 | 原生 | 接宿主 | Mod Shop / Saved Vehicles / Versions / Wheels & Tires 的 29 条新文案已补进全部 11 个 `locales/*.json`（含 10 种译文），`menu::tests::every_menu_string_uses_the_shared_translation_catalog` 与 `larp-core` 构建脚本的“每种语言必须译全”断言均通过。 |
| 用户装备/人物名称 | 原生 | 保留 | 原样显示、Unicode 编辑与保存，不当成翻译 key。 |
| 工作提示持续至完成 | 原生 | 保留 | Rust ACTION_BUSY、C++ busy/queued 接宿主状态区。 |

## 0.12.0 增量（本轮）

上游 `9bdbe08`（0.11.1）→ `fa6cc9a`（0.12.0-alpha）是一次大版本：`src/` 新增约 4.9 万行（Spooner 2,402、Sandbox 2,548、NPC 服装目录 3 万行、Hash 生成 651、Failsafe 603、Training 700、Reset 181、Wallet 173 等）。本轮先把 **C++ 备用后端整树同步并接通**，Rust 侧先落地数据目录；新功能的 Rust 原生实现列为待移植。

### 已落地

| 能力 | Rust | C++ 备用 | 落点 |
| --- | --- | --- | --- |
| 0.12.0-alpha 整树同步（含 Spooner、Sandbox、Training Levels、Spawn by Hash、Extra Pieces、Failsafe、Reset Kerosene、Swap Character、BuckMe 交易入账） | 部分原生（Training Levels 已落地，其余见下表） | 保留 | `native/kerosene/src/` 全量更新；`native/kerosene/data/objects.txt` 新增并纳入 `cpp_backend.rs` 的 `DATA` 嵌入 |
| 宿主桥新增符号：`ui::panelLook/textWidth/fitText/panelHGrad/panelVGrad/padButtonName/vhReloadable`、`i18n::languages/languageIndex/languageCode/setLanguage/load`、`pads::keepCameraPad/cameraPadKept`、`instance::status`、`updates::*` 空实现、`Hotkey::Spooner`（zlarp 层默认 `Home`） | 不适用 | 保留 | `native/bridge.cpp`；`ui::PanelLook` 用宿主强调色的中性深色面板近似，`updates` 关闭，`keepCameraPad` 记录但不接宿主输入过滤（`cameraPadKept()` 恒为 false） |
| 0.12 主循环接线：`trainingMenu/failsafe/sandbox/spooner::tick`、`spooner::drawHud`、`spooner/sandbox::recoverAfterReload`、`spooner::shutdown`、主菜单与 Spawner 页新增 Spooner / Sandbox / Spawn by Hash 入口 | 不适用 | 保留 | `native/bridge.cpp` `mainLoop/buildMenus/zt_stop` |
| `util.cpp` 宿主适配：`dataDir()` 走 `trainerDataDir()`；`writeFileSoon` 同步写（宿主进程内静态库不启上游短命线程）；`holdFiles` 保留 | 不适用 | 保留 | `native/kerosene/src/util.cpp` |
| 行人目录 2,540 人 / 27 分类与分类顺序（对齐上游 `tools/gen_ped_categories.py` 的 `ORDER`） | 原生 | 保留 | 重跑 `tools/trainer/import_kerosene_catalogs.py`（断言改为 2,540）生成 `data/ped-models.tsv`；`people.rs::catalog_category_rank` 按上游顺序；测试 `model_catalog_lists_protagonists_first_then_story` 更新为 2 个玩家模型 |
| `build.rs` 监视 `native/` 下每个文件（原先只盯目录项，源码同步后不重编 C++） | 不适用 | 保留 | `crates/larp-trainer/build.rs` |
| Training Levels 与 Health & Fitness（Jason/Lucia 力量/心肺/专注等级、锻炼进度、点数、锁、`training.ini`；Max Health/Max Stamina、Muscle/Weight、当前 Health、Max Out Training） | 原生 | 保留 | 新 `training.rs` 按 `training_data.cpp` 定位内存记录并校验可写区域，写前比对字节、同步属性/外观/奖励上限；`feature_menu.rs` 新增 `Training`/`TrainingLead` 页与行动作、文本输入；`menu.rs` 在「Money & Jason & Lucia」分区加 `Training Levels` 入口；`scriptthread.rs` 每帧 `tick`；`settings.rs`/`remember.rs` 纳入 `training.ini` 与重置；39 条新文案进入 11 个 `locales/*.json` |
| Spawn by Hash（按哈希或名字生成/变身/穿衣/装件/给武器/套预设，Recent 20 条 `spawn_by_hash.ini`） | 原生 | 保留 | 新 `hashspawn.rs` 按 `hashspawn.cpp` 的解析/类型判定/搜索/解析/动作规则实现：`parse`（0x/纯十六进制/8 或 16 位数字/十进制/负数/名称）、`Found` 与 `ResultItem`、模型类经 `IS_MODEL_A_VEHICLE`/`IS_MODEL_A_PED`/`IS_MODEL_VALID` 判定（未流送模型 `ensure_loaded` 后复查并缓存 256 条）、物品类按服装目录/`item_slots`/`IS_WEAPON_VALID` 解析、名称搜索（服装/武器/部件/载具/行人各 40 条）、动作走既有生成路径（`vehicle_spawn::spawn`、`people::spawn_story`+`appearance::select`、`swap::play_as`、`spawn::spawn_model`+`PLACE_OBJECT_ON_GROUND_PROPERLY`/`FREEZE_ENTITY_POSITION`、`wardrobe::wear_id`、`vehicle_shop::fit`、`weapons::give`、`vehmods::apply_preset`）；`feature_menu.rs` 新增 `HashSpawn`/`HashResults`/`HashRecent` 页、文本输入与动作，服装页加 `Wear by Hash`；`menu.rs` 在「Vehicles」分区加 `Spawn by Hash` 入口；`lang::format_text`、`wardrobe::wear_id`、`vehicle_shop::named_part/find_parts`、`spawn::entity_alive` 为配套接口；78 条新文案进入 11 个 `locales/*.json`（zh-CN/pl-PL 用上游译文，zh-TW 手写繁体，其余英文回退） |
| Ctrl+V 粘贴到文本框 | 原生 | 保留 | `feature_menu.rs` 文本编辑用键 11 接收剪贴板文字（按剩余字符截断并提示），进入编辑与导航键不变 |
| BuckMe 交易入账（Add/Set BuckMe、Fill the bank 走游戏交易） | 原生 | 保留 | `wallet.rs` 以游戏银行交易与余额校验替代直接写值；余额已满/交易未落地时不谎报成功 |
| Restore Character (Failsafe)（每主角恢复点、`restore_point.ini`、隐形修复） | 原生 | 保留 | 新 `failsafe.rs` 与 `metaped.rs`/`wardrobe.rs`/`wearlook.rs`/`swap.rs` 缺口函数：整点读取/按键/1:1 穿戴、恢复点编解码与 latest/golden、会话开始时与改变前自动取点、头身修复（按键 + 自身 look 0）、衣柜 worn 标志复位、单人/双人恢复、手动保存；「Character & body」分区入口；4 个单测 |
| Reset Kerosene（重置设置/角色/全部，备份到 `backup/reset-*`） | 原生 | 保留 | 新 `reset.rs`（两次按键确认、效果统一关闭、设置文件移到 `trainer/backup/reset-*`、`remember::hold` 阻止回写）与 `bodyshape::off/reset_all`、`visuals::reset`；「Menu」分区入口 |

### Rust 原生待移植（C++ 备用已有完整实现）

| 0.12.0 能力 | Rust 状态 | 说明 |
| --- | --- | --- |
| 物体（props）生成 | 待移植 | `data/objects.txt` 已随 C++ 目录同步，Rust 侧尚无生成/浏览器入口 |
| Spooner（自由镜头放置、选择/拖拽/旋转、对象浏览器、手柄、`objects.txt` 4,760 项） | 待移植 | 2,400 行 C++，含独立镜头与浏览器 UI，工作量最大 |
| Sandbox（24 种玩具：龙卷风、黑洞、载具枪、超能力拳等） | 待移植 | 2,548 行 C++ |
| NPC 服装 Extra Pieces（10,001 件、5 个分组、按 NPC 键值穿戴与回退） | 待移植 | 上游 `wardrobe_catalog.inc` 新增 3 万行；Rust 服装目录需另生成 TSV 与穿戴路径 |
| Swap Character 的 Match Body 换回（`swappedFrom` / `swapBack`，`state.ini`） | 原生（0.12.0 换回逻辑已移植） | 保留 | `swap.rs` 新增 `lead_now/swapped_from/note_swap/swap_back` 与 `state.ini` 的 `swapped_from` 键；`wearlook::start` 在 Match Body 换人后 `note_swap(旧主角)`，`wearlook::restore`（Revert）成功后按需 `swap_back()`；`swap::switch_lead` 换回原主角时自动清除 |
| Wear Their Look 修复（#124 守卫、`pinKit`）、freecam/Noclip 原地踏步修复 | 待移植/不适用 | Rust 自有实现，未逐项对齐 |
| 0.12 新增文案的多语言译文 | 部分原生 | Training Levels 的 39 条文案与 Spawn by Hash 的 78 条文案已并入全部 11 个 `locales/*.json`（共 20,776 条/语言，Failsafe 与 Reset 新文案已并入）：Spawn by Hash 的 en/pl/zh-CN 用上游全量译文，zh-TW 手写繁体，de/es/fr/it/pt-BR/ru/tr 英文回退；Training Levels 的 39 条中 de/es/fr/pt-BR/ru/tr 有上游 26 条译文 + 13 条英文回退，it 英文回退；其余 0.12 新功能落地时再并入上游 8 种语言译文 |

### 0.12 C++ 备用已知适配限制

- 更新检查（`updates`）在宿主内恒关闭，设置页显示 `zlarp`。
- 语言列表只有一项（宿主统一语言），`i18n::setLanguage` 拒绝切换。
- `pads::keepCameraPad` 不接宿主输入过滤：Spooner/自由镜头/隐身/Noclip 下 `cameraPadKept()` 为 false，冻结角色可能仍受手柄摇杆影响。
- `ui::PanelLook` 用近似深色面板；对象浏览器位置/字号可能和上游主题略有出入。
- Reset Kerosene 需要 `vhReloadable()`，宿主返回 false，因此重置在下次游戏启动时完成。
- `ui::Hotkey::Spooner` 在 zlarp 层默认 `Home`；宿主保留键（F5–F10/F12 等）仍优先。

## 0.11.1 增量（上一轮）

上游 `e185d44`（0.11.0）→ `9bdbe08`（0.11.1）的功能变化，及其在 Rust 后端的落点。

| 0.11.1 能力 | Rust | 实现 |
| --- | --- | --- |
| Mod Shop：车辆全部槽位、游戏为它列出的全部部件，按 Performance/Body/Wheels & Tires/Paint & Wraps/Lights/Windows & Interior/Police & Emergency/Plates/Advanced 分组，槽位与部件名取自 `data/vehicle_parts.txt` | 原生 | `vehicle_shop.rs`；分组顺序固定为上游 `kGroups`，目录未命名的槽位归 Advanced，游戏列出部件较多的槽位排在前面。页首显示当前车名与“游戏读到的槽位数”。 |
| 槽位页：Stock（Kerosene 改动前的部件）、Remove、命名部件/颜色/未命名原厂部件的排序与 `%s %d (factory)` 标号、油漆颜色词 | 原生 | `vehicle_shop::label`、`colour_words`、`stock_of`；颜色取自游戏道具色，缓存一次。Remove 在槽位为空时显示 “Empty”。 |
| Full Upgrade 只改性能（engine/brakes/gearbox/suspension/intake/engine parts），按名字里的 Stage/Level/Tier 取最高档，外观不动 | 原生 | `full_upgrade`、`upgrade_slot`、`best`；跳过 boost/weight/drive/probuild_presets。 |
| Back to Stock：只放回 Kerosene 在**这辆车**上改过的槽位，记最近六辆车 | 原生 | `stock_items`、`remember_stock`、`back_to_stock`。 |
| Random Look：body/rims/tires/livery/lights 槽位随机，性能与尺寸不动 | 原生 | `random_look`。 |
| Parts for This Vehicle：该模型其他 kit 预设带的部件（`data/vehicle_model_parts.txt`），按游戏说的槽位归类，用游戏自带 add 装上 | 原生 | `more_parts`、`model_parts`；每模型读一次并缓存。 |
| Every Part in the Game：按槽位列出全游戏部件，可搜索，上限 800；元数据槽位与游戏槽位原生一致性抽样，不一致时每帧 1000 个逐项分类 | 原生 | `every_part`、`read_catalog`、`tick` 中的分类推进；`catalog_progress` 显示百分比。 |
| 装上方式：先卸下槽位里的部件，再走 fit 原生，0.4 s 后回读槽位；被拒的再用游戏 add 重试一次；批量（Full Upgrade/Back to Stock/Random Look）结束报 “N / M” | 原生 | `fit_now`、`tick` 的 pending 队列与 `Batch`；一次会话只提示一次“游戏没收下”。 |
| Wheels & Tires 独立页：轮圈/轮胎/尺寸/倾角等槽位、Bulletproof Tires（0.5 s 重申）、Fix Tires（8 轮） | 原生 | `Page::VehicleWheels`、`set_bulletproof`、`fix_tyres`；页首显示当前车名。 |
| Show Every Slot：车辆没有的槽位也列出，用游戏 add 装上 | 原生 | `set_everything`、`slots`；空分组显示 “Nothing here”。 |
| Saved Vehicles：车辆 1:1 存档（模型/版本/kit/preset/全部槽位与部件/槽位外部件），10 槽起步、每次 +10、上限 200；生成后按存档还原并报 “N / M” | 原生 | 新 `vehicle_saved.rs`（`vehicles_saved.ini`）、`Page::VehicleSavedSlots`；`vehicle_spawn::SPAWNED_NOW` 提供新生成车辆。 |
| Versions：某模型的每个 kit 与每个 preset（游戏自带的漆/内饰/涂装/部件） | 原生 | `Page::VehicleVersions` + `vehicle_shop::kits_of`，生成走 `menu::spawn_unique`（preset）。生成器里对任意载具行按 Right 打开该模型的 Versions（`feature_menu::open_versions`，`VERSIONS` 记住所选模型），不再只限“你正在开的车”；Spawner 页仍保留 “Versions of This Vehicle” 入口。 |
| Brake Power：Stock/2x/3x/5x/10x/Instant，仅驾驶位、在地面、非水面/船、非 Noclip/传送、非文本框；只在向前滚动时生效 | 原生 | 新 `vehicle_brake.rs`（`vehicle_brake.ini`），接在 Vehicle Modifications 页。 |
| Auto Repair 只修有损伤的车（引擎/车身/油箱未满或爆胎），不再把转过的炮塔复位 | 原生 | `toggles::damaged`。 |
| Delete Current Vehicle / Delete Last Spawned 持续重试（先清座位任务、玩家移出车外、最多 10 次 × 100 ms） | 原生 | `spawn::delete_vehicle`，菜单三个删除入口。 |
| Density None 进一步：关随机火车/船、环境车生成范围 0、每秒清理 100 m 内交通或行人，绝不删玩家/玩家车/保镖/剧情角色/Kerosene 生成物；只清行人时保留车内所有人 | 原生 | `world_controls` 的 `Sweep`、`clear_kind`、`worker` 的每秒 sweep；`shutdown` 恢复火车/船。 |
| Heat：星星还在时记录是 6/1、6/5，判据改为“第二个计数 ≤ 第一个”而不是相等 | 原生 | `heat::tier`。 |
| Wear Their Look：守卫一秒一次（原 0.5 s）；游戏反复放回的部件（同一批 60 s 内回潮 3 次）永久不再处理，写入 `wear_look.ini` 的 `<lead>_settled` | 原生 | `wearlook` 的 `settled`/`last_fixed`/`same_again`。 |
| Wear Their Look 的 `countable()` / `missingBody`：只有衣物、饰品、头发和 BODY 部件值得按件恢复；纹身、妆容、指甲等建不出也换不掉的部件不参与守卫判据 | 原生 | `metaped::listable`（covering+accessory+hair）与 `metaped::build_part`（18 个 head/body 类目，与上游 `kBody` 表逐项一致）；`wearlook` 的 `settled_body` 与 `needs` 过滤按此判定。 |
| 载具行显示游戏自带的英文名（`Streamer 216-C`、`Alvino V1`、`Elegy (1990)`），生成器搜索同时命中模型名 | 原生 | `data/vehicles.txt` 每行补 `title=`；`menu::Entry::label()` 供目录行、生成提示使用，搜索 hay 追加模型标识；`car::vehicle_label` / `title_of_name` 供 Mod Shop、Versions、ESP、车库页使用。 |
| Brake Power 只在道路载具上生效（船、飞机、拖车/列车不生效） | 原生 | `vehicle_brake` 改调 `car::road_vehicle`（与 Grip 同一判据），不再只判 `MODEL_A_BOAT`。 |
| Show Every Slot、Bulletproof Tires 跨会话记忆（Remember Options 覆盖每一行） | 原生 | `trainer.ini` 新增 `shop_every_slot` / `tires_bulletproof`，`settings::load` 恢复、两个开关动作即时保存。 |
| Saved Vehicles 保存后报告槽位数与部件数；槽位行显示 “N Slots / M Parts” | 原生 | `vehicle_saved::save` 的通知与 `value()`。 |
| 删除载具持续重试并记录第几次成功、或几次后仍存在及占座情况 | 原生 | `spawn::delete_vehicle` 的 `vehicles:` 日志行。 |
| `vshop` 的槽位/部件统计与目录一致性日志 | 原生 | `log::detail`（仅 `trainer.dev` 存在时写入，避免正式版日志膨胀）：目录装载、单车槽位/部件数、槽位原语抽样一致率、Full Upgrade 选择、每次 fit 的 `槽位 部件: 旧 -> 新`；fit 被拒另有 `log!` 行（正式版保留）。 |
| 速度表/ESP 的 0.11.1 改动（重绘节流、i18n） | 不适用 | Rust 侧是自有渲染与翻译路径，无对应重绘问题。 |

### 0.11.1 仍未对齐

- `perf_log=1`（上游 0.11.1 新增：每 10 s 把最慢的步骤写进日志）。Rust 侧没有等价的逐步计时；性能问题目前靠 `trainer.dev` + `log::detail` 的模块日志定位。C++ 备用后端的 `perflog` 是空实现（见上文），两个后端在这点上一致。
- 上游 `vshop` 日志写到 `ViceHook.log`，Rust 写 `trainer.log`；文件名不同，内容已对齐。
- 模型释放（上游 `game::releaseModel` → `SET_MODEL_AS_NO_LONGER_NEEDED`）。Rust 的 `spawn::ensure_loaded` 走的是底层流式请求（`base+0x4ce0`，`requester=1`），与上游的 `REQUEST_MODEL` native 不是同一条计数路径：配错一次释放会把正在用的模型从流式堆里踢掉，比不释放更危险。因此本轮不移植释放，只在 `ensure_loaded` 失败时记录模型名与哈希。要补这一项，应先把请求也换成 native，两者成对再验证。

## 本轮：载具静止遗留观察点——作业队列与 worker 阻塞

上一轮修掉 `GET_ENTITY_VELOCITY` 写错哈希（把车速写零）后，日志里留下一个观察点：`multiplayer::sample_local` 的载具分支大约每 10.4 秒才成功采样一次。原因不在采样本身，而在脚本线程的作业队列：

- `sample_local` 每轮 worker（50 ms）发 3 次阻塞 `scriptthread::call`（朝向、状态、载具），每次各自入队一个 job，各自 `recv_timeout(5 s)`；队列一堵，三个调用各等满 5 秒，正好约 10 秒一轮。
- `scriptthread::on_tick` 每帧只取 `MAX_JOBS_PER_TICK = 8` 个 job。脚本线程 25 fps 时只能排空 200 个/秒，而 worker 侧各模块（采样、检查器、衣柜、自动驾驶、世界清理、`call_in` 的 21 处等）入队的 job 远多于此，队列常年顶在 `MAX_QUEUED_JOBS = 1024` 上限。

修复（不改任何模块行为）：

| 改动 | 落点 |
| --- | --- |
| 每帧先按原样取 8 个，若队列仍深则继续取，单帧上限 128 个且限时 2 ms，避免把游戏帧拖长 | `scriptthread.rs::on_tick` 的 jobs 段（`MAX_JOBS_BURST`、`JOB_BUDGET`） |
| `sample_local` 三次阻塞调用合并为一次 `scriptthread::call`，一轮 worker 只入队一个 job | `multiplayer.rs::sample_local` |
| 作业队列与 worker 循环观测进 pace 行：`jobs queued/run`、`calls ok (avg ms)/full/timeout`、`queue/peak`、`worker passes/each/longest`、`slowest <模块> <ms>` | `scriptthread.rs` 的计数器与 `say_pace`；`lib.rs` worker 循环用 `step!` 宏逐步计时并调 `note_worker_pass`/`note_worker_step` |

下一份运行日志的 `script thread:` 行若出现 `timeout` 或 `queue` 接近 1024，可直接看 `slowest` 指出的模块；若 `calls ... timeout` 为 0、`worker ... ms each` 在 50 ms 左右，则说明队列已不堵塞。

**第二处真因（日志 `1797270920` 定位）**：队列修复后日志显示 `queue 0 peak 2`、`0 full 0 timeout`，但 worker 每轮仍要 5–10 秒，`slowest` 指向 `garage`/`menu`/`inspector`/`multiplayer` 恰好 5000/10001 ms。原因是 `gamethread.rs::call` 把 `QUEUE.try_lock()` 的 `MutexGuard` 一直持有到 `recv_timeout(5s)` 结束，而游戏线程的 `gamethread::on_tick` 也是 `try_lock` 取队列——作业永远无法被取走，每次调用必等满 5 秒。`garage::inventory/items`、`wallet::refresh`（经 `menu::tick`）、`inspector`、`multiplayer` 都走它，于是 worker 几乎只剩每秒一轮，`sample_local` 也就每 10 秒才跑一次。修复：入队后先释放锁再等待。顺带修正 pace 行的 `longest` 恒为 0（`queue_sample` 每次调用都 `swap` 清零，改为只在打印时清零）。

## 本轮：运行日志、生成稳定性、预览卡

### 运行日志

`log::action`：操作与它的结果，正式版也保留，并且同时写到进程标准输出——宿主把 stdout 收进 `logs/release-*.log` / `play.log`，启动行 `trainer        enabled; …` 就在那里，所以同一份运行日志能看到整场发生的事。行首与启动行同一列（`trainer` 补齐 15 列）。`log::line` 保留原语义（正式版只留错误类行），通过过滤的行也镜像到运行日志；`log::detail` 仍是 `trainer.dev` 专属。

落点：`menu::queue_job` 的每条动作结果（`menu: <result>`）、忙时被拒的动作、载具生成全过程（请求、模型就绪、实体建立、完成时的坐标/朝向/删了几辆/是否入座、每种失败原因）、生成后下沉被放回。

### 载具生成（对照 `vehicles.cpp` `spawnNow`）

| 上游做法 | 本轮落点 |
| --- | --- |
| 1. 先腾位置：删掉本生成器造过、你没坐的车 | `vehicle_spawn::spawn_mode` 在选点**之前**删除（原实现是生成成功后才删）；`Despawn Previous` 关时保留 `limit-1` 辆 |
| 2. 你所在的车在生成期间冻结，生成后解冻 | `freeze()`（`FREEZE_ENTITY_POSITION`），失败路径同样解冻 |
| 3. 选点把现有车（含你所在的车）算进去 | `spot()`，判据未变 |
| 4. 新车头一秒被监视，下沉就放回 | `vehicle_spawn::tick()`（接在脚本线程 tick 链上）：`SET_ENTITY_COORDS` + `SET_VEHICLE_ON_GROUND_PROPERLY` |
| 生成期只走一次脚本线程往返 | `spot()` 的四个道路探针合并成一次 `st::call`（原为最多四次，每次 5 s 超时，最坏 20 s 都停在“正在生成”） |
| 一切 `handle_of` 都在脚本线程 | 生成路径三处（找实体、入座确认、旧车比对）都放进 `st::call`；跨线程调游戏函数是标题在自有线程里崩掉的一种来源 |
| pin 的脚本任务：只有看到 status 5 才归还，超时的一律留在 pinned | 与 `vspawn::finish` 一致（上游注释：释放仍在运行的任务在 ViceHook 自测里弄坏过堆）。超时日志写明 `left pinned` |

### 生成后卡死 20 秒的根因（本轮修复）

进游戏日志给出的顺序：生成完成 → 立刻开始卡 → 20 s 后 `larp_gpu::stall` 报 `no frame begun for 20 s`、`title-main: Simulation … 20131 ms` → 再过 10 s 标题自己的工作线程写 0 崩溃（`+0x29e0880`，`mov dword ptr [0], imm32`）。**崩溃是看门狗对卡死的处置，不是原因。**

原因是队列自锁，不在生成本身：

- `scriptthread::on_tick` 在**游戏更新内部**跑（挂在 `PLAYER_PED_ID` 原生处理器上，线程就是 title-main）。
- `gamethread::on_tick` 在 `after_game_tick` 跑，即游戏更新**返回之后**。
- `vehicle_tracker::tick`（脚本线程）无条件调 `spawn::clear_slot` → `gamethread::call` → 把工作排进只有更新结束后才排空的队列，然后 `recv_timeout(5 s)`。
- 更新结束不了，因为脚本线程还在等它：每次 5 s。车本来没有追踪器，`clear_slot` 返回 0，于是按 0/250/1500/5000 ms 重试四轮 → **4 × 5 s = 20.1 s**，与日志的 20131 ms 完全一致。之后看门狗约 30 s 时报错退出。

修复（两层）：

1. `scriptthread::in_tick()`（tick 期间置位，`Ticking` 守卫保证异常路径复位）。`gamethread::call`、`scriptthread::call`、`scriptthread::call_in` 在 tick 内**就地执行**：排进队列只会等到超时，因为排空它的就是当前这个 tick（或它所在的游戏更新之后）。Kerosene 的 worker fiber 本来就是在游戏更新内部调这些函数的，就地执行才是它验证过的位置。
2. `vehicle_tracker::tick` 先读槽位再决定是否移除（对齐上游 `look()`）：没有追踪器就直接跳过，不再为“移除一个不存在的东西”做四次游戏调用。

回归测试：`a_job_asked_for_inside_the_tick_runs_on_this_thread`（`runs_here` 决策函数）。

### 预览卡

`preview::Card` 增加 `alts`：一个卡先按 `key` 找图，再按 `alts` 逐个找。原因是用目录里的图与目录键来自不同来源——武器按名字列（`ADB-FRA` → `weapons/adb-fra.jpg`），武器槽里存的是哈希；捕获的车按存档名（用户自己起的名），图是模型的。

| 卡片 | 首选键 | 兜底键 |
| --- | --- | --- |
| 生成器车辆/物件行 | 模型标识（`emerus`） | — |
| Versions 页（新增卡片） | 模型标识 | — |
| 捕获的车 | 存档名 | 模型标识 |
| 配装武器槽 | 武器名 slug（`adb-fra`） | 哈希（`0a1b2c3d`） |

`docs/trainer-preview-cards.md` 已按实际命名改写。目录里现有 `vehicles/`（312 张，模型标识命名）与 `weapons/`（53 张，武器名命名），与 `data/vehicles.txt` 的 327 个模型标识逐一比对无缺；`peds`、`animals`、`clothing`、`equipment`、`props`、`liveries` 六个目录尚无图片，卡片按设计留名与详情。

## 本轮：改装店卡死、退格返回、配置项、喷漆数值输入

### 改装店一打开就卡死（根因与修复）

`vehicle_shop.rs` 里**没有一处** `scriptthread::call` / `gamethread::call`：`car()` 直接调 `native(ENTITY_MODEL)`、`vehmods::inspect()`（游戏函数 `base+0xd35050` / `+0x4e68150`）、`slot_list`/`slot_parts`（游戏列表分配器与释放），而这些调用发生在**宿主输入轮询线程**（`pump_host_keys` → `feature_menu::key` → `Panel::rebuild()` → `Page::VehicleShop` / `Page::VehicleWheels`）。游戏原生不是那条线程的：同一类跨线程调用就是标题在自有线程里崩掉的来源。

修复分两步，第二步是这一轮做的（第一步“读也编组并等待”仍会在输入线程等游戏 tick，见下一节）：

| 问题 | 落点 |
| --- | --- |
| 页面构建线程直接调游戏 | 页面只读缓存；缺的缓存**请求**脚本线程的 tick 去补，`GEN` 变动时页面自己重建（`vehicle_shop::generation`） |
| 每个槽位都重新解析实体 | `vehmods::slot_of(info, slot)`：一次 `inspect` 读全部槽位（原来是 40 次 `inspect`） |
| 颜色一列一次原生 | `warm(&items)` 只入队，`tick` 每帧解 512 个；`colour_of` 未命中返回 `-1`（页面显示哈希名，补上后重建） |
| 目录抽样、车型部件、改色、补胎 | 抽样与分类、车型部件列表都在 `vehicle_shop::script_tick` 里做；改色/补胎仍是动作（worker 等结果） |

任何改动（fit / Full Upgrade / Back to Stock / Random Look / 存档还原 / 散件加装）末尾置 `stale()`，下一个 tick 只重读每槽当前件（`reread_current`），不重读 40 个槽位的部件表。

### 插件设置页退格无法返回

`menu.rs` 的返回链处理了 `addon_page`、`addons_open`，唯独漏了 `addon_settings_open`，于是设置页按退格什么都不做。补上（返回主菜单，见下一节为什么不是返回插件列表）：
### 生成器配置项

`No Trackers` 与 `No Key Needed` 两个开关本来只有根菜单有（`Row::Action(99/100)`），生成器页面没有；上游 `vehicles.cpp` 的生成器菜单是把它们和 `Spawn Inside` / `Despawn Previous` / `Placement` / `Spawn Limit` 放在同一页。`vehicle_spawn::rows()` 补到 7 行，`change()` 处理 5/6 时翻 `vehicle_tracker::ENABLED` / `vehicle_key::ENABLED` 并 `settings::save()`（这两个键早已在 `settings.rs` 的 `no_trackers` / `no_key` 里持久化，只是没有入口）。

### 喷漆颜色直接输入数值

步进是 ±5，游戏里需要 201 的颜色永远落不到。喷漆页新增两行 `Type Primary RGB` / `Type Secondary RGB`，走既有文本输入通道（`Edit::PaintRgb(bool)` → `vehicle_custom::set_rgb`）：接受 `200 20 20`、`200,20,20` 或 `#C81414`，写入后按 `Live Paint` 决定是否立刻上身。

### 镜面漆 / 幻彩漆 / 彩虹漆（调研结论：上游没有）

`vehcustom.cpp` 全文只有 13 个 RGB 预设、主副色实时滑杆和氮气；没有 chrome / chameleon / rainbow 这类特殊漆，也没有 GTA V 式的直接改色原生——**GTA VI 的漆面是把 RGB 匹配到游戏约 4000 个漆面道具里最近的一个**。因此没有可移植的特殊漆。

游戏自己的特殊漆（若有）已经在改装店的 `Paint & Wraps` → `Every Part in the Game` 里逐项列出并可装；那条路径不受“最近匹配”限制。

## 本轮：空菜单、全槽位卡死、服装性别筛选

### 1. 从插件菜单返回后主菜单变空

插件设置页（`Row::AddonSettings`）是从**根菜单**打开的，插件列表里没有它的入口行；而返回链把它送回了插件列表。列表行来自 `crate::addons::root_pages()`，没装插件时它是空的——于是“返回”得到一张空菜单。上一轮补的退格正好把这个既有缺口暴露出来。

两处修：

```rust
// 返回链：设置页回到它被打开的地方
} else if m.addon_settings_open {
    m.addon_settings_open = false;
} else if m.addons_open {

// rebuild：列表为空时不留空菜单，落到根菜单
if m.addons_open {
    let pages = crate::addons::root_pages();
    if m.addon_page.is_none() && pages.is_empty() {
        m.addons_open = false;
    } else { … }
}
```

回归测试 `leaving_the_addon_list_with_no_addons_lands_on_the_main_menu`。

### 2. 显示全部槽位仍会卡死与崩溃（根因：页面在读游戏，且与 tick 互锁）

上一轮的“编组并等待”不够：`Page::VehicleShop` 在**输入线程**上构建，读一次要等脚本线程的 tick（500 ms 上限），而 tick 里的 `vehicle_shop::tick()` 又会 `feature_menu::refresh()` 去抢 `PANEL` 锁——输入线程正握着它。两边各等对方，`read_game` 就一路 500 ms 地超时；`Show Every Slot` 让 `slots(group)` 对 **196 个槽位**每个都 `listed()`（内部 `warm()` 一次往返），于是几十次 500 ms 连起来，就是 `stalls.log` 里反复出现的 `title-main: Simulation at 0x0 for 20xxx ms`（20 秒后看门狗 `0x80000003`，即崩溃）。

现在页面路径**完全不等待**：

| 机制 | 说明 |
| --- | --- |
| `script_tick()` | 挂到 `scriptthread::on_tick`（游戏更新内），所有游戏读都在这里；挂到 worker 的 `tick()` 只把留言交给菜单 |
| `generation()` / `bump()` | 缓存（快照、颜色、车型部件、目录）变化时 +1；`feature_menu::view()/key()` 在它变动时重建页面 |
| `car()` | 页面读快照，缺了或 `fresh` 就置 `WANT_CAR` 后照旧返回；tick 里才真读 |
| `reread_current()` | 同一辆车只重读每槽当前件（一次 `inspect`），不重读 40 个槽位的部件表 |
| `warm()` / `colour_of()` | 页面只入队/命中，未命中返回 `-1`；tick 每帧解 512 个后 `bump()` |
| `model_parts()` / `read_catalog()` | 未命中就入队，tick 里算完 `bump()` |
| `slots()` 排序 | 用快照里的 `parts` 判断“有没有件”，不再每槽一次 `listed()` |
| `refresh_soon()` | 脚本线程不再碰 `PANEL` 锁，只置标志；由 `view()/key()` 消费 |

`stalls.log` 里 `Simulation` 20 秒的含义是“在标题自己的更新里，含等待作业完成”，所以修法只能是**更新内不再等任何锁**，而不是加超时。

### 3. 服装/角色的性别筛选没生效

`wardrobe::visible()` 的“当前身体”读的是 `GENDER`，而 `GENDER` 只在 `wardrobe::refresh()` 里写——那只有从“服装”页进入时才调用。直接进某个分类页（`Page::Catalog`）时 `GENDER` 还是 0，`f==0` 就等于**不过滤**，男女装混在一起。

改法：

- 拆成 `GENDER_PLAYER` / `GENDER_NPC`（同一个人身上两个目标，一个数字会互相污染），`visible(item, npc)` 按页面自己的目标取。
- 页面不能自己读（性别是游戏读）：`want_gender()` 置请求，worker 的 `wardrobe::tick` 里 `sync()` 解析并 `refresh_soon()`。
- `Gender Filter` 行同时放到分类页（改的就是这一页，原来要退到三级之上才够得着）。
- 测试 `the_current_body_filter_uses_the_body_of_the_page_s_own_target`、`an_explicit_filter_ignores_the_body`。

## 本轮：外观应用、生成超时、油门清零、钱包、F3 锁车

新日志（`runtime-zlarp-(sixm-hook)-1797177791.log`，跑的确实是上一轮 23:52 的构建）报的六件事，逐条对着 Kerosene 源码查。

### 1. 显示全部槽位仍卡死

上一轮的 `generation()` 方案没问题，卡死在别处：`vehicle_shop::car_here()` 里

```rust
if let Some(c) = CAR.lock().unwrap().clone() && c.v == v && exists(v) { … reread_current(&c) … }
```

`if let` 头部的临时守卫活到整个 `if let` 结束，body 里的 `reread_current` 又去 `CAR.lock()`——Rust 的 `Mutex` 不可重入，脚本线程在游戏更新内自锁，20 秒后标题看门狗 `0x80000003` 收尾。日志里 `threads waiting 0` 正是“不是等锁”的证据。改成先把 clone 落到独立语句里（`let cached = CAR.lock()…clone();`）。本文件里同类写法已复查，其余 `if let … .lock()` 的 body 都不再取同一把锁。

### 2. 生成载具“模型加载超时”，多试几次能成

`spawn::ensure_loaded` 只等 2 秒，而模型第一次用是**从磁盘读**（Kerosene `looks.cpp` 顶部注释、`vehicles.cpp:549` 都用 5000 ms）。日志里 Emerus（`0xaefb`）两次 `failed to stream within 2 s`、第三次成功，就是等得太短。改成 5 秒，仍是每 50 ms 重发一次 `request_model_full`（与 `game.cpp:loadModel` 同构）。

### 3. “换上他们的外观”一直失败

`metaped::wear_look` 第一步是 `prepare_model` → `ensure_loaded`，也就是**要求捐赠者的模型先流进来**。Kerosene 的 `looks::wearFrom` 根本不这么做：模型的 look 表是对它 record 的纯读取（`0xBF810` + `0x5B56080`），需要流的只是 look 自己的文件。一个附近没人穿的模型在 2 秒里不会报告就绪，于是 look 表连读都没读到，函数就返回了——而失败原因被吞成 `false`，界面上只剩“无法应用此外观”（日志里 4 次，且都**没有**伴随 `failed to stream` 行，正说明卡在更早的分支）。

改法：

- `wear_look` 不再走 `prepare_model`，直接读 look 表；`prepare_model` 只用于“外观列表页”预热，且不再等待（只发一次流式请求）。
- 返回值从 `bool` 改为 `Result<(), &'static str>`，原因用 Kerosene 自己的 `why` 文案（这些字符串在本仓库语言表里**已有译文**，没有新增待翻译条目）：
  `the game's look routines aren't where 1.0.2.1 has them` / `the game's looks couldn't be read just now: try again` / `the game's looks for this model changed: open the page again` / `the game has no ped there` / `it changed model` / `the game wouldn't load it` / `its files didn't load` / `the game didn't take it (the ped may be too far away to change)` / `reading the look faulted (switched off for this session)`。
- 循环内部改用 `enum Step { Taken, Gone, Changed, Waiting{accepted, record, resident} }`，`Gone` / `Changed` 分开报，不再都落到“失败”。
- 放弃时写日志（含 `failed` 字样，release 的 `log::line` 过滤器才留得住）：`looks: failed to get the files of … in: the game turned the request away N times`、`looks: failed to put look … on the lead in 10 s: files …, outfit record …`。下一条日志就能直接指出是“请求被拒”还是“文件没进来”。
- `looks()` 拆出 `looks_of()`：`Some(vec![])` 是“这个模型本来就没有 look”，`None` 是“刚刚读不出来”，两者原来都成了空列表。

### 4. 载具油门瞬间清零停止

`vehicle_custom` 每帧写 `MODIFY_VEHICLE_TOP_SPEED(h, o.top)`，而 `Top Speed Boost` 默认就是 0；换车时 `release_power` 还会对**离开的那辆车**再写一次 0。这个原语里 0 等于“没有速度”，于是每次上车/下车都把一辆本来没开加速的车掐了一把。Kerosene 只在 `g_topSpeed > 0` 且换车时写一次（`vehicles.cpp:1215`），从不用 0 写。

改法：只有 `o.top > 0` 或“刚从正数改回 0”才写；换车把 `last_top` 置 -1，让真实的加成在新车上补写一次；`release_power` 只把引擎功率还原成 1.0，不再碰顶速。引擎功率仍按帧写（Kerosene 也是按帧写，`vehicles.cpp:1203`）。

### 5. 钱包始终“读取中”

`wallet::refresh` 走 `garage::items` 遍历库存，其中 `inventory()` 要 `gamethread::call`（5 秒超时）；这条路一空，`BALANCES` 就一直是空串，行上永远显示“reading...”。Kerosene 读余额根本不遍历：四个 getter 直接返回 int64（`kCashRva 0x00B7C9E0`、`kBankRva 0x00B7C910`、`kStashRva 0x00B7C990`）。

改法：库存遍历仍先用（它能区分两个主角各自的现金，帮助文案承诺的就是这个），空了就退回游戏自己的 getter：`cash $…, bank $…`（stash 非 0 时再带上）。两者都失败才留“reading...”，并写一行 `wallet: failed to read the balances …`。

### 6. F3 锁车提示与强制解锁

`menu::apply_sense` 里提示的条件是 `h.locked && !h.inside && !before.locked`：

- `!h.inside` 把“正在上车/已在车里”这一种最需要解锁的情况排除了——而这正是游戏提示“需要钥匙”的时候；
- `!before.locked` 只在锁**刚刚**成立的那一次采样成立，6 秒提示窗口一过（或被别的提示顶掉），F3 就再没有可执行的动作，表现就是“按了没反应”。

改法：只要 `h.locked` 就挂上提示（每 2 秒采样重挂一次，站在上锁车旁提示不会消失，解锁后 `locked` 变假自然消失）。

另外 `Unlock car` 这一行原来只写门锁（`SET_VEHICLE_DOORS_LOCKED`），没清防盗器——车能开门但打不着火。现在解锁时一并调 `vehicle_key::clear_immobilizer`（生成载具时用的同一对原语）。

## 本轮：全槽位开关自死锁、生成超时、角色外观列表、NPC 检查器

### 1. 改装店 Show every slot 切换仍然卡死（根因：面板锁自死锁）

上一轮修的是 `vehicle_shop::car_here` 里的 `CAR` 重入，这一轮日志证明还有第二处、而且是必然触发的一处：

```
16:47:12.331  trainer        menu:
16:47:34.200  WARN larp_gpu::stall: no frame begun for 20 s (frame 85899) …
16:47:34.200  WARN larp_gpu::stall:   title-main: Simulation at 0x0 for 20130 ms
              … threads waiting 0
```

`threads waiting 0` = 没有别的线程在等锁，是**自己等自己**。`feature_menu::key()` 在 1410 行拿到 `PANEL` 的锁（`guard`）后一直持有到函数结束，而两个开关分支在持锁状态下直接调了 `refresh()`：

```rust
Action::VehicleShopEverything => {…; crate::settings::save(); refresh();}
Action::VehicleShopBulletproof => {…; crate::settings::save(); refresh();}
```

`refresh()` 又是 `PANEL.lock()`。`std::sync::Mutex` 不可重入，第二次 `lock()` 就永远等下去；这一线程是宿主输入轮询/菜单键处理所在的那条，面板锁再也不释放，宿主建页面时拿不到锁，游戏更新跟着停，20 秒后看门狗 `0x80000003`。

改法两层：

1. 两个分支改用 `p.rebuild()`（`p` 就是已经拿到的 `&mut Panel`），不再重新取锁；
2. 加一道结构性保险：`thread_local! IN_PANEL` 由 `key()` / `view()` 一拿到锁就置位（`PanelHeld` 随守卫析构复位），`refresh()` 发现自己在持锁线程上就只置 `REBUILD` 标志（`refresh_soon()`），由下一次 `view()` 完成重建。以后任何人再在持锁路径里写 `refresh()` 都不会再锁死。

顺带把 `inspector::tick` 里的 `feature_menu::refresh()` 换成 `refresh_soon()`：它跑在 worker 上，没必要为了重建面板把 worker 堵在锁上。

### 2. 生成模型仍然超时（根因：5 秒的等待比首次流式短）

日志里两次尝试挨在一起：

```
trainer  vehicle spawn requested: 9132b1fa6b156c7c (Emerus)
trainer  spawn: model 0x292e (0x9132b1fa6b156c7c) failed to stream within 5 s
trainer  vehicle spawn requested: 9132b1fa6b156c7c (Emerus)
trainer  vehicle spawn model ready: 9132b1fa6b156c7c      ← 3 ms
```

两次之间游戏一直 63 fps（日志里每秒的 `63.2 fps` 行没断），所以不是脚本线程卡住、也不是请求没送到；是这一辆车第一次用时，文件从磁盘流进来比 5 秒长——放弃后一秒它就到位了，所以重试是 3 ms。请求本身从不撤销（没有 `SET_MODEL_AS_NO_LONGER_NEEDED`），等待只是 worker 上的时间。

改法：`spawn::ensure_loaded` 的期限 5 s → 15 s（Kerosene 自己的 `looks` 用 10 s）。同时把“请求没送到”和“流式就是慢”分开计数：每 5 秒一行 `spawn: model … is still streaming after N s (X of Y requests reached the game)`，成功但超过 2 秒时补一行实际耗时。下一份日志能直接判断 15 秒是否够、以及 `gamethread::call` 有没有在丢请求。

### 3. 角色外观的“所选模型”只有 30 个（改为按角色列）

`Action::LookModel(1)` 直接打开 `Page::Looks(model)`，里面是**一个模型**的 look 表（默认士兵模型 30 条）。看上去就像训练器只认识 30 个角色。

改法：新增 `Page::LookModels(model)` —— 第一行是“这个模型自己的外观”，其后是 `people::characters()` 的每一行：`ped-models.tsv` 里除 `Animals/*` 分类外的全部角色模型（2537 个模型减去 271 个动物）。因此这个列表的长度就等于“可扮演的角色”里非动物的数量。每一行 → `Action::LooksOf(model)`，沿用原来的 `prepare_model` + `looks()` + `Page::Looks` 流程，所以 apply/spawn/star 的行为完全不变。

### 4. NPC 检查器“该角色已不存在”

`appearance::selected()` 原来把两件事混为一谈：

```rust
scriptthread::call(…).unwrap_or(false).then_some(v)
```

- 手柄指向的角色真的没了；
- **脚本线程没答复**（队列满 / 5 秒超时）。

两者都变成 `false`，于是“问不到”被当成“人没了”，检查器的每个动作都回“该角色已不存在”。

改法：

- `alive(h) -> Option<bool>`：`None` = 问不到，`Some(false)` 才是真的没了；`None` 时乐观地认为还在，继续用；
- 手柄真的失效时，退回到**正在瞄准的那个角色**（`inspector::aimed()`）并重新选中它——这本来就是下一个动作想要的对象。

### 5. 载具行驶中突然停一下（本轮先装仪表）

逐项排除后，剩下的候选都不成立，所以这一项本轮不再靠猜：

- `vehicle_custom::tick`：`power=0 / top=0` 时不再写任何顶速（上一轮已改），且 `is_on(7)`（Unlimited nitrous）为假时函数在写顶速之后立刻 return，`SET_NEXT_DESIRED_MOVE_STATE` 根本走不到；
- `world_controls::tick`：`speed` 默认 1.0，`SET_TIME_SCALE` 分支不进入；
- `vehicle_brake` / `vehicle_fuel` / `car`：默认值下都是早退；
- 玩家开关位 `1e021c` = [2,3,4,9,17,18,19,20]，没有一项碰载具。

因此给 `scriptthread::on_tick` 装了耗时表：每个模块单独计时，整帧超过 10 ms 就写一行（每秒最多一行）

```
trainer  tick: 214 ms in the game update (shop 201 ms, toggles 3 ms, people 2 ms, esp 1 ms)
```

这样下一份日志能直接指出是哪一模块把一帧拉长到“车停住”的程度（最可能是 `vehicle_shop::script_tick` 的 `classify_tick` 每帧 1000 次 `ITEM_SLOT`，或 `warm_tick` 每帧 512 次 `ITEM_COLOUR`——`shop_every_slot=1` 在配置里是常开的），而不是继续猜。

## 本轮：漆色目录、F3 偏移与兜底、行车静止的现场记录

### 1. Paint 页的 “Paint Catalog” 显示 1025 却打不开

那一行原来是 `Action::Info`：数字来自 `COUNT`，动作却什么也不做——1025 条漆色被数出来，却一条也看不到、选不了。

改法：新增 `Page::PaintCatalog`，一行一色，标签是颜色名 + `#RRGGBB`（`vehicle_shop::colour_words` 起名，和 Mod Shop 的用词一致），值是槽位名（`slot_name`），回车即 `Action::PaintItem(slot, hash)` → `vehicle_custom::apply_paint`，直接按**该漆色自己的槽位**写 `vehmods::put`，并登记 400 ms 后的校验（写不进去会走既有的 “The game did not apply this vehicle modification” 提示）。列表按槽位、再按颜色名、再按亮度排序（`catalog_paints()`），所以读起来像色卡而不是哈希表。

目录本身仍然是懒加载：`load_paints()` 每 24 条一批走脚本线程，第一次打开这一页时才解析，不占 tick。

### 2. F3 提示不稳、且“车在附近”会因站在车头/车尾而变

两个独立的原因：

- **判定用的是车原点，不是车身。** 载具原点在两轮之间，站在车头/车尾时距离差 3–4 m，所以同一个“贴着车”的位置有时算 2.9 m、有时算 5.5 m。新增 `spawn::nearest_vehicle_body`，距离按“到车身”算：`d - radius(v).min(2.0)`（`radius()` 读 `ModelInfo+0x2c`）。`menu::sense()` 与 40 号动作都改用这一版，阈值仍是 3 m，但现在指的是到车壳 3 m。
- **采样太慢。** 菜单关闭时 2 s、打开时 1 s 才看一次，提示自然滞后。统一 400 ms。

另外补了兜底：`take_act_request()` 有请求、但 `prompt()` 为空（提示刚好在两帧之间消失）时，仍执行“解锁所乘/附近车辆”，且只解锁不锁车——按 F3 不会把已经开着的车锁上。

### 3. 载具行驶中突然静止：上一轮的仪表其实一行都没输出

上一轮加的 `tick:` 表里，限速状态 `said` 是 `TickClock` 的字段，而 `TickClock` 每帧新建 —— `said.elapsed() < 1 s` 永远成立，所有 `tick:` 行被自己吞掉了。所以日志里看不到它，并不是“没有慢帧”。

改法：限速状态移到 `static TICK_SAID: Mutex<Option<Instant>>`，并把上一帧耗时暴露成 `TICK_LAST_MS`，给别的模块引用。

在此之上新增 `motion.rs`（每 tick 三次 native，只在“停下来”时写一行，最多 2 秒一次）：

```
trainer  car stop: 8.4 m/s to 0.2 in one tick; engine on, doors 1, nitro off, power x1, top 0%, last tick 214 ms, held still by the spawner false
```

这一行把三种可能的作者一次问清：训练器自己冻住了车（`vehicle_spawn::FROZEN`，生成器摆位时用）、训练器把速度写成了 0（`power`/`top`/`nitro` 三项状态）、还是游戏自己在长帧上丢了模拟步（`last tick`）。下一份日志出现 `car stop:` 就能直接定名，不用再猜。

### 4. 面板每帧复制整页行

`view()` 返回 `rows: p.rows.clone()`，而宿主每帧都要一次：1025 行的漆色目录、2225 行的角色列表就是每帧两千多次字符串分配。改成 `Arc<Vec<Row>>`（`Panel.rows` 与 `View.rows` 同时换），`rebuild()` 时 `Arc::new`，取视图时只是引用计数加一。消费方（`menu.rs` 的绘制）只用 `len/iter/get`，无需改动。

### 5. 语言表缺键与一次源文件截断

- `larp_core/build.rs:294` 断言“每个英文条目都必须在其它语言里存在”失败：10 个非英文表都缺 `sixm.online.error.no_test_player`（`apps/larp/src/sixm.rs:2561` 在用）。补齐后 20506/20506。
- E 盘满到 0 字节时，一次 `Edit` 把 `vehicle_custom.rs` 写成了 0 字节（未入 git，属新建文件）。已按会话记录里的行号片段逐行重建（99 行里恢复 92 行，其余 7 行是 `worker`/`shutdown` 两行与 `action` 的签名、三行 `!paint_page` 早退，按旧版原文补回），`cargo check` 与 65 项测试通过，二进制里 `car stop:`/`Paint Catalog` 等新串均在。
- 教训：E 盘只剩几百 MB 时不要在 E 上构建（release 链接需要数 GB 临时空间）；`CARGO_TARGET_DIR=F:/larp-test-target` 可用，F 盘有 50 G。

## 本轮（二）：F3 改用 Kerosene 的附近车辆表、静止归到 collision streaming

### 1. F3：不再从内存池猜距离，改问游戏

上一版仍用 `spawn::nearest_vehicle_body`：扫载具池 → 取实体原点 → 减去一个封顶包围球半径。原点是车轮之间的点、半径是包围球而非车身，所以触发圈跟着车型和所站的一端变；站在车门边这一准确时刻，反而可能被判到 3 m 之外。

按 `Kerosene/src/game.cpp:1334 nearbyVehicles` 重写，新增 `car_reach.rs`：

- 用 `GET_PED_NEARBY_VEHICLES(0x05DEF27D30079634)` 取**游戏自己的附近车辆表**，按 Kerosene `scanManaged` 的布局读（缓冲首字 → 数组；count 在 +0x10；句柄对在 +0x28，每 16 字节一条），先 `ptr_ok` 再读，count 限 512；
- 过滤沿用 Kerosene：`DOES_ENTITY_EXIST` + `IS_ENTITY_A_VEHICLE` + 距离；
- 距离改为到**车身盒**：`GET_MODEL_DIMENSIONS` 取半长半宽，`GET_ENTITY_HEADING` 建旋转，把相对坐标转进车体坐标后 clamp 到盒子，两种旋转符号取小值。贴着外壳 = 0 m，不再随车型漂移。6 m 只是搜索上限，**提示阈值是 2.2 m**。
- 另用 `IS_PED_TRYING_TO_ENTER_A_LOCKED_VEHICLE(0x201A0973BB2D72A2)` 直接问游戏“你是否正站在锁着的车门边”。这是距离无法复现的准确时刻，命中即算在范围内。

提示状态机：`sense()` 每 400 ms 重新判定，`h.locked && h.in_reach` 时**每次都刷新时间戳**（所以 6 s 寿命不会在你手还在门把上时走完）；离开范围立刻清掉这一条，不再留 6 s 幽灵提示。F3 的兜底路径也改用同一张表，并写日志 `F3: found car via in the car|at the door|pool scan …`，下次能直接看出是哪条路径生效。旧的池扫描只留作 native 读不到时的最后兜底。

### 2. 载具突然静止：查到 collision streaming 这一层

密度这条线排除了：zlarp 的密度 hook 被 `MAX_DENSITY_SCALE = 1.5` 限制，trainer 的 `world_controls` 最多 x2，都不足以凭空造出墙。Kerosene 的 `nokey.cpp` 也只处理锁和防盗器，不涉及速度。

真正可疑的是**游戏自己还没把碰撞流送进来**。`motion.rs` 的 `car stop:` 行新增两项现场：

- `waiting for collision`（`IS_ENTITY_WAITING_FOR_WORLD_COLLISION 0x23CEEE22A1E33D17`）：车本身在等世界碰撞，此时游戏会把它按住，看起来就是撞上了不存在的东西；
- `collision around`（`HAS_COLLISION_LOADED_AROUND_ENTITY 0xAD4630A3414E9FF6`）：车身周围的碰撞是否已加载。

任一为假时立即 `REQUEST_COLLISION_AT_COORD(0x9D5FCC36F5C8DF0E)` 在车所在位置请求碰撞，并写一行 `car stop: requested collision at the car …`。这是游戏自己的补救办法，不是绕过物理。

另外 `car stop: within reach [模型@距离 vis/load …]` 列出当时 3 m 内的车辆：模型、到车身距离、是否可见、模型是否加载。若某辆车**既不可见、模型也没加载**却仍带碰撞（绘制前的碰撞盒），临时把它的碰撞关掉 3 秒，并用 `GET_ENTITY_COLLISION_DISABLED` 记住原状态以便恢复；日志会写清 lift 了几辆。这类实体你看不见，本来就不该挡住车。

### 3. 验证

73 项测试通过（0 失败），`cargo build --release -p larp` 通过，产物 57,523,712 B 已部署到 `F:/GTA.6.Recomp-InsaneRamZes/larp/bin/larp.exe`。下一份日志应出现 `F3: found car via …` 与 `car stop:` 三行（主行 + within reach + 可能的 requested collision）；这些行会直接说明是门边判定、未流送的碰撞、还是某辆隐形车。

## 本轮（三）：日志定名——F3 动作端错配，静止是「被写零」而非碰撞

新日志 `runtime-zlarp-(sixm-hook)-1797192945.log` 与 `trainer.log` 给出的现场：三次静止精确间隔约 10.1 s，`waiting for collision false, collision around true, last tick 0 ms, held still by the spawner false`，3 m 内只有玩家自己那辆可见且模型已加载的 Baller（`bed1eb5f@0.0m vis1 load1`）。上一轮怀疑的碰撞流送与隐形车都被这份日志排除；`vehicle_brake.ini` 不存在（刹车档 Stock）、开关里没有 GHOST/FREEZE/NOCLIP、`traffic=0 people=0`，密度与训练器冻结也不是答案。

### 1. F3：提示端改过了，动作端还在读旧池

`sense()` 虽然已改用 `car_reach`，但按 F3 执行的 40 号动作仍是 `spawn::nearest_vehicle_body(g, 3.0)`。于是提示说的是车门边那辆锁着的车，动作却可能作用于旁边更近的未锁车——这正是「位置偏移、贴着车反而不触发」的另一半。

- `car_reach::trying_vehicle()` 用 `GET_VEHICLE_PED_IS_ENTERING(0x27C85A0306D96E51, includeEntering=1)` 取游戏认定的「手正搭在这辆车上」的句柄；`nearest_locked(search, reach)` 从游戏附近表里挑真正上锁且在 2.2 m 内的车。
- `sense()` 按 `IS_PED_TRYING_TO_ENTER_A_LOCKED_VEHICLE` → 车内 → 最近上锁车 → 任意近车排序选目标，`in_reach` 同理；40 号动作与 F3 兜底 `unlock_nearby()` 全部走同一套选择，并统一写 `F3: found car via at the door|in the car|locked car nearby|…`。
- 提示增加三次采样（约 1.2 s）的退场迟滞：一次 native 答空、一个句柄换手，不再把提示抹掉；只要门还在范围内就每 400 ms 续期。

### 2. 静止：加入能定名的现场，并对「被写零」直接续上速度

`motion.rs` 每 tick 记住上一帧的位置、速度向量、车体血量；`car stop:` 行现在还写 `body -N, moved X.XXm, braking true/false, teleport true/false`。判定很直接：真撞上东西会掉车体血量、位置不跳；某段脚本把速度写成 0 则两者都没有。

据此加了一道保守的修复：无掉血（<5）、无位置跳变（<0.5 m）、没踩刹车、不在传送、不在 Noclip，且上一帧速度 >2 m/s 时，用 `SET_VELOCITY` 把上一帧速度写回去，并记录 `car stop: restored N.N m/s (nothing hit the car; a script zeroed its velocity)`。这样即使清零来自 trainer 之外的脚本（SixM 资源、任务、服务器同步），症状也会被直接消除，同时不会干预真实碰撞或司机主动刹车。为此 `vehicle_brake::braking()` 被抽成公共函数供两处共用。

### 3. 验证

73 项测试通过（0 失败），release 产物 57,543,168 B 已部署。下一份日志看两件事：`F3: found car via …` 是否稳定出现，`car stop:` 是否带 `body -0, moved 0.00m, braking false` 并跟一行 `restored …`。后者坐实是脚本写零；若带明显掉血则是真碰撞，需要按坐标继续查那个物体。

## 本轮（四）：撤销速度兜底，改为抓「谁把速度写零」

用户指出上一轮的 `SET_VELOCITY` 写回是掩盖症状，要求找真因。已删除该兜底（`motion.rs` 不再写速度）。新日志 `runtime-zlarp-(sixm-hook)-1797224083.log` 的现场把碰撞彻底排除：`body -0, moved 0.00m, braking false, teleport false, last tick 0 ms`，且速度在两次之间从 12 m/s 一路涨到 46 m/s——车一直在加速，每 **10.1 s** 被写一次零。这个精确的墙钟周期指向某个周期同步（最可能是 SixM 共享实体快照经 `multiplayer::sync_remote_seat` 把服务器 velocity 写回本地车），而不是碰撞或输入。

### 诊断（这一版只加观测，不改行为）

- `scriptthread::native()` 增加 `watch_zero_speed()`：拦截 `SET_ENTITY_VELOCITY`/`SET_VEHICLE_FORWARD_SPEED`/`FREEZE_ENTITY_POSITION`，当目标是 `motion::CAR`（正在跟踪的玩家车）且写成零/冻结时，闩锁调用方预设的 `WRITER_TAG`。
- 各写速度点标签：`multiplayer` replica sync=1、`autodrive` stop=2、`vehicle_brake`=3、`teleport` release=4。
- `car stop:` 行新增 `zero written by <模块>`；若是 `none in trainer`，说明写零来自游戏本体/外部原生模块，不在 trainer 的 native 分发里。
- `motion.rs` 记上一 tick 的位置/速度/车体血量（日志的 `body -N, moved X.XXm`），`suspects()` 新增 `car_reach::nearby_peds()`：`car stop: peds around [模型@距离 vis/load/col …]`——用来验证「撞上画面里不存在的 ped」。

下一份日志的 `car stop:` 直接给出作者：`MULTIPLAYER replica sync` 就去修共享车的本地保护；`none in trainer` 则转向游戏/外部原生写零。

## 本轮（五）：抓取器点名「none in trainer」，真相不是写零

日志 `runtime-zlarp-(sixm-hook)-1797225037.log` 的 `car stop:` 全部是 `zero written by none in trainer`——trainer 的 native 分发层没有任何模块把玩家车写成 0。所以上一版怀疑的 multiplayer replica 写回被**排除**（仍保留 `vehicles_near` 会误匹配本地车这个隐患，但不是本症状原因）。

重新审视现场，发现一个此前被忽略的硬矛盾：`was 13.8 m/s` 却 `moved 0.00m`。一辆真以 13.8 m/s 行驶的车，每 tick（1/60 s）必然位移约 0.23 m；位置一格不动，说明**车从上一 tick 起就没在移动，`GET_ENTITY_SPEED` 读到的是虚假高值**。速度序列 13.8→20.5→28.4→32.6 持续爬升也符合"车被卡住、引擎空转、游戏内部速度值随油门时间累积"。

据此 `motion.rs` 新增 `car stop detail:` 行：打印上一 tick 与当前 tick 的 xyz、速度向量，`IS_ENTITY_IN_AIR`、`IS_VEHICLE_ON_ALL_WHEELS`。下一份日志用它判定：
- 若 prev/now xyz 相同且速度向量也几乎为零 → GET_ENTITY_SPEED 虚读，车实际被卡住，应转向"车为何不能移动/油门为何在累积"；
- 若速度向量大而 xyz 不动 → 物理层按住了车（真隐形碰撞），继续查碰撞体。

## 本轮：日志证实并非虚读、也非联机写回（1797247156）

日志 `runtime-zlarp-(sixm-hook)-1797247156.log` 的 `car stop detail:` 给出决定性数据：静止时速度向量（如 `-29.9,-6.5,1.0`，hypot = 30.6）与 `GET_ENTITY_SPEED`（30.6 m/s）**精确吻合**，上一版"GET_ENTITY_SPEED 虚读"的假设被推翻——车的速度向量是真的被清零。6 次静止间隔仍是精确 10.1 s，`air false wheels true`、`body -0`、`zero written by none in trainer`。用户澄清：速度爬升正常、单位当 km/h 看即可，实际现象是"跑着跑着停在原地一下，随后缓慢抬升"，约 5 次。

**联机写回这条线本轮彻底排除**（用户要求专门查）：
- `apps/larp/src/sixm.rs:1035` `set_multiplayer_online(status == Some(SessionStatus::Connected))` 是唯一置位入口；
- `multiplayer.rs:331` `if !ONLINE { return; }`，未联机时 `multiplayer::tick` 第一行就返回，`sync_remote_seat`（`SET_ENTITY_COORDS`/`SET_ENTITY_VELOCITY`）根本不会执行；
- 本份日志全程既无 `connected to "..." as player N`，也无 `Failed/Disconnected` 警告，即从未建立认证会话，`ONLINE=false`。
- 另外 `sixm-client` 的 `SetEntityVelocity`/`SetEntityCoords` 只是 Lua native，改的是共享状态而非游戏实体；真正写游戏实体只有 trainer 的 `multiplayer.rs`，而它在未联机时不跑。
- 结论：本症状与联机、与 multiplayer 的 `vehicles_near` 误匹配均无关（`vehicles_near` 隐患仍在，但此场景未触发）。

**剩余最可能方向**：时间周期精确 10.1 s（墙钟，非 tick）、位置不动、速度向量归零、无伤害、无碰撞流送问题——符合"实体被短暂 FREEZE"。C++ Kerosene 层经 ViceHook `vh::invoke` 调 native，**绕过 Rust `scriptthread::native()` 抓取器**，所以 `none in trainer` 不能排除 C++ 层。已审 C++ 全部 `FREEZE_ENTITY_POSITION`/写零速度点：`vehicles.cpp` spawn 期冻结、world 每 1 s 冻结 traffic/ped（排除 yours）、`player.cpp` freeze 开关——均需主动触发，暂未命中。下一步应在 ViceHook invoke 分发处抓调用返回地址，定位是谁每 10 s 冻结/清零玩家车（含游戏本体脚本）。

## 本轮：修抓取器盲区 + 静止现场加时钟/恢复监视（1797248186）

日志 1797248186 与上一份同模式（5 次、10.1 s、位置不动、速度向量归零、`none in trainer`）。本轮不靠猜，修掉抓取器的真实盲区并加现场数据：

1. **抓取器 bug**：`scriptthread::watch_zero_speed` 对 `SET_VELOCITY` 只检查 `args[2..5]`，但 `v3()` 打包成 2 个 u64（`args[2]`、`args[3]`），`get(2..5)` 因索引 4 越界恒为 None——**SET_VELOCITY 写零从来抓不到**。改为同时接受 2-cell 打包与 3-float 两种布局；并且不再用 WRITER_TAG 作为记录门槛，任何对玩家车的零/冻结写入都无条件记 `zero write caught:`，tag 只作标签（tag 9 = 无标签写入）。
2. **覆盖 C++ 层**：确认 `cpp_backend::native()`（`crates/larp-trainer/src/cpp_backend.rs:151`）是 C++ Kerosene 全部 native 的必经桥，且它调用 `scriptthread::native()`——所以 C++ 写零本应被抓到。为区分来源，在桥里对 SET_VELOCITY/FORWARD_SPEED/FREEZE 写零单独打点，置 tag 10，日志 `zero write caught in C++ bridge:`。**这同时意味着：`none` 时 Rust 与 C++ 两边都确定没写零。**
3. **联机已彻底排除**（见上一节）：`ONLINE=false` 时 `multiplayer::tick` 直接返回；本日志无 connected 行。
4. **新增现场数据**：`car stop detail:` 增加 `game_ms`（GET_GAME_TIMER）、`frame`（GET_FRAME_TIME）、`heading`、`引擎血量`——判断 10.1 s 是否对齐游戏时钟、有无重置/丢帧。新增 `car stop follow +N:`：静止后连续 8 帧记录速度/坐标，区分"被冻结后瞬时恢复"与"重新加速"。
5. **下一份日志判读**：若 `zero write caught …` 出现 → 直接点名写零者及 native id；若仍 `none` 且 `game_ms` 间隔≈10100、`heading` 不变、`follow` 显示速度阶跃恢复 → 游戏本体脚本冻结；若 `frame` 在某帧异常大 → 物理丢步。

73 项测试通过，release 57,530,880 B 已部署（19:43），旧版备份 `larp.exe.prev`。

## 本轮：日志锁定「游戏模拟时钟被暂停」，非写零（1797248652）

日志 1797248652 给出了新证据，把方向从"谁写零"转到"模拟被停"：

- `zero write caught` 仍为 **0**（本轮修好的抓取器 + C++ 桥打点都在），Rust 与 C++ 均未写零。
- `car stop detail` 新增的 `game_ms`（GET_GAME_TIMER）显示：两次静止间隔 **10189 ms**，与墙钟 10.1 s 吻合。
- **决定性**：`car stop follow` 显示静止后 `game_ms` 在 **34 个 tick 内只前进 46 ms**（185151→185197），期间 speed 恒 0、xyz 不变；随后 game_ms 恢复推进，speed 从 0 平滑爬升 0.52→0.87→1.21。即**游戏模拟时钟停摆约 0.9 s 墙钟，恢复后车从 0 重新加速**——正是用户描述的"停一下再缓慢抬升"。
- 这不是物理碰撞（无掉血、无位移），也不是速度写入（抓取器为空），而是**游戏模拟被暂停**。

已排除的暂停来源：`world.ini` 不存在（`speed` 默认 1.0、`freeze` 默认 false）；`toggles=1e021c` 的 bit15（FREEZE，调 `PAUSE_CLOCK`）为 0；`PAUSE_CLOCK`/`SET_GAME_PAUSED` 在 trainer 里只由 FREEZE 开关触发。

本轮新增诊断（下一份日志定名）：`scriptthread::native` 对所有 `PAUSE_CLOCK`(0x6D40C881B2E5A6F3)、`SET_GAME_PAUSED`(0xD74E21B50513F772)、`SET_TIME_SCALE`(0xAF7AB7A9697D509F) 调用无条件记 `sim clock control:`，带 native id 与参数。若下一份日志出现该行 → 是某个脚本/模块在停时钟，直接点名；若仍无 → 是游戏本体的流送/加载暂停（GTA 在大范围流送时会暂停模拟时钟），需从流送压力（本份显存已用到 12964/14340 MB）方向查。

同时修掉 `car stop follow` 的刷屏 bug：原来车一停就每 tick 重新布防，静止时无限刷（本份 3141 行）；改为静止确认时 `arm_watch` 一次、固定记录 8 tick 后解除。

73 项测试通过，release 57,535,488 B 已部署（19:54），旧版备份 `larp.exe.prev`。

## 排除项

不整合品牌图片/logo、主题资源、Pricedown 字体、节日雪花/横幅、NEW 标签、游戏内许可/致谢页、更新检查/下载、独立安装器/驱动、独立 UI 窗口、插件自重载服务。许可和归属保留在源码及许可证中。联机继续由 zlarp 原模块负责，不属于本兼容移植。

## 检查边界

仅运行 Cargo 编译检查：默认带备用后端的 trainer/HLE，以及 `--no-default-features` 的 Rust-only trainer。没有宣称游戏内逐项验证，也不以“编译通过”替代上表明确的缺口。每项重写完成时，应同步更新入口、持久化、状态恢复、共享语言和本清单。

本轮检查命令：

```
cargo check -p larp-trainer                    # 默认（含 cpp-backend 备用实现）
cargo check -p larp-trainer --no-default-features
cargo check -p larp                            # 宿主程序
cargo test -p larp-trainer --no-default-features   # 65 通过 / 0 失败
cargo build --release --locked -p larp         # 真实链接：check 查不出备用后端的符号缺失
```

五条均通过；未做游戏内验证。Mod Shop 的槽位/部件名、Saved Vehicles 的还原、Brake Power 的手感都需要进游戏确认。载具显示名（`title=`）只改了展示与搜索，`path` 仍按模型标识分组，因此旧的按键绑定记录不会失效。

进游戏时可这样自检本轮改动：`trainer.dev` 放在游戏目录旁后，`trainer.log` 会出现 `mod shop:` 系列行（目录装载、单车槽位/部件数、槽位原语抽样一致率、每次 fit 的旧值→新值）；生成载具时行标题应是游戏英文名，搜索 `elegy` 与 `Elegy` 都能命中；`Show Every Slot`、`Bulletproof Tires` 改动后重启应保持。

运行日志（`logs/release-*.log` 或 `play.log`）里，每次菜单动作应有一行 `trainer        menu: <结果>`，每次生成有 `trainer        vehicle spawn requested: …` 到 `… completed: … at (x, y, z) heading …` 的完整序列；生成失败时最后一行会写明是哪一步（模型没流进来 / 没有空位 / 任务未确认 / 实体没找到）。若某辆车生成后一秒内下沉被放回，会多一行 `sank after it was made; put back at …`——这行出现说明选点仍然偏低，可作为下一步调整 `footprint` 的依据。
