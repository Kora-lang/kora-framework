# ==============================================================================
# Kora Programming Language & Framework — Windows PowerShell Automated Installer
# Official Repo: https://github.com/Kora-lang/kora-framework
# Official Site: https://www.kora-lang.org/
#
# Usage:
#   irm https://raw.githubusercontent.com/Kora-lang/kora-framework/main/install.ps1 | iex
# ==============================================================================

$ErrorActionPreference = "Stop"

$KoraRepo = "Kora-lang/kora-framework"
$ReleasesBase = "https://github.com/$KoraRepo/releases/latest/download"
$InstallDir = "$env:USERPROFILE\.kora\bin"
$ExtId = "kora-framework.kora-vscode"

Write-Host "================================================================" -ForegroundColor Cyan
Write-Host "  Kora Language & Framework — Windows Setup & Installer" -ForegroundColor Cyan
Write-Host "================================================================" -ForegroundColor Cyan

# 1. Create Installation Directory
if (!(Test-Path -Path $InstallDir)) {
    New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
}

$KoraExe = Join-Path $InstallDir "kora.exe"

# 2. Detect Architecture (Windows release publishes x86_64 which runs natively on x64 and via emulation on ARM64)
$Arch = "x86_64"
if ($env:PROCESSOR_ARCHITECTURE -eq "ARM64") {
    $Arch = "arm64"
}

Write-Host "`n[1/4] Fetching Kora release for Windows ($Arch)..." -ForegroundColor Blue

$ZipName = "kora-latest-windows-x86_64.zip"
$DownloadUrl = "$ReleasesBase/$ZipName"
$FallbackExeUrl = "$ReleasesBase/kora.exe"
$TempZip = Join-Path $env:TEMP $ZipName

$Downloaded = $false

try {
    Write-Host "  Downloading: $DownloadUrl" -ForegroundColor Gray
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
    Invoke-WebRequest -Uri $DownloadUrl -OutFile $TempZip -UseBasicParsing
    Expand-Archive -Path $TempZip -DestinationPath $InstallDir -Force
    Remove-Item $TempZip -Force -ErrorAction SilentlyContinue
    if (Test-Path -Path $KoraExe) {
        $Downloaded = $true
    }
} catch {
    Write-Host "  Release zip unavailable, attempting direct kora.exe download..." -ForegroundColor Yellow
    try {
        Invoke-WebRequest -Uri $FallbackExeUrl -OutFile $KoraExe -UseBasicParsing
        if (Test-Path -Path $KoraExe) {
            $Downloaded = $true
        }
    } catch {
        Write-Host "  Direct release asset download failed." -ForegroundColor Yellow
    }
}

# Ensure cargo is accessible if installed via rustup
if (!(Get-Command cargo -ErrorAction SilentlyContinue)) {
    if (Test-Path "$env:USERPROFILE\.cargo\bin\cargo.exe") {
        $env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
    }
}

# If precompiled binary is not available, build from local checkout or git clone via Cargo
if (!$Downloaded -or !(Test-Path -Path $KoraExe)) {
    $BuildDir = $null
    if ($PSScriptRoot) {
        $LocalCargoToml = Join-Path $PSScriptRoot "Cargo.toml"
        $LocalCliToml = Join-Path $PSScriptRoot "crates\kora-cli\Cargo.toml"
        if ((Test-Path $LocalCargoToml) -and (Test-Path $LocalCliToml)) {
            $BuildDir = $PSScriptRoot
        }
    }

    if (!(Get-Command cargo -ErrorAction SilentlyContinue)) {
        Write-Host "  Cargo is not installed. Attempting to install Rust via winget / rustup..." -ForegroundColor Yellow
        try {
            if (Get-Command winget -ErrorAction SilentlyContinue) {
                Write-Host "  Installing Rustup via winget..." -ForegroundColor Cyan
                winget install --id Rustlang.Rustup --silent --accept-source-agreements --accept-package-agreements
            } else {
                $RustupInit = Join-Path $env:TEMP "rustup-init.exe"
                Invoke-WebRequest -Uri "https://win.rustup.rs/x86_64" -OutFile $RustupInit -UseBasicParsing
                Start-Process -FilePath $RustupInit -ArgumentList "-y" -Wait -NoNewWindow
                Remove-Item $RustupInit -Force -ErrorAction SilentlyContinue
            }
            if (Test-Path "$env:USERPROFILE\.cargo\bin\cargo.exe") {
                $env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
            }
        } catch {
            Write-Host "  Automatic Rust installation failed." -ForegroundColor Yellow
        }
    }

    if (Get-Command cargo -ErrorAction SilentlyContinue) {
        Write-Host "  Building Kora from source via Cargo..." -ForegroundColor Yellow
        if ($BuildDir) {
            Push-Location $BuildDir
            cargo build --release -p kora-cli
            Copy-Item "target\release\kora.exe" $KoraExe -Force
            Pop-Location
        } else {
            $TempSrc = Join-Path $env:TEMP "kora-src"
            if (Test-Path $TempSrc) { Remove-Item $TempSrc -Recurse -Force }
            git clone --depth 1 "https://github.com/$KoraRepo.git" $TempSrc
            Push-Location $TempSrc
            cargo build --release -p kora-cli
            Copy-Item "target\release\kora.exe" $KoraExe -Force
            Pop-Location
            Remove-Item $TempSrc -Recurse -Force -ErrorAction SilentlyContinue
        }
    } else {
        Write-Error "Failed to install Kora. Please install Rust (https://rustup.rs) or download a release from https://github.com/$KoraRepo/releases"
        exit 1
    }
}

Write-Host "OK: Kora executable installed at: $KoraExe" -ForegroundColor Green

# 3. Configure PATH in User Environment
Write-Host "`n[2/4] Configuring User Environment PATH..." -ForegroundColor Blue
$UserPath = [Environment]::GetEnvironmentVariable("Path", [EnvironmentVariableTarget]::User)
if (-not $UserPath) { $UserPath = "" }
if ($UserPath -notlike "*$InstallDir*") {
    $NewPath = if ($UserPath) { "$InstallDir;$UserPath" } else { $InstallDir }
    [Environment]::SetEnvironmentVariable("Path", $NewPath, [EnvironmentVariableTarget]::User)
    $env:Path = "$InstallDir;$env:Path"
    Write-Host "OK: Added $InstallDir to User PATH." -ForegroundColor Green
} else {
    Write-Host "OK: $InstallDir is already in User PATH." -ForegroundColor Green
}

# 4. Register File Association for .kora and .kr in Windows Registry (best-effort)
Write-Host "`n[3/4] Registering .kora and .kr file associations..." -ForegroundColor Blue
try {
    cmd.exe /c "assoc .kora=KoraSourceFile >nul 2>&1"
    cmd.exe /c "assoc .kr=KoraSourceFile >nul 2>&1"
    cmd.exe /c "ftype KoraSourceFile=`"$KoraExe`" `"%1`" %* >nul 2>&1"
    Write-Host "OK: Registered .kora & .kr file extensions." -ForegroundColor Green
} catch {
    Write-Host "Info: Skipping system file association (non-elevated terminal)." -ForegroundColor Gray
}

# 5. Install & Synchronize VS Code, Cursor, Windsurf & Antigravity Extension
# Note: Material Icon Theme compatibility is handled cleanly inside `kora-icon-sync.js`
# via VS Code User Settings — never mutating third-party extension directories.
Write-Host "`n[4/4] Installing Kora IDE Extension ($ExtId)..." -ForegroundColor Blue

$EditorClis = @("code", "code-insiders", "cursor", "codium", "windsurf", "antigravity")
$VsixPath = Join-Path $env:TEMP "kora-vscode-latest.vsix"

# Locate local VSIX if running from repo, otherwise download official release VSIX
$LocalVsix = $null
if ($PSScriptRoot) {
    $LocalVsixCandidates = Get-ChildItem -Path (Join-Path $PSScriptRoot "integrations\vscode") -Filter "kora-vscode-*.vsix" -ErrorAction SilentlyContinue | Sort-Object LastWriteTime -Descending
    if ($LocalVsixCandidates -and $LocalVsixCandidates.Count -gt 0) {
        $LocalVsix = $LocalVsixCandidates[0].FullName
    }
}

if ($LocalVsix -and (Test-Path $LocalVsix)) {
    $VsixPath = $LocalVsix
} else {
    try {
        $VsixUrl = "$ReleasesBase/kora-vscode-latest.vsix"
        Invoke-WebRequest -Uri $VsixUrl -OutFile $VsixPath -UseBasicParsing -ErrorAction SilentlyContinue
    } catch {}
}

# 5.1 Install via editor CLI commands
foreach ($cli in $EditorClis) {
    $cmd = Get-Command $cli -ErrorAction SilentlyContinue
    if ($cmd) {
        try {
            Write-Host "  Found $cli CLI. Installing Kora extension..." -ForegroundColor Cyan
            if (Test-Path $VsixPath) {
                & $cli --install-extension "$VsixPath" --force | Out-Null
                Write-Host "OK: Extension installed in $cli via VSIX." -ForegroundColor Green
            } else {
                & $cli --install-extension "$ExtId" --force 2>$null | Out-Null
                Write-Host "OK: Extension installed in $cli via Marketplace." -ForegroundColor Green
            }
        } catch {
            Write-Host "Info: CLI install for $cli skipped; using VSIX directory sync fallback." -ForegroundColor Gray
        }
    }
}

# 5.2 Extract VSIX cleanly into existing IDE extension directories
if (Test-Path $VsixPath) {
    $TempVsixZip = Join-Path $env:TEMP "kora-vscode-latest-extract.zip"
    $TempVsixDir = Join-Path $env:TEMP "kora-vscode-latest-unpacked"
    try {
        Copy-Item $VsixPath $TempVsixZip -Force
        if (Test-Path $TempVsixDir) { Remove-Item $TempVsixDir -Recurse -Force }
        Expand-Archive -Path $TempVsixZip -DestinationPath $TempVsixDir -Force
        $UnpackedExt = Join-Path $TempVsixDir "extension"
        if (Test-Path $UnpackedExt) {
            $PkgJson = Get-Content (Join-Path $UnpackedExt "package.json") -Raw | ConvertFrom-Json
            $ExtVersion = if ($PkgJson.version) { $PkgJson.version } else { "0.13.0" }
            $ExtRoots = @(
                "$env:USERPROFILE\.vscode\extensions",
                "$env:USERPROFILE\.vscode-insiders\extensions",
                "$env:USERPROFILE\.cursor\extensions",
                "$env:USERPROFILE\.windsurf\extensions",
                "$env:USERPROFILE\.antigravity\extensions",
                "$env:USERPROFILE\.antigravity-ide\extensions"
            )
            foreach ($Root in $ExtRoots) {
                if (Test-Path $Root) {
                    Get-ChildItem -Path $Root -Directory -Filter "kora-lang.kora-vscode*" -ErrorAction SilentlyContinue | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
                    $Dest = Join-Path $Root "$ExtId-$ExtVersion"
                    if (Test-Path $Dest) { Remove-Item $Dest -Recurse -Force -ErrorAction SilentlyContinue }
                    Copy-Item -Path $UnpackedExt -Destination $Dest -Recurse -Force
                }
            }
            Write-Host "OK: Extension synchronized across detected IDE profiles." -ForegroundColor Green
        }
    } catch {
        Write-Host "Info: Skipped direct VSIX directory extraction." -ForegroundColor Gray
    } finally {
        Remove-Item $TempVsixZip -Force -ErrorAction SilentlyContinue
        Remove-Item $TempVsixDir -Recurse -Force -ErrorAction SilentlyContinue
    }
}

Write-Host "`n================================================================" -ForegroundColor Cyan
Write-Host "  Kora Environment Successfully Installed on Windows" -ForegroundColor Green
Write-Host "================================================================" -ForegroundColor Cyan
Write-Host "Open a new terminal and run:" -ForegroundColor Yellow
Write-Host "  kora --version" -ForegroundColor Cyan
Write-Host "  kora doctor" -ForegroundColor Cyan
Write-Host "`nOfficial Portal: https://www.kora-lang.org/" -ForegroundColor Gray
