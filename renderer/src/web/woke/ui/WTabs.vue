<template>
  <div ref="bar" :class="[$style.tabs, 'w-tabs']" role="tablist" :data-w-marker="marker ? '' : undefined">
    <button v-for="opt in options" :key="opt.value" type="button" role="tab"
      :aria-selected="opt.value === modelValue" :data-tab="opt.value"
      :class="[$style.tab, { [$style.active]: opt.value === modelValue, [$style.tinted]: !!opt.colour }]"
      :style="opt.colour ? { '--tab-colour': opt.colour } : undefined" :title="opt.title" v-item-tip="opt.tip"
      @click="pick(opt.value)">
      <i v-if="opt.icon" :class="[opt.icon, $style.icon]" aria-hidden="true" />{{ opt.label }}<WKbd v-if="opt.keys" :keys="opt.keys" :class="$style.keys" /><span v-if="opt.count != null" :class="badges ? $style.badge : $style.count" :data-tab-count="opt.count">{{ opt.count }}</span>
    </button>
    <!-- The game looks' lit bar, one for the whole row: it glides to the tab picked (pick C, 22 Dec). -->
    <span class="w-tab-marker" :data-glide="glide ? '' : undefined" :style="marker ?? undefined" aria-hidden="true" />
  </div>
</template>

<script setup lang="ts">
import { inject, nextTick, onBeforeUnmount, onMounted, shallowRef, watch } from 'vue'
import WKbd from './WKbd.vue'
import { slidePage } from './motion'
import { vItemTip } from './tooltip/item-tip'
import type { ItemTipRef } from './tooltip/item-tip'

const props = defineProps<{
  modelValue: string
  // colour: a stash tab's own colour, as a strip along its top. title: a hover
  // note. tip: a tab named after an item shows its item tooltip. icon: a small
  // glyph before the name (FA classes). keys: the tab's hotkey as key caps after it.
  options: Array<{ value: string, label: string, count?: number | string, colour?: string, title?: string, tip?: ItemTipRef, icon?: string, keys?: string | null }>
  // Counts as a small gold badge instead of faint text (the Loot filter's
  // tabs, Guy's pick, WOKEPOET-1093): something waiting, not a figure.
  badges?: boolean
}>()
const emit = defineEmits<{ (e: 'update:modelValue', v: string): void }>()

const bar = shallowRef<HTMLElement | null>(null)

// A click on another tab slides its page in from that tab's side (pick C, 22 Dec).
function pick (value: string) {
  const from = props.options.findIndex(o => o.value === props.modelValue)
  const to = props.options.findIndex(o => o.value === value)
  emit('update:modelValue', value)
  if (from < 0 || to < 0 || from === to) return
  nextTick(() => {
    if (props.modelValue === value && bar.value) slidePage(bar.value, Math.sign(to - from))
  })
}

// ---- The gliding bar ----
// Placed under the open tab by transform only: a 100px bar scaled to the
// tab's width. The first placement doesn't glide.
const marker = shallowRef<Record<string, string> | null>(null)
const glide = shallowRef(false)
function place () {
  const el = bar.value
  const tab = el?.querySelector<HTMLElement>('[role="tab"][aria-selected="true"]')
  if (!el || !tab || !tab.offsetWidth) { marker.value = null; return }
  const x = tab.offsetLeft - 6
  const y = tab.offsetTop + tab.offsetHeight - 1
  const w = tab.offsetWidth + 12
  marker.value = { transform: `translate(${x}px, ${y}px) scaleX(${w / 100})` }
  if (!glide.value) requestAnimationFrame(() => { glide.value = true })
}
watch(() => [props.modelValue, props.options.map(o => o.value + o.label + (o.count ?? '')).join('|')], () => { nextTick(() => { watchTabs(); place() }) })
let sizes: ResizeObserver | null = null
// A tab's own width can change (a font loads, a count appears) without the bar's.
function watchTabs () {
  for (const tab of bar.value?.querySelectorAll('[role="tab"]') ?? []) sizes?.observe(tab)
}
onMounted(() => {
  place()
  sizes = new ResizeObserver(() => place())
  if (bar.value) sizes.observe(bar.value)
  watchTabs()
})
onBeforeUnmount(() => { sizes?.disconnect(); panelTabs?.(tabsId, null) })

// The panel around this tab row keeps a height for each tab (WPanel's hold).
const panelTabs = inject<((id: symbol, tab: string | null) => void) | null>('wPanelTabs', null)
const tabsId = Symbol('tabs')
watch(() => props.modelValue, v => panelTabs?.(tabsId, v), { immediate: true })
</script>

<style module>
.icon { font-size: 0.85em; margin-right: 6px; opacity: 0.8; }
.keys { margin-left: 6px; align-self: center; font-family: var(--w-num); letter-spacing: 0; text-transform: none; }
/* Boxed tabs on a baseline for the Modern look; the game looks restyle them as a
   lit underline (controls.css). Too many for the width wraps to a second row. */
.tabs {
  position: relative;
  display: flex;
  flex-wrap: wrap;
  align-items: flex-end;
  gap: 4px 3px;
  border-bottom: 1px solid var(--w-line-strong);
}
.tab {
  display: inline-flex;
  align-items: baseline;
  white-space: nowrap;
  font-size: var(--w-fs-md);
  font-weight: 500;
  color: var(--w-dim);
  padding: 5px 12px 6px;
  margin-bottom: -1px;
  background: linear-gradient(var(--w-panel-3), var(--w-panel-2));
  border: 1px solid var(--w-line);
  border-bottom-color: var(--w-line-strong);
  border-radius: var(--w-r-md) var(--w-r-md) 0 0;
  box-shadow: inset 0 1px 0 rgba(255, 220, 160, 0.06);
}
.tab:hover { color: var(--w-fg); border-color: var(--w-line-strong); }
.tab:focus-visible { outline: 1px solid var(--w-accent); outline-offset: -2px; }
.active, .active:hover {
  color: var(--w-tab-on, #f2d79e);
  padding-bottom: 7px;
  background: linear-gradient(color-mix(in srgb, var(--w-accent) 30%, var(--w-panel-solid)), var(--w-panel-solid) 85%);
  border-color: color-mix(in srgb, var(--w-accent) 65%, transparent);
  border-bottom-color: var(--w-panel-solid);
  box-shadow: inset 0 1px 0 color-mix(in srgb, var(--w-accent) 55%, transparent), 0 -2px 8px var(--w-accent-soft);
}
.tinted { border-top: 3px solid var(--tab-colour); padding-top: 3px; }
.count { margin-left: 5px; font-size: var(--w-fs-xs); color: var(--w-faint); }
.active .count { color: color-mix(in srgb, var(--w-accent) 80%, var(--w-fg)); }
.badge { display: inline-grid; place-items: center; min-width: 1.35em; height: 1.35em; margin-left: 5px; padding: 0 0.3em; border-radius: 0.7em; background: var(--w-accent); color: var(--w-accent-fg, #1a120a); font-family: var(--w-num); font-size: var(--w-fs-xs); line-height: 1; vertical-align: 0.1em; letter-spacing: 0; text-transform: none; }
:global([data-woke-theme="native"]) .tab { font-family: var(--w-head); letter-spacing: 0.05em; }
:global([data-woke-theme="modern"]) .tabs { border: 0; }
:global([data-woke-theme="modern"]) .tab { border: 0; border-radius: 6px; padding: 3px 10px; margin: 0 0 4px; background: none; box-shadow: none; }
:global([data-woke-theme="modern"]) .active { background: var(--w-panel-3); color: var(--w-fg); }
</style>
