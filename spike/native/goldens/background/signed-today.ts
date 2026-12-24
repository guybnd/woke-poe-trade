// Today's side of the comparison for what pathofexile.com knows: the real code
// from main/, on our clock and our site. crates/background/examples/signed.rs
// is the other side.
import { clock, settled, started } from './clock'
import readline from 'readline'
import { replied } from './electron-site'
import { initPersonal } from '../../../../main/src/woke/personal'
import type { PersonalControl } from '../../../../main/src/woke/personal'
import { parseTradeTag, tradeTraffic } from '../../../../main/src/woke/trade-traffic'
import { tradeAllowance } from '../../../../main/src/woke/trade-allowance'
import { setActiveGame } from '../../../../main/src/woke/game'

const say = (m: unknown) => { process.stdout.write(JSON.stringify(m) + '\n') }
const event = (topic: string, data: unknown) => { say({ name: 'MAIN->CLIENT::woke-event', payload: { topic, data } }) }
const handlers: Record<string, (args: any) => Promise<unknown>> = {}
const gameLog: { onLines: ((lines: string[]) => void) | null } = { onLines: null }
let personal: PersonalControl
let token: number | undefined

async function hear (m: any) {
  if (m.start) {
    process.env.WOKE_FAKE_USER_DATA = m.start.kept
    clock.set(m.start.now)
    setActiveGame(m.start.game)
    // As in main/src/woke/index.ts.
    tradeTraffic.listen((kind, status, headers, tag) => { tradeAllowance.record(kind, status, headers, { source: 'overlay', tool: tag.tool, category: tag.type }) })
    tradeAllowance.listen((data) => { event('trade-allowance', data) })
    handlers['trade-allowance'] = async () => tradeAllowance.snapshot()
    personal = initPersonal({
      register: (op, handler) => { handlers[op] = handler as any },
      unregister: (op) => { delete handlers[op] },
      broadcast: event,
      logger: { write: (line: string) => { say({ log: line }) } } as any,
      gameLog,
      signOut: async () => { say({ signOut: true }) }
    })
    handlers['personal-flag'] = async () => personal.state()
    handlers['personal-set'] = async (args) => await personal.setOn(args?.on === true)
    handlers['experimental-set'] = async (args) => await personal.setUnlocked(args?.unlocked === true)
    // It reads the saved account by itself, and says "signed out" until it has.
    started(() => { say({ name: 'ready', payload: null }) })
  } else if (m.settle) settled(() => { say({ settled: true }) })
  else if (m.hold != null) clock.hold(m.hold)
  else if (m.now) clock.set(m.now)
  else if (m.reply) replied(m.reply)
  else if (m.lines) gameLog.onLines?.(m.lines)
  else if (m.tradeStarts) token = tradeTraffic.started()
  else if (m.tradeEnds) {
    const { kind, status, headers, tag } = m.tradeEnds
    if (status) tradeTraffic.ended(kind, status, headers, token, parseTradeTag(tag))
    else tradeTraffic.failed(token)
  } else if (m.ask) {
    const { id, op, args } = m.ask
    const from = performance.now()
    let payload
    try {
      payload = handlers[op] ? { id, ok: true, data: await handlers[op](args) } : { id, ok: false, error: `Unknown op: ${op}` }
    } catch (e) {
      payload = { id, ok: false, error: e instanceof Error ? e.message : String(e) }
    }
    JSON.stringify(payload)
    say({ name: 'MAIN->CLIENT::woke-response', payload, ms: performance.now() - from })
  }
}

readline.createInterface({ input: process.stdin }).on('line', (l) => { void hear(JSON.parse(l)) }).on('close', () => process.exit(0))
