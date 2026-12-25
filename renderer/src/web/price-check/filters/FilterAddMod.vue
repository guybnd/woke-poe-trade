<template>
  <!-- woke: mods the item doesn't have, searched for on top of its own. They sit in the trade site's stat
       groups (And, Not, If, Count, Weighted sum; pick B on the stat groups page). Adding, ticking or typing
       a number never searches: it waits for Search. -->
  <div ref="root" class="w-add" data-add-mod data-goto-spot="add-mod">
    <template v-if="addedShown(filters, firstShown)">
      <div class="w-add-sec">Added</div>
      <div v-for="g in groups" :key="g.id" class="w-add-group" :class="`w-add-g-${g.type}`"
        :data-added-group="g.type" @focusout="onMenuFocusOut($event, g.id)">
        <div class="w-add-ghead">
          <button type="button" class="w-add-type" :title="groupTypeInfo(g.type).title"
            aria-haspopup="listbox" :aria-expanded="menuFor === g.id" data-group-type
            @click="menuFor = menuFor === g.id ? null : g.id">{{ groupTypeInfo(g.type).label }} <i class="fas fa-caret-down" /></button>
          <span class="w-add-glabel">{{ rangeLabel(g) }}</span>
          <template v-if="hasGroupRange(g.type)">
            <input class="w-roll-input w-add-num" type="number" placeholder="min" :aria-label="`${groupTypeInfo(g.type).label} min`"
              data-group-min :value="g.min" @input="setNum(g, 'min', $event)">
            <input class="w-roll-input w-add-num" type="number" placeholder="max" :aria-label="`${groupTypeInfo(g.type).label} max`"
              data-group-max :value="g.max" @input="setNum(g, 'max', $event)">
          </template>
          <button v-if="g.id !== groups[0].id" type="button" class="w-add-x" title="Remove this group and its mods" aria-label="Remove group"
            @click="dropGroup(g.id)">✕</button>
        </div>
        <div v-if="menuFor === g.id" class="w-add-menu" role="listbox">
          <button v-for="t in GROUP_TYPES" :key="t.type" type="button" role="option"
            :aria-selected="t.type === g.type" :class="{ on: t.type === g.type }" :title="t.title"
            :data-type-option="t.type" @click="setType(g, t.type)">
            <span>{{ t.label }}</span><small>{{ t.hint }}</small>
          </button>
        </div>
        <div v-for="mod in inGroup(g)" :key="mod.kind + '|' + mod.statRef"
          class="w-add-row" :class="{ 'w-add-off': mod.disabled }" :data-added-mod="rowKey(g, mod)">
          <button type="button" class="w-add-check" role="checkbox" :aria-checked="!mod.disabled"
            :title="mod.disabled ? 'Search with this mod' : 'Leave this mod out of the search'"
            @click="mod.disabled = !mod.disabled">
            <i :class="mod.disabled ? 'far fa-square' : 'fas fa-check-square'" />
          </button>
          <span class="w-add-kind" :title="kindTitle(mod.kind)">{{ kindLabel(mod.kind) }}</span>
          <span v-if="mod.grants" v-mod-tip="{ text: mod.statRef, notes: [mod.grants, g.type !== 'not' && 'Min is how many times the item has it'] }"
            class="w-add-text" :class="`w-poe-k-${mod.kind}`">{{ mod.statRef }}</span>
          <span v-else class="w-add-text" :class="`w-poe-k-${mod.kind}`" :title="mod.kind === 'rune' ? augmentTip(mod.statRef, item ?? category, g.type === 'not') : undefined">{{ mod.statRef }}</span>
          <template v-if="isWeighted(g.type)">
            <span class="w-add-times">×</span>
            <input class="w-roll-input w-add-num w-add-weight" type="number" placeholder="1" aria-label="Weight"
              title="Weight: this mod's value counts this many times in the sum" data-weight
              :value="mod.weight ?? ''" @input="setNum(mod, 'weight', $event)">
          </template>
          <input class="w-roll-input w-add-num" type="number" placeholder="min" aria-label="Min"
            :value="mod.min" @input="setNum(mod, 'min', $event)">
          <input class="w-roll-input w-add-num" type="number" placeholder="max" aria-label="Max"
            :value="mod.max" @input="setNum(mod, 'max', $event)">
          <button type="button" class="w-add-x" title="Remove" aria-label="Remove" @click="remove(mod)">✕</button>
        </div>
        <div v-if="isWeighted(g.type) && signedIn !== true" class="w-add-ghint" data-weight-signin>
          Weighted sums only search while you are signed in to pathofexile.com in Woke (Net worth settings, Stash reader).
        </div>
        <AddModSearch v-if="groups.length > 1" :map="map" :category="category" :item="item" :have="have" :picked="picked"
          placeholder="Add a mod to this group…" @add="add($event, g)" />
      </div>
    </template>
    <div class="w-add-main">
      <!-- With several groups each has its own add line (the first too), so this one goes. -->
      <AddModSearch v-if="groups.length === 1" class="w-add-main-search" :map="map" :category="category" :item="item" :have="have" :picked="picked" @add="add($event, groups[0])" />
      <button type="button" class="w-add-newgroup" data-add-group
        title="Another group, like the trade site's: Not, Count, Weighted sum…"
        @click="newGroup">+ group</button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, nextTick, ref, shallowRef, watch } from 'vue'
import { STAT_BY_REF_V2 } from '@/assets/data'
import type { ItemCategory, ParsedItem } from '@/parser'
import type { AddedGroup, AddedGroupType, AddedMod, AddedModKind, FilterOrGroup, ItemFilters } from './interfaces'
import { ADD_KINDS, AddHit, addedModFrom } from '@/web/woke/price-insight/add-mod-search'
import { augmentTip } from '@/web/woke/price-insight/augment-runes'
import { GROUP_TYPES, addGroup, addedGroupsOf, addedShown, ensureGroups, groupOfMod, groupTypeInfo, hasGroupRange, isWeighted, removeGroup } from './added-groups'
import { vModTip } from '@/web/woke/ui/tooltip/mod-line-tip'
import { hostRequest } from '@/web/woke/shared/host'
import AddModSearch from './AddModSearch.vue'

// category: the item's, to pick a stat's local or global version.
// item: its base too, so Augment lines fit a shield's kind (targe, tower, crest).
const props = defineProps<{ filters: ItemFilters, map?: boolean, category?: ItemCategory, item?: ParsedItem, stats?: readonly FilterOrGroup[] }>()

const root = shallowRef<HTMLElement>()
const mods = computed(() => props.filters.addedMods ?? [])
// What the search has already, for the empty box's list: the item's own rows and the added ones.
const own = computed(() => (props.stats ?? []).flatMap(s => s.group ? s.stats : [s]))
const have = computed(() => [...own.value.map(s => s.statRef), ...mods.value.map(m => m.statRef)])
const picked = computed(() => [...own.value.filter(s => !s.disabled).map(s => s.statRef), ...mods.value.filter(m => !m.disabled).map(m => m.statRef)])
const groups = computed(() => addedGroupsOf(props.filters))
const menuFor = ref<number | null>(null)
// "+ group" with nothing added yet opens the first group's menu instead of
// adding a second group under an empty And one.
const firstShown = ref(false)
// Another item or preset: start closed.
watch(() => props.filters, () => { firstShown.value = false; menuFor.value = null })
// The menu closed with the lone first group still an empty And: nothing to show.
watch(menuFor, (id) => {
  const first = groups.value[0]
  if (id == null && groups.value.length === 1 && first.type === 'and' && !inGroup(first).length) firstShown.value = false
})

function inGroup (g: AddedGroup): AddedMod[] {
  return mods.value.filter(m => groupOfMod(m, groups.value) === g.id)
}

function rowKey (g: AddedGroup, mod: AddedMod) {
  return `${g.id}|${mod.kind}|${mod.statRef}`
}

function kindLabel (k: AddedModKind) {
  return ADD_KINDS.find(x => x.kind === k)?.label ?? k
}
function kindTitle (k: AddedModKind) {
  return ADD_KINDS.find(x => x.kind === k)?.title ?? ''
}

function rangeLabel (g: AddedGroup) {
  if (g.type === 'count') return `at least, of ${inGroup(g).filter(m => !m.disabled).length}`
  if (isWeighted(g.type)) return 'total'
  return ''
}

function setType (g: AddedGroup, type: AddedGroupType) {
  const groupsList = ensureGroups(props.filters)
  const real = groupsList.find(x => x.id === g.id)!
  // A count and a total mean different numbers: either way the range starts blank.
  if (rangeKind(real.type) !== rangeKind(type)) { real.min = ''; real.max = '' }
  real.type = type
  menuFor.value = null
}

function rangeKind (type: AddedGroupType) {
  return type === 'count' ? 'count' : isWeighted(type) ? 'sum' : 'none'
}

function onMenuFocusOut (e: FocusEvent, id: number) {
  if (menuFor.value !== id) return
  const to = e.relatedTarget as Node | null
  if (!to || !(e.currentTarget as HTMLElement).contains(to)) menuFor.value = null
}

function newGroup () {
  const first = groups.value[0]
  const g = (groups.value.length === 1 && first.type === 'and' && !inGroup(first).length)
    ? (firstShown.value = true, ensureGroups(props.filters)[0])
    : addGroup(props.filters)
  // Its type menu opens at once: a new group is mostly for another type.
  menuFor.value = g.id
  nextTick(() => {
    const all = root.value?.querySelectorAll<HTMLElement>('[data-added-group]')
    all?.[all.length - 1]?.querySelector<HTMLElement>('[data-type-option]')?.focus()
  })
}

function dropGroup (id: number) {
  removeGroup(props.filters, id)
  if (menuFor.value === id) menuFor.value = null
}

function add ({ entry: e, kind: k, rune, grants }: AddHit, g: AddedGroup) {
  if (!props.filters.addedMods) props.filters.addedMods = []
  const list = props.filters.addedMods
  // Adding one already in this group just ticks it again.
  const had = list.find(m => m.statRef === e.ref && m.kind === k && groupOfMod(m, groups.value) === g.id)
  if (had) {
    had.disabled = false
    // Another tier of the same rune: its value is the new min.
    if (rune?.value != null && g.type !== 'not') had.min = rune.value
  } else {
    const mod = addedModFrom(e, k, { group: STAT_BY_REF_V2(e.ref), category: props.category })
    if (g.id !== groups.value[0].id) mod.group = g.id
    if (grants) mod.grants = grants
    // A Not group rules the mod out, however often the item has it.
    if (g.type === 'not') mod.min = ''
    // Found by a rune's name: at least what that rune gives (a Not group leaves the range blank).
    if (rune?.value != null && g.type !== 'not') mod.min = rune.value
    list.push(mod)
  }
  // The row's min, ready to type.
  const key = `${g.id}|${k}|${e.ref}`
  nextTick(() => {
    const row = [...(root.value?.querySelectorAll<HTMLElement>('[data-added-mod]') ?? [])].find(r => r.dataset.addedMod === key)
    row?.querySelector<HTMLInputElement>('input[aria-label="Min"]')?.focus()
  })
}

function remove (mod: AddedMod) {
  const list = props.filters.addedMods!
  const at = list.indexOf(mod)
  if (at >= 0) list.splice(at, 1)
}

function setNum<T extends object> (target: T, side: keyof T & string, e: Event) {
  const raw = (e.target as HTMLInputElement).value.trim()
  const n = Number(raw)
  ;(target as Record<string, unknown>)[side] = (raw === '' || !Number.isFinite(n)) ? '' : n
}

// Weighted sums need a signed-in search (both trade sites refuse them logged out:
// "Query is too complex"). Asked again each time a weighted group shows, so a
// sign-in since is seen. Unknown (the stash reader is off, so the op is missing)
// shows the hint too. Not verified online: that waits on pathofexile.com.
const signedIn = ref<boolean | null>(null)
const weightedCount = computed(() => groups.value.filter(g => isWeighted(g.type)).length)
watch(weightedCount, async (n, was) => {
  if (!n || (was ?? 0) >= n) return
  try {
    const auth = await hostRequest('stash-auth-status', {})
    signedIn.value = auth.signedIn
  } catch { /* unknown: no hint */ }
}, { immediate: true })
</script>

<style>
.w-add-sec {
  display: flex; align-items: center; gap: 8px;
  margin-top: 4px; padding: 0 6px;
  font-size: max(var(--w-fs-xs), .75em); letter-spacing: .06em; text-transform: uppercase;
  color: var(--w-gold);
}
.w-add-sec::before, .w-add-sec::after {
  content: ''; flex: 1; height: 1px;
  background: linear-gradient(90deg, transparent, var(--w-gold-fade), transparent);
}
.w-add-group { margin: 3px 0; border: 1px solid var(--w-line); }
.w-add-g-not { border-color: rgba(192, 88, 74, .6); }
.w-add-ghead {
  display: flex; align-items: center; gap: 6px;
  padding: 2px 6px; border-bottom: 1px solid var(--w-line);
  background: rgba(0, 0, 0, .25);
  font-size: max(var(--w-fs-xs), .8em);
}
.w-add-type {
  flex: none; white-space: nowrap;
  border: 1px solid var(--w-gold-fade); padding: 0 6px;
  color: var(--w-gold-hi, var(--w-fg));
}
.w-add-type i { font-size: .8em; opacity: .8; }
.w-add-g-not .w-add-type { border-color: rgba(192, 88, 74, .8); color: #ff9b8a; }
.w-add-glabel { flex: 1; min-width: 0; color: var(--w-dim); }
.w-add-menu {
  display: grid; width: max-content; max-width: 100%;
  margin: 2px 6px 4px;
  border: 1px solid var(--w-gold-fade); background: var(--w-panel-solid);
  font-size: max(var(--w-fs-xs), .85em);
}
.w-add-menu button { display: flex; gap: 12px; justify-content: space-between; padding: 2px 10px; text-align: left; }
.w-add-menu button small { color: var(--w-dim); }
.w-add-menu button.on, .w-add-menu button:hover, .w-add-menu button:focus-visible {
  background: linear-gradient(90deg, rgba(175, 140, 80, .28), rgba(175, 140, 80, .06));
  color: var(--w-gold-hi, var(--w-fg));
}
.w-add-row {
  display: flex; align-items: center; gap: 6px;
  padding: 3px 6px;
}
.w-add-row + .w-add-row { border-top: 1px solid var(--w-line); }
.w-add-row.w-add-off .w-add-text { opacity: .5; }
.w-add-check { display: flex; color: var(--w-gold-hi, var(--w-fg)); }
.w-add-off .w-add-check { color: var(--w-dim); }
.w-add-kind {
  flex: none; font-size: max(var(--w-fs-xs), .7em); color: var(--w-dim);
  text-transform: lowercase; min-width: 3.2em;
}
.w-add-text { flex: 1; min-width: 0; text-align: center; }
.w-add-num { width: 4.2em; flex: none; }
.w-add-weight { width: 3em; }
.w-add-times { flex: none; color: var(--w-dim); }
.w-add-x { flex: none; color: var(--w-dim); padding: 0 2px; }
.w-add-x:hover { color: var(--w-fg); }
.w-add-ghint { padding: 2px 8px 3px; color: var(--w-dim); font-size: max(var(--w-fs-xs), .75em); font-style: italic; }
.w-add-main { display: flex; align-items: flex-start; justify-content: flex-end; gap: 6px; }
.w-add-main-search { flex: 1; min-width: 0; }
.w-add-newgroup {
  flex: none; margin-top: 4px; padding: 0 8px;
  border: 1px dashed var(--w-gold-fade); color: var(--w-gold);
  font-size: max(var(--w-fs-xs), .8em);
}
.w-add-newgroup:hover { color: var(--w-gold-hi, var(--w-fg)); }
.w-add-line {
  display: flex; align-items: center; gap: 6px;
  margin-top: 2px; padding: 3px 6px;
  border-top: 1px dashed var(--w-line);
}
.w-add-line.w-add-focus {
  background: rgba(0, 0, 0, .45);
  box-shadow: inset 0 0 0 1px var(--w-gold-fade);
  border-top-color: transparent;
}
.w-add-ic { width: 20px; text-align: center; font-size: .7em; color: var(--w-dim); }
.w-add-input {
  flex: 1; min-width: 0; background: transparent; border: 0; outline: 0;
  color: var(--w-fg); font: inherit; padding: 2px 0;
}
.w-add-input::placeholder { color: var(--w-dim); font-style: italic; opacity: .8; }
.w-add-drop {
  margin: 0 2px 2px;
  border: 1px solid var(--w-gold-fade);
  background: var(--w-panel-solid);
  padding-bottom: 2px;
}
.w-add-chips {
  display: flex; flex-wrap: wrap; gap: 4px;
  padding: 4px 8px 5px; border-bottom: 1px solid var(--w-line);
}
.w-add-chips button {
  font-size: max(var(--w-fs-xs), .75em); padding: 1px 7px;
  border: 1px solid var(--w-line); color: var(--w-dim);
}
.w-add-chips button.on { border-color: var(--w-gold); color: var(--w-gold-hi, var(--w-fg)); }
.w-add-chips button.none { opacity: .4; }
.w-add-opt { display: flex; align-items: baseline; gap: 8px; padding: 3px 8px; cursor: pointer; }
.w-add-opt-text { flex: 1; min-width: 0; }
.w-add-opt-grants { margin-left: 8px; font-size: max(var(--w-fs-xs), .75em); color: var(--w-dim); }
.w-add-opt-build { flex: none; align-self: center; font-size: max(var(--w-fs-xs), .7em); color: var(--w-accent); }
.w-add-opt-kind { flex: none; font-size: max(var(--w-fs-xs), .7em); color: var(--w-dim); }
/* A rune or soul core found by its name: its icon, its name lit, then the line it gives. */
.w-add-opt-icon { width: 1.5em; height: 1.5em; flex: none; align-self: center; object-fit: contain; }
.w-add-opt-rune { color: var(--w-gold-hi, var(--w-fg)); }
.w-add-opt.sel { background: linear-gradient(90deg, rgba(175, 140, 80, .28), rgba(175, 140, 80, .06)); }
.w-add-sep {
  padding: 4px 8px 2px; margin-top: 2px; border-top: 1px solid var(--w-line);
  font-size: max(var(--w-fs-xs), .7em); color: var(--w-dim); text-transform: uppercase; letter-spacing: .04em;
}
.w-add-opt[data-add-usual="no"] .w-add-opt-text { opacity: .7; }
.w-add-none { padding: 3px 8px; color: var(--w-dim); font-style: italic; }
.w-add-foot {
  display: flex; gap: 12px; padding: 3px 8px 0;
  border-top: 1px solid var(--w-line);
  font-size: max(var(--w-fs-xs), .7em); color: var(--w-dim);
}
</style>
