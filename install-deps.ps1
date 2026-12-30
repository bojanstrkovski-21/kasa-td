# Installs the tools this repo needs to build on Windows.
# Rust is the GNU host toolchain named in rust-toolchain.toml.
# Bundled SQLite needs a real MinGW gcc plus as, dlltool, ar, and windres.
# Rustup's own gcc and dlltool only link; they cannot compile C.
param(
    [switch]$CheckOnly
)

$ErrorActionPreference = "Stop"
$PSNativeCommandUseErrorActionPreference = $false

$Toolchain = "stable-x86_64-pc-windows-gnu"
$MingwBin = "C:\msys64\mingw64\bin"
$MsysBash = "C:\msys64\usr\bin\bash.exe"

function Write-Status {
    param([string]$Name, [string]$State, [string]$Detail)
    "{0,-12} {1,-18} {2}" -f $Name, $State, $Detail
}

function Refresh-SessionPath {
    $machine = [Environment]::GetEnvironmentVariable("Path", "Machine")
    $user = [Environment]::GetEnvironmentVariable("Path", "User")
    $env:Path = "$machine;$user"
}

function Add-UserPathEntry {
    param([string]$Entry)
    $user = [Environment]::GetEnvironmentVariable("Path", "User")
    $parts = @()
    if ($user) {
        $parts = @($user -split ";" | Where-Object { $_ -and ($_.TrimEnd("\") -ine $Entry.TrimEnd("\")) })
    }
    $updated = (@($Entry) + $parts) -join ";"
    [Environment]::SetEnvironmentVariable("Path", $updated, "User")
    Refresh-SessionPath
}

function Find-Rustup {
    $cmd = Get-Command rustup -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    $candidate = Join-Path $env:USERPROFILE ".cargo\bin\rustup.exe"
    if (Test-Path -LiteralPath $candidate) { return $candidate }
    return $null
}

function Test-GnuToolchain {
    $rustup = Find-Rustup
    if (-not $rustup) { return $false }
    $list = @(& $rustup toolchain list)
    if ($LASTEXITCODE -ne 0) { return $false }
    return [bool]($list | Where-Object { $_ -like "$Toolchain*" })
}

function Test-RealMingw {
    param([string]$Bin)
    if (-not $Bin) { return $false }
    if ($Bin -match "\\\.rustup\\toolchains\\") { return $false }
    $gcc = Join-Path $Bin "gcc.exe"
    if (-not (Test-Path -LiteralPath $gcc)) { return $false }
    $cc1 = (& $gcc -print-prog-name=cc1 2>$null | Select-Object -First 1)
    if (-not $cc1) { return $false }
    $cc1Path = $cc1.Trim()
    if (-not [System.IO.Path]::IsPathRooted($cc1Path)) {
        $cc1Path = Join-Path $Bin $cc1Path
    }
    if (-not (Test-Path -LiteralPath $cc1Path)) { return $false }
    foreach ($tool in @("dlltool.exe", "as.exe", "ar.exe", "windres.exe")) {
        if (-not (Test-Path -LiteralPath (Join-Path $Bin $tool))) { return $false }
    }
    return $true
}

function Find-MingwBin {
    $candidates = @()
    $onPath = Get-Command gcc -ErrorAction SilentlyContinue
    if ($onPath) { $candidates += (Split-Path -Parent $onPath.Source) }
    $candidates += $MingwBin
    foreach ($bin in $candidates) {
        if (Test-RealMingw $bin) { return $bin }
    }
    return $null
}

function Install-WingetPackage {
    param([string]$Id)
    if (-not (Get-Command winget -ErrorAction SilentlyContinue)) {
        throw "winget is not available. Install $Id from its vendor, then run this script again."
    }
    & winget install --id $Id -e --scope machine --accept-package-agreements --accept-source-agreements
    if ($LASTEXITCODE -ne 0 -and $LASTEXITCODE -ne -1978335189) {
        throw "winget could not install $Id (exit $LASTEXITCODE)."
    }
    Refresh-SessionPath
}

Write-Host "kasa-td build dependencies"
Write-Host ""

$rustup = Find-Rustup
if ($rustup) {
    Write-Status "rustup" "present" $rustup
}
else {
    Write-Status "rustup" "missing" "Rustlang.Rustup"
    if (-not $CheckOnly) {
        Install-WingetPackage "Rustlang.Rustup"
        $rustup = Find-Rustup
        if (-not $rustup) { throw "rustup is still not installed." }
    }
}

$gnuReady = $false
if ($rustup) { $gnuReady = Test-GnuToolchain }
if ($gnuReady) {
    Write-Status "gnu rustc" "present" $Toolchain
}
else {
    Write-Status "gnu rustc" "missing" $Toolchain
    if (-not $CheckOnly) {
        if (-not $rustup) { throw "rustup is required before the GNU toolchain." }
        & $rustup toolchain install $Toolchain
        if ($LASTEXITCODE -ne 0) { throw "Could not install $Toolchain." }
        & $rustup component add rustfmt clippy --toolchain $Toolchain
        if ($LASTEXITCODE -ne 0) { throw "Could not add rustfmt and clippy to $Toolchain." }
        $gnuReady = Test-GnuToolchain
    }
}

$mingw = Find-MingwBin
$mingwOnPath = $false
if ($mingw) {
    $gccCmd = Get-Command gcc -ErrorAction SilentlyContinue
    if ($gccCmd -and (Test-RealMingw (Split-Path -Parent $gccCmd.Source))) {
        $mingwOnPath = $true
    }
}

if ($mingw -and $mingwOnPath) {
    Write-Status "mingw" "on PATH" $mingw
}
elseif ($mingw) {
    Write-Status "mingw" "found, not on PATH" $mingw
    if (-not $CheckOnly) {
        Add-UserPathEntry $mingw
        $mingwOnPath = $true
        Write-Status "mingw" "added to user PATH" $mingw
    }
}
else {
    Write-Status "mingw" "missing" "MSYS2 mingw-w64 gcc"
    if (-not $CheckOnly) {
        if (-not (Test-Path -LiteralPath $MsysBash)) {
            Install-WingetPackage "MSYS2.MSYS2"
        }
        if (-not (Test-Path -LiteralPath $MsysBash)) {
            throw "MSYS2 bash was not found at $MsysBash."
        }
        # The first upgrade can replace pacman itself and ask for a second run.
        & $MsysBash -lc "pacman -Syu --noconfirm"
        & $MsysBash -lc "pacman -Syu --noconfirm"
        if ($LASTEXITCODE -ne 0) { throw "pacman -Syu failed." }
        & $MsysBash -lc "pacman -S --needed --noconfirm mingw-w64-x86_64-gcc"
        if ($LASTEXITCODE -ne 0) { throw "Could not install mingw-w64-x86_64-gcc." }
        if (-not (Test-RealMingw $MingwBin)) {
            throw "gcc in $MingwBin cannot compile C. Expected cc1, dlltool, as, ar, and windres."
        }
        Add-UserPathEntry $MingwBin
        $mingw = $MingwBin
        $mingwOnPath = $true
        Write-Status "mingw" "installed" $MingwBin
    }
}

Write-Host ""
if ($CheckOnly) {
    Write-Host "Check only. Nothing was installed."
}
if (-not $gnuReady -or -not $mingwOnPath) {
    Write-Host "Still missing a build dependency. Run .\install-deps.ps1 without -CheckOnly."
    exit 1
}

Write-Host "Ready. Open a new terminal so the user PATH is picked up, then run cargo test."
exit 0
