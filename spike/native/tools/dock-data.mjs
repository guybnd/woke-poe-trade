// The toolbar's data (crates/dock/data) is made from the website's code. One new What's new line there and it is out of
// date, which only a release noticed, 25 minutes in. So check.mjs compares it whenever something it is made from changes:
// 9 s, nothing is compiled, but it needs renderer/node_modules.
import { existsSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

export const renderer = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../../renderer')
export const madeFrom = files => files.some(f => /^(renderer\/src|spike\/native\/goldens\/dock|spike\/native\/crates\/dock\/data)\//.test(f))
export const canRun = () => existsSync(path.join(renderer, 'node_modules/vitest'))
/** `run` as in check.mjs. What it has to say when the data is out of date, or nothing. */
export async function outOfDate (run) {
  const line = ['node_modules/vitest/vitest.mjs', 'run', '--config', '../spike/native/goldens/dock/dock.config.mts']
  const r = await run(process.execPath, line, { cwd: renderer, env: { ...process.env, WOKE_CHECK: '1' } })
  if (!r.code) return ''
  const why = r.out.filter(l => /out of date|Error/.test(l)).slice(0, 4)
  return `The toolbar's data doesn't match the website's code it is made from.\n${(why.length ? why : r.out.slice(-15)).join('\n')}\nFrom renderer/, this makes it anew: node ${line.join(' ')}`
}
