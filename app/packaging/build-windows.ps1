# Builds Zahualli Web Studio for Windows:
#   dist\windows\ZahualliWebStudio-<version>-portable.zip   (unzip and run, settings kept beside it)
#   dist\windows\ZahualliWebStudio-<version>-setup.exe      (installer, needs Inno Setup 6 installed)
# Run from the app folder:  powershell -ExecutionPolicy Bypass -File packaging\build-windows.ps1

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$version = (Select-String -Path Cargo.toml -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
cargo build --release
if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }

$dist = Join-Path $root "dist\windows"
New-Item -ItemType Directory -Force $dist | Out-Null
$exe = Join-Path $root "target\release\zahualli.exe"

# Icon for the installer
& $exe --export-icon (Join-Path $dist "icon.png")

# Portable: the program + an empty portable.txt so settings stay in a "data" folder beside it
$portable = Join-Path $dist "ZahualliWebStudio-portable"
New-Item -ItemType Directory -Force $portable | Out-Null
Copy-Item $exe (Join-Path $portable "ZahualliWebStudio.exe") -Force
Set-Content -Path (Join-Path $portable "portable.txt") -Value "Settings are stored in the data folder next to the program." -Encoding utf8
$zip = Join-Path $dist "ZahualliWebStudio-$version-portable.zip"
if (Test-Path $zip) { Remove-Item $zip }
Compress-Archive -Path (Join-Path $portable "*") -DestinationPath $zip
Write-Host "Portable: $zip"

# Installer (optional)
$iscc = @("${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe", "$env:ProgramFiles\Inno Setup 6\ISCC.exe") | Where-Object { Test-Path $_ } | Select-Object -First 1
if ($iscc) {
    & $iscc "/DAppVersion=$version" "/DSourceExe=$exe" "/DOutDir=$dist" (Join-Path $PSScriptRoot "windows\installer.iss")
    Write-Host "Installer written to $dist"
} else {
    Write-Host "Inno Setup 6 not found: skipping the installer (the portable zip is ready)."
}
