# LarpCity v1.3.1-rc.4 覆盖评估（诚实版，2026-12-11）

**结论：此前并没有做完整评估与兼容整合。** rc.4 相对 rc.3 约 167 个 PR；策略是兼容接线，不整文件覆盖本地 `LARP_OPT_*` / Condvar / overlapped DStorage / 集中输入 / MFG / mesh 探针。

## 对照基线

| 项 | 值 |
| --- | --- |
| rc.4 锚定 | `dd35cab6` |
| 先前 zlarp 对照 tip | `13952d1`（社区 tip 已前进） |
| 策略 | 兼容接线；mesh/t252 **不**整文件合 |

## 完整度粗估

| 区块 | 约覆盖度 | 说明 |
| --- | --- | --- |
| Keyboard / mouse / controller | ~75–90% | DualSense、双拖、F10 swallow、Alt 和弦、`taps` hitch、鼠标按下闩锁、`look_*`↔`right_stick_*`；New Look Controls↔LiveStore |
| F10 / settings | ~60–75% | 含 Controls 灵敏度/倒置经 LiveStore |
| Shaders / graphics | ~70–85% | fog/bounded/rounded/#716/compact/`is_provably_*`/#5145；**mesh/t252 整块刻意缓** |
| Crash / memory / tools | 低～中 | 未做 rc.4 全表 |
| Linux / AMD / Arc | N/A 为主 | Windows NVIDIA 优先 |

## 本轮及续轮已接

- **`236f4d10` / #5145 / #4189 / #3669 / #4568（部分） / #4967 / #4726**
- **#2577** 本地已有 `anchor_deadlines`；**e5e38979** 始终 UMin
- **#2446** DrawnResidency 4 GiB/6 GiB 滞后 **+** `page_file_growth` / `SystemCommit.growable` 计入 headroom
- **#4499** `retain_built_graphics` + `GUARDED_BUILDS`（接到 `DrawnResidency.stopped`）
- **#5122** `write_mapped`→`bool`；`store_runs`/`take_stored` 失败跑保留
- **#3364** `taps` hitch 队列 **+** 鼠标 `mouse_down`/`polled_mouse_buttons` 按下闩锁（保留本地 `WheelQueue`）
- **#5471** 本地 `look_*`（默认 I/K/J/L）+ `right_stick_*` 别名兼容社区 controls.ini
- **#4570** 本地 `settings/extra.rs` 已 LiveStore 路由灵敏度/倒置 — 无需再搬
- **`eba0bf25` mesh/t252**：**明确保留本地额外替换与探针，不整文件合**

## 明确仍缺 / 暂缓

1. **`eba0bf25` 其余** mesh / t252 / DXIL IR 大块 — **刻意不整文件合**
2. 工具链 / 文档 / Linux·AMD·Arc 专线 — 未作 rc.4 全表
3. tip 推到 `dd35cab6`/`58f9c9c6` 全量 `crates/` 再扫

## 验证

- 定向：`host_float_tests`、`drawn_commit_*`、`dynamic_slot_*`、`invalidating_spans_*`、`both_drags_*`、`menu_poll_state_boundary_*` 此前已通过
- 续轮新增：`one_click_is_one_press_*`、`right_stick_aliases_*`、`taps::*`、`headroom_counts_*`、`a_reference_keeps_*`、`guarded_pipeline_*` — 见本轮测试输出
- 未做 rc.4 全量回归，未做实机
