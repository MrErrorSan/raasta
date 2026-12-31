# Installs or updates Raasta: downloads the newest setup, checks it and starts it.
#
#   irm https://raw.githubusercontent.com/MrErrorSan/raasta/main/install.ps1 | iex

# In a script block, so nothing leaks into the session that runs this, and a cut-off download runs nothing.
& {
    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue'   # Windows PowerShell downloads far slower with its progress bar
    $repo = 'MrErrorSan/raasta'

    if ([Environment]::OSVersion.Version.Build -lt 17763) { throw 'Raasta needs Windows 10 version 1809 or later.' }
    $release = $null
    try {
        $release = Invoke-RestMethod "https://api.github.com/repos/$repo/releases/latest"
    } catch {
        # 404: every release so far is a pre-release, which "latest" leaves out.
        if ([int]$_.Exception.Response.StatusCode -ne 404) {
            throw "Couldn't ask GitHub for the newest release. Nothing was installed; try again later."
        }
        # Into a variable first: Windows PowerShell sends the whole list down the pipeline as one object.
        $all = Invoke-RestMethod "https://api.github.com/repos/$repo/releases"
        $release = $all | Where-Object { $_.prerelease } | Sort-Object published_at -Descending | Select-Object -First 1
    }
    $version = $release.tag_name -replace '^v', ''
    if (-not $version) { throw "Couldn't find the newest release. See https://github.com/$repo/releases" }

    $name = "Raasta-Setup-$version.exe"
    $folder = Join-Path ([IO.Path]::GetTempPath()) "raasta-$([guid]::NewGuid())"
    New-Item -ItemType Directory $folder | Out-Null
    try {
        Write-Host "Downloading Raasta $version"
        if ($release.prerelease) { Write-Host 'This is a test release: there is no full release yet.' }
        foreach ($file in $name, 'SHA256SUMS.txt') {
            try {
                Invoke-WebRequest -UseBasicParsing "https://github.com/$repo/releases/download/v$version/$file" -OutFile "$folder\$file"
            } catch {
                # Not its own text, which can be GitHub's whole error page.
                throw "Couldn't download $file for version $version. Nothing was installed."
            }
        }

        $line = Get-Content "$folder\SHA256SUMS.txt" | Where-Object { $_ -match "^[0-9a-f]{64} [ *]$([regex]::Escape($name))$" }
        if (-not $line) { throw "The release has no checksum for $name. Nothing was installed." }
        if ((Get-FileHash -Algorithm SHA256 "$folder\$name").Hash -ne $line.Substring(0, 64)) {
            throw "The download doesn't match its checksum. Nothing was installed; try again."
        }

        Write-Host 'Starting the setup. It installs for everyone on this PC, so Windows asks for permission first.'
        try {
            # Not /SILENT: the setup asks about shortcuts, and its last page offers to open Raasta.
            # Not -Wait: that would also wait for the app the setup starts.
            $setup = Start-Process "$folder\$name" -PassThru
        } catch {
            throw "The setup didn't start, so nothing was installed. Run this again and choose Yes when Windows asks."
        }
        $setup.WaitForExit()
        if ($setup.ExitCode) { throw "The setup didn't finish (code $($setup.ExitCode))." }
        Write-Host "Raasta $version is installed."
    } finally {
        Remove-Item -Recurse -Force $folder -ErrorAction Ignore
    }
}
