# 社区 main 56e8ad0 全量差异复核与兼容整合

本轮直接在唯一权威仓库 `E:/Sources/gta6/larp/zlarp` 整合，基线为 `c7ad72a1dbf1b954d3b0e7625dc61032721bb59d`。社区来源固定为 [`56e8ad001364c9a73f36d90db61b56c558f78ed6`](https://github.com/gamingwithhomie/larp/commit/56e8ad001364c9a73f36d90db61b56c558f78ed6)，与用户提供的拉取记录一致。相对上次 `0890fd3009923a129944a3ae8eff21adc47c72c7`，共 72 个提交、91 个变更路径；合并提交包含在计数内。

## 比较与提交边界

- 整合前实际工作树快照 `ab1b5e01069b59fccd062d99ac56058046479245`，采集于 2026-12-07 05:41:06 北京时间。Git 默认重命名识别摘要为 251 项；禁用 rename 折叠后完整展开为 253 个不同路径，包括历史分歧及本地独有文件，逐路径清单采用后者。
- [结构化逐路径清单](community-main-56e8ad0-decisions.json) 分别保存基线、独立源码提交候选和实际组合工作树的完整差异目录、blob 身份、增删行、hunk 坐标、处置及旧评估是否仍可复用。禁用 rename 折叠，不漏掉只存在于一侧的文件。
- 73 个源码、依赖及着色器路径进入本轮独立候选。候选从“整合前工作树 → 本轮结果”的增量提取，再应用到已提交基线，不把并行工作一并提交。重叠的 `run.rs` 和 `d3d12x.rs` 单独解决，随后导出该候选独立编译、测试。
- 启动/打包、旧 `options.ini` 帧率项、`launch.Tests.ps1`、实时分辨率/帧率等并行改动留在原工作树，未纳入本轮源码提交。PR 评估摘要和本轮记录单独更新。
- 完整 binary patch 和验证日志保存在本机同级目录 `../community-main-56e8ad0-2026-12-07/`。结构化清单记录 patch 的 SHA-256；源码快照早于本报告及清单自身，避免自引用。临时源码导出用于验证，不是新的 Git 工作区或主库。

完整目录核对不等于对全部历史行重新进行运行时验证。本轮重点复核新变化、重叠调用路径及历史延期项目；只有两侧 blob 都与旧清单一致，才标记可沿用旧评估。

## 已适配功能

1. **着色器**：接入整数 image_load、UINT 分类器、descriptor join/wave32、perm/movrels、位码/GVN、GFX10 查表与 DXBC hash 优化及回归测试。保留本地 heap/转换边界；修正社区替换着色器 `191ecaed66eea3b1` 的 UINT 参数与内部别名不一致，交由 DXC 编译验证。新增 replacement 与现有资源视图配套。
2. **描述符与内存热路径**：CopyMemo 通过 `LARP_COPY_MEMO` 显式开启；纹理 TLS cache 通过 `LARP_TEXTURE_AT_CACHE` 显式开启。回收只接入空闲原子快速跳过，继续使用本地队列提取及 fence 保活。write-watch 使用无分配 VEH 扫描、二分查找和单块快速路径；安装异常处理器失败时不施加页保护。
3. **GPU、管线与显示**：接入 queue suspend/resume、64 MiB shadow snapshot pool（锁外释放）、quad_mask 的 base fallback、RT 变换不变量外提、窗口销毁后 swapchain 重建。保留本地 worker Condvar、burst 内存预算、上传/资源 fence 生命周期及更宽的 RT 排序。
4. **性能显示**：接入绘制式大小面板、私有提交量、Reflex sleep/busy 统计与五秒窗口实际帧数分母。F10 六项面板设置即时应用；重置使用面板运行时默认值（含 100% 缩放），避免重置为首个 50% 选项。保留本地诊断计数开关和 stall 统计。
5. **配置**：缓存路径去空白/引号，HDR、trainer、virtual HUD 等按各自既有合法值解析；virtual HUD 统一入口。PRELOAD 只在规范化结果为 `1` 时启用。保存设置保留行内注释，并保留本地冲突检测及事务。
6. **Streamline**：插件及 DLSS model 使用绝对搜索路径。保留本地实际设备 LUID、Ada/OTA 安全补丁、provider 最低能力和失败倍率钳制，不以路径修复放宽能力门槛。
7. **DualSense**：接入逐扳机 PS5 效果、车辆 R2 notch、rumble curve、lightbar、USB PadHaptics，以及晚连接/断开/退出释放。单侧效果不再掩盖另一侧 SetRumble；保留零力度与 lightbar 禁用保护。固定 RVA 的游戏钩子仅在已识别构建安装，并验证映像范围、vtable/函数身份、rel32 范围、可执行页和指令缓存。新增 loader 拒绝无效映像/溢出的回归测试；退出及错误路径均停止输出。

新增可选手柄设置包括 `LARP_DS_HAPTICS`、`LARP_DS_HAPTICS_GAIN`、`LARP_DS_HAPTICS_LOG` 与 `LARP_PAD_EFFECTS_LOG`。自动测试覆盖编码、解析及生命周期，不代表 USB/蓝牙真实硬件已经验收。

## 仍有差异的社区项目

- **#1563 设置导入导出**：未接入 `settings/share.rs` 或菜单入口。社区 Profile/键布局与本地不同，导入需要稳定键映射、逐键冲突检测、多文件保存事务，不能覆盖本地备份状态。
- **#1458 飞行/解谜键位**：只接入车辆座位识别的兼容子集；没有替换本地集中输入路由和 `gameinput/mouse.rs`。需要补足模式切换、菜单、控制器/键鼠共存及释放测试。
- **#1576 stamped-prefix 回收**：仅移植 idle fast path。整套 stamped prefix 和合并锁不替换本地 extracted queue，尚未证明与本地 fence/重入提交的生命周期等价。
- **社区文档和翻译**：新面板涉及的翻译键在本地基线已存在；不为同步文本覆盖并行翻译。新的社区说明按实际功能归纳于本报告，没有将其原样当成本地功能承诺。PowerShell `nv-profile` 需要显式相对可执行路径；灰色空闲画面按 Start 的建议仅适用于首次编译完成后的相应状态；device hung 与 removed 应分别排查。NVIDIA 阴影和 Wine sparse 仍属于针对性可选排障建议。
- **较早输入差异**：Controls profiles、ADS sensitivity、walk scaling 和动态图标仍不能因本次 DualSense 适配而算作完整覆盖。PR 分支合并状态与本地功能覆盖分开记录。

## 五项历史延期再评估

基线已包含 [历史兼容实现](historical-compatibility-2026-12-07.md)，本轮没有回退为早期“全部延期”，也没有借新优化抹去风险：

- ownerless：有界 RAM canonical key 与不复用磁盘行保护旧 generation/软件 ID；只清除已知无效 union 字段。磁盘增长、I/O 失败恢复和长时压力仍开放，COM 身份去重不替代软件表证明。
- 菜单编译：继续保留每 worker 512 MiB 预算、8 GiB headroom、锁内退场/重启及 Wine 栈策略，不照搬社区线程数；真实驱动内存峰值待测。
- 性能预设：逐键事务、环境锁、手动/外部冲突检测、保存后应用保持有效。最终 rename 与外部编辑器之间仍无跨进程内容 CAS；导入导出不得绕开这一边界。
- RT barrier：只在明确拥有 AS 资源的预处理边界缩小同步；其余全局排序保留。矩阵 load hoist 不构成 GPU alias/池化复用压力验证。
- 5120×1440/UI pool：保留构建哈希、原指令、cave 和预算边界，未知构建拒绝；3440/5120 的真实 HUD/标题布局仍待游戏验收。

## 验证

独立源码候选树 `03cbb3f9655f700ad386375824367e62b8522930` 的工作区全目标检查、diagnostics 检查和 `cargo build --release -p larp` 均通过；工作区全目标测试为 **658 passed / 30 ignored / 0 failed**。验证在候选树的临时普通源码导出中执行，未包含并行功能文件。

当前组合工作树的全目标检查、diagnostics 检查及测试也通过，测试为 **682 passed / 30 ignored / 0 failed**。该计数包含并行工作，不能直接作为独立提交的测试计数。已有四项 prompts dead-code 警告仍存在；release 链接另有一项库/对象生成信息警告。

所有 Rust 命令继续使用原缓存 `F:/zlarp-historical-compat-target`，没有迁移缓存。替换着色器由构建脚本调用本机 DXC 编译。ignored GPU 测试不计为通过。未运行真实游戏、GPU 验证层压力、USB/蓝牙手柄、OTA DLL、长时内存及 5120 HUD 验收；不能由单元测试推导性能提升或硬件正确性。
