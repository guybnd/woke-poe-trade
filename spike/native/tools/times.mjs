#!/usr/bin/env node
// Where a feature's time goes, from its worktree to the release branch. Nobody writes it by hand: the build line
// (turn.mjs) notes each build and how long it waited, check.mjs each check, join.mjs the end, and prints it.
//   node tools/times.mjs            the times so far
//   node tools/times.mjs designed   the design is agreed: tells designing from writing
import fs from 'node:fs'
import path from 'node:path'
import { execFileSync } from 'node:child_process'
import { fileURLToPath, pathToFileURL } from 'node:url'

const git = (cwd, ...a) => execFileSync('git', a, { cwd, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }).trim()
const file = cwd => path.resolve(cwd, git(cwd, 'rev-parse', '--git-path', 'woke-times'))
const MIN = 60_000
/** Guy's: a small feature from design to merged, and its checks. */
export const FEATURE = 10 * MIN, CHECKS = MIN

/** WOKE_NO_NOTES: whoever started this notes it. */
export function note (cwd, what, from = Date.now(), to = Date.now(), more = {}) { if (!process.env.WOKE_NO_NOTES) fs.appendFileSync(file(cwd), JSON.stringify({ what, from, to, ...more }) + '\n') }
export function noted (cwd) { try { return fs.readFileSync(file(cwd), 'utf8').split('\n').filter(Boolean).map(l => JSON.parse(l)) } catch { return [] } }

/** ms of each kind since the worktree was made, or since the last feature that was joined from it. */
export function add (all, made, now) {
  const start = Math.max(made, ...all.filter(e => e.what === 'joined').map(e => e.to)), mine = all.filter(e => e.from >= start && e.to <= now)
  const of = what => mine.filter(e => e.what === what), sum = (list, f) => list.reduce((n, e) => n + f(e), 0)
  const long = e => e.to - e.from, waited = e => e.waited ?? 0, builds = of('build')
  const inside = e => builds.filter(b => b.from >= e.from && b.to <= e.to)
  const waiting = sum(builds, waited)
  const checking = sum(of('check'), e => long(e) - sum(inside(e), waited)) + sum(of('join'), e => sum(inside(e), b => long(b) - waited(b)))
  const joining = sum(of('join'), e => long(e) - sum(inside(e), long))
  const building = sum(builds.filter(b => ![...of('check'), ...of('join')].some(e => inside(e).includes(b))), b => long(b) - waited(b))
  const total = now - start, rest = Math.max(0, total - waiting - checking - joining - building)
  const designed = of('designed').at(-1)?.from, design = designed ? Math.min(rest, designed - start) : null
  return { start, total, waiting, checking, joining, building, design, writing: rest - (design ?? 0) }
}

const says = ms => ms < 90_000 ? `${Math.round(ms / 1000)} s` : `${Math.round(ms / MIN)} min`
/** The first line says it when Guy has to hear of it. */
export function lines (t) {
  const why = [t.total > FEATURE && `over ${FEATURE / MIN} minutes`, t.checking > CHECKS && 'its checks took over a minute', t.waiting > (t.design ?? 0) + t.writing + t.building && 'it waited longer than it was worked on'].filter(Boolean)
  return [
    `${why.length ? `TELL GUY: ${why.join(', ')}. ` : ''}${says(t.total)} from start to here`,
    ...[t.design === null ? ['design and writing', t.writing] : ['design', t.design], t.design === null ? null : ['writing', t.writing], ['builds while writing', t.building], ['waiting for the PC', t.waiting], ['checking', t.checking], ['joining', t.joining]].filter(Boolean).map(([k, ms]) => `  ${k.padEnd(21)} ${says(ms)}`)
  ]
}

export const now = cwd => add(noted(cwd), fs.statSync(git(cwd, 'rev-parse', '--absolute-git-dir')).birthtimeMs, Date.now())
/** For the page Guy follows: one line a feature, where this PC has a folder for it. */
export function keep (cwd, feature, t) {
  const to = path.resolve(cwd, git(cwd, 'rev-parse', '--git-common-dir'), '../../cache/test-times')
  const s = ms => ms === null ? null : Math.round(ms / 1000)
  if (fs.existsSync(to)) fs.appendFileSync(path.join(to, 'features.jsonl'), JSON.stringify({ feature, at: new Date().toISOString(), seconds: Object.fromEntries(Object.entries(t).filter(([k]) => k !== 'start').map(([k, v]) => [k, s(v)])) }) + '\n')
}

if (process.argv[1] && import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href) {
  const cwd = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
  if (process.argv[2] === 'designed') note(cwd, 'designed')
  console.log(lines(now(cwd)).join('\n'))
}
