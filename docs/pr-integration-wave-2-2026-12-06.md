# 社区 PR 第二批整合记录（2026-12-06）

本批按[冻结评估报告](../../pr-evaluation-2026-12-06/评估报告.md)继续移植 9 个 PR，承接[输入整合](input-integration-2026-12-06.md)和[首批记录](pr-integration-wave-1-2026-12-06.md)。改动位于本地 zlarp 工作区，未创建 merge commit、提交或推送；冻结清单不等同于所有 PR 均已合并。

开始时 HEAD 为 `459db1396fe1703265add4bccf81753bbd016c0c`，工作区已有未提交改动。本批保留这些改动，并以开始时的实际文件保存基线。来源提交及原始补丁见[本批证据目录](../../merge-wave-2-2026-12-06/)。

## 已整合内容

- [#753](https://github.com/gamingwithhomie/larp/pull/753)：补齐 HUD 位置、缩放的标签与说明。另发现位置选项值仍显示英文，补入“居中 / 屏幕边缘”的九语言显示翻译；配置文件继续使用原始英文选项值。
- [#722](https://github.com/gamingwithhomie/larp/pull/722)：XMA 音频衔接状态保留在宿主端，游戏重叠缓冲区仅写入 16 字节标记，避免保存完整状态时超出小缓冲区。恢复时取走状态一次，最多保留 1024 份，释放上下文时清理。保留 zlarp 已有的逐音轨锁。
- [#761](https://github.com/gamingwithhomie/larp/pull/761)：区分原始 / 结构化缓冲区与有类型缓冲区的空 UAV 描述符，包括 placed view，避免空槽位缓存混用类型。
- [#716](https://github.com/gamingwithhomie/larp/pull/716)：大间接调度由两段扩为四段，宿主暂存和 HLSL 写入数量同步。覆盖 3840×2160 对应的 259200 个 gather 工作组，四段上限为 262140。
- [#730](https://github.com/gamingwithhomie/larp/pull/730)：级联 tile list 使用 `R32_UINT` 对应的无符号整数 UAV，去除经浮点格式往返转换的读写。
- [#349](https://github.com/gamingwithhomie/larp/pull/349)：为水下体积传输替换着色器补入六个静态采样器的接口声明，包含比较采样器。
- [#528](https://github.com/gamingwithhomie/larp/pull/528)：自动后台管线编译线程数按总物理内存限流：≤8 / 16 / 32 GiB 分别最多 2 / 4 / 8 个；只降低原有 CPU 算出的数量，内存更大或未知时保留 CPU 结果。有效手动配置优先。针对上游“变量存在但无效仍绕过上限”的边界做本地修正：空值或无效值使用自动限流。
- [#778](https://github.com/gamingwithhomie/larp/pull/778)：GPU 提交落地释放资源时借用已有范围，仅在合并新范围时分配副本，保留重复范围的诊断及去重释放逻辑。
- [#768](https://github.com/gamingwithhomie/larp/pull/768)：光追底层结构的存活资源集合直接生成持有数组，减少中间资源克隆，保持表项、偏移、可选持有对象与范围的对应关系。

## 来源与适配

本次重新核对了九个 PR 的远端 head。[source-pins.json](../../merge-wave-2-2026-12-06/source-pins.json)同时保存评估时和本次整合时的完整 SHA。

其中 #722 更新至 `b1b9b951d11624a0c8619192a95a1e7f911ee0cb`，#761 更新至 `4c178ec43de56edc019b5bdad0efd905ea70eee4`，#768 更新至 `7a894438dea6ce6ca68f59d00bb8753014d4e620`，#778 更新至 `6565cec24db8b1bb1fff0ee7ee4cc1d80c3682cb`。这四个 PR 在评估后增加了回归测试及内部可测试函数，本批已纳入；其余五个 head 与评估快照一致。

本地追加间接调度容量 / HLSL 实际编译测试、水下接口解析测试、内存分档边界与配置优先级测试。线程策略的中英文使用说明同步更新到[性能说明](performance-and-stutter.zh.md)与[环境变量参考](environment-variables.md)。本批界面文本共新增 6 条，九种语言现各有 517 条消息；无新增需展示给用户的音频 / GPU 设置或日志翻译入口。诊断日志继续保持原格式。

## 验证

- `cargo test --workspace --lib --bins --locked --config profile.dev.debug=0 --config profile.dev.incremental=false`：11 个测试套件，296 项通过、0 失败、16 项忽略；比前批增加 11 项通过的测试。详见 `tests.log`。
- 默认及 `--features diagnostics` 两种 `cargo check --workspace --all-targets --locked`（同上 dev profile 配置）均成功，详见 `check-default.log`、`check-diagnostics.log`。
- `cargo build --release -p larp --locked` 成功，详见 `build-release.log`；存在未使用代码和链接器消息警告，无构建错误。
- release 冒烟通过：版本 / 帮助 / 配置命令、从空工作目录自动发现构建后的替换着色器、九语言日志 ZIP 输出、归档 CRC、日志用户路径脱敏与配置文件保留。详见 `smoke-release.log`。
- 九语言目录均为 517 条，键集合、排序、非空值、编号占位符一致。水下 `.interface` 源文件与构建输出逐字节相同；级联 tile list 的 DXIL 已更新并核对散列。详见 `validation.json`。`git diff --check` 通过，仅有工作区换行转换提示。

Release 文件：`target/release/larp.exe`，SHA-256：`7b2bdc9f2cc09f472ef8392f365af37202d782d9d52269efb54a1bbb0bd325a1`。构建后的级联 tile list DXIL SHA-256：`434dfbeae170119310645a6ca30bf8126176c8e8a5459314ce7d659facb4e54b`。

针对本批的回归覆盖包括：音频标记后方的哨兵字节不变、衔接状态仅恢复一次、过期状态淘汰、释放上下文清理；空 UAV 类型选择；重复范围保持借用、新范围触发合并；光追表项对齐及可选持有对象筛选；内存档位边界和有效 / 无效覆盖值。间接调度测试使用系统编译器实际编译 clamp HLSL，替换 HLSL 由构建脚本调用 DXC 编译并验证。

这些结果验证代码路径、构建与命令行行为；尚未完成真实游戏中的音频衔接、水下白闪、4K 残留 tile、D3D12 GPU 验证层及长期内存 / 帧时间对比，不能据此宣称这些场景已经实机消失或 FPS 提升。跨语言母语审校仍可继续完善。

## 已覆盖与继续暂缓

- #746 的设置显示同步已由先前输入整合覆盖，不重复计入本批。
- #347 的 12 个持久输出像素着色器列表与当前 `BAKE_PIXEL_SHADERS` 一致，现有管线等待预算逻辑已排除这些工作，不再重复移植。
- #600 等涉及向量 / 原子着色器语义的改动继续等待 GPU 对照证据；#553、#709 等游戏二进制版本相关改动需要核对目标版本；#664 的缓存清理边界继续评估。这些均未以“优化”名义直接并入本批。

## 审阅与回退

本批实际增量见证据目录的 `this-wave.diff`，源文件前后散列见 `file-manifest.json`，开始时工作区差异为 `baseline.diff`，结束时为 `end-workspace.diff`。`baseline/` 保存受影响文件的开始版本。新增水下 `.interface` 文件及本记录在基线中不存在。

需要回退时，仅按本批增量逐项恢复，并核对文件是否又有后续改动；不要对整个工作区执行 reset / clean，以免丢失此前输入修复和用户的其他未提交工作。部署时使用同次构建的 `target/release/larp.exe` 与 `target/shader-replace/` 全套内容。
