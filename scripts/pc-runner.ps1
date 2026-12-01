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
#
# The heartbeat sets the repo variable WOKE_PC_SEEN every 2 minutes while a
# runner is up; test.yml sends a run here only when it is under 5 minutes
# old. WOKE_PC_SLOTS tells test.yml how many runners there are.
param(
  [Parameter(Position = 0)][string]$Command = 'status',
  [int]$Count = 2,
  [string]$Dir = 'E:\Git\woke\pc-runner',
  [switch]$AtLogon
)

$ErrorActionPreference = 'Continue'
$Slug = 'guybnd/woke-poe-trade'
$Label = 'woke-pc'
$TaskName = 'woke-pc-runner'
$Self = $MyInvocation.MyCommand.Path

function Say ($msg) { Write-Host "pc-runner: $msg" }
function Fail ($msg) { Say $msg; exit 1 }

function Get-RunnerDirs { if (Test-Path $Dir) { Get-ChildItem $Dir -Directory | Where-Object { Test-Path (Join-Path $_.FullName 'config.cmd') } } }

function Get-Listeners {
  Get-CimInstance Win32_Process -Filter "Name = 'Runner.Listener.exe'" -ErrorAction SilentlyContinue |
    Where-Object { $_.ExecutablePath -and $_.ExecutablePath.StartsWith($Dir, [StringComparison]::OrdinalIgnoreCase) }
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
  }
  Remove-Item $zip
  & gh variable set WOKE_PC_SLOTS -R $Slug --body "$Count" 2>&1 | Out-Null
  Say "$Count runners registered in $Dir"
  Start-Runners
}

function Start-Runners {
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
    Start-Process powershell.exe -ArgumentList '-NoProfile', '-ExecutionPolicy', 'Bypass', '-WindowStyle', 'Hidden', '-File', "`"$Self`"", 'heartbeat', '-Dir', "`"$Dir`"" -WindowStyle Hidden
  }
  if ($AtLogon) { Register-Logon }
  Say "started $($dirs.Count) runners"
}

function Stop-Runners {
  foreach ($h in Get-Heartbeats) { Stop-Process -Id $h.ProcessId -Force -ErrorAction SilentlyContinue }
  # An old heartbeat sends nothing to the PC from now on.
  if (Set-Seen '0') { Say 'heartbeat cleared: new runs use GitHub''s runners' }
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
  while ($true) {
    if (Get-Listeners) { [void](Set-Seen ([string][DateTimeOffset]::UtcNow.ToUnixTimeSeconds())) }
    else { [void](Set-Seen '0'); exit 0 }
    Start-Sleep -Seconds 120
  }
}

function Register-Logon {
  $action = New-ScheduledTaskAction -Execute 'powershell.exe' -Argument "-NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File `"$Self`" start -Dir `"$Dir`""
  $trigger = New-ScheduledTaskTrigger -AtLogOn -User $env:USERNAME
  Register-ScheduledTask -TaskName $TaskName -Action $action -Trigger $trigger -Force | Out-Null
  Say "starts at logon (scheduled task $TaskName)"
}

function Uninstall-Runners {
  Stop-Runners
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
  Say "$($dirs.Count) runners installed in $Dir, $($up.Count) running, heartbeat $(if (Get-Heartbeats) { 'on' } else { 'off' })"
  $seen = (& gh variable get WOKE_PC_SEEN -R $Slug 2>$null)
  if ($seen -and $seen -ne '0') { Say "last heartbeat $([DateTimeOffset]::UtcNow.ToUnixTimeSeconds() - [long]$seen) s ago" }
  & gh api "repos/$Slug/actions/runners" --jq '.runners[] | "  \(.name): \(.status)\(if .busy then ", busy" else "" end)"' 2>$null
}

switch ($Command) {
  'install' { Install-Runners }
  'start' { Start-Runners }
  'stop' { Stop-Runners }
  'status' { Show-Status }
  'uninstall' { Uninstall-Runners }
  'heartbeat' { Invoke-Heartbeat }
  default { Fail "unknown command '$Command' (install, start, stop, status, uninstall)" }
}
