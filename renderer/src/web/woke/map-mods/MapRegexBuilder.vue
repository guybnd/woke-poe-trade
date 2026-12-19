<template>
  <WPanel :title="config.wmTitle || 'Map mods'" :icon="panelIcon" width="60rem" max-height="85vh" :scroll="false" fill>
    <template #actions>
      <span class="w-dim text-xs">Build</span>
      <WSelect :model-value="String(config.activeProfile)" :options="profileOptions"
        @update:model-value="config.activeProfile = Number($event)" title="Build profile" />
    </template>
    <template #tabs>
      <WTabs v-model="tab" :options="tabList" />
    </template>
    <!-- Scan: map scan's controls and every map it read (first window only). -->
    <div v-if="scanTab" :class="$style.scanTab" class="w-scroll">
      <MapScanBox :config="config" full />
    </div>
    <!-- Planner: pick a bonus, tick the T17 mods that give it, say how many a map needs. -->
    <MapPlanner v-else-if="plannerTab" :profile="profile" :ratings="mapRatings" />
    <div v-else :class="$style.split">
      <!-- Left: find and rate mods. -->
      <div :class="$style.left">
        <div :class="$style.tools">
          <div class="flex items-center gap-2 w-full">
            <WField v-model="search" type="search" icon="fas fa-search" :placeholder="searchHint" class="flex-1" />
            <WSegmented v-model="filter" :options="filterOptions" title="Which mods to list" />
          </div>
          <div v-if="mode === 'maps'" class="flex items-start gap-2 w-full">
            <div class="flex items-center gap-1 flex-wrap flex-1 min-w-0">
              <button type="button" :class="$style.fold" :aria-expanded="presetsOpen" title="Groups of mods rated together"
                @click="presetsOpen = !presetsOpen">
                Presets <i class="fas" :class="presetsOpen ? 'fa-chevron-up' : 'fa-chevron-down'" />
              </button>
              <button v-for="p in shownPresets" :key="p.preset.id" type="button"
                :class="[$style.preset, $style[p.rating]]" @click="cyclePreset(p.preset, p.rating)"
                title="Click: Care → Bad → off">{{ p.preset.label }}</button>
              <button v-if="!presetsOpen && presets.length > shownPresets.length" type="button" :class="$style.preset"
                @click="presetsOpen = true">+{{ presets.length - shownPresets.length }}</button>
            </div>
            <WToggle :model-value="!profile.hideT17" @update:model-value="profile.hideT17 = !$event">T17 mods</WToggle>
          </div>
          <div v-if="mode === 'maps'" class="flex items-center gap-2 w-full text-xs" data-testid="map-mods-sort">
            <span class="w-dim">Sort</span>
            <WSelect :model-value="sortBy" :options="SORT_OPTIONS" title="Order the list by what each mod adds to a map"
              @update:model-value="sortBy = $event as SortKey" />
            <template v-if="bonusFailed && !mapBonusData">
              <span :class="$style.failPill" data-testid="map-bonus-failed" title="The file with what each mod adds to a map didn't load"><i class="fas fa-exclamation-triangle" /> No reward numbers</span>
              <WButton size="sm" icon="fas fa-redo" @click="retryBonuses">Try again</WButton>
            </template>
            <span class="flex-1" />
            <WButton v-if="wantable.length" size="sm" icon="fas fa-check" :title="WANT_ALL_TIP" @click="wantAll">
              Want all {{ wantable.length }} with {{ BONUS_LABEL[sortBy as BonusKey].toLowerCase() }}
            </WButton>
          </div>
          <div v-else class="w-dim text-xs w-full">{{ MODE_HINT[mode] }}</div>
          <div v-if="t17Kept" class="w-warn text-xs w-full">T17 picks are kept but left out of the search. Checking a T17 map still flags them.</div>
        </div>
        <div :class="$style.list" class="w-scroll">
          <!-- What each mod adds, in columns under the game's art (Guy's pick A,
               map mods polish 2026-12-19): the numbers line up row to row. -->
          <div v-if="showColumns" :class="[$style.row, $style.colHead]" data-testid="map-mods-columns">
            <span class="w-rate" :class="$style.ghost" />
            <span class="flex-1 min-w-0 w-faint">Mod</span>
            <span :class="$style.nums">
              <span v-for="c in NUM_COLS" :key="c" :class="$style.num"><WIcon v-bind="bonusIcon(c, BONUS_LABEL[c])" size="sm" /></span>
              <span :class="[$style.num, $style.moreCol]" class="w-faint" title="More currency, maps, threads, div cards or scarabs from a T17 mod">More</span>
            </span>
            <span :class="$style.tokCol" class="w-faint" title="What the stash search types for the mod">Search</span>
          </div>
          <template v-for="row in visible" :key="row.kind === 'head' ? `head:${row.rating}` : row.matcher">
            <div v-if="row.kind === 'head'" :class="[$style.groupHead, $style[row.rating]]">{{ RATE_HEAD[row.rating] }} · {{ row.count }}</div>
            <div v-else :class="$style.row">
              <WRateChip :rating="ratings[row.matcher] ?? 'ok'" :save-to="profile.name" @rate="setRating(row.matcher, $event)" />
              <span v-mod-tip="{ head: modHead(row.matcher), text: row.matcher, notes: [bonusRows[row.matcher]?.tip] }" class="flex-1 min-w-0" :class="[$style.modText, { 'w-dim': !ratings[row.matcher] }]">
                {{ row.matcher }}<span v-if="mode === 'maps' && t17.has(row.matcher)" :class="$style.t17">T17</span>
              </span>
              <!-- Few nodes a row: the list holds up to 200 rows (DOM node budget). -->
              <span v-if="showColumns && bonusRows[row.matcher]" :class="$style.nums">
                <span class="w-num" :class="$style.num" data-bonus="d" :style="{ opacity: shade('d', bonusRows[row.matcher].b.d) }" :title="bonusRows[row.matcher].tip">{{ bonusRows[row.matcher].b.d }}</span>
                <span class="w-num" :class="$style.num" data-bonus="r" :style="{ opacity: shade('r', bonusRows[row.matcher].b.r) }" :title="bonusRows[row.matcher].tip">{{ bonusRows[row.matcher].b.r }}</span>
                <span class="w-num" :class="$style.num" data-bonus="p" :style="{ opacity: shade('p', bonusRows[row.matcher].b.p) }" :title="bonusRows[row.matcher].tip">{{ bonusRows[row.matcher].b.p }}</span>
                <span class="w-num" :class="[$style.num, $style.moreCol, { 'w-faint': !moreShown(bonusRows[row.matcher].b) }]" :title="moreTitle(bonusRows[row.matcher].b)" data-bonus="more"><WIcon
                  v-if="moreShown(bonusRows[row.matcher].b)" v-bind="bonusIcon(moreShown(bonusRows[row.matcher].b)!.kind, MORE_LABEL[moreShown(bonusRows[row.matcher].b)!.kind])" size="sm" />{{ moreShown(bonusRows[row.matcher].b) ? `+${moreShown(bonusRows[row.matcher].b)!.pct}` : '·' }}</span>
              </span>
              <span v-else-if="showColumns" :class="$style.nums" title="This mod adds none of these" />
              <span :class="[$style.tokCol, regex.tokens[row.matcher] ? $style.cost : regex.dropped.includes(row.matcher) ? 'w-warn text-xs' : '']"
                :title="regex.tokens[row.matcher] ? `Searched as &quot;${regex.tokens[row.matcher]}&quot;, ${tokenCost(regex.tokens[row.matcher])} characters` : regex.dropped.includes(row.matcher) ? 'Left out to fit the search' : undefined">{{ regex.tokens[row.matcher] || (regex.dropped.includes(row.matcher) ? 'trimmed' : '') }}</span>
            </div>
          </template>
          <WNoMatch v-if="!visible.length && search.trim()" :query="search" @clear="search = ''" />
          <WEmpty v-else-if="!visible.length" icon="fas fa-search">No mods here.</WEmpty>
          <div v-if="hiddenCount" class="w-dim text-xs p-2 text-center">{{ hiddenCount }} more. Search to narrow the list.</div>
        </div>
      </div>

      <!-- Right: the search you take into the game, then what you want from a map. -->
      <div :class="$style.right" class="w-scroll">
        <MapSearchCard data-testid="map-stash-search" :text="regex.text" :length="regex.length" :too-long="regex.tooLong"
          :dropped="regex.dropped" :missing="regex.missing" :tokens="regex.tokens"
          :highlight="tabOptions.highlight" :highlight-options="HIGHLIGHT_OPTIONS" highlight-title="Which maps the search lights up in the stash"
          :auto-trim="tabOptions.autoTrim" trim-title="When the search is too long, leave out wanted mods first, then avoided mods that aren't in a preset, longest first"
          :empty-text="emptyText" :library="LIBRARY_NAME[mode]" :default-name="`${LIBRARY_NAME[mode]}: ${profile.name || 'Unnamed'}`"
          :paste-key="mode === 'maps' ? config.regexHotkey : null"
          @highlight="setSearchOption(profile, mode, { highlight: $event })"
          @trim="setSearchOption(profile, mode, { autoTrim: $event })"
          @jump="jumpTo" @show-dropped="filter = 'trimmed'" />

        <!-- Rewards (Guy's pick A, map mods polish 2026-12-19): each stat with its
             art, the every / any one switch beside the heading, the how-to in the (i). -->
        <section v-if="mode === 'maps'" ref="rewardsEl" :class="[$style.pane, { [$style.flash]: flash }]" data-testid="map-rewards-table">
          <div class="flex items-center gap-2">
            <span class="w-group-label" style="padding: 0;">Rewards</span>
            <WInfo :text="REWARDS_HELP" />
            <span class="flex-1" />
            <span class="w-dim text-xs" :title="`${minsSet} ${minsSet === 1 ? 'minimum' : 'minimums'} set`">Must meet</span>
            <WSegmented :model-value="profile.minsAny ? 'any' : 'all'" :options="MINS_MODE_OPTIONS"
              title="A map must meet every minimum you set, or any one of them"
              @update:model-value="profile.minsAny = $event === 'any'" />
          </div>
          <table :class="$style.rw">
            <thead>
              <tr>
                <th><span class="sr-only">Stat</span></th>
                <th title="Leave blank for no minimum">Map must have</th>
                <th>Juice score</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="key in MIN_KEYS" :key="key">
                <td :class="{ 'w-dim': isQuiet(key) }">
                  <span :class="$style.stat">
                    <WIcon v-if="minIcon(key, MIN_LABELS[key])" v-bind="minIcon(key, MIN_LABELS[key])!" size="sm" />
                    <span v-else :class="$style.statLetter" aria-hidden="true">Q</span>{{ MIN_LABELS[key] }}
                  </span>
                </td>
                <td>
                  <WField type="number" :model-value="profile.mins[key] ?? ''" placeholder="–" suffix="%"
                    :label="`Minimum ${MIN_LABELS[key].toLowerCase()}`" :class="$style.min"
                    @update:model-value="setMin(key, $event)" />
                </td>
                <td>
                  <span v-if="key === 'quality'" class="w-faint">–</span>
                  <span v-else :class="$style.pips" role="group" :aria-label="`${MIN_LABELS[key]} juice weight`"
                    :title="`Counts ${weightOf(key).toFixed(1)}× toward the juice score. Click the last lit square to lower it`">
                    <button v-for="n in PIPS" :key="n" type="button" :aria-label="`${n * PIP_STEP}×`"
                      :aria-pressed="pipsOf(key) >= n"
                      :class="[$style.pip, { [$style.on]: pipsOf(key) >= n }]"
                      @click="setPips(key, n)" />
                    <span class="w-faint" :class="$style.weight">{{ weightWord(key) }}</span>
                  </span>
                </td>
              </tr>
            </tbody>
          </table>
        </section>
      </div>
    </div>
  </WPanel>
</template>

<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, shallowRef, watch } from 'vue'
import { useGoto } from '../tab-bar/goto'
import { GOTO_TARGETS } from '../tab-bar/goto-targets'
import { useFold } from '../ui/fold'
import { vModTip } from '../ui/tooltip/mod-line-tip'
import WRateChip from '../ui/WRateChip.vue'
import WNoMatch from '../ui/WNoMatch.vue'
import { pushHostConfig } from '@/web/Config'
import { WPanel, WButton, WField, WIcon, WInfo, WSegmented, WSelect, WTabs, WToggle, WEmpty } from '../ui'
import { PRESETS, RATE_HEAD, applyPreset, modListRows, modRatings, nextPresetRating, presetRating, searchOptions, setModRatings, setSearchOption, withRating } from './rules'
import type { JuiceWeights, MapModPreset, ModMode, ModRating } from './rules'
import { MIN_LABELS, tokenCost } from './regex'
import type { MinStat } from './regex'
import { modsForMode, tier17Mods } from './data'
import { BONUS_LABEL, MORE_LABEL, bonusTip, loadMapBonuses, mapBonusData, mapBonusFailed, modsOfLine, rowBonus, sortValue, wantsFor } from './bonuses'
import type { BonusKey, MoreKind, RowBonus } from './bonuses'
import { profileRegex } from './search'
import { activeProfile, rewardsAsk } from './widget'
import type { MapModsWidget } from './widget'
import { moduleIcon } from '../ui/game-icons'
import MapScanBox from './MapScanBox.vue'
import MapPlanner from './MapPlanner.vue'
import MapSearchCard from './MapSearchCard.vue'
import { bonusIcon, minIcon } from './stat-icons'
import { entries as scanEntries, isScanOwner } from './scan-session'
// The header shows the module's own art, the same as the dock and tab bar.
const panelIcon = moduleIcon('map-mods').art ?? 'map'

const props = defineProps<{ config: MapModsWidget }>()

const HIGHLIGHT_OPTIONS = [
  { value: 'good', label: 'Maps to run' },
  { value: 'bad', label: 'Maps to skip' }
]
const MINS_MODE_OPTIONS = [
  { value: 'all', label: 'Every' },
  { value: 'any', label: 'Any one' }
]
const MIN_KEYS: MinStat[] = ['quantity', 'rarity', 'packSize', 'currency', 'scarabs', 'maps', 'divCards', 'quality']
// The hint line that sat above the table lives here now (Guy's pick A, map
// mods polish 2026-12-19), with the juice score's own help.
const REWARDS_HELP = 'What you want from a map.\n' +
  '- **Map must have**: the lowest roll you accept, like 40 under More currency. Blank: no minimum.\n' +
  '- **Must meet every / any one**: all the minimums you set, or just one of them.\n' +
  '- The [[Alt + M]] card ticks each minimum; the stash search lights only maps that meet them.\n' +
  '- **Juice score**: the [[Alt + M]] card scores maps 0 to 100; the squares set how much each stat counts. None lit: ignored.\n' +
  '- Click a square to set it, the last lit one to lower it. The score never changes the search.'
// Juice weight squares: each is half a point, four make the 2× maximum.
const PIP_STEP = 0.5
const PIPS = [1, 2, 3, 4]
const MAX_ROWS = 200
const MODE_HINT: Record<string, string> = {
  heist: 'These ratings also set the verdict when you check a contract or blueprint.',
  charts: 'These ratings also set the verdict when you check a chart.'
}
const MODE_NOUN: Record<ModMode, string> = { maps: 'map', heist: 'heist', charts: 'chart' }
const LIBRARY_NAME: Record<ModMode, string> = { maps: 'Maps', heist: 'Heist', charts: 'Charts' }

const profile = computed(() => activeProfile(props.config))
const profileOptions = computed(() => props.config.profiles.map(p => ({ value: String(p.id), label: p.name || 'Unnamed' })))
const minsSet = computed(() => MIN_KEYS.filter(k => (profile.value.mins[k] ?? 0) > 0).length)
const presets = computed(() => PRESETS
  .filter(preset => !(profile.value.hideT17 && preset.id === 't17-killers'))
  .map(preset => ({ preset, rating: presetRating(profile.value, preset) })))

// Folded, the presets row shows only the ones in use.
const presetsOpen = useFold('map-regex.quick')
const shownPresets = computed(() => presetsOpen.value ? presets.value : presets.value.filter(p => p.rating !== 'ok'))

const search = shallowRef('')
const filter = shallowRef('all')
const mode = shallowRef<ModMode>('maps')
// The head of a mod row's tooltip.
function modHead (matcher: string): string {
  if (mode.value === 'heist') return 'Contract mod'
  if (mode.value === 'charts') return 'Chart mod'
  return t17.value.has(matcher) ? 'T17 map mod' : 'Map mod'
}
// Map scan lives in the first Map mods window only.
const scanOwner = computed(() => isScanOwner(props.config))
// The Scan tab sits beside Maps, Heist and Charts; mode keeps the last of those.
const scanTab = shallowRef(false)
watch(scanOwner, (own) => { if (!own) scanTab.value = false })
// The Planner works on T17 maps, with the Maps ratings.
const plannerTab = shallowRef(false)
const mapRatings = computed(() => modRatings(profile.value, 'maps'))
const tab = computed<string>({
  get: () => scanTab.value ? 'scan' : plannerTab.value ? 'planner' : mode.value,
  set: (v) => {
    scanTab.value = v === 'scan'
    plannerTab.value = v === 'planner'
    if (v !== 'scan' && v !== 'planner') mode.value = v as ModMode
  }
})

// What's new's Show me opens a tab by name (Scan only in the scanning window).
useGoto(props.config, 'woke-map-mods', {
  maps: () => { tab.value = 'maps' },
  heist: () => { tab.value = 'heist' },
  charts: () => { tab.value = 'charts' },
  planner: () => { tab.value = 'planner' },
  scan: () => { if (scanOwner.value) tab.value = 'scan' },
  // PoE 2's tabs (poe2/Poe2MapMods.vue): nothing here.
  juice: () => {},
  trials: () => {},
  expedition: () => {},
  // PoE 2's presets row: PoE 1's own opens.
  spots: { 'poe2-presets': () => { presetsOpen.value = true } }
})

// Mods the player hurts themselves with vs. mods that add monsters/rewards.
function isDanger (m: string) {
  return /^(Monsters|Players|Rare Monsters|Unique Boss|Monster |Buffs on Players|Auras)/.test(m) &&
    !/(more Quantity|Pack size|Rarity of Items)/i.test(m)
}

const t17 = computed(() => tier17Mods())
const ratings = computed(() => modRatings(profile.value, mode.value))
const tabOptions = computed(() => searchOptions(profile.value, mode.value))
const modeMods = computed(() => modsForMode(mode.value, profile.value))
const searchHint = computed(() => `Filter ${modeMods.value.length} ${MODE_NOUN[mode.value]} mods`)

// Tab labels shared with What's new's Show me (tab-bar/goto.ts).
const TAB = GOTO_TARGETS['woke-map-mods']
const modeOptions = computed(() => (['maps', 'heist', 'charts'] as const).map(value => ({
  value,
  label: TAB[value],
  count: modsForMode(value, profile.value).filter(m => modRatings(profile.value, value)[m]).length
})))

const tabList = computed(() => [
  ...modeOptions.value,
  { value: 'planner', label: TAB.planner, title: 'Pick a bonus and how many T17 mods give it, get a stash and trade search' },
  ...(scanOwner.value
    ? [{ value: 'scan', label: TAB.scan, count: scanEntries.value.length || undefined, title: 'Map scan: read hovered maps on screen and see each verdict' }]
    : [])
])

const filterOptions = computed(() => [
  { value: 'all', label: 'All' },
  { value: 'picked', label: `Rated ${modeMods.value.filter(m => ratings.value[m]).length}` },
  ...(mode.value === 'maps' ? [{ value: 'danger', label: 'Danger' }, { value: 'reward', label: 'Rewards' }] : []),
  // The mods Trim to fit left out, while there are some (the search card's chip opens it).
  ...(regex.value.dropped.length || filter.value === 'trimmed' ? [{ value: 'trimmed', label: `Trimmed ${regex.value.dropped.length}` }] : [])
])

const t17Kept = computed(() => mode.value === 'maps' && !!profile.value.hideT17 &&
  Object.keys(profile.value.ratings).some(m => t17.value.has(m)))

const filtered = computed(() => {
  const q = search.value.trim().toLowerCase()
  return modeMods.value.filter(m => {
    if (q && !m.toLowerCase().includes(q)) return false
    if (filter.value === 'picked') return ratings.value[m] != null
    if (filter.value === 'danger') return isDanger(m)
    if (filter.value === 'reward') return !isDanger(m)
    if (filter.value === 'trimmed') return regex.value.dropped.includes(m)
    return true
  })
})

// Rated mods go on top. The order refreshes when the view or search changes or
// a preset is used, not on a single rating, so a row doesn't jump away from
// the cursor while it's being rated.
const orderBy = shallowRef(ratings.value)
watch(mode, () => {
  filter.value = 'all'
  search.value = ''
})
watch([mode, filter, search, () => profile.value.hideT17, () => props.config.activeProfile, () => props.config.wmWants], () => {
  orderBy.value = ratings.value
})
// What each mod adds to a map (Atlas Drops / rarity / pack size, more-X), from
// poedb's tables. Sorting by one keeps rated mods grouped on top.
type SortKey = 'rated' | BonusKey
const SORT_KEYS: BonusKey[] = ['d', 'r', 'p', 'currency', 'maps', 'threads']
const MORE_KEYS: BonusKey[] = ['currency', 'maps', 'threads', 'divCards', 'scarabs']
const SORT_OPTIONS = [{ value: 'rated', label: 'Rated first' }, ...SORT_KEYS.map(k => ({ value: k, label: BONUS_LABEL[k] }))]
const WANT_ALL_TIP = 'Rates every unrated mod with this bonus as want; your own ratings stay. ' +
  'The stash search can\'t tell a T17 mod from a regular one on the same line.'
const sortBy = shallowRef<SortKey>('rated')
loadMapBonuses().catch(() => {})
const withT17 = computed(() => !profile.value.hideT17)
const sorted = computed(() => {
  const key = sortBy.value
  const data = mapBonusData.value
  if (mode.value !== 'maps' || key === 'rated' || !data) return filtered.value
  const value = new Map(filtered.value.map(m => [m, sortValue(modsOfLine(data, m, withT17.value), key)]))
  return [...filtered.value].sort((a, b) => value.get(b)! - value.get(a)!)
})
const wantable = computed(() => {
  const key = sortBy.value
  const data = mapBonusData.value
  if (mode.value !== 'maps' || key === 'rated' || !MORE_KEYS.includes(key) || !data) return []
  return filtered.value.filter(m => !ratings.value[m] && wantsFor(modsOfLine(data, m, withT17.value), key as MoreKind))
})
function wantAll () {
  setModRatings(profile.value, mode.value, withRating(ratings.value, wantable.value, 'good'))
  orderBy.value = ratings.value
}
watch(sortBy, () => { orderBy.value = ratings.value })
const rows = computed(() => modListRows(sorted.value, orderBy.value))
const visible = computed(() => rows.value.slice(0, MAX_ROWS))
const hiddenCount = computed(() => rows.value.slice(MAX_ROWS).filter(row => row.kind === 'mod').length)
const bonusRows = computed(() => {
  const out: Record<string, { b: RowBonus, tip: string }> = {}
  const data = mapBonusData.value
  if (mode.value !== 'maps' || !data) return out
  for (const row of visible.value) {
    if (row.kind !== 'mod') continue
    const mods = modsOfLine(data, row.matcher, withT17.value)
    const b = rowBonus(mods)
    if (b) out[row.matcher] = { b, tip: `${row.matcher}\n\n${bonusTip(mods, data.built)}` }
  }
  return out
})

const mapRegex = computed(() => profileRegex(profile.value))
const regex = computed(() => mode.value === 'maps' ? mapRegex.value : profileRegex(profile.value, mode.value))
const emptyText = computed(() => mode.value === 'maps' ? 'Rate mods or set a minimum' : 'Rate mods to build a search')

// The reward columns (maps only, once the numbers are in).
const NUM_COLS = ['d', 'r', 'p'] as const
const showColumns = computed(() => mode.value === 'maps' && !!mapBonusData.value)
// Brighter the bigger it is, against the biggest shown in that column.
const colMax = computed(() => {
  const max = { d: 1, r: 1, p: 1 }
  for (const { b } of Object.values(bonusRows.value)) for (const c of NUM_COLS) max[c] = Math.max(max[c], b[c])
  return max
})
function shade (c: typeof NUM_COLS[number], v: number): number {
  return Math.round((0.45 + 0.55 * v / colMax.value[c]) * 100) / 100
}
// The More cell shows one bonus: the one the list is sorted by, else the first.
function moreShown (b: RowBonus): RowBonus['more'][number] | undefined {
  return b.more.find(x => x.kind === sortBy.value) ?? b.more[0]
}
function moreTitle (b: RowBonus): string {
  const first = moreShown(b)
  const list = first ? [first, ...b.more.filter(x => x !== first)] : []
  return list.length ? list.map(x => `${x.t17 ? 'T17 mod: ' : ''}+${x.pct}% more ${MORE_LABEL[x.kind]}`).join('\n') : 'No more-X bonus'
}
const bonusFailed = mapBonusFailed
function retryBonuses () {
  mapBonusFailed.value = false
  loadMapBonuses().catch(() => {})
}
// A "Biggest" chip on the search card: list just that mod, so it can be unrated.
function jumpTo (matcher: string) {
  filter.value = 'all'
  search.value = matcher
}
// Nothing left trimmed: leave the Trimmed list rather than strand it empty.
watch(() => regex.value.dropped.length, n => { if (!n && filter.value === 'trimmed') filter.value = 'all' })

// Keep the stored text in sync so the paste hotkey uses the latest map regex.
let pushTimer: ReturnType<typeof setTimeout> | undefined
watch(() => mapRegex.value.text, (text) => {
  if (props.config.regexText === text) return
  props.config.regexText = text
  if (!props.config.regexHotkey) return
  clearTimeout(pushTimer)
  pushTimer = setTimeout(() => { pushHostConfig() }, 600)
}, { immediate: true })

function setRating (matcher: string, rating: ModRating) {
  setModRatings(profile.value, mode.value, withRating(ratings.value, [matcher], rating))
}

function cyclePreset (preset: MapModPreset, current: ModRating) {
  applyPreset(profile.value, preset, nextPresetRating(current))
  orderBy.value = ratings.value
}

function setMin (key: MinStat, value: string | number) {
  const n = Number(value)
  profile.value.mins = { ...profile.value.mins, [key]: n > 0 ? Math.min(999, Math.floor(n)) : undefined }
}

// Quality has no juice weight.
type WeightKey = keyof JuiceWeights
function weightOf (key: MinStat): number {
  return key === 'quality' ? 0 : props.config.weights[key as WeightKey] ?? 0
}
// Any weight above 0 lights at least one square, so "none lit" always means ignored.
function pipsOf (key: MinStat): number {
  const w = weightOf(key)
  return w > 0 ? Math.max(1, Math.min(PIPS.length, Math.round(w / PIP_STEP))) : 0
}
// Clicking the last lit square lowers it by one; any other square sets the weight there.
function setPips (key: MinStat, n: number) {
  if (key === 'quality') return
  const next = pipsOf(key) === n ? n - 1 : n
  props.config.weights = { ...props.config.weights, [key]: next * PIP_STEP }
}
// The squares in words; the exact number is in the tooltip.
const WEIGHT_WORDS = ['off', 'low', 'normal', 'high', 'max']
function weightWord (key: MinStat): string {
  return WEIGHT_WORDS[pipsOf(key)]
}
function isQuiet (key: MinStat): boolean {
  return !weightOf(key) && !(profile.value.mins[key] ?? 0)
}

// "Edit rewards" on the map check card: show the Rewards table.
const rewardsEl = shallowRef<HTMLElement | null>(null)
const flash = shallowRef(false)
let flashTimer: ReturnType<typeof setTimeout> | undefined
watch(rewardsAsk, async () => {
  scanTab.value = false
  plannerTab.value = false
  mode.value = 'maps'
  await nextTick()
  rewardsEl.value?.scrollIntoView({ block: 'nearest' })
  flash.value = true
  clearTimeout(flashTimer)
  flashTimer = setTimeout(() => { flash.value = false }, 1200)
})
onBeforeUnmount(() => {
  clearTimeout(flashTimer)
  clearTimeout(pushTimer)
})

</script>

<style module>
.scanTab { flex: 1; min-height: 0; }
.split {
  display: grid;
  grid-template-columns: minmax(0, 1fr) 21rem;
  flex: 1;
  min-height: 0;
}
.left {
  display: flex;
  flex-direction: column;
  min-height: 0;
  min-width: 0;
  border-right: 1px solid var(--w-line);
}
.tools {
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding: 8px var(--w-pad);
  border-bottom: 1px solid var(--w-line);
}
.list { flex: 1; min-height: 0; }
.right {
  display: flex;
  flex-direction: column;
  min-height: 0;
  min-width: 0;
  background: var(--w-panel-2);
}
.pane {
  display: flex;
  flex-direction: column;
  gap: 7px;
  padding: 10px var(--w-pad);
  transition: background 0.6s;
}
.right > * + * { border-top: 1px solid var(--w-line); }
.flash { background: var(--w-accent-soft); }
.rw { width: 100%; border-collapse: collapse; font-size: var(--w-fs-sm); }
.rw th {
  text-align: left;
  font-weight: 500;
  font-size: var(--w-fs-xs);
  color: var(--w-dim);
  padding: 2px 4px;
  white-space: nowrap;
}
.rw td { padding: 3px 4px; border-top: 1px solid var(--w-line-soft); white-space: nowrap; }
.min { width: 5rem; }
.pips { display: inline-flex; gap: 3px; }
.pip {
  width: 12px;
  height: 12px;
  border-radius: 2px;
  border: 1px solid var(--w-line-strong);
  background: var(--w-panel-3);
}
.weight { margin-left: 4px; font-size: var(--w-fs-xs); min-width: 3.2em; }
.pip:hover { border-color: var(--w-accent); }
.pip.on { background: var(--w-accent); border-color: var(--w-accent); }
.fold {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  font-size: var(--w-fs-xs);
  color: var(--w-dim);
  margin-right: 2px;
}
.fold:hover { color: var(--w-fg); }
.fold i { font-size: 0.8em; }
.preset {
  font-size: var(--w-fs-sm);
  padding: 1px 8px;
  border-radius: var(--w-r-pill);
  border: 1px solid var(--w-line);
  background: var(--w-panel-2);
  color: var(--w-dim);
}
.preset:hover { color: var(--w-fg); }
.preset.warn {
  color: var(--w-warn);
  border-color: color-mix(in srgb, var(--w-warn) 45%, transparent);
  background: color-mix(in srgb, var(--w-warn) 12%, transparent);
}
.preset.deadly {
  color: var(--w-down);
  border-color: color-mix(in srgb, var(--w-down) 50%, transparent);
  background: color-mix(in srgb, var(--w-down) 14%, transparent);
}
.groupHead {
  padding: 6px var(--w-pad) 3px;
  font-size: var(--w-fs-xs);
  font-weight: 600;
  color: var(--w-dim);
}
.groupHead.deadly { color: var(--w-down); }
.groupHead.warn { color: var(--w-warn); }
.groupHead.good { color: var(--w-up); }
.row {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 3px var(--w-pad);
  font-size: var(--w-fs-md);
  border-bottom: 1px solid var(--w-line-soft);
  /* Up to 200 rows, ~30 on screen: the browser skips laying out and
     painting the rest until they scroll into view. */
  content-visibility: auto;
  contain-intrinsic-size: auto 30px;
}
.cost {
  font-size: var(--w-fs-xs);
  color: var(--w-faint);
  white-space: nowrap;
  font-family: var(--w-mono);
}
.t17 {
  margin-left: 6px;
  font-size: var(--w-fs-xs);
  padding: 0 4px;
  border-radius: var(--w-r-sm);
  color: var(--w-warn);
  border: 1px solid color-mix(in srgb, var(--w-warn) 45%, transparent);
}
.colHead {
  position: sticky; top: 0; z-index: 1; font-size: var(--w-fs-xs);
  background: var(--w-head-ground, var(--w-panel-2)); border-bottom: 1px solid var(--w-line);
  content-visibility: visible;
}
.ghost { visibility: hidden; }
.modText { line-height: 1.35; }
/* Fixed columns so the numbers line up row to row (pick A). */
.num { width: 2.6em; flex: none; text-align: right; font-size: var(--w-fs-sm); display: inline-flex; justify-content: flex-end; align-items: center; }
.moreCol { width: 3.8em; gap: 2px; color: var(--w-accent); font-weight: 600; }
.nums { display: flex; flex: none; gap: 8px; width: calc(3 * 2.6em + 3.8em + 24px); }
.tokCol { width: 4.5em; flex: none; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.failPill {
  display: inline-flex; align-items: center; gap: 4px; padding: 0 7px; border-radius: var(--w-r-pill); white-space: nowrap;
  color: var(--w-warn); border: 1px solid color-mix(in srgb, var(--w-warn) 45%, transparent); background: color-mix(in srgb, var(--w-warn) 10%, transparent);
}
.stat { display: inline-flex; align-items: center; gap: 5px; }
.statLetter { width: var(--w-icon-sm); text-align: center; font-size: var(--w-fs-xs); color: var(--w-dim); }
</style>
