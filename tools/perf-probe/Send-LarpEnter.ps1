$ErrorActionPreference = 'Stop'
Add-Type @'
using System;
using System.Runtime.InteropServices;
public class LarpInput {
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern void keybd_event(byte bVk, byte bScan, uint dwFlags, UIntPtr dwExtraInfo);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int n);
}
'@
$p = Get-Process -Name larp -ErrorAction SilentlyContinue | Sort-Object StartTime -Descending | Select-Object -First 1
if (-not $p) { throw 'no larp' }
[void][LarpInput]::ShowWindow($p.MainWindowHandle, 9)
[void][LarpInput]::SetForegroundWindow($p.MainWindowHandle)
Start-Sleep -Milliseconds 350
[LarpInput]::keybd_event(0x0D, 0, 0, [UIntPtr]::Zero)
Start-Sleep -Milliseconds 40
[LarpInput]::keybd_event(0x0D, 0, 2, [UIntPtr]::Zero)
Start-Sleep -Seconds 2
$p.Refresh()
Write-Host $p.MainWindowTitle
