# Build the ordinary release and return the actual Cargo executable path.
[CmdletBinding()]
param()
$ErrorActionPreference = 'Stop'
$root = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..\..'))
Push-Location -LiteralPath $root
try {
    $metadataText = & cargo metadata --no-deps --format-version 1 --offline
    if ($LASTEXITCODE -ne 0) { throw 'cargo metadata failed.' }
    $metadata = $metadataText | ConvertFrom-Json
    Write-Host "Cargo target: $($metadata.target_directory)"
    $executable = $null
    & cargo build --release --locked -p larp --message-format=json-render-diagnostics | ForEach-Object {
        $message = $_ | ConvertFrom-Json
        if ($message.reason -eq 'compiler-artifact' -and $message.target.name -eq 'larp' -and $message.executable) {
            $executable = $message.executable
        }
        if ($message.reason -eq 'compiler-message' -and $message.message.rendered) {
            Write-Host $message.message.rendered
        }
    }
    if ($LASTEXITCODE -ne 0) {
        throw "Release build failed. If disk space is exhausted, run cargo clean --target-dir `"$($metadata.target_directory)`" from $root, then retry here. Do not relocate the build cache."
    }
    if (-not $executable -or -not (Test-Path -LiteralPath $executable -PathType Leaf)) {
        throw 'Cargo did not report the release executable.'
    }
    [pscustomobject]@{
        Executable = $executable
        ShaderDirectory = Join-Path $root 'target\shader-replace'
        TargetDirectory = $metadata.target_directory
    }
} finally { Pop-Location }
