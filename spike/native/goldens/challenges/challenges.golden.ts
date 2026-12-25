// Random guides, profiles and names through today's League challenges: its
// addresses and scripts, what a profile adds to the guide's ticks, the count
// and next ones it keeps, the reward marks, and the league a count belongs to.
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import * as C from '@/web/woke/challenges/widget'
import type { GuideRow, ProfileRow } from '@/web/woke/challenges/widget'

let seed = 11
const rnd = () => {
  seed = (seed + 0x6D2B79F5) | 0
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed)
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296
}
const some = (n: number) => Math.floor(rnd() * n)
const one = <T>(list: readonly T[]): T => list[some(list.length)]

const NAMES = ["Beginner's Basics", 'Beginners basics', 'Deep Dive', "Peddler's Produce I", "Peddler's Produce II", 'Vanquished Villains', 'Élan Vital', 'Lan-Vital', '…', '']
const guide = (): GuideRow[] => Array.from({ length: some(9) }, (_, i) => ({ n: i + 1, name: one(NAMES), anchor: `${i}`, done: rnd() < 0.4 }))
const profile = (): ProfileRow[] => Array.from({ length: some(9) }, () => {
  const need = one([null, 0, 1, 3, 40])
  return { name: one(NAMES), have: need == null ? null : some(need + 3), need, done: rnd() < 0.4 }
})
// WidgetChallenges.vue keeps these two to itself: its own text runs here.
const vue = fs.readFileSync(path.resolve(__dirname, '../../../../renderer/src/web/woke/challenges/WidgetChallenges.vue'), 'utf8')
const [, body] = /function challengeLeague \([^\n]*\{\n([\s\S]*?)\n\}/.exec(vue)!
const league = new Function('id', body) as (id: string | null) => string | null

it('writes them', () => {
  const out: string[] = []
  const put = (kind: string, v: object) => out.push(JSON.stringify({ kind, ...v }))
  for (const url of ['', '  ', 'http://x.y', 'HTTPS://x.y/g ', ' https://example.com/g ', 'javascript:alert(1)', 'https://', '\ufeffhttps://a']) put('url', { url, is: C.guideUrl(url) })
  for (const name of ['Name#1234', ' Name#1234 ', 'we ird#1', 'a#b#c', 'Élan#1', "o'x(1)!*~", 'x/y?z&%', '名前#22']) put('profile', { name, is: C.profileUrl(name) })
  put('scripts', { guide: C.READ_GUIDE_JS, profile: C.READ_PROFILE_JS, css: C.guideSkinCss('#1d1a16') })
  for (const n of [1, 40]) put('tick', { n, toggle: C.toggleTickJs(n), tick: C.tickJs(n) })
  for (const at of ['1beginnersbasics', 'a"); alert("x', '\\ é\n\u0001']) put('scroll', { at, is: C.scrollToJs(at) })
  for (const rows of [0, 1]) for (const notFound of [true, false]) for (let tries = 1; tries <= 20; tries++) put('read', { rows, notFound, tries, is: C.readProfile({ rows: Array(rows).fill(null), notFound }, tries) })
  for (let i = 0; i < 1500; i++) {
    const g = guide()
    const p = rnd() < 0.15 ? null : profile()
    const { rows, toTick, matched } = C.mergeProgress(g, p)
    put('merge', { guide: g, profile: p, rows, toTick, matched, summary: C.summarize(rows), part: rows.map(r => C.partDone(r)) })
  }
  for (let total = 0; total <= 60; total++) put('rewards', { total, at: C.rewardNotches(total), says: [0, 11, 24, 60].map(done => C.rewardTip(24, done)) })
  for (const filter of ['', '  ', 'peddler', '3 ped', 'DIVE', ' deep ', 'élan', 'ÉLAN', '2 ', 'x']) put('filter', { filter, is: NAMES.map((name, n) => C.matchesFilter({ n, name, anchor: '', done: false }, filter)) })
  for (const id of [null, '', 'Standard', 'standard', 'Hardcore', 'SSF Standard', 'SSF Hardcore', 'Ruthless', 'Mirage', 'Hardcore Mirage', 'HC Mirage', 'SSF Mirage', 'HC SSF Mirage', 'SSF Ruthless HC Mirage', 'Ruthless Mirage', 'hardcore mirage', 'My league (PL123)', 'My (pl9) x', 'My (PL) x', 'Hardcore ', 'HC SSF ', 'Standard 2', 'Mirage  ', 'Hardcore Standard']) put('league', { id, is: league(id) })
  fs.writeFileSync(path.join(__dirname, 'challenges.ndjson.gz'), gzipSync(out.join('\n') + '\n', { level: 9 }))
})
