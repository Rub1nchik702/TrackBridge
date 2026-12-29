# Build, package, and verify TrackBridge (Tauri v2 + Rust) release artifacts.
param([switch]$SkipChecks, [switch]$SkipSmoke)
$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot
Set-Location $root

$extraPaths = @(
    (Join-Path $root '.rust-tools\node\node-v22.24.0-win-x64'),
    (Join-Path $env:USERPROFILE '.cargo\bin'),
    (Join-Path $root '.rust-tools\llvm-mingw-20261117-ucrt-x86_64\bin'),
    'C:\Users\alinc\AppData\Local\Programs\Python\Python312'
)
foreach ($p in $extraPaths) {
    if ((Test-Path $p) -and ($env:Path -notlike "*$p*")) {
        $env:Path = "$p;$env:Path"
    }
}

$npmCmd = if (Get-Command npm.cmd -ErrorAction SilentlyContinue) { 'npm.cmd' } else { 'npm' }
$pkg = Get-Content -LiteralPath (Join-Path $root 'package.json') -Raw -Encoding utf8 | ConvertFrom-Json
$ver = $pkg.version

if (-not $SkipChecks) {
    powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $root 'tools\check.ps1')
    if ($LASTEXITCODE -ne 0) { throw 'tools/check.ps1 failed' }
}

Get-Process -Name TrackBridge -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue

& $npmCmd run tauri -- build
if ($LASTEXITCODE -ne 0) { throw 'tauri build failed' }

$releaseDir = Join-Path $root 'dist-release'
if (Test-Path $releaseDir) { Remove-Item -LiteralPath $releaseDir -Recurse -Force }
New-Item -ItemType Directory -Force -Path $releaseDir | Out-Null

$exeSrc = Join-Path $root 'src-tauri\target\release\TrackBridge.exe'
$dllSrc = Join-Path $root 'src-tauri\WebView2Loader.dll'
$nsisSrc = Join-Path $root "src-tauri\target\release\bundle\nsis\TrackBridge_${ver}_x64-setup.exe"

$setupOut = Join-Path $releaseDir "TrackBridge-${ver}-setup.exe"
$zipOut = Join-Path $releaseDir "TrackBridge-${ver}-win.zip"
$sumsOut = Join-Path $releaseDir 'TrackBridge-SHA256SUMS.txt'
$updOut = Join-Path $releaseDir 'TrackBridge-update.json'

Copy-Item -LiteralPath $nsisSrc -Destination $setupOut -Force

# Build portable ZIP with exact files expected by update.rs FILES
$stageDir = Join-Path $env:TEMP ("TrackBridge-zip-" + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Force -Path $stageDir | Out-Null
try {
    Copy-Item -LiteralPath $exeSrc -Destination (Join-Path $stageDir 'TrackBridge.exe') -Force
    if (Test-Path $dllSrc) {
        Copy-Item -LiteralPath $dllSrc -Destination (Join-Path $stageDir 'WebView2Loader.dll') -Force
    }
    foreach ($doc in @('README.md', 'README.html', 'LICENSE.txt', 'THIRD-PARTY-NOTICES.txt', 'CHANGELOG.md')) {
        Copy-Item -LiteralPath (Join-Path $root $doc) -Destination (Join-Path $stageDir $doc) -Force
    }
    Compress-Archive -Path (Join-Path $stageDir '*') -DestinationPath $zipOut -CompressionLevel Optimal -Force
} finally {
    Remove-Item -LiteralPath $stageDir -Recurse -Force -ErrorAction SilentlyContinue
}

# SHA256SUMS.txt + TrackBridge-update.json
$setupHash = (Get-FileHash -LiteralPath $setupOut -Algorithm SHA256).Hash.ToLowerInvariant()
$zipHash = (Get-FileHash -LiteralPath $zipOut -Algorithm SHA256).Hash.ToLowerInvariant()
$sumsText = @(
    "$setupHash  TrackBridge-${ver}-setup.exe",
    "$zipHash  TrackBridge-${ver}-win.zip"
) -join "`n"
[System.IO.File]::WriteAllText($sumsOut, $sumsText + "`n", (New-Object System.Text.UTF8Encoding $false))

$updObj = [ordered]@{
    version = $ver
    archive = "TrackBridge-${ver}-win.zip"
    sha256  = $zipHash
} | ConvertTo-Json -Compress
[System.IO.File]::WriteAllText($updOut, $updObj + "`n", (New-Object System.Text.UTF8Encoding $false))

# Update root installed TrackBridge.exe + WebView2Loader.dll
Copy-Item -LiteralPath $exeSrc -Destination (Join-Path $root 'TrackBridge.exe') -Force
if (Test-Path $dllSrc) {
    Copy-Item -LiteralPath $dllSrc -Destination (Join-Path $root 'WebView2Loader.dll') -Force
}

if (-not $SkipSmoke) {
    python (Join-Path $root 'tools\smoke.py') --release-dir $releaseDir --expected-version $ver
    if ($LASTEXITCODE -ne 0) { throw 'tools/smoke.py failed' }
}

Write-Host "`nRelease v$ver packaged successfully in $releaseDir" -ForegroundColor Green
Get-ChildItem $releaseDir | Select-Object Name, Length | Format-Table -AutoSize
