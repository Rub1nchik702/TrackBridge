# Pre-release compiler & static verification gate for TrackBridge (Tauri v2 + Rust).
# Modeled after Merno's tools/check.ps1 discipline:
#   1. UTF-8 BOM on PowerShell scripts (Windows PowerShell 5.1 Cyrillic safety)
#   2. SemVer X.Y.Z consistency across package.json, src-tauri/Cargo.toml, tauri.conf.json, docs
#   3. Frontend strict TypeScript check (tsc --noEmit) + Vite production build
#   4. Rust formatting (cargo fmt --check) + strict compiler lint (cargo clippy --all-targets -D warnings)
#   5. Rust unit & integration tests (cargo test --no-fail-fast, passed > 0 and failed == 0)
param([switch]$NoTests, [switch]$SkipDocsVersion)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

# Ensure portable Node, Cargo, and gnullvm are on PATH if present
$extraPaths = @(
    (Join-Path $root '.rust-tools\node\node-v22.24.0-win-x64'),
    (Join-Path $env:USERPROFILE '.cargo\bin'),
    (Join-Path $root '.rust-tools\llvm-mingw-20261117-ucrt-x86_64\bin')
)
foreach ($p in $extraPaths) {
    if ((Test-Path $p) -and ($env:Path -notlike "*$p*")) {
        $env:Path = "$p;$env:Path"
    }
}

$fail = @()
$npmCmd = if (Get-Command npm.cmd -ErrorAction SilentlyContinue) { 'npm.cmd' } else { 'npm' }

Write-Host '=== [1/5] UTF-8 BOM check for PowerShell scripts ===' -ForegroundColor Cyan
$psScripts = Get-ChildItem -Path $root -File -Filter '*.ps1' -ErrorAction SilentlyContinue
if (Test-Path (Join-Path $root 'tools')) {
    $psScripts = @($psScripts) + @(Get-ChildItem -Path (Join-Path $root 'tools') -File -Filter '*.ps1' -ErrorAction SilentlyContinue)
}
foreach ($f in $psScripts) {
    $bom = [byte[]](Get-Content -LiteralPath $f.FullName -Encoding Byte -TotalCount 3)
    if ($bom.Length -lt 3 -or $bom[0] -ne 0xEF -or $bom[1] -ne 0xBB -or $bom[2] -ne 0xBF) {
        $fail += "missing UTF-8 BOM: $($f.FullName.Substring($root.Length + 1))"
    }
}

Write-Host '=== [2/5] Version consistency check (X.Y.Z) ===' -ForegroundColor Cyan
$cargoText = Get-Content -LiteralPath (Join-Path $root 'src-tauri\Cargo.toml') -Raw -Encoding utf8
$pkg = Get-Content -LiteralPath (Join-Path $root 'package.json') -Raw -Encoding utf8 | ConvertFrom-Json
$tauriConf = Get-Content -LiteralPath (Join-Path $root 'src-tauri\tauri.conf.json') -Raw -Encoding utf8 | ConvertFrom-Json

if ($cargoText -notmatch '(?m)^version = "(\d+\.\d+\.\d+)"\s*$') {
    $fail += 'src-tauri/Cargo.toml version is not X.Y.Z'
    $ver = ''
} else {
    $ver = $Matches[1]
    Write-Host "Target version: $ver"
    if ($pkg.version -ne $ver) { $fail += "package.json version ($($pkg.version)) != Cargo.toml ($ver)" }
    if ($tauriConf.version -ne $ver) { $fail += "tauri.conf.json version ($($tauriConf.version)) != Cargo.toml ($ver)" }

    if (-not $SkipDocsVersion) {
        $readmeEn = Join-Path $root 'README.md'
        $readmeRu = Join-Path $root 'README.ru.md'
        $changelog = Join-Path $root 'CHANGELOG.md'
        if ((Test-Path $readmeEn) -and ((Get-Content -LiteralPath $readmeEn -Raw -Encoding utf8) -notmatch [regex]::Escape($ver))) {
            $fail += "README.md does not mention version $ver"
        }
        if ((Test-Path $readmeRu) -and ((Get-Content -LiteralPath $readmeRu -Raw -Encoding utf8) -notmatch [regex]::Escape($ver))) {
            $fail += "README.ru.md does not mention version $ver"
        }
        if ((Test-Path $changelog) -and ((Get-Content -LiteralPath $changelog -Raw -Encoding utf8) -notmatch "(?m)^## $([regex]::Escape($ver))\b")) {
            $fail += "CHANGELOG.md is missing '## $ver' section"
        }
    }
}

Write-Host '=== [3/5] Frontend strict TypeScript + Vite production build ===' -ForegroundColor Cyan
& $npmCmd run typecheck | Out-Host
if ($LASTEXITCODE -ne 0) { $fail += 'frontend typecheck (tsc --noEmit) failed' }

& $npmCmd run build | Out-Host
if ($LASTEXITCODE -ne 0) { $fail += 'frontend Vite production build failed' }

Write-Host '=== [4/5] Rust formatting (rustfmt) & strict compiler lint (clippy -D warnings) ===' -ForegroundColor Cyan
$manifest = Join-Path $root 'src-tauri\Cargo.toml'
cmd /c "cargo fmt --manifest-path `"$manifest`" -- --check 2>&1" | Out-Host
if ($LASTEXITCODE -ne 0) { $fail += 'cargo fmt --check failed (code not formatted)' }

cmd /c "cargo clippy --manifest-path `"$manifest`" --all-targets -- -D warnings 2>&1" | Out-Host
if ($LASTEXITCODE -ne 0) { $fail += 'cargo clippy --all-targets -- -D warnings failed' }

Write-Host '=== [5/5] Rust unit & integration tests ===' -ForegroundColor Cyan
if (-not $NoTests) {
    $out = cmd /c "cargo test --manifest-path `"$manifest`" --no-fail-fast 2>&1" | ForEach-Object { "$_" }
    $out | Out-Host
    $passed = 0
    $failed = 0
    foreach ($l in $out) {
        if ($l -match '^test result: \w+\. (\d+) passed; (\d+) failed') {
            $passed += [int]$Matches[1]
            $failed += [int]$Matches[2]
        }
    }
    if ($LASTEXITCODE -ne 0 -or $failed -gt 0 -or $passed -le 0) {
        $fail += "cargo test failed: passed=$passed failed=$failed exit=$LASTEXITCODE"
    } else {
        Write-Host "Rust tests passed: $passed" -ForegroundColor Green
    }
}

if ($fail.Count -gt 0) {
    Write-Host "`nTrackBridge compiler check FAILED:" -ForegroundColor Red
    $fail | ForEach-Object { Write-Host " - $_" -ForegroundColor Red }
    exit 1
}

Write-Host "`nTrackBridge compiler check PASSED." -ForegroundColor Green
exit 0
