<template>
  <!-- Round-2 polish (fl-notes): the notes that used to stack as paragraphs
       above the table, each a short chip with its full text in the hover.
       Warnings are amber; the opener note carries the opener's art and tooltip. -->
  <span v-if="notes.length" :class="$style.chips" data-flip-notes>
    <span v-for="n in notes" :key="n.key" class="w-chip w-num" :class="[$style.chip, n.warn && $style.warn]" :data-flip-note="n.key">
      <img v-if="n.item && icon(n.item)" v-item-tip="{ name: n.item, type: n.type }" :src="icon(n.item)!" alt="" :class="$style.art" draggable="false">
      <span v-else-if="n.item" v-item-tip="{ name: n.item, type: n.type }" :class="$style.fa"><i class="fas fa-box-open" aria-hidden="true" /></span>
      <i v-else-if="n.warn" class="fas fa-exclamation-triangle" :class="$style.fa" aria-hidden="true" />
      <span :title="n.title"><WPriceText :text="n.label" /></span>
    </span>
  </span>
</template>

<script setup lang="ts">
import { WPriceText, gameIcon, vItemTip } from '../ui'

export interface FlipNote {
  key: string
  // The chip's few words; the full sentence is `title`, in the hover.
  label: string
  title: string
  warn?: boolean
  // An item the note is about: its art leads the chip, with its tooltip.
  item?: string
  type?: string
}

defineProps<{ notes: FlipNote[] }>()
const icon = (name: string) => gameIcon(name)
</script>

<style module>
.chips { display: inline-flex; flex-wrap: wrap; align-items: center; gap: 4px; }
.chip { display: inline-flex; align-items: center; gap: 4px; cursor: default; }
.warn { color: var(--w-warn); border-color: color-mix(in srgb, var(--w-warn) 45%, transparent); }
.art { width: 16px; height: 16px; object-fit: contain; flex: none; }
.fa { flex: none; font-size: var(--w-fs-xs); }
</style>
