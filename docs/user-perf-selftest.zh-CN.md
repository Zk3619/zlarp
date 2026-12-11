# 性能自测与日志反馈（用户版）

> 发布包内文件名：`PERF-SELFTEST.zh-CN.md`（与 `series-x.cmd` 同级）。  
> 也可双击 `scripts\diagnostics\perf-selftest-zh.cmd` 打开本说明。

用于排查「帧率偏低 / CPU 占用看起来很低 / 怀疑显卡没吃满」等情况。  
按下面步骤采集后，把日志包发回维护者即可；**不必**自行解读 CardTimes / CpuTimes 数字。

配套快捷方式在安装目录：`Larp\scripts\diagnostics\`。

---

## 开始前（请务必做）

1. 使用本包里的 **`series-x.cmd`**（或你平时用的 `series-s.cmd`，全程保持同一种）。
2. **关掉** ShadowPlay / OBS / Discord 游戏内叠加录制 / 推流（任务管理器里 **Video Encode** 应接近 0%）。
3. F10 确认（主线验收口径）：
   - 帧率上限为 **无限制**（不要锁 30/60）
   - **默认画质**；超分 **关**；插帧 **关**；`scaling` **1/1**
   - 输出分辨率记清（本机目标窗常用 `1920x1080`）
   - 降画质 / 开 DLSS 仅作**兜底对照**，不要当成主线达标
4. 选一个**可重复**的场景（同一地点、相近朝向），进角色可操控后开始计时。
5. 每一轮只跑 **一种** 模式；每轮在场景里站稳游玩约 **40–60 秒**，然后**完全退出**游戏再开下一轮。
6. 带计时开关的启动（第 2、3 步）**会拖慢帧率**，只用于归因；**真正的 FPS 数字只看第 1 步**。

请准备好一并反馈的信息（日志头里通常已有 CPU/GPU/内存，仍建议手写一份）：

| 项 | 示例 |
| --- | --- |
| CPU | Ryzen 9 9950X3D |
| 显卡 + 显存 | RTX 4070 Ti SUPER 16 GB |
| 内存 | 32 GB |
| 驱动版本 | 任务管理器 → 性能 → GPU → 驱动版本 |
| 启动脚本 | series-x.cmd / series-s.cmd |
| 输出分辨率 | 例如 3840×2160 |
| 超分 / 插帧 | 关 / DLSS Quality / FG 2x … |
| 场景简述 | 例如「码头黄昏、看水面」 |
| 叠加层 FPS | 第 1 步时屏幕上的 FPS / 帧时间 / 1% low |

---

## 第 1 步：普通基线（测真实帧率）

在 `Larp` 目录双击或在终端运行：

```bat
series-x.cmd
```

- **不要**加 `-CardTimes` / `-CpuTimes` 等开关。
- 进同一场景游玩约 40–60 秒，可看一眼叠加层 FPS，然后**退出游戏**。

---

## 第 2 步：GPU 计时 `-CardTimes`（看显卡队列是否顶满）

任选其一（效果相同，都是打开 `LARP_CARD_TIMES`）：

```bat
series-x.cmd -CardTimes
```

```bat
scripts\diagnostics\series-x-gpu-times.cmd
```

- 同一场景再玩约 40–60 秒后退出。
- 本步帧率可能比第 1 步低，属正常（计时本身有开销）。

---

## 第 3 步：CPU 阶段 + Present（看 CPU / 提交是否拖后腿）

```bat
series-x.cmd -CpuTimes -PresentTimes
```

或先跑 CPU 快捷方式（仅 CpuTimes）：

```bat
scripts\diagnostics\series-x-cpu-times.cmd
```

若用快捷方式且需要 Present，请改用上面的 `series-x.cmd -CpuTimes -PresentTimes`。  
同一场景约 40–60 秒后退出。

---

## 第 4 步（可选）：GPU 相位粗分

若维护者另行要求，或你愿意多采一轮：

```bat
series-x.cmd -CardScopes
```

同一场景约 40–60 秒后退出。  
**不要**与第 2 步混在同一次进程里；分开启动。

---

## 打包日志并发送

1. 确认游戏已完全退出。
2. 双击：

   ```bat
   scripts\diagnostics\zip-logs.cmd
   ```

   或在 `Larp` 目录执行：

   ```bat
   bin\larp.exe zip-logs
   ```

3. 在 **`Larp\logs\`** 下找到最新的：

   `larp-logs-<时间戳>.zip`

4. 发送该 zip，并附上「开始前」表格里的硬件与设置说明（可复制为纯文本）。

工具会尽量遮盖常见用户目录路径；发送前仍请快速扫一眼文件名与内容，去掉你不想公开的信息。

---

## 帧率不稳 / 抽帧时先改这两项

主线：**默认画质 + 超分关 + unlimited**，1K 输出下尽量原生稳 60。帧钟已 uncap，轻场景应明显超过 60；重场景掉帧靠降软件/GPU 成本，不是靠锁帧或先砍画质。

体感抽帧（短 Present + 长 Present 交替）时优先：

1. **Reflex = 关**（GPU 已打满时开 Reflex 会加重尾巴尖峰）
2. 仅在仍难忍抽帧时，**备选**把帧率上限改成 60（`frame_rate = 60`）——稳定化兜底，不是默认目标
3. 仍不够时再试降画质 / DLSS 等**画质兜底**（与主线分开记一笔）

再测时看标题栏峰值是否还能破 60、重场景是否仍随 draws 跳；把前后体感与 `zip-logs` 一并发送。

行驶中整秒级卡顿（与站立微抖不同）可另开一轮：`series-x.cmd -PipelineWaitMs 8`（可能短暂缺画），并注明是否改善。

## 请勿做的事

- 不要在同一次运行里叠很多实验开关（除非维护者点名）。
- 不要用第 2/3/4 步的 FPS 和朋友或本机「畅玩帧率」横比。
- 不要只交任务管理器截图而不交 `zip-logs`（截图可作补充，不能替代日志）。
- 不要删改 `Larp\scripts\` 后再测。
- 不要在 GPU 已贴墙时叠开 Reflex「试手感」（本机证据会加重掉帧尾巴）。

---

## 维护者如何读（用户可忽略）

- 第 1 步：`ms` / `fps` / `draws` / `ms/1k` 为对照基线。
- 第 2 步：CardTimes graphics queue 墙钟、queue wait / not_sent。
- 第 3 步：CpuTimes 热点与 Present 交接；核当量与 GPU 空窗是否一致。
- 第 4 步：CardScopes 相位（lighting / water 等）是否异常偏重。

说明入口（开发用）：`scripts\diagnostics\series-x-perf-probe-hint.cmd`。
