# One GitHub Actions runner on a Windows machine, for the jobs that need Windows
# ("Windows package" in test.yml). See "Runner on the laptop" in DEVELOPING.md.
#
#   windows-runner install    download GitHub's runner, test the guard, then set
#                             it up as a service (one admin prompt)
#   windows-runner heartbeat  start telling GitHub when the machine is free
#                             (-AtLogon: at every logon too)
#   windows-runner pause      stop that; new runs use GitHub's machines
#   windows-runner status     the service, the last heartbeat, what was refused
#   windows-runner update     a newer GitHub runner or guard (two admin prompts)
#   windows-runner uninstall  remove it all (one admin prompt)
#
# The service runs as a Windows user of its own, woke-runner: not an admin, not
# on the sign-in screen, a random password nobody keeps, no access to the
# -Private folder. A service has no desktop, so jobs open no windows.
# -Dir can't be inside -Private: the runner and esbuild list every folder above
# the one they work in.
param(
  [Parameter(Position = 0)][ValidateSet('install', 'heartbeat', 'pause', 'status', 'update', 'uninstall', 'beat', 'admin-install', 'admin-uninstall')][string]$Command = 'status',
  [string]$Dir = 'C:\woke-runner',
  [string]$Private = 'C:\GitHub',
  [string]$Stage = '',
  [switch]$AtLogon
)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$Slug = 'guybnd/woke-poe-trade'
$User = 'woke-runner'
$Label = 'woke-windows'
$Name = "$Label-$env:COMPUTERNAME"
$Task = 'woke-windows-heartbeat'
$ps = "$([Environment]::SystemDirectory)\WindowsPowerShell\v1.0\powershell.exe"
$Data = Join-Path $env:LOCALAPPDATA 'woke-windows-runner'
$Log = Join-Path $env:TEMP 'woke-windows-runner.log'
$SignIn = 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon\SpecialAccounts\UserList'

function Say ($msg) { Write-Host "windows-runner: $msg" }
function Get-RunnerService { Get-CimInstance Win32_Service -Filter "Name LIKE 'actions.runner.%'" | Where-Object { $_.PathName -like "*$Dir\*" } }
function Get-Beats { Get-CimInstance Win32_Process -Filter "Name = 'powershell.exe'" | Where-Object { $_.CommandLine -like '*windows-runner.ps1" beat*' -and $_.ProcessId -ne $PID } }
function Set-Seen ([string]$value) { & gh variable set WOKE_WINDOWS_SEEN -R $Slug --body $value | Out-Null }

function Invoke-Admin ([string]$what, [string]$from = '') {
  Remove-Item $Log -ErrorAction SilentlyContinue
  $a = "-NoProfile -ExecutionPolicy Bypass -File `"$PSCommandPath`" $what -Dir `"$Dir`" -Private `"$Private`""
  if ($from) { $a += " -Stage `"$from`"" }
  $p = Start-Process $ps $a -Verb RunAs -WindowStyle Hidden -Wait -PassThru
  if (Test-Path $Log) { Get-Content $Log }
  if ($p.ExitCode -ne 0) { throw "the admin part failed ($($p.ExitCode))" }
}

# --- As the signed-in user ---

function Install-Runner {
  if (Get-RunnerService) { throw "there is a runner in $Dir already (update or uninstall)" }
  if ("$Dir\" -like "$Private\*") { throw "$Dir can't be inside $Private" }
  & node "$PSScriptRoot\guard-test.mjs"
  if ($LASTEXITCODE -ne 0) { throw 'the guard fails its test' }
  # GitHub's own runner, the latest release, checked against the SHA-256 in its
  # release notes.
  $rel = (& gh api repos/actions/runner/releases/latest | Out-String) | ConvertFrom-Json
  $zipName = "actions-runner-win-x64-$($rel.tag_name.TrimStart('v')).zip"
  $asset = $rel.assets | Where-Object { $_.name -eq $zipName }
  $sha = [regex]::Match($rel.body, '<!-- BEGIN SHA win-x64 -->([0-9a-f]{64})').Groups[1].Value
  if (-not $asset -or -not $sha) { throw "no Windows runner or checksum in $($rel.tag_name)" }
  $from = Join-Path $Data 'stage'
  New-Item -ItemType Directory -Force $from | Out-Null
  $zip = Join-Path $from 'runner.zip'
  if (-not (Test-Path $zip) -or (Get-FileHash $zip).Hash -ne $sha) {
    Say "downloading $zipName ($([int]($asset.size / 1MB)) MB)"
    Invoke-WebRequest -UseBasicParsing $asset.browser_download_url -OutFile $zip
  }
  if ((Get-FileHash $zip).Hash -ne $sha) { throw 'checksum mismatch' }
  Copy-Item "$PSScriptRoot\job-started.js" $from -Force
  # Good for one hour and this repo only; the admin part reads it and deletes it.
  $token = & gh api -X POST "repos/$Slug/actions/runners/registration-token" --jq .token
  if (-not $token) { throw 'no registration token (gh needs admin on the repo)' }
  [IO.File]::WriteAllText("$from\token", $token)
  try { Invoke-Admin 'admin-install' $from } finally { Remove-Item "$from\token" -ErrorAction SilentlyContinue }
  # A service can say it runs and stop a moment later: ask GitHub.
  $until = (Get-Date).AddSeconds(60)
  while (-not (Test-Online)) {
    if ((Get-Date) -gt $until) { throw "GitHub doesn't see the runner. Its log is in $Dir\_diag" }
    Start-Sleep -Seconds 3
  }
  Say 'installed, and GitHub sees it. test.yml sends nothing here until the heartbeat runs (windows-runner heartbeat).'
}

function Start-Heartbeat {
  New-Item -ItemType Directory -Force $Data | Out-Null
  # A copy, so a deleted worktree doesn't break it.
  $kept = Join-Path $Data 'windows-runner.ps1'
  if ($PSCommandPath -ne $kept) { Copy-Item $PSCommandPath $kept -Force }
  foreach ($b in @(Get-Beats)) { Stop-Process -Id $b.ProcessId -Force }
  # Headless: a hidden PowerShell flashes a window first.
  $con = "$([Environment]::SystemDirectory)\conhost.exe"
  $a = "--headless `"$ps`" -NoProfile -ExecutionPolicy Bypass -File `"$kept`" beat -Dir `"$Dir`""
  Start-Process $con $a -WindowStyle Hidden
  if ($AtLogon) {
    $set = New-ScheduledTaskSettingsSet -ExecutionTimeLimit ([TimeSpan]::Zero) -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries
    Register-ScheduledTask $Task -Force -Settings $set -Action (New-ScheduledTaskAction -Execute $con -Argument $a) -Trigger (New-ScheduledTaskTrigger -AtLogOn -User "$env:USERDOMAIN\$env:USERNAME") | Out-Null
  }
  Say 'heartbeat on'
}

function Stop-Heartbeat {
  foreach ($b in @(Get-Beats)) { Stop-Process -Id $b.ProcessId -Force }
  Unregister-ScheduledTask $Task -Confirm:$false -ErrorAction SilentlyContinue
  Set-Seen '0'
  Say "paused: new runs use GitHub's machines"
}

# Free: GitHub sees the runner online and idle, the laptop is on mains power (one
# that isn't may be closed any moment), the game isn't open, and there is memory
# for a build. test.yml sends a job here only when the time is under 150 s old.
function Get-Runner { ((& gh api "repos/$Slug/actions/runners?per_page=100" | Out-String) | ConvertFrom-Json).runners | Where-Object { $_.name -eq $Name } }
function Test-Online { [bool](Get-Runner | Where-Object { $_.status -eq 'online' }) }
function Test-Free {
  if (Get-Process 'PathOfExile*' -ErrorAction SilentlyContinue) { return $false }
  $battery = @(Get-CimInstance Win32_Battery -ErrorAction SilentlyContinue)
  if ($battery.Count -and $battery[0].BatteryStatus -eq 1) { return $false }
  if ((Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory -lt 3GB / 1KB) { return $false }
  [bool](Get-Runner | Where-Object { $_.status -eq 'online' -and -not $_.busy })
}

function Invoke-Beat {
  $last = ''
  while ($true) {
    try {
      if (Test-Free) { $last = [string][DateTimeOffset]::UtcNow.ToUnixTimeSeconds(); Set-Seen $last }
      elseif ($last -ne '0') { Set-Seen '0'; $last = '0' }
    } catch {}
    Start-Sleep -Seconds 60
  }
}

function Show-Status {
  $s = Get-RunnerService
  if ($s) { Say "service $($s.State), as $($s.StartName)" } else { Say "no runner in $Dir" }
  Say "heartbeat $(if (Get-Beats) { 'on' } else { 'off' })"
  $seen = & gh variable get WOKE_WINDOWS_SEEN -R $Slug
  if ($seen -and $seen -ne '0') { Say "last free $([DateTimeOffset]::UtcNow.ToUnixTimeSeconds() - [long]$seen) s ago" } else { Say 'not taking jobs' }
  if (Test-Path "$Dir\_diag\guard.log") { Get-Content "$Dir\_diag\guard.log" -Tail 10 }
}

# --- As admin ---

# Runs a program and stops here if it fails.
function Invoke-Checked ([string]$exe, [string[]]$with) {
  $ErrorActionPreference = 'Continue'
  $out = & $exe @with 2>&1 | Out-String
  if ($LASTEXITCODE -ne 0) { throw "$([IO.Path]::GetFileName($exe)) ended with ${LASTEXITCODE}: $out" }
}
function Lock-Folder {
  Invoke-Checked icacls @($Dir, '/inheritance:r', '/grant:r', '*S-1-5-32-544:(OI)(CI)F', '*S-1-5-18:(OI)(CI)F', '*S-1-5-32-545:(OI)(CI)RX')
}

function Install-AsAdmin {
  $token = [IO.File]::ReadAllText("$Stage\token"); Remove-Item "$Stage\token"
  if ((Test-Path $Dir) -and (Get-ChildItem $Dir -Force)) { throw "$Dir isn't empty" }
  New-Item -ItemType Directory -Force $Dir | Out-Null
  Lock-Folder
  Expand-Archive "$Stage\runner.zip" $Dir
  New-Item -ItemType Directory "$Dir\guard", "$Dir\_work", "$Dir\_diag" | Out-Null
  Copy-Item "$Stage\job-started.js" "$Dir\guard\"
  # The guard is on from the runner's first second: config.cmd below starts it.
  # PATH: Windows' and Git's folders only, none of this person's.
  $git = "$env:ProgramFiles\Git"; $win = $env:SystemRoot
  [IO.File]::WriteAllLines("$Dir\.env", [string[]]@("ACTIONS_RUNNER_HOOK_JOB_STARTED=$Dir\guard\job-started.js", "PATH=$win\System32;$win;$win\System32\Wbem;$win\System32\WindowsPowerShell\v1.0;$git\cmd;$git\bin", 'PSExecutionPolicyPreference=Bypass', 'NODE_OPTIONS=--max-old-space-size=3072', 'GIT_CONFIG_COUNT=1', 'GIT_CONFIG_KEY_0=core.longpaths', 'GIT_CONFIG_VALUE_0=true'))

  $bytes = New-Object byte[] 32; [Security.Cryptography.RandomNumberGenerator]::Create().GetBytes($bytes)
  # Hex, so nothing in it needs quoting on config.cmd's command line.
  $password = 'Aa1-' + ([BitConverter]::ToString($bytes) -replace '-', '')
  $secure = ConvertTo-SecureString $password -AsPlainText -Force
  if (Get-LocalUser $User -ErrorAction SilentlyContinue) { Set-LocalUser $User -Password $secure }
  else { New-LocalUser $User -Password $secure -PasswordNeverExpires -UserMayNotChangePassword -Description 'Runs GitHub jobs for woke-poe-trade' | Out-Null }
  $users = Get-LocalGroup -SID 'S-1-5-32-545'
  if (-not (Get-LocalGroupMember $users | Where-Object { $_.Name -like "*\$User" })) { Add-LocalGroupMember $users $User }
  if (-not (Test-Path $SignIn)) { New-Item $SignIn -Force | Out-Null }
  Set-ItemProperty $SignIn $User 0 -Type DWord
  # The person's own projects, which any Windows user of the machine could change
  # otherwise.
  Invoke-Checked icacls @($Private, '/deny', "${User}:(OI)(CI)F", '/Q')

  # It keeps its version: a job that can swap the runner's files could drop the
  # guard. GitHub stops giving jobs to one about a month behind, and the heartbeat
  # stops with it: windows-runner update.
  Push-Location $Dir
  try {
    Invoke-Checked "$Dir\config.cmd" @('--unattended', '--url', "https://github.com/$Slug", '--token', $token, '--name', $Name, '--labels', $Label, '--work', '_work', '--replace', '--disableupdate', '--runasservice', '--windowslogonaccount', ".\$User", '--windowslogonpassword', $password)
  } finally { Pop-Location }
  $service = Get-RunnerService
  if (-not $service) { throw 'config.cmd made no service' }
  Stop-Service $service.Name

  # GitHub's setup gave the service's user the whole folder. Take it back: a job
  # can't be allowed to change the guard, or the setting that turns it on.
  $groups = @((Get-Acl $Dir).Access | ForEach-Object { [string]$_.IdentityReference } | Where-Object { $_ -like '*GITHUB_ActionsRunner*' } | Select-Object -Unique)
  foreach ($g in $groups) { Invoke-Checked icacls @($Dir, '/remove:g', $g) }
  Lock-Folder
  foreach ($f in Get-ChildItem $Dir -Force) { Invoke-Checked icacls @($f.FullName, '/reset', '/T', '/C', '/Q') }
  foreach ($d in '_work', '_diag') { Invoke-Checked icacls @("$Dir\$d", '/grant', "${User}:(OI)(CI)M") }
  # The runner's key to GitHub: for the service only.
  foreach ($f in '.credentials', '.credentials_rsaparams') { Invoke-Checked icacls @("$Dir\$f", '/inheritance:r', '/grant:r', '*S-1-5-32-544:F', '*S-1-5-18:F', "${User}:R") }
  Start-Service $service.Name
  Start-Sleep -Seconds 8
  if ((Get-Service $service.Name).Status -ne 'Running') { throw 'the service started and stopped again' }
  "service $($service.Name): $((Get-Service $service.Name).Status)"
}

# Can run again after it failed halfway.
function Uninstall-AsAdmin {
  $s = Get-RunnerService
  if ($s) { Stop-Service $s.Name -Force; Invoke-Checked "$env:SystemRoot\System32\sc.exe" @('delete', $s.Name) }
  $account = Get-LocalUser $User -ErrorAction SilentlyContinue
  if ($account) {
    # Anything a job left running, then its profile (npm's cache), then the user.
    & cmd.exe /c "taskkill /F /FI ""USERNAME eq $User"" >nul 2>&1"
    Start-Sleep -Seconds 2
    try { Get-CimInstance Win32_UserProfile -Filter "SID = '$($account.SID.Value)'" | Remove-CimInstance }
    catch { "its profile folder in C:\Users stays: $_" }
    Invoke-Checked icacls @($Private, '/remove:d', $User, '/Q')
    Remove-LocalUser $User
  }
  Remove-ItemProperty $SignIn $User -ErrorAction SilentlyContinue
  # Only a folder this script made: the guard says so, and goes last. rd and \\?\
  # because paths in _work are longer than PowerShell can delete.
  if (Test-Path "$Dir\guard\job-started.js") {
    foreach ($f in Get-ChildItem $Dir -Force | Where-Object { $_.Name -ne 'guard' }) {
      if ($f.PSIsContainer) { & cmd.exe /c rd /s /q "\\?\$($f.FullName)" } else { Remove-Item -Force $f.FullName }
      if (Test-Path $f.FullName) { throw "couldn't delete $($f.FullName)" }
    }
    Remove-Item -Recurse -Force $Dir
  }
}

function Uninstall-Runner {
  Stop-Heartbeat
  Invoke-Admin 'admin-uninstall'
  foreach ($r in @(Get-Runner)) { & gh api -X DELETE "repos/$Slug/actions/runners/$($r.id)" }
}

switch ($Command) {
  'install' { Install-Runner }
  'heartbeat' { Start-Heartbeat }
  'pause' { Stop-Heartbeat }
  'status' { Show-Status }
  'beat' { Invoke-Beat }
  'uninstall' { Uninstall-Runner }
  'update' { Uninstall-Runner; Install-Runner; Say 'start the heartbeat again: windows-runner heartbeat -AtLogon' }
  default {
    # The admin parts have no window: what they say goes to a file.
    try { $(if ($Command -eq 'admin-install') { Install-AsAdmin } else { Uninstall-AsAdmin }) *> $Log }
    catch {
      "$_" | Out-File -Append $Log
      # Nothing half-made stays behind, a running service least of all.
      if ($Command -eq 'admin-install' -and "$_" -notlike "*isn't empty") { try { Uninstall-AsAdmin *>> $Log } catch { "$_" | Out-File -Append $Log } }
      exit 1
    }
  }
}
