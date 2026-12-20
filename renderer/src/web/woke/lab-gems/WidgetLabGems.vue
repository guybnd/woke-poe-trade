<template>
  <Widget :config="config" move-handles="corners" :inline-edit="false">
    <!-- In the lab: the best font gem per colour, inside the lab icon's card. -->
    <DockItem id="lab-gems" into="lab" title="Lab gems, best per colour" :show="inLab" :wm-id="config.wmId">
      <template #card>
        <div style="padding: 2px var(--w-pad) 6px;">
          <div v-for="r in rolls" :key="r.color" class="flex items-center gap-2">
            <span :class="[$style.dot, $style[r.color]]" />
            <span v-item-tip="r.top[0] ? gemTip(r.top[0].name) : null" class="w-trunc flex-1">{{ r.top[0]?.name ?? (thinInPool(allPrices, thin, r.color) ? 'only thin prices' : 'no prices yet') }}</span>
            <WPrice v-if="r.top[0]" :chaos="r.top[0].chaos ?? 0" :divine="divine" />
            <span class="w-faint text-xs w-num" title="Expected value of a roll of this colour">EV <WPrice :chaos="r.ev" :divine="divine" /></span>
          </div>
        </div>
      </template>
    </DockItem>
    <WPanel :title="config.wmTitle || 'Lab gems'" :icon="panelIcon" :updated="snapshot?.ts ?? null" :fresh-min="40" :stale-min="180" width="30rem">
      <!-- Guy's pick A (2026-12-20): the two switches are pressed-look icon
           buttons at the right of the tab row; their hover keeps the words. -->
      <template #tabs>
        <div :class="$style.tabRow">
          <WTabs v-model="config.view" :options="[{ value: 'color', label: 'Colour roll' }, { value: 'specific', label: 'Specific gem' }]" />
          <span :class="$style.switches">
            <button type="button" class="w-icon-btn" :class="[$style.press, { [$style.pressOn]: !!config.skipThin }]" :aria-pressed="!!config.skipThin"
              aria-label="Skip low confidence" data-tip-acts="click:On / off" data-lab-switch="skip-thin"
              title="Skip low confidence: leave thin-market gems out. They count as 0 and leave the lists. Most gems are thin, so EVs become a floor."
              @click="config.skipThin = !config.skipThin"><i class="fas fa-exclamation-circle" /></button>
            <button type="button" class="w-icon-btn" :class="[$style.press, { [$style.pressOn]: !!config.runner }]" :aria-pressed="!!config.runner"
              aria-label="Runner" data-tip-acts="click:On / off" data-lab-switch="runner"
              title="Runner: count the lab entry, the gem you insert and your run time"
              @click="config.runner = !config.runner"><i class="fas fa-running" /></button>
          </span>
        </div>
      </template>
      <template #toolbar>
        <span :class="$style.label">Bring</span>
        <WSelect v-model="config.gemState" :options="GEM_STATES.map(s => ({ value: s, label: shortState(s) }))" title="The gem's level / quality you bring" />
        <template v-if="config.view !== 'color'">
          <WSelect v-model="config.specificMode" title="The font only sometimes offers the choice of version; otherwise it's a random gem of that colour"
            :options="[{ value: 'choose', label: 'I pick the version' }, { value: 'random', label: 'Random version' }]" />
          <span class="ml-auto" :class="$style.label">Min profit</span>
          <span :class="$style.minProfit" title="Minimum profit, in chaos">
            <WField v-model="config.minProfit" type="number" label="Minimum profit, in chaos" style="width: 4rem;" />
            <img :src="coinSrc('chaos')" :class="$style.coin" alt="chaos">
          </span>
        </template>
        <WInfo :class="config.view === 'color' ? 'ml-auto' : undefined" :text="`EV: the best of 3 offered gems. Unpriced${config.skipThin ? ' and thin' : ''} gems count as 0. poe.ninja prices, uncorrupted only.`" />
      </template>
      <template v-if="!snapshot" #meta>
        <span>Waiting for poe.ninja prices.</span>
      </template>

      <div v-if="config.runner" :class="$style.runner" data-lab-runner>
        <i class="fas fa-running w-faint" aria-hidden="true" />
        <span class="w-dim text-xs" :class="$style.inline">{{ config.runnerLab === 'eternal' ? 'Eternal' : 'Merciless' }} · <WPrice :chaos="config.runnerGemCost ?? 1" :divine="divine" /> gem · {{ config.runnerMinutes ?? 6 }} min</span>
        <span class="w-dim text-xs" :class="$style.inline">Entry <WPrice :chaos="entryCost" :divine="divine" /></span>
        <span v-if="config.view === 'color' && bestRoll" class="ml-auto w-num" :class="$style.inline" title="Best colour EV for each font craft in this lab, minus entry and gems, per run and per hour">
          <span :class="[$style.inline, runProfit >= 0 ? 'w-up' : 'w-down']">{{ runProfit >= 0 ? '+' : '−' }}<WPrice :chaos="Math.abs(runProfit)" :divine="divine" /></span> / run
          <template v-if="perHour != null"> · <WPrice :chaos="perHour" :divine="divine" />/h</template>
        </span>
      </div>

      <WSkeleton v-if="!snapshot" :rows="8" />
      <template v-else-if="config.view === 'color'">
        <!-- Guy's pick A (2026-12-20): socket colours for heads, the best cell per
             colour in the gold box, orbs on every value, the row you bring on the
             gold edge of a picked row. -->
        <div class="w-row w-row--head" :class="$style.stateGrid" title="Colour-roll EV for each level / quality you could bring">
          <span>Bring</span>
          <span v-for="c in (['r', 'g', 'b'] as const)" :key="c" class="text-right" :aria-label="COLOR_NAMES[c]"><SocketDots :colours="[c]" /></span>
        </div>
        <button v-for="row in stateEvs" :key="row.state" class="w-row w-full text-left" :class="[$style.stateGrid, { [$style.current]: row.state === config.gemState }]"
          :aria-current="row.state === config.gemState ? 'true' : undefined" :title="row.state === config.gemState ? 'The gem you bring' : undefined"
          :data-state="row.state" @click="config.gemState = row.state">
          <span class="w-num">{{ shortState(row.state) }}</span>
          <span v-for="c in (['r', 'g', 'b'] as const)" :key="c" class="text-right"
            :title="row.state === bestState[c] ? 'Best level / quality to bring for this colour' : undefined">
            <span :class="row.state === bestState[c] ? $style.best : 'w-dim'" :data-best="row.state === bestState[c] || undefined"><WPrice :chaos="row.ev[c]" :divine="divine" /></span>
          </span>
        </button>
        <div v-for="roll in rolls" :key="roll.color" class="pb-1">
          <div :class="$style.poolHead" :data-pool="roll.color">
            <SocketDots :colours="[roll.color]" />
            <span :class="$style.poolName">{{ COLOR_NAMES[roll.color] }}</span>
            <WChip>{{ roll.listed }} / {{ roll.poolSize }} priced</WChip>
            <WChip v-if="config.skipThin">{{ thinInPool(allPrices, thin, roll.color) }} thin left out</WChip>
            <WChip v-else>{{ pct(roll.chanceEach) }} each</WChip>
            <span class="w-num ml-auto" :class="[$style.inline, roll.ev > 0 && roll.ev === bestRoll ? 'w-up' : '']" title="Expected value of the best of the 3 offered gems" data-pool-ev>EV <WPrice :chaos="roll.ev" :divine="divine" /></span>
          </div>
          <div v-for="g in roll.top" :key="g.name" v-item-tip="gemTip(g.name)" class="w-row" :class="$style.gemGrid" @contextmenu="gemMenu($event, g.name)">
            <img v-if="gemIcon(g.name)" :src="gemIcon(g.name)!" :class="$style.icon" alt="" loading="lazy" decoding="async" draggable="false"><span v-else />
            <span class="w-trunc w-rarity-gem">{{ g.name }}</span>
            <WPrice :chaos="g.chaos ?? 0" :divine="divine" :thin="thin.has(g.name)" />
          </div>
        </div>
      </template>

      <template v-else>
        <WEmpty v-if="!picks.length" :art="{ mechanic: 'lab' }">No gems match these filters.</WEmpty>
        <template v-else>
          <div class="w-row w-row--head" :class="$style.pickGrid"><span /><span /><span>Base gem</span><span class="text-right">Base</span><span class="text-right">Value</span><span class="text-right">Profit</span></div>
          <!-- Guy's pick A (2026-12-20): the fold caret leads the row; opened, the
               versions sit on a bronze guide line, the one that makes the Value
               marked "best". -->
          <template v-for="p in picks" :key="p.baseName">
            <button class="w-row w-full text-left" :class="$style.pickGrid" :aria-expanded="expanded === p.baseName" @click="toggle(p.baseName)"
              @contextmenu="gemMenu($event, p.baseName)">
              <WFoldCaret :open="expanded === p.baseName" />
              <span :class="[$style.dot, $style[p.color]]" />
              <span v-item-tip="gemTip(p.baseName)" :class="$style.named"><img v-if="gemIcon(p.baseName)" :src="gemIcon(p.baseName)!" :class="$style.icon" alt="" loading="lazy" decoding="async" draggable="false"><span v-else :class="$style.icon" /><span class="w-trunc">{{ p.baseName }}</span></span>
              <span class="text-right w-dim" :title="p.baseChaos != null ? 'Base gem price' : undefined"><WPrice :chaos="p.baseChaos" :divine="divine" /></span>
              <WPrice :chaos="value(p)" :divine="divine" />
              <span class="text-right w-num" :class="[$style.profit, profit(p) >= 0 ? 'w-up' : 'w-down']" :title="config.runner ? 'Profit after the base gem and the lab entry' : 'Profit after buying the base gem'"><i class="fas" :class="profit(p) >= 0 ? 'fa-caret-up' : 'fa-caret-down'" aria-hidden="true" /><WPrice :chaos="Math.abs(profit(p))" :divine="divine" /></span>
            </button>
            <div v-if="expanded === p.baseName" :class="$style.versions" data-lab-versions>
              <div v-for="v in shownVariants(p)" :key="v.name" v-item-tip="gemTip(v.name)" class="w-row" :class="$style.versionGrid" @contextmenu="gemMenu($event, v.name)">
                <img v-if="gemIcon(v.name)" :src="gemIcon(v.name)!" :class="$style.icon" alt="" loading="lazy" decoding="async" draggable="false"><span v-else />
                <span :class="$style.named"><span class="w-trunc w-rarity-gem">{{ v.name }}</span><WChip v-if="v.name === valueVariant(p, config.specificMode)" :class="$style.bestChip" title="This version makes the Value" data-best-version>best</WChip></span>
                <WPrice :chaos="v.chaos" :divine="divine" :thin="thin.has(v.name)" />
              </div>
            </div>
          </template>
        </template>
      </template>

    </WPanel>
  </Widget>
</template>

<script lang="ts">
import { widgetLabGemsSpec } from '../widget-specs'

export default { widget: widgetLabGemsSpec }
</script>

<script setup lang="ts">
import { popupAnchor } from '../ui/window-anchor'
import { inject, computed, shallowRef, watch } from 'vue'
import type { WidgetManager } from '@/web/overlay/interfaces'
import Widget from '@/web/overlay/Widget.vue'
import { WInfo, WPanel, WTabs, WSelect, WField, WPrice, WEmpty, WChip, WSkeleton, vItemTip } from '../ui'
import WFoldCaret from '../ui/WFoldCaret.vue'
import { coinSrc } from '../ui/coins'
import SocketDots from '../pob-builds/SocketDots.vue'
import { openItemMenu } from '../ui/tooltip/item-menu'
import { useLeagues } from '@/web/background/Leagues'
import { useMarketCollector } from '../market/collector'
import { latestSnapshots } from '../market/db'
import { countedSnapshot } from '../market/parse'
import { usePriceText } from '../shared/price'
import type { Snapshot } from '../market/types'
import { GEM_STATES, colorRolls, evByState, gemPrices, pickProfit, pickValue, specificPicks, thinGems, thinInPool, valueVariant, withoutThinGems } from './font'
import type { GemColor, GemState, SpecificPick } from './font'
import type { LabGemsWidget } from './widget'
import { gemIcon } from './icons'
import DockItem from '../dock/DockItem.vue'
import { useZone } from '../shared/zone'
import { moduleIcon } from '../ui/game-icons'
// The header shows the module's own art, the same as the dock and tab bar.
const panelIcon = moduleIcon('lab-gems').art ?? 'lab'

const props = defineProps<{
  config: LabGemsWidget
}>()

const wm = inject<WidgetManager>('wm')!

if (props.config.wmFlags[0] === 'uninitialized') {
  props.config.wmFlags = ['invisible-on-blur']
  props.config.wmTitle = 'Lab gems'
  props.config.anchor = popupAnchor()
  props.config.view = 'color'
  props.config.gemState = '20/20'
  props.config.specificMode = 'random'
  props.config.topN = 5
  props.config.minProfit = 0
  wm.show(props.config.wmId)
}

const zone = useZone()
const inLab = computed(() => zone.kind === 'lab')

const COLOR_NAMES: Record<GemColor, string> = { r: 'Red', g: 'Green', b: 'Blue' }

const collector = useMarketCollector({ poll: true })
const leagues = useLeagues()
const league = computed(() => leagues.selectedId.value)

const snapshot = shallowRef<Snapshot | null>(null)
const expanded = shallowRef<string | null>(null)

// A slow read for the previous league must not land after a newer one.
let loadSeq = 0
async function load () {
  const seq = ++loadSeq
  const id = league.value
  if (!id) { snapshot.value = null; return }
  try {
    const [snap] = await latestSnapshots(id, 1)
    if (seq === loadSeq) snapshot.value = snap ? countedSnapshot(snap) : null
  } catch {
    if (seq === loadSeq) snapshot.value = null
  }
}
watch([league, collector.revision], load, { immediate: true })

const thin = computed(() => snapshot.value ? thinGems(snapshot.value.items, props.config.gemState) : new Set<string>())

const allPrices = computed(() => snapshot.value ? gemPrices(snapshot.value.items, props.config.gemState) : new Map<string, number>())
const prices = computed(() => props.config.skipThin ? withoutThinGems(allPrices.value, thin.value) : allPrices.value)
// The gem at the level and quality the prices here are for.
function gemTip (name: string) {
  return { name, type: 'SkillGem', variant: props.config.gemState }
}
const rolls = computed(() => colorRolls(prices.value, props.config.topN || 5))
const picks = computed(() => {
  const mode = props.config.specificMode
  // Same profit as shown on each row (runner mode takes off the lab entry).
  return specificPicks(prices.value)
    .filter(p => pickValue(p, mode) > 0 && profit(p) >= (props.config.minProfit || 0))
    .sort((a, b) => profit(b) - profit(a))
    .slice(0, 60)
})

const stateEvs = computed(() => snapshot.value ? evByState(snapshot.value.items, !!props.config.skipThin) : [])
const bestState = computed(() => {
  const best = { r: '', g: '', b: '' } as Record<GemColor, string>
  for (const c of ['r', 'g', 'b'] as const) {
    let top = 0
    for (const row of stateEvs.value) if (row.ev[c] > top) { top = row.ev[c]; best[c] = row.state }
  }
  return best
})

// Runner mode costs
const entryCost = computed(() => {
  if ((props.config.runnerLab ?? 'merciless') !== 'eternal' || !snapshot.value) return 0
  return snapshot.value.items.find(i => i.name === 'Offering to the Goddess')?.chaos ?? 0
})
// Merciless gives one font craft and Eternal two, each with its own gem.
const runCrafts = computed(() => (props.config.runnerLab ?? 'merciless') === 'eternal' ? 2 : 1)
const runCost = computed(() => props.config.runner ? entryCost.value + (props.config.runnerGemCost ?? 1) * runCrafts.value : 0)
const bestRoll = computed(() => rolls.value.length ? Math.max(...rolls.value.map(r => r.ev)) : null)
const runProfit = computed(() => (bestRoll.value ?? 0) * runCrafts.value - runCost.value)
const perHour = computed(() => {
  const min = props.config.runnerMinutes ?? 6
  return min > 0 ? runProfit.value * 60 / min : null
})

function value (p: SpecificPick) { return pickValue(p, props.config.specificMode) }
function profit (p: SpecificPick) { return pickProfit(p, props.config.specificMode) - (props.config.runner ? entryCost.value : 0) }
function shownVariants (p: SpecificPick) { return props.config.skipThin ? p.variants.filter(v => !thin.value.has(v.name)) : p.variants }
function toggle (name: string) { expanded.value = expanded.value === name ? null : name }

// The item menu: price check, trade, wiki, copy, stash.
function gemMenu (e: MouseEvent, name: string) {
  openItemMenu(e, gemTip(name))
}
const { divine } = usePriceText(snapshot)
function pct (p: number) { return `${(p * 100).toFixed(1)}%` }

// "20 / 20%": the toolbar's Bring and the grid's head say what it is once.
function shortState (s: GemState) {
  const [level, quality] = s.split('/')
  return `${level} / ${quality ?? 0}%`
}
</script>

<style module>
.tabRow { position: relative; }
/* The two switches sit on the tab row's right end, over its baseline. */
.switches { position: absolute; right: 0; bottom: 4px; display: flex; gap: 2px; }
.press { border: 1px solid transparent; }
.pressOn, .pressOn:hover { color: var(--w-gold-hi); border-color: var(--w-frame-hi); background: rgba(212, 166, 74, 0.12); }
.label { font-size: var(--w-fs-sm); color: var(--w-faint); white-space: nowrap; }
.minProfit { display: inline-flex; align-items: center; gap: 3px; }
.coin { width: 16px; height: 16px; object-fit: contain; flex: none; }
.inline { display: inline-flex; align-items: center; gap: 3px; white-space: nowrap; }
.runner { display: flex; flex-wrap: wrap; align-items: center; gap: 10px; padding: 6px var(--w-pad); border-bottom: 1px solid var(--w-line); }
.poolHead { display: flex; align-items: center; gap: 6px; min-height: var(--w-row-h); margin-top: 4px; padding: 0 var(--w-pad); border-bottom: 1px solid var(--w-line); }
.poolName { font-family: var(--w-head); color: var(--w-gold, var(--w-fg)); }
/* The best cell per colour: the gold box (as on Craft's tiers). */
.best { display: inline-flex; padding: 0 4px; border-radius: 2px; box-shadow: inset 0 0 0 1px var(--w-frame-hi); background: rgba(212, 166, 74, 0.12); color: var(--w-gold-hi); }
.gemGrid { grid-template-columns: 20px minmax(0, 1fr) 76px; padding-left: calc(var(--w-pad) + 18px); }
.icon { width: 20px; height: 20px; object-fit: contain; flex: none; }
.named { display: flex; align-items: center; gap: 6px; min-width: 0; }
.stateGrid { grid-template-columns: minmax(0, 1fr) 76px 76px 76px; }
/* The row you bring: the gold edge of a picked row. */
.current { background: var(--w-accent-soft); box-shadow: inset 2px 0 0 var(--w-accent); color: var(--w-gold-hi); }
.pickGrid { grid-template-columns: 12px 10px minmax(0, 1fr) 70px 70px 80px; }
.profit { display: inline-flex; align-items: center; justify-content: flex-end; gap: 3px; }
/* Opened versions: indented on a bronze guide line under the caret. */
.versions { margin-left: calc(var(--w-pad) + 5px); border-left: 1px solid var(--w-frame, var(--w-line-strong)); }
.versionGrid { grid-template-columns: 20px minmax(0, 1fr) 76px; padding-left: 20px; }
.bestChip { flex: none; height: 16px; padding: 0 4px; font-size: var(--w-fs-xs); }
.dot { display: inline-block; width: 10px; height: 10px; border-radius: 50%; flex: none; }
.r { background: var(--w-sock-r); }
.g { background: var(--w-sock-g); }
.b { background: var(--w-sock-b); }
</style>
