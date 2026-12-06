# 社区第二次更新整合 — 2026-12-06

快照：2026-12-06 20:06:24 北京时间。205 开启 / 8 新增 / 22 head 更新 / 175 未变 / 23 关闭。

本轮社区 main 从 84241f6 到 5b171e5，共 35 个提交、56 个文件；按功能审阅并选择性适配，没有整分支覆盖。

- 源码适配 #899：AVX2 运行时检测、scalar 回退与变化区间对照；补正上游随机语料长度越界。
- 源码适配 #908：前台且未最小化时 display-only 防息屏，失活/最小化/销毁释放；补齐游戏自有窗口与初始 owner-thread 消息。
- 源码适配 #911：末项 pipeline subobject 可省纯对齐尾字节，保留截断/溢出检查，仅复制已验证长度。
- 文档适配 #900：Wine/NVIDIA 12GB 个案的单次 sparse-buffer 排查，默认和失败回退保持 1，未声称实测收益。
- main 子集：descriptor 等待退避及发布回归、draw::Built 稀疏表/最多 8 项复用池/大容量裁剪、两项 descriptor heaps 栈数组、NGX 诊断、5120×1440、DualSense 零力度/停止释放状态。
- 输入保留：W/S 和 F10 即时驾驶、50ms 窗口线程鼠标捕获维护、失焦/取消清零、滚轮与 #883 视角 latch 清理。#794、#792、#840 的大型输入/资源/硬件改写继续暂缓。
- #914 已由前轮 SMBIOS u32 扩宽比较覆盖；#746 已由本地 LiveStore 即时状态覆盖。#871 仅 NGX 诊断子集由 main 覆盖，不算整个 PR 已合入。
- main 图形预设暂缓：环境锁解开后的新覆盖可能缺原值备份；restore 不尊重锁且清除失败项备份，保存失败需事务式处理。GPU 退休/回收、显示高刷、pacer、音频锁和常驻 PSO 等仍需各自验证。

本轮没有新增玩家界面消息；九语言各 524 条，键、顺序、非空值、占位符与既有 HUD 键检查通过，文件与本轮基线一致。5120×1440 是数字枚举，技术 tracing 沿用原英文约定。未注册缺键的俄语分支。

验证：release 工作区 365 passed / 0 failed / 18 ignored；默认和 diagnostics 全目标 check、发布 build、九语言 CLI/ZIP 编码脱敏/CRC 冒烟通过。首次发布构建因 E 盘耗尽失败，将可再生成的 debug 增量缓存移到 F 盘后原命令重试成功。未运行真实游戏、手柄或系统电源实测。

并行工作边界：上述结果对应命令执行时工作区。发布构建完成后，另一个进行中任务继续修改 slotfree.rs 和性能文档；这些后续修改及新增模块不纳入本轮补丁，也不宣称由上述 365 项测试和二进制覆盖。完整差异清单另存 concurrent-final-changes.json。

完整 [交互清单](../../pr-refresh-2-2026-12-06/index.html)、[逐项评估](../../pr-refresh-2-2026-12-06/评估报告.md)、[来源与文件哈希](../../pr-refresh-2-2026-12-06/source-pins.json)、[本轮专用补丁](../../pr-refresh-2-2026-12-06/integration.diff)。旧报告保留为历史快照。

本轮构建及冒烟时 SHA-256：`d1700e89d7ece98dc5724834d16745d0972c50a563572c65ca1056266cdb69d3`。release_sha256 是本轮构建及冒烟时的记录；target/release/larp.exe 为共享输出，已被其他进行中任务后续重建覆盖，不将当前文件冒充本轮已验收二进制。

实机验收：Alt+Tab、最小化/恢复、全屏与游戏窗口前台防息屏释放；鼠标越界/失焦后按键不保持；USB/蓝牙 DualSense 零力度、退出及重连；5120×1440 菜单和画面；长时行驶/区域切换下缓存容量与帧时间。

按功能移植，未提交、未推送。验证覆盖混合工作区，不代表所有候选分支验收。

English: Selectively adapted the main delta through 5b171e5 and PR subsets #899/#908/#911, plus documentation #900. Preserved immediate W/S driving, focus-loss input release and cursor maintenance. Nine locales retain 524 messages. Workspace release tests (365 passed, 18 ignored), both checks, release build and multilingual CLI/ZIP smoke passed. No game, controller, power-policy or GPU runtime validation is claimed. Changes remain uncommitted.
