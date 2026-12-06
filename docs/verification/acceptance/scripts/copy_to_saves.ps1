param(
  [string]$SavesDir = 'C:/Users/Thomas/Documents/minecraft/.minecraft/versions/1.21.10-Fabric 0.18.3/saves',
  [string[]]$Scenes = @(),
  [switch]$Force
)
# Copies generated acceptance worlds into the Minecraft 1.21.10-Fabric saves folder as NEW save
# folders. Never touches existing saves: an existing destination is skipped unless -Force is given
# (and -Force only overwrites this script's own "Arnis Acceptance - ..." folders).
$ErrorActionPreference = 'Continue'
$repo = (Resolve-Path (Join-Path $PSScriptRoot '../../../..')).Path
Set-Location $repo
$cfg = Get-Content 'docs/verification/acceptance/scenes.json' -Raw -Encoding UTF8 | ConvertFrom-Json
$selected = @($cfg.scenes)
if ($Scenes.Count -gt 0) { $selected = @($selected | Where-Object { $Scenes -contains $_.id }) }
if (-not (Test-Path $SavesDir)) { throw ('saves folder not found: ' + $SavesDir) }
foreach ($s in $selected) {
  $sid = $s.id
  $saveName = $s.saveName
  if (-not $saveName) { $saveName = 'Arnis Acceptance - ' + $sid }
  $worldRoot = Join-Path $repo ('_tmp_acceptance/worlds/' + $sid)
  $src = $null
  if (Test-Path $worldRoot) {
    foreach ($sub in @(Get-ChildItem -Directory $worldRoot)) {
      if (Test-Path (Join-Path $sub.FullName 'level.dat')) { $src = $sub.FullName; break }
    }
  }
  if ($null -eq $src) { Write-Host ('[SKIP] ' + $sid + ': no generated world under ' + $worldRoot + ' (run acceptance.ps1 first)'); continue }
  $dst = Join-Path $SavesDir $saveName
  if ((Test-Path $dst) -and (-not $Force)) {
    Write-Host ('[SKIP] ' + $sid + ': save already exists, not overwriting: ' + $dst + ' (use -Force to refresh)')
    continue
  }
  if ((Test-Path $dst) -and $Force) {
    if ($saveName -notlike 'Arnis Acceptance -*') { throw ('refusing to overwrite non-acceptance save: ' + $dst) }
    Remove-Item -Recurse -Force $dst
  }
  Copy-Item -Path $src -Destination $dst -Recurse
  $bytes = [long](@(Get-ChildItem -Recurse -File $dst) | Measure-Object -Property Length -Sum).Sum
  Write-Host ('[OK] ' + $sid + ' -> ' + $dst + ' (' + [math]::Round($bytes / 1MB, 1) + ' MB)')
}
Write-Host 'Existing saves were not modified. Launch Minecraft 1.21.10-Fabric to inspect the new worlds.'
