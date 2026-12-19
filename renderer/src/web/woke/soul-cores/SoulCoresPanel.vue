<template>
  <Widget :config="config" move-handles="corners" :inline-edit="false">
    <WPanel :title="config.wmTitle || 'Soul cores'" :updated="pricesTs" :fresh-min="70" :stale-min="180" width="50rem" resizable>
      <template #toolbar>
        <div :class="$style.bar">
        <!-- Guy's pick soul-cores A: each core with its art and price. -->
        <span class="w-seg" :class="$style.cores">
          <button v-for="c in coreOptions" :key="c.id" v-item-tip="{ name: c.name }" type="button" :aria-pressed="c.id === core" :data-soul-core="c.id"
            @click="pickCore(c.id)">
            <WIcon :item="c.name" title="" fallback="fas fa-gem" />{{ c.label }}
            <WPrice :chaos="c.price" :divine="divine" none="No poe.ninja price for this core" :class="$style.corePrice" />
          </button>
        </span>
        <WField v-model="text" type="search" placeholder="Skill gem" icon="fas fa-search" style="flex: 0 1 8rem; min-width: 5rem;" />
        <WChip clickable :active="config.paysOnly" title="Only skills whose average result sells for more than the core and the clean gem" data-soul-pays-only @click="config.paysOnly = !config.paysOnly">
          <i class="fas fa-coins" /> Pays only
        </WChip>
        <WInfo class="ml-auto" :text="INFO" />
        </div>
      </template>

      <div v-if="imbuedError && !prices" class="w-down" :class="$style.note">Couldn't load imbued gem prices: {{ imbuedError }}</div>
      <WSkeleton v-if="!data || (!prices && !imbuedError)" :rows="8" />
      <WEmpty v-else-if="!prices" icon="fas fa-gem">No imbued gem prices from poe.ninja for {{ league }}.</WEmpty>
      <WEmpty v-else-if="!shown.length" icon="fas fa-gem">No skill gem matches.</WEmpty>
      <template v-else-if="showing">
        <div class="w-row w-row--head" :class="$style.grid">
          <span>Skill gem</span>
          <span class="text-right" title="A clean level 20/20 copy on poe.ninja: what you give up by imbuing it">Clean</span>
          <span class="text-right" title="Chance of one of the bad supports">Bad roll</span>
          <span class="text-right" title="Profit chance: how often the result sells for more than the core and the clean gem">Profit %</span>
          <span class="text-right" title="Average price of the imbued gem">Average</span>
          <span class="text-right w-accent" title="Average minus the core and the clean gem">vs cost</span>
        </div>
        <template v-for="r in shown" :key="r.skill">
          <div class="w-row" :class="[$style.grid, $style.click, { [$style.open]: opened === r.skill }]" :data-soul-row="r.skill"
            @click="toggle(r.skill)">
            <span class="w-trunc"><WFoldCaret :open="opened === r.skill" /> <span v-item-tip="{ name: r.skill }" :class="$style[`c_${r.colour}`]">{{ r.skill }}</span></span>
            <WPrice v-if="r.clean != null" :chaos="r.clean" :divine="divine" class="text-right" />
            <span v-else class="text-right w-faint">none</span>
            <span class="text-right w-num w-dim">{{ pct(r.result.badChance) }}</span>
            <span class="text-right w-num">{{ r.result.profitChance == null ? '' : pct(r.result.profitChance) }}</span>
            <WPrice :chaos="r.result.average" :divine="divine" class="text-right" />
            <!-- Guy's pick soul-table A: the shared price text, in the player's unit. -->
            <WPrice v-if="r.result.profit == null" :chaos="null" class="text-right" />
            <span v-else class="text-right w-num" :class="[tone(r.result.profit), $style.signed]" data-soul-vs><WPriceText :text="signed(r.result.profit)" /></span>
          </div>
          <div v-if="opened === r.skill" :class="$style.rolls" data-soul-rolls>
            <div v-for="o in rolls.good" :key="o.support" :class="$style.roll" :data-soul-roll="o.support">
              <span v-item-tip="{ name: `${o.support} Support` }" class="w-trunc" :class="$style[`c_${o.colour}`]">{{ o.support }}</span>
              <span class="text-right w-num w-dim">{{ chance(o.chance) }}</span>
              <WPrice v-if="o.chaos != null" :chaos="o.chaos" :divine="divine" class="text-right" />
              <span v-else class="text-right w-faint" :title="`Under ${MIN_LISTINGS} poe.ninja listings: counted as 0`" data-soul-thin>·</span>
            </div>
            <!-- Guy's pick soul-rolls A: the rest in a fold, bad supports as red chips. -->
            <WFoldHead v-if="rolls.more" v-model="moreOpen" :class="$style.more" data-soul-more>
              +{{ rolls.more }} more
            </WFoldHead>
            <div v-if="rolls.bad.length" :class="$style.bads" data-soul-bad>
              <span class="w-dim" :title="`${pct(r.result.badChance)} chance of one of these`">{{ rolls.bad.length }} bad</span>
              <span v-for="o in rolls.bad" :key="o.support" v-item-tip="{ name: `${o.support} Support` }" :class="$style.badChip">{{ o.support }}</span>
            </div>
          </div>
        </template>
        <div v-if="filtered.length > limit" :class="$style.note">
          <WButton size="sm" @click="limit += PAGE">Show {{ Math.min(PAGE, filtered.length - limit) }} more of {{ filtered.length - limit }}</WButton>
        </div>
      </template>

      <!-- Shown / found and the pays count; the price age is WPanel's `updated`. -->
      <template v-if="ranked.length" #footer>
        <WChip title="Skill gems shown / found" data-soul-count>{{ filtered.length }} / {{ ranked.length }}</WChip>
        <span class="w-dim text-xs" :title="`Skill gems whose average result pays more than the ${SHORT[core]} core and the clean gem`"><span class="w-up w-num">{{ pays }}</span> pay</span>
      </template>
    </WPanel>
  </Widget>
</template>

<script setup lang="ts">
// Soul cores (PoE 1): which skill gems pay most when imbued with each Soul
// Core, by average profit with the chance to profit beside it (Guy's pick
// H3). The supports that fit come from the game's files; the odds are the
// community estimate in imbue.ts; prices are poe.ninja's.
import { computed, inject, shallowRef, watch } from 'vue'
import type { WidgetManager } from '@/web/overlay/interfaces'
import Widget from '@/web/overlay/Widget.vue'
import { useLeagues } from '@/web/background/Leagues'
import { usePoeninja } from '@/web/background/Prices'
import { WButton, WChip, WEmpty, WField, WIcon, WInfo, WPanel, WPrice, WPriceText, WSkeleton, vItemTip } from '../ui'
import WFoldCaret from '../ui/WFoldCaret.vue'
import WFoldHead from '../ui/WFoldHead.vue'
import { formatChaos, formatSigned } from '../ui/format'
import { popupAnchor } from '../ui/window-anchor'
import { divineRate } from '../shared/price-row'
import { listVersions, type NinjaGemRow } from '../gem-versions/versions'
import { CORES, MIN_LISTINGS, coreResult, rankSkills, rollGroups, type CoreId } from './imbue'
import { imbuedError, imbuedPrices, loadImbuedPrices, loadSoulCoreData, pricesFor, soulCoreData, useCorePrices } from './useImbue'
import { cleanLevel20 } from './clean-price'
import { initSoulCores } from './widget'
import type { SoulCoresWidget } from './widget'

const props = defineProps<{
  config: SoulCoresWidget
}>()

const wm = inject<WidgetManager>('wm')!

if (props.config.wmFlags[0] === 'uninitialized') {
  props.config.wmFlags = ['invisible-on-blur']
  props.config.wmTitle = 'Soul cores'
  props.config.anchor = popupAnchor()
  initSoulCores(props.config)
  wm.show(props.config.wmId)
}

const PAGE = 60
const ROLLS = 6
const INFO = 'Skill gems ranked by what imbuing a clean level 20/20 copy with a Soul Core pays on average.\n' +
  '- Which supports each core can roll comes from the game\'s own files, the 12 bad ones included.\n' +
  '- Odds are a community estimate: every outcome equally likely. GGG hasn\'t published them.\n' +
  `- Prices are poe.ninja's. Imbued gems with under ${MIN_LISTINGS} listings count as 0.\n` +
  '- Profit %: how often the result sells for more than the core and the clean gem.'

const ninja = usePoeninja()
const leagues = useLeagues()
const league = computed(() => leagues.selectedId.value)
// Only while it shows: a placed but hidden panel (every tool after setup's
// Everything) loads no data, asks poe.ninja for nothing and draws no rows.
const showing = computed(() => !!wm.active.value && props.config.wmWants === 'show')
// Once shown, the ranking is kept (cheap to hold, 504 gem lookups to redo).
const seen = shallowRef(false)
watch(showing, (on) => { if (on) seen.value = true }, { immediate: true })
// Again on each poe.ninja update: an hour's imbued prices are kept, so it's free.
watch([showing, league, () => ninja.updatedAt.value], ([on, l]) => {
  if (!on) return
  ninja.queuePricesFetch()
  loadSoulCoreData().catch(() => {})
  loadImbuedPrices(l).catch(() => {})
}, { immediate: true })

const data = soulCoreData
const prices = computed(() => pricesFor(league.value))
const corePrices = useCorePrices()
const divine = computed(() => divineRate(ninja.xchgRate.value, null))
const pricesTs = computed(() => {
  const p = imbuedPrices.value
  return p && p.league === league.value ? p.ts : null
})

const core = computed<CoreId>(() => props.config.core ?? 'instability')
function pickCore (v: string) { props.config.core = v as CoreId; opened.value = null }
const SHORT: Record<CoreId, string> = { instability: 'Instability', might: 'Might', finesse: 'Finesse', intellect: 'Intellect' }
const coreOptions = computed(() => CORES.map(c => ({ id: c.id, name: c.name, label: SHORT[c.id], price: corePrices.value[c.id] ?? null })))

// Clean 20/20 gem prices from the app's poe.ninja download, read once per
// download (each lookup scans the gem list), not on each core switch.
const cleanPrices = computed(() => {
  if (!seen.value) return new Map<string, number | null>()
  const d = data.value
  const out = new Map<string, number | null>()
  if (!d || ninja.updatedAt.value == null) return out
  for (const skill of Object.keys(d.skills)) {
    const rows = ninja.findPricesByName('GEM', skill) as NinjaGemRow[]
    out.set(skill, rows.length ? cleanLevel20(listVersions(rows, [], { vaal: false, level: 20, quality: 20, corrupted: false }), 20) : null)
  }
  return out
})

const ranked = computed(() => {
  if (!seen.value) return []
  const d = data.value
  const p = prices.value
  if (!d || !p || ninja.updatedAt.value == null) return []
  const clean = cleanPrices.value
  return rankSkills({ data: d, prices: p, corePrices: corePrices.value }, core.value, s => clean.get(s) ?? null)
})

const text = shallowRef('')
const limit = shallowRef(PAGE)
const opened = shallowRef<string | null>(null)
const filtered = computed(() => {
  const q = text.value.trim().toLowerCase()
  return ranked.value.filter(r =>
    (!q || r.skill.toLowerCase().includes(q)) &&
    (!props.config.paysOnly || (r.result.profit != null && r.result.profit > 0)))
})
const shown = computed(() => filtered.value.slice(0, limit.value))
watch([text, core, () => props.config.paysOnly, league], () => { limit.value = PAGE })
function toggle (skill: string) { opened.value = opened.value === skill ? null : skill }
// The opened row's "+N more" fold: shut again for each row opened.
const moreOpen = shallowRef(false)
watch(opened, () => { moreOpen.value = false })
// The opened gem's rolls, worked out for that one gem.
const openRolls = computed(() => {
  const d = data.value
  const p = prices.value
  const skill = opened.value
  if (!d || !p || !skill) return []
  const core0 = CORES.find(c => c.id === core.value)!
  return coreResult({ skill, data: d, prices: p, corePrices: corePrices.value, cleanGem: cleanPrices.value.get(skill) ?? 0 }, core0)?.outcomes ?? []
})

const rolls = computed(() => rollGroups(openRolls.value, ROLLS, moreOpen.value))
const pays = computed(() => ranked.value.filter(r => r.result.profit != null && r.result.profit > 0).length)

function signed (n: number): string {
  return formatSigned(n, x => formatChaos(x, divine.value))
}
const pct = (x: number) => `${Math.round(x * 100)}%`
const chance = (x: number) => `${+(x * 100).toFixed(1)}%`
const tone = (d: number | null) => d == null ? 'w-faint' : d > 0 ? 'w-up' : d < 0 ? 'w-down' : ''
</script>

<style module>
.grid { grid-template-columns: minmax(0, 1fr) 58px 52px 60px 62px 66px; }
.click { cursor: pointer; }
.open { background: color-mix(in srgb, var(--w-accent) 8%, transparent); }
.rolls { display: grid; gap: 2px; padding: 4px var(--w-pad) 6px 2rem; border-bottom: 1px solid var(--w-line-soft); font-size: var(--w-fs-sm); }
.roll { display: grid; grid-template-columns: minmax(0, 1fr) 52px 66px; gap: 6px; }
.c_r { color: var(--w-gem-r); }
.c_g { color: var(--w-gem-g); }
.c_b { color: var(--w-gem-b); }
.c_w { color: var(--w-gem-w); }
/* The core buttons carry art and price now: the search box gives way first,
   so the row stays one line at the default width. */
.bar { display: flex; flex-wrap: nowrap; align-items: center; gap: 4px 6px; flex: 1; min-width: 0; }
.bar > * { flex-shrink: 0; }
.note { padding: 6px var(--w-pad); }
.cores > button { display: inline-flex; align-items: center; gap: 4px; }
.corePrice { color: var(--w-dim); font-size: var(--w-fs-sm); }
.signed { display: inline-flex; justify-content: flex-end; }
.more.more { width: auto; justify-self: start; color: var(--w-dim); font-size: var(--w-fs-sm); }
.more:hover { color: var(--w-fg); }
.bads { display: flex; flex-wrap: wrap; align-items: center; gap: 4px; padding-top: 2px; }
.badChip {
  display: inline-flex; align-items: center; height: calc(18px * var(--w-text-scale, 1)); padding: 0 5px;
  font-size: var(--w-fs-sm); color: color-mix(in srgb, var(--w-down) 70%, var(--w-fg));
  border: 1px solid color-mix(in srgb, var(--w-down) 45%, transparent); background: color-mix(in srgb, var(--w-down) 8%, transparent);
  border-radius: var(--w-r-sm); cursor: default;
}
</style>
