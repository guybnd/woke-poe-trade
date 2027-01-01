#!/usr/bin/env node
// The words a branch gives players.
//   node tools/words.mjs                  every text this branch adds or changes, old and new, committed or not
//   node tools/words.mjs --base <commit>  since that commit instead
//   node tools/words.mjs shrink           takes out of names-owed.json what is gone or right now
// The rules: handbook/wording.md. What a check can find is marked with !; a fresh reviewer reads the rest.
import { execFileSync } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { everyText, reads, texts, wrongName } from './test/names.mjs'

const native = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..'), top = path.resolve(native, '../..')
const CRATES = 'spike/native/crates/', OWED = path.join(native, 'tools/test/names-owed.json')
const SAID = { heading: 'heading', button: 'button', menu: 'menu row', label: 'name', empty: 'empty state', line: 'grey line', passes: 'hover or message', note: 'note', '': 'other' }

/** The texts of a file as it was or is. Notes and What's new lines are read whole. */
export function textsOf (file, code) {
  if (!code) return []
  if (file.startsWith(CRATES)) return reads(file.slice(CRATES.length)) ? texts(code).filter(t => t.kind !== 'inside' && (t.kind || / |^[A-Z][a-z]+$/.test(t.text))) : []
  if (/^release-notes\/(?!README).*\.md$/.test(file)) return code.split('\n').map((text, i) => ({ line: i + 1, text: text.trim(), kind: 'note' })).filter(t => t.text)
  if (/\/tab-bar\/news\/.*\.ts$/.test(file) && !/\.test\.ts$/.test(file)) return [...code.matchAll(/\/\/[^\n]*|'((?:\\.|[^'\\])*)'|"((?:\\.|[^"\\])*)"|`((?:\\.|[^`\\])*)`/g)].map(m => ({ line: code.slice(0, m.index).split('\n').length, text: (m[1] ?? m[2] ?? m[3] ?? '').replace(/\\'/g, "'"), kind: 'note' })).filter(t => t.text.includes(' '))
  return []
}
const near = (a, b) => { const x = new Set(a.toLowerCase().split(/\W+/)), y = new Set(b.toLowerCase().split(/\W+/)), same = [...x].filter(w => w && y.has(w)).length; return same / Math.max(x.size, y.size) }
/** What is new in one file, each with the text it most likely replaces. `files`: [{ file, was, now }]. */
export function changes (files) {
  const gone = [], come = []
  for (const { file, was, now } of files) {
    const old = textsOf(file, was), left = old.map(t => t.text)
    for (const t of textsOf(file, now)) { const i = left.indexOf(t.text); if (i < 0) come.push({ file, ...t }); else left.splice(i, 1) }
    gone.push(...left.map(text => ({ file, text, kind: old.find(t => t.text === text).kind })))
  }
  // Moved to another file: no change.
  for (let i = come.length; i--;) { const at = gone.findIndex(g => g.text === come[i].text); if (at >= 0) { gone.splice(at, 1); come.splice(i, 1) } }
  for (const t of come) {
    const best = gone.filter(g => g.file === t.file).map(g => [near(g.text, t.text) + (g.kind === t.kind ? 0.1 : 0), g]).sort((a, b) => b[0] - a[0])[0]
    if (best?.[0] > 0.35) { t.old = best[1].text; gone.splice(gone.indexOf(best[1]), 1) }
  }
  return { come, gone }
}
/** `names-owed.json` as it may be after this: nothing in it that is gone or right. */
export const shrunk = (owed, found) => { const now = new Set(found.map(f => `${f.file}|${f.text}`)); return owed.filter(o => now.has(`${o.file}|${o.text}`)) }
export const foundNames = dir => everyText(dir).map(t => ({ file: t.file, line: t.line, text: t.text, kind: t.kind, why: wrongName(t.kind, t.text).join('; ') })).filter(t => t.why)
/** One entry on each line, so that two branches that each take some out don't meet. */
export const written = owed => '[\n' + owed.map(o => JSON.stringify(o)).join(',\n') + '\n]\n'

function main (argv) {
  if (argv[0] === 'shrink') {
    const owed = JSON.parse(fs.readFileSync(OWED, 'utf8')), left = shrunk(owed, foundNames(native))
    fs.writeFileSync(OWED, written(left)); return console.log(`${owed.length - left.length} taken out, ${left.length} left`)
  }
  const git = (...a) => execFileSync('git', a, { cwd: top, encoding: 'utf8', maxBuffer: 1 << 28, stdio: ['ignore', 'pipe', 'ignore'] })
  const at = argv.indexOf('--base'), base = at < 0 ? git('merge-base', 'origin/master', 'HEAD').trim() : argv[at + 1]
  const show = f => { try { return git('show', `${base}:${f}`) } catch { return '' } }, read = f => { try { return fs.readFileSync(path.join(top, f), 'utf8') } catch { return '' } }
  const names = [...new Set((git('diff', '--name-only', '--no-renames', '-z', base) + git('ls-files', '--others', '--exclude-standard', '-z')).split('\0').filter(Boolean))]
  const { come, gone } = changes(names.map(file => ({ file, was: show(file), now: read(file) })))
  let file, marked = 0
  for (const t of come) {
    if (t.file !== file) console.log(`\n${(file = t.file).replace(CRATES, '')}`)
    const why = wrongName(t.kind, t.text).join('; '); if (why) marked++
    console.log(`  ${why ? '!' : ' '} ${t.line} [${SAID[t.kind]}] ${t.old ? `${JSON.stringify(t.old)} -> ` : ''}${JSON.stringify(t.text)}${why ? `\n      ${why}` : ''}`)
  }
  if (gone.length) console.log(`\nGone: ${gone.map(g => JSON.stringify(g.text)).join(', ')}`)
  console.log(`\n${come.length} texts added or changed, ${marked} marked.${come.length ? ' Before anyone sees them: a fresh reviewer reads this print against handbook/wording.md.' : ''}`)
}
if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) main(process.argv.slice(2))
