<template>
  <!-- What the held currency does to this item, or why it can't: a full item shows
       as red pips, equal outcomes as one strip and their list. -->
  <div v-if="omens.length" :class="css.small">
    <span v-for="o in omens" :key="o.name" class="w-accent block">{{ o.text }}</span>
  </div>
  <div v-if="!outcome.ok && slotsFull" :class="[css.small, $style.fullRow]" :title="outcome.why" data-craft-why>
    <span v-for="s in SIDES" :key="s" :class="[css.pips, slots[s].full && css.pipsFull]"><span :class="$style.pipSide">{{ s === 'prefix' ? 'P' : 'S' }}</span><b v-for="n in slots[s].limit" :key="n" :class="n > slots[s].used && css.pipEmpty" /></span>
    <span class="w-down">full</span>
  </div>
  <div v-else-if="!outcome.ok" class="w-down" :class="css.small" data-craft-why>{{ outcome.why }}</div>
  <div v-if="corrupting && outcome.ok" :class="$style.oddsStrip" data-craft-odds-strip>
    <span v-for="o in corrupting.outcomes" :key="o.id" :style="{ flex: 1, background: OUTCOME_TONE[o.id] ?? '#8a8070' }" :title="`${o.label}: ${pct(corrupting.each)}`" @mouseenter="emit('hover', o.id)" @mouseleave="emit('hover', null)">{{ OUTCOME_WORD[o.id] ?? o.label }}</span>
  </div>
  <div v-else-if="gradeWarn" class="w-down" :class="css.small" data-craft-grade-warn>{{ gradeWarn }}</div>
  <div v-if="outcome.forced?.emotion?.alts?.length" :class="css.small" data-craft-forced>
    <span class="w-dim">Adds one of:</span>
    <span v-for="a in forcedAdds" :key="a.gen + a.text" class="block" data-craft-forced-alt><span class="w-dim">{{ a.gen }}:</span> <CraftText :text="a.text.replace(/\n/g, ' / ')" /></span>
  </div>
  <div v-else-if="outcome.forced" :class="css.small" data-craft-forced>
    <span class="w-dim">Guaranteed {{ sidesOf(outcome.forced).join(' or ') }}:</span> <CraftText :text="outcome.forced.text.replace(/\n/g, ' / ')" />
  </div>
  <!-- The held orb's own list sits under it (Guy, 17 Dec, pick A). -->
  <section v-if="corrupting" :class="[css.group, $style.heldList]" data-craft-outcomes>
    <div :class="css.groupHead" style="--tone: var(--w-mod-corrupted)"><span :class="css.fold" /><b>{{ corrupting.badge }} outcomes</b><span :class="css.count">{{ corrupting.outcomes.length }}</span><span :class="css.headNote" data-craft-each>each {{ pct(corrupting.each) }} <i :class="css.help" :title="corrupting.why">?</i></span></div>
    <CraftOutcomes :outcomes="corrupting.outcomes" :badge="corrupting.badge" :is-open="isOpen" :lit="lit" @toggle="id => emit('toggle', id)" @hover="id => emit('hover', id)" />
  </section>
  <div v-if="outcome.action.vial" class="w-dim" :class="css.small" data-craft-blood-hint>Becomes one of {{ bloodforged }} Bloodforged suffixes: lit under Suffixes.</div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import CraftOutcomes from './CraftOutcomes.vue'
import CraftText from './CraftText.vue'
import type { CraftOmen } from './actions'
import { OUTCOME_TONE, OUTCOME_WORD, type HeldCorrupting } from './corrupting'
import { addsOf, emotionAdds, type Outcome, type SlotUse } from './engine'
import { SIDES } from './focus'
import { sidesOf, type EssenceMod, type Gen } from './pool'
import { pct, type SimItem } from './sim'
import css from './craft-lists.module.css'

const props = defineProps<{
  item: SimItem
  outcome: Outcome
  /** The omens on that change it. */
  omens: CraftOmen[]
  slots: Record<Gen, SlotUse>
  /** What it can do, for a corrupting currency. */
  corrupting: HeldCorrupting | null
  /** The outcome hovered, and which outcomes' lists are open. */
  lit: string | null
  isOpen: (id: string) => boolean
  /** How many Bloodforged suffixes the held vial can become. */
  bloodforged: number
}>()
const emit = defineEmits<{ toggle: [string], hover: [string | null] }>()

// The press can't go on because no slot is free: the pips say it.
const slotsFull = computed(() => /no free|full/i.test(props.outcome.why ?? '') && SIDES.some(s => props.slots[s].full))
// A Greater or Perfect orb on a low item: how much is left for it to roll.
const gradeWarn = computed(() => {
  const { action: { minLevel }, ok } = props.outcome
  if (!minLevel || !ok) return ''
  const n = addsOf(props.outcome).length
  if (n > 6) return ''
  const level = props.item.itemLevel
  return n
    ? `Only ${n} modifier${n === 1 ? '' : 's'} on an item level ${level} item reach this orb's level ${minLevel}.`
    : `Nothing on an item level ${level} item reaches this orb's level ${minLevel}: pick a lower grade.`
})
// A Liquid Emotion with two mods: the ones it can add now, each with its own
// side (all of them when none fits, so the card still says what it adds).
const forcedAdds = computed<EssenceMod[]>(() => {
  const f = props.outcome.forced
  if (!f?.emotion?.alts?.length) return []
  const fit = emotionAdds(props.item, f)
  return fit.length ? fit : [f, ...f.emotion.alts]
})
</script>

<style module>
.heldList { border-top: 1px solid rgba(255, 255, 255, 0.06); margin-top: var(--w-s1); }
.fullRow { display: flex; align-items: center; gap: var(--w-s2); }
.oddsStrip { display: flex; height: 18px; border: 1px solid var(--w-frame, var(--w-border)); border-radius: 2px; overflow: hidden; font-size: var(--w-fs-xs); }
.oddsStrip > span { min-width: 0; display: flex; align-items: center; justify-content: center; color: #1a1410; font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; cursor: default; }
.oddsStrip > span + span { border-left: 1px solid rgba(0, 0, 0, 0.5); }
.pipSide { font-size: var(--w-fs-xs); color: var(--w-text-dim); margin-right: 2px; }
</style>
