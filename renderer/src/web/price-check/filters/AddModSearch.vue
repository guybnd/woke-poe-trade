<template>
  <!-- woke: the "Add a mod to search for" line and its drop list. Picking emits add. -->
  <div ref="root" class="w-add-search">
    <div class="w-add-line" :class="{ 'w-add-focus': open }">
      <i class="fas fa-plus w-add-ic" />
      <input v-model="query" class="w-add-input" type="text" spellcheck="false"
        :placeholder="placeholder" :aria-label="placeholder.replace('…', '')"
        role="combobox" :aria-expanded="open"
        @focus="focused = true" @blur="focused = false"
        @keydown="onKey">
    </div>
    <div v-if="open" class="w-add-drop" role="listbox" @mousedown.prevent>
      <div v-if="typed" class="w-add-chips" data-layout-ok="the kinds are a filter list: in a narrow window they take a second line rather than cut a kind off">
        <button v-for="k in CHIPS" :key="k.kind" type="button" tabindex="-1"
          :class="{ on: k.kind === kind, none: !counts[k.kind] }" :title="k.title"
          :data-add-kind="k.kind"
          @click="pickKind(k.kind)">{{ k.label }}</button>
      </div>
      <template v-for="(h, i) in rows" :key="h.kind + '|' + h.entry.ref + '|' + (h.rune ? h.rune.rune : '')">
      <div v-if="h.from && rows[i - 1]?.from !== h.from" class="w-add-sep" role="presentation" :data-add-from="h.from">{{ FROM_LABEL[h.from] }}</div>
      <div v-if="h.unusual && !rows[i - 1]?.unusual" class="w-add-sep" role="presentation" data-add-unusual
        title="Mods this kind of item doesn't roll as a prefix or suffix, by the game's data. Still searchable: a unique, a corruption or an older item can have them.">Not usually on this item</div>
      <div role="option" :aria-selected="i === sel"
        class="w-add-opt" :class="[`w-poe-k-${h.kind}`, { sel: i === sel }]"
        :data-add-rune="h.rune ? h.rune.rune : undefined" :data-add-usual="h.unusual ? 'no' : undefined" :data-add-build="h.build ? '' : undefined"
        @mouseenter="sel = i" @click="pick(h)"><img v-if="h.rune && h.rune.icon" class="w-add-opt-icon" :src="h.rune.icon" alt="" /><span
          v-if="h.rune" class="w-add-opt-text"><span class="w-add-opt-rune" v-item-tip="{ name: h.rune.rune }">{{ h.rune.rune }}</span> · {{ h.rune.line }}</span><span
          v-else-if="h.grants" v-mod-tip="{ text: h.entry.ref, notes: [h.grants] }" class="w-add-opt-text">{{ h.entry.ref }}<small class="w-add-opt-grants">{{ h.grants }}</small></span><span
          v-else class="w-add-opt-text">{{ h.entry.ref }}</span><i
          v-if="h.build" class="fas fa-user-check w-add-opt-build" title="In your build" /><span
          class="w-add-opt-kind">{{ kindOf(h.kind).label.toLowerCase() }}</span></div>
      </template>
      <div v-if="typed && !rows.length" class="w-add-none">No {{ kind === 'all' ? '' : kindOf(kind).label.toLowerCase() + ' ' }}mod matches</div>
      <div class="w-add-foot"><span v-if="typed">Tab kind</span><span>↑↓ pick</span><span>Enter add</span></div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, nextTick, ref, shallowRef, watch } from 'vue'
import { vItemTip } from '@/web/woke/ui/tooltip/item-tip'
import { vModTip } from '@/web/woke/ui/tooltip/mod-line-tip'
import { STATS_ITERATOR, isPoe2Data } from '@/assets/data'
import { ItemCategory, type ParsedItem } from '@/parser'
import { ADD_KINDS, MAP_ADD_KINDS, AddFilter, AddHit, kindCounts, searchAddIndex, sharedAddIndex } from '@/web/woke/price-insight/add-mod-search'
import { augmentIdsOffItem, runeLines } from '@/web/woke/price-insight/augment-runes'
import type { SuggestFrom, Suggestion } from '@/web/woke/price-insight/add-mod-suggest'
import { explicitPool, loadExplicitPools, loadForgedMods, withForged, type ExplicitPoolsFile } from '@/web/woke/price-insight/explicit-pools'

// All first and by default: every match, its kind on the line. category: the item's, so a
// rune's name finds the line it gives on this gear; item: its base too, for a shield's
// kind. Augment lines no rune gives on this gear are left out; lines no known rune gives
// anywhere stay. have: the stats the search has already, picked: those ticked, for the
// empty box's list.
const props = withDefaults(defineProps<{ map?: boolean, placeholder?: string, category?: ItemCategory, item?: ParsedItem, have?: readonly string[], picked?: readonly string[] }>(), {
  placeholder: 'Add a mod to search for…'
})
const emit = defineEmits<{ add: [hit: AddHit] }>()

// A map offers only map mods, so only the kinds a map has.
const CHIPS = computed<ReadonlyArray<{ kind: AddFilter, label: string, title: string }>>(() => [
  { kind: 'all', label: 'All', title: 'Every kind, each on its own line' },
  // Augment is PoE 2's: PoE 1 has no augment sockets.
  ...(props.map ? ADD_KINDS.filter(k => MAP_ADD_KINDS.includes(k.kind)) : ADD_KINDS.filter(k => k.kind !== 'rune' || isPoe2Data()))
])

// Built on the first keystroke, shared by every window, rebuilt when the data reloads.
const getIndex = () => sharedAddIndex(STATS_ITERATOR, props.map ? 'map' : props.item?.info.refName === 'Chronicle of Atzoatl' ? 'temple' : 'item')

const query = ref('')
const focused = ref(false)
// The chip picked; when its kind has no match, All is shown.
const wanted = ref<AddFilter>('all')
const sel = ref(0)
const root = shallowRef<HTMLElement>()

const typed = computed(() => query.value.trim() !== '')
// The empty box's list (add-mod-suggest.ts, loaded when the box is first
// opened): your build's stats, or like your picks and popular ones. Esc puts it away.
const FROM_LABEL: Record<SuggestFrom, string> = { build: 'Your build', like: 'Like your picks', popular: 'Popular' }
const suggest = shallowRef<typeof import('@/web/woke/price-insight/add-mod-suggest') | null>(null)
const rolls = shallowRef<{ item: ParsedItem, stats: ReadonlySet<string> | null } | null>(null)
const dismissed = ref(false)
watch([focused, () => props.item], async ([on, item]) => {
  if (!on) { dismissed.value = false; return }
  if (!item || props.map || rolls.value?.item === item) return
  try {
    const m = suggest.value ??= await import('@/web/woke/price-insight/add-mod-suggest')
    const stats = await m.rollableStats(item)
    if (props.item === item) rolls.value = { item, stats }
  } catch (e) { console.warn('[add-mod] suggestions', e) }
})
const ready = computed(() => focused.value && suggest.value && props.item && rolls.value?.item === props.item && rolls.value.stats ? { m: suggest.value, item: props.item, rolls: rolls.value.stats } : null)
const build = computed(() => ready.value?.m.activeBuildStats(ready.value.item) ?? [])
const buildSet = computed(() => new Set(build.value))
const suggested = computed<Suggestion[]>(() => {
  const r = ready.value
  if (!r || typed.value || dismissed.value) return []
  return r.m.suggestAdds(getIndex(), { rolls: r.rolls, build: build.value, popular: r.m.popularStats(r.item), have: props.have ?? [], picked: props.picked ?? [] })
})
const open = computed(() => focused.value && (typed.value || suggested.value.length > 0))
// Read on the first keystroke; none on a map or in PoE 1.
const poe2Gear = computed(() => open.value && typed.value && !props.map && isPoe2Data())
const runes = computed(() => poe2Gear.value ? runeLines(props.item ?? props.category) : [])
const off = computed(() => poe2Gear.value ? augmentIdsOffItem(props.item ?? props.category) : undefined)
// PoE 2: explicit lines outside the item's mod pool go last (explicit-pools.ts),
// once the file is read (on the first open; until then the plain order).
const pools = shallowRef<ExplicitPoolsFile | null>(null)
watch(poe2Gear, on => { if (on && !pools.value) loadPools().then(f => { pools.value = f }, e => console.warn('[add-mod]', e)) })
// What each legacy grants, by its line: loaded with them, as only PoE 2 has legacies.
const grants = shallowRef<ReadonlyMap<string, string>>(new Map())
watch(poe2Gear, async on => {
  if (!on || grants.value.size) return
  try {
    const { LEGACIES } = await import('./poe2/mageblood')
    grants.value = new Map(LEGACIES.map(l => [`Legacy of ${l.name}`, l.grants]))
  } catch (e) { console.warn('[add-mod]', e) }
})
// Without the Bloodvial mods' file those mods go last; the rest keeps its order.
async function loadPools () {
  const [file, forged] = await Promise.all([loadExplicitPools(), loadForgedMods().catch(e => { console.warn('[add-mod]', e) })])
  return forged ? withForged(file, forged, getIndex()) : file
}
const pool = computed(() => (poe2Gear.value && pools.value) ? explicitPool(pools.value, props.item ?? props.category) : undefined)
const counts = computed(() => kindCounts(open.value ? getIndex() : [], query.value, runes.value, off.value))
const kind = computed<AddFilter>(() => counts.value[wanted.value] ? wanted.value : 'all')
const results = computed(() => open.value && typed.value ? searchAddIndex(getIndex(), query.value, kind.value, 12, runes.value, off.value, pool.value, buildSet.value, (props.item?.category ?? props.category ?? ItemCategory.Amulet) === ItemCategory.Amulet).map(h => h.entry.option && grants.value.has(h.entry.ref) ? { ...h, grants: grants.value.get(h.entry.ref) } : h) : [])
const rows = computed<Array<AddHit & { from?: SuggestFrom }>>(() => typed.value ? results.value : suggested.value)
// Nothing typed: no row is picked until you point or press an arrow, so a stray Enter adds nothing.
watch([query, kind, pool, open], () => { sel.value = typed.value ? 0 : -1 }, { flush: 'sync' })

function kindOf (k: AddFilter) {
  return CHIPS.value.find(x => x.kind === k)!
}

function pickKind (k: AddFilter) {
  wanted.value = k
}

// Tab steps through the kinds that have a match.
function stepKind (by: 1 | -1) {
  const live = CHIPS.value.filter(k => counts.value[k.kind]).map(k => k.kind)
  if (!live.length) return
  const at = live.indexOf(kind.value)
  wanted.value = live[(at + by + live.length) % live.length]
}

function onKey (e: KeyboardEvent) {
  if (e.isComposing) return
  if (e.key === 'Enter') {
    // Never the form's search, nor the window's Enter-to-search.
    e.preventDefault()
    const hit = rows.value[sel.value]
    if (open.value && hit) pick(hit)
  } else if (open.value) {
    if (e.key === 'Tab' && typed.value) {
      e.preventDefault()
      stepKind(e.shiftKey ? -1 : 1)
    } else if (e.key === 'ArrowDown') {
      e.preventDefault()
      sel.value = Math.max(0, Math.min(sel.value + 1, rows.value.length - 1))
      showSel()
    } else if (e.key === 'ArrowUp') {
      e.preventDefault()
      sel.value = Math.max(sel.value - 1, 0)
      showSel()
    } else if (e.key === 'Escape') {
      e.preventDefault()
      if (typed.value) query.value = ''
      else dismissed.value = true
    }
  }
}

// A long list can run past the window's end: the arrows bring the picked line into view.
function showSel () {
  nextTick(() => root.value?.querySelector('.w-add-opt.sel')?.scrollIntoView({ block: 'nearest' }))
}

function pick (hit: AddHit) {
  query.value = ''
  // A line with several rune ids searches only the ones a rune gives here.
  const runeIds = hit.kind === 'rune' && off.value?.size ? hit.entry.ids.rune?.filter(id => !off.value!.has(id)) : undefined
  emit('add', runeIds?.length ? { ...hit, entry: { ...hit.entry, ids: { ...hit.entry.ids, rune: runeIds } } } : hit)
}
</script>
