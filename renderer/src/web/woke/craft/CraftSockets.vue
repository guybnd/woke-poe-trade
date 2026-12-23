<template>
  <!-- What the sockets can hold: hover a rune to see it on the item. -->
  <div :class="[css.side, isShut(fold) && css.shut]" data-craft-socketed>
    <div :class="css.sideHead" data-craft-fold @click="flip(fold)"><span><span :class="css.fold"><WFoldCaret :open="!isShut(fold)" /></span>Socketed</span><span :class="$style.count" @click.stop>
      <button class="w-icon-btn" :disabled="item.corrupted || !free" title="Take a free socket off" aria-label="Take a socket off" data-craft-socket-less @click="emit('sockets', -1)"><i class="fas fa-minus" /></button>
      <span :class="css.use" title="Sockets in use, of all" data-craft-socket-count>{{ item.sockets - free }}/{{ item.sockets }}</span>
      <button class="w-icon-btn" :disabled="item.corrupted || item.sockets >= max" :title="`Add a socket (up to ${max}; most gear has 1 or 2, a Vaal Orb can add one)`" aria-label="Add a socket" data-craft-socket-more @click="emit('sockets', 1)"><i class="fas fa-plus" /></button>
    </span></div>
    <div class="w-dim" :class="css.small">{{ head }}</div>
    <!-- What it holds now, each with a way out. -->
    <div :class="$style.held" :data-craft-runes-held="item.runes.length || item.runeLines.length ? '' : undefined">
      <span v-if="!item.runes.length && !item.runeLines.length" class="w-dim">No rune in it</span>
      <span v-for="(n, i) in item.runes" :key="i" :class="$style.heldRune"><WIcon :item="n" size="sm" fallback="fas fa-gem" title="" /><span v-item-tip="{ name: n }">{{ n }}</span><button class="w-icon-btn" :disabled="item.corrupted" title="Take it out" :aria-label="`Take out ${n}`" data-craft-unsocket @click="emit('unsocket', i)"><i class="fas fa-times" /></button></span>
      <button v-if="item.runeLines.length" class="w-btn" :disabled="item.corrupted" title="The copy doesn't say which runes it holds, so they come out together" data-craft-runes-out @click="emit('empty')">Take out its runes</button>
    </div>
    <section v-for="g in groups" :key="g.id" :class="[css.group, isShut(`r|${g.id}`) && css.shut]" :data-craft-rune-group="g.id">
      <CraftGroupHead :fold="`r|${g.id}`" tone="#8fd8ff" :title="g.title" :count="g.runes.length"><span v-if="g.sub" :class="css.headNote">{{ g.sub }}</span></CraftGroupHead>
      <div :class="$style.runeGrid">
        <div
          v-for="r in g.runes" :key="r.name"
          :class="$style.runeRow"
          data-craft-rune
          @mouseenter="emit('hover', r)"
          @mouseleave="emit('hover', null)">
          <WIcon :item="r.name" size="md" fallback="fas fa-gem" title="" />
          <span v-item-tip="{ name: r.name }" class="w-trunc">{{ r.name }}</span>
          <span :class="css.wrap">
            <span v-for="(l, j) in r.lines" :key="j" class="block"><CraftText :text="l" /></span>
            <span v-if="noteOf(r)" class="block w-accent" :class="css.small">{{ noteOf(r) }}</span>
          </span>
          <button class="w-btn" :disabled="item.corrupted || (!free && item.sockets >= max)" data-craft-socket @click="emit('socket', r)">Socket it</button>
        </div>
      </div>
    </section>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { WIcon, vItemTip } from '../ui'
import WFoldCaret from '../ui/WFoldCaret.vue'
import CraftGroupHead from './CraftGroupHead.vue'
import CraftText from './CraftText.vue'
import { flip, isShut } from './folds'
import { craftOnly } from './rune-craft-only'
import { freeSockets, type SimItem } from './sim'
import type { Rune, RuneGroup } from './poe2/runes'
import css from './craft-lists.module.css'

const props = defineProps<{ item: SimItem, runes: Rune[], fold: string, max: number }>()
const emit = defineEmits<{ hover: [Rune | null], socket: [Rune], sockets: [1 | -1], unsocket: [number], empty: [] }>()

const free = computed(() => freeSockets(props.item))
const GROUPS: Array<[RuneGroup, string, string]> = [
  ['special', 'Changes what the item can have', 'they change the lists, not only add a line'],
  ['legacy', 'Legacy runes', 'several lines each'],
  ['rune', 'Runes', 'the best tier of each'],
  ['named', 'Named runes', ''],
  ['core', 'Soul cores', ''],
  ['other', 'Idols and others', '']
]
// On a unique, runes that only change crafting fold away at the end (Guy, 20 Dec, pick B).
const groups = computed(() => {
  const away = props.item.rarity === 'unique' ? props.runes.filter(craftOnly) : []
  const kept = props.runes.filter(r => !away.includes(r))
  return [
    ...GROUPS.map(([id, title, sub]) => ({ id: id as string, title, sub, runes: kept.filter(r => r.group === id) })),
    { id: 'craftonly', title: 'Only matter when crafting', sub: 'no use on a unique', runes: away }
  ].filter(g => g.runes.length)
})
const head = computed(() => {
  const i = props.item
  if (i.corrupted) return 'Corrupted: no rune can be added now. Uncorrupt it above to try some.'
  if (i.runeLines.length) return 'Its sockets already hold runes (the copy shows their lines, not which runes). Hover one to compare. Add a socket for another, or take these out.'
  return `${free.value} of ${i.sockets} sockets free. Hover a rune to see it on the item and the DPS change.`
})
function noteOf (r: Rune) {
  const e = r.effect
  if (e.extra?.suffix) return `Room for ${e.extra.suffix} more suffix: full suffixes open up`
  if (e.extra?.prefix) return `Room for ${e.extra.prefix} more prefix`
  if (e.transform) return `Turns ${Object.keys(e.transform).join(', ')} modifiers to ${Object.values(e.transform)[0]}: hover to see the item`
  if (e.unlocks) return `Unlocks ${e.unlocks} modifiers: hover to light them under Prefixes and Suffixes`
  return ''
}
</script>

<style module>
.count { display: inline-flex; align-items: center; gap: var(--w-s1); }
.held { min-height: 24px; align-items: center; display: flex; flex-wrap: wrap; gap: var(--w-s1) var(--w-s3); font-size: var(--w-fs-md); }
.heldRune { display: inline-flex; align-items: center; gap: var(--w-s1); }
.runeGrid { display: grid; grid-template-columns: repeat(auto-fill, minmax(26rem, 1fr)); column-gap: 1px; background: var(--w-border); }
.runeGrid > .runeRow { background: var(--w-surface, #15120d); border-top: none; }
.runeRow + .runeRow { border-top: 1px solid rgba(255, 255, 255, 0.05); }
.runeRow { display: grid; grid-template-columns: auto 9rem minmax(0, 1fr) auto; gap: var(--w-s2); align-items: center; padding: 4px var(--w-s2); font-size: var(--w-fs-md); }
.runeRow img { width: 20px; height: 20px; object-fit: contain; }
.runeRow:hover { background: var(--w-row-fade, rgba(255, 255, 255, 0.04)); }
</style>
