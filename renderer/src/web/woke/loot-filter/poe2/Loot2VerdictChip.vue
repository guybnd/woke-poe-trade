<template>
  <span v-if="shadowDiff" :class="[$style.chip, $style.shadow]" data-loot2-shadow-chip
    :title="`Shadow mode: our own PoE 2 filter makes this ${BAND_NAMES[shadowDiff.own]}, NeverSink ${BAND_NAMES[shadowDiff.ns]}. Review it on the loot filter's Shadow page.`">
    <i class="fas fa-adjust" :class="$style.icon" /> {{ DIFF_NAMES[shadowDiff.diff!] }}
  </span>
  <button v-if="verdict?.tone === 'quiet'" type="button" :class="$style.quiet" aria-haspopup="menu" data-loot2-verdict
    :title="verdict.title" aria-label="Loot filter: go to its step" @click="openFixMenu"><i :class="verdict.icon" /></button>
  <span v-else-if="verdict" :class="[$style.chip, $style[verdict.tone]]" :title="verdict.title" data-loot2-verdict>
    <i :class="[verdict.icon, $style.icon]" />
    {{ verdict.label }}
    <button v-if="verdict.step" type="button" :class="$style.fix" aria-haspopup="menu"
      title="Go to its step in the loot filter editor" @click="openFixMenu">Fix <i class="fas fa-caret-down" /></button>
  </span>
</template>

<script setup lang="ts">
// Price check chip in PoE 2: what your PoE 2 loot filter (NeverSink 2, with
// your changes) does with the checked item. Answers once the Loot filter tool
// has loaded the filter, as PoE 1's chip does.
import { computed, watch } from 'vue'
import type { ParsedItem } from '@/parser'
import { usePoeninja } from '@/web/background/Prices'
import { getDetailsId } from '@/web/price-check/trends/getDetailsId'
import { openMenu, toast } from '../../ui'
import type { MenuEntry } from '../../ui'
import { openRuleInEditor } from '../open-rule'
import { activeLoot2, loot2FallbackArea } from './active'
import { itemFacts2 } from './match'
import { loot2Verdict } from './verdict'
import { activeShadow2 } from './shadow/active'
import { BAND_NAMES, DIFF_NAMES } from './shadow/judge'

// Hidden and worth this many exalts or more: the chip turns red.
const VALUABLE_EX = 5

const props = defineProps<{ item: ParsedItem }>()
const ninja = usePoeninja()

const chaos = computed(() => {
  try {
    const id = getDetailsId(props.item)
    return id ? (ninja.findPriceByQuery(id)?.chaos ?? null) : null
  } catch { return null }
})

const verdict = computed(() => {
  const store = activeLoot2.value
  if (!store?.doc.value || props.item.rawText === 'VIRTUAL_ITEM' || props.item.rollsFromData) return null
  const facts = { ...itemFacts2(props.item.rawText, props.item), areaLevel: store.areaLevel.value ?? loot2FallbackArea.value }
  const ex = ninja.exaltRateRaw.value
  const valuable = chaos.value != null && ex != null && ex > 0 && chaos.value >= ex * VALUABLE_EX
  return loot2Verdict(store.match(facts), store.sections.value, valuable)
})

// Shadow mode (WOKEPOET-853): our own filter judges it too, the check is
// recorded for the Shadow page, and a chip says when the two disagree.
const facts = computed(() => {
  const store = activeLoot2.value
  if (!store?.doc.value || props.item.rawText === 'VIRTUAL_ITEM' || props.item.rollsFromData) return null
  return { ...itemFacts2(props.item.rawText, props.item), areaLevel: store.areaLevel.value ?? loot2FallbackArea.value }
})
const shadowDiff = computed(() => {
  const f = facts.value
  const v = f && activeShadow2.value?.judge(f)
  return v?.diff ? v : null
})
watch(facts, (f) => {
  if (!f) return
  const named = props.item.info?.refName ? { name: props.item.info.refName, type: props.item.info.unique?.base } : undefined
  activeShadow2.value?.logLive(f, chaos.value, named)
}, { immediate: true })

function openFixMenu (e: MouseEvent) {
  const v = verdict.value
  if (!v?.step) return
  const step = v.step
  const items: MenuEntry[] = [{
    label: 'Go to rule',
    icon: 'fas fa-arrow-right',
    action: () => { if (!openRuleInEditor({ type: step.type, tier: step.tier })) toast('The loot filter editor is not loaded.') }
  }]
  // Changes stay in the editor: a PoE 2 change is kept per step, which can
  // be a whole class, and saving there is your own opt-in.
  const el = e.currentTarget as HTMLElement
  const r = el.getBoundingClientRect()
  openMenu({ x: r.left, y: r.bottom + 2, from: el }, items)
}
</script>

<style module>
.chip {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  margin-left: 0.5rem;
  padding: 0 4px 0 8px;
  border-radius: var(--w-r-pill);
  line-height: calc(18px * var(--w-text-scale, 1));
  font-size: var(--w-fs-sm);
  white-space: nowrap;
  border: 1px solid var(--w-line-strong);
}
.bad { color: var(--w-down); background: color-mix(in srgb, var(--w-down) 12%, transparent); }
.dim { color: var(--w-dim); }
.icon { font-size: var(--w-fs-xs); }
.shadow { color: var(--w-dim); padding-right: 8px; }
.fix {
  margin-left: 2px;
  padding: 0 6px;
  border-radius: var(--w-r-pill);
  background: var(--w-panel-3);
  color: var(--w-fg);
  font-size: var(--w-fs-xs);
}
.fix:hover { background: var(--w-accent); color: var(--w-accent-fg); }
.quiet {
  margin-left: 0.5rem;
  padding: 0 4px;
  border-radius: var(--w-r-pill);
  color: var(--w-faint, var(--w-dim));
  font-size: var(--w-fs-xs);
  line-height: calc(18px * var(--w-text-scale, 1));
}
.quiet:hover { color: var(--w-fg); background: var(--w-panel-3); }
</style>
