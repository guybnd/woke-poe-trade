<template>
  <template v-for="(p, i) in pieces" :key="i">
    <span
      v-if="p.kw && p.kw !== self"
      :class="[$style.kw, { 'w-ele': BUFFS.has(p.kw) }]"
      :data-ele="BUFFS.has(p.kw) ? 'buff' : undefined"
      data-keyword
      :data-kw="p.kw"
      @mouseenter="enter($event, p.kw)"
      @mousedown="press($event, p.kw)"
    ><template v-if="BUFFS.has(p.kw)">{{ p.text }}</template><template v-else-if="plain">{{ p.text }}</template><WordText v-else :text="p.text" /></span>
    <template v-else-if="plain">{{ p.text }}</template>
    <WordText v-else :text="p.text" />
  </template>
</template>

<script setup lang="ts">
// A tooltip line with the game's keywords underlined (keywords.ts), buffs and
// conditions among them in gold, and its damage, Life/Mana/ES and ailment
// words and rolled numbers coloured (WordText.vue; Guy's picks 2026-12-19). While the
// tooltip is pinned (Alt), or drawn in a panel (live), hovering one opens its
// keyword tooltip.
import { computed, inject } from 'vue'
import { BUFFS, keywords } from './keywords'
import WordText from './WordText.vue'
import { holdKeyword, keywordHeld, openKeyword } from './keyword-stack'
import { altHeld, tipPinned } from './tooltip'

const props = defineProps<{
  text: string
  // The tooltip it's in: -1 the item's own, n the keyword tooltip at level n.
  level?: number
  // Opens on hover without Alt: drawn in a panel that takes the mouse (TipInline.vue).
  live?: boolean
  // The keyword whose tooltip this is: its own word there opens nothing.
  self?: string
  // Flavour text: the game never colours its words.
  plain?: boolean
}>()

// Inside a kept tooltip (GameTooltip.vue's parked copies): as good as pinned.
const kept = inject('tipKept', false)
const pieces = computed(() => keywords.value.split(props.text))

function enter (e: MouseEvent, id: string) {
  const level = props.level ?? -1
  // Only while Alt is held, as the game's inspect.
  if (!altHeld.value) return
  // Unpinned, the hover tooltip takes no mouse.
  if (!tipPinned.value && !kept && !props.live && level < 0) return
  // A keyword tooltip's own words open the next only once Alt has kept it.
  if (level >= 0 && !keywordHeld(level)) return
  openKeyword(level + 1, id, e.currentTarget as HTMLElement)
}

// Alt+click on the word keeps its keyword's tooltip open.
function press (e: MouseEvent, id: string) {
  if (!e.altKey) return
  const level = props.level ?? -1
  if (level >= 0 && !keywordHeld(level)) return
  if (!tipPinned.value && !kept && !props.live && level < 0) return
  e.preventDefault()
  openKeyword(level + 1, id, e.currentTarget as HTMLElement)
  holdKeyword(level + 1)
}
</script>

<style module>
.kw {
  text-decoration: underline;
  text-decoration-thickness: 1px;
  text-underline-offset: 2px;
  text-decoration-color: color-mix(in srgb, currentColor 70%, transparent);
}
</style>
