param(
  [string]$GamePath = "E:\SteamLibrary\steamapps\common\7 Days To Die",
  [switch]$NoPause
)

$ErrorActionPreference = "Stop"

$modsPath = Join-Path $GamePath "Mods"
$dataConfigPath = Join-Path $GamePath "Data\Config"
$errors = New-Object System.Collections.Generic.List[string]

function Add-Error([string]$Message) {
  $script:errors.Add($Message)
}

function Read-XmlFile([string]$Path) {
  try {
    $content = Get-Content -LiteralPath $Path -Raw
    if ([string]::IsNullOrWhiteSpace($content)) {
      Add-Error "Invalid XML: $Path :: file is empty"
      return $null
    }
    [xml]$content
  } catch {
    Add-Error "Invalid XML: $Path :: $($_.Exception.Message)"
    $null
  }
}

function Add-Name([hashtable]$Map, [string]$Name, [string]$Path) {
  if ([string]::IsNullOrWhiteSpace($Name)) {
    return
  }
  if (!$Map.ContainsKey($Name)) {
    $Map[$Name] = New-Object System.Collections.Generic.List[string]
  }
  $Map[$Name].Add($Path)
}

$items = @{}
$itemModifiers = @{}
$blocks = @{}
$recipes = @{}
$lootGroups = @{}
$lootContainers = @{}
$removedLootGroups = New-Object System.Collections.Generic.HashSet[string]
$removedLootContainers = New-Object System.Collections.Generic.HashSet[string]
$rewardItemRefs = New-Object System.Collections.Generic.List[object]
$rewardLootRefs = New-Object System.Collections.Generic.List[object]
$entityLootRefs = New-Object System.Collections.Generic.List[object]

function Test-DefinitionExists([string]$Id) {
  if ($items.ContainsKey($Id) -or $itemModifiers.ContainsKey($Id) -or $blocks.ContainsKey($Id) -or $recipes.ContainsKey($Id)) {
    return $true
  }

  if ($Id.Contains(":")) {
    $baseId = ($Id -split ":", 2)[0]
    if ($blocks.ContainsKey($baseId)) {
      return $true
    }
  }

  return $false
}

$configFiles = @()
$configFiles += Get-ChildItem -LiteralPath $dataConfigPath -Filter "*.xml" -File
$configFiles += Get-ChildItem -LiteralPath $modsPath -Recurse -Filter "*.xml" -File | Where-Object { $_.FullName -match "\\Config\\" }

foreach ($file in $configFiles) {
  $xml = Read-XmlFile $file.FullName
  if ($null -eq $xml) {
    continue
  }

  foreach ($item in $xml.SelectNodes("//item[@name]")) {
    $parentXpath = ""
    if ($item.ParentNode.Attributes -and $item.ParentNode.Attributes["xpath"]) {
      $parentXpath = $item.ParentNode.Attributes["xpath"].Value.Trim()
    }
    $isDefinition = $item.ParentNode.Name -eq "items" -or
      ($item.ParentNode.Name -eq "append" -and $parentXpath -eq "/items") -or
      ($item.ParentNode.Name -in @("insertAfter", "insertBefore") -and $parentXpath -like "/items/item*")

    if ($isDefinition) {
      Add-Name $items $item.name $file.FullName

      $hasMaterial = $false
      foreach ($property in $item.SelectNodes("./property[@name]")) {
        if ($property.name -eq "Material") {
          $hasMaterial = $true
          break
        }
      }
      if (!$hasMaterial -and $item.name -like "lq_dark_note_*") {
        Add-Error "LoreQuest item has no Material: $($item.name) in $($file.FullName)"
      }
    }
  }

  foreach ($modifier in $xml.SelectNodes("//item_modifier[@name]")) {
    Add-Name $itemModifiers $modifier.name $file.FullName
  }

  foreach ($block in $xml.SelectNodes("//block[@name]")) {
    Add-Name $blocks $block.name $file.FullName
  }

  foreach ($recipe in $xml.SelectNodes("//recipe[@name]")) {
    Add-Name $recipes $recipe.name $file.FullName
  }

  foreach ($group in $xml.SelectNodes("//lootgroup[@name]")) {
    Add-Name $lootGroups $group.name $file.FullName
  }

  foreach ($remove in $xml.SelectNodes("//remove[@xpath]")) {
    if ($remove.xpath -match "/lootcontainers/lootgroup\[@name='([^']+)'\]") {
      [void]$removedLootGroups.Add($Matches[1])
    }
    if ($remove.xpath -match "/lootcontainers/lootcontainer\[@name='([^']+)'\]") {
      [void]$removedLootContainers.Add($Matches[1])
    }
  }

  foreach ($container in $xml.SelectNodes("//lootcontainer[@name]")) {
    Add-Name $lootContainers $container.name $file.FullName
  }

  foreach ($reward in $xml.SelectNodes("//reward[@type='Item'][@id]")) {
    $rewardItemRefs.Add([pscustomobject]@{ Id = $reward.id; Path = $file.FullName })
  }

  foreach ($reward in $xml.SelectNodes("//reward[@type='LootItem'][@id]")) {
    $rewardLootRefs.Add([pscustomobject]@{ Id = $reward.id; Path = $file.FullName })
  }

  foreach ($property in $xml.SelectNodes("//property[@name='LootListOnDeath'][@value]")) {
    $entityLootRefs.Add([pscustomobject]@{ Id = $property.value; Path = $file.FullName })
  }
}

foreach ($name in $lootGroups.Keys) {
  $locations = @($lootGroups[$name])
  if ($locations.Count -gt 1 -and !$removedLootGroups.Contains($name)) {
    Add-Error "Duplicate lootgroup '$name': $($locations -join '; ')"
  }
}

foreach ($name in $lootContainers.Keys) {
  $locations = @($lootContainers[$name])
  if ($locations.Count -gt 1 -and !$removedLootContainers.Contains($name)) {
    Add-Error "Duplicate lootcontainer '$name': $($locations -join '; ')"
  }
}

foreach ($ref in $rewardItemRefs) {
  foreach ($id in ($ref.Id -split "," | ForEach-Object { $_.Trim() } | Where-Object { $_ })) {
    if (!(Test-DefinitionExists $id)) {
      Add-Error "Quest reward Item '$id' is missing item/item_modifier/block definition: $($ref.Path)"
    }
  }
}

foreach ($ref in $rewardLootRefs) {
  foreach ($id in ($ref.Id -split "," | ForEach-Object { $_.Trim() } | Where-Object { $_ })) {
    if (!$lootGroups.ContainsKey($id) -and !$lootContainers.ContainsKey($id)) {
      Add-Error "Quest reward LootItem '$id' is missing loot definition: $($ref.Path)"
    }
  }
}

foreach ($ref in $entityLootRefs) {
  foreach ($id in ($ref.Id -split "," | ForEach-Object { $_.Trim() } | Where-Object { $_ })) {
    if (!$lootContainers.ContainsKey($id) -and !$lootGroups.ContainsKey($id)) {
      Add-Error "Entity LootListOnDeath '$id' is missing lootcontainer/lootgroup definition: $($ref.Path)"
    }
  }
}

if ($errors.Count -gt 0) {
  Write-Host "Modpack validation failed:" -ForegroundColor Red
  $errors | Sort-Object -Unique | ForEach-Object { Write-Host "- $_" }
  if (-not $NoPause) {
    Write-Host "Press Enter to close..." -ForegroundColor DarkGray
    [void][System.Console]::ReadLine()
  }
  exit 1
}

Write-Host "Modpack validation passed." -ForegroundColor Green
Write-Host "Items: $($items.Count)"
Write-Host "Item modifiers: $($itemModifiers.Count)"
Write-Host "Blocks: $($blocks.Count)"
Write-Host "Recipes: $($recipes.Count)"
Write-Host "Loot groups: $($lootGroups.Count)"
Write-Host "Loot containers: $($lootContainers.Count)"
Write-Host "Reward item refs: $($rewardItemRefs.Count)"
Write-Host "Reward loot refs: $($rewardLootRefs.Count)"
Write-Host "Entity loot refs: $($entityLootRefs.Count)"

if (-not $NoPause) {
  Write-Host "Press Enter to close..." -ForegroundColor DarkGray
  [void][System.Console]::ReadLine()
}
