# Selected active-thread stack probe (historical hotspot style).
# Picks the hottest threads by CPU delta, briefly suspends one at a time,
# captures CONTEXT (RIP/RSP/RBP) and a short RBP walk resolved to module+rva.
# Hit counts are NOT CPU percentages. Exclude this interval from FPS comparisons.
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)][int]$ProcessId,
    [Parameter(Mandatory = $true)][string]$OutPath,
    [ValidateRange(1, 500)][int]$Rounds = 32,
    [ValidateRange(1, 32)][int]$TopThreads = 3,
    [ValidateRange(0, 5000)][int]$SettleMs = 50,
    [ValidateRange(1, 64)][int]$MaxFrames = 16,
    [string]$Tag = 'stacks'
)

$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;

public static class PerfProbeNative {
    public const uint THREAD_SUSPEND_RESUME = 0x0002;
    public const uint THREAD_GET_CONTEXT = 0x0008;
    public const uint THREAD_QUERY_INFORMATION = 0x0040;
    public const uint CONTEXT_AMD64 = 0x00100000;
    public const uint CONTEXT_CONTROL = CONTEXT_AMD64 | 0x00000001;
    public const uint CONTEXT_INTEGER = CONTEXT_AMD64 | 0x00000002;
    public const uint PROCESS_VM_READ = 0x0010;
    public const uint PROCESS_QUERY_INFORMATION = 0x0400;
    // winnt.h AMD64 CONTEXT
    public const int CONTEXT_SIZE = 1232;
    public const int OFF_FLAGS = 0x30;
    public const int OFF_RSP = 0xA0;
    public const int OFF_RBP = 0xA8;
    public const int OFF_RIP = 0xF8;

    [DllImport("kernel32.dll", SetLastError = true)]
    public static extern IntPtr OpenThread(uint access, bool inherit, uint tid);

    [DllImport("kernel32.dll", SetLastError = true)]
    public static extern IntPtr OpenProcess(uint access, bool inherit, uint pid);

    [DllImport("kernel32.dll", SetLastError = true)]
    public static extern uint SuspendThread(IntPtr thread);

    [DllImport("kernel32.dll", SetLastError = true)]
    public static extern uint ResumeThread(IntPtr thread);

    [DllImport("kernel32.dll", SetLastError = true)]
    public static extern bool GetThreadContext(IntPtr thread, IntPtr context);

    [DllImport("kernel32.dll", SetLastError = true)]
    public static extern bool ReadProcessMemory(IntPtr process, IntPtr address, byte[] buffer, UIntPtr size, out UIntPtr read);

    [DllImport("kernel32.dll", SetLastError = true)]
    public static extern bool CloseHandle(IntPtr handle);

    [DllImport("kernel32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
    public static extern int GetThreadDescription(IntPtr thread, out IntPtr name);

    [DllImport("kernel32.dll", SetLastError = true)]
    public static extern IntPtr LocalFree(IntPtr mem);

    public struct CtxBuf {
        public IntPtr Raw;
        public IntPtr Aligned;
    }

    public static CtxBuf AllocContext(uint flags) {
        IntPtr raw = Marshal.AllocHGlobal(CONTEXT_SIZE + 16);
        long aligned = (raw.ToInt64() + 15) & ~15L;
        IntPtr ctx = new IntPtr(aligned);
        for (int i = 0; i < CONTEXT_SIZE; i++) Marshal.WriteByte(ctx, i, 0);
        Marshal.WriteInt32(ctx, OFF_FLAGS, unchecked((int)flags));
        return new CtxBuf { Raw = raw, Aligned = ctx };
    }

    public static void FreeContext(CtxBuf buf) {
        if (buf.Raw != IntPtr.Zero) Marshal.FreeHGlobal(buf.Raw);
    }

    public static ulong ReadU64(IntPtr ctx, int offset) {
        return unchecked((ulong)Marshal.ReadInt64(ctx, offset));
    }
}
'@

function Resolve-ModuleRva {
    param(
        [System.Diagnostics.Process]$Process,
        [UInt64]$Address
    )
    foreach ($mod in $Process.Modules) {
        try {
            $base = [UInt64]$mod.BaseAddress.ToInt64()
            $size = [UInt64]$mod.ModuleMemorySize
            if ($Address -ge $base -and $Address -lt ($base + $size)) {
                $rva = $Address - $base
                return ("{0}+0x{1:x}" -f $mod.ModuleName, $rva)
            }
        } catch {
            continue
        }
    }
    return ("0x{0:x}" -f $Address)
}

function Get-ThreadLabel {
    param([IntPtr]$Handle)
    $namePtr = [IntPtr]::Zero
    try {
        $hr = [PerfProbeNative]::GetThreadDescription($Handle, [ref]$namePtr)
        if ($hr -lt 0 -or $namePtr -eq [IntPtr]::Zero) { return '' }
        $name = [Runtime.InteropServices.Marshal]::PtrToStringUni($namePtr)
        if ([string]::IsNullOrWhiteSpace($name)) { return '' }
        return $name.Trim()
    } catch {
        return ''
    } finally {
        if ($namePtr -ne [IntPtr]::Zero) {
            [void][PerfProbeNative]::LocalFree($namePtr)
        }
    }
}

function Walk-Frames {
    param(
        [IntPtr]$ProcessHandle,
        [System.Diagnostics.Process]$Process,
        [UInt64]$Rip,
        [UInt64]$Rbp,
        [int]$MaxFrames
    )
    $frames = New-Object System.Collections.Generic.List[string]
    $frames.Add((Resolve-ModuleRva -Process $Process -Address $Rip)) | Out-Null
    $fp = $Rbp
    $guard = 0
    $buf = New-Object byte[] 16
    while ($frames.Count -lt $MaxFrames -and $fp -ne 0 -and $guard -lt 64) {
        $guard++
        if (($fp -band 7) -ne 0) { break }
        $read = [UIntPtr]::Zero
        $ok = [PerfProbeNative]::ReadProcessMemory(
            $ProcessHandle,
            [IntPtr]$fp,
            $buf,
            [UIntPtr]16,
            [ref]$read
        )
        if (-not $ok -or $read.ToUInt64() -lt 16) { break }
        $nextFp = [BitConverter]::ToUInt64($buf, 0)
        $ret = [BitConverter]::ToUInt64($buf, 8)
        if ($ret -eq 0) { break }
        $frames.Add((Resolve-ModuleRva -Process $Process -Address $ret)) | Out-Null
        if ($nextFp -le $fp) { break }
        $fp = $nextFp
    }
    return $frames
}

$proc = Get-Process -Id $ProcessId -ErrorAction Stop
$outDir = Split-Path -Parent $OutPath
if ($outDir) {
    New-Item -ItemType Directory -Force -Path $outDir | Out-Null
}

$processHandle = [PerfProbeNative]::OpenProcess(
    [PerfProbeNative]::PROCESS_VM_READ -bor [PerfProbeNative]::PROCESS_QUERY_INFORMATION,
    $false,
    [uint32]$ProcessId
)
if ($processHandle -eq [IntPtr]::Zero) {
    throw "OpenProcess failed for pid $ProcessId (need sufficient rights)."
}

$started = Get-Date
$lines = New-Object System.Collections.Generic.List[string]
$lines.Add("larp-perf-probe stacks tag=$Tag pid=$ProcessId process=$($proc.ProcessName)") | Out-Null
$lines.Add("note=selected active threads; hit counts are not CPU%; exclude from FPS comparisons") | Out-Null
$lines.Add("rounds=$Rounds top=$TopThreads settle_ms=$SettleMs max_frames=$MaxFrames") | Out-Null

$ok = 0
$fail = 0
$suspendMs = 0.0
$prevCpu = @{}
$flags = [PerfProbeNative]::CONTEXT_CONTROL -bor [PerfProbeNative]::CONTEXT_INTEGER

try {
    for ($round = 1; $round -le $Rounds; $round++) {
        Start-Sleep -Milliseconds $SettleMs
        try { $proc.Refresh() } catch { break }
        $deltas = @()
        foreach ($t in $proc.Threads) {
            try {
                $tid = [int]$t.Id
                $cpu = $t.TotalProcessorTime.TotalMilliseconds
                $prev = 0.0
                if ($prevCpu.ContainsKey($tid)) { $prev = [double]$prevCpu[$tid] }
                $delta = [Math]::Max($cpu - $prev, 0)
                $prevCpu[$tid] = $cpu
                $deltas += [pscustomobject]@{ Tid = $tid; Delta = $delta; Priority = $t.CurrentPriority }
            } catch {
                continue
            }
        }
        $hot = @($deltas | Sort-Object -Property Delta -Descending | Select-Object -First $TopThreads)
        $lines.Add("") | Out-Null
        $lines.Add("# round $round utc=$([DateTime]::UtcNow.ToString('yyyy-MM-ddTHH:mm:ss.fffZ'))") | Out-Null
        foreach ($item in $hot) {
            $tid = [uint32]$item.Tid
            $access = [PerfProbeNative]::THREAD_SUSPEND_RESUME -bor
                [PerfProbeNative]::THREAD_GET_CONTEXT -bor
                [PerfProbeNative]::THREAD_QUERY_INFORMATION
            $thread = [PerfProbeNative]::OpenThread($access, $false, $tid)
            if ($thread -eq [IntPtr]::Zero) {
                $fail++
                $lines.Add("  thread $tid open_failed") | Out-Null
                continue
            }
            $suspended = $false
            $ctxBuf = New-Object PerfProbeNative+CtxBuf
            $haveCtx = $false
            $t0 = Get-Date
            try {
                $suspendResult = [PerfProbeNative]::SuspendThread($thread)
                if ($suspendResult -eq [uint32]::MaxValue) {
                    $fail++
                    $lines.Add("  thread $tid suspend_failed") | Out-Null
                    continue
                }
                $suspended = $true
                $ctxBuf = [PerfProbeNative]::AllocContext($flags)
                $haveCtx = $true
                if (-not [PerfProbeNative]::GetThreadContext($thread, $ctxBuf.Aligned)) {
                    $fail++
                    $lines.Add("  thread $tid context_failed err=$([Runtime.InteropServices.Marshal]::GetLastWin32Error())") | Out-Null
                    continue
                }
                $rip = [PerfProbeNative]::ReadU64($ctxBuf.Aligned, [PerfProbeNative]::OFF_RIP)
                $rbp = [PerfProbeNative]::ReadU64($ctxBuf.Aligned, [PerfProbeNative]::OFF_RBP)
                $label = Get-ThreadLabel -Handle $thread
                $frames = Walk-Frames -ProcessHandle $processHandle -Process $proc -Rip $rip -Rbp $rbp -MaxFrames $MaxFrames
                $ok++
                $namePart = if ($label) { " `"$label`"" } else { '' }
                $lines.Add(("  thread {0}{1} tid={0} delta_ms={2:n3} priority={3} rip={4}" -f `
                    $tid, $namePart, $item.Delta, $item.Priority, (Resolve-ModuleRva -Process $proc -Address $rip))) | Out-Null
                for ($i = 0; $i -lt $frames.Count; $i++) {
                    $lines.Add(("    #{0,-2} {1}" -f $i, $frames[$i])) | Out-Null
                }
            } finally {
                if ($haveCtx) {
                    [PerfProbeNative]::FreeContext($ctxBuf)
                }
                if ($suspended) {
                    [void][PerfProbeNative]::ResumeThread($thread)
                }
                $suspendMs += ((Get-Date) - $t0).TotalMilliseconds
                [void][PerfProbeNative]::CloseHandle($thread)
            }
        }
    }
}
finally {
    [void][PerfProbeNative]::CloseHandle($processHandle)
}

$elapsed = ((Get-Date) - $started).TotalSeconds
$lines.Add("") | Out-Null
$lines.Add("summary ok=$ok fail=$fail contexts=$ok suspend_ms_total=$([Math]::Round($suspendMs, 3)) elapsed_s=$([Math]::Round($elapsed, 3))") | Out-Null
$lines.Add("note=RBP walks are best-effort; optimized frames may omit frames or show stubs") | Out-Null

Set-Content -LiteralPath $OutPath -Value $lines -Encoding utf8
Write-Output $OutPath
Write-Output "ok=$ok fail=$fail suspend_ms_total=$([Math]::Round($suspendMs, 3))"
