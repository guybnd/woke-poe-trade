// Today's side of calls.mjs: main's own code, with Electron and the PC made up.
import readline from 'readline'
import { app, clipboard, net, shell } from 'electron'
import { buildIssue } from '../../../../ipc/issue-report'
import { cachedLiveData, checkLiveData } from '../../../../main/src/woke/live-data'
import { labLayoutImage } from '../../../../main/src/woke/lab-layout'
import { checkLatestRelease } from '../../../../main/src/woke/update-check'
import { dismissCrashes, noteRendererError, noteUiTrace, openCrashFolder, openReport, pendingCrash, userIssue, attachCrashLogger } from '../../../../main/src/woke/crash-reports'
import { setActiveGame } from '../../../../main/src/woke/game'
import path from 'path'

let web: Record<string, { status: number, body: string }> = {}
let asked: string[] = []
let calls: string[][] = []
const ask = async (url: string) => {
  asked.push(url)
  if (!web[url]) throw new Error('no network')
  return new Response(web[url].body, { status: web[url].status })
}
Object.assign(net, { fetch: ask })
Object.assign(shell, { openExternal: async (u: string) => { calls.push(['openExternal', u]) }, openPath: async (p: string) => { calls.push(['openPath', path.basename(p)]); return '' } })
Object.assign(clipboard, { writeText: (t: string) => { calls.push(['copy', t]) } })
const log = { history: '', write (l: string) { this.history += l + '\n' } }
attachCrashLogger(log as never)

const ops: Record<string, (a: any) => Promise<unknown>> = { // eslint-disable-line @typescript-eslint/no-explicit-any
  'issue-report': async a => await userIssue(a),
  'crash-pending': async () => pendingCrash(),
  'crash-dismiss': async () => { dismissCrashes(); return true },
  'crash-report': async a => { await openReport(a?.id ?? null, a?.context, a?.names); return true },
  'crash-folder': async () => { await openCrashFolder(); return true },
  'renderer-error': async a => { noteRendererError(String(a.text)); return true },
  'ui-trace': async a => { noteUiTrace(String(a.text)); return true },
  'live-data-cached': async a => await cachedLiveData(a),
  'live-data-check': async a => await checkLiveData(a, ask as never),
  'lab-layout-image': async a => await labLayoutImage(a),
  'update-check': async () => await checkLatestRelease('1.330.47', ask as never)
}
const say = (v: unknown) => { process.stdout.write(JSON.stringify(v) + '\n') }

void (async () => {
  for await (const line of readline.createInterface({ input: process.stdin })) {
    const m = JSON.parse(line)
    if (m.issue) { say(buildIssue(m.issue, m.names, m.limit)); continue }
    if (m.start) {
      process.env.WOKE_FAKE_USER_DATA = m.start
      app.getVersion = () => '1.330.47'
      setActiveGame(m.poe2 ? 'poe2' : 'poe1')
      say({})
      continue
    }
    web = m.web ?? {}; asked = []; calls = []
    let got
    try { got = { data: (await ops[m.op](m.args)) ?? null } } catch (e) { got = { error: e instanceof Error ? e.message : String(e) } }
    say({ got, asked: asked.sort(), shell: calls })
  }
})()
