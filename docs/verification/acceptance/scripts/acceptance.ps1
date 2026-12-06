param(
  [string]$ExePath = 'target/debug/arnis.exe',
  [string]$Tag = 'baseline',
  [string[]]$Scenes = @(),
  [switch]$SkipBuild,
  [switch]$SkipVerify
)

# Windows PowerShell 5.1 turns native-command stderr into NativeCommandError records; keep
# the profile non-terminating and check exit codes / explicit preconditions instead.
$ErrorActionPreference = 'Continue'
$repo = (Resolve-Path (Join-Path $PSScriptRoot '../../../..')).Path
Set-Location $repo
$python = $env:ARNIS_ACCEPTANCE_PYTHON
if (-not $python) {
  $bundled = 'C:/Users/Thomas/.dsh/dsh-runtimes/dsh-primary-runtime/dependencies/python/python.exe'
  $python = if (Test-Path $bundled) { $bundled } else { 'python' }
}
if (-not (Get-Command $python -ErrorAction SilentlyContinue)) { throw ('python not found: ' + $python) }

# (a) build the arnis binary (incremental) unless asked to skip
if (-not $SkipBuild) {
  $shared = 'E:/dsh-workplace/_shared-deps/runtimes/rust'
  if (Test-Path (Join-Path $shared 'cargo')) {
    $env:CARGO_HOME = (Join-Path $shared 'cargo')
    $env:RUSTUP_HOME = (Join-Path $shared 'rustup')
    $env:Path = (Join-Path $shared 'cargo/bin') + ';' + $env:Path
  }
  Write-Host '== cargo build --bin arnis =='
  & cargo build --bin arnis
  if ($LASTEXITCODE -ne 0) { throw ('cargo build failed with exit code ' + $LASTEXITCODE) }
}

try { $fullExe = (Resolve-Path -Path $ExePath -ErrorAction Stop).Path } catch { throw ('exe not found: ' + $ExePath) }
if (-not (Test-Path $fullExe)) { throw ('exe not found: ' + $ExePath) }
$exeItem = Get-Item $fullExe
$exeSha = (Get-FileHash $fullExe -Algorithm SHA256).Hash

try {
  $cfg = Get-Content 'docs/verification/acceptance/scenes.json' -Raw -Encoding UTF8 | ConvertFrom-Json
} catch { throw ('cannot parse docs/verification/acceptance/scenes.json: ' + $_.Exception.Message) }
$selected = @($cfg.scenes)
if ($Scenes.Count -gt 0) { $selected = @($selected | Where-Object { $Scenes -contains $_.id }) }
if ($selected.Count -eq 0) { throw 'no scenes selected' }

foreach ($d in @('_tmp_acceptance/logs', '_tmp_acceptance/reports', '_tmp_acceptance/worlds', 'docs/verification')) {
  New-Item -ItemType Directory -Force -Path $d | Out-Null
}

$gitHead = ((& git rev-parse HEAD 2>$null) | Out-String).Trim()
$gitDirtyCount = @(& git status --porcelain 2>$null).Count

function Get-Metric($root, $path) {
  $cur = $root
  foreach ($part in $path.Split('.')) {
    if ($null -eq $cur) { return $null }
    if ($cur -is [System.Collections.IDictionary]) { $cur = $cur[$part] } else { $cur = $cur.$part }
    if ($null -eq $cur) { return $null }
  }
  return $cur
}

function Invoke-Criteria($verifyRoot, $previewPath, $criteriaList) {
  $out = @()
  foreach ($c in $criteriaList) {
    $observed = $null
    $pass = $false
    if ($c.metric -eq 'preview_exists') {
      $observed = [bool](Test-Path $previewPath)
      $pass = $observed
    } elseif ($null -ne $verifyRoot) {
      $observed = Get-Metric $verifyRoot $c.metric
      if ($null -ne $observed) {
        switch ($c.op) {
          '>=' { $pass = ([double]$observed -ge [double]$c.value) }
          '==' { $pass = ([double]$observed -eq [double]$c.value) }
          default { $pass = $false }
        }
      }
    }
    $out += [pscustomobject]@{
      metric = $c.metric; op = $c.op; expected = $c.value; observed = $observed;
      pass = [bool]$pass; note = $c.note
    }
  }
  return $out
}

$results = @()
foreach ($s in $selected) {
  $sid = $s.id
  Write-Host ''
  Write-Host ('== Scene: ' + $s.label + ' (' + $sid + ') ==')
  $worldOut = Join-Path $repo ('_tmp_acceptance/worlds/' + $sid)
  if (Test-Path $worldOut) { Remove-Item -Recurse -Force $worldOut }
  New-Item -ItemType Directory -Force -Path $worldOut | Out-Null

  $scaleArg = ([double]$s.scale).ToString([System.Globalization.CultureInfo]::InvariantCulture)
  $cliArgs = @('--bbox', $s.bbox, '--output-dir', $worldOut, '--scale', $scaleArg, '--canopy-height=false', '--map-preview', '--no-update-check', '--no-cache-sweep')
  $logPath = Join-Path $repo ('_tmp_acceptance/logs/accept-' + $sid + '-' + $Tag + '.log')
  Write-Host ('cmd: arnis ' + ($cliArgs -join ' '))
  $sw = [System.Diagnostics.Stopwatch]::StartNew()
  & $fullExe @cliArgs 2>&1 | ForEach-Object {
    $line = '{0,9:N2}s | {1}' -f $sw.Elapsed.TotalSeconds, $_
    Write-Host $line
    Add-Content -Path $logPath -Value $line -Encoding UTF8
  }
  $exitCode = $LASTEXITCODE
  $sw.Stop()
  $genSeconds = [math]::Round($sw.Elapsed.TotalSeconds, 1)
  Write-Host ('arnis exit: ' + $exitCode + ' in ' + $genSeconds + ' s')

  $worldDir = $null
  foreach ($sub in @(Get-ChildItem -Directory $worldOut)) {
    if (Test-Path (Join-Path $sub.FullName 'level.dat')) { $worldDir = $sub.FullName; break }
  }
  if ($null -eq $worldDir) { throw ('no generated world folder with level.dat under ' + $worldOut) }

  $files = @(Get-ChildItem -Recurse -File $worldDir)
  $totalBytes = [long](($files | Measure-Object -Property Length -Sum).Sum)
  $meta = $null
  $metaPath = Join-Path $worldDir 'metadata.json'
  if (Test-Path $metaPath) { $meta = Get-Content $metaPath -Raw -Encoding UTF8 | ConvertFrom-Json }

  $previewPath = Join-Path $worldDir 'arnis_world_map.png'
  $previewExists = Test-Path $previewPath
  $previewBytes = 0
  $previewCopy = $null
  $legendCopy = $null
  if ($previewExists) {
    $previewBytes = (Get-Item $previewPath).Length
    $previewCopy = Join-Path $repo ('docs/verification/accept-' + $sid + '.png')
    Copy-Item -Path $previewPath -Destination $previewCopy -Force
  }

  $verifyJson = Join-Path $repo ('_tmp_acceptance/reports/verify-' + $sid + '-' + $Tag + '.json')
  $verifyPng = Join-Path $repo ('_tmp_acceptance/reports/verify-' + $sid + '-' + $Tag + '-map.png')
  $verifyLog = Join-Path $repo ('_tmp_acceptance/logs/verify-' + $sid + '-' + $Tag + '.log')
  $verifyExit = $null
  $verifySeconds = $null
  $verify = $null
  if (-not $SkipVerify) {
    $pyOut = @()
    $vsw = [System.Diagnostics.Stopwatch]::StartNew()
    & $python 'docs/verification/acceptance/scripts/verify_world.py' --world $worldDir --out-json $verifyJson --out-png $verifyPng --label ($s.label + ' [' + $Tag + ']') 2>&1 | ForEach-Object { Write-Host $_; $pyOut += $_ }
    $verifyExit = $LASTEXITCODE
    $vsw.Stop()
    $verifySeconds = [math]::Round($vsw.Elapsed.TotalSeconds, 1)
    $pyOut | Set-Content -Path $verifyLog -Encoding UTF8
    if (Test-Path $verifyJson) { $verify = Get-Content $verifyJson -Raw -Encoding UTF8 | ConvertFrom-Json }
    if (Test-Path $verifyPng) {
      # verifier-rendered map with a block-family legend panel (board asked for legend PNGs)
      $legendCopy = Join-Path $repo ('docs/verification/accept-' + $sid + '-legend.png')
      Copy-Item -Path $verifyPng -Destination $legendCopy -Force
    }
  }

  # scene-level landmark probes (top-surface block at OSM landmarks + transects)
  $probeCfg = Join-Path $repo ('docs/verification/acceptance/probes/' + $sid + '.json')
  $probeJson = Join-Path $repo ('_tmp_acceptance/reports/probes-' + $sid + '-' + $Tag + '.json')
  $probeLog = Join-Path $repo ('_tmp_acceptance/logs/probes-' + $sid + '-' + $Tag + '.log')
  $probeExit = $null
  $probeSeconds = $null
  if ((-not $SkipVerify) -and (Test-Path $probeCfg)) {
    $probeOut = @()
    $psw = [System.Diagnostics.Stopwatch]::StartNew()
    & $python 'docs/verification/acceptance/scripts/scene_probes.py' --world $worldDir --probes $probeCfg --out-json $probeJson --label $sid 2>&1 | ForEach-Object { Write-Host $_; $probeOut += $_ }
    $probeExit = $LASTEXITCODE
    $psw.Stop()
    $probeSeconds = [math]::Round($psw.Elapsed.TotalSeconds, 1)
    $probeOut | Set-Content -Path $probeLog -Encoding UTF8
  }
  if ($null -ne $verify -and $verify.chunk_errors -gt 0) { Write-Host ('WARNING: ' + $verify.chunk_errors + ' chunk parse errors') }

  $criteriaResults = Invoke-Criteria $verify $previewPath $s.criteria
  $allCriteriaPass = (@($criteriaResults | Where-Object { -not $_.pass }).Count -eq 0)
  $passed = ($exitCode -eq 0) -and $allCriteriaPass

  $results += [pscustomobject]@{
    id = $sid
    label = $s.label
    bbox = $s.bbox
    scale = [double]$s.scale
    cliArgs = ($cliArgs -join ' ')
    exitCode = $exitCode
    generationSeconds = $genSeconds
    worldDir = $worldDir
    worldFileCount = $files.Count
    worldBytes = $totalBytes
    metadata = $meta
    preview = [pscustomobject]@{ path = $previewPath; exists = [bool]$previewExists; bytes = [long]$previewBytes; copiedTo = ($(if ($previewExists) { $previewCopy } else { $null })); legendCopiedTo = $legendCopy }
    probes = [pscustomobject]@{ jsonPath = ($(if (Test-Path $probeJson) { $probeJson } else { $null })); exitCode = $probeExit; seconds = $probeSeconds }
    verify = [pscustomobject]@{
      jsonPath = $verifyJson; exitCode = $verifyExit; seconds = $verifySeconds;
      dataVersion = ($(if ($null -ne $verify) { $verify.level_dat.DataVersion } else { $null }));
      versionName = ($(if ($null -ne $verify) { $verify.level_dat.version_name } else { $null }));
      chunkCount = ($(if ($null -ne $verify) { $verify.chunk_count } else { $null }));
      columnCount = ($(if ($null -ne $verify) { $verify.column_count } else { $null }));
      chunkErrors = ($(if ($null -ne $verify) { $verify.chunk_errors } else { $null }));
      totalNonAirBlocks = ($(if ($null -ne $verify) { $verify.total_non_air_blocks } else { $null }));
      families = ($(if ($null -ne $verify) { $verify.families } else { $null }))
    }
    criteria = $criteriaResults
    passed = [bool]$passed
  }
}

$run = [pscustomobject]@{
  tag = $Tag
  generatedAt = (Get-Date).ToString('yyyy-MM-dd HH:mm:ss zzz')
  environment = [pscustomobject]@{
    repo = $repo
    gitHead = $gitHead
    gitDirtyCount = $gitDirtyCount
    exe = [pscustomobject]@{ path = $fullExe; sha256 = $exeSha; sizeBytes = $exeItem.Length; lastWriteTime = $exeItem.LastWriteTime.ToString('yyyy-MM-dd HH:mm:ss') }
    python = $python
    buildSkipped = [bool]$SkipBuild
    verifySkipped = [bool]$SkipVerify
  }
  scenes = $results
}
$runJson = Join-Path $repo ('_tmp_acceptance/reports/acceptance-run-' + $Tag + '.json')
$run | ConvertTo-Json -Depth 12 | Set-Content -Path $runJson -Encoding UTF8

Write-Host ''
Write-Host '== ACCEPTANCE SUMMARY =='
foreach ($r in $results) {
  $mb = [math]::Round($r.worldBytes / 1MB, 1)
  $verdict = $(if ($r.passed) { 'PASS' } else { 'FAIL' })
  Write-Host ('[' + $verdict + '] ' + $r.id + ' | gen ' + $r.generationSeconds + ' s | world ' + $mb + ' MB (' + $r.worldFileCount + ' files) | DataVersion ' + $r.verify.dataVersion + ' | chunks ' + $r.verify.chunkCount + ' | columns ' + $r.verify.columnCount + ' | preview ' + $(if ($r.preview.exists) { 'yes' } else { 'MISSING' }))
  foreach ($c in $r.criteria) {
    $mark = $(if ($c.pass) { 'ok  ' } else { 'FAIL' })
    Write-Host ('    ' + $mark + ' ' + $c.metric + ' ' + $c.op + ' ' + $c.expected + ' observed ' + $c.observed)
  }
}
$allPassed = (@($results | Where-Object { -not $_.passed }).Count -eq 0)
Write-Host ('OVERALL: ' + $(if ($allPassed) { 'PASS' } else { 'FAIL' }))
Write-Host ('Run JSON: ' + $runJson)

$reportBuilder = Join-Path $repo 'docs/verification/acceptance/scripts/report_builder.py'
if (Test-Path $reportBuilder) {
  $mdOut = Join-Path $repo ('_tmp_acceptance/reports/acceptance-summary-' + $Tag + '.md')
  & $python $reportBuilder --scenes 'docs/verification/acceptance/scenes.json' --run $runJson --out $mdOut
  Write-Host ('Summary markdown: ' + $mdOut)
}

if (-not $allPassed) {
  throw 'acceptance criteria failed (see per-scene summary above and the acceptance run JSON)'
}
