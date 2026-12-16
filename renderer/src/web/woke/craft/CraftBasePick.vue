<template>
  <!-- One type's bases as long rows (Guy, 16 Dec): its art, level, base stats
       and implicit; defence toggles, a search, best or by level. -->
  <div :class="$style.pick" data-craft-base-pick>
    <div :class="$style.bar">
      <span v-if="defences.length > 1" :class="$style.defs">
        <button
          v-for="d in defences" :key="d"
          :class="[$style.def, { [$style.on]: on.has(d) }]"
          :aria-pressed="on.has(d)"
          :title="`Only ${DEFENCE_NAMES[d]} bases; turn on two for that hybrid`"
          :data-craft-def="d"
          @click="flip(d)"><i :class="$style[d]" />{{ DEFENCE_NAMES[d] }}</button>
      </span>
      <input ref="box" v-model="query" class="w-input" :class="$style.search" placeholder="Search bases or implicits…" data-craft-base-search>
      <span :class="$style.sort">
        <button v-for="s in SORTS" :key="s.id" class="w-chip" :class="{ on: sort === s.id }" :title="s.title" :data-craft-base-sort="s.id" @click="sort = s.id">{{ s.label }}</button>
      </span>
    </div>
    <div :class="$style.list">
      <button
        v-for="b in shown" :key="b.name"
        v-item-tip="{ name: b.name, delay: 400 }"
        :class="[$style.row, { [$style.cur]: b.name === modelValue }]"
        :data-craft-base="b.name"
        @click="emit('pick', b)">
        <WIcon :item="b.name" size="md" fallback="fas fa-cube" title="" />
        <span :class="$style.name">{{ b.name }}</span>
        <span class="w-num w-dim" :class="$style.lvl">{{ b.level ? `lvl ${b.level}` : '' }}</span>
        <span :class="$style.stats" class="w-num">
          <template v-if="b.weapon">
            <span>{{ b.weapon.min }}–{{ b.weapon.max }}</span>
            <span v-for="e in b.weapon.ele" :key="e.type" :class="$style[`dmg_${e.type}`]" :title="`${e.type[0].toUpperCase() + e.type.slice(1)} damage: part of the base's damage`">+{{ e.min }}–{{ e.max }}</span>
            <span class="w-dim">{{ b.weapon.aps.toFixed(2) }}/s</span>
            <span class="w-dim">{{ b.weapon.crit }}% crit</span>
            <b>{{ b.weapon.dps }} pDPS</b>
            <span v-if="b.weapon.edps" class="w-dim" data-craft-base-edps>+{{ b.weapon.edps }} {{ b.weapon.ele.length === 1 ? b.weapon.ele[0].type : 'ele' }}</span>
          </template>
          <template v-else-if="b.defences.length">
            <span v-for="d in b.defences" :key="d" :class="$style.dstat"><i :class="$style[d]" />{{ statOf(b, d) }}</span>
          </template>
        </span>
        <span :class="$style.imp" :title="b.implicits.join('\n')">{{ short(b.implicits.join(' · ')) }}</span>
      </button>
      <div v-if="!shown.length" class="w-dim" :class="$style.none">No base matches. Turn a toggle off.</div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { WIcon, vItemTip } from '../ui'
import { DEFENCE_NAMES, fitsToggles, type CraftBase, type Defence } from './setup'

const props = defineProps<{ bases: CraftBase[], modelValue?: string | null, focus?: boolean }>()
const emit = defineEmits<{ pick: [CraftBase] }>()

const SORTS = [
  { id: 'best', label: 'Best', title: 'Highest physical DPS (base, before mods) or defences first' },
  { id: 'level', label: 'Level', title: 'Highest drop level first' }
] as const
const query = ref('')
const sort = ref<'best' | 'level'>('best')
const on = ref(new Set<Defence>())
const box = ref<HTMLInputElement | null>(null)
// The toggles this type has use for (rings have none).
const defences = computed(() => (['ar', 'ev', 'es', 'ward'] as const).filter(d => props.bases.some(b => b.defences.includes(d))))
watch(() => props.bases, () => { on.value = new Set() })
function flip (d: Defence) {
  const next = new Set(on.value)
  if (next.has(d)) next.delete(d)
  else next.add(d)
  on.value = next
}
// A long implicit is cut in the row (its title has it whole): the row stays inside a narrow window.
const short = (t: string) => t.length > 44 ? `${t.slice(0, 43).trimEnd()}…` : t
const LINE: Record<Defence, string> = { ar: 'Armour:', ev: 'Evasion Rating:', es: 'Energy Shield:', ward: 'Ward:' }
const statOf = (b: CraftBase, d: Defence) => b.props.find(p => p.startsWith(LINE[d]))?.slice(LINE[d].length).trim() ?? ''
const shown = computed(() => {
  const words = query.value.toLowerCase().split(/\s+/).filter(Boolean)
  const list = props.bases.filter(b => fitsToggles(b, on.value) && words.every(w => b.name.toLowerCase().includes(w) || b.implicits.some(l => l.toLowerCase().includes(w))))
  return list.sort(sort.value === 'best'
    ? (a, b) => b.rank - a.rank || b.level - a.level || a.name.localeCompare(b.name)
    : (a, b) => b.level - a.level || b.rank - a.rank || a.name.localeCompare(b.name))
})
onMounted(() => { if (props.focus) box.value?.focus() })
</script>

<style module>
.pick { display: flex; flex-direction: column; gap: var(--w-s1); min-width: 0; }
.bar { display: flex; align-items: center; gap: var(--w-s2); min-width: 0; }
.defs { display: inline-flex; gap: 3px; flex: none; }
.def { display: inline-flex; align-items: center; gap: 5px; padding: 1px 8px; font-size: var(--w-fs-sm); border: 1px solid var(--w-border); border-radius: var(--w-r-sm); color: var(--w-text-dim); white-space: nowrap; }
.def.on { color: var(--w-text); border-color: var(--w-accent); background: var(--w-chip-on, rgba(217, 178, 90, 0.12)); }
.ar, .ev, .es, .ward { display: inline-block; width: 8px; height: 8px; border-radius: 50%; flex: none; }
.ar { background: #d05a4a; }
.ev { background: #5fb85a; }
.es { background: #5a8fe0; }
.ward { background: #c9a14a; }
.search { flex: 1 1 8rem; min-width: 6rem; }
.sort { display: inline-flex; gap: 2px; flex: none; }
.list { display: flex; flex-direction: column; max-height: 22rem; overflow-y: auto; overflow-x: hidden; border: 1px solid var(--w-border); border-radius: var(--w-r-sm); }
.row { display: grid; min-width: 0; grid-template-columns: 2rem minmax(7rem, 13rem) 3.5rem auto minmax(0, 1fr); gap: var(--w-s2); align-items: center; text-align: left; padding: 2px var(--w-s2); font-size: var(--w-fs-md); border-bottom: 1px solid var(--w-line-soft, rgba(212, 166, 74, 0.07)); }
.row:hover { background: var(--w-row-fade, rgba(255, 255, 255, 0.05)); }
.row.cur { background: var(--w-chip-on, rgba(217, 178, 90, 0.15)); color: var(--w-gold, #d9b25a); }
.name { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.lvl { font-size: var(--w-fs-sm); text-align: right; }
.stats { display: inline-flex; gap: var(--w-s2); font-size: var(--w-fs-sm); white-space: nowrap; }
.dstat { display: inline-flex; align-items: center; gap: 4px; }
.dmg_fire { color: var(--w-mod-fire, #e0703a); }
.dmg_cold { color: var(--w-mod-cold, #5aa6e0); }
.dmg_lightning { color: var(--w-mod-lightning, #e8d04a); }
.dmg_chaos { color: var(--w-mod-chaos, #c45ad0); }
.imp { min-width: 0;  font-size: var(--w-fs-sm); color: var(--w-mod-implicit, #8888ff); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.none { padding: var(--w-s2); font-size: var(--w-fs-sm); }
</style>
