param([switch]$VerifyOnly, [string]$ReleaseDir = "$PSScriptRoot\..\dist-release")
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Security
$root = Split-Path -Parent $PSScriptRoot
$version = (Get-Content "$root\package.json" -Raw -Encoding UTF8 | ConvertFrom-Json).version
$manifest = [IO.File]::ReadAllBytes((Join-Path $ReleaseDir 'TrackBridge-update.json'))
$signaturePath = Join-Path $ReleaseDir 'TrackBridge-update.sig'
$info = [Text.Encoding]::UTF8.GetString($manifest) | ConvertFrom-Json
if ($info.version -cne $version -or $info.archive -cne "TrackBridge-$version-win.zip") { throw 'Unexpected release version or archive' }
$zip = Get-Item -LiteralPath (Join-Path $ReleaseDir $info.archive)
if ($zip.Length -gt 30MB -or (Get-FileHash -LiteralPath $zip.FullName).Hash.ToLowerInvariant() -cne $info.sha256) { throw 'Invalid ZIP size or SHA-256' }
$public = [Security.Cryptography.RSAParameters]::new()
$public.Modulus = [Convert]::FromBase64String([IO.File]::ReadAllText("$root\src-tauri\publisher.modulus"))
$public.Exponent = [byte[]](1,0,1)
$verifier = [Security.Cryptography.RSACng]::new()
$hash = [Security.Cryptography.HashAlgorithmName]::SHA256
$padding = [Security.Cryptography.RSASignaturePadding]::Pkcs1
try {
    $verifier.ImportParameters($public)
    if ($VerifyOnly) {
        $signature = [Convert]::FromBase64String([IO.File]::ReadAllText($signaturePath))
    } else {
        $keyPath = Join-Path $env:LOCALAPPDATA 'TrackBridge-Signing\publisher.dpapi'
        $bytes = [Security.Cryptography.ProtectedData]::Unprotect([IO.File]::ReadAllBytes($keyPath), $null, 'CurrentUser')
        try {
            $key = [Security.Cryptography.CngKey]::Import($bytes, [Security.Cryptography.CngKeyBlobFormat]::Pkcs8PrivateBlob)
            $signer = [Security.Cryptography.RSACng]::new($key)
            $signature = $signer.SignData($manifest, $hash, $padding)
        } finally {
            [Array]::Clear($bytes, 0, $bytes.Length)
            if ($signer) { $signer.Dispose() }
            if ($key) { $key.Dispose() }
        }
    }
    if (!$verifier.VerifyData($manifest, $signature, $hash, $padding)) { throw 'Publisher signature mismatch' }
    if (!$VerifyOnly) { [IO.File]::WriteAllText($signaturePath, [Convert]::ToBase64String($signature)) }
    Write-Host "Verified TrackBridge $version archive and publisher signature."
} finally { $verifier.Dispose() }
