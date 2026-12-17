<template>
  <!-- By price / Always show / Always hide as one slim track, each with its
       icon; the picked one lit in its own colour (Guy's S1 with S3's colours,
       2026-11-29). An option with `menu` gets a caret once picked, and a
       click on it then asks for its menu (Always show's step, Guy's F1);
       `lit` draws the picked option in that look instead of its tone. -->
  <span :class="[$style.track, { [$style.compact]: compact }]" role="group">
    <button v-for="o in options" :key="o.value" type="button" :aria-pressed="o.value === modelValue" :title="o.title"
      :class="[$style.opt, o.value === modelValue && (o.lit ? $style.lit : $style[o.tone ?? 'gold'])]" :style="o.value === modelValue ? o.lit : undefined"
      :aria-haspopup="o.menu ? 'menu' : undefined" v-bind="o.attrs" @click="e => click(o, e)">
      <i :class="o.icon" aria-hidden="true" /><template v-if="!compact">{{ o.label }}</template>
      <i v-if="o.menu && o.value === modelValue" class="fas fa-caret-down" :class="$style.car" aria-hidden="true" />
    </button>
  </span>
</template>

<script setup lang="ts">
export interface ModeOption { value: string, label: string, icon: string, tone?: 'gold' | 'up' | 'down', title?: string, attrs?: Record<string, string>, lit?: Record<string, string>, menu?: boolean }
// `compact`: icons only (the hover names each).
const props = defineProps<{ modelValue: string, options: ModeOption[], compact?: boolean }>()
const emit = defineEmits<{ 'update:modelValue': [v: string], 'menu': [v: string, el: HTMLElement] }>()
function click (o: ModeOption, e: MouseEvent) {
  if (o.menu && o.value === props.modelValue) emit('menu', o.value, e.currentTarget as HTMLElement)
  else emit('update:modelValue', o.value)
}
</script>

<style module>
/* T1 "inlaid bronze" (Guy 2026-11-29), as .w-seg in controls.css, with the
   picked choice lit in its own tone. */
.track { display: inline-flex; padding: 1px; border-radius: 2px; background: linear-gradient(#8a6a3a, #4a3418); box-shadow: 0 0 0 1px #000; overflow: hidden; }
.opt {
  display: inline-flex; align-items: center; gap: 5px;
  min-height: calc(22px * var(--w-text-scale, 1)); padding: 0 9px;
  background: linear-gradient(#211a12, #16110c); border: 0; border-left: 1px solid #000;
  color: #a89878; font-family: var(--w-label); font-size: var(--w-fs-md); letter-spacing: 0.03em; cursor: pointer; white-space: nowrap;
}
.opt:first-child { border-left: 0; }
.opt:hover { color: #e6d2a8; }
.opt i { font-size: .85em; }
.compact .opt { padding: 0 8px; }
.car { font-size: .75em; opacity: .75; }
.gold, .up, .down { background: linear-gradient(#3a2a16, #241a0e); }
.gold { position: relative; color: var(--w-tab-hi, #f2d38c); text-shadow: 0 0 8px var(--w-tab-glow, rgba(240, 190, 90, 0.45)); }
/* The picked step wears the open tab's glowing bar, like .w-seg (controls.css). */
.gold::after { content: ''; position: absolute; left: 2px; right: 2px; bottom: 0; height: 2px; pointer-events: none; background: linear-gradient(90deg, transparent, var(--w-tab-edge, #b08a4e) 20%, var(--w-tab-hi, #f2d38c) 50%, var(--w-tab-edge, #b08a4e) 80%, transparent); box-shadow: 0 0 6px var(--w-tab-glow, rgba(240, 190, 90, 0.45)); }
.up { color: #a8e090; text-shadow: 0 0 6px rgba(140, 220, 110, 0.4); box-shadow: inset 0 -1px 0 var(--w-up); }
.down { color: #ef9a88; text-shadow: 0 0 6px rgba(230, 110, 90, 0.4); box-shadow: inset 0 -1px 0 var(--w-down); }
/* A step's own look (Always show · Big): its label colours, no glow. */
.lit { font-weight: 600; text-shadow: none; }
</style>
