// Today's app's side of the comparison: the real code from main/, with no
// window. Commands come in on stdin as JSON lines and every message for the
// page goes out on stdout, exactly as crates/background/examples/serve.rs does.
import readline from 'readline'
import { GameLogWatcher } from '../../../../main/src/host-files/GameLogWatcher'
import { findGameLogs } from '../../../../main/src/woke/game-log-finder'
import { readGameLogTail } from '../../../../main/src/woke/game-log-tail'
import { readLogRange } from '../../../../main/src/woke/game-log-range'
import { sessionHandlers } from '../../../../main/src/woke/session-store'
import { tradeLogHandlers } from '../../../../main/src/woke/trade-log'
import { deathRecapHandlers } from '../../../../main/src/woke/death-recap-store'
import { marketHandlers, trimOldSnapshots } from '../../../../main/src/woke/market-store'
import { isGame, pathForActiveGame, setActiveGame } from '../../../../main/src/woke/game'

type Handler = (args: any) => Promise<unknown>

const say = (name: string, payload: unknown, more = {}) => { process.stdout.write(JSON.stringify({ name, payload, ...more }) + '\n') }
const server: any = { onEventAnyClient () {}, sendEventTo: (_to: string, e: { name: string, payload: unknown }) => { say(e.name, e.payload) } }
const logger: any = { write () {} }

let log: GameLogWatcher
const handlers: Record<string, Handler> = {
  // As registered in main/src/woke/index.ts and setup.ts.
  'game-log-tail': async (args) => await readGameLogTail(log, args ?? undefined),
  'game-log-range': async (args) => await readLogRange(log.actualPath, Number(args?.from), Number(args?.to), args?.sessions === true),
  'setup-game-logs': async (args) => await findGameLogs({ ...(isGame(args?.game) ? { game: args.game } : {}), quick: args?.quick === true }),
  ...sessionHandlers as Record<string, Handler>,
  ...tradeLogHandlers as Record<string, Handler>,
  ...deathRecapHandlers as Record<string, Handler>,
  ...marketHandlers as Record<string, Handler>
}

async function hear (m: any) {
  if (m.start) {
    process.env.WOKE_FAKE_USER_DATA = m.start.kept
    setActiveGame(m.start.game)
    log = new GameLogWatcher(server, logger)
    say('ready', null)
  } else if (m.config) {
    if (m.config.wokeGameLog === false) await log.stop()
    else await log.restart(pathForActiveGame(m.config.clientLog))
  } else if (m.gameStarted) {
    await log.gameStarted()
  } else if (m.trim) {
    say('trimmed', await trimOldSnapshots(m.trim))
  } else if (m.ask) {
    const { id, op, args } = m.ask
    const from = performance.now()
    let payload
    try {
      const handler = handlers[op]
      payload = handler ? { id, ok: true, data: await handler(args) } : { id, ok: false, error: `Unknown op: ${op}` }
    } catch (e) {
      payload = { id, ok: false, error: e instanceof Error ? e.message : String(e) }
    }
    // The time to an answer as text, ready for the page.
    JSON.stringify(payload)
    say('MAIN->CLIENT::woke-response', payload, { ms: performance.now() - from })
  }
}

readline.createInterface({ input: process.stdin }).on('line', (l) => { void hear(JSON.parse(l)) }).on('close', () => process.exit(0))
