<template>
  <WPanel title="Craft" icon="essence" :hotkey="config.hotkey" width="40rem" max-height="88vh" data-craft>
    <template #actions>
      <button class="w-icon-btn" :class="{ on: config.pinned }" :title="config.pinned ? 'Pinned: stays open. Click to unpin' : 'Pin: stay open when you go back to the game'" data-craft-pin @click="config.pinned = !config.pinned">
        <i class="fas fa-thumbtack" />
      </button>
      <button class="w-icon-btn" title="Close" @click="emit('close')"><i class="fas fa-times" /></button>
    </template>

    <WEmpty v-if="!item" :art="{ mechanic: 'essence' }">
      <template v-if="loadError">Couldn't load the mod list. Press <WKbd :keys="config.hotkey" /> again to retry.</template>
      <template v-else-if="notCraftable">{{ notCraftable }}</template>
      <template v-else>Hover an item in game and press <WKbd :keys="config.hotkey" /> to see what each currency can do to it.</template>
    </WEmpty>

    <div v-else :class="$style.layout">
      <div :class="$style.main">
        <!-- The item -->
        <div :class="$style.head">
          <div :class="[$style.name, `w-rarity-${item.rarity}`]" data-no-item-tip="the crafted item itself: its mods are listed below">{{ item.name }}</div>
          <div v-if="item.base !== item.name" :class="$style.base"><span v-item-tip="{ name: item.base }">{{ item.base }}</span></div>
          <div class="w-dim" :class="$style.meta">{{ item.itemClass }} · {{ rarityName }} · ilvl {{ item.itemLevel }}<template v-if="item.corrupted"> · <span class="w-down">Corrupted</span></template></div>
        </div>

        <!-- The currency picked -->
        <div v-if="action && outcome" :class="$style.picked" data-craft-picked>
          <div :class="$style.pickedTop">
            <WIcon :item="action.name" size="lg" />
            <div class="grow min-w-0">
              <div :class="$style.pickedName"><span v-item-tip="{ name: action.name }">{{ action.name }}</span></div>
              <div class="w-dim" :class="$style.small">{{ action.text }}</div>
            </div>
            <WPrice :chaos="price(action.name)" />
          </div>
          <div v-if="tierOptions.length > 1" :class="$style.row">
            <WSegmented :model-value="action.id" :options="tierOptions" @update:model-value="pick($event)" />
          </div>
          <div v-if="omenChoices.length" :class="$style.omens">
            <span class="w-dim" :class="$style.small">Omens:</span>
            <button
              v-for="o in omenChoices" :key="o.name"
              v-item-tip="{ name: o.name }"
              :class="[$style.omen, { [$style.on]: config.omens.includes(o.name) }]"
              :data-craft-omen="o.name"
              @click="toggleOmen(o.name)">
              <WIcon :item="o.name" size="md" :fallback="'fas fa-eye'" />
            </button>
          </div>
          <div v-if="activeOmens.length" :class="$style.small">
            <div v-for="o in activeOmens" :key="o.name" class="w-accent">{{ o.text }}</div>
          </div>
          <div v-if="!outcome.ok" class="w-down" :class="$style.why" data-craft-why>{{ outcome.why }}</div>
          <div v-if="outcome.forced" :class="$style.forced" data-craft-forced>
            <span class="w-dim">Guaranteed {{ outcome.forced.gen }}:</span> {{ outcome.forced.text.replace(/\n/g, ' / ') }}
          </div>
        </div>
        <div v-else class="w-dim" :class="$style.hint">Pick a currency on the right to see what it can add or remove.</div>

        <!-- Essences that give this kind of gear a mod -->
        <div v-if="showEssences && pool" :class="$style.essences" data-craft-essence-list>
          <div :class="$style.sideHead"><b>Essences</b><span class="w-dim">{{ essenceList.length }}</span></div>
          <button
            v-for="e in essenceList" :key="e.essence"
            v-item-tip="{ name: e.essence }"
            :class="[$style.essence, { [$style.on]: essence?.essence === e.essence }]"
            :data-craft-essence="e.essence"
            @click="pickEssence(e)">
            <WIcon :item="e.essence" size="sm" fallback="fas fa-flask" />
            <span :class="$style.essenceName">{{ e.essence }}</span>
            <span class="w-dim" :class="$style.essenceMod">{{ e.text.replace(/\n/g, ' / ') }}</span>
          </button>
        </div>

        <!-- Prefixes, then suffixes -->
        <section v-for="side in SIDES" :key="side" :class="$style.side" :data-craft-side="side">
          <div :class="$style.sideHead">
            <b>{{ side === 'prefix' ? 'Prefixes' : 'Suffixes' }} {{ slots.used[side] }}/{{ slots.limits[side] }}</b>
            <span v-if="slots.limits[side] > 0" :class="slots.free[side] ? 'w-up' : 'w-dim'">{{ slots.free[side] ? `${slots.free[side]} free` : 'full' }}</span>
          </div>
          <div v-for="(m, i) in modsOf(side)" :key="i" :class="$style.mod" :title="modTitle(m)">
            <span class="w-num w-dim" :class="$style.tier">{{ m.tier ? `T${m.tier}` : '' }}<span v-if="m.mod" class="w-faint">/{{ m.mod.tiers }}</span></span>
            <span :class="[$style.modText, modClass(m)]">
              <span v-for="(l, j) in m.lines" :key="j" class="block">{{ l }}</span>
              <span v-if="m.unrevealed" class="block w-dim">Unrevealed desecrated {{ m.gen }}</span>
            </span>
            <span v-if="removeChance(m) != null" class="w-down w-num" :class="$style.chance" :title="`Chance this modifier is removed`">−{{ pct(removeChance(m)!) }}</span>
          </div>
          <template v-if="outcome?.ok && outcome.adds[side].length">
            <div :class="[$style.addHead, outcome.destructive ? 'w-down' : 'w-up']">
              {{ addLabel }} ({{ outcome.adds[side].length }}):
            </div>
            <div v-for="l in outcome.adds[side]" :key="l.family + l.text" :class="$style.add" :title="ladderTitle(l)" data-craft-add>
              <span class="w-num w-dim" :class="$style.tier">{{ l.best === l.worst ? `T${l.best}` : `T${l.best}–T${l.worst}` }}</span>
              <span class="w-num" :class="[$style.chance, l.chance == null ? 'w-faint' : 'w-accent']">{{ l.chance == null ? (outcome.mode === 'none' ? '' : '?') : pct(l.chance) }}</span>
              <span :class="$style.modText"><span v-for="(t, j) in l.text.split('\n')" :key="j" class="block">{{ t }}</span></span>
            </div>
          </template>
        </section>

        <div v-if="outcome" :class="$style.notes">
          <div v-for="n in outcome.notes" :key="n">{{ n }}</div>
          <div v-if="outcome.unknown">{{ outcome.unknown }} modifier{{ outcome.unknown === 1 ? '' : 's' }} here have no known weight ("?"): the other chances read a little high.</div>
        </div>
        <div class="w-faint" :class="$style.notes">Tiers: the best this item level ({{ item.itemLevel }}) can roll. Hover a line for every tier. Data: {{ dataSource }}.</div>
      </div>

      <!-- Currencies -->
      <div :class="$style.rail" data-craft-rail>
        <button
          v-for="a in railActions" :key="a.id"
          v-item-tip="{ name: a.name }"
          :class="[$style.orb, { [$style.on]: baseId(a) === baseId(action) && !essence, [$style.off]: !usable(a) }]"
          :data-craft-action="a.id"
          @click="pick(a.id)">
          <WIcon :item="a.name" size="lg" fallback="fas fa-coins" />
        </button>
        <button
          v-if="pool && pool.essences.length"
          :class="[$style.orb, { [$style.on]: showEssences }]"
          title="Essences"
          data-craft-essences
          @click="showEssences = !showEssences">
          <WIcon mechanic="essence" size="lg" fallback="fas fa-flask" />
        </button>
      </div>

    </div>
  </WPanel>
</template>

<script setup lang="ts">
import { computed, shallowRef, watch } from 'vue'
import { parseClipboard } from '@/parser'
import { isPoe2Data } from '@/assets/data'
import { WPanel, WEmpty, WIcon, WKbd, WPrice, WSegmented, vItemTip } from '../ui'
import { usePrice } from '../shared/price'
import type { CraftWidget } from './widget'
import type { CraftPress } from './early'
import { ModPool, loadCraftModFile, type CraftGame, type CraftModFile, type EssenceMod, type Gen } from './pool'
import { matchMods, poe1KindOf, readCraftItem, type CraftItem, type ItemMod, type KindOf } from './item'
import { essenceOutcome, outcomeOf, slotsOf, type AddLine, type Outcome } from './engine'
import { actionsFor, omensFor, omensOf, type CraftAction } from './actions'

const props = defineProps<{ config: CraftWidget, press: CraftPress | null }>()
const emit = defineEmits<{ close: [] }>()

const SIDES: Gen[] = ['prefix', 'suffix']
const game: CraftGame = isPoe2Data() ? 'poe2' : 'poe1'
const ACTIONS = actionsFor(game)
const OMENS = omensFor(game)

const file = shallowRef<CraftModFile | null>(null)
const loadError = shallowRef(false)
const notCraftable = shallowRef<string | null>(null)
const item = shallowRef<CraftItem | null>(null)
const pool = shallowRef<ModPool | null>(null)
const essence = shallowRef<EssenceMod | null>(null)
const showEssences = shallowRef(false)
let kindOf: KindOf | null = null

async function read (press: CraftPress) {
  loadError.value = false
  notCraftable.value = null
  try {
    file.value ??= await loadCraftModFile(game)
    kindOf ??= game === 'poe2' ? (await import('./poe2/kind')).poe2KindOf : poe1KindOf
  } catch {
    loadError.value = true
    item.value = null
    return
  }
  const parsed = parseClipboard(press.clipboard).unwrapOr(null)
  if (!parsed) {
    item.value = null
    notCraftable.value = "Couldn't read that item."
    return
  }
  const raw = readCraftItem(game, press.clipboard, parsed, file.value, kindOf)
  if (!raw.kind) {
    item.value = null
    notCraftable.value = `No mod list for ${raw.itemClass || 'that item'} yet.`
    return
  }
  const p = new ModPool(game, raw.kind ?? '', file.value)
  pool.value = p
  item.value = matchMods(raw, p)
  essence.value = null
}
watch(() => props.press, (p) => { if (p) read(p) }, { immediate: true })

const rarityName = computed(() => item.value ? item.value.rarity[0].toUpperCase() + item.value.rarity.slice(1) : '')
const slots = computed(() => item.value ? slotsOf(item.value) : { limits: { prefix: 0, suffix: 0 }, used: { prefix: 0, suffix: 0 }, free: { prefix: 0, suffix: 0 } })
const modsOf = (side: Gen) => item.value?.mods.filter(m => m.gen === side) ?? []

// The rail: base orbs (Greater and Perfect are picked in the box), and the
// bones that take this item's class.
const railActions = computed(() => ACTIONS.filter(a => {
  if (a.id.includes(':') && a.op !== 'desecrate') return false
  if (a.op === 'desecrate') return !!item.value && !!a.classes?.test(item.value.itemClass) && a.name.startsWith('Preserved')
  return true
}))
const baseId = (a: CraftAction | null | undefined) => a ? (a.op === 'desecrate' ? 'bone' : a.id.split(':')[0]) : ''

const action = computed<CraftAction | null>(() => {
  if (essence.value) return essenceAction.value
  return ACTIONS.find(a => a.id === props.config.action) ?? null
})
const essenceAction = computed<CraftAction | null>(() => essence.value
  ? { id: 'essence', name: essence.value.essence, game, group: 'other', takes: ['normal', 'magic', 'rare'], op: 'essence', text: game === 'poe1' ? 'Rerolls the item as a rare with this mod' : 'Adds this mod: a magic item turns rare; Perfect ones swap a mod on a rare' }
  : null)

// Normal / Greater / Perfect of the picked orb, or the three bones.
const tierOptions = computed(() => {
  const a = action.value
  if (!a || essence.value) return []
  const sameFamily = a.op === 'desecrate'
    ? ACTIONS.filter(x => x.op === 'desecrate' && x.classes === a.classes)
    : ACTIONS.filter(x => x.id.split(':')[0] === a.id.split(':')[0])
  return sameFamily.map(x => ({
    value: x.id,
    label: x.op === 'desecrate' ? x.name.split(' ')[0] : x.id.endsWith(':greater') ? 'Greater' : x.id.endsWith(':perfect') ? 'Perfect' : 'Normal',
    title: x.minLevel ? `Modifiers of level ${x.minLevel} or more` : x.name
  }))
})

const omenChoices = computed(() => action.value ? omensOf(action.value, OMENS) : [])
const activeOmens = computed(() => omenChoices.value.filter(o => props.config.omens.includes(o.name)))

function pick (id: string) {
  essence.value = null
  // A new currency starts with no omens: one omen per craft.
  if (baseId(ACTIONS.find(a => a.id === id)) !== baseId(action.value)) props.config.omens = []
  props.config.action = id
}
function pickEssence (e: EssenceMod) {
  if (essence.value?.essence === e.essence) { essence.value = null; return }
  if (baseId(action.value) !== 'essence') props.config.omens = []
  essence.value = e
}
function toggleOmen (name: string) {
  const omen = OMENS.find(o => o.name === name)!
  const on = props.config.omens.includes(name)
  // Omens that pull the same way don't stack: Sinistral and Dextral, or two counts.
  let next = props.config.omens.filter(n => n !== name)
  if (!on) {
    next = next.filter(n => {
      const o = OMENS.find(x => x.name === n)
      return !o || !((o.side && omen.side) || (o.count && omen.count) || (o.most && omen.most))
    })
    next.push(name)
  }
  props.config.omens = next
}

const outcome = computed<Outcome | null>(() => {
  const i = item.value
  const p = pool.value
  const a = action.value
  if (!i || !p || !a) return null
  if (essence.value) return essenceOutcome(i, p, essence.value, a, activeOmens.value)
  return outcomeOf(i, p, a, activeOmens.value)
})

function usable (a: CraftAction) {
  const i = item.value
  const p = pool.value
  return !!i && !!p && outcomeOf(i, p, a).ok
}

const addLabel = computed(() => {
  const o = outcome.value
  if (!o) return ''
  if (o.action.op === 'desecrate') return 'Can reveal'
  if (o.mode === 'share') return 'Can roll'
  return 'Can add'
})

const essenceList = computed(() => {
  const p = pool.value
  if (!p) return []
  // Best of each essence name first within its family.
  return [...p.essences].sort((a, b) => a.family.localeCompare(b.family) || b.level - a.level || a.essence.localeCompare(b.essence))
})

function removeChance (m: ItemMod): number | null {
  const r = outcome.value?.removes.find(x => x.mod === m)
  return r ? r.chance : null
}

function modClass (m: ItemMod) {
  if (m.fractured) return 'w-mod-fractured'
  if (m.desecrated || m.unrevealed) return 'w-mod-desecrated'
  if (m.crafted) return 'w-mod-crafted'
  return 'w-rarity-magic'
}

function modTitle (m: ItemMod) {
  const bits = [m.name ? `"${m.name}"` : '', m.mod ? `level ${m.mod.level}` : '', m.tags.join(', ')]
  if (m.fractured) bits.push('fractured: stays')
  return bits.filter(Boolean).join(' · ')
}

function ladderTitle (l: AddLine) {
  return l.tiers.map(t => `T${t.mod.tier}  lvl ${t.mod.level}  ${t.chance != null ? pct(t.chance) : '—'}  ${t.mod.text.replace(/\n/g, ' / ')}${t.mod.guessed ? '  (weight borrowed)' : ''}`).join('\n')
}

function pct (p: number) {
  const v = p * 100
  if (v >= 10) return `${v.toFixed(0)}%`
  if (v >= 0.1) return `${v.toFixed(1)}%`
  return v > 0 ? '<0.1%' : '0%'
}

const prices = usePrice()
const price = (name: string) => prices.priceOf(name, { ns: 'ITEM' })?.chaos ?? null

const dataSource = computed(() => file.value ? `${file.value.source}, ${file.value.built}` : '')
</script>

<style module>
.layout { display: grid; grid-template-columns: minmax(0, 1fr) auto; gap: var(--w-s3); align-items: start; }
.main { min-width: 0; display: flex; flex-direction: column; gap: var(--w-s2); }
.head { display: flex; flex-direction: column; }
.name { font-size: var(--w-fs-lg); font-weight: 600; }
.base { font-size: var(--w-fs-md); }
.meta { font-size: var(--w-fs-sm); }
.picked { border: 1px solid var(--w-chip-line, var(--w-border)); border-radius: var(--w-r-md); padding: var(--w-s2); display: flex; flex-direction: column; gap: var(--w-s1); }
.pickedTop { display: flex; gap: var(--w-s2); align-items: center; }
.pickedName { font-size: var(--w-fs-md); font-weight: 600; }
.small { font-size: var(--w-fs-sm); }
.row { display: flex; gap: var(--w-s1); }
.omens { display: flex; align-items: center; gap: var(--w-s1); flex-wrap: wrap; }
.omen { width: 30px; height: 30px; display: flex; align-items: center; justify-content: center; overflow: hidden; border: 1px solid var(--w-chip-line, var(--w-border)); border-radius: var(--w-r-sm); opacity: 0.6; }
.omen img { width: 24px; height: 24px; object-fit: contain; }
.omen:hover { opacity: 1; }
.on { opacity: 1; border-color: var(--w-accent); box-shadow: 0 0 0 1px var(--w-accent) inset; }
.off { opacity: 0.35; }
.why { font-size: var(--w-fs-md); }
.forced { font-size: var(--w-fs-md); }
.hint { font-size: var(--w-fs-sm); }
.side { display: flex; flex-direction: column; gap: 2px; }
.sideHead { display: flex; gap: var(--w-s2); align-items: baseline; border-bottom: 1px solid var(--w-border); padding-bottom: 2px; margin-bottom: 2px; font-size: var(--w-fs-md); }
.mod, .add { display: grid; grid-template-columns: 4.2rem minmax(0, 1fr) auto; gap: var(--w-s2); font-size: var(--w-fs-md); align-items: baseline; }
.add { grid-template-columns: 4.2rem 3.4rem minmax(0, 1fr); }
.tier { white-space: nowrap; font-size: var(--w-fs-sm); }
.chance { text-align: right; white-space: nowrap; font-size: var(--w-fs-sm); }
.modText { min-width: 0; }
.addHead { font-size: var(--w-fs-sm); margin-top: 2px; }
.notes { font-size: var(--w-fs-xs); color: var(--w-text-dim); display: flex; flex-direction: column; gap: 2px; }
.rail { display: grid; grid-template-columns: repeat(2, auto); gap: var(--w-s1); align-content: start; }
.orb { width: 38px; height: 38px; display: flex; align-items: center; justify-content: center; overflow: hidden; border: 1px solid var(--w-chip-line, var(--w-border)); border-radius: var(--w-r-sm); background: var(--w-chip-ground, transparent); }
.orb img { width: 30px; height: 30px; object-fit: contain; }
.orb:hover { border-color: var(--w-accent); }
.essences { display: flex; flex-direction: column; gap: 2px; max-height: 18rem; overflow-y: auto; }
.essence { display: grid; grid-template-columns: auto 13rem minmax(0, 1fr); gap: var(--w-s2); align-items: center; text-align: left; padding: 2px var(--w-s1); border-radius: var(--w-r-sm); border: 1px solid transparent; font-size: var(--w-fs-sm); }
.essence:hover { border-color: var(--w-border); }
.essenceName { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.essenceMod { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
</style>
