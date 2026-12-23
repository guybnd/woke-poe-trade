// Do our column layouts still read the game? Run it on patch day.
//
//   node scripts/game-data/check-layouts.mjs [poe1|poe2]   both games by default
//     --steam              read the Steam installs, not GGG's patch servers
//     --version <patch>    that patch (default: the live one)
//     --previous <folder>  bundles of the patch before (a .game-data-cache patch
//                          folder), to compare with; found by itself otherwise
//     --write              note a patch that reads clean as the last good one
//     --apply              put the proposed columns in layouts/<game>.json
//     --compare-schema     also list where the community dat-schema disagrees
//     --add <Table,...>    add tables, columns named by that schema
//     --pick               for CI: only choose the patch the builds should read
//                          (with --write, note it when it is a new one)
//
// It reads every table the builds use: the row width, then whether the values
// can be what each column says. For a table that grew or shrank it proposes
// where the bytes went (regrow.mjs). Exits 1 when a table doesn't read.
//
// --pick writes `ready` and `version` to $GITHUB_OUTPUT. On a patch day our
// layouts can't read yet it says so and exits 0: a scheduled workflow should
// stop, not turn red. Anything else that goes wrong exits 1.
import fs from 'node:fs/promises'
import path from 'node:path'
import { execFileSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import { INDEX } from './bundle.mjs'
import { fits, layoutOf, readValue } from './dat.mjs'
import { fetchSchema, schemaLines } from './community-schema.mjs'
import { buildPatch, CACHE, openCached, openInstall, openPatch } from './game-data.mjs'
import { loadLayouts, saveLayouts, tableLayout, TABLE_DIR } from './layouts.mjs'
import { contextFor, layoutProblems, tableReader } from './problems.mjs'
import { proposeLayout } from './regrow.mjs'
import { findSteamInstall, livePatch, steamSource } from './source.mjs'

const REPO = path.dirname(CACHE)

/** The .game-data-cache folders of this clone and its worktrees. */
function caches () {
  try {
    const list = execFileSync('git', ['worktree', 'list', '--porcelain'], { cwd: REPO, encoding: 'utf8', timeout: 20_000 })
    return [...new Set([CACHE, ...[...list.matchAll(/^worktree (.+)$/gm)].map(m => path.resolve(m[1], '.game-data-cache'))])]
  } catch { return [CACHE] }
}

/** One patch as regrow.mjs reads it: tables already open, so it stays plain code. */
async function sideOf (files, game, layouts, names) {
  const read = tableReader(files, game)
  const tables = new Map()
  const contexts = new Map()
  const all = { ...layouts, tables: { ...layouts.tables } }
  const quiet = async (n) => { try { return await read(n) } catch { return undefined } }
  for (const n of Object.keys(layouts.tables)) tables.set(n, await quiet(n) ?? undefined)
  for (const n of names) if (tables.get(n)) contexts.set(n, await contextFor(quiet, all, tables.get(n)))
  return {
    table: (n) => tables.get(n),
    layout: (n) => layouts.tables[n] && tableLayout(layouts, game, n),
    context: (n) => contexts.get(n)
  }
}

/** The patch our layouts last read clean, wherever its files still are. */
async function previousSide (game, layouts, names, given, files) {
  const index = await files.fetchBundle(INDEX)
  const places = given
    ? [[given, () => openCached(path.resolve(given))]]
    : caches().map(c => path.join(c, game, layouts.patch)).map(dir => [dir, () => openCached(dir)])
  if (!given) places.push(['the Steam install', async () => openInstall(await findSteamInstall(game))])
  let best
  for (const [where, open] of places) {
    let side
    try {
      const old = await open()
      if (Buffer.compare(await old.fetchBundle(INDEX), index) === 0) continue // the same patch
      side = await sideOf(old, game, layouts, names)
    } catch { continue }
    const has = names.filter(n => side.table(n) && fits(side.table(n), side.layout(n)))
    if (has.length > (best?.has.length ?? 0)) best = { where, side, has }
  }
  return best
}

function report (p) {
  const say = (t) => console.log(`    ${t}`)
  if (!p) return say('no way found to lay the old columns over the new rows')
  for (const a of p.added) {
    say(`+ ${a.size} bytes ${a.before ? `before ${a.before}` : 'at the end'}: ${a.lines.join(' ')}`)
    if (a.or.length) say(`  they could as well sit elsewhere around: ${a.or.join(', ')}`)
  }
  if (p.gone.length) say(`- gone: ${p.gone.join(', ')}`)
  say(p.rows ? `compared ${p.rows} rows with the patch before` : 'no rows of the patch before to compare with: judged by whether values look real only')
  if (p.doubt.length) say(`look at: ${p.doubt.join(', ')}`)
}

/** The fixed lists' ranges, widened to what a patch holds. */
async function seenEnums (files, game, layouts) {
  const read = tableReader(files, game)
  const enums = structuredClone(layouts.enums)
  for (const name of Object.keys(layouts.tables)) {
    const table = await read(name)
    if (!table || !fits(table, tableLayout(layouts, game, name))) continue
    for (const c of tableLayout(layouts, game, name).columns.filter(c => c.type === 'enum' && c.to)) {
      for (let r = 0; r < table.count; r++) {
        for (const n of [].concat(readValue(table, c, r))) {
          const range = enums[c.to] ??= [n, n]
          range[0] = Math.min(range[0], n)
          range[1] = Math.max(range[1], n)
        }
      }
    }
  }
  return enums
}

async function addTables (game, layouts, files, names) {
  const known = names.filter(n => n in layouts.tables)
  if (known.length) throw new Error(`${game}: we have a layout for ${known.join(', ')} already. To take the community schema's, remove it from layouts/${game}.json first`)
  const schema = await fetchSchema()
  for (const name of names) {
    const lines = schemaLines(schema, game, name)
    if (!lines) throw new Error(`${game}: the community schema has no ${name} either: write its columns by hand (dat.mjs explains how)`)
    layouts.tables[name] = lines
    console.log(`  ${name} added, ${lines.length} columns`)
  }
  layouts.enums = await seenEnums(files, game, layouts)
}

/** Where the community schema and our layouts part ways. */
function compareSchema (schema, game, layouts) {
  const lines = []
  for (const [name, ours] of Object.entries(layouts.tables)) {
    const theirs = schemaLines(schema, game, name)
    if (!theirs) { lines.push(`${name}: not in the schema`); continue }
    if (layoutOf(ours).width !== layoutOf(theirs).width) { lines.push(`${name}: ${layoutOf(theirs).width} bytes there, ${layoutOf(ours).width} here`); continue }
    const at = new Map(layoutOf(theirs).columns.map((c, i) => [c.offset, theirs[i]]))
    for (const [i, c] of layoutOf(ours).columns.entries()) if (at.get(c.offset) !== ours[i]) lines.push(`${name} byte ${c.offset}: ${at.get(c.offset) ?? 'inside another column'} there, ${ours[i]} here`)
  }
  return lines
}

async function check (game, o) {
  const layouts = await loadLayouts(game)
  let version = o.version
  let files
  if (o.steam) {
    const install = await steamSource(game, { cacheDir: (v) => path.join(CACHE, game, v), lastGood: layouts.patch })
    version = install.version
    files = await openInstall(install.dir)
  } else {
    version ??= await livePatch(game)
    files = await openPatch(game, version)
  }
  console.log(`${game} ${version} (${o.steam ? 'Steam install' : 'patch servers'}), layouts last read ${layouts.patch}`)
  if (o.add) await addTables(game, layouts, files, o.add)

  const problems = await layoutProblems(files, game, layouts)
  const rows = Object.keys(layouts.tables).length
  console.log(`  ${rows - problems.length} of ${rows} tables read clean`)
  const moved = problems.filter(p => p.kind !== 'gone').map(p => p.table)
  let proposed = 0
  if (moved.length) {
    const after = await sideOf(files, game, layouts, moved)
    const previous = await previousSide(game, layouts, moved, o.previous, files)
    console.log(previous ? `  patch before: ${previous.where}` : '  patch before: not found')
    for (const p of problems) {
      console.log(`  ${p.text}`)
      if (p.kind === 'gone') continue
      const proposal = proposeLayout(p.table, layouts.tables[p.table], after, previous?.has.includes(p.table) ? previous.side : undefined)
      report(proposal)
      if (proposal && o.apply) { layouts.tables[p.table] = proposal.lines; proposed++ }
    }
  } else for (const p of problems) console.log(`  ${p.text}`)

  if (o.schema) {
    const lines = compareSchema(o.schema, game, layouts)
    console.log(lines.length ? `  the community schema differs in ${lines.length} places:\n    ${lines.join('\n    ')}` : '  the community schema agrees')
  }
  const clean = !problems.length
  const added = o.add?.every(n => !problems.some(p => p.table === n))
  if (o.add && !added) console.log('  not written: a new table doesn\'t read')
  if (clean && o.write && !version.startsWith('steam-')) {
    layouts.patch = version
    layouts.enums = await seenEnums(files, game, layouts)
  }
  if (added || proposed || (clean && o.write)) {
    await saveLayouts(game, layouts)
    console.log(`  layouts/${game}.json written${proposed ? `: ${proposed} proposals. Read them (git diff), then run this again` : ''}`)
  }
  return clean
}

/** The patch a workflow should build from; `ready` false when none reads. */
async function pick (game, o) {
  let out
  try {
    const layouts = await loadLayouts(game)
    const { version, problems, note } = await buildPatch(game, layouts)
    const ready = !problems.length || version === layouts.patch
    // The last good patch may be gone from the CDN when the patch server is the one that didn't answer.
    if (ready) await openPatch(game, version)
    if (ready && o.write && version !== layouts.patch) await check(game, { version, write: true })
    out = { ready, version, note }
  } catch (e) {
    out = { ready: false, version: '', note: e.message }
    process.exitCode = 1
  }
  const text = `${game}: ${out.ready ? `reading patch ${out.version}` : 'nothing built this time'}${out.note ? `. ${out.note}` : ''}`
  console.log(process.env.GITHUB_ACTIONS && out.note ? `::warning title=Game data::${text}` : text)
  if (process.env.GITHUB_OUTPUT) await fs.appendFile(process.env.GITHUB_OUTPUT, `ready=${out.ready}\nversion=${out.version}\n`)
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const args = process.argv.slice(2)
  const flag = (name) => args.includes(name)
  const after = (name) => { const i = args.indexOf(name); if (i < 0) return undefined; if (!args[i + 1]) throw new Error(`${name} needs a value after it`); return args[i + 1] }
  const games = args.filter(a => a in TABLE_DIR)
  const o = {
    steam: flag('--steam'), version: after('--version'), previous: after('--previous'), write: flag('--write'), apply: flag('--apply'), add: after('--add')?.split(',')
  }
  if ((o.add || o.version || o.previous || flag('--pick')) && games.length !== 1) throw new Error('say which game: poe1 or poe2')
  if (flag('--pick')) await pick(games[0], o)
  else {
    if (flag('--compare-schema')) o.schema = await fetchSchema()
    let clean = true
    for (const game of games.length ? games : Object.keys(TABLE_DIR)) clean = await check(game, o) && clean
    if (!clean) process.exitCode = 1
  }
}
