# 社区 main 全量差异复核及兼容整合（2026-12-07）

本轮直接在唯一权威仓库 `E:/Sources/gta6/larp/zlarp` 工作。先提交并推送本地基线 `ce949f66df7edecc41a2f41bbfc359ab7e698eb3`，再从 `gamingwithhomie/larp` 拉取社区 main 至 `0890fd3009923a129944a3ae8eff21adc47c72c7`。远端名为 `oringin`，指向 `https://github.com/Zk3619/zlarp`。未另建工作区。

## 完整比较范围

- 相比上次社区固定点 `56d48d45cf4897c5eef919b14ecdbf8796080960`，新增 16 个提交、27 个路径。
- 最新社区树与已推送本地基线：194 个不同路径。
- 最新社区树与本轮计划提交快照 `3d857c4e6cd8b8bb4ab67bfb75d79ed5a10ced22`：185 个不同路径。
- 最新社区树与实际工作树：186 个不同路径，另含未提交的启动/打包及关联文档工作。三个快照均禁用 rename 折叠，覆盖全部历史分歧和本地独有文件，快照早于本报告及清单自身。
- [逐文件清单](community-main-0890fd3-decisions.json) 记录三个比较的全部路径、blob 身份、增删行、hunk 坐标、处置、历史评估来源及历史快照是否变化。历史不变部分沿用之前的源代码评估，明确标记 `prior-assessment-reused`；这不是每行重新完成运行时验证的声明。
- 完整 binary patch、SHA-256 和快照元信息保存在 `.git/local-maintenance/community-refresh-20261207/` 的 `baseline-full.diff`、`integration-full.diff`、`actual-full.diff`、`snapshot.json`。大体积本地证据不纳入发行提交。

## 新增社区实现的适配

1. **MFG**：覆盖实际 D3D 设备 LUID、工作站 Ada、OTA `.bin`、310.1/310.7 的 3/5 gate 与 LocalAppData 路径。继续要求唯一模式、同一 SEH 函数范围、指令边界、原子地址对齐、指令缓存刷新和页保护恢复；所有已加载 provider 通过才提升 Ada 倍率，倍率取各 provider 的最低有效上限。Blackwell 使用 provider 报告的原生能力，不伪造 6x。外部 DLL 无完整 Streamline 且无显式后端时跳过，成功加载后才改变后端偏好。
2. **Streamline 降级**：保留能力查询失败最多生成 1 帧的条件。高倍率被拒绝并降级后，动态能力刷新和再次关闭/开启 FG 均不能重新抬高上限；新增开关循环回归用例。9 种语言同步有效倍率与拒绝状态。
3. **内存**：低于 10 GiB 物理 VRAM 的卡自动使用物理/进程预算较小值的三分之一，64 KiB 对齐，显式设置优先。新增宿主可用 RAM floor，默认 768 MiB，仅限制可选副本；释放宿主内存的上传仍可执行。mip 默认保留量为预算 / 24，限制在 128..512 MiB，逐帧裁剪。上传 arena 只有完成、无等待引用且空闲超过 5 秒才回收，保留当前 arena 和稳定槽位索引，锁外释放资源。
4. **热路径与预编译**：逐个解析缓存 recipe、及时释放原始字节；保留本地 Condvar 队列及历史 burst 内存/commit 限制。depth-twin 的不变量 D3D 设置外提；RT map 使用读锁并缓存不可变空结构/counts VA；空闲 query 跳过锁，诊断原子计数按配置启用。
5. **显示、拓扑与输入**：HDR10 非空 plane 作为基底，保持 UI 顺序；面板按翻译文字拓宽并修正本地遗漏的 `fit(columns)`；对称多 CCD 选择合适单 L3 域。鼠标捕获使用客户区中心 1px ClipCursor，并保留本地前台/所属窗口判定、定时重获和移动刷新。controls 支持 UTF-8 和带 BOM 的 UTF-16 LE/BE，已有文件不可读时禁止保存，避免擦除绑定；日志包收集实际配置路径且保留脱敏。
6. **配置与文档**：`LARP_STALL_S` 支持去空白后的非负有限数值。按本地实现更新 RAM、mips、MFG、controls 编码与历史 5120/UI pool 状态。保留本地 DualSense trigger rumble / lightbar off 文档，因为对应功能仍存在；不套用社区已删除功能的说明。

## 历史分歧重新核对

五项曾延期功能已在基线实现，本轮保留其兼容设计，详见 [历史兼容报告](historical-compatibility-2026-12-07.md)：

- ownerless 描述符保留有界 RAM 与不复用磁盘行，不能将 COM 身份去重当作 ownerless 解决方案；磁盘用量仍可能增长。
- burst workers 保留内存/commit 门槛、队列锁内退场和 RAII 计数，未直接放宽为社区线程数量。
- 性能预设保留逐键事务、环境覆盖和手动修改冲突检测。
- RT barrier 仅在明确拥有资源的边界缩小同步范围，其他全局顺序保留。
- 3440/5120 与 UI pool 保留已知构建哈希、原指令和边界检查，未知构建拒绝；5120 游戏画面/HUD 仍未实机验收。

本地 fence retirement、upload leases、DStorage 限额/取消恢复、PSO 缓存及 commit 保护、sampler/tile-list 语义、受限 NVIDIA Blackwell `-Od` sidecar 继续保留。社区泛用 `winmm.dll` 自动判定为 MFG proxy 仍缺身份验证；Controls profiles、ADS sensitivity、walk scaling 等历史 UI 差异仍未全部移植，集中输入/重绑定体系不能作为功能等价证明。这些差异继续明确开放，不用本轮构建通过宣称已解决。

## 验证与提交边界

在实际主库和已有 `F:/zlarp-historical-compat-target` 下，以 `CARGO_INCREMENTAL=0` 执行：

- `cargo test --workspace --locked --no-fail-fast`：568 通过、24 忽略、0 失败（含文档测试）。
- `cargo build --release -p larp --locked`：通过。
- `cargo check --workspace --all-targets --features larp-gpu/diagnostics --locked`：通过。
- `scripts/tests/launch.Tests.ps1`：通过，仅验证并行工作与当前环境的组合状态，不纳入本轮代码提交。
- `scripts/tests/package.Tests.ps1`：通过。首次在 Codex 混合 PowerShell 模块路径下，BAT 调起的 Windows PowerShell 找不到 `Get-FileHash`；仅为重跑子进程设置系统 Windows PowerShell 模块路径后通过，未修改任何启动/打包脚本，也未改变系统持久配置。

真实 GPU、OTA DLL、驱动、长时间 RAM 峰值、RT 别名压力及 5120 HUD 验收尚未执行；忽略的 GPU 用例不能当作通过。保留既有编译 warning。

本轮按明确路径提交 23 个 Rust 源文件、9 个语言文件、环境变量说明、quickstart 的自动预算段落以及本报告/清单。启动/打包脚本及关联路径文档的并行修改全部保留且排除；quickstart 仅从基线提取本轮新增段落进入 index，工作文件保持原样。完整排除路径见清单，不能将实际树快照中的文件误认为全部已发布。
