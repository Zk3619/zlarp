# Regression: legacy options.ini and inherited environment must not lock F10's cap.
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$root = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..\..'))
$work = Join-Path $root ('target\launch-test-' + [Guid]::NewGuid().ToString('N'))
$savedEnvironment = @{}
Get-ChildItem Env:LARP_* | ForEach-Object { $savedEnvironment[$_.Name] = $_.Value }
function Assert($Condition, [string]$Message) { if (-not $Condition) { throw $Message } }
try {
    New-Item -ItemType Directory -Path "$work\scripts\runtime", "$work\bin", "$work\game folder", "$work\data\fixture" -Force | Out-Null
    Copy-Item -LiteralPath "$root\scripts\runtime\launch.ps1" -Destination "$work\scripts\runtime\launch.ps1"
    [IO.File]::WriteAllText("$work\bin\larp.exe", 'fixture executable - never run')
    [IO.File]::WriteAllText("$work\game folder\game_scarlett_master.exe", 'fixture game - never run')
    [IO.File]::WriteAllText("$work\game-dir.txt", "$work\game folder")
    [IO.File]::WriteAllText("$work\data\fixture\settings.ini", "frame_rate = 144`n")
    foreach ($legacy in @('60', '144', 'unlimited', '0', 'default', 'omitted', 'missing-file')) {
        $ini = "$work\options.ini"
        if ($legacy -eq 'missing-file') { Remove-Item -LiteralPath $ini }
        else {
            $contents = "stream_budget = 2000`n"
            if ($legacy -ne 'omitted') { $contents += "frame_rate = $legacy`n" }
            [IO.File]::WriteAllText($ini, $contents)
        }
        foreach ($seriesS in @($false, $true)) {
            $env:LARP_FRAME_RATE = '60'
            $selection = & "$work\scripts\runtime\launch.ps1" -SeriesS:$seriesS -ValidateOnly
            Assert ([string]::IsNullOrEmpty($selection.FrameRate)) "Frame cap forced with legacy option: $legacy"
            Assert ([string]::IsNullOrEmpty($env:LARP_FRAME_RATE)) 'Inherited frame cap reached the game environment'
            Assert ($selection.StreamBudget -eq $(if ($legacy -eq 'missing-file') { 'default' } else { '2000' })) 'Streaming option lost'
        }
        if ($legacy -ne 'missing-file') { Assert ([IO.File]::ReadAllText($ini) -eq $contents) 'Launcher rewrote user options' }
        Assert ([IO.File]::ReadAllText("$work\data\fixture\settings.ini") -eq "frame_rate = 144`n") 'Launcher rewrote F10 settings'
    }
    $env:LARP_CARD_TIMES = 'stages'
    $env:LARP_CPU_TIMES = '1'
    $env:LARP_DISPATCH_PROFILE = '1'
    $selection = & "$work\scripts\runtime\launch.ps1" -ValidateOnly
    Assert ([string]::IsNullOrEmpty($selection.CardTimes)) 'Inherited stage instrumentation reached an ordinary launch'
    Assert ([string]::IsNullOrEmpty($selection.CpuTimes)) 'Inherited CPU instrumentation reached an ordinary launch'
    Assert ([string]::IsNullOrEmpty($selection.DispatchProfile)) 'Inherited dispatch profiling reached an ordinary launch'
    $env:LARP_CARD_TIMES = 'stages'
    $env:LARP_CPU_TIMES = '1'
    $env:LARP_DISPATCH_PROFILE = '1'
    $env:LARP_FRAME_RATE = '60'
    $selection = & "$work\scripts\runtime\launch.ps1" -InheritLarpEnvironment -ValidateOnly
    Assert ($selection.CardTimes -eq 'stages') 'Opt-in inheritance lost GPU timestamp mode'
    Assert ($selection.CpuTimes -eq '1') 'Opt-in inheritance lost CPU timing'
    Assert ($selection.DispatchProfile -eq '1') 'Opt-in inheritance lost dispatch profiling'
    Assert ($selection.InheritLarpEnvironment) 'Validation did not report environment inheritance'
    Assert ($selection.Cache -eq "$work\cache") 'Inherited environment replaced the package cache path'
    Assert ([string]::IsNullOrEmpty($selection.FrameRate)) 'Inherited frame cap overrode the F10 setting'
    $env:LARP_CARD_TIMES = 'stages'
    $env:LARP_CPU_TIMES = '1'
    $env:LARP_DISPATCH_PROFILE = '1'
    $selection = & "$work\scripts\runtime\launch.ps1" -InheritLarpEnvironment -CpuTimes -ValidateOnly
    Assert ($selection.CpuTimes -eq '1') 'Explicit launcher option failed under inherited environment'
    Assert ($selection.CardTimes -eq 'stages') 'An unrelated inherited instrumentation option was lost'
    $selection = & "$work\scripts\runtime\launch.ps1" -CpuTimes -ValidateOnly
    Assert ($selection.CpuTimes -eq '1') 'CPU capture was not enabled'
    Assert ($selection.Filter -eq 'info') 'CPU reports would be hidden by the logging filter'
    Assert ($selection.Executable -eq "$work\bin\larp.exe") 'CPU capture did not select the ordinary release'
    Assert (-not $selection.Diagnostics) 'CPU capture selected diagnostics features'
    Assert ([string]::IsNullOrEmpty($selection.CardTimes)) 'CPU capture enabled GPU timestamps'
    Assert ([string]::IsNullOrEmpty($selection.PipelineWaitMs)) 'CPU capture enabled draw skipping'
    Assert ((Split-Path $selection.Log -Leaf) -like 'release-*.log') 'CPU capture would overwrite ordinary logs'
    $selection = & "$work\scripts\runtime\launch.ps1" -ValidateOnly
    Assert ([string]::IsNullOrEmpty($selection.CpuTimes)) 'CPU capture leaked into an ordinary launch'
    $selection = & "$work\scripts\runtime\launch.ps1" -PresentTimes -ValidateOnly
    Assert ($selection.PresentTimes -eq '1') 'Present handoff capture was not enabled'
    Assert ($selection.Filter -eq 'info') 'Present reports would be hidden'
    Assert ($selection.Executable -eq "$work\bin\larp.exe") 'Present capture did not select ordinary release'
    Assert ([string]::IsNullOrEmpty($selection.CardTimes)) 'Present capture enabled GPU queries'
    Assert ([string]::IsNullOrEmpty($selection.CpuTimes)) 'Present capture enabled per-draw CPU sampling'
    Assert ((Split-Path $selection.Log -Leaf) -like 'release-*.log') 'Present capture overwrites ordinary logs'
    $selection = & "$work\scripts\runtime\launch.ps1" -ValidateOnly
    Assert ([string]::IsNullOrEmpty($selection.PresentTimes)) 'Present capture leaked into ordinary launch'

    foreach ($stageMode in @($false, $true)) {
        $selection = & "$work\scripts\runtime\launch.ps1" -CardTimes -CardStages:$stageMode -ValidateOnly
        Assert ($selection.CardTimes -eq $(if ($stageMode) { 'stages' } else { '1' })) 'Incorrect GPU timestamp mode'
        Assert ($selection.Filter -eq 'info') 'GPU reports would be hidden by the logging filter'
        Assert (-not $selection.Diagnostics) 'GPU stage capture selected diagnostics features'
        Assert ($selection.Executable -eq "$work\bin\larp.exe") 'GPU capture did not select the ordinary release'
        Assert ((Split-Path $selection.Log -Leaf) -like 'release-*.log') 'GPU capture would overwrite the ordinary log'
        Assert ([string]::IsNullOrEmpty($selection.PipelineWaitMs)) 'GPU capture enabled draw skipping'
    }
    $selection = & "$work\scripts\runtime\launch.ps1" -CardStages -ValidateOnly
    Assert ($selection.CardTimes -eq 'stages') 'CardStages alone did not enable stage timestamps'
    $selection = & "$work\scripts\runtime\launch.ps1" -ValidateOnly
    Assert ([string]::IsNullOrEmpty($selection.CardTimes)) 'Stage instrumentation leaked into a subsequent ordinary launch'
    $selection = & "$work\scripts\runtime\launch.ps1" -CardScopes -ValidateOnly
    Assert ($selection.CardTimes -eq 'scopes') 'Coarse GPU timing was not selected'
    Assert ($selection.Executable -eq "$work\bin\larp.exe") 'Coarse timing selected another executable'
    Assert ($selection.Filter -eq 'info') 'Coarse reports would be hidden'
    Assert ((Split-Path $selection.Log -Leaf) -like 'release-*.log') 'Coarse timing overwrites ordinary logs'
    Assert ([string]::IsNullOrEmpty($selection.PipelineWaitMs)) 'Coarse timing enabled draw skipping'
    $selection = & "$work\scripts\runtime\launch.ps1" -ValidateOnly
    Assert ([string]::IsNullOrEmpty($selection.CardTimes)) 'Coarse timing leaked into an ordinary launch'
    $env:LARP_SUBRENDER_WORKERS = '6'
    $selection = & "$work\scripts\runtime\launch.ps1" -ValidateOnly
    Assert ([string]::IsNullOrEmpty($selection.RecordingThreads)) 'Inherited worker override reached an ordinary launch'
    foreach ($workers in @(5, 6, 7, 8)) {
        $selection = & "$work\scripts\runtime\launch.ps1" -RecordingThreads $workers -ValidateOnly
        Assert ($selection.RecordingThreads -eq [string]$workers) 'Recording worker override was lost'
        Assert ($selection.Executable -eq "$work\bin\larp.exe") 'Worker comparison selected another executable'
        Assert (-not $selection.Diagnostics) 'Worker comparison selected diagnostics features'
        Assert ([string]::IsNullOrEmpty($selection.CardTimes)) 'Worker comparison enabled GPU timestamps'
        Assert ([string]::IsNullOrEmpty($selection.PipelineWaitMs)) 'Worker comparison enabled draw skipping'
        Assert ($selection.Filter -eq 'info') 'Frame reports could be suppressed during worker comparison'
        Assert ((Split-Path $selection.Log -Leaf) -like 'release-*.log') 'Worker comparison overwrites ordinary logs'
    }
    foreach ($workers in @(4, 9)) {
        $rejected = $false
        try { & "$work\scripts\runtime\launch.ps1" -RecordingThreads $workers -ValidateOnly | Out-Null }
        catch [System.Management.Automation.ParameterBindingException] { $rejected = $true }
        Assert $rejected 'Worker comparison admitted a value outside the supported 5..8 range'
    }
    $selection = & "$work\scripts\runtime\launch.ps1" -ValidateOnly
    Assert ([string]::IsNullOrEmpty($selection.RecordingThreads)) 'Worker override leaked into ordinary launch'
    Assert ([IO.File]::ReadAllText("$work\data\fixture\settings.ini") -eq "frame_rate = 144`n") 'Worker comparison rewrote F10 settings'
    $env:LARP_REFLEX_SLEEP = '0'
    $selection = & "$work\scripts\runtime\launch.ps1" -ValidateOnly
    Assert ([string]::IsNullOrEmpty($selection.ReflexSleep)) 'Inherited Reflex sleep override reached an ordinary launch'
    foreach ($sleep in @(0, 1)) {
        $selection = & "$work\scripts\runtime\launch.ps1" -ReflexSleep $sleep -ValidateOnly
        Assert ($selection.ReflexSleep -eq [string]$sleep) 'Explicit Reflex sleep choice was lost'
        Assert ($selection.Executable -eq "$work\bin\larp.exe") 'Reflex comparison selected another executable'
        Assert ([string]::IsNullOrEmpty($selection.CardTimes)) 'Reflex comparison enabled GPU timestamps'
        Assert ([string]::IsNullOrEmpty($selection.PipelineWaitMs)) 'Reflex comparison enabled draw skipping'
        Assert ((Split-Path $selection.Log -Leaf) -like 'release-*.log') 'Reflex comparison overwrites ordinary logs'
    }
    $selection = & "$work\scripts\runtime\launch.ps1" -ValidateOnly
    Assert ([string]::IsNullOrEmpty($selection.ReflexSleep)) 'Reflex sleep override leaked into an ordinary launch'
    $env:LARP_D3D12_BACKGROUND_WORK = 'off'
    $selection = & "$work\scripts\runtime\launch.ps1" -ValidateOnly
    Assert ([string]::IsNullOrEmpty($selection.DriverBackgroundWork)) 'Inherited driver policy reached an ordinary launch'
    $selection = & "$work\scripts\runtime\launch.ps1" -DisableDriverBackgroundWork -ValidateOnly
    Assert ($selection.DriverBackgroundWork -eq 'off') 'Explicit driver policy was lost'
    Assert ($selection.Executable -eq "$work\bin\larp.exe") 'Driver comparison selected another executable'
    Assert ([string]::IsNullOrEmpty($selection.CardTimes)) 'Driver comparison enabled GPU queries'
    Assert ([string]::IsNullOrEmpty($selection.PipelineWaitMs)) 'Driver comparison enabled draw skipping'
    Assert ((Split-Path $selection.Log -Leaf) -like 'release-*.log') 'Driver comparison overwrites ordinary logs'
    $selection = & "$work\scripts\runtime\launch.ps1" -ValidateOnly
    Assert ([string]::IsNullOrEmpty($selection.DriverBackgroundWork)) 'Driver policy leaked into an ordinary launch'
    Assert ([IO.File]::ReadAllText("$work\data\fixture\settings.ini") -eq "frame_rate = 144`n") 'Driver comparison rewrote F10 settings'
    Write-Host 'PASS: legacy caps, saved settings, release timing/worker/driver comparisons and instrumentation isolation.'
} finally {
    Get-ChildItem Env:LARP_* | ForEach-Object { Remove-Item "Env:$($_.Name)" }
    foreach ($name in $savedEnvironment.Keys) { Set-Item "Env:$name" $savedEnvironment[$name] }
    $expected = Join-Path $root 'target\launch-test-'
    if ($work.StartsWith($expected, [StringComparison]::OrdinalIgnoreCase) -and (Test-Path -LiteralPath $work)) {
        Remove-Item -LiteralPath $work -Recurse -Force
    }
}
