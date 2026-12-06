# 社区更新整合 / Upstream refresh — 2026-12-06

## 范围与来源

社区 main：`459db1396fe1703265add4bccf81753bbd016c0c` → `84241f6deda67b460405c11f2e9a14e82496a247`。完整 220 项 PR 评估在父目录 [交互清单](../../pr-refresh-2026-12-06/index.html) 和 [Markdown](../../pr-refresh-2026-12-06/评估报告.md)，固定于北京时间 19:37:51。新增 45、head 更新 27、关闭 7（均未在上游合并）。

按功能移植，没有 merge/rebase 整个社区分支，没有提交或推送。既有输入、三批 PR 与其他进行中工作保留。来源 pin 和验证日志在 `../../pr-refresh-2026-12-06/`。

## 本轮行为

- 管线：compute 队列优先，已请求任务优先；preload 等到 blob writer 队列清空并短暂稳定，最多 120 秒（`LARP_PRELOAD_FLUSH_S`）。仍可能超时留写入未完成，日志记录数量。低内存默认 worker 上限继续为 ≤8/16/32GiB 时 2/4/8，未接入上游 hold burst/线程优先级。
- 缓存：`LARP_PIPELINE_CACHE_DIR` 优先于标题 settings.ini 的 `[layer] pipeline_cache_dir`；空值/`default` 回默认。无效路径告警回退，拒绝缓存进入源码树。更换后重启；其他 cache/data 根不由此变更。
- MFG：成功加载 unlocker 且五个 Streamline 插件齐全、未显式指定 FG backend 时自动偏好 Streamline。显式后端优先，加载失败不切换。文件存在不等于签名/功能已验证；实际 init 保留原校验。
- 内存：分钟级诊断；`LARP_MEMORY_ORPHANS=1` 实验回收默认关闭。只回收表单独持有且空闲八帧的编号副本，通过退休链处理；之后读取可能获得零填充，不建议未经对照直接开启。
- DOF：只接入 36 个 shader hash 分类及 FOV 注释，没有新增 DOF 开关。
- #883：清空鼠标增量和 blend latch；保留 50ms owner-thread 捕获维护、失焦/取消清零和 W/S、F10 即时驾驶偏好。
- #884：Streamline token/constants/tags 全部有效才启用当帧 FG。
- #821：截断 pipeline stream 检查和算术溢出防护。
- #869：固件表长度、Type17 和频率比较溢出防护。
- #814：生成代码执行前刷新 instruction cache。
- #838：tracing 全平台依赖声明及非 Windows 警告范围。
- #796：先解码 UTF-8/UTF-16 BOM/损坏文本，再脱敏 ZIP 日志。
- #802/#790/#793：诊断过滤与游戏目录设置文档按本地启动器适配。

新增 7 个消息键、更新 MFG 说明，九语言各 524 条；缓存目录提示、加载结果、默认 INI 注释完整翻译。技术 tracing 日志延续原英文约定。

## 保留与暂缓

#829 的 F10 开关已由本地即时实现覆盖。#776 仅此前窄适配已接入，新版 ADS/quick-nav/hold 行为待验；#792 动态图标、#794 场景路由、#840 高级 DualSense 需版本钩子及实机验收。#795/#825/#826/#887/#888 等回收/并发/显存默认改动单独验证。未复制或运行管理员 Defender 排除 BAT；原可选脚本不随本轮添加。

#462/#463/#701 虽已上游关闭，本地有效修复保留。head 更新可能只是 rebase，不能重复套用分支附带更新。

## 验证

- release workspace tests：352 passed / 18 ignored / 0 failed（含 doctest）。
- 默认和 diagnostics 工作区全目标检查（locked）通过；release 构建通过。
- version/help/run help/config/shader discovery 及九语言 ZIP CRC、文件选择、UTF-16 LE/BE、UTF-8 BOM、坏字节/奇数尾字节和脱敏验证通过。
- 未启动游戏、未连接手柄，未做 GPU/Streamline/Linux/Nix 实测；测试覆盖当前混合工作区，不等于所有候选 PR 独立验收。已有未使用函数和链接器输出警告不阻断构建。
- release SHA-256：`07e907970c4026d578e4e2514d9484ffe91423edabdc50facee0d486f2f8d657`。

## 后续实机验收

1. 窗口边缘、移动/缩放、Alt+Tab、菜单和捕获切换后，视角不跳、按键/扳机不保持；W/S 驾驶、轮盘与步行/F5/F10 切换。
2. MFG 成功、缺插件、坏 DLL、显式 ngx/streamline 组合；查看日志并验证帧生成、Reflex、帧时间。
3. 低内存长时行驶/区域切换，缓存目录迁移与不可写回退；与原 worker/缓存行为 A/B。orphan 回收作为独立 opt-in 实验。
4. USB/蓝牙 DualSense 输出、断连/退出、手柄与键鼠互相接管。

## English implementation summary

Selectively adapted upstream main through `84241f6`, seven source PRs (#883, #884, #869, #821, #814, #838, #796) and three documentation PRs (#802, #790, #793). Preserved existing input fixes and RAM worker limits; deferred large context-routing, dynamic-glyph, DualSense and GPU-lifetime rewrites. MFG automatic Streamline preference now occurs only after a successful DLL load, with explicit backend choices taking priority. DOF is catalog data only. Orphan reclamation remains off by default.

Nine locales contain 524 messages with matching keys/placeholders. Release workspace tests, both check configurations, release build and nine-language encoding/redaction ZIP smoke passed. No game, controller, GPU/Streamline or Linux/Nix runtime validation is claimed. The complete pinned assessment and logs are in the adjacent `pr-refresh-2026-12-06` directory. Changes remain in the working tree without a commit or push.
