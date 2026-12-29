# Packages Fovea's release executable into a clean standalone Windows portable ZIP.
param(
    [string]$Version = "1.0.0"
)

$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot
$TargetExe = Join-Path $Root "target\release\fovea.exe"
$DistDir = Join-Path $Root "dist"
$StageName = "fovea-v$Version-windows-x86_64"
$StageDir = Join-Path $DistDir $StageName
$ZipPath = Join-Path $DistDir "$StageName.zip"

if (-not (Test-Path $TargetExe)) {
    throw "Release binary not found at $TargetExe. Run 'cargo build --release' first."
}

if (Test-Path $StageDir) { Remove-Item -Recurse -Force $StageDir }
if (Test-Path $ZipPath) { Remove-Item -Force $ZipPath }
New-Item -ItemType Directory -Force -Path $StageDir | Out-Null

Copy-Item $TargetExe (Join-Path $StageDir "fovea.exe")
Copy-Item (Join-Path $Root "README.md") (Join-Path $StageDir "README.md")
Copy-Item (Join-Path $Root "LICENSE") (Join-Path $StageDir "LICENSE")
Copy-Item (Join-Path $Root "CHANGELOG.md") (Join-Path $StageDir "CHANGELOG.md")
New-Item -ItemType Directory -Force -Path (Join-Path $StageDir "assets") | Out-Null
Copy-Item (Join-Path $Root "assets\fovea.ico") (Join-Path $StageDir "assets\fovea.ico")

Compress-Archive -Path "$StageDir\*" -DestinationPath $ZipPath -CompressionLevel Optimal
$SizeMB = [math]::Round((Get-Item $ZipPath).Length / 1MB, 2)
Write-Host "Created portable package: $ZipPath ($SizeMB MB)"
