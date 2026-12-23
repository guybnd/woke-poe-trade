// Saving goldens. Every capture runs twice and must come out the same.
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import { expect } from 'vitest'

const here = __dirname
const gz = (text: string) => gzipSync(text, { level: 9 })

export function saveJson (name: string, twice: () => unknown) {
  const a = JSON.stringify(twice())
  expect(JSON.stringify(twice()) === a, `${name} isn't stable`).toBe(true)
  fs.writeFileSync(path.join(here, `${name}.json.gz`), gz(a))
}

// Many filter files that share most of their lines: each line once, and each
// file as runs [first line, how many] into that list.
export interface TextCase { id: string, input?: unknown, text: string }
export function saveTexts (name: string, a: TextCase[], b: TextCase[]) {
  expect(a.map(x => x.id)).toEqual(b.map(x => x.id))
  for (const [i, x] of a.entries()) expect(x.text === b[i].text, `${name} ${x.id} isn't stable`).toBe(true)
  const at = new Map<string, number>()
  const lines: string[] = []
  const cases = a.map(({ id, input, text }) => {
    const runs: number[] = []
    for (const l of text.split('\n')) {
      let n = at.get(l)
      const next = runs.length ? runs[runs.length - 2] + runs[runs.length - 1] : -1
      // The same line can be at several places; go on with the run when it fits.
      if (next >= 0 && lines[next] === l) n = next
      if (n == null) { n = lines.length; lines.push(l); at.set(l, n) }
      if (n === next) runs[runs.length - 1]++
      else runs.push(n, 1)
    }
    return { id, input, runs }
  })
  fs.writeFileSync(path.join(here, `${name}.json.gz`), gz(JSON.stringify({ lines, cases })))
}
