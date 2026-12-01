<template>
  <!-- Map mods' Trials tab in PoE 2 (Guy's pick, 2026-12-01): your own danger
       rating for each Trial of Chaos modifier and Sekhemas affliction, like
       the Waystones tab's mod ratings. Ctrl+Space's trial cards use them
       (search/poe2/trials.ts). Unrated rows show the computed rating. -->
  <div :class="$style.trials" data-testid="poe2-trials">
    <div :class="$style.tools">
      <WField v-model="search" type="search" icon="fas fa-search" placeholder="Find a trial modifier or affliction" class="flex-1" />
    </div>
    <div :class="$style.list" class="w-scroll" data-no-item-tip="Trial modifier and affliction names, not items">
      <WEmpty v-if="!file" icon="fas fa-spinner">Loading the trial modifiers…</WEmpty>
      <template v-else>
        <div :class="$style.groupHead">Trial of Chaos · {{ chaosRows.length }}</div>
        <div v-for="r in chaosRows" :key="r.key" :class="$style.row" data-poe2-trial-chaos :data-trial-key="r.key">
          <span v-if="r.wager" :class="$style.wager" title="A wager trades rewards for danger: nothing to rate">Trade-off</span>
          <span v-else :class="$style.chips">
            <button v-for="x in TRIAL_RATINGS" :key="x" type="button" class="w-rate" :class="r.rating === x && CHIP_CLASS[x]"
              :data-trial-rate="x" :aria-pressed="r.rating === x" :title="chipTitle(r, x)"
              @click="rate(r, x)">{{ x }}</button>
          </span>
          <span v-mod-tip="r.tip" :class="$style.mod" class="flex-1 min-w-0">
            <span :class="$style.name">{{ r.name }}</span>
            <span class="w-trunc" :class="{ 'w-dim': !r.own }">{{ r.line }}</span>
          </span>
        </div>
        <WEmpty v-if="!chaosRows.length" icon="fas fa-search">No Trial of Chaos modifier matches.</WEmpty>

        <div :class="$style.groupHead">Trial of the Sekhemas · {{ sekhemasRows.length }}</div>
        <div v-for="r in sekhemasRows" :key="r.key" :class="$style.row" data-poe2-trial-sekhemas :data-trial-key="r.key">
          <span :class="$style.chips">
            <button v-for="x in TRIAL_RATINGS" :key="x" type="button" class="w-rate" :class="r.rating === x && CHIP_CLASS[x]"
              :data-trial-rate="x" :aria-pressed="r.rating === x" :title="chipTitle(r, x)"
              @click="rate(r, x)">{{ x }}</button>
          </span>
          <span v-mod-tip="r.tip" :class="$style.mod" class="flex-1 min-w-0">
            <span :class="$style.name">{{ r.name }}</span>
            <span class="w-trunc" :class="{ 'w-dim': !r.own }">{{ r.line }}</span>
          </span>
          <span :class="$style.tag">{{ r.major ? 'Major' : 'Minor' }}</span>
        </div>
        <WEmpty v-if="!sekhemasRows.length" icon="fas fa-search">No affliction matches.</WEmpty>
      </template>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, shallowRef } from 'vue'
import { WEmpty, WField } from '../../ui'
import { vModTip } from '../../ui/tooltip/mod-line-tip'
import type { ModLine } from '../../ui/tooltip/mod-line-tip'
import {
  TRIAL_RATINGS, afflictionDanger, chaosDanger, chaosFamilies, chaosKey, isWager, sekhemasKey,
  topTier, trialRatingOf, uniqueAfflictions, withTrialRating
} from '../../search/poe2/trials-guide'
import type { Danger, TrialRating, TrialsFile } from '../../search/poe2/trials-guide'
import type { Poe2MapModsState } from './state'

const props = defineProps<{ state: Poe2MapModsState }>()

// The same file Ctrl+Space's trial guide reads.
const file = shallowRef<TrialsFile | null>(null)
fetch(`${import.meta.env.BASE_URL}data/poe2/trials.json`)
  .then(r => { if (!r.ok) throw new Error(`HTTP ${r.status}`); return r.json() as Promise<TrialsFile> })
  .then(f => { file.value = f })
  .catch(e => { console.warn('[map-mods] PoE 2 trials.json', e) })

const CHIP_CLASS: Record<TrialRating, string> = { Mild: 'w-rate--good', Care: 'w-rate--warn', Deadly: 'w-rate--deadly' }

interface Row {
  key: string
  name: string
  line: string
  // The computed rating, and the one shown (the player's when they set one).
  computed: Danger
  rating: Danger
  own: boolean
  wager?: boolean
  major?: boolean
  tip: ModLine
}

const oneLine = (t: string) => t.replace(/\n/g, ' · ')
const search = shallowRef('')
const matches = (r: Row) => {
  const q = search.value.trim().toLowerCase()
  return !q || `${r.name} ${r.line}`.toLowerCase().includes(q)
}
const ratingOf = computed(() => trialRatingOf(props.state.trials.ratings))

function rowFor (key: string, computedRating: Danger): Pick<Row, 'computed' | 'rating' | 'own'> {
  const own = computedRating === 'Trade-off' ? undefined : ratingOf.value(key)
  return { computed: computedRating, rating: own ?? computedRating, own: !!own }
}

const chaosRows = computed<Row[]>(() => {
  if (!file.value) return []
  return chaosFamilies(file.value.chaos).map((f): Row => {
    const top = f.tiers[f.tiers.length - 1]
    const key = chaosKey(f.family)
    return {
      key,
      name: f.family,
      line: oneLine(top.text),
      wager: isWager(f.family),
      ...rowFor(key, chaosDanger(top, topTier(f))),
      tip: {
        head: 'Trial of Chaos modifier',
        text: f.tiers.map(t => `${t.name}: ${oneLine(t.text)}`),
        notes: [isWager(f.family) ? 'A wager: more rewards for more danger' : `${f.tiers.length} tier${f.tiers.length === 1 ? '' : 's'}, rated at the top one`]
      }
    }
  }).filter(matches)
})

const sekhemasRows = computed<Row[]>(() => {
  if (!file.value) return []
  const list = uniqueAfflictions(file.value.afflictions)
  const names = [...new Set(list.map(a => a.name))]
  return names.map((name): Row => {
    const same = list.filter(a => a.name === name)
    const major = same.some(a => a.major)
    const texts = [...new Set(same.map(a => oneLine(a.text)))]
    const key = sekhemasKey(name)
    return {
      key,
      name,
      line: texts.join(' / '),
      major,
      ...rowFor(key, afflictionDanger({ name, major })),
      tip: { head: `${major ? 'Major' : 'Minor'} affliction`, text: texts }
    }
  }).filter(matches)
})

function chipTitle (r: Row, x: TrialRating): string {
  if (r.rating === x) return r.own ? `${x}: your rating. Click ${r.computed} to go back to the default` : `${x}: the default rating`
  return x === r.computed ? `${x}: back to the default` : `Rate it ${x}`
}

function rate (r: Row, x: TrialRating) {
  const s = props.state.trials
  s.ratings = withTrialRating(s.ratings, r.key, x, r.computed)
}
</script>

<style module>
.trials { display: flex; flex-direction: column; flex: 1; min-height: 0; min-width: 0; }
.tools { display: flex; align-items: center; gap: 8px; padding: 8px var(--w-pad); border-bottom: 1px solid var(--w-line); }
.list { flex: 1; min-height: 0; }
.groupHead { padding: 6px var(--w-pad) 3px; font-size: var(--w-fs-xs); font-weight: 600; color: var(--w-dim); }
.row {
  display: flex; align-items: center; gap: 8px; padding: 3px var(--w-pad); font-size: var(--w-fs-md);
  border-bottom: 1px solid var(--w-line-soft); content-visibility: auto; contain-intrinsic-size: auto 30px;
}
.chips { display: inline-flex; gap: 2px; flex: none; }
.chips :global(.w-rate) { width: 3.8em; }
.wager {
  flex: none; display: inline-block; width: calc(3 * 3.8em + 4px); text-align: center; font-size: var(--w-fs-xs); line-height: 1.5;
  border: 1px solid var(--w-line); border-radius: var(--w-r-sm); color: var(--w-dim);
}
.mod { display: flex; align-items: baseline; gap: 8px; }
.name { flex: none; font-weight: 600; color: #b4b4ff; }
.tag { font-size: var(--w-fs-xs); color: var(--w-faint); flex: none; }
</style>
