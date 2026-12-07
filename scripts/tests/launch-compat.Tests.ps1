# Run in Windows PowerShell 5.1 as well as PowerShell 7.
$ErrorActionPreference = 'Stop'
$root = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..\..'))
$work = Join-Path $root ('target\launch-compat-' + [Guid]::NewGuid().ToString('N'))
$saved = @{}
Get-ChildItem Env:LARP_* | ForEach-Object { $saved[$_.Name] = $_.Value }
try {
    # Brackets are literal filesystem characters; UTF-8 must survive code page 1252.
    $fixture = Join-Path $work '[Larp] Русский üé'
    $game = Join-Path $fixture '[game] Игра'
    [IO.Directory]::CreateDirectory("$fixture\scripts\runtime") | Out-Null
    [IO.Directory]::CreateDirectory("$fixture\bin") | Out-Null
    [IO.Directory]::CreateDirectory($game) | Out-Null
    Copy-Item -LiteralPath "$root\scripts\runtime\launch.ps1" -Destination "$fixture\scripts\runtime\launch.ps1"
    [IO.File]::WriteAllText("$fixture\bin\larp.exe", 'never executed')
    [IO.File]::WriteAllText("$game\game_scarlett_master.exe", 'never executed')
    [IO.File]::WriteAllText("$fixture\game-dir.txt", $game, (New-Object Text.UTF8Encoding($false)))
    foreach ($value in @('off', 'on', 'default')) {
        $contents = "window_topmost = $value`nstream_budget = 2000`n"
        [IO.File]::WriteAllText("$fixture\options.ini", $contents)
        $selection = & "$fixture\scripts\runtime\launch.ps1" -ValidateOnly
        if ($selection.StreamBudget -ne '2000') { throw 'Streaming option was lost' }
        if ($env:LARP_WINDOW_TOPMOST) { throw 'Launcher overrides the saved F10 preference' }
        if ([IO.File]::ReadAllText("$fixture\options.ini") -ne $contents) { throw 'Launcher changed user options' }
    }
    [IO.File]::WriteAllText("$fixture\options.ini", "unknown_key = on`n")
    $rejected = $false
    try { & "$fixture\scripts\runtime\launch.ps1" -ValidateOnly | Out-Null }
    catch { $rejected = $_.Exception.Message -like '*not an option*' }
    if (-not $rejected) { throw 'Unknown launch options were silently accepted' }
    Write-Host 'PASS: UTF-8 and bracket paths, packaged F10 option, config preservation and unknown-key rejection.'
} finally {
    Get-ChildItem Env:LARP_* | ForEach-Object { Remove-Item "Env:$($_.Name)" }
    foreach ($key in $saved.Keys) { Set-Item "Env:$key" $saved[$key] }
    if ($work.StartsWith((Join-Path $root 'target\launch-compat-'), [StringComparison]::OrdinalIgnoreCase)) {
        if (Test-Path -LiteralPath $work) { Remove-Item -LiteralPath $work -Recurse -Force }
    }
}
