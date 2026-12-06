# 社区 PR 第三批整合记录（2026-12-06）

按[冻结评估报告](../../pr-evaluation-2026-12-06/评估报告.md)继续选择性移植 9 个 PR，承接[第二批](pr-integration-wave-2-2026-12-06.md)。本批已写入本地 zlarp 工作区，未提交或推送；“整合”指移植相关实现与测试，不表示将上游分支及其全部祖先合并。

开始时 HEAD 为 `459db1396fe1703265add4bccf81753bbd016c0c`。已保存开始时的实际文件及完整工作区 diff，保留原有输入、资源流送、缓存和多语言改动。来源快照、远端 SHA、仅本批的补丁与文件散列见[本批证据目录](../../merge-wave-3-2026-12-06/)。

## 已整合内容

- [#665](https://github.com/gamingwithhomie/larp/pull/665)：视图描述符堆遇到普通或 console sampler 记录时，使用空视图回退，避免在错误类型的堆上调用 `CreateSampler`。同时覆盖列表临时槽和游戏槽镜像路径；采样器堆继续正常创建采样器。保留限频诊断，并补入两种采样器记录及常规视图的分类回归测试。
- [#745](https://github.com/gamingwithhomie/larp/pull/745)：NGX 4× 补帧将三个待呈现时间点重新放入生成结果就绪与原游戏帧截止时间之间，避免整体后移挤占下一轮时间。2× / 3× 保持原时移规则。本地补测空队列、不同间隔、超过原截止时间的偏移及帧顺序，过期时不延后游戏帧、不因时间相减而 panic。此改动不调整 Streamline 的独立呈现器。
- [#738](https://github.com/gamingwithhomie/larp/pull/738)：新增 `LARP_PIPELINE_BLOBS=0` / `off` 诊断开关，跳过宿主管线 blob 的加载、保存与 `GetCachedBlob`。默认仍启用；已有文件保留，管线配方及有界绘制历史继续使用。解析支持首尾空白与大小写。补入模拟驱动测试，验证普通创建和预热均只收到无 blob 请求，不读取、覆盖或排队保存已有条目。
- [#460](https://github.com/gamingwithhomie/larp/pull/460)：日志归档收集安装根目录及可执行文件旁 `logs` 内的 `play.err`，名称匹配忽略大小写。仅扩展到这个错误日志名，不收集其他 `*.err`。沿用 zlarp 已有的 Windows / Linux 用户路径脱敏和九语言归档输出。
- [#463](https://github.com/gamingwithhomie/larp/pull/463)：替换着色器目录忽略以点开头的辅助文件，避免 AppleDouble / `.DS_Store` 被视作损坏着色器。普通名称的无效 DXIL 仍拒绝并计数，回归测试同时覆盖两者。
- [#339](https://github.com/gamingwithhomie/larp/pull/339)：为已存在的 DirectStorage 暂存限制补入真实文件读取与状态完成测试：8 MiB 容量下三个 6 MiB 请求、短读失败、空闲时单个 9 MiB 超大请求，以及免费内存复制与压缩源字节计费。仅测试构建观察实际存活的文件缓冲区；确认失败后目标区不变、缓冲区和暂存额度释放。适配本地 overlapped 位置读取器，保留原有最多八次小请求回填调度。
- [#509](https://github.com/gamingwithhomie/larp/pull/509)：提取 Streamline 后端选值解析函数并补入回归测试，覆盖 `streamline` / `sl`、空白、大小写及其他值。保持显式启用策略，未设置时继续 NGX。
- [#466](https://github.com/gamingwithhomie/larp/pull/466)：提取 NVIDIA UMD 驱动版本换算函数，用两个已知向量锁定版本显示的计算；不改变驱动策略或建议阈值。
- [#598](https://github.com/gamingwithhomie/larp/pull/598)：移除 loader 未使用的 Tracy 依赖并同步锁文件；注明宿主重命名 guard 由 Drop 保持用途；仅在测试中编译未接入运行时的 PlayStation 槽位查询辅助函数。保留现有 HID 实现及其说明。

## 来源与多语言

九个 PR 的本次远端 head 已重新核对，完整 SHA 见 [source-pins.json](../../merge-wave-3-2026-12-06/source-pins.json)。#460 已更新到 `e9a73b49835b1525510f687fbd1606e96760bada`，采用其限定 `play.err` 的选择范围，继续保留本地更完整的路径脱敏。#738 已更新到 `c14dfa7b0ae2e3b2b22da9cfc2fc27e3dd5de6ed`；复核新增差异后，只移植该 PR 的 blob 开关与解析测试，不带入其分支继承的 MFG 自动选择、预加载内存策略、缓存目录及其他资源释放修改。其余七个 head 与评估记录一致。

本批新增设置属于环境变量，已在[英文环境变量参考](environment-variables.md)、[英文性能说明](performance-and-stutter.md)和[中文性能说明](performance-and-stutter.zh.md)同步说明启用方式、重启要求及缓存范围；日志收集范围也更新到[中文 README](../README.zh.md)。归档清单、完成提示和分享前检查提示复用已有九语言消息，无新增界面文本键。九种语言各 517 条消息，配置键、环境变量名及诊断日志保持原格式。

## 验证

- `cargo test --workspace --lib --bins --locked --config profile.dev.debug=0 --config profile.dev.incremental=false`：11 个套件，310 项通过、0 失败、16 项忽略，比前批新增 14 项通过的测试。
- 默认及 `--features diagnostics` 两种 `cargo check --workspace --all-targets --locked`（同上 dev profile 配置）均通过。
- `cargo build --release -p larp --locked` 通过。剩余已有 `mfg_loaded` 未使用及链接器输出警告，无构建错误。
- Release 冒烟通过版本 / 帮助 / 配置命令、空工作目录下自动发现替换着色器；九语言归档清单及检查提示、ZIP CRC、两个日志目录、日志与 `play.err` 用户路径脱敏均通过。另验证 `PLAY.ERR`、缺失 `play.err`、排除 `other.err`，配置文件保持原内容。冒烟脚本曾因 Windows 文本换行与字节断言不符而失败，修正测试为按行比较后通过，未因此改动产品逻辑。
- 九语言键集合、排序、非空值与编号占位符一致，目录文件相对本批基线未改变。`git diff --check` 与本批补丁逆向还原检查通过；[validation.json](../../merge-wave-3-2026-12-06/validation.json)、[this-wave.diff](../../merge-wave-3-2026-12-06/this-wave.diff) 和 [file-manifest.json](../../merge-wave-3-2026-12-06/file-manifest.json) 保存结果。

Release 文件：`target/release/larp.exe`；SHA-256：`1a19221ab1aee481dc844da3405c069a4f9a0a2891113aaa7cff070360acee59`。完整输出见证据目录的 `tests.log`、`check-default.log`、`check-diagnostics.log`、`build-release.log` 与 `smoke-release.log`。

以上验证覆盖代码路径、文件读写、时间计算和命令行行为。尚未完成真实游戏中 AMD 描述符行为、NGX 4× 呈现节奏、Wine/RADV 缓存问题及帧时间的对照测试，不能据此宣称实机故障全部消失或 FPS 提升。#600 的 GPU 原子替代、#553 / #709 的二进制版本适配以及 #664 的工具 / 缓存边界仍保持待验证，不纳入本批。
