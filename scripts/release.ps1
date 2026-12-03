# Builds the installer and hands it to the installed app: a copy goes in
# installer\ (to run by hand) and one in the app's updates folder, where the
# app finds it and updates itself the next time nothing is playing.
#
#   powershell -File scripts\release.ps1            (builds, then hands it over)
#   powershell -File scripts\release.ps1 -NoBuild   (hands over the last build)
#
# Raise the version in package.json, src-tauri\tauri.conf.json and both
# Cargo.toml files first: the app only takes a version above its own.
param([switch]$NoBuild)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
$config = Get-Content (Join-Path $root 'src-tauri\tauri.conf.json') -Raw | ConvertFrom-Json
$name = "$($config.productName)_$($config.version)_x64-setup.exe"

if (-not $NoBuild) {
    Push-Location $root
    try { npm run tauri build; if ($LASTEXITCODE) { throw "the build failed" } } finally { Pop-Location }
}
$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $root 'target' }
$built = Join-Path $target "release\bundle\nsis\$name"
if (-not (Test-Path $built)) { throw "no installer at $built" }

$installer = Join-Path $root 'installer'
New-Item -ItemType Directory -Force $installer | Out-Null
Get-ChildItem $installer -Filter "$($config.productName)_*_x64-setup.exe" | Remove-Item
Copy-Item $built $installer

# The app's local data folder is named after its identifier.
$updates = Join-Path $env:LOCALAPPDATA "$($config.identifier)\updates"
New-Item -ItemType Directory -Force $updates | Out-Null
# Copied under another name first and renamed when whole, so the app never
# takes a half-copied file.
$part = Join-Path $updates "$name.part"
Copy-Item $built $part -Force
Move-Item $part (Join-Path $updates $name) -Force
"$name is in installer\ and in the app's updates folder; the app takes it the next time nothing plays (it looks every minute)."
