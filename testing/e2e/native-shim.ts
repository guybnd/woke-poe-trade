// The script the native app starts its page with (crates/pages/src/lib.rs,
// `script`), for tests that run it on the real page.
import fs from 'fs'
import { fileURLToPath } from 'url'

const PARTS = fileURLToPath(new URL('../../spike/native/crates/pages/src/', import.meta.url))
const part = (name: string) => fs.readFileSync(PARTS + name, 'utf8')
/** Never past the mark in silence: the page would then be another than the app's. */
function put (text: string, mark: string, by: string): string {
  if (!text.includes(mark)) throw new Error(`the page's script has no ${mark} any more`)
  return text.replace(mark, () => by)
}
/** crates/app/src/host.rs, `NATIVE`. */
const NATIVE = ['menu', 'price-check', 'woke-loot-filter', 'big-hit', 'tree-marks', 'scan-marks', 'notices']

/** `line`: the test talks to the page over the fake app's own line. */
export function pageScript ({ line = false } = {}): string {
  let s = put(part('shim.js'), '/*setup*/{ key: null, native: [], alone: [] }', JSON.stringify({ key: null, native: NATIVE, alone: [] }))
  s = put(s, '/*unsaved*/', part('unsaved.js'))
  s = put(s, '/*holds*/', part('holds.js'))
  return line ? put(s, "'wss://woke.invalid/events'", "'ws://' + location.host + '/events'") : s
}
