<template>
  <!-- A look swatch: the text is a sample of what the rule catches. A row that is one item puts the item tooltip around it. -->
  <span :class="$style.wrap" data-label-preview data-no-item-tip="a filter label's look; its text is a sample, the row around it carries the item">
    <span data-layout-ok-rules="tiny-text" data-layout-ok="a filter label at the size the filter gives it in game" :class="[$style.label, { [$style.hidden]: visibility === 'Hide' }]" :style="labelStyle">{{ text }}</span>
    <span v-if="extras && visibility !== 'Hide'" :class="$style.extras">
      <span v-if="style.effect" :title="`Beam: ${style.effect.color}${style.effect.temp ? ' (temporary)' : ''}`" :class="$style.beam" :style="{ background: poeColour(style.effect.color) }" />
      <span v-if="style.icon" :title="`Minimap: ${style.icon.color} ${style.icon.shape}`" :style="{ color: poeColour(style.icon.color) }">{{ shapeGlyph(style.icon.shape) }}</span>
      <span v-if="style.sound && !canPreview(style.sound.id)" :title="`${soundLabel(style.sound.id)}, volume ${style.sound.volume}`" class="w-dim">
        <i :class="isCustomSound(style.sound.id) ? 'fas fa-music' : 'fas fa-volume-up'" /><template v-if="!isCustomSound(style.sound.id)"> {{ style.sound.id }}</template>
      </span>
      <!-- Inside a row that is itself a button, a control of its own would be
           hidden from screen readers: there it is a click target only. -->
      <span v-else-if="style.sound" ref="soundEl" :role="inButton ? undefined : 'button'" :tabindex="inButton ? undefined : 0" :class="[$style.sound, 'w-dim']" data-label-sound
        :title="`${soundLabel(style.sound.id)}, volume ${style.sound.volume} (click to play)`" :aria-label="inButton ? undefined : `Play ${soundLabel(style.sound.id)}`"
        @click.stop.prevent="play" @keydown.enter.stop.prevent="play" @keydown.space.stop.prevent="play">
        <i :class="isCustomSound(style.sound.id) ? 'fas fa-music' : 'fas fa-volume-up'" /><template v-if="!isCustomSound(style.sound.id)"> {{ style.sound.id }}</template>
      </span>
    </span>
  </span>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import type { FilterAction } from './parse'
import { DEFAULT_BG, DEFAULT_FONT, DEFAULT_TEXT, readStyle } from './edits'
import type { Colour, StylePatch } from './edits'
import { cssColour as css } from './label-style'
import { poeColour, shapeGlyph } from './colours'
import { canPreview, isCustomSound, playSound, soundLabel } from './sounds'
import { useActiveFilter } from './active-filter'
import { toast } from '../ui'

const props = withDefaults(defineProps<{
  text: string
  actions?: FilterAction[]
  styleOverride?: StylePatch
  visibility?: 'Show' | 'Hide' | 'Minimal'
  extras?: boolean
  // Scale: 1 for list rows, larger for the main preview.
  scale?: number
  // The game's colour for the item when no rule sets one (rarity, class).
  defaultText?: Colour
}>(), { actions: () => [], styleOverride: undefined, visibility: 'Show', extras: true, scale: 1, defaultText: undefined })

const style = computed<StylePatch>(() => ({ ...readStyle(props.actions), ...(props.styleOverride ?? {}) }))

// Clicking the sound mark plays it; it never opens the row around it.
const active = useActiveFilter()
const soundEl = ref<HTMLElement | null>(null)
const inButton = ref(false)
watch(soundEl, (el) => { inButton.value = Boolean(el?.parentElement?.closest('button, [role="button"]')) })
async function play () {
  const sound = style.value.sound
  if (!sound || !canPreview(sound.id)) return
  const failed = await playSound(sound.id, sound.volume, active.value?.config.folder ?? '')
  if (failed) toast(failed)
}

const labelStyle = computed(() => {
  const s = style.value
  // Game font sizes run 18-45 (default 32).
  const size = s.fontSize ?? DEFAULT_FONT
  // The game's smallest label (18) reads at 11px, the app's smallest text (P19).
  const px = (11 + (size - 18) * 0.28) * props.scale
  return {
    color: css(s.text ?? props.defaultText ?? DEFAULT_TEXT),
    background: css(s.background ?? DEFAULT_BG),
    borderColor: s.border ? css(s.border) : 'transparent',
    fontSize: `${px.toFixed(1)}px`
  }
})
</script>

<style module>
.sound {
  cursor: pointer;
  border-radius: 3px;
}
.sound:hover, .sound:focus-visible { color: var(--w-accent); }
.wrap {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
  max-width: 100%;
}
.label {
  display: inline-block;
  padding: 1px 7px;
  border: 1px solid transparent;
  font-family: FontinSmallCaps, Georgia, serif;
  white-space: nowrap;
  /* A long name in a narrow column ends in "…" instead of being cut mid-letter. */
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  line-height: 1.35;
  /* Drawn as the filter draws it in game: no shadow from the window around it. */
  text-shadow: none;
}
.hidden {
  opacity: 0.45;
  text-decoration: line-through;
}
.extras {
  display: inline-flex;
  flex-shrink: 0;
  white-space: nowrap;
  align-items: center;
  gap: 6px;
  font-size: var(--w-fs-sm);
}
.beam {
  display: inline-block;
  width: 3px;
  height: 14px;
  border-radius: var(--w-r-sm);
}
</style>
