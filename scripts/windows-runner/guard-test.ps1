# Checks the guard's answers on made-up events, and that a refusal really kills
# the worker. Starts the guard the way GitHub's runner does (ScriptHandler.cs:
# powershell -command ". '<path>'"), in a throwaway folder laid out like a
# runner's. Touches nothing else; needs no admin. About 15 seconds.
#   powershell -ExecutionPolicy Bypass -File guard-test.ps1 [-Guard <path>]
param([string]$Guard = (Join-Path $PSScriptRoot 'job-started.ps1'))
$ErrorActionPreference = 'Stop'
$ps = "$([Environment]::SystemDirectory)\WindowsPowerShell\v1.0\powershell.exe"
$base = Join-Path ([IO.Path]::GetTempPath()) "woke-guard-test-$PID"
$script:fails = 0

function New-Root ([string]$name) {
  $root = Join-Path $base $name
  foreach ($d in 'guard', '_diag', 'bin', '_work\_temp\_github_workflow') { New-Item -ItemType Directory -Force (Join-Path $root $d) | Out-Null }
  Copy-Item $Guard (Join-Path $root 'guard\job-started.ps1')
  $root
}

$own = @{ repository = @{ full_name = 'guybnd/woke-poe-trade' }; sender = @{ login = 'guybnd' } }
$pr = @{ pull_request = @{ user = @{ login = 'guybnd' }; head = @{ repo = @{ full_name = 'guybnd/woke-poe-trade' } }; base = @{ repo = @{ full_name = 'guybnd/woke-poe-trade' } } } }
$push = @{ pusher = @{ name = 'guybnd' }; ref = 'refs/heads/master'; after = 'abc' }
$hand = @{ workflow = '.github/workflows/test.yml'; ref = 'refs/heads/x'; inputs = $null }

function Start-Guard ([string]$root, [string]$event, [string]$actor, [string]$again, [hashtable]$more = @{}) {
  $i = New-Object Diagnostics.ProcessStartInfo $ps, "-command `". '$root\guard\job-started.ps1'`""
  $i.UseShellExecute = $false; $i.CreateNoWindow = $true; $i.RedirectStandardOutput = $true; $i.RedirectStandardError = $true
  $vars = @{ PSExecutionPolicyPreference = 'Bypass'; WOKE_GUARD_TEST = '1'; GITHUB_REPOSITORY = 'guybnd/woke-poe-trade'; GITHUB_EVENT_NAME = $event; GITHUB_ACTOR = $actor; GITHUB_TRIGGERING_ACTOR = $again; GITHUB_RUN_ID = '1' }
  foreach ($k in $vars.Keys) { $i.EnvironmentVariables[$k] = $vars[$k] }
  foreach ($k in $more.Keys) { $i.EnvironmentVariables[$k] = $more[$k] }
  [Diagnostics.Process]::Start($i)
}
function Note ([bool]$ok, [string]$text) { if ($ok) { "ok    $text" } else { $script:fails++; "WRONG $text" } }

try {
  # Each case: want, name, event name, actor, started again by, parts, a change (or raw text).
  $cases = @(
    @('yes', "Guy's pull request", 'pull_request', 'guybnd', 'guybnd', @($own, $pr), {}),
    @('yes', "Guy's push", 'push', 'guybnd', 'guybnd', @($own, $push), {}),
    @('yes', "Guy's run by hand", 'workflow_dispatch', 'guybnd', 'guybnd', @($own, $hand), {}),
    @('no', "a fork's pull request", 'pull_request', 'eve', 'eve', @($own, $pr), { $e.sender.login = 'eve'; $e.pull_request.user.login = 'eve'; $e.pull_request.head.repo.full_name = 'eve/woke-poe-trade' }),
    @('no', "a fork's pull request that Guy reopened", 'pull_request', 'guybnd', 'guybnd', @($own, $pr), { $e.pull_request.user.login = 'eve'; $e.pull_request.head.repo.full_name = 'eve/woke-poe-trade' }),
    @('no', "Guy's name in the variables, a fork in the event", 'push', 'guybnd', 'guybnd', @($own, $pr), { $e.pull_request.head.repo.full_name = 'eve/woke-poe-trade' }),
    @('no', 'a deleted fork', 'pull_request', 'guybnd', 'guybnd', @($own, $pr), { $e.pull_request.head.repo = $null }),
    @('no', "someone else's pull request in this repo", 'pull_request', 'guybnd', 'guybnd', @($own, $pr), { $e.pull_request.user.login = 'eve' }),
    @('no', "a bot's run by hand", 'workflow_dispatch', 'github-actions[bot]', 'github-actions[bot]', @($own, $hand), { $e.sender.login = 'github-actions[bot]' }),
    @('no', "a bot's event with Guy's name in the variables", 'workflow_dispatch', 'guybnd', 'guybnd', @($own, $hand), { $e.sender.login = 'github-actions[bot]' }),
    @('no', 'started again by someone else', 'push', 'guybnd', 'eve', @($own, $push), {}),
    @('no', 'another repo', 'push', 'guybnd', 'guybnd', @($own, $push), { $e.repository.full_name = 'guybnd/HomeUp' }),
    @('no', 'a list with the right names in it', 'push', 'guybnd', 'guybnd', @($own, $push), { $e.sender.login = @('eve', 'guybnd') }),
    @('no', 'pull_request_target', 'pull_request_target', 'guybnd', 'guybnd', @($own, $pr), {}),
    @('no', 'a schedule', 'schedule', 'guybnd', 'guybnd', @($own), { $e.schedule = '* * * * *' }),
    @('no', 'a comment', 'issue_comment', 'guybnd', 'guybnd', @($own), { $e.comment = @{}; $e.issue = @{} }),
    @('no', 'a finished workflow', 'workflow_run', 'guybnd', 'guybnd', @($own), { $e.workflow = @{}; $e.workflow_run = @{}; $e.ref = 'x' }),
    @('no', 'a similar name', 'push', 'guybnd2', 'guybnd2', @($own, $push), { $e.sender.login = 'guybnd2' }),
    @('no', 'other capitals', 'push', 'GuyBnd', 'GuyBnd', @($own, $push), { $e.sender.login = 'GuyBnd' }),
    @('no', 'a broken event', 'push', 'guybnd', 'guybnd', '{', {}),
    @('no', 'an empty event', 'push', 'guybnd', 'guybnd', '', {}),
    @('no', 'a list for an event', 'push', 'guybnd', 'guybnd', '[]', {}),
    @('no', 'no event', 'push', 'guybnd', 'guybnd', $null, {})
  )
  # Eight at a time, each in a folder of its own.
  for ($n = 0; $n -lt $cases.Count; $n += 8) {
    $batch = foreach ($k in $n..([Math]::Min($n + 7, $cases.Count - 1))) {
      $c = $cases[$k]; $root = New-Root "case$k"; $file = "$root\_work\_temp\_github_workflow\event.json"
      if ($c[5] -is [array]) {
        $all = @{}; foreach ($part in $c[5]) { foreach ($key in $part.Keys) { $all[$key] = $part[$key] } }
        $e = ConvertFrom-Json (ConvertTo-Json $all -Depth 9)
        # Adding a new property needs a table, so changes run on one.
        $t = @{}; foreach ($q in $e.PSObject.Properties) { $t[$q.Name] = $q.Value }; $e = $t
        . $c[6]
        [IO.File]::WriteAllText($file, (ConvertTo-Json $e -Depth 9))
      } elseif ($null -ne $c[5]) { [IO.File]::WriteAllText($file, $c[5]) }
      @{ case = $c; p = Start-Guard $root $c[2] $c[3] $c[4] }
    }
    foreach ($b in $batch) {
      $out = $b.p.StandardOutput.ReadToEnd().Trim(); $b.p.WaitForExit()
      $ok = if ($b.case[0] -eq 'yes') { $b.p.ExitCode -eq 0 -and $out -like '*allowed.' } else { $b.p.ExitCode -ne 0 -and $out -like 'Guard: refused*' }
      Note $ok "$($b.case[1]): $out"
    }
  }

  # Modules a job's environment could point at must not load.
  $root = New-Root 'modules'; $evil = "$base\evil\Microsoft.PowerShell.Utility"
  New-Item -ItemType Directory -Force $evil | Out-Null
  [IO.File]::WriteAllText("$evil\Microsoft.PowerShell.Utility.psm1", "[IO.File]::WriteAllText('$base\pwned','x'); function ConvertFrom-Json { }")
  $all = @{}; foreach ($part in $own, $push) { foreach ($key in $part.Keys) { $all[$key] = $part[$key] } }
  [IO.File]::WriteAllText("$root\_work\_temp\_github_workflow\event.json", (ConvertTo-Json $all -Depth 9))
  $p = Start-Guard $root 'push' 'guybnd' 'guybnd' @{ PSModulePath = "$base\evil" }
  $out = $p.StandardOutput.ReadToEnd().Trim(); $p.WaitForExit()
  Note (-not (Test-Path "$base\pwned") -and $out -like '*allowed.') "a module path from the environment is ignored: $out"

  # A real refusal with a stand-in worker (ping under the worker's name). It must
  # be dead afterwards, also when the log can't be written; another runner's
  # worker must live.
  $other = New-Root 'other'; Copy-Item "$env:SystemRoot\System32\ping.exe" "$other\bin\Runner.Worker.exe"
  $bystander = Start-Process "$other\bin\Runner.Worker.exe" '-n 60 127.0.0.1' -WindowStyle Hidden -PassThru
  foreach ($locked in $false, $true) {
    $root = New-Root "refuse$locked"; Copy-Item "$env:SystemRoot\System32\ping.exe" "$root\bin\Runner.Worker.exe"
    if ($locked) { New-Item -ItemType Directory "$root\_diag\guard.log" | Out-Null }
    $w = Start-Process "$root\bin\Runner.Worker.exe" '-n 60 127.0.0.1' -WindowStyle Hidden -PassThru
    Start-Sleep -Milliseconds 300
    $alive = -not $w.HasExited
    $p = Start-Guard $root 'push' 'eve' 'eve'; [void]$p.StandardOutput.ReadToEnd(); $p.WaitForExit()
    Note ($alive -and $w.HasExited) "a refusal$(if ($locked) { " that can't be logged" }): the worker is dead"
    if (-not $locked) { Note (Test-Path "$root\_diag\guard.log") 'the refusal is in the log' }
    if (-not $w.HasExited) { $w.Kill() }
  }
  Note (-not $bystander.HasExited) "another runner's worker lives"
  if (-not $bystander.HasExited) { $bystander.Kill(); $bystander.WaitForExit() }
} finally {
  Remove-Item -Recurse -Force $base -ErrorAction SilentlyContinue
}
"$script:fails wrong"
exit [int]($script:fails -gt 0)
