param(
  [string]$ModsPath = "E:\SteamLibrary\steamapps\common\7 Days To Die\Mods",
  [string]$OutputDir = "E:\LAUCHER7DAY\release-modpack",
  [string]$Version = (Get-Date -Format "yyyy.MM.dd.HHmm"),
  [int64]$MaxAssetBytes = 1800000000,
  [switch]$NoPause
)

$ErrorActionPreference = "Stop"

if (!(Test-Path -LiteralPath $ModsPath)) {
  throw "Mods folder not found: $ModsPath"
}

if (Test-Path -LiteralPath $OutputDir) {
  Remove-Item -LiteralPath $OutputDir -Recurse -Force
}
New-Item -ItemType Directory -Path $OutputDir | Out-Null

$manifestPath = Join-Path $OutputDir "manifest.json"
$tempRoot = Join-Path $OutputDir "_modpack"

New-Item -ItemType Directory -Path $tempRoot | Out-Null
Copy-Item -Path (Join-Path $ModsPath "*") -Destination $tempRoot -Recurse -Force

$tempRootPrefix = $tempRoot.TrimEnd("\") + "\"
$files = Get-ChildItem -LiteralPath $tempRoot -Recurse -File | Sort-Object FullName | ForEach-Object {
  $relative = $_.FullName.Substring($tempRootPrefix.Length).Replace("\", "/")
  $hash = (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant()

  [ordered]@{
    path = $relative
    hash = $hash
    size = $_.Length
    targetPath = $relative
  }
}

$manifest = [ordered]@{
  version = $Version
  date = (Get-Date).ToUniversalTime().ToString("o")
  files = @($files)
}

$manifest | ConvertTo-Json -Depth 6 | Set-Content -LiteralPath $manifestPath -Encoding UTF8

$batch = New-Object System.Collections.Generic.List[object]
$batchSize = [int64]0
$part = 1
$archives = New-Object System.Collections.Generic.List[string]

function Write-ModpackPart {
  param(
    [System.Collections.Generic.List[object]]$Items,
    [int]$PartNumber,
    [string]$DestinationRoot
  )

  if ($Items.Count -eq 0) {
    return
  }

  $archivePath = Join-Path $DestinationRoot ("modpack-{0:D3}.zip" -f $PartNumber)
  $paths = @($Items | ForEach-Object { $_.FullName })
  Compress-Archive -Path $paths -DestinationPath $archivePath -Force
  $script:archives.Add($archivePath)
}

$topLevelItems = Get-ChildItem -LiteralPath $tempRoot -Force | Sort-Object Name
foreach ($item in $topLevelItems) {
  $itemSize = if ($item.PSIsContainer) {
    [int64]((Get-ChildItem -LiteralPath $item.FullName -Recurse -File | Measure-Object -Property Length -Sum).Sum)
  } else {
    [int64]$item.Length
  }

  if ($batch.Count -gt 0 -and ($batchSize + $itemSize) -gt $MaxAssetBytes) {
    Write-ModpackPart -Items $batch -PartNumber $part -DestinationRoot $OutputDir
    $part += 1
    $batch.Clear()
    $batchSize = 0
  }

  $batch.Add($item)
  $batchSize += $itemSize
}

Write-ModpackPart -Items $batch -PartNumber $part -DestinationRoot $OutputDir
Remove-Item -LiteralPath $tempRoot -Recurse -Force

Write-Host "Modpack release prepared:" -ForegroundColor Green
foreach ($archive in $archives) {
  $info = Get-Item -LiteralPath $archive
  Write-Host "- $archive ($($info.Length) bytes)"
}
Write-Host "- $manifestPath"
Write-Host "Files: $($files.Count)"
Write-Host "Archives: $($archives.Count)"
Write-Host "Version: $Version"

if (-not $NoPause) {
  Write-Host "Press Enter to close..." -ForegroundColor DarkGray
  [void][System.Console]::ReadLine()
}
