# 帧生成专项（2026-12-14）

- 日期：2026-12-14。
- 范围：DLSS 模型可选性；帧生成在「人物移动 + 视角变化」下的卡顿感；多倍帧生成（MFG）收益不足；交换链释放/重建不完整。
- 运行证据：`F:/GTA.6.Recomp-InsaneRamZes/larp/logs/play.log`（RTX 5080 / 4K / DLSS quality / 6x / Streamline FG+SR / reflex boost）。
- 约束：只改本仓库 `zlarp`；不修改社区版 `larp` 与官方版 `CNF-larp`。

## 1. DLSS 模型可选性

**结论：SR / RR / NR 有真实预设接口，FG 没有；UI 现在四个都在，且各自说实话。**

| 特性 | 接口 | 位置 |
|---|---|---|
| 超分 SR | NGX `DLSS.Hint.Render.Preset.*`（A–O） | `dlss.rs` `presets`；F10 `dlss_preset`；**新增**画面设置 `dlss_preset` |
| 光线重建 RR | NGX `RayReconstruction.Hint.Render.Preset.*`（D/E/F） | `dlss.rs` `rr_preset`；F10 `dlss_rr_preset`；**新增**画面设置 `dlss_rr_preset` |
| 神经渲染 NR | `nvngx_dlssnr.dll` `DLSSNR.Hint.Render.Preset`（A main / B fast） | `dlssnr.rs`；画面设置 `dlss_nr_preset`（已存在） |
| 帧生成 FG | **无**：NGX 帧生成与 Streamline 都不公开模型预设 | F10 `fg_preset`（原本就是诚实占位）；**新增**画面设置 `fg_preset`，状态行沿用 `status.fg_preset_unused` |

实现要点：

1. 新增 `larp_game::settings::Target::DlssModel(Model)`（`SuperResolution` / `FrameGeneration` / `RayReconstruction`），三行都 `When::Start`——NGX 与 Streamline 都在初始化时固定模型，热切换必然重建 feature，不做。
2. 三行的 key 与 F10 菜单同名（`dlss_preset` / `dlss_rr_preset` / `fg_preset`），**存的是文本**（`auto` / `M` / `d`），与 `apps/larp/src/run.rs` 的 `dlss_preset_from_menu` 等解析器一一对齐，因此两个 UI 互读同一值。
3. **注意两套文件**：F10 的键在 `menu_style.ini`（`settings.with_file_name("menu_style.ini")`），画面设置页写在 `settings.ini`。`run::menu_choices` 原来只读前者，本次对这三个键增加回退到 `settings.ini`（`layer_value`），顺序：环境变量 > `menu_style.ini` > `settings.ini`。
4. 新增回归测试 `settings::tests::dlss_model_rows_keep_the_text_the_layer_reads_at_start`：每个取值必须原样往返，且 `ours()` 在运行期什么都不做。

## 2. 「人物移动 + 视角变化」的卡顿感

**根因：`shot_cut` 用固定世界阈值判断「镜头切换」，把正常高速移动判成切镜，触发 DLSS-G 历史 Reset。**

旧判据（`slfg.rs`）：两次 present 之间位移 > **3 m**、转角 > **90°**、FOV 变化 > **12°**、或（转角 > 60° 且位移 > 1 m）即视为切镜。问题在于位移是**按帧**的绝对量：

- 60 m/s 行驶时一帧（16.7 ms）就走 1 m；一次 116 ms 长帧走 7 m → 直接越过 3 m；
- 高速 + 长帧在 4K 6x 下是常态（日志：`presentCommon: Frame rate over 100.00ms` 反复出现，`times between presents` 最长 90.6 ms）；
- 每次误判 → `force_reset` → 丢掉时域历史 → 紧接的生成帧没有参考，画面「大幅变化」；反复误判即「掉帧卡顿感」。

**修复（`CutWatch`）**：把「切镜」重新定义为**不连续**，而不是「步长大」。

- 记录上几次 present 的速度（m/s）、角速度（°/s）、FOV 变化率（°/s），并对本次步长做**离群判定**：`步长 > 4 × 该速率 × 帧时间`；
- 绝对下限按帧时间放大（`3 m / 90° / 12°` × `clamp(帧时间 / 16.7ms, 1, 8)`），长帧不再被当成切镜；
- 保留绝对上限（30 m / 170° / 40°）作为兜底：无论多快，超过它一定是切镜；
- 速率学习采用「变快立即采用、变慢缓慢衰减」，避免快速平移的第一帧被上一段慢速帧误判；
- 相机 hook 掉帧（`gap`）与同一时刻两次 present 一律只「采纳新位姿」，不 Reset（原逻辑保留）。

**验证**：`slfg.rs` 内 4 个测试覆盖：快速平移/甩头/瞬移/FOV 跳变、hook 掉帧恢复、60 m/s 行驶（含 116 ms 长帧）不误判、静止时 5 m 跳变仍判切镜。另用独立 harness 复算全部阈值分支，结果一致。

## 3. 多倍帧生成收益不足

**排查结论（证据 + 代码）：**

1. 请求链路是对的：`frame_generation=6x` → `wanted=5` → `most=5`（日志 `most=5 native_most=5`）→ `num_frames_to_generate=5`，`times=6`，`code=0 result="ok"`。
2. 是否真的在跑，只能看 SDK 自报的 `num_frames_actually_presented`。原日志里这条只在 `agent_dbg` 里，**play.log 看不到**——这正是「收益不大」无法归因的原因。
3. **发现一处真 bug**：`slDLSSGSetOptions` 一旦被拒一次就 `stepped_down = true` 且 `most = min(fallback)`，并且 `switch()` 里刷新上限的分支被 `!stepped_down` 挡住 → **整局永久锁在低倍率**。启动时显存吃紧（日志 11838/14083 MB）最容易触发，之后显存释放也不会恢复，表现就是「选了 6x 实际一直 2x」。

**修复：**

- 新增 `STEP_DOWN_RETRY = 30s` 与 `State::retry_step_down()`：降档 30 s 后清掉 `stepped_down`、把上限恢复为解锁器允许值，重新尝试所请求的倍率；再被拒就再降档、再等 30 s（`stepped_down_at` 记录时间）。
- 新增每秒一行**证据日志**（info 级，进 play.log）：

```
frame generation by DLSS-G: 6 pictures shown to each of the title's frames, 6x asked;
  58 presents tagged, 0 without inputs, since the last line
```

读法：

| 现象 | 含义 | 下一步 |
|---|---|---|
| `asked 6x`，`presented 1` | SDK 收下了设置但没生成 | 看 `status`：1=输出太小、2=Reflex 未生效、4=HDR 格式、8=constants 非法、16=back buffer 序号未告知 |
| `presented 2` 且日志有 `stepped down generated frames` | 显存/运行库拒绝高倍率 | 降画质或等 30 s 自动重试 |
| `without inputs` 持续 > 0 | 该 present 没有 depth/MV（FG 当帧关闭） | 查 HUDLess/相机 hook/标题 dispatch 时序 |
| `presented` 与 `asked` 一致 | 倍率真的在跑 | 收益小是 GPU 侧成本，不是链路问题 |

`TAGGED` / `UNTAGGED` 计数器现在由这条 info 行独占（原 `line()` 里已移除，避免两边互偷计数）。

## 4. 交换链释放 / 重建不完整

**问题：三条重建路径的释放动作不一致，其中两条漏了「仍指向旧链」的东西。**

| 路径 | 位置 | 修复前 |
|---|---|---|
| FG 开关重建（proxy ↔ native） | `host.rs` `fg_rebuild` | 完整（present_queue idle → settle → idle_for_fg → slfg::disable_now → dlssfg::release_for_swapchain_rebuild → hudless::release_pool → dlssnr::before_resize） |
| **窗口销毁重建**（#1325） | `host.rs` `retire_presenter` 闭包 | **漏** `release_for_swapchain_rebuild`、`hudless::release_pool`、`present_queue::idle` |
| **普通 ResizeBuffers** | `host.rs` `need_buffers` | **漏** `hudless::release_pool` |

后果：

- `dlssfg::Presenting` 持有旧链的 COM 引用与旧尺寸的 picture set；不释放就新建链 → 新链头几帧用旧链的画面做生成，出现「残留」，并在替换完成前持续卡顿。
- HUDLess 池按尺寸缓存捕获纹理；不释放则旧尺寸槽位一直占显存（新尺寸帧又被尺寸过滤掉，等于白占），重建也要多绕一圈。

**修复**：两条路径都补上对应释放，顺序与 FG 开关重建一致（先 drain 再释放）。释放语义是安全的：`hudless::release_pool` 只丢池自身的引用，已被 `Arc` 持有的纹理仍存活到 GPU 用完。

## 5. 未完成 / 需上机确认

1. ~~第 3 项的结论需要一份新 `play.log` 的 `frame generation by DLSS-G:` 行来定名~~ —— **已确认**，见 §6.1：`asked 6x` 时 `presented` 稳定为 6。
2. `larp-gpu` 的单元测试当前无法编译（`pipeline/created/retry_tests.rs` 缺 `read_quads`、`pipeline/blobs.rs` 的 `name()` 参数不匹配，属工作区既有未完成改动），因此 `slfg.rs` 的新测试以独立 harness 复算验证，未进 CI。
3. `sanitizeResourceExtent` 的 `0 x 0` 警告（Streamline 自愈）与 `Couldn't lock the mutex on sync present` 未定位到 larp 侧成因，保留观察。

## 6. 21:10 / 21:15 两次崩溃的分析（与 FG 无关）

### 6.1 先记一条好消息：多倍帧生成确实跑满

两份日志里 `frame generation by DLSS-G:` 行连续多秒稳定在：

```
6 pictures shown to each of the title's frames, 6x asked; 34 presents tagged, 0 without inputs, since the last line asked=6 presented=6 tagged=34 untagged=0 status=0x0
```

`asked == presented == 6`、`untagged == 0`、`status == 0x0`，说明 MFG 6 倍真的在出帧（第 3 项的修复生效，`times=6` 在所有历史会话里本来就一样，没有「这次才拉高」的问题）。掉到 `presented=1` 只出现在 Bink 过场 / 关卡切换 / 无 depth-MV 的那几秒，属预期。

### 6.2 崩溃现场：系统提交量（commit）耗尽

| 时刻（UTC） | 进程 commit | 系统 commit / 上限 |
|---|---|---|
| 13:11:30 | 9290 MB | 28198 / 43165 MB |
| 13:12:31 | 12852 MB | 32445 / 43165 MB |
| 13:13:31 | 14118 MB | 31897 / 43165 MB |
| 13:14:32 | **28790 MB** | **46008 / 46508 MB** |

13:14:02 起 `larp_gpu::pager` 开始刷：

```
the host refused to commit pages of the arena ... error="页面文件太小，无法完成操作。 (os error 1455)"
```

`1455` = `ERROR_COMMITMENT_LIMIT`：不是 arena 的预算不够（`in use 3844 MB of a 6236 MB budget`），是**整机 commit 上限**不够。60 s 内 1970 次拒绝、合计 14480 MB 的申请全部落空，标题因此一直拿不到流式资源。

机器条件：

- 物理内存 31.6 GB；页面文件 `C:\pagefile.sys` 由系统托管，崩溃时 10.7 GB；commit 上限 42–46 GB。
- **C: 盘只剩 3.7 GB**。崩溃过程中上限从 43165 涨到 46508（+3.3 GB）就涨不动了 —— 正好是 C: 能挤出的全部空间。页面文件想长，盘上没地方。
- 显卡 RTX 5080（驱动 32.0.16.2101），显存占用 12111 / 14243 MB。

崩溃链：commit 耗尽 → 标题的内存 hand-out 拿到 NULL → 把非法资源交给 D3D12 → NVIDIA 驱动 fast-fail → 进程死。

WER 记录（21:10:54，即第一份日志结束的那一刻）：

```
EventType=BEX64   故障模块=nvwgf2umx.dll 32.0.16.2101
异常代码=c0000409  异常数据=5 (FAST_FAIL_INVALID_ARG)
```

21:15 那次更彻底：没有 larp 的 Application Error，只有

```
21:14:14  msedgewebview2.exe  0xe0000008
21:15:23  ApplicationFrameHost.exe  ntdll.dll  0xc00000fd (STATUS_STACK_OVERFLOW)
21:15:23  桌面窗口管理器进程已退出 (0xc00001ad, 重新启动计数: 1, 主显示设备: NVIDIA GeForce RTX 5080)
```

即整机在 commit 耗尽后连锁失败，DWM 重启 —— 所以第二次「崩溃」不是 larp 单方面的问题。

### 6.3 这不是本次四项改动引入的

同一天的 6 份旧二进制日志，`process commit` 峰值分别是 26947 / 24770 / 30400 / 30389 / 30649 MB，`host copies of title memory` 都是 6400–6700 alive / 1.0–1.1 GB —— 和出事的这两份同一个量级。今天更早还有 4 次崩溃（00:07、00:47、19:23、19:35），都是 `larp-image-b99f876b74d4a77f.dll` 的 `0x80000003`（int3/断点），**与本次两项崩溃不是同一类**，且都在旧二进制上发生。

结论：commit 高是长期状态，这次只是「系统 commit 本来就在 31.5 GB」+「页面文件长不动」两个条件同时成立，才越过了线。

### 6.4 处理

1. **必须做**：把页面文件挪到有空间的盘并给足大小（`F:` 剩 44.9 GB、`J:` 剩 31.8 GB），commit 上限才能从 ~43 GB 抬到 60 GB 以上。同时 C: 只剩 3.7 GB 本身就该清。
2. **代码侧（已部署）**：`pager.rs` 的 commit 拒绝日志改为「首次 + 之后每秒最多一条，并带被压掉的条数」，并把 `process commit / system commit 上限` 直接写进这条 ERROR —— 原来 80 s 刷 2628 行，既埋掉了原因又拖慢本已饥饿的标题；现在一行就能看出是整机 commit 不够，还是 arena 的预算不够。
