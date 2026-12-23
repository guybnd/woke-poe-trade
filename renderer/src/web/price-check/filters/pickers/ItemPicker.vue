<template>
  <div :class="$style.box" data-item-picker :data-picker="filter.kind" data-goto-spot="item-picker">
    <div :class="$style.head">
      <button type="button" role="checkbox" :aria-checked="!filter.disabled" data-picker-on
        :class="[$style.tick, { [$style.on]: !filter.disabled }]"
        :title="`Search by the ${def.title.toLowerCase()} below. Off, the search leaves them out.`"
        @click="filter.disabled = !filter.disabled">
        <i :class="filter.disabled ? 'far fa-square' : 'fas fa-check-square'" />
        <span>{{ def.title }}</span>
      </button>
      <!-- Forbidden: whose notables to list (Guy: swap class from a dropdown). -->
      <select v-if="list?.sets" v-model="set" :class="$style.select" data-picker-set aria-label="Class">
        <option v-for="s of list.sets" :key="s.id" :value="s.id">{{ s.label }}</option>
      </select>
      <span v-if="def.max > 1" :class="$style.count">{{ filter.picks.length }}/{{ def.max }}</span>
    </div>

    <div :class="[$style.body, { [$style.off]: filter.disabled }]">
      <!-- A short list: every option on show, the picked ones lit. -->
      <div v-if="def.look === 'chips'" :class="$style.chips">
        <button v-for="o of shownOptions" :key="o.key" type="button" role="checkbox" :aria-checked="picked(o.key)" :data-pick="o.key"
          :class="[$style.chip, { [$style.on]: picked(o.key) }]"
          :disabled="!picked(o.key) && full && def.max > 1"
          :title="o.lines || o.gem ? undefined : o.label" v-mod-tip="tipOf(o)" v-item-tip="gemTip(o)"
          :data-no-item-tip="o.gem ? undefined : 'a jewel option, not an item: its lines show on hover'"
          @click="toggle(o.key)"><PickIcon :option="o" />{{ chipLabel(o.label) }}</button>
        <span v-if="!list" :class="$style.loading">Loading the list…</span>
      </div>

      <!-- A long list: the picks, then a box to add more by typing. -->
      <template v-else>
        <div v-for="k of filter.picks" :key="k" :class="$style.row" :data-picked="k">
          <button type="button" :class="$style.rowTick" :aria-label="`Take ${labelOf(k)} out of the search`" @click="toggle(k)">
            <i class="fas fa-check-square" />
          </button>
          <span :class="[$style.name, { [$style.desecrated]: desecrated }]" v-mod-tip="tipOf(optionOf(k))" v-item-tip="gemTip(optionOf(k))"
            :data-no-item-tip="optionOf(k)?.gem ? undefined : 'a mod or notable, not an item: its lines show on hover'"><PickIcon v-if="optionOf(k)" :option="optionOf(k)!" />{{ labelOf(k) }}</span>
          <span v-if="optionOf(k)?.group" :class="[$style.group, { [$style.sigil]: desecrated }]">{{ optionOf(k)!.group }}</span>
          <button v-if="filter.kind === 'megalo'" type="button" data-picker-must
            :class="[$style.must, { [$style.on]: isMust(k) }]"
            :title="isMust(k) ? 'Must: the jewel has this notable. Click to make it a Want.' : wantTitle"
            @click="toggleMust(k)">{{ isMust(k) ? 'Must' : 'Want' }}</button>
        </div>
        <div :class="$style.add">
          <i class="fas fa-plus" :class="$style.addIcon" />
          <input ref="input" v-model="query" type="text" :class="$style.input" data-picker-add
            :placeholder="full && def.max > 1 ? `${def.max} picked: take one out to add another` : addText"
            :disabled="full && def.max > 1"
            @focus="open = true" @blur="close" @keydown.down.prevent="move(1)" @keydown.up.prevent="move(-1)"
            @keydown.enter.prevent="pickActive" @keydown.esc="open = false">
        </div>
        <div v-if="open && !(full && def.max > 1)" :class="$style.menu" data-picker-menu role="listbox">
          <div v-if="!list" :class="$style.loading">Loading the list…</div>
          <div v-else-if="!matches.length" :class="$style.loading">Nothing matches "{{ query }}".</div>
          <template v-for="({ option: o, line }, i) of matches" :key="o.key">
            <!-- Name matches under their groups; effect matches after, under one head, each with its group in its line. -->
            <div v-if="line ? i === 0 || !matches[i - 1].line : i === 0 || o.group !== matches[i - 1].option.group" v-show="line || o.group"
              :class="[$style.menuHead, { [$style.sigilHead]: desecrated && !line }]">{{ line ? 'By what it does' : o.group }}</div>
            <button type="button" role="option" :aria-selected="i === active" :data-pick-option="o.key"
              :class="[$style.option, { [$style.active]: i === active }]"
              v-mod-tip="tipOf(o)" v-item-tip="gemTip(o)" :data-no-item-tip="o.gem ? undefined : 'a mod or notable, not an item: its lines show on hover'"
              @mousedown.prevent="add(o.key)"><PickIcon :option="o" /><span :class="$style.optionText"><span :class="{ [$style.desecrated]: desecrated }">{{ o.label.replace(/\n/g, ' · ') }}</span><span v-if="line" :class="$style.why" data-pick-why>{{ o.group ? `${o.group} · ${line}` : line }}</span></span></button>
          </template>
          <div v-if="more" :class="$style.loading">{{ more }} more: type to narrow.</div>
        </div>
      </template>

      <!-- PoE 2's Megalomaniac has 2 or 3 notables: how many of the picks to ask for (Guy's pick, 23 Dec 2026). -->
      <div v-if="megalo?.choice" :class="$style.foot" data-picker-match>
        <span :class="$style.label">At least</span>
        <w-segmented :model-value="String(filter.need)" :options="MATCH_OPTIONS" @update:model-value="filter.need = Number($event)" />
        <span :class="$style.label">of these {{ filter.picks.length }}</span>
      </div>
      <!-- At least N of the picks (a cluster jewel's notables). -->
      <div v-if="def.count && filter.picks.length > 1" :class="$style.foot" data-picker-need>
        <span :class="$style.label">At least</span>
        <span :class="$style.step">
          <button type="button" aria-label="Fewer" :disabled="need <= 1" @click="filter.need = need - 1">-</button>
          <span :class="$style.val">{{ need }}</span>
          <button type="button" aria-label="More" :disabled="need >= filter.picks.length" @click="filter.need = need + 1">+</button>
        </span>
        <span :class="$style.label">of these {{ filter.picks.length }}</span>
      </div>
      <!-- A cluster's passives (any number, Guy), or Prism's skill level. -->
      <div v-if="filter.num" :class="$style.foot" data-picker-num>
        <span :class="$style.label">{{ filter.kind === 'cluster' ? 'Passives' : 'Level' }}</span>
        <input v-model.number="filter.num.min" type="number" min="0" :class="$style.num" placeholder="min" aria-label="Min">
        <span :class="$style.label">to</span>
        <input v-model.number="filter.num.max" type="number" min="0" :class="$style.num" placeholder="any" aria-label="Max">
      </div>
      <!-- Forbidden: the other jewel of the pair, with the same notable. -->
      <div v-if="filter.kind === 'forbidden' && filter.picks.length" :class="$style.foot">
        <button type="button" :class="$style.pair" data-picker-pair
          :title="`Price check a ${otherJewel} that allocates ${labelOf(filter.picks[0])}`"
          data-no-item-tip="opens the other jewel's price check"
          @click="pairCheck">
          <i class="fas fa-link" /> Price the {{ otherJewel }} for it
        </button>
      </div>
      <div v-if="loadError" :class="$style.loading">{{ loadError }}</div>
    </div>
  </div>
</template>

<script setup lang="ts">
// An item picker in the price check (pickers.ts has the search, options.ts
// the lists). Guy's picks, 21 Dec 2026: a short list as chips, a long one as
// picks with an Add box you can type into; a cluster jewel's notables from
// its enchant only; Forbidden by class, with the pair's other jewel.
import { computed, ref, shallowRef, watch } from 'vue'
import type { ParsedItem } from '@/parser'
import type { PickerFilter } from '../interfaces'
import { PICKERS, megaloWants } from './pickers'
import { keyLabel, pickList } from './options'
import type { PickList, PickOption } from './options'
import { vModTip } from '@/web/woke/ui/tooltip/mod-line-tip'
import type { ModLine } from '@/web/woke/ui/tooltip/mod-line-tip'
import { vItemTip } from '@/web/woke/ui/tooltip/item-tip'
import PickIcon from './PickIcon.vue'
import WSegmented from '@/web/woke/ui/WSegmented.vue'
import { matchOptions } from './match'

const props = defineProps<{ filter: PickerFilter, item: ParsedItem }>()

const def = computed(() => PICKERS.find(p => p.kind === props.filter.kind)!)
const list = shallowRef<PickList | null>(null)
const loadError = ref<string | null>(null)
const set = ref<string | undefined>(undefined)

watch(() => [props.item, props.filter.kind] as const, async ([item, kind]) => {
  list.value = null
  loadError.value = null
  try {
    const got = await pickList(kind, item)
    if (props.item !== item) return
    list.value = got
    set.value = got.set ?? got.sets?.[0]?.id
  } catch {
    loadError.value = kind === 'forbidden'
      ? "Couldn't read the notables: the passive tree isn't downloaded yet. Open PoB builds once to get it."
      : "Couldn't read this item's list."
  }
}, { immediate: true })

const byKey = computed(() => new Map((list.value?.options ?? []).map(o => [o.key, o])))
const optionOf = (k: string) => byKey.value.get(k)
const labelOf = (k: string) => optionOf(k)?.label.replace(/\n/g, ' · ') ?? keyLabel(k)
const shownOptions = computed(() => (list.value?.options ?? []).filter(o => !set.value || !o.cls || o.cls === set.value))

const picked = (k: string) => props.filter.picks.includes(k)
const full = computed(() => props.filter.picks.length >= def.value.max)
const need = computed(() => Math.max(1, Math.min(props.filter.need ?? props.filter.picks.length, props.filter.picks.length)))

function add (k: string) {
  const f = props.filter
  if (picked(k)) return
  if (def.value.max === 1) f.picks = [k]
  else if (f.kind === 'pale') {
    // One Affinity per tier: a new one takes its tier's place.
    const tier = optionOf(k)?.group
    f.picks = [...f.picks.filter(p => optionOf(p)?.group !== tier), k]
  } else if (!full.value) f.picks = [...f.picks, k]
  if (f.kind === 'megalo' && (f.must?.length ?? 0) < 3) f.must = [...(f.must ?? []), k]
  if (def.value.count) f.need = Math.min(f.need ?? f.picks.length, f.picks.length)
  f.disabled = false
  query.value = ''
}
function toggle (k: string) {
  const f = props.filter
  if (picked(k)) {
    f.picks = f.picks.filter(p => p !== k)
    if (f.must) f.must = f.must.filter(p => p !== k)
    if (def.value.count && f.need != null) f.need = Math.min(f.need, Math.max(1, f.picks.length))
  } else add(k)
}
const megalo = computed(() => props.filter.kind === 'megalo' ? megaloWants(props.filter) : null)
const MATCH_OPTIONS = [
  { value: '2', label: '2', title: 'The jewel has at least 2 of these, a Must included. Finds jewels with only two notables too.' },
  { value: '3', label: '3', title: 'The jewel has 3 of these, a Must included.' }
]
const wantTitle = computed(() => megalo.value?.choice
  ? 'Want: counts towards the number below. Click to make it a Must.'
  : 'Want: one of the Wants fills each slot the Musts leave. Click to make it a Must.')
const isMust = (k: string) => Boolean(props.filter.must?.includes(k))
function toggleMust (k: string) {
  const f = props.filter
  f.must = isMust(k) ? f.must!.filter(p => p !== k) : [...(f.must ?? []), k].slice(-3)
}

// The Add box: typing narrows (Guy: "allow typing to narrow the list").
const query = ref('')
const open = ref(false)
const active = ref(0)
const LIMIT = 80
// Names first, then options whose effect has the words, with that line (match.ts).
const allMatches = computed(() => matchOptions(shownOptions.value.filter(o => !picked(o.key)), query.value))
const matches = computed(() => allMatches.value.slice(0, LIMIT))
const more = computed(() => Math.max(0, allMatches.value.length - LIMIT))
watch(query, () => { active.value = 0; open.value = true })
function move (d: number) { active.value = Math.max(0, Math.min(matches.value.length - 1, active.value + d)) }
function pickActive () { const m = matches.value[active.value]; if (m) add(m.option.key) }
function close () { setTimeout(() => { open.value = false }, 0) }
const addText = computed(() => ({
  keystone: 'Add a keystone: type to search',
  megalo: 'Add a notable: type to search',
  forbidden: 'Pick the notable: type to search',
  pale: 'Add an Affinity: type to search',
  grip: 'Add a mod: type to search (Amanamu, Kurgal, Ulaman)',
  lich: 'Add a mod or its skill: type to search',
  cane: 'Add an unveiled mod: type to search',
  prism: 'Pick the skill: type to search',
  auls: 'Pick the aura: type to search',
  imbued: 'Pick the support: type to search'
} as Record<string, string>)[props.filter.kind] ?? 'Add: type to search')

// Chips name the ring or class alone ("Large", "Templar").
const chipLabel = (label: string) => label.replace(/^Only affects Passives in /, '').replace(/ Ring$/, '').replace(/^Upgrades Radius to /, '')

// A gem option (an aura, a skill, a support) shows the gem's own tooltip.
const gemTip = (o: PickOption | undefined) => o?.gem ? { name: o.gem } : null
// Kulemak's mods in the Abyss green Woke uses for desecrated mods, the lord as a tag (Guy's art pick).
const desecrated = computed(() => ['grip', 'lich'].includes(props.filter.kind))

function tipOf (o: PickOption | undefined): ModLine | null {
  if (!o?.lines?.length) return null
  return { text: o.lines, head: o.group && o.cls ? `${o.label} · ${o.group}` : o.label }
}

const otherJewel = computed(() => props.item.info.refName === 'Forbidden Flame' ? 'Forbidden Flesh' : 'Forbidden Flame')
async function pairCheck (e: MouseEvent) {
  const node = Number(props.filter.picks[0]?.split('|')[1])
  const [F, { openPriceCheck, elementPoint }] = await Promise.all([
    import('@/web/woke/forbidden/notables'),
    import('@/web/woke/ui/tooltip/item-price-check')
  ])
  const o = optionOf(props.filter.picks[0])
  if (!o || !node) return
  const n = { name: o.label, node, cls: o.cls, group: o.group ?? '', stats: o.lines ?? [], flameStat: '', fleshStat: '' } as import('@/web/woke/forbidden/notables').ForbiddenNotable
  const jewel = otherJewel.value === F.FLAME ? 'flame' : 'flesh'
  openPriceCheck({ name: otherJewel.value, text: F.jewelText(n, jewel) }, elementPoint(e)).catch(() => {})
}
</script>

<style module>
.box { margin-bottom: 8px; border: 1px solid var(--w-line); border-radius: var(--w-r-sm, 3px); background: var(--w-well); }
.head { display: flex; align-items: center; gap: 8px; padding: 3px 8px; border-bottom: 1px solid var(--w-line); }
.tick { display: flex; align-items: center; gap: 6px; color: var(--w-dim); }
.tick.on, .tick:hover { color: var(--w-fg); }
.select { margin-left: 4px; padding: 0 4px; background: var(--w-input, rgba(0, 0, 0, .3)); color: var(--w-fg); border: 1px solid var(--w-line); border-radius: var(--w-r-sm, 3px); }
.count { margin-left: auto; font-size: var(--w-fs-xs, .8em); color: var(--w-dim); }
.body { position: relative; padding: 4px 0; }
.chips { display: flex; flex-wrap: wrap; gap: 4px; padding: 0 8px; }
.chip { display: inline-flex; align-items: center; gap: 4px; padding: 0 8px; line-height: 1.6; border: 1px solid var(--w-line); border-radius: 999px; color: var(--w-dim); }
.chip:hover:not(:disabled) { color: var(--w-fg); border-color: var(--w-line-strong, var(--w-line)); }
.chip.on { color: var(--w-accent); border-color: var(--w-accent); }
.chip:disabled { opacity: .4; }
.row { display: grid; grid-template-columns: 1rem minmax(0, 1fr) auto auto; align-items: center; gap: 6px; padding: 0 8px; line-height: 1.55; }
.row:nth-child(odd) { background: rgba(255, 255, 255, .025); }
.rowTick i { color: var(--w-accent); }
.name { display: flex; align-items: center; gap: 6px; min-width: 0; color: var(--w-accent); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.desecrated { color: var(--w-mod-desecrated); }
.sigil { padding: 0 5px; border: 1px solid var(--w-mod-desecrated); border-radius: 999px; color: var(--w-mod-desecrated); }
.sigilHead { color: var(--w-mod-desecrated); }
.group { font-size: var(--w-fs-xs, .8em); color: var(--w-dim); white-space: nowrap; }
.must { padding: 0 6px; font-size: var(--w-fs-xs, .8em); border: 1px solid var(--w-line); border-radius: var(--w-r-sm, 3px); color: var(--w-dim); }
.must.on { color: var(--w-accent); border-color: var(--w-accent); }
.add { display: flex; align-items: center; gap: 6px; padding: 2px 8px; }
.addIcon { color: var(--w-dim); font-size: .8em; }
.input { flex: 1; min-width: 0; padding: 1px 4px; background: transparent; color: var(--w-fg); border-bottom: 1px solid var(--w-line); }
.input::placeholder { color: var(--w-dim); }
.menu { max-height: 14rem; overflow-y: auto; margin: 2px 8px 0; border: 1px solid var(--w-line-strong, var(--w-line)); border-radius: var(--w-r-sm, 3px); background: var(--w-bg, #111); }
.menuHead { padding: 2px 8px 0; font-size: var(--w-fs-xs, .8em); color: var(--w-dim); border-top: 1px solid var(--w-line); }
.menuHead:first-child { border-top: 0; }
.option { display: flex; align-items: center; gap: 6px; width: 100%; padding: 0 8px; text-align: left; line-height: 1.55; color: var(--w-fg); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.option:hover, .option.active { background: rgba(255, 255, 255, .08); }
/* The name, then the effect line that matched the query, dimmer. */
.optionText { display: flex; flex-direction: column; min-width: 0; }
.optionText > span { overflow: hidden; text-overflow: ellipsis; }
.why { font-size: var(--w-fs-xs, .8em); line-height: 1.3; color: var(--w-dim); padding-bottom: 2px; }
.loading { padding: 2px 8px; font-size: var(--w-fs-xs, .8em); color: var(--w-dim); }
.foot { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; padding: 4px 8px 0; }
.label { font-size: var(--w-fs-xs, .8em); color: var(--w-dim); }
.step { display: inline-flex; align-items: center; border: 1px solid var(--w-line-strong, var(--w-line)); border-radius: var(--w-r-sm, 3px); }
.step button { padding: 0 8px; color: var(--w-fg); }
.step button:disabled { opacity: .35; }
.val { min-width: 1.75rem; padding: 0 6px; text-align: center; color: var(--w-accent); border-inline: 1px solid var(--w-line); }
.num { width: 3.5rem; padding: 0 4px; background: transparent; color: var(--w-accent); border: 1px solid var(--w-line); border-radius: var(--w-r-sm, 3px); }
.pair { display: inline-flex; align-items: center; gap: 6px; font-size: var(--w-fs-xs, .8em); color: var(--w-dim); }
.pair:hover { color: var(--w-fg); }
.off { opacity: .5; }
</style>
