import { spawn } from 'child_process'

// woke: reports the process name of the foreground window each time it
// changes, from a small PowerShell loop. Started only for a screen snip
// (snip-hold.ts) and stopped as soon as it's done, so it costs nothing in play.
// The loop ends by itself when this app is gone, or after MAX_S seconds (the hold stops it well before).
const MAX_S = 300

const SCRIPT = `
$ErrorActionPreference = 'SilentlyContinue'
Add-Type -Namespace WokeFg -Name U -MemberDefinition '[DllImport("user32.dll")] public static extern System.IntPtr GetForegroundWindow(); [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(System.IntPtr h, out uint p);'
$last = $null
$until = (Get-Date).AddSeconds(${MAX_S})
while ((Get-Date) -lt $until) {
  if (-not (Get-Process -Id ${process.pid})) { break }
  $procId = [uint32]0
  [void][WokeFg.U]::GetWindowThreadProcessId([WokeFg.U]::GetForegroundWindow(), [ref]$procId)
  $name = ''
  if ($procId -ne 0) { $name = (Get-Process -Id $procId).ProcessName }
  if ($name -ne $last) { [Console]::Out.WriteLine("fg:" + $name); [Console]::Out.Flush(); $last = $name }
  Start-Sleep -Milliseconds 120
}
`

export type StartForegroundWatch = (onName: (name: string) => void, onFail: (why: string) => void) => () => void

export const startForegroundWatch: StartForegroundWatch = (onName, onFail) => {
  let stopped = false
  const ps = spawn('powershell.exe', ['-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'Bypass', '-EncodedCommand', Buffer.from(SCRIPT, 'utf16le').toString('base64')], {
    windowsHide: true,
    stdio: ['ignore', 'pipe', 'ignore']
  })
  const fail = (why: string) => {
    if (stopped) return
    stopped = true
    ps.kill()
    onFail(why)
  }
  ps.on('error', (err) => { fail(err.message) })
  ps.on('exit', () => { fail('watcher ended') })
  let buf = ''
  ps.stdout.setEncoding('utf8')
  ps.stdout.on('data', (chunk: string) => {
    buf += chunk
    let nl: number
    while ((nl = buf.indexOf('\n')) >= 0) {
      const line = buf.slice(0, nl).trim()
      buf = buf.slice(nl + 1)
      if (line.startsWith('fg:') && !stopped) onName(line.slice(3))
    }
  })
  return () => {
    if (stopped) return
    stopped = true
    ps.kill()
  }
}
