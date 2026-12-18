<template>
  <div :class="$style.wrap" :style="{ '--rare-head': `${headH}px` }" data-qa="rare">
    <!-- Build, saved filters, pool, search: pinned to the window's top while the mods scroll -->
    <div ref="headEl" :class="$style.pinTop" data-qa="rare-head">
    <div :class="$style.top">
      <span :class="$style.dim" class="w-trunc" :title="buildLabel" data-qa="rare-build">{{ buildLabel }}</span>
      <WSegmented :class="$style.end" :model-value="state.pool" :options="poolOptions" data-qa="rare-pool" @update:model-value="state.pool = $event as RarePoolId" />
    </div>
    <div :class="$style.top" data-qa="rare-saved">
      <span :class="$style.dim">Saved</span>
      <select :class="$style.sel" :value="current" aria-label="Saved filters" data-qa="rare-saved-pick" @change="load(($event.target as HTMLSelectElement).value)">
        <option value="">{{ savedHere.length ? 'Pick a saved filter' : 'None saved for this build' }}</option>
        <option v-for="s in savedHere" :key="s.name" :value="s.name">{{ s.name }}</option>
      </select>
      <input v-model="saveAs" :class="$style.name" type="text" placeholder="Name" aria-label="Filter name" data-qa="rare-save-name" @keydown.stop @keydown.enter="saveFilter">
      <WButton size="sm" variant="ghost" :disabled="!saveAs.trim() || !ticked.length" data-qa="rare-save" @click="saveFilter">Save filter</WButton>
      <WButton v-if="current" size="sm" variant="ghost" icon="fas fa-trash" title="Remove this saved filter" data-qa="rare-delete" @click="deleteFilter">Remove</WButton>
    </div>
    <WSearchField v-if="mods.length" v-model="query" things="mods" placeholder="Search mods: crit multi, life, fire res…" data-qa="rare-search-mods" @keydown.stop />
    <div v-if="query.trim() && mods.length" :class="$style.dim" data-qa="rare-search-note">{{ searchNote }}</div>
    </div>

    <div :class="$style.split">
      <!-- Tags -->
      <div :class="$style.rail" data-qa="rare-tags">
        <div :class="[$style.marked, { [$style.markedOn]: ticked.length }]" data-qa="rare-marked">
          <i class="fas fa-check" aria-hidden="true" /> {{ ticked.length }} marked<template v-if="mustCount"> · <i class="fas fa-lock" aria-hidden="true" /> {{ mustCount }}</template>
        </div>
        <button v-for="t in tagList" :key="t.id" type="button" :title="t.marked ? `${t.id}: ${t.marked} marked of ${t.count}` : t.id" :class="[$style.tag, { [$style.tagOn]: litTags.includes(t.id) }]" :style="{ '--tc': t.colour }"
          :aria-pressed="litTags.includes(t.id)" :data-qa="`rare-tag-${t.id}`" @click="toggleTag(t.id)">
          <i class="fas" :class="[t.icon, $style.ico]" />
          <span :class="$style.tname">{{ t.id }}</span>
          <span v-if="fromBuild.includes(t.id)" :class="$style.dot" title="Your build uses it">•</span>
          <span v-if="t.marked" :class="$style.mk" :title="`${t.marked} marked`" data-qa="rare-tag-marked">{{ t.marked }}</span>
          <span :class="$style.n">{{ t.count }}</span>
        </button>
        <button v-if="litTags.length" type="button" :class="$style.clear" data-qa="rare-tags-clear" @click="state.tags = []">Show all</button>
      </div>

      <!-- Mods -->
      <div :class="$style.list">
        <div v-if="!mods.length" :class="$style.dim">{{ loadNote }}</div>
        <table v-else :class="$style.grid" data-qa="rare-grid" @mouseleave="refreshPins" @focusout="onGridFocusOut">
          <thead>
            <tr>
              <th />
              <th />
              <th :class="$style.left">Mod</th>
              <th v-for="c in pool.cols" :key="c.kind" :class="$style.colHead">
                <img v-if="art(c.base)" v-item-tip="{ name: c.base }" :src="art(c.base)!" :alt="c.short" :class="$style.colArt">
                <span v-else v-item-tip="{ name: c.base }">{{ c.short }}</span>
              </th>
              <th title="The lowest roll it must have. Empty: any roll.">Min</th>
              <th title="Trade weight: the site multiplies the rolled number by it.">Wt</th>
            </tr>
          </thead>
          <tbody v-for="side in sides" :key="side.gen">
            <tr :class="$style.sideRow"><td colspan="99">{{ side.label }} <span :class="$style.n">{{ side.ticked }} ticked · a jewel has up to 2</span></td></tr>
            <tr v-for="m in side.rows" :key="m.key" :class="[$style.row, { [$style.on]: stateOf(m) !== 'off' }]" :style="{ '--tc': colourOf(m) }" data-qa="rare-row" :data-state="stateOf(m)">
              <td :class="$style.edge">
                <button type="button" :class="[$style.box, { [$style.boxOn]: stateOf(m) !== 'off' }]" role="checkbox"
                  :aria-checked="stateOf(m) === 'must' ? 'true' : stateOf(m) === 'want' ? 'mixed' : 'false'" :aria-label="`Tick ${m.text}`"
                  :title="stateOf(m) === 'must' ? 'Must: every result has it. Click to untick.' : stateOf(m) === 'want' ? 'Want. Click again for Must.' : 'Click to want it'"
                  data-qa="rare-tick" @click="cycle(m)">
                  <i v-if="stateOf(m) === 'must'" class="fas fa-lock" :class="$style.lock" />
                </button>
              </td>
              <td :class="$style.icos"><i v-for="t in m.tags" :key="t" class="fas" :class="[TAG_BY_ID.get(t)?.icon]" :style="{ color: TAG_BY_ID.get(t)?.colour }" :title="t" /></td>
              <td :class="$style.fx" v-mod-tip="tipFor(m)">{{ m.text }}</td>
              <td v-for="c in pool.cols" :key="c.kind" :class="$style.gemCell">
                <i v-if="m.kinds.includes(c.kind)" :class="$style.gem" :style="{ background: c.colour }" :title="`Rolls on ${c.base}`" />
              </td>
              <td><input :class="$style.num" type="number" step="1" :placeholder="m.lo != null ? String(m.lo) : ''" :value="pickOf(m)?.min ?? ''"
                :aria-label="`Lowest roll of ${m.text}`" data-qa="rare-min" @keydown.stop @change="setMin(m, ($event.target as HTMLInputElement).value)"></td>
              <td><input :class="$style.num" type="number" step="0.5" min="0" :value="weightOf(m)"
                :aria-label="`Weight of ${m.text}`" data-qa="rare-weight" @keydown.stop @change="setWeight(m, ($event.target as HTMLInputElement).value)"></td>
            </tr>
          </tbody>
        </table>
        <div v-if="mods.length && !visible.length" :class="$style.dim">No mods have these tags here.</div>
      </div>
    </div>

    <!-- The search: pinned to the window's bottom -->
    <div :class="$style.pinBottom">
    <div :class="$style.foot" data-qa="rare-foot">
      <WSegmented v-model="state.mode" :options="MODES" data-qa="rare-mode" />
      <template v-if="state.mode === 'count'">
        <span :class="$style.dim">Need</span>
        <WSegmented :model-value="String(state.need)" :options="NEEDS" data-qa="rare-need" @update:model-value="state.need = Number($event)" />
      </template>
      <template v-else>
        <span :class="$style.dim">Min total</span>
        <input :class="$style.num" type="number" min="0" step="1" :placeholder="String(suggested)" :value="state.minWeight ?? ''"
          aria-label="Minimum weighted total" data-qa="rare-total" @keydown.stop @change="setTotal(($event.target as HTMLInputElement).value)">
      </template>
      <span :class="$style.dim">max</span>
      <input :class="$style.num" type="number" min="0" step="0.5" placeholder="any" :value="state.maxDiv ?? ''"
        aria-label="Highest price in divines" data-qa="rare-max" @keydown.stop @change="setMax(($event.target as HTMLInputElement).value)">
      <span :class="$style.dim">div</span>
      <WButton size="sm" variant="ghost" :class="$style.end" :disabled="!ticked.length" data-qa="rare-clear" @click="clearPool">Clear</WButton>
      <span data-qa="rare-save-search"><SaveSearchButton :get-link="searchLink" :suggest-name="saveName" @saved="onTradeSaved" /></span>
      <WButton size="sm" variant="primary" data-qa="rare-search" :disabled="!ticked.length" @click="search">Search</WButton>
    </div>
    <div :class="[$style.dim, { [$style.warn]: noFit }]" data-qa="rare-summary">{{ summary }}</div>
    </div>
  </div>
</template>

<script setup lang="ts">
// Rare jewels: build a trade search for rare jewels that fit your build (Guy's
// picks, WOKEPOET-1066). Pick the pool (plain jewels, or Time-Lost / Abyss),
// light tags, tick mods (Want, then Must), give each a Min roll and a raw
// trade weight, save it as a named filter with the build, and search.
import { computed, onBeforeUnmount, reactive, shallowRef, watch } from 'vue'
import { useLeagues } from '@/web/background/Leagues'
import { getTradeEndpoint } from '@/web/price-check/trade/common'
import { WButton, WSegmented, itemArt, toast, vItemTip } from '../../ui'
import WSearchField from '../../ui/WSearchField.vue'
import { vModTip } from '../../ui/tooltip/mod-line-tip'
import type { ModLine } from '../../ui/tooltip/mod-line-tip'
import { priceCheckTradeStatus } from '../../shared/trade-status'
import { dataFileUrl, onSharedDataChange } from '../../app/live-data'
import { activeGame } from '../../game'
import { tradeUrl } from '../../search/search'
import SaveSearchButton from '../../trade-searches/SaveSearchButton.vue'
import { POOLS, POOL_FILES, rareMods, searchWords, shownMods, tagCounts, textMatches } from './pool'
import type { JewelModFile, RareGame, RareMod, RarePoolId } from './pool'
import { RARE_TAGS, OTHER_TAG, TAG_BY_ID, tagsFromBuild } from './tags'
import { bestTotal, noJewelFits, onlyJewel, rareQuery, searchBase } from './query'
import type { RareSearchPick } from './query'
import { rareStat } from './trade'
import { initRareState } from '../widget'
import type { MegaloWidget, RarePick, RareState } from '../widget'

const props = defineProps<{
  config: MegaloWidget
  shown: boolean
  anchor: () => Element | undefined
  // The Megalomaniac tab's tags found in your build ("Spells", "Fire").
  buildTags: readonly string[]
  buildKey: string
  buildLabel: string
}>()

const MODES = [{ value: 'count', label: 'Count' }, { value: 'weight', label: 'Weight' }]
const NEEDS = ['1', '2', '3', '4'].map(v => ({ value: v, label: v }))
// A jewel has 4 mods at most.
const MAX_MUST = 4
const leagues = useLeagues()

// ---- state, per game ----
const game = computed<RareGame>(() => activeGame.value === 'poe2' ? 'poe2' : 'poe1')
const rare = props.config.rare
const state = computed<RareState>(() => (rare[game.value] ??= initRareState()))
const pool = computed(() => POOLS[game.value][state.value.pool] ?? POOLS[game.value].jewels)
const poolOptions = computed(() => (['jewels', 'alt'] as const).map(id => ({ value: id, label: POOLS[game.value][id].label })))

// ---- the mod list ----
const files = reactive<Partial<Record<RareGame, JewelModFile>>>({})
const failed = shallowRef(false)
let loading: Promise<void> | null = null
function loadFile () {
  const g = game.value
  if (files[g] || loading) return
  failed.value = false
  loading = fetch(dataFileUrl(POOL_FILES[g]))
    .then(r => { if (!r.ok) throw new Error(`HTTP ${r.status}`); return r.json() as Promise<JewelModFile> })
    .then(f => { files[g] = f })
    .catch(() => { failed.value = true })
    .finally(() => { loading = null; if (props.shown && !files[game.value]) loadFile() })
}
watch([() => props.shown, game], ([open]) => { if (open) loadFile() }, { immediate: true })
onBeforeUnmount(onSharedDataChange(() => { delete files.poe1; delete files.poe2; if (props.shown) loadFile() }))
const loadNote = computed(() => failed.value ? "Couldn't read the jewel mod list. Close the window and open it again to retry." : 'Reading the jewel mod list…')

const mods = computed<RareMod[]>(() => { const f = files[game.value]; return f ? rareMods(f, pool.value) : [] })
// Picks are kept per pool: the PoE 1 pools share some wordings (resistances,
// attributes), and a tick on one must not carry over to the other.
function pk (m: RareMod): string { return `${state.value.pool}|${m.key}` }
const byKey = computed(() => new Map(mods.value.map(m => [pk(m), m])))

// ---- tags: your build's until you change them ----
const fromBuild = computed(() => tagsFromBuild(props.buildTags))
const litTags = computed(() => state.value.tags ?? fromBuild.value)
const counts = computed(() => tagCounts(mods.value))
const tagList = computed(() => [...RARE_TAGS, OTHER_TAG].filter(t => counts.value.get(t.id)).map(t => ({ ...t, count: counts.value.get(t.id)!, marked: ticked.value.filter(m => m.tags.includes(t.id)).length })))
function toggleTag (id: string) {
  const now = litTags.value
  state.value.tags = now.includes(id) ? now.filter(t => t !== id) : [...now, id]
}
// The search looks through every mod, whatever tags are lit.
const query = shallowRef('')
// The pinned header's height, so the tag rail sticks just under it.
const headEl = shallowRef<HTMLElement | null>(null)
const headH = shallowRef(0)
const headObs = new ResizeObserver(([e]) => { headH.value = Math.round(e.borderBoxSize?.[0]?.blockSize ?? e.target.getBoundingClientRect().height) })
watch(headEl, (el, old) => { if (old) headObs.unobserve(old); if (el) headObs.observe(el) })
onBeforeUnmount(() => headObs.disconnect())
const words = computed(() => searchWords(query.value))
const searchHits = computed(() => mods.value.filter(m => textMatches(m.text, words.value)))
const searchNote = computed(() => searchHits.value.length ? `${searchHits.value.length} ${searchHits.value.length === 1 ? 'mod' : 'mods'} in every tag` : 'No mod has those words.')
const visible = computed(() => {
  const list = words.value.length ? searchHits.value : shownMods(mods.value, litTags.value)
  // Ticked mods stay in view when their tag is off: they still search.
  const extra = mods.value.filter(m => state.value.picks[pk(m)]?.on && !list.includes(m))
  return [...list, ...extra]
})
// Marked mods pinned on top (Musts first). The order is taken when the list
// changes or the mouse leaves it, never while you tick: a row never moves out
// from under the cursor (Guy's rule: hover never moves the UI).
const pinRank = shallowRef(new Map<string, number>())
function refreshPins () {
  const next = new Map<string, number>()
  for (const m of mods.value) { const s = stateOf(m); if (s !== 'off') next.set(pk(m), s === 'must' ? 0 : 1) }
  pinRank.value = next
}
function onGridFocusOut (e: FocusEvent) {
  const to = e.relatedTarget as Node | null
  if (!to || !(e.currentTarget as Element).contains(to)) refreshPins()
}
watch([words, litTags, () => state.value.pool, mods], refreshPins, { immediate: true })
const sides = computed(() => (['prefix', 'suffix'] as const).map(gen => {
  const all = visible.value.filter(m => m.gen === gen)
  // While searching, the hits lead; marked mods kept in view sit after them.
  const hit = new Set(words.value.length ? searchHits.value : [])
  const rank = (m: RareMod) => (words.value.length && !hit.has(m) ? 10 : 0) + (pinRank.value.get(pk(m)) ?? 2)
  const rows = all.map((m, i) => ({ m, i })).sort((a, b) => rank(a.m) - rank(b.m) || a.i - b.i).map(x => x.m)
  return { gen, label: gen === 'prefix' ? 'Prefixes' : 'Suffixes', rows, ticked: rows.filter(m => state.value.picks[pk(m)]?.on).length }
}).filter(s => s.rows.length))
function colourOf (m: RareMod): string { return TAG_BY_ID.get(m.tags[0])?.colour ?? OTHER_TAG.colour }
function art (base: string): string | null { return itemArt({ name: base }) }

// ---- picks ----
function clearPool () {
  setTimeout(refreshPins)
  const own = `${state.value.pool}|`
  state.value.picks = Object.fromEntries(Object.entries(state.value.picks).filter(([k]) => !k.startsWith(own)))
}
function pickOf (m: RareMod): RarePick | undefined { return state.value.picks[pk(m)] }
function stateOf (m: RareMod): 'off' | 'want' | 'must' { const p = pickOf(m); return !p?.on ? 'off' : p.must ? 'must' : 'want' }
function weightOf (m: RareMod): number { return pickOf(m)?.weight ?? 1 }
function put (m: RareMod, change: Partial<RarePick>) {
  const p: RarePick = { ...(state.value.picks[pk(m)] ?? { on: false }), ...change }
  state.value.picks = { ...state.value.picks, [pk(m)]: p }
}
const mustCount = computed(() => ticked.value.filter(m => pickOf(m)?.must).length)
function cycle (m: RareMod) {
  const s = stateOf(m)
  if (s === 'off') put(m, { on: true, must: false })
  else if (s === 'want' && mustCount.value < MAX_MUST) put(m, { must: true })
  else put(m, { on: false, must: false })
}
function setMin (m: RareMod, raw: string) {
  const v = Number(raw)
  put(m, { min: raw.trim() === '' || !Number.isFinite(v) ? null : v, ...(raw.trim() !== '' ? { on: true } : {}) })
}
function setWeight (m: RareMod, raw: string) {
  const v = Number(raw)
  put(m, { weight: raw.trim() === '' || !(v >= 0) ? 1 : v, on: true })
}
const ticked = computed(() => Object.entries(state.value.picks).filter(([, p]) => p.on).map(([k]) => byKey.value.get(k)).filter((m): m is RareMod => m != null))

// ---- saved filters, kept with the build ----
const savedKey = computed(() => `${game.value}|${props.buildKey}`)
const savedHere = computed(() => rare.saved[savedKey.value] ?? [])
const current = shallowRef('')
const saveAs = shallowRef('')
watch(savedKey, () => { current.value = ''; saveAs.value = '' })
function copy (s: RareState): RareState { return JSON.parse(JSON.stringify(s)) as RareState }
function saveFilter () {
  const name = saveAs.value.trim()
  if (!name || !ticked.value.length) return
  const list = savedHere.value.filter(s => s.name !== name)
  rare.saved = { ...rare.saved, [savedKey.value]: [...list, { name, state: copy(state.value) }] }
  current.value = name
  toast(`Saved "${name}" with this build`, { anchor: props.anchor() })
}
// Saved to Trade searches: kept in the tab's Saved list too, under that name.
function onTradeSaved (name: string) {
  saveAs.value = name
  saveFilter()
}
function load (name: string) {
  setTimeout(refreshPins)
  current.value = name
  const s = savedHere.value.find(x => x.name === name)
  if (!s) return
  rare[game.value] = copy(s.state)
  saveAs.value = name
}
function deleteFilter () {
  const name = current.value
  rare.saved = { ...rare.saved, [savedKey.value]: savedHere.value.filter(s => s.name !== name) }
  current.value = ''
}

// ---- tooltip ----
function tipFor (m: RareMod): ModLine {
  const on = pool.value.cols.filter(c => m.kinds.includes(c.kind)).map(c => c.base)
  return {
    head: `${m.gen === 'prefix' ? 'Prefix' : 'Suffix'} · ${m.tags.join(', ')}`,
    text: m.text,
    notes: [`Rolls on ${on.join(', ')}${game.value === 'poe2' && state.value.pool === 'jewels' ? ', and Diamond (it rolls all three)' : ''}`]
  }
}

// ---- search ----
const noFit = computed(() => noJewelFits(ticked.value, pool.value))
const only = computed(() => onlyJewel(ticked.value, pool.value))
const suggested = computed(() => bestTotal(ticked.value.map(m => ({ hi: m.hi, weight: weightOf(m) }))) / 2 | 0)
function setMax (raw: string) { const v = Number(raw); state.value.maxDiv = raw.trim() === '' || !(v > 0) ? null : v }
function setTotal (raw: string) { const v = Number(raw); state.value.minWeight = raw.trim() === '' || !(v >= 0) ? null : v }
const summary = computed(() => {
  const n = ticked.value.length
  if (!n) return 'Tick the mods you want. Click a tick again for Must: every result has it.'
  if (noFit.value) return 'No one jewel rolls all the ticked mods: the search finds nothing. Untick the ones in different columns.'
  const must = mustCount.value
  const rule = state.value.mode === 'count'
    ? `${must ? `${must} must, ` : ''}needs ${Math.min(state.value.need, n - must)} of the other ${n - must}`
    : `weighted total ${state.value.minWeight ?? suggested.value}+${must ? `, ${must} must` : ''}`
  return `${n} ticked · ${rule} · ${only.value ? `${only.value.base}${pool.value.alsoRolls ? ` or ${pool.value.alsoRolls}` : ''} only` : `any ${pool.value.label === 'Jewels' ? 'jewel' : pool.value.label + ' jewel'}`}`
})

function searchLink (quiet = false): string {
  const say = (text: string) => { if (!quiet) toast(text, { anchor: props.anchor() }) }
  const league = leagues.selectedId.value
  if (!league) { say('Pick a league in the settings first'); return '' }
  const picks: RareSearchPick[] = ticked.value.flatMap(m => {
    const stat = rareStat(m.text)
    const p = pickOf(m)!
    return stat ? [{ statId: stat.id, flip: stat.flip, min: p.min ?? null, weight: weightOf(m), must: Boolean(p.must) }] : []
  })
  if (!picks.length) { say('Tick at least one mod first'); return '' }
  const missed = ticked.value.length - picks.length
  if (missed) say(`${missed} ticked ${missed === 1 ? "mod isn't" : "mods aren't"} on the trade site, so ${missed === 1 ? "it's" : "they're"} left out`)
  const q = rareQuery(picks, {
    mode: state.value.mode,
    need: state.value.need,
    minWeight: state.value.minWeight ?? suggested.value,
    maxDiv: state.value.maxDiv,
    category: pool.value.category,
    type: searchBase(ticked.value, pool.value)
  })
  const full = { ...q, status: priceCheckTradeStatus() }
  return game.value === 'poe2' ? poe2Url(league, full) : tradeUrl(league, full, getTradeEndpoint())
}
// PoE 2's trade URL (its own path); loaded with the tab, which is lazy.
let poe2Pool: typeof import('../poe2/pool') | null = null
watch(game, async g => { if (g === 'poe2' && !poe2Pool) poe2Pool = await import('../poe2/pool') }, { immediate: true })
function poe2Url (league: string, q: object): string {
  return poe2Pool ? poe2Pool.poe2TradeUrl(league, q, getTradeEndpoint()) : ''
}

function search () {
  const link = searchLink()
  if (link) window.open(link)
}
function saveName (): string {
  const head = current.value || ticked.value.slice(0, 2).map(m => m.text.replace(/^[+(\d.\-)%\s]+/, '')).join(', ')
  return `Rare jewel: ${head}${!current.value && ticked.value.length > 2 ? ` +${ticked.value.length - 2}` : ''}`
}
</script>

<style module>
.wrap { display: grid; grid-template-columns: minmax(0, 1fr); gap: 8px; font-size: var(--w-fs-sm); }
.top { display: flex; align-items: center; gap: 6px; min-width: 0; }
.end { margin-left: auto; }
.dim { color: var(--w-dim); }
.warn { color: var(--w-bad-fg, var(--w-down)); }
.n { color: var(--w-dim); margin-left: auto; }
.sel, .name, .num {
  background: var(--w-well); border: 1px solid var(--w-well-line, var(--w-line)); color: var(--w-fg);
  font: inherit; padding: 1px 4px; border-radius: 2px; min-width: 0;
}
.sel { max-width: 14rem; }
.name { width: 9rem; }
.num { width: 3.6em; font-variant-numeric: tabular-nums; text-align: right; }
.split { display: grid; grid-template-columns: 8.5rem minmax(0, 1fr); gap: 8px; align-items: start; }
.marked { color: var(--w-dim); padding: 2px 6px 4px; border-bottom: 1px solid var(--w-line-soft); margin-bottom: 2px; white-space: nowrap; }
.markedOn { color: var(--w-gold-hi); }
.mk { margin-left: auto; min-width: 1.4em; text-align: center; border-radius: 2px; background: var(--w-gold-hi); color: var(--w-panel-solid-base, #0a0806); font-variant-numeric: tabular-nums; }
.mk + .n { margin-left: 6px; }
.rail { display: grid; gap: 1px; border-right: 1px solid var(--w-line); padding-right: 6px; position: sticky; top: calc(var(--rare-head, 0px) + 8px); align-self: start; }
.pinTop, .pinBottom { position: sticky; z-index: 2; display: grid; grid-template-columns: minmax(0, 1fr); gap: 6px; background: var(--w-panel-solid-base, #13110f); }
.pinTop { top: 0; padding-bottom: 6px; border-bottom: 1px solid var(--w-line); }
.pinBottom { bottom: 0; padding: 0 0 4px; }
.tag {
  display: flex; align-items: center; gap: 6px; padding: 2px 6px; border: 0; background: none; cursor: pointer;
  color: var(--w-dim); font: inherit; font-family: var(--w-label); text-align: left; border-radius: 2px;
}
.tag:hover, .tag:focus-visible { color: var(--w-fg); outline: none; background: var(--w-well); }
.tag .ico { width: 1.1em; text-align: center; color: var(--tc); opacity: 0.45; }
.tagOn { color: var(--tc); background: color-mix(in srgb, var(--tc) 12%, transparent); box-shadow: inset 2px 0 0 var(--tc); }
.tagOn .ico { opacity: 1; }
.tname { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.dot { color: var(--w-gold-hi); }
.clear { border: 0; background: none; color: var(--w-dim); font: inherit; font-size: var(--w-fs-xs); cursor: pointer; text-align: left; padding: 4px 6px; }
.clear:hover { color: var(--w-fg); }
.list { min-width: 0; }
.grid { width: 100%; border-collapse: collapse; }
.grid th { font-family: var(--w-label); color: var(--w-label); font-weight: 400; padding: 2px 3px; text-align: center; white-space: nowrap; }
.grid th.left { text-align: left; }
.colArt { width: calc(20px * var(--w-text-scale, 1)); height: calc(20px * var(--w-text-scale, 1)); display: block; margin: auto; }
.colHead { width: 1.6rem; }
.sideRow td { color: var(--w-label); font-family: var(--w-label); padding: 6px 4px 2px; border-bottom: 1px solid var(--w-line); }
.sideRow .n { margin-left: 6px; }
.row td { padding: 1px 3px; border-bottom: 1px solid var(--w-line-soft); vertical-align: middle; }
.row:hover td { background: var(--w-well); }
.row.on td { background: var(--w-well); }
.edge { box-shadow: inset 3px 0 0 color-mix(in srgb, var(--tc) 35%, transparent); padding-left: 7px !important; width: 1.6rem; }
.row.on .edge { box-shadow: inset 3px 0 0 var(--tc); }
.box {
  width: calc(14px * var(--w-text-scale, 1)); height: calc(14px * var(--w-text-scale, 1)); padding: 0; display: grid; place-items: center; cursor: pointer;
  border: 1px solid var(--w-chip-line, var(--w-line)); background: var(--w-chip-ground, transparent); border-radius: 2px;
}
.box:focus-visible { outline: 1px solid var(--w-frame-hi, var(--w-accent)); }
.boxOn { background: var(--w-gold-hi); border-color: var(--w-gold-hi); }
.lock { font-size: 0.6em; color: var(--w-panel-solid-base, #0a0806); }
.icos { white-space: nowrap; width: 1px; }
.icos i { font-size: 0.85em; margin-right: 3px; }
.fx { color: var(--w-r-magic, #8888ff); white-space: pre-line; }
.row:not(.on) .fx { opacity: 0.78; }
.gemCell { text-align: center; width: 1.6rem; }
.gem { display: inline-block; width: 7px; height: 7px; transform: rotate(45deg); }
.foot { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; border-top: 1px solid var(--w-line); padding-top: 6px; }
</style>
