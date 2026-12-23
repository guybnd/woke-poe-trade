<template>
  <!-- Flasks and Tinctures (Guy's F3, 2026-11-30): each its own page in Rare
       gear's words. Base rank, quality per % and item level give points; the
       line follows Strictness; the chart draws every cell as its label. -->
  <div :class="$style.wrap" class="w-scroll" :data-equip-flasks="set">
    <div :class="$style.top">
      <WToggle v-model="w.on" :title="w.on ? 'Score endgame rares, flasks and tinctures' : 'Off: the filter\'s plain rules decide'" aria-label="Score endgame rares, flasks and tinctures" />
      <WInfo :text="INFO" />
      <span :class="$style.strict" data-flask-line>
        <StrictnessSlider :store="store" :config="config" />
        <span :class="$style.bias" :title="`The line is ${pointsText(points(line))} at ${LEVEL_NAMES[level]}: where Strictness puts it${bias ? `, ${pointsText(bias)} from dragging it` : ''}. Strictness still moves it.`">as Strictness{{ bias ? ` ${pointsText(bias)}` : '' }}</span>
        <button v-if="bias" type="button" :class="$style.ib" aria-label="The line back to where Strictness puts it" title="The line back to where Strictness puts it" @click="f.need = 4"><i class="fas fa-rotate-left" /></button>
      </span>
      <span class="flex-1" />
      <button v-if="changed" type="button" :class="$style.ib" aria-label="Defaults" title="Back to the defaults" @click="reset"><i class="fas fa-rotate-left" /></button>
    </div>

    <GearScoreRuler :starts="starts" :names="RULER_NAMES" :colours="STEP_CSS" :titles="TITLES" @set="setHandle" @preview="(k, p) => drag = k == null ? null : { k, p }" />

    <div :class="$style.cards">
      <div :class="$style.card">
        <h4 :class="$style.head" title="A base's rank: pick it on each row of the chart"><i class="fas fa-shield-halved" /> Base rank</h4>
        <ScoreRow v-for="r in FLASK_RANKS" :key="r" :k="r" :label="FLASK_RANK_LABEL[r as FlaskRank]" :pts="Math.max(-99, points(f.rank[r as FlaskRank]))" :icon="r === 'rj' ? 'fas fa-xmark' : 'fas fa-shield-halved'" :color="RANK_COLOUR[r as FlaskRank]"
          :off="f.off.includes(r)" @set="p => setRank(r as FlaskRank, p)" @toggle="toggleOff(r)" />
      </div>
      <div :class="$style.card" data-flask-quality>
        <h4 :class="$style.head" title="Points for each % of quality from 20: in order, each at least the one before. Empty a box for the one before's value."><i class="fas fa-arrow-up" /> Quality</h4>
        <div :class="$style.grid" :style="{ gridTemplateColumns: 'repeat(11, minmax(0, 1fr))' }">
          <span v-for="(_, i) in f.q" :key="'h' + i" :class="$style.gh">{{ 20 + i }}</span>
          <span v-for="(x, i) in f.q" :key="'v' + i" :class="[$style.gc, { [$style.isOff]: f.off.includes(`q${20 + i}`) }]" :title="`Quality ${20 + i}%${i === 10 ? '+' : ''}`">
            <ClickNum :value="Math.round(points(x))" signed clearable :step="1" :label="`Points for quality ${20 + i}%`" @set="p => setQ(i, p)" @clear="setQ(i, i ? Math.round(points(f.q[i - 1])) : Math.round(points(FLASK_Q_DEFAULT[0])))" />
          </span>
        </div>
      </div>
      <div :class="$style.card">
        <h4 :class="$style.head" :title="`Item level ${TOP} and up rolls the top mods`"><i class="fas fa-signal" /> Item level</h4>
        <div :class="$style.grid" :style="{ gridTemplateColumns: 'repeat(2, minmax(0, 1fr))' }">
          <span :class="$style.gh">Under {{ TOP }}</span><span :class="$style.gh">{{ TOP }}+</span>
          <span :class="[$style.gc, $style.zero]">0</span>
          <span :class="$style.gc"><ClickNum :value="Math.round(points(f.i85))" signed :step="1" :label="`Points for item level ${TOP}+`" @set="p => f.i85 = Math.max(1, Number(fromPoints(p).toPrecision(4)))" /></span>
        </div>
      </div>
    </div>

    <div :class="$style.card">
      <h4 :class="$style.head"><i :class="set === 'tinctures' || set === 'charms' ? 'fas fa-flask-vial' : 'fas fa-flask'" /> {{ SET_NAME[set] }}
        <span :class="$style.what">white or magic, in maps</span></h4>
      <div :class="$style.chart">
        <div :class="$style.row">
          <span />
          <span :class="$style.ch"><i class="fas fa-shield-halved" title="Rank" /></span>
          <span v-for="b in BANDS" :key="b.label" :class="$style.ch">{{ b.label }}</span>
        </div>
        <div v-for="r in rows" :key="r.name" :class="$style.row" :data-equip-flask="r.name">
          <span v-item-tip="{ name: r.name }" :class="$style.name"><WIcon :item="r.name" size="sm" />{{ r.name }}</span>
          <span :class="$style.rank"><StateChip :model-value="r.rank" :options="RANKS" :title="`${r.name} rank`" @update:model-value="v => setBaseRank(r.name, v)" /></span>
          <span v-for="(s, i) in r.steps" :key="i" v-item-tip="{ name: r.name }" :class="$style.cell" :data-flask-cell="r.name" :data-step="s" :title="`${BANDS[i].title}: ${pointsText(r.pts[i])} points, ${STEP_NAMES[s]}`">
            <!-- The game's label: the full base name (Guy 2026-12-01). -->
            <LabelPreview :text="r.name" :actions="flaskActions(s as Step, classic)" :visibility="s ? 'Show' : 'Hide'" :default-text="MAGIC" :extras="false" :scale="0.7" />
            <span :class="[$style.pts, { [$style.ptsOff]: !s }]" data-flask-pts>{{ pointsText(r.pts[i]) }}</span>
          </span>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { FLASK_STEP_CSS } from './step-css'
import { computed, ref } from 'vue'
import { WIcon, WInfo, WToggle, vItemTip } from '../ui'
import StateChip from './StateChip.vue'
import ScoreRow from './ScoreRow.vue'
import ClickNum from './ClickNum.vue'
import LabelPreview from './LabelPreview.vue'
import GearScoreRuler from './GearScoreRuler.vue'
import StrictnessSlider from './StrictnessSlider.vue'
import { isPoe2Loot } from './loot-game'
import { FLASK_RANKS, FLASK_RANK_LABEL, FLASK_SETS, FLASK_SETS2, PLAIN_FLASKS_AREA, flaskTopIlvl, flaskActions, flaskLine, flaskRank, flaskStep, flaskWeight } from './flask-weights'
import type { FlaskSetId } from './flask-weights'
import { STEP_NAMES } from './weights'
import type { Step } from './weights'
import { FLASK_Q_DEFAULT, NEED_MAX, NEED_MIN, defaultFlaskSet, needAt } from './weight-settings'
import type { FlaskRank, RankKey } from './weight-settings'
import { LEVEL_NAMES } from './strictness'
import { fromPoints, points, pointsText } from './weight-samples'
import type { Colour } from './edits'
import type { LootFilterStore } from './store'
import type { LootFilterWidget } from './widget'

const props = withDefaults(defineProps<{ store: LootFilterStore, config: LootFilterWidget, set?: FlaskSetId }>(), { set: 'flasks' })
const bases = computed(() => [...FLASK_SETS, ...FLASK_SETS2].find(x => x.id === props.set)!.bases)
// The item level with the top mods, and where maps start, in this game.
const TOP = flaskTopIlvl()
const MAPS = isPoe2Loot() ? 65 : 68
const SET_NAME: Record<FlaskSetId, string> = { flasks: 'Flasks', tinctures: 'Tinctures', charms: 'Charms', lifemana: 'Life and mana flasks' }
const SET_WHAT: Record<FlaskSetId, string> = { flasks: 'utility flasks', tinctures: 'tinctures', charms: 'charms', lifemana: 'life and mana flasks' }
const INFO = computed(() => `In maps (area level ${MAPS}+), white and magic ${SET_WHAT[props.set]} get points: their base rank, quality from 20% and item level ${TOP}+.
- Under the **line** they hide; Strictness moves the line, as on Rare gear.
- From Strict, from area level ${PLAIN_FLASKS_AREA} on, ones under 20% quality hide whatever their points.
- ${SET_NAME[props.set]} have their own settings.

The same switch as Rare gear.`)
const w = computed(() => props.config.presets.weights)
// This set's settings (normalized configs always have both).
const f = computed(() => w.value.flasks?.[props.set] ?? defaultFlaskSet())
const classic = computed(() => props.config.presets.currency.palette !== 'vivid')
const level = computed(() => props.store.lineLevel.value)
const line = computed(() => flaskLine(f.value, level.value))
const bias = computed(() => Math.round(points(f.value.need) - points(4)))
const RULER_NAMES = ['Hidden', 'Small', 'Normal', 'Big', 'Beam'] as const
const STEP_CSS = FLASK_STEP_CSS
const TITLES = ['Under the line they hide. Drag it for your own bias over Strictness.', 'Normal from here', 'Big, with a sound, from here', 'Beam from here']
const drag = ref<{ k: number, p: number } | null>(null)
const starts = computed(() => {
  const l = points(line.value)
  const s = [l, ...f.value.loud.map(x => l + points(x))].map(p => Math.round(p))
  const d = drag.value
  if (d) {
    s[d.k] = d.k ? Math.max(s[d.k - 1] + 1, d.p) : d.p
    for (let i = Math.max(1, d.k + 1); i < 4; i++) if (!d.k) s[i] = Math.round(d.p + points(f.value.loud[i - 1]))
  }
  return s
})
function setHandle (k: number, p: number) {
  if (k === 0) { f.value.need = needAt(Math.min(NEED_MAX, Math.max(NEED_MIN, fromPoints(p))), level.value); return }
  const loud = [...f.value.loud]
  const lo = k > 1 ? loud[k - 2] : 1
  const hi = k < 3 ? loud[k] : 4096
  loud[k - 1] = Math.min(hi, Math.max(lo, Number(fromPoints(p - points(line.value)).toPrecision(4))))
  f.value.loud = loud
}
const RANK_COLOUR: Record<FlaskRank, string> = { r1: '#e6c98a', r2: '#b89a68', r3: '#8a7650', rj: '#8a7a6a' }
function setRank (r: FlaskRank, p: number) { f.value.rank = { ...f.value.rank, [r]: p <= -99 ? 0 : Number(fromPoints(p).toPrecision(4)) } }
// Quality per %, in order (Guy 2026-11-30): never under the % before.
function setQ (i: number, p: number) {
  const q = [...f.value.q]
  q[i] = Math.max(1, i ? q[i - 1] : 1, Number(fromPoints(p).toPrecision(4)))
  for (let j = i + 1; j < q.length; j++) q[j] = Math.max(q[j], q[i])
  f.value.q = q
}
function toggleOff (k: string) { f.value.off = f.value.off.includes(k) ? f.value.off.filter(x => x !== k) : [...f.value.off, k] }
const changed = computed(() => JSON.stringify(f.value) !== JSON.stringify(defaultFlaskSet()))
function reset () { Object.assign(f.value, defaultFlaskSet()) }

// A base's rank chip, coloured like the steps it leads to.
const RANK_LOOK = [
  { value: 'r1', label: 'Rank 1', dot: '#5a9cff' },
  { value: 'r2', label: 'Rank 2', dot: '#29d2a0' },
  { value: 'r3', label: 'Rank 3', dot: '#d8d877' },
  { value: 'rj', label: "Don't care", dot: 'var(--w-faint)', hollow: true }
] as const
const RANKS = computed(() => RANK_LOOK.map(r => ({ ...r, desc: `${pointsText(points(f.value.rank[r.value as FlaskRank]))} points.` })))
// The chart: five samples of quality and item level (Guy's F3).
const BANDS = [
  { label: 'Under 20%', title: `Quality under 20%, item level under ${TOP}`, q: 0, i: 0 },
  { label: '20%', title: `Quality 20%, item level under ${TOP}`, q: 20, i: 0 },
  { label: `20% · ${TOP}+`, title: `Quality 20%, item level ${TOP}+`, q: 20, i: TOP },
  { label: `25% · ${TOP}+`, title: `Quality 25%, item level ${TOP}+`, q: 25, i: TOP },
  { label: `30% · ${TOP}+`, title: `Quality 30%, item level ${TOP}+`, q: 30, i: TOP }
]
const MAGIC: Colour = [136, 136, 255, 255]
const rows = computed(() => bases.value.map(name => ({
  name,
  rank: flaskRank(w.value, name),
  steps: BANDS.map(b => flaskStep(w.value, name, b.q, b.i, level.value)),
  // Its score in each band, as Rare gear shows a drop's points.
  pts: BANDS.map(b => Math.round(points(flaskWeight(w.value, name, b.q, b.i))))
})))
function setBaseRank (name: string, v: string) {
  w.value.ranks = { ...w.value.ranks, [name]: v as RankKey }
}
</script>

<style module>
.wrap { flex: 1 1 auto; min-width: 0; padding: 6px var(--w-pad) 8px; display: flex; flex-direction: column; gap: 6px; }
.top { display: flex; align-items: center; gap: 8px; }
.strict { display: inline-flex; align-items: center; gap: 6px; font-size: var(--w-fs-xs); }
.bias { color: var(--w-dim); white-space: nowrap; }
.ib { display: inline-flex; align-items: center; justify-content: center; min-width: 22px; height: 22px; padding: 0 4px; border: 1px solid var(--w-line); border-radius: var(--w-r-sm); background: var(--w-panel-2); color: var(--w-dim); cursor: pointer; font-size: var(--w-fs-xs); }
.ib:hover, .ib:focus-visible { color: var(--w-gold-hi, #e6c98a); border-color: var(--w-accent, #c8a565); outline: none; }
.cards { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1.6fr) minmax(0, 0.8fr); gap: 6px; align-items: start; }
.card { border: 1px solid var(--w-line); border-radius: var(--w-r-sm); background: rgba(0, 0, 0, 0.22); padding-bottom: 2px; }
.head {
  display: flex; align-items: center; gap: 6px; margin: 0 0 2px; padding: 3px 8px;
  font-size: var(--w-fs-xs); font-weight: 400; font-variant: small-caps; color: var(--w-gold-hi, #e6c98a);
  border-bottom: 1px solid var(--w-line); background: linear-gradient(rgba(255, 255, 255, 0.04), transparent);
}
.head > i:first-child { color: var(--w-accent, #c8a565); }
.what { color: var(--w-faint); font-variant: normal; }
.grid { display: grid; gap: 3px; align-items: center; padding: 3px 8px 4px; font-size: var(--w-fs-xs); }
.gh { text-align: center; color: var(--w-faint); }
.gc { display: flex; justify-content: center; padding: 1px 0; border: 1px solid var(--w-line); border-radius: 2px; background: rgba(0, 0, 0, 0.25); color: var(--w-gold-hi, #e6c98a); }
.zero { color: var(--w-faint); }
.isOff { opacity: 0.5; }
.chart { display: flex; flex-direction: column; gap: 2px; padding: 3px 8px 4px; font-size: var(--w-fs-xs); }
.row { display: grid; grid-template-columns: minmax(9rem, 1.3fr) 7.5rem repeat(5, minmax(0, 1fr)); gap: 8px; align-items: center; }
.ch { text-align: center; color: var(--w-faint); }
.name { min-width: 0; display: flex; align-items: center; gap: 6px; color: #8888ff; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.rank { justify-self: start; }
.cell { display: flex; justify-content: center; align-items: center; gap: 4px; min-width: 0; overflow: hidden; }
.cell > :first-child { min-width: 0; overflow: hidden; }
.pts { flex: 0 0 auto; color: var(--w-gold-hi, #e6c98a); font-variant-numeric: tabular-nums; }
.ptsOff { color: var(--w-faint); }
</style>
