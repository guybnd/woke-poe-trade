// Both readers' texts against what the screenshots really say, through the
// page's own parsers. Today's from today.json.br, native's from the file
// crates/screen/tests writes with WOKE_SAVE=<file>; give it as WOKE_JUDGE.
import fs from 'fs'
import path from 'path'
import { brotliDecompressSync } from 'zlib'
import { expect, it } from 'vitest'
import { TooltipMatcher } from '../../../../renderer/src/web/woke/map-mods/tooltip-parse'
import { parseMonolith } from '../../../../renderer/src/web/woke/essence-scan/essences'
import { parseAreaModLines } from '../../../../renderer/src/web/woke/death-recap/area-list'
import { scoreRows, setCombinations } from '../../../../renderer/src/web/woke/runeshape/runes'
import { matchRumourMap, rateRumourLines } from '../../../../renderer/src/web/woke/runeshape/rumours'
import comboTable from '../../../../renderer/public/data/runeshape-combinations.json'
import { areaMods } from './area-mods'
import { fixtures, type Scene } from './scenes'

setCombinations(comboTable as unknown as Parameters<typeof setCombinations>[0])
const RUMOURS: Record<string, string[]> = {
  'rumours-2-consumes-left': ['Sulphite!', 'Something Fishy'],
  'rumours-2-consumes-topleft': ["It's Warm", 'Nothing to drink'],
  'rumours-3-consumes-centre': ['Cold as ice', 'Nothing to drink', 'Stardrinker'],
  'rumours-3-requires-2292x1392': ["It's Warm", 'Something Fishy', "It's Dry At Least"],
  'map-tooltip-sloughed-gully': ["It's Dry At Least"],
  'runeshape-map-tooltip': ["It's Dry At Least"]
}

it('judges both readers', () => {
  const today = JSON.parse(brotliDecompressSync(fs.readFileSync(path.join(__dirname, 'today.json.br'))).toString()).scenes as Array<Scene & { is: any }>
  // 'today': only today's reader is judged, against itself.
  const native: Record<string, any> = process.env.WOKE_JUDGE === 'today' ? Object.fromEntries(today.map(s => [s.name, s.is])) : JSON.parse(fs.readFileSync(process.env.WOKE_JUDGE!, 'utf8'))
  const matcher = new TooltipMatcher(areaMods())
  const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b)
  // What the page would make of a reading, and what's true (undefined: nobody wrote it down).
  const judge = (s: Scene, is: any): { got: unknown, truth?: unknown } | null => {
    const file = path.join(fixtures, s.img.file.replace('.png', '.json'))
    const t = fs.existsSync(file) ? JSON.parse(fs.readFileSync(file, 'utf8')) : {}
    const sorted = (l: string[]) => [...l].sort()
    if (s.ask === 'map') { const p = matcher.parse(is.lines); return { got: { mods: sorted(p?.mods.map(m => m.matcher) ?? []), weak: p?.weak.length, props: Object.fromEntries(Object.keys(t.props).map(k => [k, (p?.props as any)?.[k]])) }, truth: { mods: sorted(t.mods), weak: t.unmatched ?? 0, props: t.props } } }
    if (s.ask === 'essence') return { got: is?.lines ? parseMonolith(is.lines)?.essences.map(e => e.name) ?? [] : [], truth: t.essences ?? [] }
    if (s.ask === 'labels') return { got: sorted(is.map((l: any) => (parseMonolith(l.lines)?.essences.map(e => e.name) ?? []).join(' | ')).filter(Boolean)), truth: sorted((t.labels ?? [t.essences]).map((l: string[]) => l.join(' | '))) }
    if (s.ask === 'area-mods') { const p = parseAreaModLines(is?.lines ?? [], matcher); return { got: { mods: sorted(p.mods.map(m => m.matcher)), weak: p.weak }, truth: { mods: sorted(t.kind === 'area-list' ? t.mods : []), weak: [] } } }
    if (s.ask !== 'runeshape' || !is.data) return s.ask === 'runeshape' ? { got: null } : null
    const truth = RUMOURS[path.basename(s.img.file, '.png')]
    if (is.data.kind === 'rumours') return { got: rateRumourLines(is.data.lines.map((l: any) => l.text)).map(r => r.rumour?.name ?? null), truth }
    if (is.data.kind === 'map') return { got: s.name.includes('island') ? is.data.title : [matchRumourMap(is.data.title)?.rumour.name], truth: s.name.includes('island') ? 'Bleached Shoals' : truth }
    return { got: scoreRows(is.data.rows, { weights: {}, carried: [] }).map(r => ({ row: r.text.toLowerCase().replace(/[^a-z0-9]/g, ''), runes: r.keys.map(k => k.runeId) })) }
  }
  const tally: Record<string, { screens: number, known: number, today: number, native: number, same: number }> = {}
  const worse: string[] = []
  for (const s of today) {
    const a = judge(s, s.is); const b = judge(s, native[s.name])
    if (!a || !b) continue
    const r = tally[`${s.game} ${s.ask}`] ??= { screens: 0, known: 0, today: 0, native: 0, same: 0 }
    r.screens++
    if (same(a.got, b.got)) r.same++
    else console.log(`DIFFERS ${s.name}\n  today  ${JSON.stringify(a.got)}\n  native ${JSON.stringify(b.got)}\n  truth  ${JSON.stringify(a.truth)}`)
    if (a.truth === undefined) continue
    r.known++
    const [ta, na] = [same(a.got, a.truth), same(b.got, b.truth)]
    if (ta) r.today++
    if (na) r.native++
    if (ta && !na) worse.push(s.name)
    if (!ta) console.log(`MISREAD by today: ${s.name}${na ? ' (native reads it)' : ''}`)
  }
  for (const [k, r] of Object.entries(tally)) console.log(`JUDGE ${k}: ${r.screens} screens, same outcome on ${r.same}; right today ${r.today} of ${r.known}, native ${r.native} of ${r.known}`)
  expect(worse).toEqual([])
})
