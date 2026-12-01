<template>
  <button v-if="verdict?.tone === 'quiet'" type="button" :class="$style.quiet" aria-haspopup="menu" data-loot2-verdict
    :title="verdict.title" aria-label="Loot filter: go to its step or hide it" @click="openFixMenu"><i :class="verdict.icon" /></button>
  <span v-else-if="verdict" :class="[$style.chip, $style[verdict.tone]]" :title="verdict.title" data-loot2-verdict>
    <i :class="[verdict.icon, $style.icon]" />
    {{ verdict.label }}
    <button v-if="verdict.step" type="button" :class="$style.fix" aria-haspopup="menu"
      title="Go to its step, or change it here" @click="openFixMenu">Fix <i class="fas fa-caret-down" /></button>
  </span>
</template>

<script setup lang="ts">
// Price check chip in PoE 2: what your PoE 2 loot filter (NeverSink 2, with
// your changes) does with the checked item. Answers once the Loot filter tool
// has loaded the filter, as PoE 1's chip does.
import { computed } from 'vue'
import type { ParsedItem } from '@/parser'
import { usePoeninja } from '@/web/background/Prices'
import { getDetailsId } from '@/web/price-check/trends/getDetailsId'
import { openMenu, toast } from '../../ui'
import type { MenuEntry } from '../../ui'
import { openRuleInEditor } from '../open-rule'
import { activeLoot2, loot2FallbackArea } from './active'
import { itemFacts2 } from './match'
import { loot2Verdict } from './verdict'
import type { Loot2Fix } from './verdict'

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
  // Fix never offers to hide one worth keeping, or one with no price to tell.
  const keep = valuable || chaos.value == null
  return loot2Verdict(store.match(facts), store.sections.value, valuable, facts.filterBase ?? facts.baseType ?? null, keep)
})

function openFixMenu (e: MouseEvent) {
  const v = verdict.value
  if (!v?.step) return
  const step = v.step
  const items: MenuEntry[] = [{
    label: 'Go to rule',
    icon: 'fas fa-arrow-right',
    action: () => { if (!openRuleInEditor({ type: step.type, tier: step.tier })) toast('The loot filter editor is not loaded.') }
  }]
  const fix = v.fix
  if (fix) items.push({ label: fix.label, icon: v.tone === 'quiet' ? 'fas fa-eye-slash' : 'fas fa-eye', action: () => { runFix(fix).catch(() => {}) } })
  const el = e.currentTarget as HTMLElement
  const r = el.getBoundingClientRect()
  openMenu({ x: r.left, y: r.bottom + 2, from: el }, items)
}

// Makes the change in your PoE 2 filter and writes it, like PoE 1's chip,
// with an Undo. It only writes when the editor has no other unsaved changes
// and a file was saved before: a first file is new to the game (it needs a
// filter list refresh), and unsaved changes are yours to save. Then the change
// waits in the editor.
async function runFix (fix: Loot2Fix) {
  const store = activeLoot2.value
  if (!store) { toast('The loot filter editor is not loaded.'); return }
  const before = store.snapshot()
  const waits = store.dirty.value || !store.everSaved.value
  if (fix.kind === 'move') store.moveItem(fix.type, fix.base, fix.to)
  else store.setVis(fix.step, fix.vis)
  const text = fix.kind === 'move'
    ? `${fix.base} now ${fix.label === 'Hide it' ? 'hidden' : 'shows'} (moved to ${fix.toName})`
    : `Everything in ${fix.step.name} now shows`
  if (waits) {
    toast(`${text} in the loot filter editor. Save there to write the file.`, { undo: () => store.restore(before) })
    return
  }
  const res = await store.save()
  if (!res) {
    store.restore(before)
    toast(`Couldn't save the filter: ${store.error.value ?? 'unknown error'}`)
    return
  }
  if (!res.created) store.reloadIfAllowed()
  toast(text, {
    undo: () => {
      store.restore(before)
      store.save().then(r => { if (r && !r.created) store.reloadIfAllowed() }).catch(() => {})
    }
  })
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
