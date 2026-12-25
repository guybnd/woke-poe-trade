// A stash read an hour ago for the Net worth card's chart (toolbar.mjs, dock-cards/hovers):
// the files a read leaves behind, with the name of the account it was of. Nobody is signed in and no site is asked.
import fs from 'node:fs'
import path from 'node:path'

const MIN = 60000
/** Whose stash it is. */
export const NAME = 'Tester#1234'
/** Seven reads, ten minutes apart, each worth more than the one before. */
export function reads (now = Date.now()) {
  return Array.from({ length: 7 }, (_, i) => ({
    at: now - (62 - i * 10) * MIN, chaos: 4000 + i * 150, divine: 150, byCategory: { currency: 4000 + i * 150, fragments: 0, cards: 0, gear: 0, other: 0 },
    netChaos: i ? 150 : null, top: [`${i + 1} × Chaos Orb`]
  }))
}
/** Turns the stash reader on for the start to come. It stays signed out. */
export const readerOn = kept => fs.writeFileSync(path.join(kept, 'personal.flag'), '')
/** The files, before the start. */
export function leaveReads (kept, league, points = reads()) {
  const at = points.at(-1).at
  const put = (file, value) => { const f = path.join(kept, file); fs.mkdirSync(path.dirname(f), { recursive: true }); fs.writeFileSync(f, JSON.stringify(value)) }
  put(`woke-personal/stash/${league}.json`, { version: 1, league, account: NAME, listedAt: at, tabs: [{ id: 'aa01', name: 'Currency', type: 'CurrencyStash', colour: null, readAt: at, items: [] }] })
  put('woke-personal/account.json', { account: NAME })
  put(`woke-docs/net-worth/${league}.json`, { days: {}, today: { day: '', points: [] }, countedReadAt: at, lastDiff: null })
  put(`woke-docs/net-worth/${league}-ledger.json`, { points, diffs: [], tabChaos: { prev: {}, last: {} } })
}
