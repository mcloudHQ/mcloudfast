# mcloudfast - one-line installer for Windows.
#
#   iwr -useb https://raw.githubusercontent.com/mcloudHQ/mcloudfast/main/install.ps1 | iex
#   & ([scriptblock]::Create((iwr -useb https://raw.githubusercontent.com/mcloudHQ/mcloudfast/main/install.ps1))) -Uninstall
#
# Installs the newest release for this user, without administrator rights, and
# opens it. Running it again updates it. Spotifast is not needed; when it is
# installed, mcloudfast starts with a copy of its settings, and Spotifast
# itself is left as it was, signed in.
#
# Keep this file pure ASCII: Windows PowerShell 5.1 reads BOM-less files as
# ANSI, and a BOM breaks `iwr | iex`. Turkish text goes through T with \u escapes.
param(
  [switch]$Uninstall,
  # A release's zip already on this computer, to install without downloading.
  [string]$Zip = $env:MCLOUDFAST_ZIP,
  [switch]$NoLaunch
)

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
try { [Console]::OutputEncoding = [Text.Encoding]::UTF8 } catch {}

$Repo = if ($env:MCLOUDFAST_REPO) { $env:MCLOUDFAST_REPO } else { 'mcloudHQ/mcloudfast' }
$InstallDir = Join-Path $env:LOCALAPPDATA 'Programs\mcloudfast'
$Exe = Join-Path $InstallDir 'mcloudfast.exe'
$Shortcut = Join-Path ([Environment]::GetFolderPath('Programs')) 'mcloudfast.lnk'
$Settings = Join-Path $env:APPDATA 'mcloudHQ\mcloudfast'
$State = Join-Path $env:LOCALAPPDATA 'mcloudHQ\mcloudfast'
$Turkish = (Get-UICulture).TwoLetterISOLanguageName -eq 'tr'

function T([string]$English, [string]$Tr) { if ($Turkish) { [regex]::Unescape($Tr) } else { $English } }
function Write-Step([string]$Text) { Write-Host "==> $Text" -ForegroundColor Cyan }
function Write-Ok([string]$Text) { Write-Host "OK  $Text" -ForegroundColor Green }

# Only this installation's own processes: another copy is not ours to close.
function Get-Running {
  Get-Process -Name mcloudfast -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $Exe }
}

function Stop-Running {
  $running = @(Get-Running)
  if (-not $running) { return }
  Write-Step (T 'Closing mcloudfast...' 'mcloudfast kapat\u0131l\u0131yor...')
  # Settings are saved as they change, so nothing is lost here.
  $running | Stop-Process -Force
  $running | Wait-Process -Timeout 15 -ErrorAction SilentlyContinue
}

# Windows, or an antivirus, can hold a program's file for some seconds after
# the program has closed.
function Wait-Unlocked([scriptblock]$Action) {
  $deadline = (Get-Date).AddSeconds(30)
  while ($true) {
    try { & $Action; return }
    catch {
      if ((Get-Date) -gt $deadline) { throw }
      Start-Sleep -Milliseconds 500
    }
  }
}

if ($Uninstall) {
  Stop-Running
  if (Test-Path -LiteralPath $InstallDir) { Wait-Unlocked { Remove-Item -LiteralPath $InstallDir -Recurse -Force } }
  if (Test-Path -LiteralPath $Shortcut) { Remove-Item -LiteralPath $Shortcut -Force }
  $run = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
  if ((Get-ItemProperty -Path $run -ErrorAction SilentlyContinue).mcloudfast) { Remove-ItemProperty -Path $run -Name mcloudfast }
  Write-Ok (T 'mcloudfast is removed.' 'mcloudfast kald\u0131r\u0131ld\u0131.')
  Write-Host (T '    Your settings are kept in:' '    Ayarlar\u0131n\u0131z burada duruyor:')
  Write-Host "    $Settings"
  Write-Host "    $State"
  return
}

if ($env:PROCESSOR_ARCHITECTURE -eq 'x86' -and -not $env:PROCESSOR_ARCHITEW6432) {
  throw (T 'mcloudfast needs 64-bit Windows.' 'mcloudfast 64 bit Windows gerektirir.')
}

# The newest release with a Windows download, betas included. An ARM computer
# takes its own build when there is one and runs the x64 one otherwise.
function Find-Download {
  $releases = Invoke-RestMethod -UseBasicParsing -Uri "https://api.github.com/repos/$Repo/releases?per_page=20"
  $architectures = if ("$env:PROCESSOR_ARCHITECTURE $env:PROCESSOR_ARCHITEW6432" -match 'ARM64') { 'arm64', 'x64' } else { , 'x64' }
  foreach ($release in $releases) {
    foreach ($architecture in $architectures) {
      $asset = $release.assets | Where-Object { $_.name -eq "mcloudfast-windows-$architecture.zip" } | Select-Object -First 1
      if ($asset) { return [pscustomobject]@{ Version = $release.tag_name; Url = $asset.browser_download_url; Digest = $asset.digest } }
    }
  }
  throw (T 'No release for Windows was found.' 'Windows i\u00e7in bir s\u00fcr\u00fcm bulunamad\u0131.')
}

# The data folder of a portable Spotifast, found through its running process or
# its Start menu entry. An installed one keeps its settings where mcloudfast
# looks by itself.
function Find-PortableSpotifast {
  if (Test-Path -LiteralPath (Join-Path $env:APPDATA 'paolino\spotifast\config\settings.json')) { return $null }
  $programs = @(Get-Process -Name spotifast -ErrorAction SilentlyContinue | ForEach-Object { $_.Path })
  try {
    $shell = New-Object -ComObject WScript.Shell
    $programs += Get-ChildItem -LiteralPath ([Environment]::GetFolderPath('Programs')) -Filter *.lnk -Recurse -ErrorAction SilentlyContinue |
      ForEach-Object { $shell.CreateShortcut($_.FullName).TargetPath }
  }
  catch {}
  foreach ($program in $programs) {
    if (-not $program -or (Split-Path -Leaf $program) -ne 'spotifast.exe') { continue }
    $data = Join-Path (Split-Path -Parent $program) 'spotifast-data'
    if (Test-Path -LiteralPath (Join-Path $data 'config\settings.json')) { return $data }
  }
}

$staging = Join-Path ([IO.Path]::GetTempPath()) ("mcloudfast-" + [guid]::NewGuid())
New-Item -ItemType Directory -Path $staging | Out-Null
try {
  if (-not $Zip) {
    $download = Find-Download
    Write-Step ((T 'Downloading mcloudfast' 'mcloudfast indiriliyor') + " $($download.Version)...")
    $Zip = Join-Path $staging 'mcloudfast.zip'
    Invoke-WebRequest -UseBasicParsing -Uri $download.Url -OutFile $Zip
    # GitHub records what was uploaded; anything else is a broken download.
    if ("sha256:$((Get-FileHash -LiteralPath $Zip -Algorithm SHA256).Hash)" -ne $download.Digest) {
      throw (T 'The download is damaged. Please run the command again.' '\u0130ndirilen dosya bozuk. Komutu tekrar \u00e7al\u0131\u015ft\u0131r\u0131n.')
    }
  }
  $unpacked = Join-Path $staging 'files'
  Expand-Archive -LiteralPath $Zip -DestinationPath $unpacked
  $program = Get-ChildItem -LiteralPath $unpacked -Filter mcloudfast.exe -Recurse | Select-Object -First 1
  if (-not $program) { throw (T 'The download has no mcloudfast.exe.' '\u0130ndirilen dosyada mcloudfast.exe yok.') }

  Stop-Running
  Write-Step (T 'Installing...' 'Kuruluyor...')
  New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
  Wait-Unlocked { Copy-Item -Path (Join-Path $program.DirectoryName '*') -Destination $InstallDir -Recurse -Force }
}
finally {
  Remove-Item -LiteralPath $staging -Recurse -Force -ErrorAction SilentlyContinue
}

$link = (New-Object -ComObject WScript.Shell).CreateShortcut($Shortcut)
$link.TargetPath = $Exe
$link.WorkingDirectory = $InstallDir
$link.Description = 'mcloudfast'
$link.Save()
Write-Ok ((T 'mcloudfast is installed:' 'mcloudfast kuruldu:') + " $InstallDir")

$first = -not (Test-Path -LiteralPath (Join-Path $Settings 'config\settings.json'))
$portable = if ($first) { Find-PortableSpotifast }
if ($first -and ($portable -or (Test-Path -LiteralPath (Join-Path $env:APPDATA 'paolino\spotifast\config\settings.json')))) {
  Write-Ok (T 'Spotifast found: mcloudfast opens with its settings. You only have to press Sign in once.' 'Spotifast bulundu: mcloudfast onun ayarlar\u0131yla a\u00e7\u0131l\u0131r. Yaln\u0131zca bir kez giri\u015f yapman\u0131z yeterli.')
}
if ($NoLaunch) { return }

Write-Step (T 'Opening mcloudfast...' 'mcloudfast a\u00e7\u0131l\u0131yor...')
$env:MCLOUDFAST_IMPORT_FROM = $portable
try { Start-Process -FilePath $Exe -WorkingDirectory $InstallDir }
finally { $env:MCLOUDFAST_IMPORT_FROM = $null }
Write-Host (T '    To update, run the same command again. It is also in the Start menu.' '    G\u00fcncellemek i\u00e7in ayn\u0131 komutu tekrar \u00e7al\u0131\u015ft\u0131r\u0131n. Ba\u015flat men\u00fcs\u00fcnde de var.')
