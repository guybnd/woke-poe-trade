<template>
  <section v-for="(lines, s) in model.sections" :key="s" :class="blockClass" :data-tip-tabs="model.tabs?.at === s || undefined">
    <!-- A skill's stat sets as the game's tabs ("Slam", "Explosion"). -->
    <div v-if="model.tabs?.at === s" :class="$style.tabs" role="tablist">
      <button
        v-for="(t, n) in model.tabs.list" :key="n" type="button" role="tab"
        :aria-selected="n === tabAt" :class="[$style.tab, { [$style.tabOn]: n === tabAt }]"
        data-no-item-tip="a skill's tab, not an item"
        @click="tabAt = n"
      >{{ t.name }}</button>
    </div>
    <div v-for="(line, l) in (model.tabs?.at === s ? model.tabs.list[tabAt]?.lines ?? lines : lines)" :key="l">
      <span v-for="(p, i) in line" :key="i" v-item-tip="itemLinks && p.item ? { name: p.item } : null" :class="$style[`t-${p.tone}`]"><KwText v-if="p.tone !== 'label' && p.tone !== 'value' && !p.item" :text="p.text" :live="live" /><template v-else>{{ p.text }}</template></span>
    </div>
  </section>
</template>

<script setup lang="ts">
// A tooltip model's sections, as the game draws them: tones, the game's
// keywords underlined (KwText.vue), and a skill's stat sets as tabs. Shared by
// the hover tooltip (GameTooltip.vue) and the one drawn in place (TipInline.vue).
import { ref, watch } from 'vue'
import type { TipModel } from './tip-content'
import KwText from './KwText.vue'
import { vItemTip } from './item-tip'

const props = defineProps<{
  model: TipModel
  // The parent's section class (its separators between sections).
  blockClass?: string
  // Keywords open on hover without Alt: the tooltip is drawn in a panel that takes the mouse.
  live?: boolean
  // Parts naming an item get that item's tooltip.
  itemLinks?: boolean
}>()

// The tab shown: the first, until one is picked; another item starts again.
const tabAt = ref(0)
watch(() => props.model.name, () => { tabAt.value = 0 })
</script>

<style module>
/* A skill's tabs, as the game draws them: small framed labels, the shown one lit. */
.tabs { display: flex; justify-content: center; gap: 4px; margin: 0 0 6px; }
.tab {
  padding: 1px 10px;
  font: inherit;
  font-size: var(--w-fs-sm);
  color: var(--w-dim);
  background: rgba(255, 255, 255, 0.04);
  border: 1px solid rgba(var(--tip-rgb, 200, 200, 200), 0.35);
  border-radius: 2px;
  cursor: pointer;
}
.tabOn { color: #fff; background: rgba(var(--tip-rgb, 200, 200, 200), 0.18); border-color: rgba(var(--tip-rgb, 200, 200, 200), 0.8); }
.t-label { color: var(--w-faint); }
.t-value { color: #fff; }
.t-text { color: var(--w-r-normal); }
.t-mod { color: var(--w-r-magic); }
.t-dim { color: var(--w-dim); }
.t-gem { color: var(--w-r-gem); }
.t-flavour { color: var(--w-r-unique); font-style: italic; }
.t-corrupted { color: var(--w-down); }
.t-mutated { color: var(--w-corrupt); }
.t-unique { color: var(--w-r-unique); }
.t-rare { color: var(--w-r-rare); }
.t-currency { color: var(--w-r-currency); }
.t-card { color: var(--w-r-divination); }
</style>
