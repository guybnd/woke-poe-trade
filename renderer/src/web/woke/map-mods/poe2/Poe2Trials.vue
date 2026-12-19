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
      <MapLoadState v-if="!file" :failed="failed" what="the trial modifiers" :data-testid="failed ? 'poe2-trials-failed' : undefined" @retry="load" />
      <template v-else>
        <div :class="$style.groupHead">Trial of Chaos · {{ chaosRows.length }}</div>
        <div v-for="r in chaosRows" :key="r.key" :class="$style.row" data-poe2-trial-chaos :data-trial-key="r.key">
          <span v-if="r.wager" :class="$style.wager" title="A wager trades rewards for danger: nothing to rate">Trade-off</span>
          <button v-else type="button" class="w-rate" :class="[CHIP_CLASS[r.rating as TrialRating], $style.chip, { [$style.own]: r.own }]"
            :data-trial-rate="r.rating" :data-trial-own="r.own ? '' : undefined" :title="chipTitle(r)"
            :aria-label="`Rating: ${r.rating}${r.own ? ', yours' : ', the default'}. Click for ${nextOf(r)}`"
            @click="rate(r, nextOf(r))" @contextmenu.stop.prevent="pickMenu($event, r)">{{ r.rating }}</button>
          <span v-mod-tip="r.tip" :class="$style.mod" class="flex-1 min-w-0">
            <span :class="$style.name">{{ r.name }}</span>
            <span class="w-trunc" :class="{ 'w-dim': !r.own }">{{ r.line }}</span>
          </span>
        </div>
        <WEmpty v-if="!chaosRows.length" icon="fas fa-search">No Trial of Chaos modifier matches.</WEmpty>

        <div :class="$style.groupHead">Trial of the Sekhemas · {{ sekhemasRows.length }}</div>
        <div v-for="r in sekhemasRows" :key="r.key" :class="$style.row" data-poe2-trial-sekhemas :data-trial-key="r.key">
          <button type="button" class="w-rate" :class="[CHIP_CLASS[r.rating as TrialRating], $style.chip, { [$style.own]: r.own }]"
            :data-trial-rate="r.rating" :data-trial-own="r.own ? '' : undefined" :title="chipTitle(r)"
            :aria-label="`Rating: ${r.rating}${r.own ? ', yours' : ', the default'}. Click for ${nextOf(r)}`"
            @click="rate(r, nextOf(r))" @contextmenu.stop.prevent="pickMenu($event, r)">{{ r.rating }}</button>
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
import type { Danger, TrialRating } from '../../search/poe2/trials-guide'
import { loadTrialsFile, trialsFile as file } from '../../search/poe2/trials-data'
import type { Poe2MapModsState } from './state'
import MapLoadState from '../MapLoadState.vue'
import { openMenu } from '../../ui/layer'

const props = defineProps<{ state: Poe2MapModsState }>()

// The same file, and the same one read, as Ctrl+Space's trial guide. A failed
// read says so, and is tried again on Try again or the next time the tab opens.
const failed = shallowRef(false)
function load () {
  if (file.value) return
  failed.value = false
  loadTrialsFile().catch(e => { console.warn('[map-mods] PoE 2 trials.json', e); failed.value = true })
}
load()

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

// One chip per row, like every other Map mods tab (Guy's pick A, map mods
// polish 2026-12-19): click steps Mild, Care, Deadly; right-click picks one or
// goes back to the default. Your own rating carries a gold corner mark.
function nextOf (r: Row): TrialRating {
  const i = TRIAL_RATINGS.indexOf(r.rating as TrialRating)
  return TRIAL_RATINGS[(i + 1) % TRIAL_RATINGS.length]
}
function chipTitle (r: Row): string {
  const how = 'Click for the next: Mild, Care, Deadly; right-click to pick'
  if (r.own) return `${r.rating}: your rating, on every tier (the default is ${r.computed}). ${how}, or go back to the default`
  return `${r.rating}: the default rating, at the top tier. ${how}; a pick holds on every tier`
}
function pickMenu (e: MouseEvent, r: Row) {
  openMenu(e, [
    ...TRIAL_RATINGS.map(x => ({
      label: x,
      icon: r.own && r.rating === x ? 'fas fa-check' : undefined,
      action: () => { if (!(r.own && r.rating === x)) rate(r, x) }
    })),
    {
      label: `Default (${r.computed})`,
      icon: r.own ? undefined : 'fas fa-check',
      action: () => { if (r.own) rate(r, r.rating as TrialRating) }
    }
  ])
}

// Saved even when it's the default (that's the top tier's rating; a saved one
// covers every tier). Picking your own rating again clears it.
function rate (r: Row, x: TrialRating) {
  const s = props.state.trials
  s.ratings = withTrialRating(s.ratings, r.key, x)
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
.chip { width: 4.4em; position: relative; }
.own::after {
  content: ''; position: absolute; top: -1px; right: -1px;
  border-top: 6px solid var(--w-gold-hi, var(--w-accent)); border-left: 6px solid transparent;
}
.wager {
  flex: none; display: inline-block; width: 4.4em; text-align: center; font-size: var(--w-fs-xs); line-height: 1.5;
  border: 1px solid var(--w-line); border-radius: var(--w-r-sm); color: var(--w-dim);
}
.mod { display: flex; align-items: baseline; gap: 8px; }
.name { flex: none; font-weight: 600; color: #b4b4ff; }
.tag { font-size: var(--w-fs-xs); color: var(--w-faint); flex: none; }
</style>
