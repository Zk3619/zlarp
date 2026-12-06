# Writes the runtime's game-dir.txt; accepts a path for unattended setup.
param([string]$GameDir)
$ErrorActionPreference = 'Stop'
$root = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..\..'))
if (-not $GameDir) {
    Add-Type -AssemblyName System.Windows.Forms
    $dialog = New-Object System.Windows.Forms.FolderBrowserDialog
    try {
        $dialog.Description = 'Select the folder containing game_scarlett_master.exe'
        $dialog.ShowNewFolderButton = $false
        if ($dialog.ShowDialog() -ne 'OK') { return }
        $GameDir = $dialog.SelectedPath
    } finally { $dialog.Dispose() }
}
$GameDir = $GameDir.Trim().Trim('"')
if (-not (Test-Path -LiteralPath (Join-Path $GameDir 'game_scarlett_master.exe') -PathType Leaf)) {
    throw "No game_scarlett_master.exe in $GameDir"
}
$GameDir = (Resolve-Path -LiteralPath $GameDir).Path
[IO.File]::WriteAllText((Join-Path $root 'game-dir.txt'), $GameDir + "`r`n", [Text.UTF8Encoding]::new($false))
Write-Host "Saved game folder: $GameDir"
Write-Host 'Start series-x.cmd or series-s.cmd.'
