# Runs a branch's checks without loading the PC while Path of Exile is open.
# See "Checks while playing" in DEVELOPING.md.
#
#   woke-check            auto: local if PoE is closed, cloud if it is open
#   woke-check local      lint, type checks, unit tests on this PC (low priority)
#   woke-check local -E2e also builds the overlay and runs the fake-game tests
#   woke-check local -Full runs every unit and fake-game test; without it, only
#                         those this branch's changes reach, as a pull request does
#   woke-check cloud      push the branch and wait for the Tests workflow on GitHub.
#                         Before there's a pull request it starts the workflow by
#                         hand, testing what the branch reaches; that commit's
#                         pull request then skips its own run. -Full runs everything.
#   woke-check -Rerun     reruns the failed jobs when this commit already failed
#
# WOKE_CHECKS=local or WOKE_CHECKS=cloud overrides the automatic choice.
# Run it from anywhere inside a clone or worktree of the repo.
param(
  [string]$Mode = '',
  [switch]$E2e,
  [switch]$Full,
  [switch]$Rerun,
  [int]$TimeoutMinutes = 60
)

# Native commands write progress to stderr; with 'Stop' Windows PowerShell 5.1
# turns that into errors. Exit codes are checked by hand instead.
$ErrorActionPreference = 'Continue'

$Slug = 'guybnd/woke-poe-trade'
$Workflow = 'test.yml'

function Say ($msg) { Write-Host "woke-check: $msg" }
function Fail ($msg) { Say $msg; exit 1 }

$Root = (& git rev-parse --show-toplevel 2>$null)
if ($LASTEXITCODE -ne 0 -or -not $Root) { Fail 'run this inside a clone of woke-poe-trade' }
$Root = $Root.Trim()

function Test-PoeRunning {
  # PathOfExile.exe, PathOfExileSteam.exe, PathOfExile_x64*.exe, the Epic and
  # Kakao builds, and PoE 2, which uses the same names.
  return [bool](Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.ProcessName -match '^PathOfExile' })
}

if (-not $Mode) { $Mode = $env:WOKE_CHECKS }
if (-not $Mode) { $Mode = 'auto' }
$Mode = $Mode.ToLower()
if ($Mode -eq 'auto') {
  if (Test-PoeRunning) {
    $Mode = 'cloud'
    Say 'Path of Exile is running, so the checks run on GitHub'
  } else {
    $Mode = 'local'
  }
}
if ($Mode -notin @('local', 'cloud')) { Fail "unknown mode '$Mode' (auto, local or cloud)" }

# ---------------------------------------------------------------- local

function Invoke-Local {
  # Children inherit this, so the checks give way to anything else running.
  try { (Get-Process -Id $PID).PriorityClass = 'BelowNormal' } catch {}

  # What this branch reaches (testing/tools/ci-scope.mjs), as a pull request
  # would: its commits since master and anything not committed yet.
  # PowerShell 5.1 unrolls one-item lists, so "all" is kept as flags.
  $unitAll = $true; $unitFiles = @()
  $e2eAll = $true; $e2eSpecs = @()
  if (-not $Full) {
    $branch = @(& git -C $Root diff --name-only origin/master...HEAD)
    # No origin/master here (another remote name, a shallow clone): everything.
    $traced = $LASTEXITCODE -eq 0
    $files = $branch + @(& git -C $Root diff --name-only HEAD) + @(& git -C $Root ls-files --others --exclude-standard)
    $files = @($files | Where-Object { $_ } | Sort-Object -Unique)
    if ($traced -and $files.Count) {
      # Master's spec map, so a change to it runs only the specs it touched.
      $baseScope = Join-Path ([IO.Path]::GetTempPath()) "woke-base-scope-$PID.json"
      $baseArgs = @()
      $baseJson = & git -C $Root show origin/master:testing/e2e/scope.json 2>$null
      if ($LASTEXITCODE -eq 0 -and $baseJson) { [IO.File]::WriteAllText($baseScope, ($baseJson -join "`n")); $baseArgs = @('--base', $baseScope) }
      $json = ($files -join "`n") | & node (Join-Path $Root 'testing\tools\ci-scope.mjs') @baseArgs
      Remove-Item $baseScope -ErrorAction SilentlyContinue
      if ($LASTEXITCODE -eq 0 -and $json) {
        $s = $json | ConvertFrom-Json
        if (-not ($s.unit -is [string] -and $s.unit -eq 'all')) { $unitAll = $false; $unitFiles = @($s.unit | Where-Object { $_ }) }
        if (-not ($s.e2e -is [string] -and $s.e2e -eq 'all')) { $e2eAll = $false; $e2eSpecs = @($s.e2e | Where-Object { $_ } | ForEach-Object { "e2e/$_" }) }
        # Deleted files can't be traced.
        if (@($unitFiles | Where-Object { -not (Test-Path (Join-Path (Join-Path $Root 'renderer') $_)) }).Count) { $unitAll = $true }
      }
    }
    Say "Unit tests: $(if ($unitAll) { 'all' } else { "the tests of $($unitFiles.Count) changed files" }); fake-game tests: $(if ($e2eAll) { 'all' } else { "$($e2eSpecs.Count) specs" }) (-Full for everything)"
  }
  $steps = @(
    @{ Name = 'Lint'; Dir = 'renderer'; Cmd = 'npm run lint' },
    @{ Name = 'Type check (app + tests)'; Dir = 'renderer'; Cmd = 'npm run typecheck:test' }
  )
  if ($unitAll) { $steps += @{ Name = 'Unit tests'; Dir = 'renderer'; Cmd = 'npm test' } }
  elseif ($unitFiles.Count) { $steps += @{ Name = 'Unit tests'; Dir = 'renderer'; Cmd = "npx vitest related --run $($unitFiles -join ' ')" } }
  $steps += @{ Name = 'Type check (main)'; Dir = 'main'; Cmd = 'npx tsc --noEmit' }
  if ($E2e -and ($e2eAll -or $e2eSpecs.Count)) {
    $only = if ($e2eAll) { '' } else { ' ' + ($e2eSpecs -join ' ') }
    $steps += @{ Name = 'Build the overlay'; Dir = 'renderer'; Cmd = 'npx vite build' }
    $steps += @{ Name = 'Fake-game tests'; Dir = 'testing'; Cmd = "npx playwright test --trace off$only" }
  }

  foreach ($dir in ($steps | ForEach-Object { $_.Dir } | Select-Object -Unique)) {
    if (-not (Test-Path (Join-Path $Root "$dir\node_modules"))) {
      Fail "$($dir) has no node_modules: run npm ci there first"
    }
  }

  $failed = @()
  foreach ($s in $steps) {
    Say "$($s.Name) (in $($s.Dir)): $($s.Cmd)"
    Push-Location (Join-Path $Root $s.Dir)
    & cmd /c $s.Cmd
    $code = $LASTEXITCODE
    Pop-Location
    if ($code -ne 0) { $failed += $s.Name }
  }

  if ($failed.Count) { Fail "failed: $($failed -join ', ')" }
  Say 'all local checks passed'
  exit 0
}

# ---------------------------------------------------------------- cloud

function Invoke-Gh {
  # gh with the fork named every time: in clones of a fork, gh defaults to upstream.
  $out = & gh.exe @args --repo $Slug
  return @{ Code = $LASTEXITCODE; Out = ($out -join "`n") }
}

function Find-Runs ($branch, $sha) {
  $r = Invoke-Gh run list --workflow $Workflow --branch $branch --limit 30 --json 'databaseId,event,status,conclusion,headSha,createdAt,url'
  if ($r.Code -ne 0 -or -not $r.Out) { return @() }
  return @(($r.Out | ConvertFrom-Json) | Where-Object { $_.headSha -eq $sha } | Sort-Object createdAt -Descending)
}

function Invoke-Cloud {
  $branch = (& git -C $Root rev-parse --abbrev-ref HEAD).Trim()
  if ($branch -eq 'HEAD') { Fail 'detached HEAD: check out a branch first' }
  if ($branch -in @('master', 'main')) { Fail "won't push $($branch): use a branch" }

  $dirty = & git -C $Root status --porcelain --untracked-files=no
  if ($dirty) { Fail "uncommitted changes would not be checked: commit them first`n$($dirty -join "`n")" }
  $untracked = @(& git -C $Root status --porcelain --untracked-files=normal | Where-Object { $_ -like '`?`? *' })
  if ($untracked.Count) { Say "note: $($untracked.Count) untracked file(s) are not part of the check" }

  $sha = (& git -C $Root rev-parse HEAD).Trim()

  # Push, retrying network errors. A rejected push (the remote moved) is not retried.
  # No sign-in prompts: nobody sees them while the game is up, so fail instead.
  $env:GIT_TERMINAL_PROMPT = '0'
  $env:GCM_INTERACTIVE = 'never'
  $pushed = $false
  foreach ($try in 1..4) {
    $out = & git -C $Root push -u origin $branch 2>&1
    if ($LASTEXITCODE -eq 0) { $pushed = $true; break }
    $text = $out -join "`n"
    if ($text -match 'rejected|non-fast-forward|fetch first') { Fail "push rejected, pull or rebase first:`n$text" }
    if ($try -lt 4) { $wait = [math]::Pow(2, $try); Say "push failed (try $try), retrying in $wait s"; Start-Sleep -Seconds $wait }
    else { Fail "push failed:`n$text" }
  }
  Say "pushed $branch at $($sha.Substring(0, 8))"

  # Pull requests run the workflow on every push. Without one, start it by hand.
  # A failed lookup is not "no PR": that would start a second full run.
  $pr = Invoke-Gh pr list --head $branch --state open --json 'number,url'
  if ($pr.Code -ne 0) { Start-Sleep -Seconds 5; $pr = Invoke-Gh pr list --head $branch --state open --json 'number,url' }
  if ($pr.Code -ne 0) { Fail "couldn't list PRs:`n$($pr.Out)" }
  # The extra parentheses unroll the array: PS 5.1's ConvertFrom-Json returns it whole.
  $prs = @()
  if ($pr.Out) { $prs = @(($pr.Out | ConvertFrom-Json)) }
  if ($prs.Count) { Say "PR: $($prs[0].url)" }

  $run = $null
  if ($Rerun) {
    $last = Find-Runs $branch $sha | Select-Object -First 1
    if ($last -and $last.status -eq 'completed' -and $last.conclusion -ne 'success') {
      # A cancelled run starts over: its other jobs would go back to the machine
      # that was picked for them, which may be the one that went down.
      $how = @('run', 'rerun', $last.databaseId)
      if ($last.conclusion -ne 'cancelled') { $how += '--failed' }
      $r = Invoke-Gh @how
      if ($r.Code -ne 0) { Fail "couldn't rerun $($last.url):`n$($r.Out)" }
      Say "rerunning $($last.url)"
      # Wait for the run to leave "completed", or the old result would be read back.
      foreach ($i in 1..12) {
        Start-Sleep -Seconds 10
        $v = Invoke-Gh run view $last.databaseId --json 'status'
        if ($v.Code -eq 0 -and $v.Out -and ($v.Out | ConvertFrom-Json).status -ne 'completed') { break }
      }
      $run = $last
    }
  }

  # A PR with merge conflicts gets no pull_request run, and a push that changed
  # nothing starts none: after a while, start one by hand there too.
  $dispatched = $false
  $start = Get-Date
  $deadline = $start.AddMinutes(4)
  while (-not $run) {
    $runs = Find-Runs $branch $sha
    $run = $runs | Where-Object { $_.status -ne 'completed' -or $_.conclusion -ne 'cancelled' } | Select-Object -First 1
    if ($run) { break }
    if (-not $dispatched -and (-not $prs.Count -or (Get-Date) -gt $start.AddSeconds(75))) {
      $fields = @()
      if ($Full) { $fields = @('-f', 'full=true') }
      $d = Invoke-Gh workflow run $Workflow --ref $branch @fields
      if ($d.Code -ne 0) { Fail "couldn't start the $Workflow workflow:`n$($d.Out)" }
      $dispatched = $true
      Say "no PR run for this commit, so the workflow was started by hand ($(if ($Full) { 'every test' } else { 'what this branch reaches, as a PR would' }))"
    }
    if ((Get-Date) -gt $deadline) { Fail "no $Workflow run showed up for $($sha.Substring(0, 8)) in 4 minutes" }
    Start-Sleep -Seconds 15
  }
  if ($run.status -eq 'completed' -and -not $Rerun) { Say "this commit was already checked at $($run.createdAt) (-Rerun retries a failure)" }
  Say "run: $($run.url)"

  # Poll gently and print only what changed.
  $seen = @{}
  $deadline = (Get-Date).AddMinutes($TimeoutMinutes)
  while ($true) {
    $v = Invoke-Gh run view $run.databaseId --json 'status,conclusion,jobs'
    if ($v.Code -eq 0 -and $v.Out) {
      $info = $v.Out | ConvertFrom-Json
      foreach ($j in $info.jobs) {
        $state = if ($j.status -eq 'completed') { $j.conclusion } else { $j.status }
        if ($seen[$j.name] -ne $state) { $seen[$j.name] = $state; Say "  $($j.name): $state" }
      }
      if ($info.status -eq 'completed') { break }
    }
    if ((Get-Date) -gt $deadline) { Fail "still running after $TimeoutMinutes minutes: $($run.url)" }
    Start-Sleep -Seconds 30
  }

  switch ($info.conclusion) {
    'success' { Say "all cloud checks passed: $($run.url)"; exit 0 }
    'cancelled' { Say "the run was cancelled, usually by a newer push to the branch: $($run.url)"; exit 2 }
    default {
      Say "checks failed ($($info.conclusion)): $($run.url)"
      $log = & gh.exe run view $run.databaseId --repo $Slug --log-failed
      if ($log) { $log | Select-Object -Last 150 | ForEach-Object { Write-Host $_ } }
      exit 1
    }
  }
}

if ($Mode -eq 'local') { Invoke-Local } else { Invoke-Cloud }
