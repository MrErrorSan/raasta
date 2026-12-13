<#
.SYNOPSIS
  Puts the pinned zapret2 engine files in build\engine\ for the installer (D9, A2).

.DESCRIPTION
  Downloads the archive data\pinned.toml names (or uses -Archive), checks it and every file it takes against the
  pinned SHA-256, and copies each file to build\engine\<dest>. Any mismatch stops the script with nothing written.

.EXAMPLE
  .\scripts\fetch-engine.ps1
  .\scripts\fetch-engine.ps1 -Archive C:\Downloads\zapret2-v1.0.8.zip
#>
param([string]$Archive)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$pinned = Get-Content -Raw (Join-Path $root 'data\pinned.toml')

$url = [regex]::Match($pinned, '(?m)^url\s*=\s*"([^"]+)"').Groups[1].Value
$sha = [regex]::Match($pinned, '(?m)^sha256\s*=\s*"([0-9a-f]{64})"').Groups[1].Value
$files = [regex]::Matches($pinned, '(?ms)^\[\[file\]\]\s*src\s*=\s*"([^"]+)"\s*dest\s*=\s*"([^"]+)"\s*sha256\s*=\s*"([0-9a-f]{64})"') |
  ForEach-Object { [pscustomobject]@{ Src = $_.Groups[1].Value; Dest = $_.Groups[2].Value; Sha = $_.Groups[3].Value } }
if (-not $url -or -not $sha -or -not $files) { throw 'data\pinned.toml: url, sha256 or [[file]] entries not found' }

function Get-Sha([string]$path) { (Get-FileHash -Algorithm SHA256 -LiteralPath $path).Hash.ToLowerInvariant() }

$work = Join-Path ([IO.Path]::GetTempPath()) ("raasta-engine-" + [guid]::NewGuid())
New-Item -ItemType Directory $work | Out-Null
try {
  if (-not $Archive) {
    $Archive = Join-Path $work 'engine.zip'
    Write-Host "Downloading $url"
    & "$env:SystemRoot\System32\curl.exe" -fsSL --retry 3 -o $Archive $url
    if ($LASTEXITCODE -ne 0) { throw "curl failed ($LASTEXITCODE)" }
  }
  if ((Get-Sha $Archive) -ne $sha) { throw "Archive SHA-256 doesn't match data\pinned.toml: $Archive" }

  $unpacked = Join-Path $work 'x'
  New-Item -ItemType Directory $unpacked | Out-Null
  & "$env:SystemRoot\System32\tar.exe" -xf $Archive -C $unpacked @($files.Src)
  if ($LASTEXITCODE -ne 0) { throw "tar failed ($LASTEXITCODE)" }
  foreach ($f in $files) {
    if ((Get-Sha (Join-Path $unpacked $f.Src)) -ne $f.Sha) { throw "SHA-256 doesn't match data\pinned.toml: $($f.Src)" }
  }

  $out = Join-Path $root 'build\engine'
  if (Test-Path $out) { Remove-Item -Recurse -Force $out }
  foreach ($f in $files) {
    $dest = Join-Path $out $f.Dest
    New-Item -ItemType Directory -Force (Split-Path -Parent $dest) | Out-Null
    Copy-Item -LiteralPath (Join-Path $unpacked $f.Src) -Destination $dest
  }
  Write-Host "$($files.Count) engine files checked and placed in $out"
} finally {
  Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
}
