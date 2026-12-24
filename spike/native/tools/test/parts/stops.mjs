// Before anything else: the app itself stops rather than use a real folder. The
// starts here go wrong on purpose, the harmless one first; the first that doesn't
// stop ends the whole run.
import { NotReached } from '../runner.mjs'

const TRIES = [
  ['WOKE_TEST_HOME missing', { WOKE_TEST_HOME: null }],
  ['WOKE_NATIVE_KEPT missing', { WOKE_NATIVE_KEPT: null }],
  ["WOKE_TEST_HOME a folder that isn't there", { WOKE_TEST_HOME: 'gone' }],
  ['both missing', { WOKE_TEST_HOME: null, WOKE_NATIVE_KEPT: null }]
]
export default [{
  name: 'guard', first: true, start: 20000,
  open: async ctx => {
    if (!ctx.guarded) throw new NotReached('no guard in this build')
    return { log: [], close: async () => null, picture: async () => false }
  },
  parts: [{
    id: 'guard-stops', limit: 90000,
    proves: { shows: "Started as a test without a made-up user's folder or one of its own, the app ends with code 78 at once, keeps nothing, and no real folder changed.", not: 'Real folders given by name: only the unit tests of crates/home try those.' },
    run: async (s, finds, ctx) => {
      for (const [name, change] of TRIES) {
        const r = await ctx.startWrong(change)
        s.log.push(`-- ${name}`, ...r.log)
        const fine = finds.check(`${name}: the app stops itself`, r.code === 78 && r.said, `code ${r.code}, ${r.said ? 'with' : 'without'} its line, after ${r.ms} ms`) &
          finds.check(`${name}: nothing was written`, !r.wrote.length, r.wrote.slice(0, 10).join(', ')) &
          finds.check(`${name}: no real folder changed`, !r.changed, r.changed ?? '')
        if (!fine) { finds.stop(`the app's own guard didn't hold with ${name}. Nothing else is started.`); return 'the guard failed' }
      }
      return 'rested'
    }
  }]
}]
