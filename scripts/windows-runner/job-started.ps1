# The guard. GitHub's runner calls it before a job's first step
# (ACTIONS_RUNNER_HOOK_JOB_STARTED). It is scripts/devbox-runner/job-started.sh
# for Windows: the same answers, for the same reasons. It lets a job run only
# when all hold:
#   - the event is a pull request, a push or a run started by hand,
#   - it happened in guybnd/woke-poe-trade and guybnd did it,
#   - a pull request's branch is in that repo, not in a fork.
# Anything else, or anything it can't read, is refused.
#
# It decides on the event the runner has just written, in the runner's own
# folder. The GITHUB_* variables can only refuse a job, never allow one.
#
# A refusal kills the runner's worker. Failing this script isn't enough: the
# runner would still run every step marked `if: always()`.

# Commands load from Windows' own modules, whatever the environment says.
$env:PSModulePath = "$([Environment]::SystemDirectory)\WindowsPowerShell\v1.0\Modules"
# An error must not end the script before the kill.
$ErrorActionPreference = 'Continue'

$Owner = 'guybnd'
$Repo = 'guybnd/woke-poe-trade'
# <runner>\guard\job-started.ps1, or the test's own copy of that layout.
$Root = [IO.Path]::GetDirectoryName($PSScriptRoot)

# Exactly this text: -ceq on a list would answer with the matching items.
function Test-Same ($value, [string]$want) { ($value -is [string]) -and ($value -ceq $want) }
function Test-Has ($object, [string]$name) { $null -ne $object.PSObject.Properties[$name] }

function Get-Refusal {
  $file = "$Root\_work\_temp\_github_workflow\event.json"
  if (-not [IO.File]::Exists($file)) { return 'no event file' }
  $e = ConvertFrom-Json -InputObject ([IO.File]::ReadAllText($file)) -ErrorAction Stop
  if ($e -isnot [Management.Automation.PSCustomObject]) { return 'unreadable event' }
  if (-not (Test-Same $e.repository.full_name $Repo)) { return "repo is $($e.repository.full_name)" }
  if (-not (Test-Same $e.sender.login $Owner)) { return "started by $($e.sender.login)" }
  if (Test-Has $e 'pull_request') {
    $pr = $e.pull_request
    if (-not (Test-Same $pr.head.repo.full_name $Repo)) { return "pull request from $($pr.head.repo.full_name)" }
    if (-not (Test-Same $pr.base.repo.full_name $Repo)) { return "pull request into $($pr.base.repo.full_name)" }
    if (-not (Test-Same $pr.user.login $Owner)) { return "pull request by $($pr.user.login)" }
  } elseif ((Test-Has $e 'pusher') -and (Test-Has $e 'ref') -and (Test-Has $e 'after')) {
  } elseif ((Test-Has $e 'workflow') -and (Test-Has $e 'ref') -and -not (Test-Has $e 'workflow_run')) {
  } else { return 'event is not a pull request, push or manual run' }
  if ($env:GITHUB_REPOSITORY -cne $Repo) { return "repo is $env:GITHUB_REPOSITORY" }
  if ($env:GITHUB_ACTOR -cne $Owner) { return "actor is $env:GITHUB_ACTOR" }
  if ($env:GITHUB_TRIGGERING_ACTOR -cne $Owner) { return "started again by $env:GITHUB_TRIGGERING_ACTOR" }
  if (@('pull_request', 'push', 'workflow_dispatch') -cnotcontains $env:GITHUB_EVENT_NAME) { return "event is $env:GITHUB_EVENT_NAME" }
  return 'ok'
}

# This runner's own worker, no other runner's on the machine.
function Get-Workers {
  foreach ($p in [Diagnostics.Process]::GetProcessesByName('Runner.Worker')) {
    $path = $null
    try { $path = $p.MainModule.FileName } catch {}
    if ($path -and $path.StartsWith("$Root\", [StringComparison]::OrdinalIgnoreCase)) { $p }
  }
}

$why = 'unreadable event'
try { $why = [string](Get-Refusal) } catch { $why = 'unreadable event' }

if ($why -ceq 'ok') {
  [Console]::Out.WriteLine("Guard: $Owner's own job, allowed.")
  # The laptop is in use: everything the job starts inherits a priority below
  # normal, and the job waits (10 minutes at most) until 3 GB are free.
  try {
    foreach ($p in @(Get-Workers)) { $p.PriorityClass = 'BelowNormal' }
    if (-not $env:WOKE_GUARD_TEST) {
      for ($i = 0; $i -lt 40; $i++) {
        $free = [int]((Get-CimInstance Win32_OperatingSystem -ErrorAction Stop).FreePhysicalMemory / 1KB)
        if ($free -ge 3072) { break }
        [Console]::Out.WriteLine("The laptop has $free MB free, waiting for 3072.")
        [Threading.Thread]::Sleep(15000)
      }
    }
  } catch {}
  exit 0
}

try {
  $why = $why -replace '[^A-Za-z0-9 ._/-]', ''
  if ($why.Length -gt 200) { $why = $why.Substring(0, 200) }
  [Console]::Out.WriteLine("Guard: refused, $why.")
  [Threading.Thread]::Sleep(1000) # lets the line above reach the job's log
} catch {}
# Never goes on while the worker lives, so no step can start.
while ($true) {
  $left = @()
  try { $left = @(Get-Workers) } catch { $left = @($null) }
  if ($left.Count -eq 0) { break }
  foreach ($p in $left) { try { $p.Kill(); [void]$p.WaitForExit(2000) } catch {} }
  [Threading.Thread]::Sleep(100)
}
try { [IO.File]::AppendAllText("$Root\_diag\guard.log", "$([DateTime]::UtcNow.ToString('s'))Z refused run $($env:GITHUB_RUN_ID -replace '[^0-9]', ''): $why`r`n") } catch {}
exit 1
