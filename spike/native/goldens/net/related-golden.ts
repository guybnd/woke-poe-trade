// Shared by net-related-poe1.golden.ts and net-related-poe2.golden.ts: what today's
// side list (RelatedItems.vue) holds for every item text of the parser goldens.
// The first line is the price answer it read, then one line per item.
//   sh run.sh related-poe1 | related-poe2
import fs from 'fs'
import path from 'path'
import { gunzipSync, gzipSync } from 'zlib'
import { createRenderer, defineComponent, h, nextTick, ssrContextKey } from 'vue'
import { parseClipboard, type ParsedItem } from '@/parser'
import { usePoeninja } from '@/web/background/Prices'
import RelatedItems from '@/web/price-check/related-items/RelatedItems.vue'
import { fixture } from '../../../../renderer/test/helpers/game-data'
import * as app from './net-mocks'

const NOW = Date.UTC(2026, 11, 21, 12)
const wait = (ms: number) => new Promise(resolve => setTimeout(resolve, ms))

// A page of nothing: setup and its watchers run, no element is made.
const node = () => ({})
const nothing = () => null
const { createApp } = createRenderer<any, any>({
  insert: nothing, remove: nothing, patchProp: nothing, setText: nothing, setElementText: nothing, parentNode: nothing, nextSibling: nothing, createElement: node, createText: node, createComment: node
})

/** The state the list's template reads, with nothing drawn. */
function listOf (item: ParsedItem) {
  const component = RelatedItems as any
  let state: any
  const running = createApp(defineComponent({
    setup () {
      state = component.setup({ item, clickPosition: 'stash', noFullStack: false }, { emit () {}, attrs: {}, slots: {}, expose () {} })
      return () => h('div')
    }
  }))
  // Vitest compiles components for a server, and those ask for its context.
  running.provide(ssrContextKey, {})
  running.mount({})
  return { state, stop: () => running.unmount() }
}

const price = (p: any) => p ? { min: p.min, max: p.max, currency: p.currency } : null
function shown (state: any) {
  return {
    error: state.result.value && 'error' in state.result.value ? state.result.value.error : null,
    keystones: state.keystones.value?.map((k: any) => ({ id: k.id, name: k.name, by: k.by, own: !!k.own })) ?? [],
    sections: state.sections.value.map((s: any) => ({
      key: s.key,
      title: s.title,
      family: !!s.family,
      rows: s.rows.map((r: any) => ({
        name: r.name, price: price(r.price), own: !!r.highlight, qty: r.qty, lead: r.lead, gives: r.gives, tag: r.tag, plainTag: !!r.ownTag, tagTip: r.tagTip, sub: r.sub?.text, clickable: !!r.clickable
      })),
      shown: s.foul ? state.shownFoul(s).length : s.versions || s.vest ? null : state.shownRows(s).map((r: any) => r.name),
      sum: s.sum ? { label: s.sum.label, value: s.sum.value, missing: s.sum.missing, makes: s.sum.makes ?? null, gain: s.sum.gain ?? null } : null,
      note: s.note ?? null,
      foul: s.foul?.map((k: any) => ({ name: k.name, adds: k.adds, replaces: k.replaces, chaos: k.chaos, own: !!k.own })) ?? [],
      versions: s.versions?.map((v: any) => ({ variant: v.variant, label: v.label, lines: v.lines, chaos: v.chaos, own: !!v.own })) ?? [],
      vest: s.vest ?? [],
      summary: state.summary(s)?.text ?? null
    }))
  }
}

export async function writeGoldens (game: 'poe1' | 'poe2') {
  vi.useFakeTimers({ now: NOW, toFake: ['Date'] })
  const league = game === 'poe2' ? 'Conquerors of Wraeclast' : 'Covens'
  const texts = gunzipSync(fs.readFileSync(path.join(__dirname, `../parser-${game}.ndjson.gz`))).toString('utf-8').split('\n').slice(1).filter(Boolean)
    .map(line => JSON.parse(line) as { id: string, text: string })
  const blob = game === 'poe2' ? poe2Book() : poe1Book()
  app.pickLeague(league)
  app.answer.of = url => url.includes('poe.ninja') ? { body: blob, status: 200 } : { body: '{}', status: 404 }
  if (game === 'poe2') {
    // The app loads these with its PoE 2 reader (woke/poe2/start.ts).
    const [{ POE2_FAMILY_RULES }, { usePoe2FamilyRules }] = await Promise.all([import('@/web/woke/related-family/poe2/family'), import('@/web/woke/related-family/family')])
    usePoe2FamilyRules(POE2_FAMILY_RULES)
  }
  if (game === 'poe2') vi.spyOn(await import('@/web/background/poe2/ninja'), 'loadPoe2Overviews').mockResolvedValue(blob)
  const ninja = usePoeninja()
  ninja.queuePricesFetch()
  for (let i = 0; i < 100 && !ninja.updatedAt.value; i++) { await wait(20); await nextTick() }
  if (!ninja.updatedAt.value) throw new Error('no prices')

  const lines = [JSON.stringify({ league, now: NOW, blob })]
  // The keystones' data loads with the first Timeless jewel; the native list always has it.
  const jewel = game === 'poe1' ? texts.find(t => t.text.includes('Timeless Jewel')) : undefined
  if (jewel) { listOf(parseClipboard(jewel.text)._unsafeUnwrap()).stop(); await wait(1000) }
  let first = true
  for (const { id, text } of texts) {
    const read = parseClipboard(text)
    if (!read.isOk()) continue
    const { state, stop } = listOf(read.value)
    // The files beside the item data load with the first list that wants them.
    await wait(first ? 3000 : 5)
    await nextTick()
    lines.push(JSON.stringify({ id, text, list: shown(state) }))
    stop()
    first = false
  }
  fs.writeFileSync(path.join(__dirname, `net-related-${game}.ndjson.gz`), gzipSync(lines.join('\n') + '\n', { level: 9 }))
}

/** The dense answer, with the rows of two more fixtures. */
function poe1Book () {
  const book = JSON.parse(fixture('http/poe.ninja/poe1/api/economy/current/dense/overviews.json'))
  const more = new Map<string, any[]>()
  const collect = (v: any) => {
    if (Array.isArray(v)) return v.forEach(collect)
    if (!v || typeof v !== 'object') return
    if (typeof v.type === 'string' && typeof v.name === 'string' && typeof v.chaos === 'number') {
      if (!more.has(v.type)) more.set(v.type, [])
      more.get(v.type)!.push({ name: v.name, variant: v.variant, chaos: v.chaos, graph: v.graph ?? [] })
    } else Object.values(v).forEach(collect)
  }
  for (const f of ['ninja-mod-keyed/covens-rows.json', 'ninja-picks-price/covens-rows.json']) collect(JSON.parse(fixture(f)))
  for (const [type, lines] of more) book.itemOverviews.push({ type, lines })
  return JSON.stringify(book)
}
/** The PoE 2 loader's own text: goldens/net's first "overviews" answer. */
function poe2Book () {
  const lines = gunzipSync(fs.readFileSync(path.join(__dirname, 'net-poe2.ndjson.gz'))).toString('utf-8').split('\n').filter(Boolean)
  const found = lines.map(l => JSON.parse(l)).find(l => l.f === 'overviews' && l.o?.text)
  if (!found) throw new Error('no PoE 2 prices in net-poe2.ndjson.gz')
  return found.o.text as string
}
