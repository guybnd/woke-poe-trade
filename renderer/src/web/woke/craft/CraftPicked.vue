<template>
  <!-- The held currency's box, always there and always the same height, so nothing
       under it moves when you pick another (Guy, 24 Dec, layout A): the orb, its
       price and Use; its grades and omens; one short text. What it does to the item
       is on the right. -->
  <div :class="[$style.slot, tall && $style.tall]" data-craft-slot :data-craft-picked="action && outcome ? '' : undefined">
    <div v-if="!action || !outcome" :class="$style.none" class="w-dim" data-craft-slot-none>
      <span>Nothing held</span>
      <span :class="css.small">Pick a currency on the left to see what it does</span>
    </div>
    <template v-else>
      <div :class="$style.top">
        <WIcon :item="action.name" size="lg" title="" />
        <span v-item-tip="{ name: action.name }" data-tip-while-quiet :class="$style.name" class="w-trunc">{{ action.name }}</span>
        <i v-if="outcome.notes.length" :class="[css.help, $style.keep]" :title="outcome.notes.join('\n')" data-craft-notes>?</i>
        <span class="grow" />
        <WPrice :class="$style.keep" :chaos="chaos" :unit="action.name === 'Divine Orb' ? 'chaos' : 'auto'" />
        <button v-if="action.op !== 'forgemark'" class="w-btn w-btn--primary" :class="$style.keep" :disabled="!canUse" data-craft-use @mouseenter="emit('hoverUse', true)" @mouseleave="emit('hoverUse', false)" @click="emit('use')">Use</button>
      </div>
      <!-- Omens keep their tooltips while a currency is held: you pick them with it in hand. -->
      <div v-if="tall" :class="$style.picks" data-tip-while-quiet>
        <span v-if="grades.length > 1" :class="$style.grades">
          <button
            v-for="g in grades" :key="g.id"
            :class="[$style.grade, { [$style.gradeOn]: action.id === g.id, [$style.gradeEmpty]: g.empty }]"
            :title="g.empty ? `${g.title}: nothing on this item level fits it` : g.title"
            :data-craft-grade="g.id"
            @click="action.id !== g.id && emit('grade', g.id)">{{ g.short }}</button>
        </span>
        <span v-if="action.minLevel" :class="[css.chip, css.badge, $style.keep, $style.lvl]" style="--tone: var(--w-accent)">lvl {{ action.minLevel }}+</span>
        <button
          v-for="o in omens" :key="o.name"
          v-item-tip="{ name: o.name }"
          :class="[$style.omen, on.includes(o.name) && [css.on, $style.omenOn]]"
          :data-craft-omen="o.name"
          @click="emit('omen', o.name)">
          <WIcon :item="o.name" size="md" :fallback="'fas fa-eye'" title="" />
        </button>
      </div>
      <!-- Three lines at most; the whole text on hover. -->
      <div :class="$style.text" :title="fullText" data-craft-slot-text>
        <span v-if="outcome.ok && outcome.says.length" :class="[css.chip, css.badge, $style.says]" style="--tone: var(--w-gold, #d9b25a)" data-craft-says>{{ outcome.says.join(', ') }}</span>
        <!-- A full item shows as red pips; the reason is their tooltip. -->
        <span v-if="!outcome.ok && slotsFull" :class="$style.full" :title="outcome.why" data-craft-why>
          <span v-for="s in SIDES" :key="s" :class="[css.pips, slots[s].full && css.pipsFull]"><span :class="$style.pipSide">{{ s === 'prefix' ? 'P' : 'S' }}</span><b v-for="n in slots[s].limit" :key="n" :class="n > slots[s].used && css.pipEmpty" /></span>
          <span class="w-down">full</span>
        </span>
        <span v-else-if="!outcome.ok" class="w-down" data-craft-why>{{ outcome.why }}</span>
        <span v-else-if="gradeWarn" class="w-down" data-craft-grade-warn>{{ gradeWarn }}</span>
        <span v-else-if="action.vial" class="w-dim" data-craft-blood-hint>{{ vialHint }}</span>
        <span v-else-if="action.op === 'forgemark'" class="w-dim" data-craft-use-hint>Click a modifier on the item</span>
        <span v-else-if="!active.length && !forced.length" class="w-dim">{{ action.text }}</span>
        <!-- What it always adds, said even when it can't go on now. -->
        <span v-if="forced.length" class="block" data-craft-forced><span v-for="(a, i) in forced" :key="a.side + a.text" :data-craft-forced-alt="forced.length > 1 ? '' : undefined"><span class="w-dim">{{ i ? ' or ' : forced.length > 1 ? 'Adds one: ' : 'Guaranteed ' }}{{ a.side }}:</span> <CraftText :text="a.text" /></span></span>
        <span v-for="o in active" :key="o.name" class="w-accent block">{{ o.text }}</span>
      </div>
    </template>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { WIcon, WPrice, vItemTip } from '../ui'
import CraftText from './CraftText.vue'
import type { CraftAction, CraftOmen } from './actions'
import { addsOf, emotionAdds, type Outcome, type SlotUse } from './engine'
import { SIDES } from './focus'
import { sidesOf, type Gen } from './pool'
import type { RailOrb } from './rail'
import type { SimItem } from './sim'
import css from './craft-lists.module.css'

const props = defineProps<{
  /** null: nothing held. */
  action: CraftAction | null
  outcome: Outcome | null
  item: SimItem
  slots: Record<Gen, SlotUse>
  /** The held orb's grades (one or none: no chips). */
  grades: RailOrb['grades']
  /** The omens that change it, and the names of those on. */
  omens: CraftOmen[]
  on: string[]
  chaos: number | null
  canUse: boolean
  /** How many Bloodforged suffixes the held vial can become. */
  bloodforged: number
  /** Room for a row of grades and omens: PoE 2 has them, PoE 1 never does. */
  tall: boolean
}>()
const emit = defineEmits<{ grade: [string], omen: [string], use: [], hoverUse: [boolean] }>()

const active = computed(() => props.omens.filter(o => props.on.includes(o.name)))
// The press can't go on because no slot is free: the pips say it.
const slotsFull = computed(() => /no free|full/i.test(props.outcome?.why ?? '') && SIDES.some(s => props.slots[s].full))
// A Greater or Perfect orb on a low item: how much is left for it to roll.
const gradeWarn = computed(() => {
  const o = props.outcome
  // Only for one that rolls a mod now: a bone or a vial adds from a list of its own.
  const { op, minLevel, vial } = o?.action ?? {}
  if (!o?.ok || !minLevel || vial || !op || !['add', 'swap', 'reroll', 'forgemark'].includes(op) || (op === 'forgemark' && o.action.mark !== 'forge')) return ''
  const n = addsOf(o).length
  if (n > 6) return ''
  const level = props.item.itemLevel
  return n
    ? `Only ${n} modifier${n === 1 ? '' : 's'} on an item level ${level} item reach this orb's level ${o.action.minLevel}.`
    : `Nothing on an item level ${level} item reaches this orb's level ${o.action.minLevel}: pick a lower grade.`
})
// What an essence, alloy or emotion always adds. A Liquid Emotion with two mods: the ones it can
// add now, each with its own side (all of them when none fits: the box still says what it adds).
const forced = computed(() => {
  const f = props.outcome?.forced
  if (!f) return []
  const text = (t: string) => t.replace(/\n/g, ' / ')
  if (!f.emotion?.alts?.length) return [{ side: sidesOf(f).join(' or '), text: text(f.text) }]
  const fit = emotionAdds(props.item, f)
  return (fit.length ? fit : [f, ...f.emotion.alts]).map(a => ({ side: a.gen as string, text: text(a.text) }))
})
const vialHint = computed(() => `Click a modifier on the item: it becomes one of ${props.bloodforged} Bloodforged suffixes, lit under Suffixes.`)
const fullText = computed(() => {
  const o = props.outcome
  const main = !o ? '' : o.ok ? gradeWarn.value || (o.action.vial ? vialHint.value : '') : o.why
  return [main, ...forced.value.map(a => `${a.side}: ${a.text}`), ...active.value.map(x => x.text)].filter(Boolean).join('\n') || undefined
})
</script>

<style module>
.slot { container-type: inline-size; display: grid; grid-template-rows: 34px 4.05em; gap: var(--w-s1); font-size: var(--w-fs-sm); border: 1px solid var(--w-frame, var(--w-border)); border-radius: var(--w-r-md); padding: var(--w-s2); background: linear-gradient(180deg, rgba(226, 187, 94, 0.07), rgba(0, 0, 0, 0.25)); }
.tall { grid-template-rows: 34px 28px 4.05em; }
.none { grid-row: 1 / -1; display: flex; flex-direction: column; align-items: center; justify-content: center; text-align: center; }
.top { display: flex; gap: var(--w-s2); align-items: center; min-width: 0; }
.top :global(img) { max-height: 34px; }
.name { font-size: var(--w-fs-md); font-weight: 600; min-width: 0; }
.keep { flex: none; }
.picks { display: flex; align-items: center; gap: var(--w-s1); min-width: 0; overflow-x: auto; scrollbar-width: none; }
.grades { display: inline-flex; gap: 2px; flex: none; margin-right: var(--w-s1); }
.grade { min-width: 24px; height: 24px; padding: 0 4px; font-family: var(--w-head); font-size: var(--w-fs-sm); line-height: 1; border: 1px solid var(--w-chip-line, var(--w-border)); border-radius: 2px; color: var(--w-text-dim); }
.gradeEmpty { opacity: 0.35; text-decoration: line-through; }
.gradeOn { border-color: var(--w-accent); color: var(--w-text); background: var(--w-chip-on, rgba(255, 255, 255, 0.08)); }
.omen { width: 28px; min-width: 18px; height: 28px; flex: 0 1 auto; display: flex; align-items: center; justify-content: center; overflow: hidden; border: 1px solid var(--w-chip-line, var(--w-border)); border-radius: var(--w-r-sm); opacity: 0.6; }
/* Dragged narrow, every omen stays in the row: they shrink, and the level (it's in the text and the grade's hover) goes. */
.omen img { width: 24px; max-width: 100%; height: 24px; object-fit: contain; }
@container (max-width: 19rem) { .lvl { display: none; } }
.omen:hover { opacity: 1; }
/* After .omen: the shared .on alone loses to its dimming and its frame. */
.omenOn { opacity: 1; border-color: var(--w-frame-lit, var(--w-accent)); }
.text { line-height: 1.35; overflow: hidden; overflow-wrap: anywhere; }
.says { display: inline-block; margin-right: var(--w-s1); }
.full { display: inline-flex; align-items: center; gap: var(--w-s2); }
.pipSide { font-size: var(--w-fs-xs); color: var(--w-text-dim); margin-right: 2px; }
</style>
