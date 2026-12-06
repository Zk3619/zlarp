# 脚本分层与 Windows 发布

所有脚本仅维护在 zlarp 仓库，按职责划分：

- `launchers/`：面向玩家的 CMD / BAT 入口；打包到 `Larp/` 根部。
- `runtime/`：共享启动、游戏目录配置逻辑；打包到 `Larp/scripts/runtime/`。
- `maintenance/`：用户手动运行的 NVIDIA 配置、可选 Defender 排除入口；打包到根部。
- `diagnostics/`：GPU 计时快捷入口；打包到根部。
- `build/`：Rust release 构建；从 Cargo 输出读取实际可执行文件位置。
- `release/`：生成发布包；不上传、不创建 Git 标签、不修改版本文件。
- `tests/`：打包、运行目录集成验证；不启动游戏、不修改系统设置。

`packaging/windows/runtime/` 纳入基础包的 11 个 DLL；`runtime-manifest.json`
记录来源压缩包及逐文件哈希。维护库版本时替换 DLL，并更新清单中的
`bytes` / `sha256` 和来源信息，打包会严格核验。基础包原有程序和着色器
使用本仓库构建产物替代；配置、入口、README 由仓库统一维护。
第三方库说明见 [RUNTIME-NOTICE.md](../packaging/windows/RUNTIME-NOTICE.md)。

## 构建与打包

在仓库根部通过 Windows PowerShell 5.1 或 PowerShell 7 执行：

```powershell
# 先单独构建；遵守当前 Cargo 配置，不迁移 target。
.\scripts\build\build.ps1

# 使用已确认来自同次构建的程序和着色器，生成 FULL 和 UPDATE。
.\scripts\release\package.ps1 -Version 1.2.0

# 单包或预发布版本；v 前缀可省略。
.\scripts\release\package.ps1 -Version v1.2.1-rc.1 -Package UPDATE

# 自定义现有构建产物，例如 Cargo 已配置了 target triple。
.\scripts\release\package.ps1 -Version 1.2.0 `
    -ExecutablePath .\target\x86_64-pc-windows-msvc\release\larp.exe `
    -ShaderDirectory .\target\shader-replace
```

默认输出到被 Git 忽略的 `dist/`，可用 `-OutputDirectory` 指定发布文件位置。
`-Version` 是发布版本唯一输入，独立于 Cargo 工作区内部的 `0.1.0` 版本。
每次打包在产物检查通过后，将输出目录根部已有的 zlarp FULL / UPDATE ZIP 及配套
校验文件移入 `<时间戳>-<唯一标识>-bak/`，再生成新包；不同版本和同版本重打均适用。
默认备份位于 `dist/`，自定义 `-OutputDirectory` 时位于该输出目录。已有备份目录和
其他文件不会移动，备份不自动清理；打包中途失败时仍保留备份。目录中的 `.package.lock`
用于阻止并发打包，空文件可保留。直接流式写 ZIP，不建立完整临时副本。

示例输出为 `zlarp-v1.2.0-windows-nvidia-FULL.zip`、
`zlarp-v1.2.0-windows-nvidia-UPDATE.zip` 和相应 `SHA256SUMS.txt`。
两个包的运行目录名称始终为 `Larp/`；切换版本只改变发布文件名及 README、
BUILD、清单、升级说明中的版本信息，不改变内部安装路径。

FULL 包含运行库、默认 `options.ini`、入口、运行脚本、程序、着色器、许可和来源信息。
UPDATE 包含相同公共文件，省略运行库与 `options.ini`，并在 ZIP 根部增加
`INSTALL-UPDATE.txt`。更新时覆盖已有完整 `Larp/` 目录；包内不含用户配置、存档、
缓存和游戏文件。运行库变更时应发布 FULL，并提示用户使用完整包。

`release-manifest.json` 记录打包文件大小、SHA-256、版本、提交和工作区是否有改动；
`BUILD.txt` 记录程序 SHA-256。同次调用的 FULL / UPDATE 共享程序、着色器、
脚本及 README/BUILD 内容。打包脚本只读取已有产物，不执行构建；缺少程序、着色器目录
或编译后的着色器时，报错并提示先执行 `scripts/build/build.ps1`。调用者须确认程序和
着色器来自同次构建。已有包的 `bin/launch.ps1`、`bin/configure.ps1` 不再被新入口使用。

Rust 构建磁盘不足时，在当前工作区对已核实的 target 执行 `cargo clean`
（自定义目录使用 `cargo clean --target-dir <目录>`），原地重试，不自动换盘。

## 验证

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\tests\package.Tests.ps1
```

测试使用小型假程序、着色器及仓库真实运行库生成两个版本的 FULL / UPDATE，核对
结构、公共哈希、版本、旧产物备份与同版本重打、空着色器错误、升级配置保护及解包后的启动参数。
不验证 DLL 实际加载或游戏画面。
