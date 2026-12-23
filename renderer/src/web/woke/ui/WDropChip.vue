<template>
  <!-- One button for a long row of choices (Guy's audit D2 and R1, T1 look,
       2026-11-29): the picked one's icon and name with a caret; a click
       opens the list, each line drawn as what it stands for when it can be. -->
  <button ref="btn" type="button" class="w-dropchip" :style="cur?.labelStyle" :title="cur?.title ?? title" :aria-label="`${title ?? ''}${title ? ': ' : ''}${cur?.label ?? ''}`"
    aria-haspopup="menu" v-bind="cur?.attrs" @click="open">
    <img v-if="cur?.img" :src="cur.img" class="w-game-icon w-dropchip-img" alt=""><i v-else-if="cur?.icon" :class="cur.icon" aria-hidden="true" />
    <span>{{ cur?.short ?? cur?.label }}</span>
    <i class="fas fa-caret-down w-dropchip-car" aria-hidden="true" />
  </button>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { menuState, openMenu } from './layer'

// img: game art for the line (a tag's passive icon), drawn instead of icon.
export interface DropOption { value: string, label: string, short?: string, icon?: string, img?: string, title?: string, labelStyle?: Record<string, string>, attrs?: Record<string, string> }
const props = defineProps<{ modelValue: string, options: DropOption[], title?: string }>()
const emit = defineEmits<{ 'update:modelValue': [v: string] }>()
const btn = ref<HTMLElement | null>(null)
const cur = computed(() => props.options.find(o => o.value === props.modelValue))

function open () {
  const el = btn.value
  if (!el) return
  const r = el.getBoundingClientRect()
  // Focus back on the button after a pick, so the window's keys still work.
  const pick = (v: string) => { if (v !== props.modelValue) emit('update:modelValue', v); el.focus() }
  openMenu({ x: r.left, y: r.bottom + 2, from: el, choice: true }, [
    ...(props.title ? [{ separator: true as const, heading: props.title }] : []),
    ...props.options.map(o => ({ label: o.label, icon: o.icon, gameIcon: o.img, labelStyle: o.labelStyle, checked: o.value === props.modelValue, action: () => { pick(o.value) } }))
  ])
  // Closed without a pick (Esc, a click elsewhere): the button has the keys again.
  const mine = menuState.value
  const stop = watch(menuState, (m) => {
    if (m === mine) return
    stop()
    if (!m && (!document.activeElement || document.activeElement === document.body)) el.focus()
  }, { flush: 'post' })
}
</script>
