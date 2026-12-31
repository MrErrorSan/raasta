# Publishes an update that installed copies of Raasta will accept. GitHub has built the setup into a draft release.
#   scripts\release.ps1 try 0.0.3        installs the draft's setup the way the updater does; then test Raasta. Needs an
#                                        administrator PowerShell: Raasta is installed for the whole PC
#   scripts\release.ps1 publish 0.0.3    signs that same file (asks for the key's password) and publishes
# Needs gh, signed in, and minisign (winget install jedisct1.minisign). See docs/superpowers/specs/2026-12-30-auto-update.md
param(
    [Parameter(Mandatory)][ValidateSet('try', 'publish')][string]$Step,
    [Parameter(Mandatory)][ValidatePattern('^\d+\.\d+\.\d+$')][string]$Version,
    # The secret key. Never in this folder.
    [string]$Key = "$env:USERPROFILE\.minisign\minisign2.key"
)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$repo = 'MrErrorSan/raasta'
$tag = "v$Version"
$name = "Raasta-Setup-$Version.exe"
$work = "$root\build\release-$Version"
$setup = "$work\$name"
$tested = "$work\tested.txt"
$keys = @(Get-Content "$root\crates\raasta-app\update-keys.txt" | ForEach-Object Trim | Where-Object { $_ -and -not $_.StartsWith('#') })
if (-not $keys) { throw 'No keys in crates\raasta-app\update-keys.txt: apps would accept nothing.' }

if ($Step -eq 'try') {
    $me = [Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()
    if (-not $me.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) { throw 'Raasta is installed for the whole PC: run this step in PowerShell opened with "Run as administrator".' }
}

$release = gh release view $tag --repo $repo --json isDraft | ConvertFrom-Json
if ($LASTEXITCODE) { throw "No release $tag. Push the tag first." }
if (-not $release.isDraft) { throw "$tag is already published. Use a new version number." }
New-Item -ItemType Directory -Force $work | Out-Null
gh release download $tag --repo $repo --pattern $name --dir $work --clobber
if ($LASTEXITCODE) { throw "Couldn't download $name" }
$hash = (Get-FileHash $setup -Algorithm SHA256).Hash.ToLower()

if ($Step -eq 'try') {
    Remove-Item $tested -ErrorAction Ignore
    # Not -Wait: that would also wait for Raasta, which the setup starts.
    $run = Start-Process $setup '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- /UPDATE=1' -PassThru
    $null = $run.Handle
    $run.WaitForExit()
    if ($run.ExitCode) { throw "The setup failed with $($run.ExitCode)" }
    $exe = "$env:ProgramFiles\Raasta\raasta.exe"
    $installed = (Get-Item $exe).VersionInfo.ProductVersion
    if ($installed -notlike "$Version*") { throw "Raasta is $installed after the setup: $Version didn't start and the old version was put back." }
    # A test build has other keys and another address in it, and could never update again.
    $text = [Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes($exe))
    foreach ($k in $keys) { if (-not $text.Contains($k)) { throw 'This build does not have the keys from update-keys.txt.' } }
    if ($text.Contains('http://127.0.0.1')) { throw 'This is a test build.' }
    Set-Content $tested $hash -Encoding ascii
    "Raasta $Version is installed. Test it, then: scripts\release.ps1 publish $Version"
    return
}

if (-not (Test-Path $tested) -or (Get-Content $tested) -ne $hash) {
    throw "This is not the file that was tested. Run: scripts\release.ps1 try $Version"
}
$signed = "$work\signed.json"
$file = [ordered]@{ platform = 'windows-x64'; min_os = 17763; name = $name; size = (Get-Item $setup).Length; sha256 = $hash }
$text = [ordered]@{ format = 1; app = 'Raasta'; version = $Version; files = @($file) } | ConvertTo-Json -Compress -Depth 4
[IO.File]::WriteAllText($signed, $text)   # UTF-8 without a BOM
Remove-Item "$signed.minisig" -ErrorAction Ignore
minisign -S -s $Key -x "$signed.minisig" -m $signed
if ($LASTEXITCODE) { throw 'Not signed' }
$trusted = $keys | Where-Object { minisign -V -q -P $_ -x "$signed.minisig" -m $signed; $LASTEXITCODE -eq 0 }
if (-not $trusted) { throw 'Signed with a key that apps do not trust: it is not in update-keys.txt.' }
$update = "$work\update.json"
$json = [ordered]@{ signed = $text; signature = [IO.File]::ReadAllText("$signed.minisig") } | ConvertTo-Json -Compress
[IO.File]::WriteAllText($update, $json)

gh release upload $tag $update --repo $repo --clobber
if ($LASTEXITCODE) { throw 'Not uploaded, so not published' }
gh release edit $tag --repo $repo --draft=false --prerelease=false --latest
if ($LASTEXITCODE) { throw 'Not published' }

# What apps will read. GitHub needs a moment.
foreach ($try in 1..12) {
    $live = curl.exe -q -sfL --proto '=https' "https://github.com/$repo/releases/latest/download/update.json"
    if ($live -ceq $json) { return "Raasta $Version is published, and apps will find it." }
    Start-Sleep 5
}
throw "Published, but apps don't get the new update.json yet. Look at https://github.com/$repo/releases/latest"
