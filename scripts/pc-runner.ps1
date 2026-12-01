# GitHub Actions runners on this PC for the Tests workflow (test.yml): the unit
# and fake-game e2e jobs of this repo's own runs land here when the runners
# are up and free, and on GitHub's runners otherwise. See "Runners on the PC"
# in DEVELOPING.md.
#
#   pc-runner install    download GitHub's runner, register -Count runners
#                        (labels self-hosted, woke-pc) and start them
#   pc-runner start      start the runners and the heartbeat (below normal
#                        priority, so the game comes first)
#   pc-runner stop       stop them; runs go back to GitHub's runners
#   pc-runner status     what is running, and the last heartbeat
#   pc-runner uninstall  stop, unregister and delete the runners
#   pc-runner -AtLogon   with install or start: also start them at logon
#                        (a scheduled task for this user, no admin)
#   pc-runner -PauseWhilePlaying on|off   with install or start: no new runs
#                        while Path of Exile is open (default off: runs keep
#                        coming, at below-normal priority)
#
# The heartbeat sets the repo variable WOKE_PC_SEEN every 2 minutes while a
# runner is up; test.yml sends a run here only when it is under 150 s old.
# WOKE_PC_SLOTS tells test.yml how many runners there are. install copies
# this script into the runners' folder, and the logon task and heartbeat run
# that copy, so a deleted worktree never breaks them.
param(
  [Parameter(Position = 0)][string]$Command = 'status',
  [int]$Count = 2,
  [string]$Dir = 'E:\Git\woke\pc-runner',
  [switch]$AtLogon,
  [switch]$Now,
  [ValidateSet('', 'on', 'off')][string]$PauseWhilePlaying = ''
)

$ErrorActionPreference = 'Continue'
$Slug = 'guybnd/woke-poe-trade'
$Label = 'woke-pc'
$TaskName = 'woke-pc-runner'
$Self = $MyInvocation.MyCommand.Path
$Kept = Join-Path $Dir 'pc-runner.ps1'
$PauseFlag = Join-Path $Dir 'pause-while-playing'

function Say ($msg) { Write-Host "pc-runner: $msg" }
function Fail ($msg) { Say $msg; exit 1 }

function Get-RunnerDirs { if (Test-Path $Dir) { Get-ChildItem $Dir -Directory | Where-Object { Test-Path (Join-Path $_.FullName 'config.cmd') } } }

function Get-Listeners {
  Get-CimInstance Win32_Process -Filter "Name = 'Runner.Listener.exe'" -ErrorAction SilentlyContinue |
    Where-Object { $_.ExecutablePath -and $_.ExecutablePath.StartsWith($Dir.TrimEnd('\') + '\',[StringComparison]::OrdinalIgnoreCase) }
}

function Get-Heartbeats {
  Get-CimInstance Win32_Process -Filter "Name = 'powershell.exe'" -ErrorAction SilentlyContinue |
    Where-Object { $_.CommandLine -like '*pc-runner.ps1*heartbeat*' }
}

function Set-Seen ([string]$value) {
  & gh variable set WOKE_PC_SEEN -R $Slug --body $value 2>&1 | Out-Null
  return $LASTEXITCODE -eq 0
}

function Install-Runners {
  if (Get-RunnerDirs) { Fail "runners already in $Dir (uninstall first)" }
  New-Item -ItemType Directory -Force $Dir | Out-Null
  # GitHub's own runner, the latest release, checked against the SHA-256 in
  # its release notes.
  $rel = & gh api repos/actions/runner/releases/latest | ConvertFrom-Json
  if (-not $rel) { Fail 'could not read the runner release' }
  $v = $rel.tag_name.TrimStart('v')
  $zipName = "actions-runner-win-x64-$v.zip"
  $asset = $rel.assets | Where-Object { $_.name -eq $zipName }
  if (-not $asset) { Fail "no $zipName in release $v" }
  $m = [regex]::Match($rel.body, "$([regex]::Escape($zipName))\s*<!-- BEGIN SHA win-x64 -->([0-9a-f]{64})")
  if (-not $m.Success) { $m = [regex]::Match($rel.body, '<!-- BEGIN SHA win-x64 -->([0-9a-f]{64})') }
  if (-not $m.Success) { Fail 'no SHA-256 for the Windows runner in the release notes' }
  $zip = Join-Path $Dir $zipName
  Say "downloading $zipName ($([math]::Round($asset.size / 1MB)) MB)"
  Invoke-WebRequest -Uri $asset.browser_download_url -OutFile $zip -UseBasicParsing
  $hash = (Get-FileHash $zip -Algorithm SHA256).Hash.ToLower()
  if ($hash -ne $m.Groups[1].Value) { Remove-Item $zip; Fail "checksum mismatch ($hash)" }

  # Git's bash first on the runner's PATH: System32\bash.exe is WSL's.
  $gitBin = 'C:\Program Files\Git\bin'
  if (-not (Test-Path (Join-Path $gitBin 'bash.exe'))) { Fail "no Git bash in $gitBin" }

  for ($i = 1; $i -le $Count; $i++) {
    $rd = Join-Path $Dir "$i"
    Expand-Archive $zip -DestinationPath $rd -Force
    $token = (& gh api -X POST "repos/$Slug/actions/runners/registration-token" --jq .token)
    if (-not $token) { Fail 'could not get a registration token (gh needs admin on the repo)' }
    Push-Location $rd
    & .\config.cmd --unattended --url "https://github.com/$Slug" --token $token --name "$Label-$env:COMPUTERNAME-$i" --labels $Label --work _work --replace
    $ok = $LASTEXITCODE -eq 0
    Pop-Location
    if (-not $ok) { Fail "runner $i did not register" }
    Set-Content -Path (Join-Path $rd '.path') -Value "$gitBin;$env:PATH" -Encoding ascii
    # The workspace path is long (<runner>\_work\woke-poe-trade\woke-poe-trade)
    # and the repo has 214-character paths: Git needs long paths on.
    Set-Content -Path (Join-Path $rd '.env') -Value "GIT_CONFIG_COUNT=1`nGIT_CONFIG_KEY_0=core.longpaths`nGIT_CONFIG_VALUE_0=true" -Encoding ascii
  }
  Remove-Item $zip
  & gh variable set WOKE_PC_SLOTS -R $Slug --body "$Count" 2>&1 | Out-Null
  Say "$Count runners registered in $Dir"
  Start-Runners
}

function Start-Runners {
  # The copy the heartbeat and the logon task run.
  if ($Self -ne $Kept) { Copy-Item $Self $Kept -Force }
  if ($PauseWhilePlaying -eq 'on') { Set-Content $PauseFlag '' } elseif ($PauseWhilePlaying -eq 'off') { Remove-Item $PauseFlag -ErrorAction SilentlyContinue }
  $dirs = @(Get-RunnerDirs)
  if (-not $dirs.Count) { Fail "no runners in $Dir (run install)" }
  $up = @(Get-Listeners | ForEach-Object { Split-Path (Split-Path $_.ExecutablePath) })
  foreach ($d in $dirs) {
    if ($up -contains $d.FullName) { continue }
    # Below normal: the jobs (node, Chromium) inherit it, so the game comes first.
    $p = Start-Process -FilePath (Join-Path $d.FullName 'run.cmd') -WorkingDirectory $d.FullName -WindowStyle Hidden -PassThru
    Start-Sleep -Milliseconds 300
    try { $p.PriorityClass = 'BelowNormal' } catch {}
  }
  # The listener is a child of run.cmd; set it too once it's there.
  Start-Sleep -Seconds 3
  foreach ($l in Get-Listeners) { try { (Get-Process -Id $l.ProcessId).PriorityClass = 'BelowNormal' } catch {} }
  if (-not (Get-Heartbeats)) {
    Start-Process powershell.exe -ArgumentList '-NoProfile', '-ExecutionPolicy', 'Bypass', '-WindowStyle', 'Hidden', '-File', "`"$Kept`"", 'heartbeat', '-Dir', "`"$Dir`"" -WindowStyle Hidden
  }
  if ($AtLogon) { Register-Logon }
  Say "started $($dirs.Count) runners"
}

function Stop-Runners ([switch]$Now) {
  foreach ($h in Get-Heartbeats) { Stop-Process -Id $h.ProcessId -Force -ErrorAction SilentlyContinue }
  # A cleared heartbeat sends nothing new to the PC.
  if (Set-Seen '0') { Say 'heartbeat cleared: new runs use GitHub''s runners' }
  # Jobs already sent here would wait for these runners for hours: let them
  # finish first (up to 15 minutes).
  if (-not $Now) {
    $names = @(Get-RunnerDirs | ForEach-Object { "$Label-$env:COMPUTERNAME-$($_.Name)" })
    $until = (Get-Date).AddMinutes(15)
    while ((Get-Date) -lt $until) {
      $busy = @(& gh api "repos/$Slug/actions/runners" --jq '.runners[] | select(.busy) | .name' 2>$null | Where-Object { $names -contains $_ })
      # Plus jobs queued for the label that no runner has picked up yet.
      $queued = 0
      foreach ($id in @(& gh api "repos/$Slug/actions/workflows/test.yml/runs?status=queued&per_page=100" --jq '.workflow_runs[].id' 2>$null) + @(& gh api "repos/$Slug/actions/workflows/test.yml/runs?status=in_progress&per_page=100" --jq '.workflow_runs[].id' 2>$null)) {
        # Filtered here: PowerShell 5.1 drops the quotes a jq filter would need.
        $jobs = (& gh api "repos/$Slug/actions/runs/$id/jobs?per_page=100" 2>$null | Out-String | ConvertFrom-Json).jobs
        $queued += @($jobs | Where-Object { $_.status -eq 'queued' -and $_.labels -contains $Label }).Count
      }
      if (-not $busy.Count -and -not $queued) { break }
      Say "waiting for $($busy.Count) running and $queued queued jobs (-Now to skip)"
      Start-Sleep -Seconds 20
    }
  }
  foreach ($l in Get-Listeners) {
    # The listener's whole tree: run.cmd, the worker and its job.
    & taskkill /PID $l.ProcessId /T /F 2>&1 | Out-Null
  }
  Get-CimInstance Win32_Process -Filter "Name = 'cmd.exe'" -ErrorAction SilentlyContinue |
    Where-Object { $_.CommandLine -and $_.CommandLine.Contains($Dir) -and $_.CommandLine -like '*run.cmd*' } |
    ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }
  Say 'stopped'
}

function Invoke-Heartbeat {
  # Never exits on its own: a listener restarting (self-update) is briefly
  # gone, and the heartbeat picks up again once it's back.
  while ($true) {
    $playing = (Test-Path $PauseFlag) -and (Get-Process -Name 'PathOfExile*' -ErrorAction SilentlyContinue)
    if ((Get-Listeners) -and -not $playing) { [void](Set-Seen ([string][DateTimeOffset]::UtcNow.ToUnixTimeSeconds())) }
    else { [void](Set-Seen '0') }
    Start-Sleep -Seconds 120
  }
}

function Register-Logon {
  $action = New-ScheduledTaskAction -Execute 'powershell.exe' -Argument "-NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File `"$Kept`" start -Dir `"$Dir`""
  $trigger = New-ScheduledTaskTrigger -AtLogOn -User $env:USERNAME
  Register-ScheduledTask -TaskName $TaskName -Action $action -Trigger $trigger -Force | Out-Null
  Say "starts at logon (scheduled task $TaskName)"
}

function Uninstall-Runners {
  Stop-Runners -Now:$false
  foreach ($d in Get-RunnerDirs) {
    $token = (& gh api -X POST "repos/$Slug/actions/runners/remove-token" --jq .token)
    Push-Location $d.FullName
    & .\config.cmd remove --token $token
    Pop-Location
    Remove-Item -Recurse -Force $d.FullName
  }
  Unregister-ScheduledTask -TaskName $TaskName -Confirm:$false -ErrorAction SilentlyContinue
  & gh variable delete WOKE_PC_SLOTS -R $Slug 2>&1 | Out-Null
  & gh variable delete WOKE_PC_SEEN -R $Slug 2>&1 | Out-Null
  Say 'runners removed'
}

function Show-Status {
  $dirs = @(Get-RunnerDirs)
  $up = @(Get-Listeners)
  Say "$($dirs.Count) runners installed in $Dir, $($up.Count) running, heartbeat $(if (Get-Heartbeats) { 'on' } else { 'off' }), pause while playing $(if (Test-Path $PauseFlag) { 'on' } else { 'off' })"
  $seen = (& gh variable get WOKE_PC_SEEN -R $Slug 2>$null)
  if ($seen -and $seen -ne '0') { Say "last heartbeat $([DateTimeOffset]::UtcNow.ToUnixTimeSeconds() - [long]$seen) s ago" }
  foreach ($r in (& gh api "repos/$Slug/actions/runners" 2>$null | Out-String | ConvertFrom-Json).runners) {
    Write-Host "  $($r.name): $($r.status)$(if ($r.busy) { ', busy' })"
  }
}

switch ($Command) {
  'install' { Install-Runners }
  'start' { Start-Runners }
  'stop' { Stop-Runners -Now:$Now }
  'status' { Show-Status }
  'uninstall' { Uninstall-Runners }
  'heartbeat' { Invoke-Heartbeat }
  default { Fail "unknown command '$Command' (install, start, stop, status, uninstall)" }
}
