<template>
  <div :class="$style.strip" data-qa="jewel-build">
    <button type="button" :class="$style.src" :disabled="options.length < 2" :title="options.length < 2 ? undefined : 'Where the build comes from'"
      aria-haspopup="menu" data-qa="jewel-build-source" @click="menu">
      <i class="fas" :class="current?.icon ?? 'fa-tags'" aria-hidden="true" />
      <span>{{ current?.label ?? '' }}</span>
      <i v-if="options.length > 1" class="fas fa-caret-down" :class="$style.caret" aria-hidden="true" />
    </button>
    <template v-if="problem">
      <span :class="$style.bad" class="w-trunc" :title="problem" data-qa="jewel-build-problem"><i class="fas fa-exclamation-circle" aria-hidden="true" /> {{ problem }}</span>
      <WButton v-if="fix" size="sm" variant="ghost" data-qa="jewel-build-fix" @click="emit('fix')">{{ fix }}</WButton>
    </template>
    <template v-else>
      <span v-if="name" :class="$style.name" class="w-trunc" :title="sub ? `${name} · ${sub}` : name" data-qa="jewel-build-name">{{ name }}</span>
      <span v-if="sub" :class="$style.sub" class="w-trunc" data-qa="jewel-build-sub">· {{ sub }}</span>
    </template>
    <slot />
    <span :id="EXTRA_ID" :class="$style.extra" />
  </div>
</template>

<script setup lang="ts">
// One build strip under the Jewel searcher's tabs (Guy's pick, jewel polish
// 6): a source menu button, the build's name in gold and its main skill dim,
// or what's wrong with a button to fix it. A tab adds its own controls at the
// right end by teleporting them into #jewel-strip-extra.
import { computed } from 'vue'
import { WButton, openMenu } from '../ui'

export interface SourceOption { value: string, label: string, icon: string, detail?: string }
const props = defineProps<{ options: readonly SourceOption[], modelValue: string, name?: string, sub?: string, problem?: string | null, fix?: string }>()
const emit = defineEmits<{ (e: 'update:modelValue', v: string): void, (e: 'fix'): void }>()

const current = computed(() => props.options.find(o => o.value === props.modelValue) ?? props.options[0])
function menu (e: MouseEvent) {
  // At the button, also when Enter or Space clicked it (no pointer place).
  const el = e.currentTarget as HTMLElement
  const r = el.getBoundingClientRect()
  openMenu({ x: r.left, y: r.bottom, from: el }, props.options.map(o => ({
    label: o.label,
    icon: `fas ${o.icon}`,
    checked: o.value === props.modelValue,
    note: o.detail,
    action: () => { emit('update:modelValue', o.value) }
  })))
}
</script>

<script lang="ts">
export const EXTRA_ID = 'jewel-strip-extra'
</script>

<style module>
.strip { display: flex; align-items: center; gap: 8px; min-width: 0; font-size: var(--w-fs-sm); }
.src {
  display: inline-flex; align-items: center; gap: 5px; flex: none; height: var(--w-ctl-h); padding: 0 8px; cursor: pointer;
  background: var(--w-well); border: 1px solid var(--w-well-line); border-radius: 2px; color: var(--w-fg); font: inherit;
}
.src:hover:not(:disabled), .src:focus-visible { border-color: var(--w-frame-hi, var(--w-accent)); outline: none; }
.src:disabled { cursor: default; }
.caret { color: var(--w-dim); font-size: 0.8em; }
.name { color: var(--w-gold-hi); min-width: 0; flex: 0 1 auto; }
.sub { color: var(--w-dim); min-width: 0; flex: 0 1 auto; }
.bad { color: var(--w-bad-fg, var(--w-down)); min-width: 0; flex: 0 1 auto; }
.extra { margin-left: auto; display: inline-flex; align-items: center; gap: 6px; flex: none; }
.extra:empty { display: none; }
</style>
