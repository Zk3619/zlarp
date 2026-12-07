# 社区性能优化兼容整合：6ef5191

来源：社区 main `56e8ad001364c9a73f36d90db61b56c558f78ed6` → `6ef5191d8843790b4d8072820bdcdd64d4307106`，29 个提交、47 个路径。本地整合基线 `0b7cc36d34225db1cd7844e8c68bc136b6fc202e`；唯一权威仓库为 `E:/Sources/gta6/larp/zlarp`。候选目录只是验证用源码导出，不是另一个主库或 Git worktree。

## 性能优化与兼容取舍

- **GPU 提交与回收**：延迟生成跨队列 Touch，预处理状态及资源声明复用，pager 完成批次复用 Vec。保留提交锁、Flight 对命令列表的保活、本地 extracted batch、fence 和锁外回调；不以新热路径替换原生命周期保护。
- **管线编译**：quad variant 默认异步准备并沿用 base fallback；持久/bake 工作继续等待。quad 常驻接入本地 drawn policy（4 GiB commit 下限、查询失败保守停止、停止锁存、每 64 次准入及周期采样、preload/显式关闭）。完整 graphics retention 仍是独立显式策略。保留 Condvar 队列、worker 计数、Wine 栈、RAM 上限及额外线程的 512 MiB/线程与 8 GiB 余量限制。新增累计 in-play 编译及等待统计；磁盘 blob 的 adapter/device/driver/PIX 身份隔离继续保留。
- **DirectStorage #1549**：自动解压线程按 RAM 档位限制，显式有效 override 仍优先。保留本地单次扫描、队列顺序和最多 8 次 backfill 的防饥饿机制；不直接替换为社区不等价的 winner 选择。补齐阻塞优先请求、部分排空、超大请求及队列内顺序测试。
- **音频 #1585**：复用 Opus/XMA 解码 scratch、环缓冲和 Converter 前缀；FFT/IMDCT 使用分离实虚数组及小尺寸专用循环，减少分配。inactive/active/drained 原子状态减少无工作时的锁操作，保留本地诊断和线程注册。修复合并遗漏的 Slot 初始状态。
- **纹理 #1436 与文件**：3D thick mip 布局、尾部深度及偏移处理，BCPack scratch 和厚纹理遍历 scratch 复用；文件小读使用可重入时退回独立缓冲的 TLS scratch。布局 roundtrip 和解码/复用回归在测试范围内，真实资产覆盖仍有限。
- **着色器 #1769/#1679 及 wave32**：BDD 唯一表/ITE cache、postdom scratch、whole-block 和 joined memo、InstSet 边界、lane-mask widening，替换键改为严格 16 位十六进制；反射/阴影/probe 等路径按 hash allowlist 适配。保留本地替换阴影策略及未知 shader 的 fallback。缓存与静态分析优化不构成所有 GPU 的画面等价证明。
- **诊断与启动**：copy queue/upscaler GPU 区间及标签；移除重复的零长度 DLSS 标签。输入/host 详细统计移到 DEBUG，INFO 的必要统计保留。host 名称在首次相关 DLL 加载前准备，保持本地生命周期。debug/GBV 使用一次读取的明确布尔解析，`0` 真正关闭；DRED 仍采用自己的存在性语义。
- **等待 #1629**：`LARP_WAIT_SPIN_US` 默认 0、最大 200 µs，仅非 alertable 单对象等待；错误/abandoned 不按 timeout 重试。poll 在原始 wait 前，因此有限 timeout 可额外延长，不默认开启。
- **TAA 回退修正**：不再因 DLSS/FSR/DittoSR 自动强制 `taa=0`；默认保留游戏值，移除过时 `LARP_KEEP_GAME_TAA` 说明，九语言补齐设置描述。保留本地 frame_rate/sync_interval 默认覆盖；额外修复恢复默认时 queued apply 绕过该规则的合并偏差。
- **CI 与维护文件**：接入 merge queue 触发和 JSON 校验；本地语言 JSON 嵌入构建，继续执行 Rust 检查。社区 CODEOWNERS、PR template、AGENTS 和 docs/locales-only 跳过构建策略不覆盖本地政策。

## 完整差异与历史保护

[逐路径清单](community-main-6ef5191-decisions.json) 对新社区、基线、候选、合入时工作树按禁用 rename 折叠的路径全集记录 SHA-256；包括历史差异和并行未提交文件，不只记录 47 个新增路径。相同字节沿用原评估，新增/重叠的性能路径作本轮语义复核；其余历史差异保留本地实现并链接旧记录，不声称全部历史行重新逐行或实机验证。

历史状态沿用[上一轮及后续补齐记录](community-main-56e8ad0-2026-12-07.md)，不得退回早期“全部延期”或当作社区分支完整等价：

- Ownerless descriptor canonical key、活跃槽位引用及 generation 安全，继续保留本地实现；COM retained resource 去重不作为软件表回收证明。
- 菜单编译线程保留本地预算、退出及再次启动规则；性能预设和设置导入导出保留逐键冲突、多文件事务和备份状态保护。
- #1458 飞行/解谜与 profiles、ADS、walk scaling 继续通过本地集中路由；控制器/键鼠共存和释放保护保留。#1576 stamped-prefix 已有兼容适配，继续保留 extracted queue 和重入提交保护。
- RT UAV barrier 保留本地资源/别名/回退排序策略；3440/5120 与 UI pool 继续受构建、原字节、hash、cave 和预算边界约束，真实 HUD/标题布局仍待验收。
- 复杂帧率面板继续独立显示 **RAM working set（含共享页）** 和 **Commit**，不以 commit 代替 RAM。不覆盖并行修改的窗口、分辨率、输入、计时、翻译和启动/打包工作。

## 验证与限制

- 独立提交候选：diagnostics 全目标检查及 Release 构建通过；全工作区测试 **733 passed / 30 ignored / 0 failed**。
- 合入后的实际组合工作树：diagnostics 全目标检查及 Release 构建通过；全工作区测试 **772 passed / 33 ignored / 0 failed**。额外测试来自并行本地工作，不纳入本轮独立提交。
- 独立提交候选的打包回归通过：版本备份、FULL/UPDATE 内容和哈希、配置保留及已安装启动入口。源码导出首次因缺少 Git 身份中止；仅提供主库只读元数据后重跑通过，没有修改启动或打包文件。
- 九种语言保持键集合、排序、重复键与占位符检查通过；本轮只补充 TAA 描述，保留其他并行翻译。源码差异通过 `git diff --check`。

Rust 使用原已核实缓存 `F:/zlarp-historical-compat-target` 和仓库固定工具链；没有迁移缓存。候选和合入后实际树的最终命令与计数见逐路径清单的 validation 字段。诊断构建包含 DXC 着色器编译；ignored GPU 测试单列，不计为通过。

未运行真实游戏、GPU validation 长时压力、实际音频资产听辨、Wine、USB/蓝牙、长时内存或 5120 HUD 验收；不能由编译或单元测试推导 FPS 提升、全部硬件正确性或全场景无回归。启用等待轮询、graphics retention 等选项时仍需对照实际机器测量。
