# Builds CTranslate2 (the engine faster-whisper runs on) from source with only open-source parts,
# and installs it into sidecar\.venv. The wheel on PyPI includes Intel's MKL and Intel's OpenMP
# runtime, which have Intel licenses; this build uses oneDNN (Apache-2.0) for the math and
# Microsoft's OpenMP runtime (vcomp140.dll, part of the Visual C++ redistributable) for threads.
#   powershell -ExecutionPolicy Bypass -File scripts\build-ctranslate2.ps1
# Needs the Visual Studio C++ build tools (with CMake), git and Python 3.10. Takes about 30 minutes.
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$deps = Join-Path $root "release\deps"
$ct2Version = "4.9.4"     # the version faster-whisper is tested with here (sidecar\requirements.txt)
$onednnVersion = "3.14.2"  # newer than upstream's 3.1.1; as fast as the PyPI build with MKL here
New-Item -ItemType Directory -Force $deps | Out-Null

function Run($exe, [string[]]$arguments) {
  & $exe @arguments
  if ($LASTEXITCODE -ne 0) { throw "$exe $($arguments -join ' ') failed with exit code $LASTEXITCODE" }
}
$cmake = Get-ChildItem "${env:ProgramFiles(x86)}\Microsoft Visual Studio\*\*\Common7\IDE\CommonExtensions\Microsoft\CMake\CMake\bin\cmake.exe" -ErrorAction SilentlyContinue | Select-Object -Last 1
if (-not $cmake) { throw "CMake from the Visual Studio C++ build tools was not found." }
$cmake = $cmake.FullName

# oneDNN, static, threaded with the compiler's OpenMP (MSVC: vcomp140.dll).
$onednn = Join-Path $deps "onednn-$onednnVersion"
if (-not (Test-Path "$onednn\include\dnnl.h")) {
  $src = Join-Path $deps "oneDNN-$onednnVersion"
  if (-not (Test-Path $src)) { Run "git" @("clone", "--depth", "1", "--branch", "v$onednnVersion", "https://github.com/oneapi-src/oneDNN.git", $src) }
  Run $cmake @("-S", $src, "-B", "$src\build", "-A", "x64", "-DCMAKE_BUILD_TYPE=Release", "-DCMAKE_INSTALL_PREFIX=$onednn",
    "-DONEDNN_LIBRARY_TYPE=STATIC", "-DONEDNN_CPU_RUNTIME=OMP", "-DONEDNN_BUILD_EXAMPLES=OFF", "-DONEDNN_BUILD_TESTS=OFF",
    "-DONEDNN_ENABLE_WORKLOAD=INFERENCE", "-DONEDNN_BUILD_GRAPH=OFF")
  Run $cmake @("--build", "$src\build", "--config", "Release", "--target", "install", "--parallel")
}

# CTranslate2 without MKL, with oneDNN and the compiler's OpenMP.
$ct2 = Join-Path $deps "ctranslate2-$ct2Version-onednn-$onednnVersion"
$src = Join-Path $deps "CTranslate2-$ct2Version"
if (-not (Test-Path "$ct2\bin\ctranslate2.dll")) {
  if (-not (Test-Path $src)) { Run "git" @("clone", "--depth", "1", "--recurse-submodules", "--shallow-submodules", "--branch", "v$ct2Version", "https://github.com/OpenNMT/CTranslate2.git", $src) }
  Run $cmake @("-S", $src, "-B", "$src\build-$onednnVersion", "-A", "x64", "-DCMAKE_BUILD_TYPE=Release", "-DCMAKE_INSTALL_PREFIX=$ct2",
    "-DCMAKE_PREFIX_PATH=$onednn", "-DCMAKE_POLICY_VERSION_MINIMUM=3.5", "-DBUILD_CLI=OFF",
    "-DWITH_MKL=OFF", "-DWITH_DNNL=ON", "-DOPENMP_RUNTIME=COMP", "-DWITH_CUDA=OFF", "-DCMAKE_CXX_FLAGS=/utf-8 /EHsc")
  Run $cmake @("--build", "$src\build-$onednnVersion", "--config", "Release", "--target", "install", "--parallel")
}

# The Python package, built against that library, into the sidecar's environment.
$python = Join-Path $root "sidecar\.venv\Scripts\python.exe"
cmd /c "`"$python`" -m pip --version >nul 2>&1"
if ($LASTEXITCODE -ne 0) { Run $python @("-m", "ensurepip") }
Copy-Item "$ct2\bin\ctranslate2.dll" "$src\python\ctranslate2\" -Force
Copy-Item "$src\README.md" "$src\python\" -Force
$env:CTRANSLATE2_ROOT = $ct2
Run $python @("-m", "pip", "wheel", "--no-deps", "--disable-pip-version-check", "-w", "$deps\wheels", "$src\python")
$wheel = Get-ChildItem "$deps\wheels\ctranslate2-$ct2Version-*.whl" | Select-Object -Last 1
Run $python @("-m", "pip", "install", "--force-reinstall", "--no-deps", "--disable-pip-version-check", $wheel.FullName)
Write-Host "CTranslate2 $ct2Version installed without Intel libraries." -ForegroundColor Green
