<template>
  <span v-if="shadowDiff" :class="[$style.chip, $style.shadow]" data-loot2-shadow-chip
    :title="`Shadow mode: our own PoE 2 filter makes this ${BAND_NAMES[shadowDiff.own]}, NeverSink ${BAND_NAMES[shadowDiff.ns]}. Review it on the loot filter's Shadow page.`">
    <i class="fas fa-adjust" :class="$style.icon" /> {{ DIFF_NAMES[shadowDiff.diff!] }}
  </span>
  <button v-if="verdict?.tone === 'quiet'" type="button" :class="$style.quiet" aria-haspopup="menu" data-loot2-verdict
    :title="verdict.title" aria-label="Loot filter: go to its step or hide it" data-filter-shown @click="openFixMenu"><i :class="verdict.icon" /> Shown</button>
  <span v-else-if="verdict" :class="[$style.chip, $style[verdict.tone]]" :title="verdict.title" data-loot2-verdict>
    <i :class="[verdict.icon, $style.icon]" />
    {{ verdict.label }}
    <button v-if="verdict.step" type="button" :class="$style.fix" aria-haspopup="menu"
      title="Go to its step, or change it here" @click="openFixMenu">Fix <i class="fas fa-caret-down" /></button>
  </span>
</template>

<script setup lang="ts">
// Price check chip in PoE 2: what your PoE 2 loot filter (NeverSink 2, with
// your changes) does with the checked item, and a Fix menu that goes to its
// step or makes the change here, as PoE 1's chip does. Answers once the Loot
// filter tool has loaded the filter.
import { computed, watch } from 'vue'
import { ItemRarity } from '@/parser'
import type { ParsedItem } from '@/parser'
import { usePoeninja } from '@/web/background/Prices'
import { getDetailsId } from '@/web/price-check/trends/getDetailsId'
import { openMenu, toast } from '../../ui'
import type { MenuEntry } from '../../ui'
import { openRuleInEditor } from '../open-rule'
import { activeLoot2, loot2FallbackArea } from './active'
import { itemFacts2 } from './match'
import { loot2Fix, loot2Verdict } from './verdict'
import type { Loot2Fix } from './verdict'
import type { Edit2, Loot2Store } from './store'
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
const valuable = computed(() => {
  const ex = ninja.exaltRateRaw.value
  return chaos.value != null && ex != null && ex > 0 && chaos.value >= ex * VALUABLE_EX
})

const matched = computed(() => {
  const store = activeLoot2.value
  if (!store?.doc.value || props.item.rawText === 'VIRTUAL_ITEM' || props.item.rollsFromData) return null
  const facts = { ...itemFacts2(props.item.rawText, props.item), areaLevel: store.areaLevel.value ?? loot2FallbackArea.value }
  return { store, facts, m: store.match(facts) }
})

// Shadow mode (WOKEPOET-853): our own filter judges it too, the check is
// recorded for the Shadow page, and a chip says when the two disagree.
const shadowDiff = computed(() => {
  const x = matched.value
  const v = x && activeShadow2.value?.judge(x.facts)
  return v?.diff ? v : null
})
watch(() => matched.value?.facts, (f) => {
  if (!f) return
  const named = props.item.info?.refName ? { name: props.item.info.refName } : undefined
  activeShadow2.value?.logLive(f, chaos.value, named)
}, { immediate: true })

const verdict = computed(() => {
  const x = matched.value
  return x ? loot2Verdict(x.m, x.store.sections.value, valuable.value) : null
})

const edit = (fix: Loot2Fix): Edit2 => fix.kind === 'move'
  ? { kind: 'move', type: fix.type, base: fix.base, to: fix.to }
  : { kind: 'vis', step: fix.step, vis: fix.vis }

// Hiding moves the whole base: gear says which ones ("every unique Linen Wraps").
function everyWord (): string | undefined {
  const r = props.item.rarity
  return r === ItemRarity.Unique ? 'unique' : r === ItemRarity.Rare ? 'rare' : r === ItemRarity.Magic ? 'magic' : undefined
}

function openFixMenu (e: MouseEvent) {
  const v = verdict.value
  const x = matched.value
  if (!v?.step || !x) return
  const step = v.step
  const items: MenuEntry[] = [{
    label: 'Go to rule',
    icon: 'fas fa-arrow-right',
    action: () => { if (!openRuleInEditor({ type: step.type, tier: step.tier })) toast('The loot filter editor is not loaded.') }
  }]
  // Worked out on the click: each candidate is tried on the whole filter.
  const fix = loot2Fix(x.m, x.store.sections.value, {
    base: x.facts.filterBase ?? x.facts.baseType ?? null,
    keep: valuable.value || chaos.value == null,
    every: everyWord(),
    visibilityWith: f => x.store.previewEdit(edit(f), x.facts)
  })
  if (fix) items.push({ label: fix.label, icon: v.tone === 'quiet' ? 'fas fa-eye-slash' : 'fas fa-eye', action: () => { runFix(x.store, fix).catch(() => {}) } })
  const el = e.currentTarget as HTMLElement
  const r = el.getBoundingClientRect()
  openMenu({ x: r.left, y: r.bottom + 2, from: el }, items)
}

async function saveAndReload (store: Loot2Store): Promise<string> {
  const res = await store.save()
  if (!res) return store.error.value ?? "Couldn't save the filter: another save was running. Save in the loot filter editor."
  if (!res.created) store.reloadIfAllowed()
  if (res.created || store.newFile.value) return " Pick the filter in the game's options to see it."
  if (store.pendingReload.value) return ' Reload the filter in game to see it.'
  return ''
}

// Makes the change in your PoE 2 filter and writes it, with an Undo that takes
// back only this change. It writes only when the editor has nothing else
// unsaved (your changes, strictness, style) and a file was saved before:
// otherwise the change waits in the editor for you to save it there.
async function runFix (store: Loot2Store, fix: Loot2Fix) {
  if (activeLoot2.value !== store) { toast('The loot filter editor is not loaded.'); return }
  const waits = store.dirty.value || store.nsUnsaved.value || !store.everSaved.value || store.loading.value || store.saving.value
  const undo = store.applyEdit(edit(fix))
  const text = fix.kind === 'move'
    ? `${fix.label === 'Show it' ? `${fix.base} now shows` : fix.label === 'Hide it' ? `${fix.base} now hidden` : `${fix.label.replace(/^Hide every/, 'Every')} now hidden`} (moved to ${fix.toName}).`
    : `Everything in ${fix.step.name} now shows.`
  if (waits) {
    toast(`${text} Save in the loot filter editor to write it.`, { undo })
    return
  }
  const after = await saveAndReload(store)
  if (!store.everSaved.value || store.dirty.value) {
    // The save failed: take the change back, so nothing half-done stays.
    undo()
    toast(after)
    return
  }
  const fixedKey = store.editsKey.value
  toast(`${text}${after}`, {
    undo: () => {
      // Saved again only if nothing else changed since; else it waits in the editor.
      const untouched = store.editsKey.value === fixedKey && !store.nsUnsaved.value
      undo()
      if (untouched) saveAndReload(store).catch(() => {})
      else toast('Undone in the loot filter editor. Save there to write it.')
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
  white-space: nowrap;
  margin-left: 0.5rem;
  padding: 0 4px;
  border-radius: var(--w-r-pill);
  color: var(--w-faint, var(--w-dim));
  font-size: var(--w-fs-xs);
  line-height: calc(18px * var(--w-text-scale, 1));
}
.quiet:hover { color: var(--w-fg); background: var(--w-panel-3); }
</style>
