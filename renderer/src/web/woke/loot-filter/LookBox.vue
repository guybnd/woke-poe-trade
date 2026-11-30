<template>
  <!-- The look box (Guy 2026-11-30): the palette flag opens it in place.
       Size, the text / edge / ground colours, sound, beam and map icon as
       chips, the label as it was beside the label as it will be, and a reset.
       What it changes follows the rule path: the item, or its section. -->
  <div :class="$style.box" data-look-box>
    <div :class="$style.prev">
      <LabelPreview :text="text" :style-override="base" visibility="Show" :extras="false" :scale="0.6" data-look-box-old />
      <i class="fas fa-arrow-right w-faint" aria-hidden="true" />
      <LabelPreview :text="text" :style-override="shown" visibility="Show" :extras="false" :scale="0.6" data-look-box-new />
      <span class="grow" />
      <span class="w-faint text-xs">{{ scope }}</span>
      <button type="button" class="w-icon-btn" :disabled="!changed" :title="`Back to ${backTo}`" :aria-label="`Look back to ${backTo}`" data-look-box-reset @click="emit('reset')"><i class="fas fa-undo" aria-hidden="true" /></button>
    </div>
    <div :class="$style.line">
      <label :class="$style.lab" title="Text size">
        <i class="fas fa-text-height" aria-hidden="true" />
        <input type="range" min="18" max="45" :value="shown.fontSize ?? DEFAULT_FONT" :class="$style.size" aria-label="Text size" data-look-box-size
          @change="emit('patch', { fontSize: Number(($event.target as HTMLInputElement).value) })">
        <span class="w-num">{{ shown.fontSize ?? DEFAULT_FONT }}</span>
      </label>
      <label v-for="c in COLOURS" :key="c.key" :class="$style.lab" :title="c.title">
        <input type="color" :value="hex(shown[c.key])" :class="$style.swatch" :aria-label="c.title" :data-look-box-colour="c.key"
          @change="emit('patch', { [c.key]: [...rgb(($event.target as HTMLInputElement).value), 255] })">{{ c.short }}
      </label>
    </div>
    <div :class="$style.line">
      <button type="button" :class="[$style.chip, { [$style.on]: !!shown.sound }]" :title="shown.sound ? `Sound: ${soundLabel(shown.sound.id)}` : 'Sound: none'" data-look-box-sound @click="soundMenu">
        <i class="fas fa-volume-up" aria-hidden="true" />{{ shown.sound ? soundLabel(shown.sound.id) : 'None' }}
      </button>
      <button type="button" :class="[$style.chip, { [$style.on]: !!shown.effect }]" :title="shown.effect ? `Beam: ${shown.effect.color}` : 'Beam: none'" data-look-box-beam @click="beamMenu">
        <span v-if="shown.effect" :class="$style.beam" :style="{ background: poeColour(shown.effect.color) }" /><i v-else class="fas fa-ban" aria-hidden="true" />Beam
      </button>
      <button type="button" :class="[$style.chip, { [$style.on]: !!shown.icon }]" :title="shown.icon ? `Map icon: ${shown.icon.color} ${shown.icon.shape}` : 'Map icon: none'" data-look-box-icon @click="iconMenu">
        <span v-if="shown.icon" :style="{ color: poeColour(shown.icon.color) }">{{ shapeGlyph(shown.icon.shape) }}</span><i v-else class="fas fa-ban" aria-hidden="true" />Map icon
      </button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import LabelPreview from './LabelPreview.vue'
import { openMenu } from '../ui'
import { DEFAULT_BG, DEFAULT_FONT, DEFAULT_TEXT } from './edits'
import type { Colour, StylePatch } from './edits'
import { ICON_SHAPES, POE_COLOURS, SOUND_IDS, poeColour, shapeGlyph } from './colours'
import { GAME_SOUND_NAMES, playSound, soundLabel } from './sounds'
import { useActiveFilter } from './active-filter'

const props = defineProps<{
  // The look as it is without your change (its step's, or its section's).
  base: StylePatch
  // Your change on top of it.
  look: StylePatch | undefined
  text: string
  // Who the change is for: "Chaos Orb only", "every item in Orbs".
  scope: string
  backTo: string
  // The look as it will really be, when that isn't just base + look (a
  // section's colour tints its steps rather than replacing them).
  after?: StylePatch
}>()
const emit = defineEmits<{ patch: [p: StylePatch], reset: [] }>()

const shown = computed<StylePatch>(() => props.after ?? { ...props.base, ...props.look })
const changed = computed(() => !!props.look && Object.keys(props.look).length > 0)
const COLOURS = [
  { key: 'text', short: 'Text', title: 'Text colour' },
  { key: 'border', short: 'Edge', title: 'Edge colour' },
  { key: 'background', short: 'Ground', title: 'Ground colour' }
] as const
const DEFAULTS: Record<string, Colour> = { text: DEFAULT_TEXT, border: [0, 0, 0, 0], background: DEFAULT_BG }
const hex = (c: Colour | null | undefined) => '#' + (c ?? DEFAULTS.text).slice(0, 3).map(n => Number(n).toString(16).padStart(2, '0')).join('')
const rgb = (h: string): [number, number, number] => [1, 3, 5].map(i => parseInt(h.slice(i, i + 2), 16)) as [number, number, number]

const active = useActiveFilter()
const at = (e: MouseEvent) => {
  const r = (e.currentTarget as HTMLElement).getBoundingClientRect()
  return { x: r.left, y: r.bottom + 2, from: e.currentTarget as HTMLElement }
}
function soundMenu (e: MouseEvent) {
  const vol = shown.value.sound?.volume ?? 300
  openMenu(at(e), [
    { label: 'None', checked: !shown.value.sound, action: () => { emit('patch', { sound: null }) } },
    ...SOUND_IDS.map(id => ({
      label: `${id}${GAME_SOUND_NAMES[id] ? ` ${GAME_SOUND_NAMES[id]}` : ''}`,
      checked: shown.value.sound?.id === id,
      action: () => {
        emit('patch', { sound: { id, volume: vol } })
        playSound(id, vol, active.value?.config.folder ?? '').catch(() => {})
      }
    }))
  ])
}
function beamMenu (e: MouseEvent) {
  openMenu(at(e), [
    { label: 'None', checked: !shown.value.effect, action: () => { emit('patch', { effect: null }) } },
    ...POE_COLOURS.map(c => ({ label: c, labelStyle: { color: poeColour(c) }, checked: shown.value.effect?.color === c, action: () => { emit('patch', { effect: { color: c, temp: shown.value.effect?.temp ?? false } }) } }))
  ])
}
function iconMenu (e: MouseEvent) {
  const cur = shown.value.icon ?? { size: 1, color: 'White', shape: 'Circle' }
  openMenu(at(e), [
    { label: 'None', checked: !shown.value.icon, action: () => { emit('patch', { icon: null }) } },
    { separator: true, heading: 'Colour' },
    ...POE_COLOURS.map(c => ({ label: c, labelStyle: { color: poeColour(c) }, checked: shown.value.icon?.color === c, action: () => { emit('patch', { icon: { ...cur, color: c } }) } })),
    { separator: true, heading: 'Shape' },
    ...ICON_SHAPES.map(sh => ({ label: `${shapeGlyph(sh)} ${sh}`, checked: shown.value.icon?.shape === sh, action: () => { emit('patch', { icon: { ...cur, shape: sh } }) } }))
  ])
}
</script>

<style module>
.box { display: flex; flex-direction: column; gap: 6px; padding: 6px 8px; border: 1px solid var(--w-gold); border-radius: var(--w-r-sm); background: var(--w-panel-2); }
.prev { display: flex; align-items: center; gap: 8px; }
.line { display: flex; align-items: center; gap: 6px 12px; flex-wrap: wrap; font-size: var(--w-fs-xs); }
.lab { display: inline-flex; align-items: center; gap: 4px; color: var(--w-dim); }
.size { width: 7rem; }
.swatch { width: 20px; height: 18px; padding: 0; border: 1px solid var(--w-line); background: none; cursor: pointer; }
.chip { display: inline-flex; align-items: center; gap: 5px; padding: 1px 7px; border: 1px solid var(--w-line); border-radius: var(--w-r-sm); background: none; color: var(--w-dim); font: inherit; cursor: pointer; }
.chip:hover { color: var(--w-fg); }
.chip.on { border-color: var(--w-gold); color: var(--w-fg); }
.beam { display: inline-block; width: 4px; height: 12px; }
</style>
