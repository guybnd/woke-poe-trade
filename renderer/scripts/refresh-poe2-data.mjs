// Refreshes PoE 2's item and stat data (public/data/poe2/en) from Exiled
// Exchange 2 (https://github.com/Kvan7/Exiled-Exchange-2, MIT) in one go, so a
// game patch (like 1.0 on Dec 11, WOKEPOET-736) is just a rerun:
//
//   node scripts/refresh-poe2-data.mjs [--repo <EE2 clone>] [--ref <git ref>] [--no-fetch]
//
// 1. Fetches the EE2 clone (--repo, else $EE2_REPO, else E:/Git/woke/scratch/ee2/repo,
//    else a fresh clone in the temp folder) and reads its English data at --ref
//    (default origin/dev: EE2 lands data updates on dev weeks before master).
// 2. Re-saves items.ndjson and stats.ndjson as compact JSON lines.
// 3. Rebuilds client_strings.js (build-poe2-client-strings.mjs).
// 4. Writes the EE2 commit and date into public/data/poe2/README.md.
// 5. Prints what changed (items and stats added, dropped and changed) to review.
//
// The .index.bin files rebuild on their own (vite plugin, test setup). Then run
// `npx vitest run test/woke/poe2-` and read every new copy in testing/fixtures/poe2.
// If EE2 lags a patch, poe2db.tw has the new bases and mods: add fixtures for them
// and wait for EE2, rather than hand-editing the data (the next rerun would undo it).
import fs from 'fs'
import os from 'os'
import path from 'path'
import { execFileSync } from 'child_process'
import { fileURLToPath } from 'url'
import { buildSheet } from './build-poe2-client-strings.mjs'

const DATA = path.join(path.dirname(fileURLToPath(import.meta.url)), '../public/data')
const OUT = path.join(DATA, 'poe2/en')
const EE2_URL = 'https://github.com/Kvan7/Exiled-Exchange-2.git'
const EE2_DATA = 'renderer/public/data/en'
const SOURCE_LINE = /\(https:\/\/github\.com\/Kvan7\/Exiled-Exchange-2, MIT, [^)]*\)/

/** Compact JSON lines, one object per line, LF, trailing newline. */
export function compactNdjson (text) {
  const lines = text.split(/\r?\n/).filter(l => l.trim() !== '')
  return lines.map((l, i) => {
    try {
      return JSON.stringify(JSON.parse(l))
    } catch (e) {
      throw new Error(`line ${i + 1} is not JSON: ${String(e)}`)
    }
  }).join('\n') + '\n'
}

const itemKey = (o) => `${o.namespace}:${o.name}`
const statKeys = (o) => ('stats' in o ? o.stats : [o]).map(s => s.ref)

/** What changed between two ndjson texts, by item name or stat ref. */
export function diffData (oldText, newText, keysOf) {
  const index = (text) => {
    const out = new Map()
    for (const line of text.split(/\r?\n/)) {
      if (!line.trim()) continue
      const o = JSON.parse(line)
      for (const k of keysOf(o)) out.set(k, (out.get(k) ?? '') + JSON.stringify(o))
    }
    return out
  }
  const a = index(oldText)
  const b = index(newText)
  return {
    added: [...b.keys()].filter(k => !a.has(k)),
    dropped: [...a.keys()].filter(k => !b.has(k)),
    changed: [...b.keys()].filter(k => a.has(k) && a.get(k) !== b.get(k))
  }
}

export function setSource (readme, commit, date) {
  if (!SOURCE_LINE.test(readme)) throw new Error('README has no Exiled Exchange 2 source line to update')
  return readme.replace(SOURCE_LINE, `(https://github.com/Kvan7/Exiled-Exchange-2, MIT, commit ${commit}, ${date})`)
}

function git (repo, ...args) {
  return execFileSync('git', ['-C', repo, ...args], { encoding: 'utf8', maxBuffer: 256 * 1024 * 1024, timeout: 300_000 })
}

function findRepo (given) {
  for (const dir of [given, process.env.EE2_REPO, 'E:/Git/woke/scratch/ee2/repo']) {
    if (dir && fs.existsSync(path.join(dir, '.git'))) return dir
  }
  const dir = path.join(os.tmpdir(), 'woke-ee2-repo')
  if (!fs.existsSync(path.join(dir, '.git'))) {
    console.log(`cloning Exiled Exchange 2 into ${dir}`)
    execFileSync('git', ['clone', '--filter=blob:none', '--no-checkout', EE2_URL, dir], { stdio: 'inherit', timeout: 600_000 })
  }
  return dir
}

function arg (name) {
  const i = process.argv.indexOf(name)
  return i === -1 ? undefined : process.argv[i + 1]
}

function list (label, keys) {
  if (!keys.length) return
  console.log(`  ${label} (${keys.length}): ${keys.slice(0, 25).join(' | ')}${keys.length > 25 ? ' | …' : ''}`)
}

function main () {
  const repo = findRepo(arg('--repo'))
  const ref = arg('--ref') ?? 'origin/dev'
  if (!process.argv.includes('--no-fetch')) {
    git(repo, 'fetch', '--quiet', 'origin', '+refs/heads/dev:refs/remotes/origin/dev', '+refs/heads/master:refs/remotes/origin/master')
  }
  const commit = git(repo, 'rev-parse', '--short=7', `${ref}^{commit}`).trim()
  const date = git(repo, 'log', '-1', '--format=%cs', commit).trim()
  const show = (file) => git(repo, 'show', `${commit}:${EE2_DATA}/${file}`)
  console.log(`Exiled Exchange 2 ${ref} = ${commit} (${date}), from ${repo}`)

  for (const [file, keysOf] of [['items.ndjson', o => [itemKey(o)]], ['stats.ndjson', statKeys]]) {
    const target = path.join(OUT, file)
    const before = fs.readFileSync(target, 'utf8')
    const after = compactNdjson(show(file))
    const d = diffData(before, after, keysOf)
    fs.writeFileSync(target, after)
    console.log(`${file}: ${after.split('\n').length - 1} lines`)
    list('added', d.added)
    list('dropped', d.dropped)
    list('changed', d.changed)
  }

  const sheet = buildSheet(fs.readFileSync(path.join(DATA, 'en/client_strings.js'), 'utf8'), show('client_strings.js'))
  fs.writeFileSync(path.join(OUT, 'client_strings.js'), sheet)
  console.log('client_strings.js: rebuilt')

  const readme = path.join(DATA, 'poe2/README.md')
  fs.writeFileSync(readme, setSource(fs.readFileSync(readme, 'utf8'), commit, date))
  console.log('README.md: source set')
}

if (fileURLToPath(import.meta.url) === path.resolve(process.argv[1] ?? '')) main()
