<template>
  <div :class="$style.wrap" :style="{ '--rare-head': `${headH}px` }" data-qa="rare">
    <!-- Build, saved filters, pool, search: pinned to the window's top while the mods scroll -->
    <div ref="headEl" :class="$style.pinTop" data-qa="rare-head">
    <!-- Pool switch and Saved sit at the end of the window's build strip (picks 6, 7) -->
    <Teleport defer to="#jewel-strip-extra">
      <WSegmented :model-value="state.pool" :options="poolOptions" data-qa="rare-pool" @update:model-value="state.pool = $event as RarePoolId" />
      <SavedMenu qa="rare" :names="savedHere.map(x => x.name)" :current="current" :can-save="ticked.length > 0" :suggest-name="savedName"
        @load="load" @remove="deleteFilter" @save="saveFilter" />
    </Teleport>
    <span class="sr-only" data-qa="rare-build">{{ buildLabel }}</span>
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
          :aria-pressed="litTags.includes(t.id)" :data-qa="`rare-tag-${t.id}`" :data-goto-spot="t.id === META_TAG ? 'meta-tag' : undefined" @click="toggleTag(t.id)">
          <TagIcon :tag="t.id" :class="$style.ico" />
          <span :class="$style.tname">{{ t.id }}</span>
          <span v-if="fromBuild.includes(t.id)" :class="$style.dot" title="Your build uses it">•</span>
          <span v-if="t.marked" :class="$style.mk" :title="`${t.marked} marked`" data-qa="rare-tag-marked">{{ t.marked }}</span>
          <span :class="$style.n">{{ t.count }}</span>
        </button>
        <button v-if="litTags.length" type="button" :class="$style.clear" data-qa="rare-tags-clear" @click="state.tags = []">Show all</button>
      </div>

      <!-- Mods -->
      <div :class="$style.list">
        <JewelLoad v-if="!mods.length" qa="rare-list" :failed="failed ? 'Couldn\'t read the jewel mod list.' : null" :rows="10" @retry="loadFile" />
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
              <td :class="$style.icos"><span v-for="t in m.tags" :key="t" :title="t" :class="$style.icoCell"><TagIcon :tag="t" /></span></td>
              <td :class="[$style.fx, $style[m.source]]" v-mod-tip="tipFor(m)">{{ m.text }}<i v-if="m.source !== 'roll'" class="fas" :class="[SOURCE_ICON[m.source], $style.src]" :data-qa="`rare-${m.source}`" aria-hidden="true" /></td>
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

    <!-- The search: the jewel tools' one bar, pinned to the window's bottom -->
    <JewelFoot qa="rare" :rule="rule" :tip="summary" :warn="noFit ? summary : null" :max-div="state.maxDiv" :clearable="ticked.length > 0" :can-search="ticked.length > 0"
      :get-link="searchLink" :suggest-name="saveName" @update:max-div="state.maxDiv = $event" @clear="clearPool" @search="search" @saved="onTradeSaved">
      <WSegmented v-model="state.mode" :options="MODES" data-qa="rare-mode" />
      <WSegmented v-if="state.mode === 'count'" :model-value="String(state.need)" :options="NEEDS" title="How many of the ticked mods a jewel needs" data-qa="rare-need" @update:model-value="state.need = Number($event)" />
      <label v-else :class="$style.minw" title="The lowest weighted total a jewel has">
        <i class="fas fa-weight-hanging" aria-hidden="true" />
        <input :class="$style.bare" type="number" min="0" step="1" :placeholder="String(suggested)" :value="state.minWeight ?? ''"
          aria-label="Minimum weighted total" data-qa="rare-total" @keydown.stop @change="setTotal(($event.target as HTMLInputElement).value)">
      </label>
    </JewelFoot>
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
import { WSegmented, itemArt, toast, vItemTip } from '../../ui'
import JewelFoot from '../JewelFoot.vue'
import JewelLoad from '../JewelLoad.vue'
import SavedMenu from '../SavedMenu.vue'
import WSearchField from '../../ui/WSearchField.vue'
import { vModTip } from '../../ui/tooltip/mod-line-tip'
import type { ModLine } from '../../ui/tooltip/mod-line-tip'
import { priceCheckTradeStatus } from '../../shared/trade-status'
import { dataFileUrl, onSharedDataChange } from '../../app/live-data'
import { activeGame } from '../../game'
import { tradeUrl } from '../../search/search'
import { POOLS, POOL_FILES, rareMods, searchWords, shownMods, tagCounts, textMatches } from './pool'
import type { JewelEmotionFile, JewelModFile, RareGame, RareMod, RarePoolId, RareSource } from './pool'
import { RARE_TAGS, OTHER_TAG, TAG_BY_ID, META_TAG, tagsFromBuild } from './tags'
import TagIcon from '../../ui/TagIcon.vue'
import { bestTotal, mustMatch, noJewelFits, onlyJewel, rareQuery, searchBase } from './query'
import type { RareSearchPick } from './query'
import { rareStat } from './trade'
import { savedFor, savedWithBuild, withSaved, withoutSaved } from './saved'
import { ItemCategory } from '@/parser/meta'
import { explicitPool, loadExplicitPools } from '../../price-insight/explicit-pools'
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
// PoE 2's other mod kinds, coloured as the game's item text colours them.
const SOURCE_ICON: Record<RareSource, string> = { roll: '', desecrated: 'fa-skull', instilled: 'fa-flask' }
const SOURCE_WORD: Record<RareSource, string> = { roll: '', desecrated: 'Desecrated ', instilled: 'Instilled ' }
const poolOptions = computed(() => (['jewels', 'alt'] as const).map(id => ({ value: id, label: POOLS[game.value][id].label })))

// ---- the mod list ----
const files = reactive<Partial<Record<RareGame, JewelModFile>>>({})
// PoE 2's Liquid Emotions: the crafted mods they instil are rows too. Not
// read (offline, old data): the tab still lists the rest.
const emotions = shallowRef<JewelEmotionFile | null>(null)
// PoE 2: the trade stats a jewel can have, to tell a jewel's "increased
// Armour" from an armour piece's.
const jewelIds = shallowRef<Set<number> | null>(null)
const failed = shallowRef(false)
let loading: Promise<void> | null = null
function loadFile () {
  const g = game.value
  if (files[g] || loading) return
  failed.value = false
  const read = <T>(file: string) => fetch(dataFileUrl(file)).then(r => { if (!r.ok) throw new Error(`HTTP ${r.status}`); return r.json() as Promise<T> })
  const mine: Promise<void> = loading = Promise.all([read<JewelModFile>(POOL_FILES[g]), g === 'poe2' && !emotions.value ? read<JewelEmotionFile>('poe2/emotions.json').catch(() => null) : null,
    g === 'poe2' && !jewelIds.value ? loadExplicitPools().then(p => explicitPool(p, ItemCategory.Jewel) ?? null).catch(() => null) : null])
    .then(([f, e, ids]) => { if (loading !== mine) return; if (e) emotions.value = e; if (ids) jewelIds.value = ids; files[g] = f })
    .catch(() => { if (loading === mine) failed.value = true })
    // A game switch while reading reads the other game's list; a failure waits for Try again.
    .finally(() => { if (loading !== mine) return; loading = null; if (props.shown && g !== game.value && !files[game.value]) loadFile() })
}
watch([() => props.shown, game], ([open]) => { if (open) loadFile() }, { immediate: true })
// A read still running brings the old file: dropped.
onBeforeUnmount(onSharedDataChange(() => { loading = null; delete files.poe1; delete files.poe2; emotions.value = null; jewelIds.value = null; if (props.shown) loadFile() }))

const mods = computed<RareMod[]>(() => { const f = files[game.value]; return f ? rareMods(f, pool.value, game.value === 'poe2' ? emotions.value : null) : [] })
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
  // Ticked mods lead each side, then the Meta lines, then the rest.
  const hit = new Set(words.value.length ? searchHits.value : [])
  const rank = (m: RareMod) => (words.value.length && !hit.has(m) ? 10 : 0) + (pinRank.value.get(pk(m)) ?? (m.tags.includes(META_TAG) ? 1.5 : 2))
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

// ---- saved filters, kept with the build (those saved with none show for all) ----
const savedKey = computed(() => `${game.value}|${props.buildKey}`)
const savedHere = computed(() => savedFor(rare.saved, game.value, props.buildKey))
const current = shallowRef('')
watch(savedKey, () => { current.value = '' })
function copy (s: RareState): RareState { return JSON.parse(JSON.stringify(s)) as RareState }
function saveFilter (raw: string) {
  const name = raw.trim()
  if (!name || !ticked.value.length) return
  rare.saved = withSaved(rare.saved, game.value, props.buildKey, name, copy(state.value))
  current.value = name
  toast(`Saved "${name}"${savedWithBuild(rare.saved, game.value, props.buildKey, name) ? ' with this build' : ''}`, { anchor: props.anchor() })
}
// Saved to Trade searches: kept in the tab's Saved list too, under that name.
function onTradeSaved (name: string) { saveFilter(name) }
// What the Saved menu's name box starts with.
function savedName (): string { return saveName().replace(/^Rare jewel: /, '') }
function load (name: string) {
  setTimeout(refreshPins)
  current.value = name
  const s = savedHere.value.find(x => x.name === name)
  if (!s) return
  rare[game.value] = copy(s.state)
}
function deleteFilter (name: string) {
  rare.saved = withoutSaved(rare.saved, game.value, props.buildKey, name)
  if (current.value === name) current.value = ''
}

// ---- tooltip ----
function tipFor (m: RareMod): ModLine {
  const on = pool.value.cols.filter(c => m.kinds.includes(c.kind)).map(c => c.base)
  return {
    head: `${SOURCE_WORD[m.source]}${m.gen === 'prefix' ? 'Prefix' : 'Suffix'} · ${m.tags.join(', ')}`,
    text: m.text,
    notes: m.source === 'instilled'
      ? [`Instilled by ${m.emotions?.join(', ')} on ${on.join(', ')}`, 'Searched as a crafted mod']
      : [`${m.source === 'desecrated' ? 'Revealed' : 'Rolls'} on ${on.join(', ')}${game.value === 'poe2' && state.value.pool === 'jewels' ? ', and Diamond (it rolls all three)' : ''}`, ...(m.source === 'desecrated' ? ['Searched as a desecrated mod'] : [])]
  }
}

// ---- search ----
const noFit = computed(() => noJewelFits(mustMatch(ticked.value.map(m => ({ ...m, must: pickOf(m)?.must })), state.value.mode, state.value.need), pool.value))
const only = computed(() => onlyJewel(ticked.value, pool.value))
const suggested = computed(() => bestTotal(ticked.value.map(m => ({ ...m, weight: weightOf(m), must: pickOf(m)?.must })), pool.value) / 2 | 0)
function setTotal (raw: string) { const v = Number(raw); state.value.minWeight = raw.trim() === '' || !(v >= 0) ? null : v }
// The rule as one chip: must-haves, then "1 of 3" (Count) or "12+ weight".
const rule = computed(() => {
  const n = ticked.value.length
  if (!n) return null
  const must = mustCount.value
  if (state.value.mode === 'count') return { must, text: n === must ? 'all' : `${Math.min(state.value.need, n - must)} of ${n - must}` }
  return { must, text: `${state.value.minWeight ?? suggested.value}+ weight` }
})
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
    const stat = rareStat(m.text, m.source, game.value === 'poe2' ? jewelIds.value : null)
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
.end { margin-left: auto; }
.dim { color: var(--w-dim); }
.warn { color: var(--w-bad-fg, var(--w-down)); }
.n { color: var(--w-dim); margin-left: auto; }
.num {
  background: var(--w-well); border: 1px solid var(--w-well-line, var(--w-line)); color: var(--w-fg);
  font: inherit; padding: 1px 4px; border-radius: 2px; min-width: 0;
}
.num { width: 3.6em; font-variant-numeric: tabular-nums; text-align: right; }
.split { display: grid; grid-template-columns: 8.5rem minmax(0, 1fr); gap: 8px; align-items: start; }
.marked { color: var(--w-dim); padding: 2px 6px 4px; border-bottom: 1px solid var(--w-line-soft); margin-bottom: 2px; white-space: nowrap; }
.markedOn { color: var(--w-gold-hi); }
.mk { margin-left: auto; min-width: 1.4em; text-align: center; border-radius: 2px; background: var(--w-gold-hi); color: var(--w-panel-solid-base, #0a0806); font-variant-numeric: tabular-nums; }
.mk + .n { margin-left: 6px; }
.rail { display: grid; gap: 1px; border-right: 1px solid var(--w-line); padding-right: 6px; position: sticky; top: calc(var(--rare-head, 0px) + 8px); align-self: start; }
.pinTop { position: sticky; z-index: 2; display: grid; grid-template-columns: minmax(0, 1fr); gap: 6px; background: var(--w-panel-solid-base, #13110f); }
.pinTop { top: 0; padding-bottom: 6px; border-bottom: 1px solid var(--w-line); }
.tag {
  display: flex; align-items: center; gap: 6px; padding: 2px 6px; border: 0; background: none; cursor: pointer;
  color: var(--w-dim); font: inherit; font-family: var(--w-label); text-align: left; border-radius: 2px;
}
.tag:hover, .tag:focus-visible { color: var(--w-fg); outline: none; background: var(--w-well); }
.tag .ico { opacity: 0.45; font-size: 0.9em; }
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
.icoCell { display: inline-flex; font-size: 0.85em; margin-right: 4px; }
.fx { color: var(--w-r-magic, #8888ff); white-space: pre-line; }
.row:not(.on) .fx { opacity: 0.78; }
.fx.desecrated { color: var(--w-mod-desecrated); }
.fx.instilled { color: var(--w-mod-crafted); }
.src { font-size: var(--w-fs-xs); margin-left: 0.4em; opacity: 0.8; }
.gemCell { text-align: center; width: 1.6rem; }
.gem { display: inline-block; width: 7px; height: 7px; transform: rotate(45deg); }
.minw { display: inline-flex; align-items: center; gap: 4px; padding: 0 4px; height: var(--w-ctl-h); background: var(--w-well); border: 1px solid var(--w-well-line); color: var(--w-dim); }
.bare { width: 3.6em; background: transparent; border: 0; color: var(--w-fg); outline: none; font: inherit; font-variant-numeric: tabular-nums; padding: 0; }
</style>
