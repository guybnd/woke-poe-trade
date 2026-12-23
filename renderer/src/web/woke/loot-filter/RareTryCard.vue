<template>
  <!-- Alt+F on an identified rare, As unidentified (Guy's E, 2026-12-16): the
       base as a drop you set up, its score against the line, the base rank
       (drag the needle or pick a lane), and every part that scores. Trying a
       drop changes nothing; the rank is saved with the filter. -->
  <div v-if="got && drop && tried" :class="$style.wrap" data-rare-try>
    <div :class="$style.answer">
      <LabelPreview :text="got.row.name" :actions="[]" :visibility="tried.step ? 'Show' : 'Hide'" :scale="1.05" data-no-item-tip="the base the player is checking, named in its own price check" />
      <b :class="$style.step" :style="{ color: tried.step ? STEP_CSS[tried.step] : 'var(--w-down, #c46a5a)' }" data-rare-try-step>{{ STEP_SHORT[tried.step] }}</b>
      <span class="grow" />
      <span :class="$style.score">Score <b data-rare-try-pts>{{ pointsText(shownPts) }}</b> · line {{ pointsText(tried.line) }}</span>
    </div>

    <ScoreRuler :pts="shownPts" :line="tried.line" :loud="tried.loud" :step="shownStep" drag @drag="dragTo" @drop="dropAt" />

    <div :class="$style.ranks" role="group" aria-label="Base rank" data-layout-ok-rules="row-wrap" data-layout-ok="seven ranks wrap to a second line in the narrow card (flex-wrap)">
      <span class="text-xs w-dim">Base rank</span>
      <button v-for="r in tried.ranks" :key="r.key" type="button" :class="$style.lane" :aria-pressed="r.key === shownRank" :style="{ '--dot': STEP_CSS[r.step] }"
        :title="`${WEIGHT_LABEL[r.key]}: ${STEP_SHORT[r.step]} (${pointsText(r.pts)})`" :data-rare-try-rank="r.key" @click="setRank(r.key)">{{ WEIGHT_LABEL[r.key] }}</button>
      <button v-if="got.row.was" type="button" :class="$style.reset" :title="`Back to the filter's ${WEIGHT_LABEL[got.row.was]}`" @click="setRank(got.row.was)">↺</button>
    </div>

    <div :class="$style.try" data-no-item-tip="the parts of a drop's score; the base is named in the card title">
      <div class="flex items-center gap-2">
        <span :class="$style.sh">Try a drop</span>
        <span class="grow" />
        <button type="button" :class="$style.reset" title="Every part from the copied item" data-rare-try-reset @click="reset">↺ From this item</button>
      </div>
      <div :class="$style.grid">
        <span class="w-dim">Drop tier</span>
        <span :class="$style.seg" role="group" aria-label="Drop tier">
          <button v-for="t in TIERS" :key="t" type="button" :aria-pressed="drop.tier === t" :data-rare-try-tier="t" @click="set({ tier: t })">{{ tierLabel(t) }}</button>
        </span>
        <span :class="ptsClass(termPts(tierKey))">{{ pointsText(termPts(tierKey)) }}</span>

        <span class="w-dim">Item level</span>
        <span class="flex items-center gap-2">
          <input type="range" :min="ilvl.min" :max="ilvl.max" :value="Math.min(ilvl.max, Math.max(ilvl.min, drop.itemLevel))" :class="$style.range" aria-label="Item level" data-rare-try-ilvl
            @input="set({ itemLevel: Number(($event.target as HTMLInputElement).value) })">
          <b :class="$style.val">{{ drop.itemLevel }}</b>
        </span>
        <span :class="ptsClass(termPts(ilvlKey))">{{ pointsText(termPts(ilvlKey)) }}</span>

        <template v-if="quality">
          <span class="w-dim">Quality</span>
          <span class="flex items-center gap-2">
            <input type="range" min="0" max="30" :value="drop.quality" :class="$style.range" aria-label="Quality" data-rare-try-quality
              @input="set({ quality: Number(($event.target as HTMLInputElement).value) })">
            <b :class="$style.val">{{ drop.quality }}%</b>
          </span>
          <span :class="ptsClass(qualKey ? termPts(qualKey) : 0)">{{ pointsText(qualKey ? termPts(qualKey) : 0) }}</span>
        </template>

        <template v-if="links">
          <span class="w-dim">Links</span>
          <span :class="$style.seg" role="group" aria-label="Links">
            <button v-for="l in LINKS" :key="l" type="button" :aria-pressed="linkBand === l" :data-rare-try-links="l" @click="set({ links: l })">{{ linksLabel(l) }}</button>
          </span>
          <span :class="ptsClass(linkKey ? termPts(linkKey) : 0)">{{ pointsText(linkKey ? termPts(linkKey) : 0) }}</span>
        </template>
      </div>
      <div class="flex flex-wrap gap-1">
        <button v-for="m in marks" :key="m.mark" type="button" :class="[$style.chip, { [$style.off]: hasMark(drop, m.mark) && !tried.counted.has(m.key) }]" :aria-pressed="hasMark(drop, m.mark)"
          :title="hasMark(drop, m.mark) && !tried.counted.has(m.key) ? `${weightLabel(m.key)}: doesn't count here (only the biggest mark counts)` : weightLabel(m.key)"
          :data-rare-try-mark="m.mark" @click="drop = withMark(drop, m.mark, !hasMark(drop, m.mark))">
          {{ m.mark === 'corrupted' ? 'Corrupted' : weightLabel(m.key) }} <b :class="ptsClass(rowPts(w, level, m.key))">{{ pointsText(rowPts(w, level, m.key)) }}</b>
        </button>
      </div>
      <div :class="$style.total">
        <span class="w-faint">Rank {{ pointsText(rowPts(w, level, drop.rank)) }}<span v-if="drop.extra" data-rare-try-extra> · {{ EXTRA_LABEL }} {{ pointsText(drop.extra) }}</span></span>
        <span class="grow" />
        <span>Total <b>{{ pointsText(tried.pts) }}</b> → <b :style="{ color: tried.step ? STEP_CSS[tried.step] : 'var(--w-down, #c46a5a)' }">{{ STEP_SHORT[tried.step] }}</b></span>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, ref, useCssModule, watch } from 'vue'
import LabelPreview from './LabelPreview.vue'
import ScoreRuler from './ScoreRuler.vue'
import type { LootFilterStore } from './store'
import type { LootFilterWidget } from './widget'
import type { ItemFacts } from './item-facts'
import { EXTRA_LABEL, WEIGHT_LABEL, termsOf, weightLabel } from './weights'
import type { RankKey, WeightItem, WeightKey } from './weights'
import { pointsText } from './weight-samples'
import { setWeightRank, weightRow } from './weight-rank'
import { STEP_CSS, STEP_SHORT } from './score-steps'
import { LINKS, TIERS, hasLinks, hasMark, hasQuality, ilvlRange, linksLabel, marksInGame, rowPts, tierLabel, tryDrop, unidDrop, withMark } from './rare-try'

const props = defineProps<{
  store: LootFilterStore
  config: LootFilterWidget
  facts: ItemFacts
}>()

const w = computed(() => props.config.presets.weights)
const level = computed(() => props.store.lineLevel.value)
const got = computed(() => weightRow(props.store, props.config, props.facts, true))
// The drop being tried; its rank always the base's own.
const own = ref<Omit<WeightItem, 'rank'> | null>(null)
function reset () { own.value = got.value ? unidDrop(got.value.it) : null }
watch(() => props.facts, reset, { immediate: true })
const drop = computed<WeightItem | null>({
  get: () => own.value && got.value ? { ...own.value, rank: got.value.row.rank, extra: got.value.row.extra } : null,
  set: v => { own.value = v }
})
function set (p: Partial<WeightItem>) { if (drop.value) drop.value = { ...drop.value, ...p } }
const tried = computed(() => drop.value ? tryDrop(w.value, level.value, drop.value) : null)

const ilvl = ilvlRange()
const quality = hasQuality()
const links = hasLinks()
const marks = marksInGame()
const linkBand = computed(() => { const l = drop.value?.links ?? 0; return l >= 6 ? 6 : l === 5 ? 5 : l === 4 ? 4 : 0 })
// The row each part lands on (termsOf's own picks).
const terms = computed(() => drop.value ? termsOf(drop.value) : [])
const pick = (re: RegExp) => terms.value.find(k => re.test(k))
const tierKey = computed<WeightKey>(() => pick(/^t[1-5]$/) ?? 't1')
const ilvlKey = computed<WeightKey>(() => pick(/^i(68|75|83|86)$/) ?? 'i68')
const qualKey = computed(() => pick(/^q\d+$/))
const linkKey = computed(() => pick(/^l[456]$/))
const termPts = (k: WeightKey) => rowPts(w.value, level.value, k)
const css = useCssModule()
const ptsClass = (p: number) => [css.pts, p > 0.5 ? css.plus : p < -0.5 ? css.minus : css.zero]

// The needle drags through the base ranks, as on the Score card.
const dragRank = ref<RankKey | null>(null)
const shownRank = computed(() => dragRank.value ?? drop.value?.rank ?? null)
const dragged = computed(() => dragRank.value ? tried.value?.ranks.find(r => r.key === dragRank.value) ?? null : null)
const shownPts = computed(() => dragged.value?.pts ?? tried.value?.pts ?? 0)
const shownStep = computed(() => dragged.value?.step ?? tried.value?.step ?? 0)
function dragTo (p: number) {
  let best: RankKey | null = null
  let d = Infinity
  for (const r of tried.value?.ranks ?? []) {
    const e = Math.abs((Number.isFinite(r.pts) ? r.pts : -999) - p)
    if (e < d) { d = e; best = r.key }
  }
  dragRank.value = best
}
function dropAt (p: number | null) {
  if (p != null) dragTo(p)
  const r = dragRank.value
  dragRank.value = null
  if (r && r !== drop.value?.rank) setRank(r)
}
function setRank (r: RankKey) { if (got.value) setWeightRank(props.config, got.value.row, r) }
</script>

<style module>
.wrap { display: flex; flex-direction: column; gap: 8px; }
.answer { display: flex; align-items: center; gap: 8px; }
.step { font-family: var(--w-head); font-size: var(--w-fs-lg); font-weight: 400; white-space: nowrap; }
.score { font-size: var(--w-fs-sm, 13px); white-space: nowrap; color: var(--w-dim); }
.score b { color: var(--w-fg); }
.ranks { display: flex; flex-wrap: wrap; align-items: center; gap: 3px; }
.ranks > span { margin-right: 4px; }
.lane { position: relative; height: 1.6rem; padding: 0 7px 0 16px; font-size: var(--w-fs-xs, 12px); border-radius: var(--w-r-sm); border: 1px solid var(--w-border); background: rgb(0 0 0 / 20%); color: var(--w-text-dim); cursor: pointer; }
.lane::before { content: ''; position: absolute; left: 5px; top: 50%; width: 6px; height: 6px; margin-top: -3px; border-radius: 50%; background: var(--dot); }
.lane:hover { color: var(--w-text); }
.lane[aria-pressed='true'] { border-color: #e0b860; background: rgb(224 184 96 / 16%); color: #f3d48a; }
.reset { border: 0; background: none; padding: 0 4px; font: inherit; font-size: var(--w-fs-xs); color: #f3d48a; cursor: pointer; }
.try { display: flex; flex-direction: column; gap: 8px; padding: 8px 10px; border: 1px solid var(--w-line); border-radius: var(--w-r-sm); background: var(--w-panel-2); }
.sh { font-size: var(--w-fs-xs); letter-spacing: .08em; text-transform: uppercase; color: var(--w-faint); }
.grid { display: grid; grid-template-columns: 5.5rem minmax(0, 1fr) 2.8rem; align-items: center; gap: 6px 8px; font-size: var(--w-fs-sm, 13px); }
.seg { display: flex; gap: 3px; }
.seg button { flex: 1; height: 1.6rem; padding: 0 4px; font-size: var(--w-fs-xs); border-radius: var(--w-r-sm); border: 1px solid var(--w-border); background: transparent; color: var(--w-text-dim); cursor: pointer; }
.seg button[aria-pressed='true'] { border-color: #e0b860; background: rgb(224 184 96 / 16%); color: #f3d48a; }
.range { flex: 1; min-width: 4rem; accent-color: var(--w-accent); }
.val { min-width: 2.4em; color: var(--w-fg); font-weight: 400; font-variant-numeric: tabular-nums; }
.chip { display: inline-flex; align-items: center; gap: 5px; height: 1.7rem; padding: 0 9px; border-radius: 0.85rem; border: 1px solid var(--w-border); background: transparent; color: var(--w-text-dim); font-size: var(--w-fs-xs); cursor: pointer; }
.chip[aria-pressed='true'] { border-color: #e0b860; background: rgb(224 184 96 / 16%); color: #f3d48a; }
.chip.off { opacity: .55; }
.chip.off b { text-decoration: line-through; }
.total { display: flex; align-items: center; gap: 6px; border-top: 1px dashed var(--w-line); padding-top: 6px; font-size: var(--w-fs-sm, 13px); }
.pts { font-variant-numeric: tabular-nums; text-align: right; font-size: var(--w-fs-xs); font-weight: 600; }
.plus { color: #8fd18a; }
.minus { color: #e08a8a; }
.zero { color: var(--w-faint); }
</style>
