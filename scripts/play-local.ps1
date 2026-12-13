# Play Classic Futbol on this Windows computer, no Vercel: one command sets up what is missing,
# starts the game server and opens the game in your browser. Ctrl+C stops it.
#
#   powershell -ExecutionPolicy Bypass -File scripts\play-local.ps1
#   powershell -ExecutionPolicy Bypass -File scripts\play-local.ps1 -Build      # rebuild the engine from sim\ first
#   powershell -ExecutionPolicy Bypass -File scripts\play-local.ps1 -Port 9000 -NoOpen -Lan
#
# What it installs when missing: uv (Python and the server's packages, into your user folder) and,
# only with -Build, Rust (rustup) with the WebAssembly target. Nothing needs admin rights.
param(
  [int]$Port = 8800,
  [switch]$Build,
  [switch]$NoOpen,
  [switch]$Lan
)
$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot
function Say($msg) { Write-Host "==> $msg" -ForegroundColor Green }
function Warn($msg) { Write-Host "!! $msg" -ForegroundColor Yellow }
$env:Path = "$HOME\.local\bin;$HOME\.cargo\bin;$env:Path"

# 1. uv: runs the Python game server with its own Python and packages.
if (-not (Get-Command uv -ErrorAction SilentlyContinue)) {
  Say "Installing uv (Python package manager, into your user folder)"
  powershell -ExecutionPolicy ByPass -c "irm https://astral.sh/uv/install.ps1 | iex"
  $env:Path = "$HOME\.local\bin;$env:Path"
}

# 2. Rust, only when rebuilding the engine, or when it is already installed (for the replay checker).
$haveCargo = [bool](Get-Command cargo -ErrorAction SilentlyContinue)
if ($Build -and -not $haveCargo) {
  Say "Installing Rust (rustup, into your user folder)"
  $init = Join-Path $env:TEMP "rustup-init.exe"
  Invoke-WebRequest -Uri "https://win.rustup.rs/x86_64" -OutFile $init
  & $init -y --profile minimal
  $env:Path = "$HOME\.cargo\bin;$env:Path"
  $haveCargo = $true
}
if ($Build) {
  Say "Building the match engine (WebAssembly)"
  rustup target add wasm32-unknown-unknown | Out-Null
  Push-Location (Join-Path $Root "sim")
  cargo build --release -p psfc-wasm --target wasm32-unknown-unknown
  if ($LASTEXITCODE -ne 0) { Pop-Location; throw "engine build failed" }
  Pop-Location
  Copy-Item (Join-Path $Root "sim\target\wasm32-unknown-unknown\release\psfc_wasm.wasm") (Join-Path $Root "host\psfc_host\web\static\wasm\psfc_wasm.wasm") -Force
}
$ReplayBin = Join-Path $Root "sim\target\release\psfc-replay.exe"
if ($haveCargo) {
  if ($Build -or -not (Test-Path $ReplayBin)) {
    Say "Building the replay checker (first time takes a few minutes)"
    Push-Location (Join-Path $Root "sim")
    cargo build --release -p psfc-replay
    if ($LASTEXITCODE -ne 0) { Pop-Location; throw "replay checker build failed" }
    Pop-Location
  }
} elseif (-not (Test-Path $ReplayBin)) {
  Warn "No Rust installed: matches play fine, but season results cannot be verified. Run with -Build once to set it up."
}

# 3. A free port.
function PortBusy($p) {
  $c = New-Object System.Net.Sockets.TcpClient
  try { $c.Connect("127.0.0.1", $p); return $true } catch { return $false } finally { $c.Close() }
}
$tries = 0
while (PortBusy $Port) {
  $tries++
  if ($tries -gt 20) { throw "no free port near $Port" }
  $Port++
}

# 4. Start the server (local database in .local\, so your season survives a restart).
New-Item -ItemType Directory -Force -Path (Join-Path $Root ".local") | Out-Null
if (-not $env:PSFC_DB_PATH) { $env:PSFC_DB_PATH = Join-Path $Root ".local\psfc_world.db" }
if (Test-Path $ReplayBin) { $env:PSFC_REPLAY_BIN = $ReplayBin }
$Bind = if ($Lan) { "0.0.0.0" } else { "127.0.0.1" }
Say "Installing the server's Python packages"
Push-Location (Join-Path $Root "host")
uv sync --quiet
if ($LASTEXITCODE -ne 0) { Pop-Location; throw "uv sync failed" }
Say "Starting the game server on port $Port"
$server = Start-Process -FilePath "uv" -ArgumentList @("run", "--quiet", "uvicorn", "psfc_host.api.app:app", "--host", $Bind, "--port", "$Port", "--log-level", "warning") -NoNewWindow -PassThru
Pop-Location
$Url = "http://127.0.0.1:$Port/"
try {
  $ready = $false
  for ($i = 0; $i -lt 120; $i++) {
    if ($server.HasExited) { throw "the server stopped; see the messages above" }
    try { Invoke-WebRequest -UseBasicParsing -Uri "${Url}api/health" -TimeoutSec 2 | Out-Null; $ready = $true; break } catch { Start-Sleep -Milliseconds 500 }
  }
  if (-not $ready) { throw "the server did not answer in 60 s" }
  Say "Classic Futbol is running: $Url"
  if ($Lan) {
    $ip = (Get-NetIPAddress -AddressFamily IPv4 -ErrorAction SilentlyContinue | Where-Object { $_.IPAddress -notlike "127.*" -and $_.IPAddress -notlike "169.254.*" } | Select-Object -First 1).IPAddress
    if ($ip) { Say "On other devices on your network: http://${ip}:$Port/" }
  }
  if (-not $NoOpen) { Start-Process $Url }
  Say "Press Ctrl+C to stop."
  Wait-Process -Id $server.Id
} finally {
  if (-not $server.HasExited) {
    # uv starts the server as a child process: stop the whole tree.
    if ($IsWindows -or $env:OS -eq "Windows_NT") { taskkill /PID $server.Id /T /F 2>$null | Out-Null } else { Stop-Process -Id $server.Id -Force }
  }
}
