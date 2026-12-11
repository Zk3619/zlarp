# 脚本分层与 Windows 发布

所有脚本仅维护在 zlarp 仓库，按职责划分：

- `launchers/`：面向玩家的 CMD / BAT 入口；仅 `configure.cmd`、`series-x.cmd`、
  `series-s.cmd` 打包到 `Larp/` 根部，编号快捷入口放在 `Larp/scripts/launchers/`。
- `runtime/`：共享启动、游戏目录配置逻辑；打包到 `Larp/scripts/runtime/`。
- `maintenance/`：用户手动运行的 NVIDIA 配置、可选 Defender 排除入口；打包到 `Larp/scripts/maintenance/`。
- `diagnostics/`：GPU/CPU 计时、`zip-logs`、中文性能自测说明入口；打包到 `Larp/scripts/diagnostics/`。
  用户指南源文件为 `docs/user-perf-selftest.zh-CN.md`，打包到 `Larp/PERF-SELFTEST.zh-CN.md`。
- `build/`：Rust release 构建；从 Cargo 输出读取实际可执行文件位置。
- `release/`：生成发布包；不上传、不创建 Git 标签、不修改版本文件。
- `tests/`：打包、运行目录集成验证；不启动游戏、不修改系统设置。

`packaging/` 是私有子模块 [Zk3619/zlarp-runtime](https://github.com/Zk3619/zlarp-runtime)
（Git LFS）。其中 `windows/runtime/` 纳入基础包 DLL（含 `bin/streamline`、`bin/xess` XeFG、
`bin/anr/dlssg` ANR、`bin/dlss/nvngx_dlssnr.dll` NR 等）；`runtime-manifest.json`
记录来源压缩包及逐文件哈希。克隆后需 `git submodule update --init` 并在子模块内
`git lfs pull`。维护库版本时在私有仓库替换 DLL 并更新清单；打包会严格核验。
基础包原有程序和着色器使用本仓库构建产物替代；配置、入口、README 由仓库统一维护。
第三方库说明见 [RUNTIME-NOTICE.md](../packaging/windows/RUNTIME-NOTICE.md)。

帧率上限统一在 F10 中设置并保存，默认无限制。启动脚本清除继承的 `LARP_FRAME_RATE`，
也不再从 `options.ini` 注入该变量。旧包留下的 `frame_rate = 60` 等配置兼容读取但忽略；
因此使用 UPDATE 升级时，即使保留旧 `options.ini`，也不会锁住 F10 的帧率设置。
需要固定帧率时请在 F10 中选择，`stream_budget` 配置仍正常生效。

## 构建与打包

在仓库根部通过 Windows PowerShell 5.1 或 PowerShell 7 执行：

```powershell
# 先单独构建；遵守当前 Cargo 配置，不迁移 target。
.\scripts\build\build.ps1

# 使用已确认来自同次构建的程序和着色器，生成 FULL 和 UPDATE。
.\scripts\release\package.ps1 -Version 1.2.0

# 单包或预发布版本；v 前缀可省略，也可把 rc 写进 -Version。
.\scripts\release\package.ps1 -Version v1.2.1-rc.1 -Package UPDATE

# 可选：-Rc n 追加 -rc.n；-Gpu nvidia|amd|''（空则文件名不含厂商段，默认 nvidia）。
.\scripts\release\package.ps1 -Version 1.2.6 -Rc 1 -Gpu amd -Package UPDATE

# 自定义现有构建产物，例如 Cargo 已配置了 target triple。
.\scripts\release\package.ps1 -Version 1.2.0 `
    -ExecutablePath .\target\x86_64-pc-windows-msvc\release\larp.exe `
    -ShaderDirectory .\target\shader-replace
```

默认输出到被 Git 忽略的 `dist/`，可用 `-OutputDirectory` 指定发布文件位置。
`-Version` 是发布版本主输入，独立于 Cargo 工作区内部的 `0.1.0` 版本；不要同时在
`-Version` 里写预发布后缀又传 `-Rc`。上传时用匹配的完整版本（含 `-rc.n`）和 `--gpu`。
每次打包在产物检查通过后，将输出目录根部已有的 zlarp FULL / UPDATE ZIP 及配套
校验文件移入 `<时间戳>-<唯一标识>-bak/`，再生成新包；不同版本和同版本重打均适用。
默认备份位于 `dist/`，自定义 `-OutputDirectory` 时位于该输出目录。已有备份目录和
其他文件不会移动，备份不自动清理；打包中途失败时仍保留备份。目录中的 `.package.lock`
用于阻止并发打包，空文件可保留。直接流式写 ZIP，不建立完整临时副本。

示例输出为 `zlarp-v1.2.0-windows-nvidia-FULL.zip`、
`zlarp-v1.2.0-windows-nvidia-UPDATE.zip` 和相应 `SHA256SUMS.txt`。
`-Version 1.2.6 -Rc 1 -Gpu amd` 会生成 `zlarp-v1.2.6-rc.1-windows-amd-*.zip`。
两个包的运行目录名称始终为 `Larp/`；切换版本只改变发布文件名及 README、
BUILD、清单、升级说明中的版本信息，不改变内部安装路径。

FULL 包含运行库、默认 `options.ini`、入口、运行脚本、程序、着色器、许可和来源信息。
UPDATE 包含相同公共文件，省略运行库与 `options.ini`，并在 ZIP 根部增加
`INSTALL-UPDATE.txt`。更新时覆盖已有完整 `Larp/` 目录；包内不含用户配置、存档、
缓存和游戏文件。运行库变更时应发布 FULL，并提示用户使用完整包。
请保留整个 `scripts/` 目录。覆盖升级不会删除旧文件；旧包遗留在 `Larp/` 根部的
编号 BAT 和 `series-x-gpu-times.cmd` 可手动删除，改用 `scripts/` 中对应的新入口。

`release-manifest.json` 记录打包文件大小、SHA-256、版本、提交和工作区是否有改动；
`BUILD.txt` 记录程序 SHA-256。同次调用的 FULL / UPDATE 共享程序、着色器、
脚本及 README/BUILD 内容。打包脚本只读取已有产物，不执行构建；缺少程序、着色器目录
或编译后的着色器时，报错并提示先执行 `scripts/build/build.ps1`。调用者须确认程序和
着色器来自同次构建。已有包的 `bin/launch.ps1`、`bin/configure.ps1` 不再被新入口使用。

Rust 构建磁盘不足时，在当前工作区对已核实的 target 执行 `cargo clean`
（自定义目录使用 `cargo clean --target-dir <目录>`），原地重试，不自动换盘。

## 验证

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\tests\launch.Tests.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\tests\package.Tests.ps1
```

测试使用小型假程序、着色器及仓库真实运行库生成两个版本的 FULL / UPDATE，核对
结构、根目录脚本白名单、公共哈希、版本、旧产物备份与同版本重打、空着色器错误、升级配置保护及解包后的启动参数。
从无关工作目录执行所有配置、启动和 GPU 计时入口，同时覆盖含空格的安装路径及游戏路径。
启动回归测试覆盖旧配置的 60 / 144 帧及无限制、继承的 60 帧环境变量、两种主机配置，
并确认启动时不修改用户 `options.ini` 或 F10 保存的设置。
另覆盖普通正式版 `-RecordingThreads 5/6/7/8` 对照、继承值隔离、非法范围拒绝，
以及对照入口不会自动打开 GPU 计时或管线等待预算。
`5` 保留游戏原始工作线程布局。异步计算由 F10 → 未测试 → 异步计算独立保存，重启后生效；
启动器不再按录制线程数自动改写此开关。当前原生资源跟踪只有 12 个上下文编号，
因此开启异步计算与 `6`～`8` 线程的组合会在启动前明确拒绝，避免越界；开／关对照使用固定 `5` 线程。
容量扩展尚未验证，不能把过去同时改变线程数和异步状态的结果当作单变量测试。
当前默认关闭异步计算，优先保证帧时间稳定。2026-12-07 在同一普通 release、固定 `5` 线程、
1920×1080、关闭重建的开／关及关闭复核中，最初两轮 CPU 占用约为 70.3%／70.7%，
未显示降低 CPU 占用的收益。后续静止复核段中，关闭／开启的原生 FPS 报告均值为
52.38／48.42，各报告帧时间 P95 的中位数为 21.6／24.9 ms，相邻帧时间变化 P95
的中位数为 3.15／8.8 ms。两段平均绘制量为 6775／7066，视角及计算负载未精确重放，
不能把这些差值全部归因于开关；开启在部分区段也有更高 FPS。该默认值是本机当前设置下
的稳定性选择，不代表所有显卡、场景均关闭更快；目前仍未达到稳定原生 60 FPS。
不验证 DLL 实际加载或游戏画面。
