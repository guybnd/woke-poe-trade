// Keeps both games' English item and stat data current, from the game's own
// files (scripts/game-data) and the trade site's lists. Nothing here reads
// another project. Run by .github/workflows/english-data.yml every three hours,
// or by hand on any machine:
//
//   npm ci --prefix scripts/game-data             (once)
//   node scripts/refresh-english-data.mjs          refresh the files here
//     --game poe1|poe2   one game (default: both)
//     --pr               then put the change on the english-data branch and open
//                        or update its pull request (needs gh; run it from an
//                        up to date master with no changes of your own: the
//                        files here go back to how they were)
//
// The work is done by renderer/scripts/refresh-poe1-items.mjs,
// refresh-poe1-stats.mjs and refresh-poe2-data.mjs. This adds:
// - lines that only moved, or list the same things in another order, stay as
//   they were: the trade site reorders its lists all the time;
// - one game failing (a patch day table, a blocked trade site) doesn't stop the
//   other: its files go back and the run ends with exit code 1, after the
//   other's pull request;
// - the data version goes up, so players' apps fetch the files once merged.
//
// Installed apps read these files with the code they were released with, so the
// pull request is read before it's merged; its text lists every line that
// isn't simply new.
import { execFileSync } from 'node:child_process'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const ROOT = path.join(path.dirname(fileURLToPath(import.meta.url)), '..')
const BRANCH = 'english-data'
const DATA = 'renderer/public/data'
const VERSION = `${DATA}/data-version.json`

export const GAMES = {
  poe1: {
    name: 'PoE 1',
    scripts: ['refresh-poe1-items.mjs', 'refresh-poe1-stats.mjs'],
    lists: [`${DATA}/en/items.ndjson`, `${DATA}/en/stats.ndjson`],
    also: ['renderer/scripts/data/poe1-trade-seen.json']
  },
  poe2: {
    name: 'PoE 2',
    scripts: ['refresh-poe2-data.mjs'],
    lists: [`${DATA}/poe2/en/items.ndjson`, `${DATA}/poe2/en/stats.ndjson`],
    // The date these were made changes with every run.
    also: [`${DATA}/poe2/en/client_strings.js`, `${DATA}/poe2/exchange-groups.json`, `${DATA}/poe2/README.md`]
  }
}

const canon = (v) => Array.isArray(v)
  ? `[${v.map(canon).sort().join()}]`
  : v && typeof v === 'object'
    ? `{${Object.keys(v).sort().map(k => `${k}:${canon(v[k])}`).join()}}`
    : JSON.stringify(v)
const keyOf = (o) => 'stats' in o ? o.stats.map(s => s.ref).join(' + ') : o.ref ?? `${o.namespace}:${o.name}${o.unique ? ` (${o.unique.base})` : ''}`

/**
 * A rebuilt ndjson file with the old file's order and wording wherever a line
 * says the same thing. A changed line takes its old place; a new one follows
 * the line it follows in the rebuilt file.
 * @returns {{ text: string, added: string[], dropped: string[], changed: string[] }}
 */
export function settle (oldText, newText) {
  const lines = (t) => t.split(/\r?\n/).filter(Boolean)
  const before = lines(oldText)
  const slots = before.map(() => /** @type {string | null} */ (null))
  const same = new Map()
  const named = new Map()
  const push = (map, k, i) => { const at = map.get(k); if (at) at.push(i); else map.set(k, [i]) }
  for (const [i, l] of before.entries()) { const o = JSON.parse(l); push(same, canon(o), i); push(named, keyOf(o), i) }

  const after = lines(newText).map(text => { const o = JSON.parse(text); return { text, canon: canon(o), key: keyOf(o), at: -1 } })
  for (const l of after) {
    const i = same.get(l.canon)?.shift()
    if (i == null) continue
    l.at = i
    slots[i] = before[i]
  }
  const changed = []
  for (const l of after) {
    if (l.at >= 0) continue
    const i = named.get(l.key)?.find(i => slots[i] === null)
    if (i == null) continue
    l.at = i
    slots[i] = l.text
    changed.push(l.key)
  }
  const follow = new Map()
  const added = []
  let last = -1
  for (const l of after) {
    if (l.at >= 0) { last = l.at; continue }
    push(follow, last, l.text)
    added.push(l.key)
  }
  const dropped = before.flatMap((l, i) => slots[i] === null ? [keyOf(JSON.parse(l))] : [])
  const out = [...follow.get(-1) ?? []]
  slots.forEach((l, i) => { if (l !== null) out.push(l); out.push(...follow.get(i) ?? []) })
  return { text: out.join('\n') + '\n', added, dropped, changed }
}

/** Whether a side file differs in more than the date it was made. */
export function moreThanDate (oldText, newText) {
  const plain = (t) => t.replace(/\r\n/g, '\n').replace(/\d{4}-\d{2}-\d{2}/g, '')
  return plain(oldText) !== plain(newText)
}

const git = (args, opts = {}) => execFileSync('git', args, { cwd: ROOT, encoding: 'utf8', maxBuffer: 256 * 1024 * 1024, ...opts }).trim()
const file = (rel) => path.join(ROOT, rel)
const read = (rel) => fs.readFileSync(file(rel), 'utf8')

/** Refreshes one game's files; puts them back and throws when a step fails. */
function refresh (game) {
  const { scripts, lists, also } = GAMES[game]
  const before = new Map([...lists, ...also].map(rel => [rel, read(rel)]))
  const put = (rel, text) => { if (read(rel) !== text) fs.writeFileSync(file(rel), text) }
  try {
    for (const s of scripts) execFileSync(process.execPath, [file(`renderer/scripts/${s}`)], { cwd: ROOT, stdio: 'inherit', timeout: 15 * 60_000 })
    const reports = lists.map(rel => {
      const { text, ...report } = settle(before.get(rel), read(rel))
      const differs = report.added.length + report.dropped.length + report.changed.length > 0
      put(rel, differs ? text : before.get(rel))
      return { rel, ...report }
    })
    const moved = also.filter(rel => moreThanDate(before.get(rel), read(rel)))
    const changed = reports.some(r => r.added.length || r.dropped.length || r.changed.length) || moved.some(rel => !rel.endsWith('README.md'))
    for (const rel of also) if (!changed || (!moved.includes(rel) && !rel.endsWith('README.md'))) put(rel, before.get(rel))
    return { game, changed, reports, moved }
  } catch (e) {
    for (const [rel, text] of before) put(rel, text)
    throw e
  }
}

/** The pull request's text. */
export function bodyOf (results, failed, version) {
  const list = (title, names) => names.length
    ? ['', `<details${names.length <= 20 ? ' open' : ''}><summary>${title}: ${names.length}</summary>`, '', ...names.slice(0, 200).map(n => `- \`${n.replace(/\n/g, ' / ').replace(/`/g, "'")}\``), ...(names.length > 200 ? [`- and ${names.length - 200} more`] : []), '', '</details>']
    : []
  return [
    'The game files or the trade site\'s lists changed (scripts/refresh-english-data.mjs).',
    `Merging this makes it data version ${version}. Installed apps fetch it then, without a release, and read it with the code they were released with: look at the changed and dropped lines first.`,
    ...results.filter(r => r.changed).flatMap(r => [
      '', `## ${GAMES[r.game].name}`,
      ...r.reports.flatMap(f => {
        const name = path.basename(f.rel)
        return [...list(`${name}, new`, f.added), ...list(`${name}, changed`, f.changed), ...list(`${name}, dropped`, f.dropped)]
      }),
      ...list('Other files', r.moved)
    ]),
    ...failed.flatMap(f => ['', `**${GAMES[f.game].name} was not refreshed:** ${f.why}`])
  ].join('\n') + '\n'
}

/** The changed files as one commit on top of HEAD, without touching the branch or the index here. */
function commitOf (files, message) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'english-data-'))
  try {
    const env = { ...process.env, GIT_INDEX_FILE: path.join(dir, 'index') }
    git(['read-tree', 'HEAD'], { env })
    git(['add', '--', ...files], { env })
    return git(['commit-tree', git(['write-tree'], { env }), '-p', 'HEAD', '-m', message])
  } finally { fs.rmSync(dir, { recursive: true, force: true }) }
}

function openPullRequest (files, body) {
  const title = 'Item and stat data from the game files and the trade site'
  const commit = commitOf(files, title)
  // The open pull request may hold the same data already.
  let waiting = ''
  try {
    git(['fetch', '--quiet', 'origin', `+refs/heads/${BRANCH}:refs/remotes/origin/${BRANCH}`], { stdio: 'pipe' })
    waiting = `origin/${BRANCH}`
  } catch {}
  const gh = (args) => execFileSync('gh', args, { cwd: ROOT, encoding: 'utf8' }).trim()
  const number = gh(['pr', 'list', '--head', BRANCH, '--state', 'open', '--json', 'number', '--jq', '.[0].number // empty'])
  if (number && waiting && !git(['diff', '--name-only', waiting, commit, '--', ...allFiles()])) return console.log(`Pull request ${number} already has this data.`)
  git(['push', '--force', 'origin', `${commit}:refs/heads/${BRANCH}`])
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'english-data-'))
  try {
    const text = path.join(dir, 'body.md')
    fs.writeFileSync(text, body)
    if (number) gh(['pr', 'edit', number, '--title', title, '--body-file', text])
    else console.log(gh(['pr', 'create', '--base', 'master', '--head', BRANCH, '--title', title, '--body-file', text]))
  } finally { fs.rmSync(dir, { recursive: true, force: true }) }
  // A pull request opened by a workflow doesn't start its own tests.
  if (process.env.GITHUB_ACTIONS) gh(['workflow', 'run', 'test.yml', '--ref', BRANCH])
}

const allFiles = () => [...Object.values(GAMES).flatMap(g => [...g.lists, ...g.also]), VERSION]

function main () {
  const args = process.argv.slice(2)
  const pr = args.includes('--pr')
  const at = args.indexOf('--game')
  const games = at < 0 ? Object.keys(GAMES) : [args[at + 1]]
  if (games.some(g => !(g in GAMES))) throw new Error('--game takes poe1 or poe2')
  const odd = args.filter((a, i) => a !== '--pr' && i !== at && (at < 0 || i !== at + 1))
  if (odd.length) throw new Error(`unknown option ${odd.join(' ')}`)
  if (pr) {
    if (git(['status', '--porcelain', '--', ...allFiles()])) throw new Error('the data files here have changes of their own: commit or undo them first')
    git(['fetch', '--quiet', 'origin', 'master'])
    if (git(['rev-parse', 'HEAD']) !== git(['rev-parse', 'FETCH_HEAD'])) throw new Error('not on the latest master: the pull request would carry other changes')
  }

  const results = []
  const failed = []
  for (const game of games) {
    try { results.push(refresh(game)) } catch (e) {
      failed.push({ game, why: e.message.split('\n')[0] })
      console.error(e.message)
      if (process.env.GITHUB_ACTIONS) console.log(`::error title=${GAMES[game].name} data::${e.message.split('\n')[0]}`)
    }
  }
  if (results.some(r => r.changed)) {
    execFileSync(process.execPath, [file('renderer/src/assets/bump-data-version.mjs')], { stdio: 'inherit' })
    const files = [...results.filter(r => r.changed).flatMap(r => [...GAMES[r.game].lists, ...GAMES[r.game].also]), VERSION]
    const body = bodyOf(results, failed, JSON.parse(read(VERSION)).version)
    console.log(body)
    if (pr) {
      try { openPullRequest(files, body) } finally { git(['checkout', '--quiet', 'HEAD', '--', ...files]) }
    }
  } else console.log(`Nothing new${failed.length ? ' in what could be read' : ''}.`)
  if (failed.length) process.exitCode = 1
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) main()
