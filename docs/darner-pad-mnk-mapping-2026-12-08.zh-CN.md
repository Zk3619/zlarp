# Darner 如何把键鼠和 PC 手柄收成 Xbox 通道

日期：2026-12-08。对照仓库 `D:\Projects\Rust\tyr0nsur--Darner` 的当前源码。分析对象是 Darner 自己的 HLE（`crates/darner-hle`、`crates/darner-core`、`crates/darner-hle/src/mousehook.rs`、仓库根目录 `bindings.ini`）。同仓库里的 `reference/larp` 是上游 larp 快照，不在本文范围内。

本文回答一个问题：原生 Xbox 手柄、键鼠、PC 外接手柄，在进游戏之前怎样变成同一种输入。zlarp 近期的键鼠故障（提示和实际按键不一致、同一颗 Xbox 按钮在不同场景要绑不同键）发生在这条边界的另一侧。Darner 的做法是把边界停在 Xbox 通道上。

## 游戏只看见一种形状

标题通过 `GameInputCreate` 拿到一个进程级 Hub。每 8 ms 轮询一次宿主，状态变化才记一条 reading，每个设备保留 256 条历史。

对外的设备固定是七个：

| 下标 | 设备 | 游戏看到的类型 |
|---|---|---|
| 0–3 | 宿主手柄槽 | Gamepad |
| 4（`FALLBACK`） | 键盘替身手柄 | Gamepad |
| 5 | 键盘 | Keyboard |
| 6 | 鼠标 | Mouse |

所有手柄，无论来自 XInput、PlayStation HID、杂牌 HID 还是 Stadia，都先变成同一个 `PadState`：14 个按钮位（Menu、View、A、B、X、Y、方向键、LB、RB、LS、RS）加上 LT、RT 和两根摇杆。游戏自己按当前场景解释这些通道。Darner 不按「跳跃 / 确认 / 手机返回」这种动作编号拆键。

键盘设备是另一条线。映射成替身手柄之后，原始按键仍然作为 Keyboard 设备交给游戏，除非当前是「只手柄」模式。键鼠映射不会把键盘设备藏起来。

源码：`crates/darner-hle/src/modules/gameinput.rs` 文件头、`PADS` / `FALLBACK` / `KEYBOARD` / `MOUSE`、`PadState`、`Hub::poll`、`State::update`。

## 默认合成一块永远在线的手柄

`DARNER_ONE_PAD` 默认开着（只有显式设成 `0` 才关掉）。开着时，四个宿主槽不作为独立设备发布。每一拍把下面几份状态折成一块，写进替身槽：

1. 键盘替身（`fallback_for_seat`）
2. 旧式鼠标摇杆（`MouseLook`，原生镜头开启时这条通常是空的）
3. 场景覆盖层（鼠标键、轮盘、地图、菜单）
4. 每一个有数据的宿主槽

合并规则：按钮按位或；每根轴和每支扳机取绝对值更大的那一侧。轮盘可以再用 `lt_override` / `rt_override` 直接覆盖扳机，覆盖发生在合并之后，所以轮盘能把已经按下的扳机改成它要的值。

这样做有两个写在注释里的原因。游戏会粘在它启动时拿到的那块手柄上：替身在真实手柄插入时消失，游戏就停在「手柄已断开」，直到那块手柄再拔掉。同一块物理手柄如果被宿主列两次（自己的槽，再加上某个重映射器的槽），合成一块也可以避免变成两个玩家。

`DARNER_ONE_PAD=0` 时每个宿主槽是独立设备。替身只在「没有任何槽曾经送出过非零读数」时存在。全零的已连接手柄不算设备，也不能把替身挤掉。

这和 zlarp 的 `auto` 不同。zlarp 在真实手柄有活动时让手柄优先，空闲约 300 ms 再交回键鼠（见 `docs/controls-and-input.md`）。Darner 默认不切换所有者，两边同时按就叠在同一块 `PadState` 上。

源码：`one_pad`、`merged`、`State::poll`、`apply_trigger_overrides`。

## 物理手柄怎样占槽

`Host::pad` 只在查询 0 号槽时刷新整张快照，1–3 号槽返回这次缓存。`DARNER_CONTROLS=keyboard` 时四个槽直接是空的，游戏看不到任何物理手柄。

其余情况下的优先级：

1. **XInput，槽 0–3。** `XInputGetState` 的原始值换算进 `PadState`，不做死区。注释写明死区留给游戏。死区只用于「这拍算不算有人在玩」：超出 XInput 死区才去重置系统空闲计时。空槽的 `XInputGetState` 很慢，失败后 1 秒内不再问这个槽。`DARNER_GAMEPAD_SHIM=1` 会改走 `C:\Program Files\Microsoft GameInput\x64\XInput1_3.dll`，用来接系统 XInput 看不见的手柄。
2. **HID 填 XInput 留下的空槽。** 先是 PlayStation（DualShock 4、DualSense、DualSense Edge，USB 或蓝牙），再是通用 HID，最后 Stadia 占第一个仍空的槽。
3. **自动模式下，只要有任意一块 XInput 手柄，整份 HID 列表丢掉。** `playstation::slots` 的注释说明原因：XInput 无法指出对应的哪一台 HID 设备，两边一起读会把同一块手柄算两次。连接 id 会粘在槽上，热插拔时尽量留在原槽。

通用 HID 不按按钮名字映射，按报告里的 usage。X/Y 是左摇杆，Z/Rz（否则 Rx/Ry）是右摇杆，hat 是方向键。按钮按编号，经厂商表换成 Xbox **位置**（南=A，东=B），不是壳上印的字母：

| 厂商 | 表 |
|---|---|
| 罗技 `0x046D` | DirectInput 常见顺序（1 西、2 南、3 东、4 北） |
| 任天堂 `0x057E` | Switch Pro，南键（壳上的 B）映射成 Xbox A |
| 微软 `0x045E` | 蓝牙 Xbox，XInput 没列出时的 HID 编号；扳机走 Simulation 页的 Brake / Accelerator |
| 其他 | PlayStation 仿制顺序（1 北、2 东、3 南、4 西）。已在 DragonRise `0079:0126` 上核对 |

`DARNER_PAD_BUTTONS` 用逗号分隔的 12 或 16 个编号覆盖这张表（A、B、X、Y、LB、RB、LT、RT、View、Menu、LS、RS，可选再加方向键）。`darner pads` 会把编号打出来。这类手柄没有统一的震动通道，所以不震动。

`DARNER_CONTROLS=dualsense` 时 XInput 整路关闭，HID 用 Both。普通的 `DARNER_DUALSENSE` 只决定 PlayStation HID 开不开。

源码：`host::Host::pad`、`host::convert`、`playstation::slots`、`generic.rs` 文件头和 `Layout`。

## XInput 什么时候进游戏，什么时候只进 F1

`XInputRoute::for_poll` 每一拍决定 XInput 读数进不进游戏快照：

| 条件 | 路由 | 结果 |
|---|---|---|
| `DARNER_CONTROLS=dualsense` | `Off` | 不读 XInput |
| 原生镜头关着，并且 `bindings.ini` 已经加载 | `MenuOnly` | XInput 不进游戏快照 |
| 其余（含原生镜头开着、或根本没有绑定文件） | `Gameplay` | XInput 进槽，再和键鼠合并 |

`MenuOnly` 的实现比名字窄。快照里的 XInput 槽被填成空。若 0 号槽仍然空着，并且 F1 的手柄导航没关，就单独读一次 XInput 0 号槽，交给 `MenuPad` 转成 F1 的方向键 / Enter / Esc，然后把这份读数丢掉，不写回 `self.pads`。所以旧式键鼠模式下，Xbox 手柄可以操作 Darner 自己的 F1，游戏里的那块手柄仍然是键盘替身。HID 手柄不受这条限制，它们照样占槽。

原生镜头默认随 `DARNER_MNK=1` 打开（`DARNER_NATIVE_MOUSE=0` 才关掉）。因此「键鼠开着」并且走原生镜头时，路由是 `Gameplay`：真实 Xbox 手柄和键盘替身叠在同一块手柄上。

README 在 Steam Input / Stadia 一节写过：F1 的 MOUSE AND KEYBOARD 会把手柄读取整个关掉。当前 `XInputRoute` 只在原生镜头关闭时这样做。原生镜头开着时，这段 README 和 `for_poll` 的测试不一致。以 `xinput_route.rs` 的四个测试为准。

`MenuPad` 另外做一件和游戏无关的事：F1 开着时，从 0 号槽的方向键和 A/B 上拿走刚按下的边沿，转成 VK_UP/DOWN/LEFT/RIGHT、Enter、Esc，再从交给游戏的按钮里清掉，避免同一下既动菜单又进游戏。摇杆按下不拿走。L3+R3 在 250 ms 内先后按下，用来开关 F1。

源码：`gameinput/xinput_route.rs`、`Host::pad` 里 `route == MenuOnly` 的分支、`gameinput/menu_pad.rs`。

## 键鼠有两条互斥的生产者

`fallback_for_seat` 按原生镜头是否打开二选一。两条路径不会同时生成键盘替身。

### 旧式采样：整块替身都来自 `bindings.ini`

条件：原生镜头关闭，并且 `DARNER_MNK_BINDINGS` 指向的文件能读。`mnk::enabled()` 就是「这份文件读出来了」。

`mnk::sample` 每拍产出完整的 `PadState`：

- 按钮、扳机、左摇杆全部按文件。字母键先换成「这个布局在美式位置上印的那个键」，再和 `GetAsyncKeyState` 比。AZERTY 上手指下的那一排仍是前进，提示上印的是 Z。
- 鼠标：把光标拉回窗口中心，用相对中心的位移做速度滤波，再映射成右摇杆。小幅移动会被抬过大约 0.24 的径向死区，方向保持不变。停手约 40 ms 后摇杆回中。
- 右摇杆的 LookUp/Down/Left/Right 有键按住时，键覆盖鼠标；松开后回到鼠标。
- 鼠标键同时看消息泵锁存（`WM_*BUTTON*`）和异步键状态。轮询线程不抽消息，单靠队列会漏掉比 8 ms 更短的点击。
- 滚轮没有按住态。每个整格变成伪键 `WheelUp` / `WheelDown`（VK `0x0E` / `0x0F`），按下约 70 ms，间隔 40 ms，队列最多 16 格。

这条路径下 XInput 是上面的 `MenuOnly`。

仓库自带的 `bindings.ini` 是通道表，不是动作表：`MoveUp = W`，`RT = Mouse1`，`A = Shift, Enter`，`B = R, Backspace`，`X = Space`，`Y = F`。一个通道可以写多个键，逗号是「或」。

### 原生镜头：镜头不走摇杆，鼠标键不走绑定文件

条件：`DARNER_MNK=1`，且没有 `DARNER_NATIVE_MOUSE=0`。

镜头钩在 `look_pull`（1.0.2.1，RVA `0x00e4e3d0`）返回处，把原始鼠标增量乘上灵敏度和引擎自己的缩放，加进 `LookInputBlock` 的航向 / 俯仰弧度。默认灵敏度是每计数 0.0015 弧度。这是游戏自己的镜头消费者，所以 ADS、FOV 缩放留在游戏里。

同一时间，`captured_mouse_delta` 在原生镜头打开时直接返回 `None`。旧的「光标回中 → 右摇杆」采样器因此没有输入。`MouseLook`（另一套把鼠标位置差变成右摇杆、并加 0.25 下限和 0.6/0.4 平滑的路径）也就吃不到光标。两条镜头不会叠在一起。右摇杆只在轮盘模式由覆盖层写入，用来选扇区。

键盘仍走内置表加绑定文件，不走 `mnk::sample`。

内置表在 `darner_core::pad::fallback_key`，24 个通道各一把键：Esc Menu、Tab View、Enter A、Backspace B、X/Y 字母、方向键、Q/E 肩键、F/H 摇杆按下、Z/C 扳机、WASD 左摇杆、IJKL 右摇杆。`FALLBACK_BUTTONS` 再附加 Space→A、R→B、左右 Shift→LS、左右 Ctrl→RS。

绑定文件在原生路径上是增量，默认不替换整张表：

- 文件里把某把键绑到某个按钮后，这把键不再触发内置表上的那个通道。F 在内置表上是 LS 按下，文件里是 Y（上车）；不剥掉的话一次按下两个通道。C 在内置表上是 RT，绑成 B 之后不能再同时扣扳机。
- `A = Shift` 必须同时认左右 Shift。键盘设备只上报左右虚拟键，不报通用的 `0x10` / `0x11` / `0x12`。
- `DARNER_BINDINGS_ONLY=1` 才让文件替换整张表，含扳机和摇杆。没写的键没有作用，内置的 IJKL 镜头键也关掉（镜头归鼠标）。这是为了修「View = M 时 Tab 仍会打开 View」。

17 个字母按扫描码位置读，不按键帽上的字母读。提示再用当前布局把这个位置印出来。其余键（Esc、Enter、方向键）各布局相同，直接用虚拟键。

鼠标键在原生路径上不读 `bindings.ini` 的 `Mouse1` / `Mouse2`。`Host::keys` 明确跳过 `0x08` 以下的鼠标键。玩法里的左右中键来自 `overlay_mouse_mapping`：

| 座位 | 轮盘 | 左键 | 右键 | 中键 |
|---|---|---|---|---|
| 驾驶员 | 关 | RB | LB | RS 按下 |
| 驾驶员 | 开 | 不输出肩键和扳机 | 同左 | RS 按下 |
| 其他（步行、乘客、飞机） | — | RT = 1 | LT = 1 | RS 按下 |

`DARNER_WHEEL_HOLD=1` 时，驾驶座里右键按住并跨过轮盘打开的瞬间，LB 会保持按下，直到松开。默认关。否则轮盘一打开 LB 就掉，右键按住会让轮盘开关循环。

进入捕获或切换场景时，已经按着的鼠标键会被吞掉，避免「点一下重新锁定」变成开枪或瞄准。F1 打开时鼠标增量丢掉、按钮清零，但虚拟鼠标保持上次坐标，关掉菜单时镜头不跳、设备也不重连。

输入模式每一拍只取一个，顺序是：F1、地图、菜单或暂停、轮盘（且鼠标已捕获）、玩法（已捕获）、空闲。地图和菜单把鼠标点击合成 A/B/X 和方向，不另建一套绑定。

源码：`fallback_for_seat`、`stand_in_pad`、`bound_only_pad`、`same_key`、`overlay_mouse_mapping`、`resolve_input_mode`、`lifecycle.rs` 的 `captured_mouse_delta`、`mousehook.rs` 文件头、`mnk.rs` 的 `sample`、`darner-core/src/pad.rs`。

## 驾驶座只改「谁喂哪条通道」

`stand_in_pad` 只要座位是 `Driver`，就不看 `DARNER_KEYBOARD_DRIVING`：

- W 进 RT，S 进 LT（和原来的 Z/C 取较大值）
- 左摇杆纵向不再用 W/S，改成 Shift 减 Ctrl，用来前倾 / 后倾
- 左右 Shift、左右 Ctrl 不再作为 LS/RS 按下

`DARNER_KEYBOARD_DRIVING=1` 再多做一步，而且只在原生镜头路径、只对 `Driver`。它先把 Shift、Ctrl、手刹键（默认 Space，可用 `DriverHandbrake` 改，但不能是 Shift/Ctrl 或滚轮）从按键列表里拿掉，用剩下的键重算按钮，再把 Space 强制写成 A、把倾角写回左摇杆纵向。扳机和转向保留第一次采样的结果，包括文件里显式写的轴。

拿掉再重算，是为了让「另一把键绑在同一个按钮上」仍然有效。Space 若既是手刹又留在按钮汇编里，会和别的绑定缠在一起。乘客和飞机不走这条；乘客按 Space 仍是内置表上的 A/X 那一侧。

飞机、自行车、近战、游泳没有各自的键表。游戏拿到的仍是同一组 Xbox 通道，场景含义由游戏决定。

源码：`stand_in_pad` 的 `driving` 分支、`mnk/vehicle.rs` 文件头和 `driver_pad`。

## 提示不按场景换键

游戏画一颗按键提示时，只拿图标影片里的一个编号。步行的跳跃、暂停菜单的确认、手机上的选择，只要游戏要的都是 30 号（A），画面上就是同一张图。Darner 不知道当前是 HUD、暂停、手机、商店还是驾驶座。它不在绘制时改编号，也不按场景换这张图上的字。

场景差别来自游戏自己换编号。上车之后油门若改画 37 号（RT），玩家看到的是 RT 那张图，不是左摇杆向上那张。Darner 只保证「同一个编号永远是同一条通道的图」。

编号和通道的对应是按 1.0.2.1 图标影片里的类名对过的，写死在 `ICONS`：

| 编号 | 通道 |
|---|---|
| 4–7 | 方向键上、下、左、右 |
| 8、9 | 整个方向键 |
| 10、11 | 上下、左右 |
| 12–15、16 | 左摇杆四向、按下 |
| 17、20 / 18 / 19 | 左摇杆全向 / 纵向 / 横向 |
| 21–25、26–29 | 右摇杆，结构与左摇杆相同 |
| 30–33 | A、B、X、Y |
| 34–37 | LB、LT、RB、RT |
| 38、39 | Menu、View |
| 58、59 | 又一套左、右摇杆全向 |

不在这张表里的编号保持游戏原图。

### 整张影片只重画一次

钩子换掉 UI 运行时「按名字要影片地址」的函数指针，发生在标题线程启动之前。流式存储把影片交到内存时，若结构对得上图标影片，就留下一份重画副本；之后别的影片按名字来取，得到的是副本地址。副本泄漏后不再释放，游戏可以一直读。

因此：

- 游戏中改键、插拔手柄、从步行进菜单，都不会重画。改键要到下次启动才出现在键帽上（codeberg #76 的修法是启动时读一次绑定，不是运行时跟手）。
- 副本还没画完时的请求仍拿到原片，第一屏有可能短暂仍是 Xbox 图。
- 认不出是图标影片的内容原样返回。动画提示就是这样：`still_shapes` 只接受第 0 帧、没有遮罩、没有替换的静止精灵。跨帧变化的精灵直接跳过，继续用游戏自己的 Xbox 图。模块头注释写明这一点。
- 一个形状被两处使用，或定义不止一次，这颗图标也整颗跳过，避免改一处弄坏另一处。

重画本身只动每颗图标最里面的形状：最底下一层变成白键帽，下一层变成黑色字形，更深的层清空。填充样式必须保持游戏原来的 0，改成 1 时曾把第一屏画成全黑。

### 启动时只选一种样式

`apps/darner/src/run.rs` 在进程里定一次，之后不再看场景：

| 条件（按这个顺序，命中后不再往下） | 画面 |
|---|---|
| `DARNER_CONTROLS=keyboard` 或 `DARNER_MNK=1`，且没有 `DARNER_PROMPTS=xbox` | 进入键帽函数。函数内部若判定不该画键帽，直接返回，画面留 Xbox 图，不会改去画 PlayStation |
| 否则 `DARNER_CONTROLS=dualsense`，或 `DARNER_PROMPTS=playstation` | PlayStation 符号，画进游戏原来的按钮框。`dualsense` 即使同时写了 `DARNER_PROMPTS=xbox` 也走这里 |
| 否则启动时已经插着 DualSense / DualSense Edge / DualShock 4 | 同上。后插入的手柄要到下次启动才换 |
| 其余，含 `DARNER_PROMPTS=xbox` 且不是上面的 `dualsense` | 游戏自带的 Xbox 图 |

`DARNER_MNK=1` 配 `DARNER_CONTROLS=gamepad` 或 `dualsense` 会进第一行，然后因为「只手柄」而放弃键帽。结果是 Xbox 图，不是 PS 符号。没有开键鼠时，`dualsense` 才画 PS 符号。

键帽路径里还有第二道门。`uses_stock_key_prompts` 为假时钩子不装，日志写 “controller mode or legacy keyboard profile”，画面留 Xbox 图：

- `DARNER_CONTROLS=gamepad` 或 `dualsense`：即使用了 `DARNER_MNK=1` 也不画键帽。
- 原生镜头关着，并且设置了 `DARNER_MNK_BINDINGS`：旧式采样器在用。这条路径不画键帽。输入跟着 `bindings.ini`，提示仍是 Xbox 图。
- 原生镜头开着，或根本没有绑定文件：才画键帽。

画键帽时，文件若能读出，`use_bound_keys` 用文件里的键替换 `fallback_key`。每个通道只取第一把叫得出名字的键。`A = Shift, Enter` 的键帽是 Shift，Enter 能按，但不印在图上。滚轮伪键没有名字，右摇杆没写 Look 键时也不在列表里；整颗图标只要有一条通道叫不出名字，就保持 Xbox 图。注释写的就是：右摇杆是鼠标，所以继续显示摇杆，不显示一个空键帽。鼠标键有名字（LMB、RMB、MMB、M4、M5）。

字母用启动时调用线程的键盘布局来印。AZERTY 上前进的键帽是 Z。F1 的 ENGLISH KEYBOARD 只改游戏窗口那条线程，不改已经画进影片的字形。

PlayStation 样式走同一条影片替换，不读键位。A/B/X/Y 换成叉、圆、方、三角，肩键和扳机换成 L1/R1、L2/R2，摇杆按下换成 L3/R3，View 换成触摸板，Menu 换成 Options。摇杆方向的图不动。细节在 Darner 的 `docs/playstation-prompts.md`。

### 驾驶和菜单不会改已经画好的键帽

原生驾驶把 W/S 喂进 RT/LT，把鼠标左右键在关着轮盘时喂进 RB/LB。图标影片不知道这件事。游戏若用 37 号表示油门，键帽仍是 RT 的第一把键（自带文件里是 LMB），不是 W。游戏若用 12 号表示左摇杆向上，键帽仍是 W。两条都可能同时出现在驾驶界面上，而且都是启动时画死的。

菜单和地图的鼠标点击被合成 A/B/X，键帽也不会变成「单击」。玩家看到的仍是 A 那把键的名字。

所以 Darner 的提示不变量比「和输入同一行」更窄：

- 同一图标编号在所有画面里是同一条通道的图。
- 键帽最多描述该通道的第一把可命名键，不描述驾驶覆盖、轮盘覆盖、第二把备用键。
- 旧式绑定文件路径干脆不替换图标。
- 动画提示永远是游戏原图。

菜单里键盘推出来的摇杆可以乘 `DARNER_KEY_STICK_MENU`（默认 0.5，范围 0.1–1）。那只改变送进游戏的轴，不改变键帽。

源码：`crates/darner-game/src/prompts.rs` 的模块头、`ICONS`、`labels_for`、`still_shapes`、`key_caps`；`prompts/hook.rs`；`apps/darner/src/run.rs` 的 `keyboard_selected`、`playstation_selected`、`redraw_prompts`；`gameinput.rs` 的 `stock_key_prompts_for`。

## 和 zlarp 当前键鼠问题的关系

zlarp 已经有和 Darner 同类的两块：原生镜头钩子，以及「按座位挑一张绑定、合成一块 `PadState`」的 `keyboard_pad`。卡住的是再往下的一层。zlarp 把同一条 Xbox 通道拆成多个语义动作（确认 / 返回、手机返回、互动返回、自行车四项、近战格挡等），在脚本查询和原生 UI 求值器上替换采样，并让提示走动作编号。记录见 `docs/semantic-action-splitting.zh-CN.md` 和 `docs/input-followup-verification-2026-12-07.zh-CN.md`。

Darner 没有这一层，所以它也没有这类故障的对应修法。它的不变量是：

- 一把键在同一拍只喂一条通道。冲突时先从内置表或按键列表里删掉，再写目标通道。
- 场景只决定喂哪条通道（驾驶座的 W/S、覆盖层的鼠标键），不决定「这条通道在游戏里叫什么」。
- 提示按图标编号描述通道，而且全场景共用启动时画好的那一张。没有「菜单用 Enter、世界用 Space」的第二张表。键帽只印每个通道的第一把可命名键；驾驶覆盖和旧式绑定路径都不会把画面改成实际那一拍的输入。
- 镜头和右摇杆分开。原生镜头开着时，光标增量不再写成右摇杆。

zlarp 要独立改键，就得在游戏已经把通道解释成动作之后再分流。已经核对过的求值器和脚本查询可以换采样；直接读物理按钮的路径、以及把键帽写进持久图标池的路径，仍会看到原来的通道。手机提示在暂停菜单往返后变成另一组键帽、实际按键不变，就是这两条读者不一致。Darner 避免这个问题的办法是根本不引入第二读者：键帽永远描述通道，通道的场景含义留给游戏。

因此下面几件事不能从 Darner 抄来当作 zlarp 语义层的修法：

- 用全局「现在是不是暂停」把 B 显示成 Backspace。Darner 的菜单鼠标是合成 A/B 点击，键帽仍是通道上的那把键。
- 把 Enter 和 Space 都留在 A 上，再指望只有菜单看见 Enter。Darner 的内置表里 Space 和 Enter 本来就都是 A，游戏两侧都能看到。
- 在原生镜头开着时，再把鼠标位移写成右摇杆来修某个玩法。Darner 明确关掉了这条，右摇杆只留给轮盘和显式的 Look 键。

Darner 里仍然值得对照的，是通道层已经解决掉的几类缠绕，zlarp 的 `keyboard_pad` 若再叠加语义注入，这些缠绕会以另一种形式回来：

| Darner 的处理 | 它挡住的故障 |
|---|---|
| 绑定过的键从内置表移除 | 一把键同时触发两个通道（F 既是上车又是摇杆按下） |
| 驾驶预留键先删除再重算按钮 | 手刹键顺带触发它在步行表上的按钮，或挡住另一把绑到同一按钮的键 |
| 原生镜头与摇杆采样互斥 | 镜头和右摇杆各转一次 |
| 模式切换时吞掉已经按住的鼠标键 | 为了重新捕获而点的那一下变成开枪 |
| 轮盘用覆盖而不是再取最大值 | 轮盘无法把已经按下的扳机关掉或改成指定值 |
| 默认合成一块手柄 | 插拔手柄时游戏停在「已断开」，或重映射器变成第二个玩家 |
| 旧式键鼠时 XInput 只进 F1 | 物理手柄和键盘替身抢同一块游戏手柄 |
| 字母按位置读，键帽用布局印出来的字符 | 非美式布局下前进键跑到键帽印着 W 的那一颗 |
| 图标编号全场景一张图，启动时画死 | 暂停菜单往返之后，同一颗 A/B 图标换成另一组键 |

## 源码索引

| 主题 | 位置 |
|---|---|
| 设备、合并、替身、覆盖层、XInput 宿主 | `crates/darner-hle/src/modules/gameinput.rs` |
| XInput 进游戏还是只进 F1 | `crates/darner-hle/src/modules/gameinput/xinput_route.rs` |
| F1 从 0 号槽偷边沿 | `crates/darner-hle/src/modules/gameinput/menu_pad.rs` |
| 旧式键鼠采样和滚轮 | `crates/darner-hle/src/modules/mnk.rs` |
| 原生路径的驾驶预留键 | `crates/darner-hle/src/modules/mnk/vehicle.rs` |
| 24 通道的默认键和字母位置 | `crates/darner-core/src/pad.rs` |
| 杂牌 HID 的厂商按钮表 | `crates/darner-hle/src/modules/gameinput/generic.rs` |
| HID 与 XInput 占槽 | `crates/darner-hle/src/modules/gameinput/playstation.rs` 的 `slots` |
| 弧度镜头钩子 | `crates/darner-hle/src/mousehook.rs` |
| 光标回中在原生镜头下关闭 | `crates/darner-hle/src/modules/lifecycle.rs` 的 `captured_mouse_delta` |
| 自带通道绑定 | 仓库根目录 `bindings.ini` |
| 图标编号、键帽、动画提示跳过 | `crates/darner-game/src/prompts.rs` |
| 影片地址钩子 | `crates/darner-game/src/prompts/hook.rs` |
| 启动时选键帽还是 PS 符号 | `apps/darner/src/run.rs` 的 `redraw_prompts` |
| 用户可见设置（与路由有一处不一致，见上文） | `README.md` 的控制器和 MOUSE AND KEYBOARD 节 |

Darner 自己的 `docs/larp-input.md` 是对 larp v1.1.0 的差异备忘，不是本文的依据。其中已经点出同一条缝：larp 用一条 `mnk_pad` 送出侧键、滚轮和扳机；Darner 把 `bindings.ini` 留在旧采样器，原生鼠标键另走覆盖层。
