# install.ps1 - ccxiu Windows installer
#
# Downloads a prebuilt ccxiu.exe from GitHub Releases, verifies it against the
# release's checksums.txt (whose minisign signature it checks first, against an
# embedded key) and places it on your PATH. No build tools required.
#
# Do NOT pipe this script into the interpreter (`irm ... | iex`): that runs
# remote code before you can review it. Download it, review it, then run it.
# The TLS 1.2 line is required on Windows PowerShell 5.1. -ExecutionPolicy
# Bypass applies to that one run only and changes no system setting:
#   [Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12
#   irm https://raw.githubusercontent.com/codedaptive/xiu/main/install.ps1 -OutFile install.ps1
#   # review install.ps1, then:
#   powershell -ExecutionPolicy Bypass -File .\install.ps1
#
# Uninstall (removes the binary and the PATH entry):
#   powershell -ExecutionPolicy Bypass -File .\install.ps1 -Uninstall
#
# Environment variables:
#   CCXIU_VERSION      release tag to install (default: latest stable; a gamma
#                      pre-release such as v0.1.0-gamma1 must be named here or by -Version)
#   CCXIU_INSTALL_DIR  directory for the binary (default: %LOCALAPPDATA%\ccxiu\bin)
#   CCXIU_REPO         GitHub owner/repo (default: codedaptive/xiu)

[CmdletBinding()]
param(
    [switch]$Uninstall,
    [string]$Version = $env:CCXIU_VERSION
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

$Repo = if ($env:CCXIU_REPO) { $env:CCXIU_REPO } else { 'codedaptive/xiu' }
$InstallDir = if ($env:CCXIU_INSTALL_DIR) { $env:CCXIU_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA 'ccxiu\bin' }

function Remove-FromUserPath([string]$Dir) {
    $current = [Environment]::GetEnvironmentVariable('Path', 'User')
    if (-not $current) { return }
    $kept = ($current -split ';') | Where-Object { $_ -and ($_.TrimEnd('\') -ne $Dir.TrimEnd('\')) }
    [Environment]::SetEnvironmentVariable('Path', ($kept -join ';'), 'User')
}

if ($Uninstall) {
    # Remove only what install placed: ccxiu.exe, the folder if that leaves it empty, and the
    # PATH entry only once the folder is gone.
    $exePath = Join-Path $InstallDir 'ccxiu.exe'
    if (Test-Path $exePath) { Remove-Item -Force $exePath }
    if ((Test-Path $InstallDir) -and -not (Get-ChildItem -Force $InstallDir | Select-Object -First 1)) {
        Remove-Item -Force $InstallDir
    }
    if (-not (Test-Path $InstallDir)) {
        Remove-FromUserPath $InstallDir
        Write-Host "ccxiu removed ($exePath, the empty folder and its PATH entry)."
    } else {
        Write-Host "ccxiu.exe removed from $InstallDir; the folder holds other files, so it and its PATH entry were left."
    }
    exit 0
}

# 1. Architecture: the asset is ccxiu-<version>-windows-<x64|arm64>.zip.
$osArch = [System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString()
switch ($osArch) {
    'X64'   { $arch = 'x64' }
    'Arm64' { $arch = 'arm64' }
    default { Write-Error "ccxiu: unsupported architecture '$osArch'."; exit 1 }
}

# 2. Version: the latest release unless one is named.
if (-not $Version) {
    $release = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/latest" -Headers @{ 'User-Agent' = 'ccxiu-installer' }
    $Version = $release.tag_name
}
if (-not $Version) { Write-Error 'ccxiu: could not resolve the latest version; set CCXIU_VERSION (for example v0.1.0-gamma1).'; exit 1 }
if (-not $Version.StartsWith('v')) { $Version = "v$Version" }
if ($Version -notmatch '^v[0-9]+(\.[0-9]+){2}(-[0-9A-Za-z.-]+)?$') { Write-Error "ccxiu: invalid version: $Version"; exit 1 }

# The release public key, embedded so a compromised download host cannot substitute a key: its
# key id and its base64 line. PLACEHOLDER: xiu's release key is not set yet; while these hold the
# placeholder, install refuses to run (the check below).
$MinisignKeyId = 'XIU_MINISIGN_KEY_ID_PLACEHOLDER'
$MinisignPubKeyB64 = 'XIU_MINISIGN_PUBKEY_PLACEHOLDER'
if (($MinisignKeyId + $MinisignPubKeyB64) -like '*PLACEHOLDER*') {
    Write-Error 'ccxiu: this installer carries no release signing key yet, so it cannot verify a download; nothing was installed.'
    exit 1
}

function Test-MinisignSignature([string]$ChecksumsFile, [string]$SigFile, [string]$WorkDir) {
    # Verification uses the minisign binary (.NET has no Ed25519 on Windows PowerShell 5.1). When it
    # is missing, a hash-pinned minisign 0.12 release is downloaded for this run: it only supplies the
    # verifier; the trust anchor is the embedded key above. If no verifier can be had, install aborts.
    if (-not (Get-Command minisign -ErrorAction SilentlyContinue)) {
        Write-Host '  minisign not found; fetching a hash-pinned copy...'
        try {
            $msUrl = 'https://github.com/jedisct1/minisign/releases/download/0.12/minisign-0.12-win64.zip'
            $msSha256 = '37B600344E20C19314B2E82813DB2BFDCC408B77B876F7727889DBD46D539479'
            $msZip = Join-Path $WorkDir 'minisign-win64.zip'
            $msDir = Join-Path $WorkDir 'minisign-bin'
            Invoke-WebRequest -Uri $msUrl -OutFile $msZip -UseBasicParsing
            $got = (Get-FileHash -Path $msZip -Algorithm SHA256).Hash
            if ($got -ne $msSha256) { throw "minisign archive SHA-256 mismatch (expected $msSha256, got $got)" }
            Expand-Archive -Path $msZip -DestinationPath $msDir -Force
            # The archive carries aarch64 and x86_64 builds; take the one for this machine.
            $msArch = if ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64' -or $env:PROCESSOR_ARCHITEW6432 -eq 'ARM64') { 'aarch64' } else { 'x86_64' }
            $msExe = Get-ChildItem -Path $msDir -Recurse -Filter minisign.exe | Where-Object { $_.FullName -like "*$msArch*" } | Select-Object -First 1
            if (-not $msExe) { $msExe = Get-ChildItem -Path $msDir -Recurse -Filter minisign.exe | Select-Object -First 1 }
            if ($msExe) { $env:Path = "$($msExe.DirectoryName);$env:Path" }
        } catch {
            Write-Host "  minisign bootstrap failed: $($_.Exception.Message)"
        }
    }
    if (-not (Get-Command minisign -ErrorAction SilentlyContinue)) {
        Write-Error 'ccxiu: release signature verification needs minisign and it could not be fetched. Install it (winget install minisign, scoop install minisign, or choco install minisign) and run this again.'
        exit 1
    }
    $pubKey = Join-Path $WorkDir 'minisign.pub'
    [IO.File]::WriteAllText($pubKey, "untrusted comment: minisign public key $MinisignKeyId`n$MinisignPubKeyB64`n", [Text.Encoding]::ASCII)
    # Windows PowerShell 5.1 turns a native command's stderr line into a terminating error under
    # 'Stop', even on success; run the call under 'Continue' and judge by the exit code alone.
    $savedPreference = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    $result = & minisign -V -p $pubKey -m $ChecksumsFile -x $SigFile 2>&1
    $verifyExit = $LASTEXITCODE
    $ErrorActionPreference = $savedPreference
    if ($verifyExit -ne 0) {
        Write-Error "ccxiu: signature verification FAILED for checksums.txt; do not proceed. $result"
        exit 1
    }
}

function Assert-SafeZipMembers([string]$ZipPath) {
    # Refuse any member that is absolute (leading '/' or '\'), carries ':' (a drive letter or an NTFS
    # alternate data stream) or climbs out with a '..' segment. install.sh refuses absolute and '..'
    # members before tar; the ':' and leading '\' checks are Windows-only. Such a member would make
    # Expand-Archive write outside the extraction folder. ':' is matched as text
    # because [IO.Path]::IsPathRooted throws on illegal path characters under .NET Framework.
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $zip = [IO.Compression.ZipFile]::OpenRead($ZipPath)
    try {
        foreach ($entry in $zip.Entries) {
            $name = $entry.FullName
            if ($name.StartsWith('/') -or $name.StartsWith('\') -or $name.Contains(':') -or (($name -split '[\\/]') -contains '..')) {
                Write-Error "ccxiu: archive rejected: unsafe member path '$name'."
                exit 1
            }
        }
    }
    finally {
        $zip.Dispose()
    }
}

# 3. Download the archive, checksums.txt and its signature; verify both before extracting.
$asset = "ccxiu-$Version-windows-$arch.zip"
$base = "https://github.com/$Repo/releases/download/$Version"
$tmp = Join-Path ([IO.Path]::GetTempPath()) ("ccxiu-" + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $tmp | Out-Null
try {
    Write-Host "Installing ccxiu $Version (windows-$arch)..."
    Invoke-WebRequest -Uri "$base/$asset" -OutFile (Join-Path $tmp $asset) -UseBasicParsing
    Invoke-WebRequest -Uri "$base/checksums.txt" -OutFile (Join-Path $tmp 'checksums.txt') -UseBasicParsing

    Invoke-WebRequest -Uri "$base/checksums.txt.minisig" -OutFile (Join-Path $tmp 'checksums.txt.minisig') -UseBasicParsing
    Test-MinisignSignature (Join-Path $tmp 'checksums.txt') (Join-Path $tmp 'checksums.txt.minisig') $tmp

    $line = Get-Content (Join-Path $tmp 'checksums.txt') | Where-Object { ($_ -split '\s+')[1] -eq $asset } | Select-Object -First 1
    if (-not $line) { Write-Error "ccxiu: no checksum for $asset in checksums.txt."; exit 1 }
    $expected = ($line -split '\s+')[0].ToLowerInvariant()
    $actual = (Get-FileHash -Algorithm SHA256 (Join-Path $tmp $asset)).Hash.ToLowerInvariant()
    if ($actual -ne $expected) { Write-Error "ccxiu: checksum mismatch for $asset (expected $expected, got $actual)."; exit 1 }

    $extract = Join-Path $tmp 'x'
    Assert-SafeZipMembers (Join-Path $tmp $asset)
    Expand-Archive -Path (Join-Path $tmp $asset) -DestinationPath $extract
    $exe = Join-Path $extract 'ccxiu.exe'
    if (-not (Test-Path $exe)) { Write-Error 'ccxiu: the archive did not contain ccxiu.exe.'; exit 1 }

    $sig = Get-AuthenticodeSignature $exe
    if ($sig.Status -ne 'Valid') { Write-Error "ccxiu: ccxiu.exe is not validly signed (status: $($sig.Status))."; exit 1 }

    # 4. Place the binary and add the folder to the user's PATH.
    New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
    Copy-Item -Force $exe (Join-Path $InstallDir 'ccxiu.exe')
    Write-Host "Installed  $InstallDir\ccxiu.exe"
}
finally {
    Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
}

$userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
if (-not $userPath -or (($userPath -split ';') | ForEach-Object { $_.TrimEnd('\') }) -notcontains $InstallDir.TrimEnd('\')) {
    [Environment]::SetEnvironmentVariable('Path', ($(if ($userPath) { "$userPath;$InstallDir" } else { $InstallDir })), 'User')
    Write-Host "Added $InstallDir to your PATH. Open a new terminal to use it."
}

& (Join-Path $InstallDir 'ccxiu.exe') --version
Write-Host 'Next: run `ccxiu --help` in a repository Code Chi Ting has indexed.'
