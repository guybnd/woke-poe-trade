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
// refresh-poe1-stats.mjs and refresh-poe2-data.mjs, and build-poe2-game-art.mjs
// for the pictures of new PoE 2 items (the trade site has none until one is
// listed). This adds:
// - lines that only moved, or list the same things in another order, stay as
//   they were: the trade site reorders its lists all the time;
// - one game failing (a patch day table, a blocked trade site) doesn't stop the
//   other: its files go back and the run ends with exit code 1, after the
//   other's pull request, which keeps what it already had for the failed one;
// - the data version goes up, so players' apps fetch the files once merged.
//
// Only the live patch's game files are read (GAME_DATA_PATCH=live): last
// patch's, with today's trade lists, would leave wrong lines behind.
//
// The pull request is left alone once a person has pushed to its branch, and
// closed when the sources go back to what master has.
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
    also: ['renderer/scripts/data/poe1-trade-seen.json'],
    dirs: []
  },
  poe2: {
    name: 'PoE 2',
    scripts: ['refresh-poe2-data.mjs', 'build-poe2-game-art.mjs --cdn'],
    lists: [`${DATA}/poe2/en/items.ndjson`, `${DATA}/poe2/en/stats.ndjson`],
    // The date these were made changes with every run.
    also: [`${DATA}/poe2/en/client_strings.js`, `${DATA}/poe2/exchange-groups.json`, `${DATA}/poe2/README.md`,
      // The trade lists the data was made with: the tests hold it to them.
      ...['stats', 'items', 'static'].map(n => `testing/fixtures/poe2-trade2/${n}.json`)],
    // Folders whose files come and go.
    dirs: ['renderer/public/images/poe2-art']
  }
}

// A line as text that ignores the order of its keys, its tags and its trade
// ids, which the site shuffles. Other lists keep theirs: the reader takes a
// stat's first wording, and [min, max] isn't [max, min].
const canon = (v, loose = false) => Array.isArray(v)
  ? `[${(loose ? v.map(x => canon(x)).sort() : v.map(x => canon(x))).join()}]`
  : v && typeof v === 'object'
    ? `{${Object.keys(v).sort().map(k => `${k}:${k === 'ids' && v.ids && !Array.isArray(v.ids) ? canonIds(v.ids) : canon(v[k], k === 'tags')}`).join()}}`
    : JSON.stringify(v)
const canonIds = (ids) => `{${Object.keys(ids).sort().map(k => `${k}:${canon(ids[k], true)}`).join()}}`
const keyOf = (o) => 'stats' in o ? o.stats.map(s => s.ref).join(' + ') : o.ref ?? `${o.namespace}:${o.name}${o.unique ? ` (${o.unique.base})` : ''}`

/**
 * A rebuilt ndjson file with the old file's order and wording wherever a line
 * says the same thing. A changed line takes its old place; a new one follows
 * its name's other lines (the reader stops at the first other name), else the
 * line it follows in the rebuilt file.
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
  const nameOf = (o) => o.namespace ? `${o.namespace}:${o.refName ?? o.name}` : ''
  const lastNamed = new Map()
  slots.forEach((l, i) => { const n = l !== null && nameOf(JSON.parse(l)); if (n) lastNamed.set(n, i) })
  const follow = new Map()
  const added = []
  let last = -1
  for (const l of after) {
    if (l.at >= 0) { last = l.at; continue }
    push(follow, lastNamed.get(nameOf(JSON.parse(l.text))) ?? last, l.text)
    added.push(l.key)
  }
  const dropped = before.flatMap((l, i) => slots[i] === null ? [keyOf(JSON.parse(l))] : [])
  const out = [...follow.get(-1) ?? []]
  slots.forEach((l, i) => { if (l !== null) out.push(l); out.push(...follow.get(i) ?? []) })
  return { text: out.join('\n') + '\n', added, dropped, changed }
}

/** Whether a side file differs in more than the date it was made, or the order of a list of the site's. */
export function moreThanDate (oldText, newText) {
  const plain = (t) => {
    const text = t.replace(/\r\n/g, '\n').replace(/\d{4}-\d{2}-\d{2}/g, '')
    let json
    try { json = JSON.parse(text) } catch { return text }
    if (!json || typeof json !== 'object') return text
    return Array.isArray(json) ? canon(json, true) : canon({ ...json, ...(json.groups ? { groups: json.groups.map(g => canon({ ...g, names: canon(g.names ?? [], true) })).sort() } : {}) })
  }
  return plain(oldText) !== plain(newText)
}

/**
 * Wordings and trade ids that two stats share, and stats with no wording, that
 * the old file didn't have: the reader and the search can only take one.
 */
export function newClashes (oldText, newText) {
  const find = (text) => {
    const owner = new Map()
    const out = new Set()
    const claim = (what, by) => { if ((owner.get(what) ?? by) === by) owner.set(what, by); else out.add(what) }
    for (const [i, l] of text.split(/\r?\n/).filter(Boolean).entries()) {
      const o = JSON.parse(l)
      // A group's stats share wordings and ids with each other on purpose.
      for (const s of o.stats ?? [o]) {
        if (!s.matchers?.length) out.add(`no wording: ${s.ref}`)
        for (const m of s.matchers ?? []) claim(`wording on two stats: ${m.string}${m.negate ? ' (negated)' : ''}${m.value != null ? ` (${m.value})` : ''}`, i)
        for (const id of Object.values(s.trade?.ids ?? {}).flat()) claim(`trade id on two stats: ${id}`, i)
      }
    }
    return out
  }
  const before = find(oldText)
  return [...find(newText)].filter(c => !before.has(c))
}

const git = (args, opts = {}) => execFileSync('git', args, { cwd: ROOT, encoding: 'utf8', maxBuffer: 256 * 1024 * 1024, ...opts }).trim()
const file = (rel) => path.join(ROOT, rel)
const read = (rel) => fs.readFileSync(file(rel), 'utf8')

/** Every file under a folder, by its path from the repository's root. */
export function filesIn (dir, root = ROOT) {
  const out = new Map()
  for (const e of fs.readdirSync(path.join(root, dir), { withFileTypes: true, recursive: true })) {
    if (!e.isFile()) continue
    const full = path.join(e.parentPath ?? e.path, e.name)
    out.set(path.relative(root, full).split(path.sep).join('/'), fs.readFileSync(full))
  }
  return out
}
/** The paths two such lists don't share, or hold other bytes for (a Windows checkout's line endings aside). */
export function differ (a, b) {
  const same = (rel) => a.get(rel).equals(b.get(rel)) ||
    (rel.endsWith('.json') && a.get(rel).toString().replace(/\r\n/g, '\n') === b.get(rel).toString().replace(/\r\n/g, '\n'))
  return [...new Set([...a.keys(), ...b.keys()])].filter(rel => !(a.has(rel) && b.has(rel) && same(rel))).sort()
}
/** Puts a folder back to what `before` holds. */
export function putFolder (dir, before, root = ROOT) {
  for (const rel of differ(before, filesIn(dir, root))) {
    if (!before.has(rel)) { fs.rmSync(path.join(root, rel)); continue }
    fs.mkdirSync(path.dirname(path.join(root, rel)), { recursive: true })
    fs.writeFileSync(path.join(root, rel), before.get(rel))
  }
}

/** Refreshes one game's files; puts them back and throws when a step fails. */
function refresh (game) {
  const { scripts, lists, also, dirs } = GAMES[game]
  const folders = new Map(dirs.map(dir => [dir, filesIn(dir)]))
  const before = new Map([...lists, ...also].map(rel => [rel, read(rel)]))
  const put = (rel, text) => { if (read(rel) !== text) fs.writeFileSync(file(rel), text) }
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'english-data-'))
  const skippedFile = path.join(dir, 'skipped.txt')
  try {
    const env = { GAME_DATA_PATCH: 'live', ...process.env, REFRESH_REPORT: skippedFile }
    for (const [s, ...opts] of scripts.map(s => s.split(' '))) execFileSync(process.execPath, [file(`renderer/scripts/${s}`), ...opts], { cwd: ROOT, stdio: 'inherit', timeout: 15 * 60_000, env })
    const reports = lists.map(rel => {
      const { text, ...report } = settle(before.get(rel), read(rel))
      const differs = report.added.length + report.dropped.length + report.changed.length > 0
      put(rel, differs ? text : before.get(rel))
      return { rel, ...report, clashes: rel.endsWith('stats.ndjson') ? newClashes(before.get(rel), read(rel)) : [] }
    })
    const moved = also.filter(rel => moreThanDate(before.get(rel), read(rel)))
    moved.push(...[...folders].flatMap(([dir, had]) => differ(had, filesIn(dir))))
    const changed = reports.some(r => r.added.length || r.dropped.length || r.changed.length) || moved.some(rel => !rel.endsWith('README.md'))
    for (const rel of also) if (!changed || (!moved.includes(rel) && !rel.endsWith('README.md'))) put(rel, before.get(rel))
    // What a script left for a person: one JSON string per line.
    const skipped = fs.existsSync(skippedFile) ? fs.readFileSync(skippedFile, 'utf8').split('\n').filter(Boolean).map(l => JSON.parse(l)) : []
    return { game, changed, reports, moved, skipped }
  } catch (e) {
    for (const [rel, text] of before) put(rel, text)
    for (const [dir, had] of folders) putFolder(dir, had)
    throw e
  } finally { fs.rmSync(dir, { recursive: true, force: true }) }
}

/** The pull request's text. */
export function bodyOf (results, failed, version, kept = []) {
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
        return [...list(`${name}, new`, f.added), ...list(`${name}, changed`, f.changed), ...list(`${name}, dropped`, f.dropped), ...list(`${name}, new clashes to look at`, f.clashes ?? [])]
      }),
      ...list('Other files', r.moved)
    ]),
    ...results.flatMap(r => list(`${GAMES[r.game].name}, not placed: needs a line by hand`, r.skipped ?? [])),
    ...failed.flatMap(f => ['', `**${GAMES[f.game].name} was not refreshed:** ${f.why}`]),
    ...kept.flatMap(g => ['', `**${GAMES[g].name}'s changes here are from an earlier run**, not listed again: this one didn't refresh it.`])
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

const TITLE = 'Item and stat data from the game files and the trade site'
// The last line of every commit made here: a branch tip without it is a person's.
const MADE_BY = 'Made-by: scripts/refresh-english-data.mjs'

const gh = (args) => execFileSync('gh', args, { cwd: ROOT, encoding: 'utf8' }).trim()

/**
 * The branch and its open pull request as they are on GitHub.
 * @returns {{ sha: string, number: string, base: string, ours: boolean }} sha: '' without a
 *   branch; number: '' without an open pull request; base: the master commit it
 *   was made on; ours: nobody else has committed to it
 */
function waitingBranch () {
  // Another person's fork can have a branch of this name too.
  const number = gh(['pr', 'list', '--head', BRANCH, '--state', 'open', '--json', 'number,isCrossRepository', '--jq', '[.[] | select(.isCrossRepository | not)][0].number // empty'])
  const sha = git(['ls-remote', 'origin', `refs/heads/${BRANCH}`]).split(/\s/)[0]
  if (!sha) return { sha, number, base: '', ours: true }
  // Its commit and the one below, in a clone that has only the last one of master.
  const shallow = git(['rev-parse', '--is-shallow-repository']) === 'true'
  git(['fetch', '--quiet', ...(shallow ? ['--depth=2'] : []), 'origin', sha])
  return { sha, number, base: git(['rev-parse', `${sha}^`]), ours: git(['log', '-1', '--format=%B', sha]).endsWith(MADE_BY) }
}

/** The files a run made here, with the waiting branch's copy of each that says the same but for its date. */
function keepDates (files, waiting) {
  for (const rel of files) {
    const theirs = showFile(waiting.sha, rel)
    if (theirs != null && theirs !== read(rel) && !moreThanDate(theirs, read(rel))) fs.writeFileSync(file(rel), theirs)
  }
}

function showFile (commit, rel) {
  try { return execFileSync('git', ['show', `${commit}:${rel}`], { cwd: ROOT, encoding: 'utf8', maxBuffer: 256 * 1024 * 1024, stdio: ['ignore', 'pipe', 'ignore'] }) } catch { return null }
}

/**
 * A game this run couldn't refresh, or wasn't asked to, keeps its changes on
 * the waiting branch, as long as master's files are still those it was made from.
 * @returns {string[]} the files put here
 */
function keepGame (game, waiting) {
  const { lists, also, dirs } = GAMES[game]
  const files = [...lists, ...also]
  const texts = new Map(files.map(rel => [rel, showFile(waiting.sha, rel)]))
  if (files.some(rel => texts.get(rel) == null || showFile(waiting.base, rel) !== showFile('HEAD', rel))) return []
  if (dirs.length && git(['diff', '--name-only', waiting.base, 'HEAD', '--', ...dirs])) return []
  const changed = files.filter(rel => texts.get(rel) !== showFile('HEAD', rel))
  for (const rel of changed) fs.writeFileSync(file(rel), texts.get(rel))
  const pictures = dirs.length ? git(['diff', '--no-renames', '--name-status', 'HEAD', waiting.sha, '--', ...dirs]).split('\n').filter(Boolean).map(l => l.split('\t')) : []
  for (const [how, rel] of pictures) {
    if (how === 'D') { fs.rmSync(file(rel), { force: true }); continue }
    fs.mkdirSync(path.dirname(file(rel)), { recursive: true })
    fs.writeFileSync(file(rel), execFileSync('git', ['show', `${waiting.sha}:${rel}`], { cwd: ROOT, maxBuffer: 256 * 1024 * 1024 }))
  }
  return changed.length || pictures.length ? [...changed, ...dirs] : []
}

function openPullRequest (files, body, waiting) {
  const commit = commitOf(files, `${TITLE}\n\n${MADE_BY}`)
  const { number } = waiting
  // The open pull request may hold the same data already, on this master.
  const same = number && waiting.sha && !git(['diff', '--name-only', waiting.sha, commit, '--', ...allFiles()])
  if (same) console.log(`Pull request ${number} already has this data.`)
  // Not over something pushed since it was looked at.
  else git(['push', `--force-with-lease=refs/heads/${BRANCH}:${waiting.sha}`, 'origin', `${commit}:refs/heads/${BRANCH}`])
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'english-data-'))
  try {
    const text = path.join(dir, 'body.md')
    fs.writeFileSync(text, body)
    if (number) gh(['pr', 'edit', number, '--title', TITLE, '--body-file', text])
    else console.log(gh(['pr', 'create', '--base', 'master', '--head', BRANCH, '--title', TITLE, '--body-file', text]))
  } finally { fs.rmSync(dir, { recursive: true, force: true }) }
  // A pull request opened by a workflow doesn't start its own tests. The run
  // before this one may have failed to.
  if (!process.env.GITHUB_ACTIONS) return
  const runs = same ? gh(['run', 'list', '--workflow', 'test.yml', '--commit', waiting.sha, '--json', 'databaseId', '--jq', 'length']) : '0'
  if (runs === '0') gh(['workflow', 'run', 'test.yml', '--ref', BRANCH])
}

const allFiles = () => [...Object.values(GAMES).flatMap(g => [...g.lists, ...g.also, ...g.dirs]), VERSION]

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
  const waiting = pr ? waitingBranch() : null
  if (waiting?.number && !waiting.ours) {
    const say = `Pull request ${waiting.number} has a commit of someone's own: leaving it alone. Merge or close it and the next run makes a new one.`
    console.log(process.env.GITHUB_ACTIONS ? `::warning title=English item data::${say}` : say)
    return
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
    const files = results.filter(r => r.changed).flatMap(r => [...GAMES[r.game].lists, ...GAMES[r.game].also])
    const dirs = results.filter(r => r.changed).flatMap(r => GAMES[r.game].dirs)
    const kept = []
    try {
      if (waiting?.number && waiting.sha) {
        keepDates(files, waiting)
        for (const game of Object.keys(GAMES).filter(g => !results.some(r => r.game === g))) {
          const its = keepGame(game, waiting)
          files.push(...its)
          if (its.length) kept.push(game)
        }
      }
      execFileSync(process.execPath, [file('renderer/src/assets/bump-data-version.mjs')], { stdio: 'inherit' })
      files.push(...dirs, VERSION)
      const body = bodyOf(results, failed, JSON.parse(read(VERSION)).version, kept)
      console.log(body)
      if (pr) openPullRequest(files, body, waiting)
    } finally {
      if (pr) {
        git(['checkout', '--quiet', 'HEAD', '--', ...allFiles()])
        // New pictures: there were none of anyone's own before this run (main's first check).
        const folders = Object.values(GAMES).flatMap(g => g.dirs)
        git(['clean', '-fdq', '--', ...folders])
      }
    }
  } else {
    console.log(`Nothing new${failed.length ? ' in what could be read' : ''}.`)
    for (const r of results) if (r.skipped.length) console.log(`${GAMES[r.game].name}, not placed:\n${r.skipped.map(s => `  ${s}`).join('\n')}`)
    // The site took back what the open pull request has.
    if (waiting?.number && !failed.length && results.length === Object.keys(GAMES).length) {
      gh(['pr', 'close', waiting.number, '--comment', 'The game files and the trade site\'s lists are back to what master has.'])
    }
  }
  if (failed.length) process.exitCode = 1
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) main()
