# Builds the SubtitleIN installer from a clean checkout: release\SubtitleIN_x64-setup.exe
#   powershell -ExecutionPolicy Bypass -File scripts\build-installer.ps1
# Needs Rust (MSVC), the Visual Studio C++ build tools, git, Node.js, Python 3.10 and MSYS2 with
# mingw-w64-ucrt-x86_64-ffmpeg and mingw-w64-ucrt-x86_64-libass. The speech model is not
# bundled: the app downloads it on first launch.
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

function Step($text) { Write-Host "`n== $text" -ForegroundColor Cyan }
function Run($exe, [string[]]$arguments) {
  & $exe @arguments
  if ($LASTEXITCODE -ne 0) { throw "$exe $($arguments -join ' ') failed with exit code $LASTEXITCODE" }
}

Step "Checking the build tools"
foreach ($tool in "cargo", "npm", "py", "git") {
  if (-not (Get-Command $tool -ErrorAction SilentlyContinue)) { throw "$tool was not found. See 'For developers' in README.md." }
}
foreach ($file in "C:\msys64\ucrt64\bin\ffmpeg.exe", "C:\msys64\ucrt64\bin\libass-9.dll") {
  if (-not (Test-Path $file)) { throw "$file was not found. In MSYS2 run: pacman -S mingw-w64-ucrt-x86_64-ffmpeg mingw-w64-ucrt-x86_64-libass" }
}

Step "Installing the interface packages"
Run "npm" @("ci")

$python = Join-Path $root "sidecar\.venv\Scripts\python.exe"
if (-not (Test-Path $python)) {
  Step "Making the Python environment"
  Run "py" @("-3.10", "-m", "venv", "sidecar\.venv")
  Run $python @("-m", "pip", "install", "--no-deps", "--disable-pip-version-check", "-r", "sidecar\requirements.txt")
}
if (-not (Test-Path "sidecar\.venv\Lib\site-packages\ctranslate2\ctranslate2.dll") -or (Test-Path "sidecar\.venv\Lib\site-packages\ctranslate2\libiomp5md.dll")) {
  Step "Building CTranslate2 without Intel libraries"
  Run "powershell" @("-NoProfile", "-ExecutionPolicy", "Bypass", "-File", "scripts\build-ctranslate2.ps1")
}

Step "Gathering FFmpeg, Python and the C++ runtime"
Run $python @("scripts\package.py")

Step "Writing the third-party notices"
$env:PYTHONIOENCODING = "utf-8"
Run $python @("scripts\notices.py")

Step "Building the app and the installer"
Run "npx" @("tauri", "build", "--config", "src-tauri\tauri.release.conf.json")

$version = (Get-Content "src-tauri\tauri.conf.json" -Raw | ConvertFrom-Json).version
$built = "target\release\bundle\nsis\SubtitleIN_${version}_x64-setup.exe"
$out = "release\SubtitleIN_x64-setup.exe"
Copy-Item $built $out -Force
$size = [math]::Round((Get-Item $out).Length / 1MB)
Write-Host "`nDone: $out ($size MB)" -ForegroundColor Green
