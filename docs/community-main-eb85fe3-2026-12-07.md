# 社区 main eb85fe3 兼容整合（2026-12-07）

本轮以 `E:/Sources/gta6/larp/zlarp` 为唯一权威库，本地基线 `92c7c09ecf6712a5f943ebf36a3cc25c36e719d7`，社区来源由 `6ef5191d8843790b4d8072820bdcdd64d4307106` 前进至 `eb85fe362f24b4c7379e20e68ad657e33910d0b6`：63 个提交、63 个路径。逐提交读取本轮补丁并核对本地调用路径，重新生成[完整历史路径差异](community-main-eb85fe3-decisions.json)，覆盖历史保留差异及并行工作，不只检查新增提交。不创建 Git worktree；仓库同级源码导出只用于独立验证。

## 性能与生命周期适配

- #1064/#1419/#1735/#1836：描述符读取自旋上限调整为 2048；归还动态槽位时在锁内取走保留资源并更新 bitmap，锁外析构；heap 析构清除按 heap 缓存，防地址复用。实验锁条带按每个 heap 固定计划映射，读写同槽共用同锁；`LARP_DESCRIPTOR_STRIPES=0` 默认仍为原 64 锁，1/2 分别限制至 1024/16384 锁。20,000 轮槽位竞争及条带映射测试通过；真实 CPU 抢占尾延迟、GPU 性能及长时内存仍待测。
- #1765：对象私有数据及名称表增加空表快路径，按范围清理；避免无需转换时构造 UTF-16 名称。表计数与释放保持配对。
- #687：核对并保留本地已有的同路径、同 shader cache key 并发 miss 合并，锁内再次检查缓存；不同键可并行。失败允许重试，Flight guard 退出清理注册表，保留原子缓存发布。本轮没有重复改写该缓存实现。
- #1858：在原生 Windows NVIDIA 实际 LUID 对应设备上预热 25 个静态采样器，缓存键加入位置身份；保留本地 GPU/驱动/PIX 严格身份限制。额外修复部分预热失败时的键：即使后续编号恰好匹配，也强制加入本次运行身份，并保留已建 root 的生命周期。未知采样器同样不跨运行复用。GPU ignored 用例未执行，不能把社区 RTX 5080 测量当成本地实机结果。
- #1313：保留本地有界、原子发布的 pipeline usage journal，忽略未以换行结束的残尾，兼容 CRLF；不改为社区无界 drawn append 文件。
- #1481/#1321/#1405/#375/#631：DEBUG 才统计 heap span 总字节，等待日志带逻辑 pipeline key/帧号，GPU fence wait 标记 CardWait，预算拒绝及剩余字节诊断更明确。统计读取通过已初始化 Host，避免日志触发 D3D12 初始化。
- #1903：大小面板统一按最慢 1%/0.1% 帧时间的平均值换算 FPS。复杂面板继续分别显示 RAM working set 与进程 Commit；RAM 含共享驻留页，不能解释为 private bytes。

## 输入、异步及配置兼容

- #1742：终止的 manual/threadpool/delayed 队列拒绝后续交付；开始执行与终止互斥，pending worker 用 Arc 保持生命周期，expected context 防地址复用误删；GetResult 在锁内校验并取得唯一处理权，provider 在锁外执行。覆盖并发取结果及释放/终止回归；不将这些测试扩张为所有异步 API 全部竞争已消除的证明。
- #1651/#1669：DualSense 扫描跳过失败或不支持端点，重连/停止通过 Condvar 及时唤醒；DS4 USB/蓝牙灯条支持 RGB、CRC 与重置。实际手柄、音频设备和强制退出仍待验收。
- #1580/#1538/#991/#748/#990：wheel-only 地图模式接入本地焦点/菜单/手柄活动门槛及释放规则；gamepad-only 光标隐藏仅作用于前台客户区。脚本接受 BOM，按住语义及 melee 绑定与本地集中输入路由组合，未替换本地 Profiles/ADS/walk/键边沿路由。
- #1656/#1270/#1271/#981/#1522/#1426/#1897：upscaler 的 0/off、jitter、one-queue 解析容忍首尾空格；shader replacement 保留本地三路径查找、Unicode 路径和关闭值兼容，缺少可用 HLSL 明确警告；LEAVE_OUT 支持 0x 前缀、严格 16 位 hex、去重。已有 upscaler_mode 别名与 NaN 拒绝保持。
- #1422/#1650：保留本地窗口/无边框/独占三态、Alt+Enter 持久化及 Wine 监视器逻辑，未以社区两态覆盖。#1493 修正 RAII guard 字段命名并删除失效 lint expectation。
- #1582/#964/#965/#972：DXC 去除 debug 信息；离线翻译拒绝零 worker，扫描缺失根路径明确报错；ZIP 声明 UTF-8 文件名，保留本地 create_new 竞争及脱敏策略。

## 历史差异与未移植范围

已实现的 ownerless 有界 RAM/不复用磁盘记录、Condvar burst workers、逐键预设事务、#1563 三文件导入导出事务、#1458 飞行/解谜输入、#1576 extracted queue 单锁/游标回收、受限 RT barrier 及 5120 UI patch 均保留。沿用[历史兼容记录](historical-compatibility-2026-12-07.md)、[补齐记录](compatibility-completion-2026-12-07.md)及[上一轮评估](community-main-6ef5191-2026-12-07.md)；逐路径清单标注前次哈希是否未变，不声称本轮重做所有历史实机测试。Ownerless 磁盘增长/I/O、驱动内存峰值、外部编辑器最终 rename 窗口无跨进程 CAS、RT 别名/池化、未知构建和 HUD 验收仍开放。

- #722 音频及 #695 nv-profile 已有本地更完整的实现，核对后保留。社区根 BAT 和 docs/launchers 的 UTF-8/LiteralPath 变更不覆盖本地实际脚本；用户明确排除的启动/打包工作不纳入提交。
- Polish 修改未形成独立可移植净差异；九语言本地设置键保留。#355 新俄语 catalog 缺少本地约 223 个键，暂不启用，避免英文回退冒充完整翻译。此轮新增环境变量在参考文档说明，不新增未翻译的设置菜单入口。
- Radicle mirror、社区治理/README 及其发布渠道说明不移植。AMD access violation 不直接等同编译器故障，device hung/removed 分别诊断；MFG 外部 DLL/运行库要求、mesh capability、shader 搜索与 upscaler_mode 文档按本地行为修正。
- frame-report 工具按帧数加权时间，缺失 GPU zone 为未知；窗口 P95 不伪装全程 P95。descriptor_locks 仅 CPU 争用工具，不是游戏 FPS 结果。

## 验证

- 独立候选 diagnostics 全目标检查、Release 构建通过；Rust **772 passed / 32 ignored / 0 failed**。
- 本地含并行改动的组合树 diagnostics 全目标检查、Release 构建通过；Rust **814 passed / 36 ignored / 0 failed**。组合树结果不能代替独立提交验证。
- descriptor lock 两项测试、frame-report 五项 Python 测试通过，CPU benchmark 可编译。Python 子进程显式 `PYTHONUTF8=1`；Windows PowerShell 打包回归用进程级系统模块路径，避免继承 PowerShell 7 路径导致 Get-FileHash 缺失；不修改用户配置。
- 独立候选 FULL/UPDATE、校验和、备份、配置保留、安装后入口及失败分支打包测试通过。本地并行打包回归失败：新增 `window_topmost = off` 未被其启动脚本接受；保留这些用户排除的并行文件，未将该失败算作通过，也未捆绑修改脚本。
- 共享 target 曾复用候选目录生成的旧语言表而误报 window_topmost 翻译缺失；核实九语言源码齐全后，限定 `cargo clean -p larp-core --target-dir F:/zlarp-historical-compat-target` 重建通过。未迁移缓存。最终验证使用该既有 target；完整命令、日志 SHA-256 与范围见逐路径清单。
- 不声称无警告构建；未执行 ignored GPU 用例、实际游戏、NVIDIA/Wine/手柄压力或性能 A/B。GitHub PR API/CI/review/mergeability 未重新采集，原 04:07 快照计数保持原采集含义。

## v1.2.3 完整性更正

上述俄语延期、Polish 未接入及启动打包失败是当时状态，已被[完整性复核与遗漏补齐](community-v1.2.3-coverage-2026-12-07.md)更新。此前不能据此声称完整整合；本轮补齐十语言 catalog、英文复制的控制/预设说明、实际启动入口路径兼容与外置 MFG 查找，并修复打包失败。源码/独立候选/实际组合树和硬件验收范围见新记录。PR API 数量仍是原快照，未重采集。
