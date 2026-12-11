# 1K ordinary CardTimes sample with RecordPriority left at default (on).
# Person at the machine enters a character scene; this waits for draws then samples ~45s.
$ErrorActionPreference = 'Stop'
$root = 'F:\GTA.6.Recomp-InsaneRamZes\larp'
$settings = Join-Path $root 'data\7952987A\settings.ini'
$probe = Join-Path $PSScriptRoot 'Sample-Resources.ps1'
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$out = Join-Path $root "performance-evidence\1k-cardtimes-prio-on-$stamp"
$status = Join-Path $root 'performance-evidence\1k-cardtimes-status.txt'
New-Item -ItemType Directory -Force -Path $out | Out-Null
Set-Content -LiteralPath $status -Encoding utf8 -Value ''

function Say([string]$Message) {
    $line = '{0} {1}' -f (Get-Date -Format 'HH:mm:ss'), $Message
    Add-Content -LiteralPath $status -Encoding utf8 -Value $line
    Write-Host $line
}

function Stop-Larp {
    $procs = @(Get-Process -Name larp -ErrorAction SilentlyContinue)
    foreach ($p in $procs) { [void]$p.CloseMainWindow() }
    $deadline = (Get-Date).AddSeconds(20)
    while ((Get-Process -Name larp -ErrorAction SilentlyContinue) -and (Get-Date) -lt $deadline) { Start-Sleep -Seconds 1 }
    Get-Process -Name larp -ErrorAction SilentlyContinue | Stop-Process -Force
    Start-Sleep -Seconds 2
}

$text = [IO.File]::ReadAllText($settings)
$text = [regex]::Replace($text, '(?m)^resolution = .*$', 'resolution = 1920x1080')
$text = [regex]::Replace($text, '(?m)^frame_rate = .*$', 'frame_rate = unlimited')
[IO.File]::WriteAllText($settings, $text)
Say 'settings: 1920x1080, frame_rate=unlimited'

Stop-Larp
# Clear any forced priority override; default-on comes from the binary.
Remove-Item Env:LARP_OPT_RECORD_PRIORITY -ErrorAction SilentlyContinue
Start-Process -FilePath (Join-Path $root 'series-x.cmd') -WorkingDirectory $root -ArgumentList '-CardTimes'
$deadline = (Get-Date).AddSeconds(120)
$proc = $null
while ((Get-Date) -lt $deadline) {
    Start-Sleep -Seconds 2
    $proc = Get-Process -Name larp -ErrorAction SilentlyContinue | Sort-Object StartTime -Descending | Select-Object -First 1
    if ($proc) { break }
}
if (-not $proc) { throw 'larp did not start' }
$procId = [int]$proc.Id
Say ("larp pid {0} (CardTimes)" -f $procId)

$readyDeadline = (Get-Date).AddMinutes(8)
$streak = 0
while ((Get-Date) -lt $readyDeadline) {
    Start-Sleep -Seconds 1
    $p = Get-Process -Id $procId -ErrorAction SilentlyContinue
    if (-not $p) { throw 'larp exited before gameplay' }
    $title = $p.MainWindowTitle
    $draws = 0
    if ($title -match '(\d+) draws/frame') { $draws = [int]$Matches[1] }
    Say ("waiting draws={0} title={1}" -f $draws, $title)
    if ($draws -ge 1500) { $streak++ } else { $streak = 0 }
    if ($streak -ge 5) { break }
}
if ($streak -lt 5) { throw 'gameplay draws never stayed high' }

Say 'sampling 45s'
& $probe -ProcessId $procId -OutDir $out -Seconds 45 -Tag '1k-cardtimes'
Copy-Item -LiteralPath (Join-Path $root 'logs\play.log') -Destination (Join-Path $out 'play.log') -Force
Copy-Item -LiteralPath $settings -Destination (Join-Path $out 'settings.ini') -Force
Say ("saved {0}" -f $out)
Say 'done — leave process running; inspect play.log for queue / not_sent'
