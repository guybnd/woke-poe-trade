# Runs the app in dev mode (Vite hot reload + Electron) from a dedicated clone.
# See "Dev preview" in DEVELOPING.md. Install: copy woke-dev.cmd and this file
# next to the clone, so that switching branches never touches the running script.
#
#   woke-dev                restart on the current branch
#   woke-dev <branch>       switch to the branch (fetched from origin) and restart
#   woke-dev status         show what is running
#   woke-dev stop           stop the dev copy
#   woke-dev packaged       stop the dev copy and start the packaged build
param([string]$Target = '')

$ErrorActionPreference = 'Stop'

$Root = $PSScriptRoot
$Repo = Join-Path $Root 'woke-poe-trade-dev'
$MainClone = Join-Path $Root 'woke-poe-trade'
$PackagedExe = Join-Path $Root 'woke-poe-trade-build\main\dist\win-unpacked\Woke PoE Trade.exe'
$State = Join-Path $Root '.woke-dev'
$VitePort = 5173
$HostPort = 8584
$DebugPort = 9333
# Other builds of the app that hold the same hotkeys and data folder.
$OtherBuilds = @('Woke PoE Trade.exe', 'Woke-Tauri-Test.exe')

function Fail ($msg) { Write-Host "woke-dev: $msg"; exit 1 }

function Git {
  $line = 'git -C "' + $Repo + '" ' + ($args -join ' ') + ' 2>&1'
  $out = & cmd /c $line
  if ($LASTEXITCODE -ne 0) { throw "git $($args -join ' ') failed:`n$($out -join "`n")" }
  return $out
}

function GitOk {
  $line = 'git -C "' + $Repo + '" ' + ($args -join ' ') + ' >nul 2>&1'
  & cmd /c $line
  return $LASTEXITCODE -eq 0
}

function Listener ($port) {
  $conn = Get-NetTCPConnection -LocalPort $port -State Listen -ErrorAction SilentlyContinue | Select-Object -First 1
  if ($conn) { return $conn.OwningProcess }
  return $null
}

function Find-Electrons {
  # Dev Electrons of any clone of this repo, started as `electron .`. Matching on
  # both keeps other Electron apps and test scripts run with this Electron safe.
  Get-CimInstance Win32_Process -Filter "Name='electron.exe'" |
    Where-Object { $_.ExecutablePath -like '*woke-poe-trade*\main\node_modules\electron\*' -and $_.CommandLine -match '\s\.$' }
}

# The cmd.exe launchers Start-Dev made (they redirect into this script's
# logs), still running even when their pid file points elsewhere: an Electron
# that exited can leave its launcher and `node build\script.mjs` behind, which
# keep main.log open and make the next start fail.
function Find-Launchers ([string[]]$Logs = @('main.log', 'vite.log')) {
  $paths = $Logs | ForEach-Object { Join-Path $State $_ }
  Get-CimInstance Win32_Process -Filter "Name='cmd.exe'" |
    Where-Object { $cmd = $_.CommandLine; $cmd -and ($paths | Where-Object { $cmd.IndexOf($_, [StringComparison]::OrdinalIgnoreCase) -ge 0 }) }
}

function Kill-Tree ($procId) {
  & cmd /c "taskkill /T /F /PID $procId >nul 2>&1"
}

function Stop-Dev {
  foreach ($name in 'vite', 'main') {
    $pidFile = Join-Path $State "$name.pid"
    if (Test-Path $pidFile) {
      # A stale pid may now belong to anything (the follower included): only
      # kill a launcher this script made.
      $id = [int](Get-Content $pidFile)
      $proc = Get-CimInstance Win32_Process -Filter "ProcessId=$id" -ErrorAction SilentlyContinue
      if ($proc -and $proc.CommandLine -like "*$State*") { Kill-Tree $id }
      Remove-Item $pidFile -Force
    }
  }
  foreach ($proc in @(Find-Launchers)) { Kill-Tree $proc.ProcessId }
  foreach ($proc in @(Find-Electrons)) {
    # The watcher restarts Electron on a rebuild, so it has to go too.
    $parent = Get-CimInstance Win32_Process -Filter "ProcessId=$($proc.ParentProcessId)"
    if ($parent -and $parent.CommandLine -like '*build?script.mjs*') { Kill-Tree $parent.ProcessId }
    Kill-Tree $proc.ProcessId
  }
  $holder = Listener $VitePort
  if ($holder) {
    $proc = Get-CimInstance Win32_Process -Filter "ProcessId=$holder"
    if ($proc.CommandLine -like '*woke-poe-trade*' -or $proc.CommandLine -like '*vite*') {
      Kill-Tree $holder
    } else {
      Fail "port $VitePort is held by process $holder ($($proc.Name)), which does not look like this app. Stop it and run again."
    }
  }
  # A dying process keeps its port for a moment, and the next start would take
  # that for the new one being up.
  $deadline = (Get-Date).AddSeconds(10)
  while (((Listener $VitePort) -or (Listener $HostPort)) -and (Get-Date) -lt $deadline) {
    Start-Sleep -Milliseconds 200
  }
}

# Vite answering, not just its port open: Electron loads the page right away.
function Vite-Answers {
  try {
    $response = Invoke-WebRequest -Uri "http://localhost:$VitePort/" -UseBasicParsing -TimeoutSec 2
    return $response.StatusCode -eq 200
  } catch {
    return $false
  }
}

# The overlay's page address over the debug port, or $null if it can't be read.
function Overlay-Page {
  try {
    $pages = Invoke-RestMethod -Uri "http://127.0.0.1:$DebugPort/json/list" -TimeoutSec 2
  } catch {
    return $null
  }
  # The setup window is the same page with #setup; it says nothing about the overlay.
  $found = @($pages | Where-Object { $_.type -eq 'page' -and $_.url -notlike 'devtools://*' -and $_.url -notlike '*#setup' })
  $good = @($found | Where-Object { $_.url -like "http://localhost:$VitePort/*" })
  if ($good.Count -gt 0) { return $good[0].url }
  if ($found.Count -gt 0) { return $found[0].url }
  return $null
}

function Page-Loaded ($url) {
  return $url -like "http://localhost:$VitePort/*"
}

function Stop-OtherBuilds {
  foreach ($exe in $OtherBuilds) {
    Get-CimInstance Win32_Process -Filter "Name='$exe'" | ForEach-Object {
      Write-Host "Stopping $exe (process $($_.ProcessId))"
      Kill-Tree $_.ProcessId
    }
  }
}

function Start-Detached ($commandLine, $dir) {
  # Started through WMI so the process outlives the shell or session that ran
  # this script (a plain child dies with a Claude session), with a clean
  # environment (no ELECTRON_RUN_AS_NODE from a parent Electron app).
  $startup = New-CimInstance -ClassName Win32_ProcessStartup -ClientOnly -Property @{ ShowWindow = [uint16]0 }
  $result = Invoke-CimMethod -ClassName Win32_Process -MethodName Create -Arguments @{
    CommandLine = $commandLine
    CurrentDirectory = $dir
    ProcessStartupInformation = $startup
  }
  if ($result.ReturnValue -ne 0) { throw "could not start: $commandLine (code $($result.ReturnValue))" }
  return $result.ProcessId
}

function Switch-Branch ($branch) {
  if ($branch -notmatch '^[\w./-]+$' -or -not (GitOk check-ref-format --branch $branch)) {
    Fail "'$branch' is not a branch name."
  }
  if (Git status --porcelain) {
    Fail "the dev copy has uncommitted changes. Commit or stash them in $Repo, or run woke-dev with no branch to restart without switching. Nothing was changed."
  }

  $upstream = "origin/$branch"
  if (GitOk fetch -q origin "+refs/heads/${branch}:refs/remotes/origin/$branch") {
  } elseif (GitOk fetch -q "`"$MainClone`"" "+refs/heads/${branch}:refs/remotes/local/$branch") {
    $upstream = "local/$branch"
    Write-Host "$branch is not on origin, using the local clone's copy."
  } else {
    Fail "branch '$branch' is on neither origin nor $MainClone."
  }

  # Keep commits that only exist in the dev copy; a force-pushed branch without
  # any of those just moves to the new tip.
  $action = 'reset'
  if (GitOk rev-parse -q --verify "refs/heads/$branch") {
    if (GitOk merge-base --is-ancestor $upstream $branch) {
      $action = 'keep'
    } elseif (Git log --oneline -1 $branch --not --remotes) {
      Fail "local branch $branch has commits that are not on any remote and has diverged from $upstream. Push or delete them in $Repo. Nothing was changed."
    }
  }
  return @{ Branch = $branch; Upstream = $upstream; Action = $action }
}

function Apply-Branch ($plan) {
  if ($plan.Action -eq 'keep') {
    Git checkout -q $plan.Branch | Out-Null
  } else {
    Git checkout -q -B $plan.Branch $plan.Upstream | Out-Null
  }
}

function Ensure-Deps {
  foreach ($part in 'renderer', 'main') {
    $dir = Join-Path $Repo $part
    $files = @(Join-Path $dir 'package-lock.json') + @(Get-ChildItem (Join-Path $dir 'build\*.patch') -ErrorAction SilentlyContinue | ForEach-Object { $_.FullName })
    $hash = ($files | Sort-Object | ForEach-Object { (Get-FileHash $_).Hash }) -join ''
    $stamp = Join-Path $State "deps-$part.txt"
    $installed = Test-Path (Join-Path $dir 'node_modules')
    if ($installed -and (Test-Path $stamp) -and (Get-Content $stamp) -eq $hash) { continue }
    Write-Host "Installing $part dependencies (lockfile changed)..."
    & cmd /c "cd /d `"$dir`" && npm ci --no-audit --no-fund > `"$State\npm-$part.log`" 2>&1"
    if ($LASTEXITCODE -ne 0) { Fail "npm ci failed in $part, see $State\npm-$part.log" }
    Set-Content -Path $stamp -Value $hash
  }
}

function Ensure-DataIndexes {
  # Vite lists public files before its plugins run, so on a fresh clone it would
  # answer for these generated files with index.html and the overlay would crash
  # on startup. They have to exist before Vite starts.
  $renderer = Join-Path $Repo 'renderer'
  if (Test-Path (Join-Path $renderer 'public\data\en\items-name.index.bin')) { return }
  & cmd /c "cd /d `"$renderer`" && node src\assets\make-index-files.mjs 2>&1"
  if ($LASTEXITCODE -ne 0) { Fail 'could not generate the data index files.' }
}

function Backup-Config {
  # The dev copy saves to the real settings, and a preview branch can change
  # them, so each start keeps a copy. The newest 20 are kept.
  # The copy runs detached too: a sandboxed session (a Claude thread) can see a
  # stale snapshot of AppData, and the app itself reads the real file.
  $dir = Join-Path $State 'config-backups'
  New-Item -ItemType Directory -Force -Path $dir | Out-Null
  $dest = Join-Path $dir ('config-' + (Get-Date -Format 'yyyyMMdd-HHmmss') + '.json')
  Start-Detached "cmd.exe /c copy /y `"%APPDATA%\woke-poe-trade\apt-data\config.json`" `"$dest`"" $dir | Out-Null
  $deadline = (Get-Date).AddSeconds(3)
  while (-not (Test-Path $dest) -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 100 }
  Get-ChildItem $dir -Filter 'config-*.json' | Sort-Object Name -Descending | Select-Object -Skip 20 | Remove-Item -Force
}

function Start-Dev {
  $node = (Get-Command node.exe).Source
  # The last runs' logs are kept in $State\logs (newest 10 of each): a restart
  # used to overwrite the only record of what happened before something went
  # wrong. A log still held by a process that is just exiting gets 2 s.
  $logDir = Join-Path $State 'logs'
  New-Item -ItemType Directory -Force -Path $logDir | Out-Null
  $stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
  foreach ($log in 'vite', 'main') {
    $file = Join-Path $State "$log.log"
    if (-not (Test-Path $file)) { continue }
    $dest = Join-Path $logDir "$log-$stamp.log"
    $until = (Get-Date).AddSeconds(2)
    while ($true) {
      try { Move-Item -Force $file $dest -ErrorAction Stop; break } catch {
        if ((Get-Date) -gt $until) { Write-Host "woke-dev: WARNING could not keep the last $log.log (still in use); this start overwrites it."; break }
        Start-Sleep -Milliseconds 200
      }
    }
    Get-ChildItem $logDir -Filter "$log-*.log" | Sort-Object Name -Descending | Select-Object -Skip 10 | Remove-Item -Force -ErrorAction SilentlyContinue
  }
  $viteCmd = "cmd.exe /s /c `"`"$node`" node_modules\vite\bin\vite.js --strictPort > `"$State\vite.log`" 2>&1`""
  Set-Content (Join-Path $State 'vite.pid') (Start-Detached $viteCmd (Join-Path $Repo 'renderer'))

  # Vite took 65-78 s to be ready on 2 Dec 2026 (PC busy with the game), so 60 s was too short.
  $deadline = (Get-Date).AddSeconds(180)
  while (-not (Vite-Answers)) {
    if ((Get-Date) -gt $deadline) {
      Get-Content "$State\vite.log" -Tail 20 -ErrorAction SilentlyContinue | Write-Host
      Fail "Vite did not start, see $State\vite.log"
    }
    Start-Sleep -Milliseconds 300
  }

  # WOKE_ELECTRON_ARGS: lets a thread inspect the overlay over the debug port
  # without touching hotkeys. Branches older than this script ignore it.
  # WOKE_DEV_BRANCH: shown in the tray tooltip.
  # WOKE_DEV_SAVE_CONFIG: save settings to the real config, as the packaged build does.
  # WOKE_DEV_EXTRA_ARGS: extra Chromium switches for an experiment (unset normally).
  # Space-separated, no quotes or spaces inside a switch. A value given is kept in
  # $State\extra-args.txt, so later starts (the master follower's too, which
  # start without it) keep the same switches. WOKE_DEV_EXTRA_ARGS=none clears it.
  $extraFile = Join-Path $State 'extra-args.txt'
  # Trimmed: cmd's `set X=none && ...` leaves a trailing space.
  $given = "$env:WOKE_DEV_EXTRA_ARGS".Trim()
  if ($given -eq 'none') { Remove-Item $extraFile -Force -ErrorAction SilentlyContinue }
  elseif ($given) { Set-Content $extraFile $given }
  # "$(...)": an emptied file reads as nothing, not a crash.
  $extra = if (Test-Path $extraFile) { ("$(Get-Content $extraFile -Raw)" -replace '\s+', ' ').Trim() } else { '' }
  if ($extra) { Write-Host "woke-dev: extra Chromium switches: $extra (WOKE_DEV_EXTRA_ARGS=none clears them)" }
  $extraArgs = if ($extra) { " $extra" } else { '' }
  $branch = Git rev-parse --abbrev-ref HEAD
  $mainCmd = "cmd.exe /s /c `"set `"WOKE_ELECTRON_ARGS=--remote-debugging-port=$DebugPort$extraArgs`" && set `"WOKE_DEV_BRANCH=$branch`" && set `"WOKE_DEV_SAVE_CONFIG=1`" && `"$node`" build\script.mjs > `"$State\main.log`" 2>&1`""
  Set-Content (Join-Path $State 'main.pid') (Start-Detached $mainCmd (Join-Path $Repo 'main'))

  $deadline = (Get-Date).AddSeconds(60)
  while (-not (Listener $HostPort)) {
    if ((Get-Date) -gt $deadline) {
      Get-Content "$State\main.log" -Tail 20 -ErrorAction SilentlyContinue | Write-Host
      $current = [int](Get-Content (Join-Path $State 'main.pid'))
      if (@(Find-Launchers 'main.log' | Where-Object { $_.ProcessId -ne $current }).Count) { Fail "the app did not start: an older dev launcher still writes to $State\main.log. Run woke-dev stop, then try again." }
      Fail "the app did not start, see $State\main.log. Another copy may hold the single-instance lock."
    }
    Start-Sleep -Milliseconds 300
  }

  # No answer on the debug port means it can't be checked (branches older than
  # WOKE_ELECTRON_ARGS have no port), not that the page failed.
  $deadline = (Get-Date).AddSeconds(30)
  while (-not (Page-Loaded (Overlay-Page))) {
    if ((Get-Date) -gt $deadline) {
      $page = Overlay-Page
      if ($page) { Fail "the overlay page did not load (it is on: $page), see $State\main.log and $State\vite.log." }
      Write-Host "Could not check the overlay page: no answer on debug port $DebugPort."
      break
    }
    Start-Sleep -Milliseconds 300
  }
}

function Show-Status {
  $electrons = @(Find-Electrons | Where-Object { $_.ExecutablePath -like "$Repo\*" })
  $running = $electrons.Count -gt 0 -and (Listener $VitePort) -and (Listener $HostPort)
  $what = (Git rev-parse --abbrev-ref HEAD) + ' @ ' + (Git log -1 --oneline)
  if ($running) {
    Write-Host "Dev copy RUNNING: $what"
    $page = Overlay-Page
    if ($page -and -not (Page-Loaded $page)) { Write-Host "WARNING: the overlay page did not load (it is on: $page). Run woke-dev to restart." }
  } else {
    Write-Host "Dev copy not running (checkout: $what)"
  }
  foreach ($exe in $OtherBuilds) {
    if (Get-CimInstance Win32_Process -Filter "Name='$exe'") { Write-Host "Also running: $exe" }
  }
  Write-Host "Folder: $Repo"
  Write-Host "Logs:   $State\vite.log, $State\main.log"
  if ($running) { Write-Host "Debug:  http://127.0.0.1:$DebugPort" }
}

# Master follower: while the dev copy runs on master, a detached loop fetches
# origin/master every minute and restarts the dev copy when it moves, so the
# build can't fall behind when no thread is watching. It idles on any other
# branch or when the dev copy is stopped, and only `stop` and `packaged` end it.
# Its log is $State\auto-reload.log.
$FollowPid = Join-Path $State 'follow.pid'
$FollowLog = Join-Path $State 'auto-reload.log'
$LockFile = Join-Path $State 'run.lock'
# Longest a reload may take (npm ci + a slow Vite start) before it is killed.
$ReloadLimitMin = 20

function Follow-Log ($msg) {
  # A log line must never take the follower down (antivirus can hold the file).
  try {
    Add-Content -Path $FollowLog -Value ((Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ') + " $msg") -ErrorAction Stop
  } catch {}
}

# One run at a time: every run that stops or starts the dev copy holds this
# file open until it exits (Windows frees it if the process dies), so a manual
# run, the follower's reload and `stop` never overlap.
function Take-Lock {
  $deadline = (Get-Date).AddMinutes($ReloadLimitMin + 1)
  $said = $false
  while ($true) {
    try {
      $script:LockHandle = [IO.File]::Open($LockFile, 'OpenOrCreate', 'ReadWrite', 'None')
      return
    } catch {
      if ((Get-Date) -gt $deadline) { Fail "another woke-dev run still holds $LockFile." }
      if (-not $said) { Write-Host 'Waiting for another woke-dev run to finish...'; $said = $true }
      Start-Sleep -Seconds 2
    }
  }
}

function Follower-Process {
  if (-not (Test-Path $FollowPid)) { return $null }
  $id = [int](Get-Content $FollowPid -ErrorAction SilentlyContinue)
  if (-not $id) { return $null }
  $proc = Get-CimInstance Win32_Process -Filter "ProcessId=$id" -ErrorAction SilentlyContinue
  if ($proc -and $proc.CommandLine -like '*woke-dev.ps1*follow-loop*') { return $proc }
  return $null
}

function New-Follower {
  $cmd = "powershell.exe -NoProfile -ExecutionPolicy Bypass -File `"$PSCommandPath`" follow-loop"
  Set-Content $FollowPid (Start-Detached $cmd $Root)
}

function Start-Follower {
  if (Follower-Process) { return }
  New-Follower
}

# Called with the lock held, so no reload of the follower's is running.
function Stop-Follower {
  $proc = Follower-Process
  if ($proc) { Kill-Tree $proc.ProcessId }
  Remove-Item $FollowPid -Force -ErrorAction SilentlyContinue
}

function Dev-Running {
  return @(Find-Electrons | Where-Object { $_.ExecutablePath -like "$Repo\*" }).Count -gt 0
}

# Bounded fetch: no credential prompt, and a stalled connection gives up.
function Fetch-Master {
  $env:GIT_TERMINAL_PROMPT = '0'
  return GitOk -c http.lowSpeedLimit=1000 -c http.lowSpeedTime=30 fetch -q origin '+refs/heads/master:refs/remotes/origin/master'
}

# Runs `woke-dev master` as a child with a time limit. Returns @(exit code, output).
function Run-Reload {
  $outFile = Join-Path $State 'follow-run.log'
  $errFile = Join-Path $State 'follow-run.err.log'
  $proc = Start-Process powershell.exe -ArgumentList @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', "`"$PSCommandPath`"", 'master') `
    -RedirectStandardOutput $outFile -RedirectStandardError $errFile -NoNewWindow -PassThru
  $null = $proc.Handle  # Windows PowerShell 5.1 loses ExitCode unless the handle is read first.
  if (-not $proc.WaitForExit($ReloadLimitMin * 60 * 1000)) {
    Kill-Tree $proc.Id
    return @(-1, "timed out after $ReloadLimitMin minutes")
  }
  $out = ((Get-Content $outFile, $errFile -ErrorAction SilentlyContinue) -join "`n")
  return @($proc.ExitCode, $out)
}

function Follow-Loop {
  $ErrorActionPreference = 'Continue'
  Follow-Log "follower start (process $PID)"
  $scriptStamp = (Get-Item $PSCommandPath).LastWriteTimeUtc
  $pendingStamp = $null
  $failedSha = $null
  $failedAt = [datetime]::MinValue
  # Set when a reload of ours failed after stopping the app: retry it even
  # though the dev copy is not running, instead of leaving it down.
  $downByUs = $false
  $note = $null
  while ($true) {
    Start-Sleep -Seconds 60
    try {
      # One follower at a time: a newer one took over the pid file.
      if ([int](Get-Content $FollowPid -ErrorAction SilentlyContinue) -ne $PID) { Follow-Log "follower $PID replaced, exiting"; exit 0 }
      # A new copy of this script was installed: hand over once it has stopped
      # changing for a minute (a copy may still be writing it).
      $stamp = (Get-Item $PSCommandPath -ErrorAction Stop).LastWriteTimeUtc
      if ($stamp -ne $scriptStamp) {
        if ($pendingStamp -ne $stamp) { $pendingStamp = $stamp; continue }
        Follow-Log 'script changed, restarting the follower'
        New-Follower  # Overwrites the pid file; if it throws, this one keeps going.
        exit 0
      }

      $why = $null
      if ((Git rev-parse --abbrev-ref HEAD) -ne 'master') { $why = 'dev copy is not on master'; $downByUs = $false }
      elseif (-not $downByUs -and -not (Dev-Running)) { $why = 'dev copy not running' }
      if ($why) {
        if ($note -ne $why) { Follow-Log "idle: $why"; $note = $why }
        continue
      }
      if (-not (Fetch-Master)) { continue }
      $target = Git rev-parse origin/master
      if ((Git rev-parse HEAD) -eq $target -and -not $downByUs) { $note = $null; continue }
      if (-not (GitOk merge-base --is-ancestor HEAD origin/master)) {
        $why = 'local master has commits that are not on origin/master'
        if ($note -ne $why) { Follow-Log "idle: $why"; $note = $why }
        continue
      }
      # A reload that failed waits 30 minutes, unless master moves again.
      if ($target -eq $failedSha -and ((Get-Date) - $failedAt).TotalMinutes -lt 30) { continue }
      # Merges often come in runs: wait a moment so one restart takes them all.
      Start-Sleep -Seconds 90
      # Look again: a thread may have switched branch or reloaded meanwhile.
      if ((Git rev-parse --abbrev-ref HEAD) -ne 'master') { continue }
      if (-not $downByUs -and -not (Dev-Running)) { continue }
      Fetch-Master | Out-Null
      $target = Git rev-parse origin/master
      if ((Git rev-parse HEAD) -eq $target -and -not $downByUs) { continue }

      $code, $out = Run-Reload
      if ($code -eq 0 -and (Git rev-parse HEAD) -eq $target -and (Dev-Running)) {
        $line = $out -split "`r?`n" | Where-Object { $_ -like 'Dev copy RUNNING*' } | Select-Object -First 1
        if (-not $line) { $line = "reloaded to $target" }
        Follow-Log $line
        $note = $null
        $failedSha = $null
        $downByUs = $false
      } else {
        $failedSha = $target
        $failedAt = Get-Date
        $downByUs = -not (Dev-Running)
        $tail = ($out -split "`r?`n" | Where-Object { $_ } | Select-Object -Last 3) -join ' | '
        Follow-Log "reload to $target failed (exit $code), $(if ($downByUs) { 'dev copy is down, retrying in 30 min' } else { 'dev copy still up' }): $tail"
      }
    } catch {
      $failedSha = $target
      $failedAt = Get-Date
      Follow-Log "error: $($_.Exception.Message -replace '\s+', ' ')"
    }
  }
}

New-Item -ItemType Directory -Force -Path $State | Out-Null

switch ($Target) {
  'status' {
    Show-Status
    $proc = Follower-Process
    if ($proc) { Write-Host "Follow: restarts on new master commits (process $($proc.ProcessId)), log $FollowLog" }
    else { Write-Host 'Follow: not running (any woke-dev start brings it back)' }
    exit 0
  }
  'follow-loop' { Follow-Loop; exit 0 }
}

Take-Lock

switch ($Target) {
  'stop' { Stop-Follower; Stop-Dev; Write-Host 'Dev copy stopped.'; exit 0 }
  'packaged' {
    Stop-Follower
    Stop-Dev
    Stop-OtherBuilds
    if (-not (Test-Path $PackagedExe)) { Fail "no packaged build at $PackagedExe" }
    Start-Detached "`"$PackagedExe`"" (Split-Path $PackagedExe) | Out-Null
    Write-Host 'Packaged build started.'
    exit 0
  }
}

# Checked before anything is stopped, so a refused switch leaves the app running.
$plan = $null
if ($Target) { $plan = Switch-Branch $Target }

Stop-Dev
Stop-OtherBuilds
if ($plan) { Apply-Branch $plan }
Ensure-Deps
Ensure-DataIndexes
Backup-Config
Start-Dev
Start-Follower
Show-Status
