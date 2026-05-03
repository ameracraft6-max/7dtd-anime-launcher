param(
  [string]$ModsPath = "E:\SteamLibrary\steamapps\common\7 Days To Die\Mods",
  [string]$HostName = $env:SEVEN_SERVER_HOST,
  [string]$UserName = $env:SEVEN_SERVER_USER,
  [string]$RemoteModsPath = $env:SEVEN_SERVER_MODS_PATH,
  [string]$SshKey = $env:SEVEN_SERVER_SSH_KEY,
  [string]$RestartCommand = $env:SEVEN_SERVER_RESTART_CMD,
  [switch]$NoRestart,
  [switch]$NoPause
)

$ErrorActionPreference = "Stop"

function Assert-Value([string]$Name, [string]$Value) {
  if ([string]::IsNullOrWhiteSpace($Value)) {
    throw "$Name is required. Set it as a parameter or environment variable."
  }
}

Assert-Value "HostName / SEVEN_SERVER_HOST" $HostName
Assert-Value "UserName / SEVEN_SERVER_USER" $UserName
Assert-Value "RemoteModsPath / SEVEN_SERVER_MODS_PATH" $RemoteModsPath

if (!(Test-Path -LiteralPath $ModsPath)) {
  throw "Mods folder not found: $ModsPath"
}

$sshArgs = @()
if (![string]::IsNullOrWhiteSpace($SshKey)) {
  if (!(Test-Path -LiteralPath $SshKey)) {
    throw "SSH key not found: $SshKey"
  }
  $sshArgs += @("-i", $SshKey)
}

$target = "$UserName@$HostName"
$stamp = Get-Date -Format "yyyyMMdd_HHmmss"
$tempDir = Join-Path $env:TEMP "7dtd-server-mods-$stamp"
$archivePath = Join-Path $tempDir "Mods.zip"
$remoteArchive = "/tmp/7dtd-mods-$stamp.zip"

New-Item -ItemType Directory -Path $tempDir -Force | Out-Null

try {
  Write-Host "[1/5] Packing local Mods..." -ForegroundColor Cyan
  Compress-Archive -Path (Join-Path $ModsPath "*") -DestinationPath $archivePath -Force

  Write-Host "[2/5] Uploading archive to server..." -ForegroundColor Cyan
  & scp @sshArgs $archivePath "${target}:$remoteArchive"
  if ($LASTEXITCODE -ne 0) {
    throw "scp upload failed"
  }

  $remoteScript = @"
set -e
REMOTE_MODS_PATH='$RemoteModsPath'
REMOTE_ARCHIVE='$remoteArchive'
BACKUP_PATH="`${REMOTE_MODS_PATH}_backup_$stamp"
mkdir -p "`$(dirname "`$REMOTE_MODS_PATH")"
if [ -d "`$REMOTE_MODS_PATH" ]; then
  mv "`$REMOTE_MODS_PATH" "`$BACKUP_PATH"
fi
mkdir -p "`$REMOTE_MODS_PATH"
unzip -q "`$REMOTE_ARCHIVE" -d "`$REMOTE_MODS_PATH"
rm -f "`$REMOTE_ARCHIVE"
echo "Backup: `$BACKUP_PATH"
"@

  Write-Host "[3/5] Replacing server Mods..." -ForegroundColor Cyan
  $remoteScript | & ssh @sshArgs $target "bash -s"
  if ($LASTEXITCODE -ne 0) {
    throw "remote deploy failed"
  }

  if (!$NoRestart -and ![string]::IsNullOrWhiteSpace($RestartCommand)) {
    Write-Host "[4/5] Restarting server..." -ForegroundColor Cyan
    & ssh @sshArgs $target $RestartCommand
    if ($LASTEXITCODE -ne 0) {
      throw "server restart command failed"
    }
  } else {
    Write-Host "[4/5] Restart skipped. Set SEVEN_SERVER_RESTART_CMD or pass -NoRestart intentionally." -ForegroundColor Yellow
  }

  Write-Host "[5/5] Server mod deploy complete." -ForegroundColor Green
} finally {
  if (Test-Path -LiteralPath $tempDir) {
    Remove-Item -LiteralPath $tempDir -Recurse -Force
  }
}

if (-not $NoPause) {
  Write-Host "Press Enter to close..." -ForegroundColor DarkGray
  [void][System.Console]::ReadLine()
}
