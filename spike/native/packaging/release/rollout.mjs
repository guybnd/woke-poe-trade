// Who gets native, step by step. Without --word every command only says what it would change:
//
//   rollout.mjs status
//   rollout.mjs testers <folder of the run>   a pre-release, for who is sent the link; nobody's app sees it
//   rollout.mjs today <version> <0-100>       so many of 100 players of today's app get it (the first time: it becomes "latest")
//   rollout.mjs native <version> <0-100>      so many of 100 players who have native already get it
//   rollout.mjs stop <version>                nobody gets it any more, neither from today's app nor from native
//   rollout.mjs withdraw <version>            stop, and the last of today's app is GitHub's "latest" again
//   rollout.mjs announce <version>            the Discord post; refuses below 100
//
//   --word "publish native 2.0.0"           do it. The words name the version, so an old line does nothing.
//   --at <folder>                             a stand-in for GitHub on this PC (stand-in.mjs serves it)
//
// Needs `gh`, signed in as somebody who may write to the repository, but for --at.
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { fileURLToPath } from 'node:url'
import { verify } from './verify.mjs'

const REPO = 'guybnd/woke-poe-trade', FEED = 'native-feed'
const ROOT = fileURLToPath(new URL('../../../..', import.meta.url))
const REAL = JSON.parse(fs.readFileSync(new URL('../real.json', import.meta.url), 'utf8'))
const stop = (why) => { console.error(`STOPPED: ${why}`); process.exit(1) }
const run = (cmd, args, input) => execFileSync(cmd, args, { cwd: ROOT, input, encoding: 'utf8', maxBuffer: 1 << 28, stdio: ['pipe', 'pipe', 'pipe'] }).trim()

/** The real place: releases by `gh`, the feed as a branch of its own with nothing else in it. */
const github = {
  release (v) { try { return JSON.parse(run('gh', ['api', `repos/${REPO}/releases/tags/v${v}`])) } catch (e) { if (/404/.test(e.stderr + e.stdout)) return null; throw e } },
  latest: () => JSON.parse(run('gh', ['api', `repos/${REPO}/releases/latest`])).tag_name.slice(1),
  file (v, name) {
    const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-rollout-'))
    try { run('gh', ['release', 'download', `v${v}`, '-R', REPO, '-p', name, '-D', dir]); return fs.readFileSync(path.join(dir, name), 'utf8') } finally { fs.rmSync(dir, { recursive: true }) }
  },
  /** The new tag's commit has to know that native's tags are no releases of today's app, or pushing it would start one. */
  ready (commit) {
    const at = (f) => run('git', ['show', `${commit}:.github/workflows/${f}`])
    if (!at('release.yml').includes("\n      - 'v1.*'\n")) stop(`release.yml of ${commit} would build today's app for a native tag`)
    if (!at('discord-release.yml').includes("|| startsWith(github.event.release.tag_name, 'v1.')")) stop(`discord-release.yml of ${commit} would post as soon as native is "latest"`)
  },
  /** GitHub's own record that its machine built this very file: what README and SECURITY.md promise. */
  signed (file) {
    const sum = createHash('sha256').update(fs.readFileSync(file)).digest('hex')
    try { return JSON.parse(run('gh', ['api', `repos/${REPO}/attestations/sha256:${sum}`])).attestations.length > 0 } catch (e) { if (/404/.test(e.stderr + e.stdout)) return false; throw e }
  },
  create (v, dir, files, notes, commit) {
    run('gh', ['release', 'create', `v${v}`, '-R', REPO, '--prerelease', '--latest=false', '--target', commit, '--title', `Woke PoE Trade ${v}`, '--notes-file', notes, ...files.map(f => path.join(dir, f))])
  },
  put (v, name, text) {
    const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-rollout-'))
    try { fs.writeFileSync(path.join(dir, name), text); run('gh', ['release', 'upload', `v${v}`, path.join(dir, name), '--clobber', '-R', REPO]) } finally { fs.rmSync(dir, { recursive: true }) }
  },
  makeLatest: (v) => run('gh', ['release', 'edit', `v${v}`, '-R', REPO, '--prerelease=false', '--latest']),
  makePre: (v) => run('gh', ['release', 'edit', `v${v}`, '-R', REPO, '--prerelease']),
  tip () { return run('git', ['ls-remote', `https://github.com/${REPO}.git`, `refs/heads/${FEED}`]).split('\t')[0] },
  feed () {
    const tip = this.tip(); if (!tip) return null
    run('git', ['fetch', '-q', `https://github.com/${REPO}.git`, tip]); return run('git', ['show', `${tip}:native.json`])
  },
  putFeed (text, why) {
    const tip = this.tip()
    if (tip) run('git', ['fetch', '-q', `https://github.com/${REPO}.git`, tip])
    const tree = run('git', ['mktree'], `100644 blob ${run('git', ['hash-object', '-w', '--stdin'], text)}\tnative.json\n`)
    const commit = run('git', ['commit-tree', tree, ...(tip ? ['-p', tip] : []), '-m', `${why} [skip ci]`])
    // Not by force: somebody else's change in between makes this fail, and nothing is lost.
    run('git', ['push', '-q', `https://github.com/${REPO}.git`, `${commit}:refs/heads/${FEED}`])
  },
  announce: (v) => run('gh', ['workflow', 'run', 'discord-release.yml', '--ref', 'master', '-f', `tag=v${v}`, '-R', REPO])
}
/** The same in a folder. */
const folder = (at) => {
  const state = () => JSON.parse(fs.readFileSync(path.join(at, 'state.json'), 'utf8')), save = (s) => fs.writeFileSync(path.join(at, 'state.json'), JSON.stringify(s))
  const dir = (v) => path.join(at, 'releases', `v${v}`)
  return {
    release: (v) => fs.existsSync(dir(v)) ? { prerelease: state().pre.includes(v) } : null,
    latest: () => state().latest,
    file: (v, name) => fs.readFileSync(path.join(dir(v), name), 'utf8'),
    ready () {},
    signed: (file) => !fs.existsSync(path.join(at, 'unsigned.txt')) || !fs.readFileSync(path.join(at, 'unsigned.txt'), 'utf8').includes(path.basename(file)),
    create (v, from, files) { fs.mkdirSync(dir(v)); for (const f of files) fs.copyFileSync(path.join(from, f), path.join(dir(v), f)); const s = state(); save({ ...s, pre: [...s.pre, v] }) },
    put: (v, name, text) => fs.writeFileSync(path.join(dir(v), name), text),
    makeLatest (v) { const s = state(); save({ latest: v, pre: s.pre.filter(p => p !== v) }) },
    makePre (v) { const s = state(); save({ ...s, pre: [...s.pre, v] }) },
    feed: () => fs.existsSync(path.join(at, 'native.json')) ? fs.readFileSync(path.join(at, 'native.json'), 'utf8') : null,
    putFeed: (text) => fs.writeFileSync(path.join(at, 'native.json'), text),
    announce: (v) => fs.appendFileSync(path.join(at, 'discord.txt'), `${v}\n`)
  }
}

const args = process.argv.slice(2), take = (n) => { const i = args.indexOf(n); return i < 0 ? undefined : args.splice(i, 2)[1] }
const word = take('--word'), at = take('--at'), [what, a, b] = args
const place = at ? folder(at) : github
const who = at ? JSON.parse(fs.readFileSync(path.join(at, 'who.json'), 'utf8')) : REAL
const older = (x, y) => { const [p, q] = [x, y].map(v => v.split('.').map(Number)); for (let i = 0; i < 3; i++) if (p[i] !== q[i]) return p[i] < q[i]; return false }
const share = (yml) => { const s = /^stagingPercentage: (\d+)$/m.exec(yml)?.[1]; return s === undefined ? 100 : Number(s) }
const inFeed = () => { const t = place.feed(); return t && JSON.parse(t) }
const number = (s) => /^\d+$/.test(s ?? '') && Number(s) <= 100 ? Number(s) : stop(`"${s}" isn't a share from 0 to 100`)
const native = (v) => {
  if (!/^\d+\.\d+\.\d+$/.test(v ?? '') || !older(who.over.newest, v) || !older(v, who.over.skip)) stop(`"${v}" isn't a version of native`)
  return place.release(v) ?? stop(`${v} isn't out, not even for testers`)
}
/** What is to be done, in words and as a step. */
const steps = [], step = (say, go) => steps.push({ say, go })
let v = a

const setToday = (n) => {
  const yml = place.file(v, 'latest.yml')
  if (share(yml) !== n) step(`latest.yml of ${v}: from ${share(yml)} to ${n} of 100 players of today's app`, () => place.put(v, 'latest.yml', yml.replace(/^stagingPercentage: \d+$/m, `stagingPercentage: ${n}`)))
}
const setNative = (n) => {
  const feed = inFeed()
  if (feed?.version === v && feed.share === n) return
  const list = JSON.parse(place.file(v, 'native.json'))
  step(`native's own feed: ${feed ? `from ${feed.version} for ${feed.share} of 100` : 'new,'} to ${v} for ${n} of 100 players who have native`, () => place.putFeed(JSON.stringify({ ...list, share: n }), `${v} for ${n} of 100`))
}

switch (what) {
  case 'status': {
    const last = place.latest(), feed = inFeed()
    console.info(`GitHub's "latest": ${last}${older(who.over.newest, last) ? `, given to ${share(place.file(last, 'latest.yml'))} of 100 players of today's app` : ", which is today's app: nobody gets native from it"}`)
    console.info(`Native's own feed: ${feed ? `${feed.version} for ${feed.share} of 100` : 'not there yet'}`)
    process.exit(0)
  }
  case 'testers': {
    if (!a || !fs.existsSync(path.join(a, 'native.json'))) stop('testers <folder of the run>')
    const list = JSON.parse(fs.readFileSync(path.join(a, 'native.json'))); v = list.version
    const { wrong } = verify(a, v, list.before, at ? path.join(at, 'who.json') : undefined)
    if (wrong.length) stop(`the folder isn't a release:\n  ${wrong.join('\n  ')}`)
    if (place.release(v)) stop(`${v} is out already. Give the next one a new number.`)
    if (list.before && !place.release(list.before)) stop(`${list.before}, which it says comes before it, isn't out`)
    if (inFeed() && !list.before) stop('native is out already, and this one names no version before it: nobody could go back')
    const commit = at ? 'this PC' : fs.readFileSync(path.join(a, 'commit.txt'), 'utf8').trim(), notes = path.join(ROOT, 'spike/native/packaging/release/notes.md')
    const l = JSON.parse(fs.readFileSync(path.join(ROOT, 'renderer/src/web/woke/shared/leagues.json'))), head = `**Version ${v}, made for PoE 1: ${l.poe1} · PoE 2: ${l.poe2}**`
    if (!at && !fs.readFileSync(notes, 'utf8').startsWith(head)) stop(`notes.md doesn't start with ${head}`)
    place.ready(commit)
    for (const f of fs.readdirSync(a).filter(f => /\.(exe|pack)$/.test(f))) if (!place.signed(path.join(a, f))) stop(`GitHub has no record of building ${f}. Only what native-release.yml built and signed goes out`)
    step(`a pre-release v${v} of ${commit.slice(0, 9)} with ${fs.readdirSync(a).length} files. Today's app doesn't look at pre-releases.`, () => place.create(v, a, fs.readdirSync(a), notes, commit))
    // The app of the first testers asks it for updates.
    if (!inFeed()) step(`native's own feed, new: ${v}`, () => place.putFeed(JSON.stringify({ ...list, share: 0 }), `${v} for 0 of 100`))
    break
  }
  case 'today': {
    const n = number(b), r = native(v), last = place.latest()
    if (older(who.over.newest, last) && older(v, last)) stop(`${last} is out for today's players already, and ${v} is older`)
    const feed = inFeed()
    if (n && feed?.version !== v) stop(`players who have native don't get ${v} yet: rollout.mjs native ${v} <share> first`)
    if (!n && last !== v) stop(`${v} isn't "latest", so nobody of today's app gets it anyway`)
    setToday(n)
    if (n && (last !== v || r.prerelease)) step(`${v} becomes GitHub's "latest", in the place of ${last}: from now on today's apps see it, and the website's Download leads to it`, () => place.makeLatest(v))
    break
  }
  case 'native': {
    const n = number(b); native(v)
    const feed = inFeed()
    if (feed && older(v, feed.version)) stop(`the feed has ${feed.version}. An older one takes nobody back: put the good code out under a higher number`)
    setNative(n)
    break
  }
  case 'stop':
  case 'withdraw': {
    const r = native(v)
    if (inFeed()?.version === v) setNative(0)
    setToday(0)
    if (what === 'withdraw' && (place.latest() === v || !r.prerelease)) {
      step(`${who.over.newest} of today's app is GitHub's "latest" again, and the website's Download leads to it`, () => place.makeLatest(who.over.newest))
      step(`${v} is a pre-release again`, () => place.makePre(v))
    }
    break
  }
  case 'announce': {
    native(v)
    const now = share(place.file(v, 'latest.yml'))
    if (place.latest() !== v || now !== 100) stop(`${v} goes to ${place.latest() === v ? now : 0} of 100. The post waits until everybody can have it.`)
    step(`the Discord post for ${v}`, () => place.announce(v))
    break
  }
  default: console.info(fs.readFileSync(fileURLToPath(import.meta.url), 'utf8').split('\n').filter((l, i, all) => all.slice(0, i + 1).every(x => x.startsWith('//'))).map(l => l.slice(3)).join('\n')); process.exit(2)
}

if (!steps.length) { console.info('It is like that already: nothing to do.'); process.exit(0) }
const words = `publish native ${v}`
if (word !== words) {
  for (const s of steps) console.info(`would do: ${s.say}`)
  if (word !== undefined) stop(`"${word}" aren't the words. Nothing was changed.`)
  console.info(`Nothing was changed. To do it: the same with --word "${words}"`)
  process.exit(0)
}
for (const s of steps) { s.go(); console.info(`done: ${s.say}`) }
