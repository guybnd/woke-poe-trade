<template>
  <div :class="$style.split" data-testid="poe2-map-planner">
    <!-- Left: the reward you want and the waystone mods that add it. -->
    <div :class="$style.left">
      <div :class="$style.tools">
        <div class="flex items-center gap-1 flex-wrap w-full">
          <span class="w-dim text-xs mr-1">I want</span>
          <WChip v-for="g in POE2_PLAN_GOALS" :key="g" clickable :active="plan.goal === g" @click="set({ goal: g })">
            <RewardIcons :rewards="{ [g]: null }" />{{ REWARD_WORD[g] }}
          </WChip>
        </div>
        <div class="flex items-center gap-2 w-full">
          <span class="w-dim text-xs flex-1">Waystone mods that add it. The best start ticked, as many as the stash search fits (8 at most); the rest are left out until you tick them. Untick the ones your build can't run: they're avoided. Mods you rated Bad start unticked, and are avoided even when not listed.</span>
          <WButton v-if="handTicked" size="sm" variant="ghost" title="Tick and untick by your Waystones ratings again" @click="set({ on: [], off: [] })">Reset ticks</WButton>
        </div>
      </div>
      <div :class="$style.list" class="w-scroll">
        <MapLoadState v-if="!data" :failed="failed" what="the waystone mods" @retry="retry" />
        <table v-else :class="$style.tbl">
          <thead>
            <tr>
              <th />
              <th :class="$style.modCol">
                Mod <span :class="[$style.ps, $style.P]">P</span> prefix <span :class="[$style.ps, $style.S]">S</span> suffix
              </th>
              <th v-for="c in POE2_PLAN_GOALS" :key="c" :class="{ [$style.goal]: c === plan.goal }" :title="`More ${REWARD_WORD[c]}`"><RewardIcons :rewards="{ [c]: null }" /></th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="r in rows" :key="r.key" :class="{ [$style.off]: !ticked.has(r.key) && !ticks.left.has(r.key), [$style.leftOut]: ticks.left.has(r.key) }" :title="ticks.left.has(r.key) ? 'Left out: not counted and not avoided. Tick it to count it.' : undefined" data-poe2-plan-row @click="toggle(r)">
              <td><input type="checkbox" :checked="ticked.has(r.key)" :aria-label="`Use ${r.key}`" @click.stop="toggle(r)"></td>
              <td v-mod-tip="tipOf(r)" :class="$style.modCol">
                <span :class="[$style.ps, r.prefix ? $style.P : $style.S]">{{ r.prefix ? 'P' : 'S' }}</span>
                {{ r.mod.lines.join(', ') }}<span v-if="r.desecrated" :class="$style.tag">Desecrated</span>
              </td>
              <td v-for="c in POE2_PLAN_GOALS" :key="c" class="w-num" :class="{ [$style.goal]: c === plan.goal }" :title="r.mod.rewards[c] ? `${r.mod.rewards[c]}% more ${REWARD_WORD[c]}` : `No more ${REWARD_WORD[c]}`">{{ r.mod.rewards[c] ? `${r.mod.rewards[c]}%` : '–' }}</td>
            </tr>
          </tbody>
        </table>
        <WEmpty v-if="data && !rows.length" icon="fas fa-search">No waystone mod adds this.</WEmpty>
      </div>
    </div>

    <!-- Right: what a waystone must have, and the searches. -->
    <div :class="$style.right" class="w-scroll">
      <section :class="$style.pane">
        <span class="w-group-label" style="padding: 0;">A waystone must have</span>
        <div class="flex items-center gap-2 text-xs flex-wrap">
          <span class="w-dim">At least</span>
          <WSelect :model-value="String(plan.need)" :options="countOptions(6)" title="How many of the ticked mods" @update:model-value="set({ need: Number($event) })" />
          <span class="w-dim">of the {{ ticked.size }} ticked mods</span>
        </div>
        <div class="flex items-center gap-2 text-xs flex-wrap">
          <span class="w-dim">of them prefixes ≥</span>
          <WSelect :model-value="String(plan.pre)" :options="countOptions(3)" title="Ticked prefixes a waystone needs" @update:model-value="set({ pre: Number($event) })" />
          <span class="w-dim">suffixes ≥</span>
          <WSelect :model-value="String(plan.suf)" :options="countOptions(3)" title="Ticked suffixes a waystone needs" @update:model-value="set({ suf: Number($event) })" />
        </div>
        <div v-if="hasTotal(plan.goal)" class="flex items-center gap-2 text-xs">
          <span class="w-dim">Waystone {{ REWARD_WORD[plan.goal].toLowerCase() }} ≥</span>
          <WField type="number" :model-value="plan.total || ''" placeholder="–" suffix="%" :class="$style.min"
            :label="`Waystone ${REWARD_WORD[plan.goal].toLowerCase()} at least`" @update:model-value="set({ total: clamp($event, 9999) })" />
        </div>
        <div class="flex items-center gap-2 text-xs">
          <span class="w-dim">Tier ≥</span>
          <WField type="number" :model-value="plan.tier || ''" placeholder="any" :class="$style.min"
            label="Lowest waystone tier on the trade search" @update:model-value="set({ tier: clamp($event, 16) })" />
          <span class="w-faint">trade search</span>
        </div>
      </section>
      <section :class="$style.pane" data-testid="poe2-planner-trade">
        <span class="w-group-label" style="padding: 0;">Trade search</span>
        <div class="w-dim text-xs">Waystones with {{ tradeWords }}. The trade site counts the mods itself, so any number works.</div>
        <div v-if="problem" class="w-warn text-xs">{{ problem }}</div>
        <div v-else-if="noStat.length" class="w-warn text-xs" :title="noStat.join(', ')">The trade site has no filter for {{ noStat.length === 1 ? noStat[0] : `${noStat.length} of the ticked mods` }}: it counts the rest.</div>
        <WButton size="sm" variant="primary" icon="fas fa-external-link-alt" :disabled="!ticked.size || !!problem" @click="openTrade">Search trade</WButton>
      </section>
      <section :class="$style.pane" data-testid="poe2-planner-search">
        <span class="w-group-label" style="padding: 0;">Stash search</span>
        <div v-if="search.tooLong" class="w-dim text-xs">
          Too many mods to fit the stash box: it can't count, so "{{ plan.need }} of {{ ticked.size }}" needs a term for every group of mods. Use the trade search above, or tick fewer mods.
        </div>
        <template v-else>
          <code :class="[$style.regex, { 'w-dim': !search.text }]" :title="search.text">{{ search.text || search.problem || 'Tick mods to build a search' }}</code>
          <div v-if="search.text" :class="$style.meter">
            <span :class="$style.bar"><span :style="{ width: `${Math.min(100, search.length / MAX_SEARCH_LENGTH * 100)}%` }" /></span>
            <span class="w-num w-dim">{{ search.length }} / {{ MAX_SEARCH_LENGTH }}</span>
          </div>
          <div class="flex items-center gap-2 flex-wrap">
            <WButton size="sm" :icon="copied ? 'fas fa-check' : 'far fa-copy'" :disabled="!usable" @click="copy">Copy</WButton>
            <WButton size="sm" icon="fas fa-search" :disabled="!usable" title="Type it into the open stash's search box" @click="paste">Paste in stash</WButton>
          </div>
        </template>
      </section>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { MainProcess } from '@/web/background/IPC'
import { useLeagues } from '@/web/background/Leagues'
import { STAT_BY_MATCH_STR } from '@/assets/data'
import { getTradeEndpoint } from '@/web/price-check/trade/common'
import { tradeSitePath } from '@/web/price-check/trade/poe2-trade'
import { WButton, WChip, WEmpty, WField, WSelect, toast } from '../../ui'
import { vModTip } from '../../ui/tooltip/mod-line-tip'
import type { ModLine } from '../../ui/tooltip/mod-line-tip'
import { useCopy } from '../../ui/copy'
import { priceCheckTradeStatus } from '../../shared/trade-status'
import { MAX_SEARCH_LENGTH } from '../regex'
import RewardIcons from './RewardIcons.vue'
import { loadWaystoneData, waystoneData, waystoneFailed } from './state'
import MapLoadState from '../MapLoadState.vue'
import type { Poe2MapModsState } from './state'
import { REWARD_WORD, rollText } from './waystone-rules'
import type { RewardKey, WaystoneFamily } from './waystone-rules'
import {
  POE2_PLAN_GOALS, hasTotal, plannerState, poe2PlanProblem, poe2PlanRows, poe2PlanStashSearch,
  poe2PlanTradeQuery, poe2RatedAvoid, poe2Ticks, noTradeStat, statLookups, toggled
} from './planner'
import type { Poe2PlanRow, Poe2PlannerState } from './planner'

const props = defineProps<{ state: Poe2MapModsState }>()

const data = waystoneData
const failed = waystoneFailed
function retry () {
  waystoneFailed.value = false
  loadWaystoneData()
}
const mods = computed(() => data.value?.waystone)
const ratings = computed(() => props.state.waystone.ratings)
const plan = computed(() => plannerState(props.state.planner))
function set (patch: Partial<Poe2PlannerState>) {
  props.state.planner = { ...plan.value, ...patch }
}
const clamp = (v: string | number, max: number) => Math.max(0, Math.min(max, Math.floor(Number(v) || 0)))
const countOptions = (max: number) => Array.from({ length: max + 1 }, (_, i) => ({ value: String(i), label: String(i) }))

const rows = computed(() => poe2PlanRows(mods.value, plan.value.goal))
const ticks = computed(() => poe2Ticks(rows.value, plan.value, ratings.value, universe.value, alsoAvoid.value))
const ticked = computed(() => ticks.value.ticked)
const searchRows = computed(() => ticks.value.searchRows)
const handTicked = computed(() => !!(plan.value.on?.length || plan.value.off?.length))
function toggle (r: Poe2PlanRow) {
  props.state.planner = toggled(plan.value, r.key, ticked.value.has(r.key))
}
function tipOf (r: Poe2PlanRow): ModLine {
  const adds = (Object.entries(r.mod.rewards) as Array<[RewardKey, number]>).map(([k, v]) => `${v}% more ${REWARD_WORD[k]}`)
  return {
    head: r.desecrated ? 'Desecrated waystone mod' : r.prefix ? 'Waystone prefix' : 'Waystone suffix',
    text: r.mod.lines,
    notes: [r.mod.tiers?.length ? `Rolls ${r.mod.tiers.map(rollText).join(', ')}` : null, adds.length ? `Adds ${adds.join(', ')}` : null]
  }
}

const problem = computed(() => poe2PlanProblem(searchRows.value, ticked.value, plan.value))
const alsoAvoid = computed(() => poe2RatedAvoid(mods.value, rows.value, ratings.value))
const universe = computed(() => (mods.value ?? []).map(f => f.lines.join('\n')))
const search = computed(() => poe2PlanStashSearch(searchRows.value, ticked.value, plan.value, universe.value, alsoAvoid.value))
const usable = computed(() => !!search.value.text && !search.value.tooLong)

const { copied, copy: copyText } = useCopy(1200)
async function copy () {
  if (usable.value) await copyText(search.value.text)
}
function paste () {
  if (!usable.value) return
  MainProcess.sendEvent({ name: 'CLIENT->MAIN::user-action', payload: { action: 'stash-search', text: search.value.text } })
}

const tradeWords = computed(() => {
  const s = plan.value
  const parts = [`${s.need} or more of the ${ticked.value.size} ticked mods`]
  if (s.pre) parts.push(`${s.pre}+ ticked prefixes`)
  if (s.suf) parts.push(`${s.suf}+ ticked suffixes`)
  if (s.total && hasTotal(s.goal)) parts.push(`${s.total}%+ ${REWARD_WORD[s.goal].toLowerCase()}`)
  if (s.tier) parts.push(`tier ${s.tier}+`)
  return parts.join(', ')
})

// A mod's trade stat in PoE 2's data (statLookups: its lines, then with numbers).
function statOf (mod: WaystoneFamily): string | null {
  for (const text of statLookups(mod)) {
    const ids = STAT_BY_MATCH_STR(text)?.stat.trade?.ids
    const id = (mod.source === 'desecrated' ? ids?.desecrated?.[0] : null) ?? ids?.explicit?.[0]
    if (id) return id
  }
  return null
}
const noStat = computed(() => noTradeStat(searchRows.value, ticked.value, statOf))
const leagues = useLeagues()
function openTrade () {
  const league = leagues.selectedId.value
  if (!league) { toast('Pick a league in the settings first'); return }
  const q = poe2PlanTradeQuery(searchRows.value, ticked.value, plan.value, statOf, alsoAvoid.value)
  if (!q) return
  const query = { query: { status: priceCheckTradeStatus(), ...q }, sort: { price: 'asc' } }
  window.open(`https://${getTradeEndpoint()}${tradeSitePath('search', encodeURIComponent(league), true)}?q=${encodeURIComponent(JSON.stringify(query))}`)
}
</script>

<style module>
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
}
.pane + .pane { border-top: 1px solid var(--w-line); }
.tbl { width: 100%; border-collapse: collapse; font-size: var(--w-fs-sm); }
.tbl th {
  position: sticky;
  top: 0;
  background: var(--w-panel);
  font-weight: 500;
  font-size: var(--w-fs-xs);
  color: var(--w-dim);
  padding: 4px;
  text-align: right;
  white-space: nowrap;
}
.tbl td { padding: 3px 4px; border-top: 1px solid var(--w-line-soft); text-align: right; white-space: nowrap; }
.tbl tr { cursor: pointer; }
.tbl tbody tr:hover td { background: var(--w-panel-2); }
.tbl th:first-child, .tbl td:first-child { width: 1.6rem; padding-left: var(--w-pad); text-align: left; }
.tbl .modCol { text-align: left; white-space: normal; }
.goal { color: var(--w-accent); font-weight: 600; }
.off td { color: var(--w-faint); }
.off .modCol { text-decoration: line-through; }
.leftOut td { color: var(--w-dim); }
.ps {
  display: inline-block;
  min-width: 1.3em;
  margin-right: 4px;
  font-size: var(--w-fs-xs);
  font-weight: 700;
  text-align: center;
  border-radius: var(--w-r-sm);
  border: 1px solid currentColor;
}
.P { color: var(--w-info); }
.S { color: var(--w-r-unique); }
.tag {
  margin-left: 6px;
  font-size: var(--w-fs-xs);
  color: var(--w-dim);
}
.min { width: 5rem; }
.regex {
  font-family: var(--w-mono);
  font-size: var(--w-fs-sm);
  padding: 6px 8px;
  border-radius: var(--w-r-sm);
  background: var(--w-panel);
  border: 1px solid var(--w-line);
  overflow-wrap: anywhere;
  max-height: 8em;
  overflow: auto;
  user-select: text;
}
.meter { display: flex; align-items: center; gap: 8px; font-size: var(--w-fs-xs); }
.bar { flex: 1; height: 4px; border-radius: 2px; background: var(--w-panel-3); overflow: hidden; }
.bar > span { display: block; height: 100%; background: var(--w-up); }
</style>
