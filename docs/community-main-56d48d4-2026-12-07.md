# 社区 main 全量复核与兼容刷新（2026-12-07）

先完成五项历史延期功能，并把 `3ab2debd70e789f2ea7ccdbad1c1d8cbf75b1e8d` 推送到 zlarp 远端 main，随后再次 fetch 社区 main，得到 `56d48d45cf4897c5eef919b14ecdbf8796080960`。实际整合/验证目标为 `E:/Sources/gta6/larp/zlarp`；Codex 独立工作区与该主库的未提交代码不同。

## 完整比较范围

- 社区上一固定版本：`0ef11a7f9bc6d7fec6b21563cac09da3394b3fbc`，其后 15 个提交、42 个变化路径另外逐项评估。
- 社区与已推送 zlarp 提交树：154 个不同路径。
- 社区与实际主库工作树快照 `a78ca38c4283508bfb86936b21ce89dbec7327a6`：183 个不同路径（禁用 rename 折叠，迁移的原路径/新路径分别列出）。覆盖全部历史分歧，包括本地独有、社区独有、双方修改以及主库未提交文件，不局限于这 15 个提交。
- [逐文件清单](community-main-56d48d4-decisions.json) 分别记录两种比较的 blob 身份、增删行、全部 hunk 坐标、处置及历史依据。相同文件由 tree diff 排除。旧评估沿用的部分明确保留来源，不能将清单视为每行都重新完成运行时验证。
- 完整 binary diff 位于主库同级 `community-main-56d48d4-2026-12-07/`，含 `actual-main-full.diff`、`committed-main-full.diff` 和 `snapshot.json`。工作树 diff SHA-256 为 `11463f521d66e55726e69d58d56a75d5eea52a9fa0382c5d4ca5cf6be417cfd7`；提交树 diff 为 `e57b951a6496e5daac0951f32dd9e435f5e843503b879bc6f7adf3f0136ec9fc`。这些较大的本地证据没有作为发行代码提交。

## 本轮新增社区变更的适配

1. `56d48d4`：构建并加载 `191ecaed66eea3b1` 的 NVIDIA `-Od` sidecar，涵盖百万槽和 2M 槽布局；自动 workaround 仅对原生 Windows NVIDIA Blackwell、616.00 ≤ 驱动 < 621.00 生效。保留本地 UMD 解码、重 shader 串行编译及并发限制。缺少匹配 sidecar 时安全回退，Ada/Ampere 保留 O3。主库打包脚本递归收集该目录。
2. `718f436`：加入可选 `LARP_FSR_AUTO_EXPOSURE=0/off/false/no` 和正有限值 `LARP_FSR_PRE_EXPOSURE`；只作用于 AMD FSR provider，默认保留游戏曝光。
3. `7b14e1d`：NGX/Streamline 保存原始能力并动态应用 provider 延迟加载后的 MFG policy；额外保留本地安全条件：Streamline 能力查询失败时始终最多生成 1 帧，不能因 unlocker 稍后成功而提高上限。
4. `02fa2b5`：命令行及菜单保存的显存/流送预算统一为 1..1048576 MiB 整数。
5. `77e4810`：创建 stencil twin 时缓存 footprints，避免每次拷贝查询和临时分配，保留资源生命周期及拷贝同步。
6. `5e78821`：性能禁用开关判断前去除首尾空白；`a0ea5f0`：共享音频 heap 测试串行保护。

## 最新差异中保留和未移植的内容

- `c33539a`：本地已有 per-monitor 物理像素 DPI 上下文及显式 Windowed/Borderless/Exclusive 状态机。保留用户显示选择，不引入社区基于 oversized window 自动切换 tearing 的分支。
- `d92ec63`：社区将任意非系统 `winmm.dll` 当作 MFG proxy，并自动禁用内建 MFG/偏好 Streamline。尚缺 DLL 身份与有效能力验证，保留本地显式 provider 成功加载路径；该自动识别本轮未移植。
- `6d3ec94`、`ab2b8f9`、`af21f98`：本地已有 Auto/Mnk/Pad、多设备/SDL3、集中重绑定及控制器布局。社区 Controls profiles、ADS sensitivity、walk scaling 和车辆绑定变更与本地主库并行输入工作重叠，本轮未整体替换，不能声称已完全具备这些新增输入 UI。实际主库输入改动已纳入完整快照和组合测试。
- `f6b38f6`、`2881a75`、`da6db83`：保留 zlarp 文档、维护者/CI 和发行标识；社区商标清理、CODEOWNERS、v1.1.11 文档不是运行时功能等价证明。

## 五项历史延期项目的当前结论

这五项不再沿用前次“延期”结论；实现、限制和测试范围见 [历史兼容整合记录](historical-compatibility-2026-12-07.md)。

- **Ownerless FIFO/规范化已适配**：有界 RAM + 不复用的磁盘行，淘汰不使仍被复制的软件 ID 失效；只清理已知非活跃字段。磁盘用量仍随新记录增长，并非全存储硬上限。
- **编译 burst workers 已适配**：内存/commit 门槛、显式线程配置保护、队列锁内退场、RAII 计数及重新启动。真实驱动内存峰值尚未测量。
- **一键性能预设已适配**：逐键备份/恢复、环境覆盖、文件事务及冲突检测，不覆盖手动修改；外部进程最后 rename 仍有极短竞争窗口。
- **RT 专用 UAV barrier 已保守适配**：仅缩小明确拥有资源的边界，其余全局同步保留；不声称消除了所有全局 barrier。
- **5120×1440/通用 UI pool 已适配**：保持构建哈希/原指令/边界验证，未知构建拒绝；实际游戏画面与 HUD 尚未验收。

此前本地 fence retirement、有界上传、安全复制、DStorage 限额/取消恢复、PSO 缓存/驻留 commit 保护、六字 sampler 与整数 tile-list 语义继续保留。旧报告中的 ownerless/burst/preset/RT/5120 延期文字仅代表历史状态，以本记录及历史兼容报告为准。

## 验证与提交边界

本轮在实际主库、已有 `F:/zlarp-historical-compat-target`、`CARGO_INCREMENTAL=0` 下执行：

- `cargo test --workspace --locked --no-fail-fast`：**535 通过、22 忽略、0 失败**（包含文档测试）。
- `cargo build --release -p larp --locked`：通过。
- `cargo check --workspace --all-targets --features larp-gpu/diagnostics --locked`：通过。
- release CLI 拒绝 `--stream-budget 0`（exit 2）；version 可运行。两种 heap 的 `nvidia-od` DXIL 均实际生成，各 513728 字节。
- `git diff --check`：通过。保留现有 warning。

上述是包含主库未提交输入/翻译/显示修改的组合验证，不能代替纯本轮提交树或实际游戏长时间/GPU 验证层测试。独立提交树的旧 HLE 输入/翻译三项失败在 `7dd5428` 基线同样复现，不能把主库已有修复算作本轮新增修复。未执行 Blackwell 616 驱动实机收益、5120 HUD、RT 别名压力和编译内存峰值验收。

本次提交只包含 13 个刷新文件及本报告/清单。与主库已存在改动三方合并，推进 main 时只更新 HEAD/index 并核对工作文件内容不变，保留其它并行输入、显示、翻译、文档和打包改动。完整差异快照早于本报告自身，包含未提交文件不等于已把这些文件发布。
