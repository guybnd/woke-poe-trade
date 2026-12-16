<template>
  <WPanel title="Craft" icon="essence" :hotkey="config.hotkey" :width="WIDTH" max-height="92vh" data-craft @keydown="keys">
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

    <div v-else :class="$style.page">
      <!-- Undo, redo, and every step so far -->
      <div :class="$style.bar">
        <div class="w-actions">
          <button class="w-btn" :disabled="pos === 0" title="Undo (Ctrl + Z)" data-craft-undo @click="go(pos - 1)"><i class="fas fa-undo" /> Undo</button>
          <button class="w-btn" :disabled="pos >= steps.length - 1" title="Redo (Ctrl + Y)" data-craft-redo @click="go(pos + 1)"><i class="fas fa-redo" /> Redo</button>
          <button class="w-btn" :disabled="steps.length < 2" title="Back to the item as you copied it; the steps are cleared" data-craft-reset @click="reset"><i class="fas fa-history" /> Back to my item</button>
        </div>
        <div :class="$style.steps" data-craft-steps>
          <button
            v-for="(s, i) in steps" :key="i"
            v-item-tip="s.used ? { name: s.used } : undefined"
            :class="[$style.step, { [$style.stepOn]: i === pos, [$style.stepAfter]: i > pos }]"
            :title="s.note"
            data-craft-step
            @click="go(i)">
            <WIcon v-if="s.used" :item="s.used" size="sm" fallback="fas fa-circle" /><i v-else :class="i ? 'fas fa-gem' : 'fas fa-flag'" />
            <span>{{ s.label }}</span>
          </button>
        </div>
        <div v-if="spent.count" class="w-dim" :class="$style.small" title="What the steps up to here used, at poe.ninja prices" data-craft-spent>
          Used {{ spent.count }} · <WPrice :chaos="spent.chaos" />
        </div>
      </div>

      <div :class="$style.layout">
        <!-- The item, as the game shows it -->
        <div :class="$style.left">
          <CraftItemCard
            :item="item" :prev="prevItem" :fresh="fresh" :tick="tick"
            :stats="stats" :prev-stats="prevStats" :implicits="implicits"
            :rune-text="runeText" :transform="transform"
            :previews="previews" :preview-dps="previewDps"
            :free="free" :burst="burst" />
          <div v-if="pos > 0" :class="$style.last" data-craft-last>
            <div :class="$style.label">Last press</div>
            <div>{{ steps[pos].note }}</div>
            <div class="w-dim" :class="$style.small">{{ steps[pos].odds }}</div>
          </div>
        </div>

        <!-- The currencies this item takes -->
        <div :class="$style.rail" data-craft-rail>
          <div v-for="a in railActions" :key="a.id" :class="$style.railItem">
            <button
              v-item-tip="{ name: a.name }"
              :class="[$style.orb, { [$style.on]: family(a) === family(action) && !essence, [$style.off]: !usable(a) }]"
              :data-craft-action="family(a)"
              @click="pick(a.id)">
              <WIcon :item="a.name" size="lg" fallback="fas fa-coins" />
            </button>
            <div v-if="gradesOf(a).length > 1" :class="$style.grades">
              <button
                v-for="g in gradesOf(a)" :key="g.id"
                :class="[$style.grade, { [$style.gradeOn]: config.action === g.id }]"
                :title="g.title"
                :data-craft-grade="g.id"
                @click="pick(g.id)">{{ g.short }}</button>
            </div>
          </div>
          <button
            v-if="pool && pool.essences.length"
            :class="[$style.orb, { [$style.on]: showEssences }]"
            title="Essences"
            data-craft-essences
            @click="showEssences = !showEssences">
            <WIcon mechanic="essence" size="lg" fallback="fas fa-flask" />
          </button>
        </div>

        <!-- What the picked currency does, and every mod there is -->
        <div :class="$style.main">
          <div v-if="action && outcome" :class="$style.picked" data-craft-picked>
            <div :class="$style.pickedTop">
              <WIcon :item="action.name" size="lg" />
              <div class="grow min-w-0">
                <div :class="$style.pickedName"><span v-item-tip="{ name: action.name }">{{ action.name }}</span></div>
                <div class="w-dim" :class="$style.small">{{ action.text }}<template v-if="action.minLevel"> · modifiers of level {{ action.minLevel }} or more</template></div>
              </div>
              <WPrice :chaos="price(action.name)" />
              <button class="w-btn w-btn--primary" :disabled="!canUse" data-craft-use @click="use">Use {{ shortName(action) }}</button>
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
              <span v-for="o in activeOmens" :key="o.name" class="w-accent" :class="$style.small">{{ o.text }}</span>
            </div>
            <div v-if="!outcome.ok" class="w-down" :class="$style.small" data-craft-why>{{ outcome.why }}</div>
            <div v-if="outcome.forced" :class="$style.small" data-craft-forced>
              <span class="w-dim">Guaranteed {{ outcome.forced.gen }}:</span> <CraftText :text="outcome.forced.text.replace(/\n/g, ' / ')" />
            </div>
            <div v-for="n in outcome.notes" :key="n" class="w-dim" :class="$style.small">{{ n }}</div>
          </div>

          <!-- Essences for this kind of gear -->
          <div v-if="showEssences && pool" :class="$style.essences" data-craft-essence-list>
            <button
              v-for="e in essenceList" :key="e.essence"
              v-item-tip="{ name: e.essence }"
              :class="[$style.essence, { [$style.on]: essence?.essence === e.essence }]"
              :data-craft-essence="e.essence"
              @click="pickEssence(e)">
              <WIcon :item="e.essence" size="sm" fallback="fas fa-flask" />
              <span class="w-trunc">{{ e.essence }}</span>
              <span class="w-dim" :class="$style.wrap"><CraftText :text="e.text.replace(/\n/g, ' / ')" /></span>
            </button>
          </div>

          <!-- The Well of Souls: an unrevealed desecrated mod on the item -->
          <div v-if="veiled && !item.corrupted" :class="$style.well" data-craft-well>
            <div :class="$style.wellTop">
              <b :class="$style.wellName">Well of Souls</b>
              <span class="w-dim grow" :class="$style.small">{{ wellText }}</span>
              <button v-if="!well" class="w-btn w-btn--primary" :disabled="!wellPool.length" data-craft-reveal @click="drawWell(false)">Reveal: show three</button>
              <button v-else-if="!well.echoed" v-item-tip="{ name: 'Omen of Abyssal Echoes' }" class="w-btn" data-craft-echo @click="drawWell(true)">Reroll the three (Abyssal Echoes)</button>
            </div>
            <div v-if="well" :class="$style.wellOpts">
              <button v-for="m in well.opts" :key="m.name + m.text" :class="$style.wellOpt" data-craft-reveal-opt @click="pickReveal(m)">
                <span :class="$style.lord" :style="{ color: lordColour(m) }">{{ lordName(m) }} · {{ m.gen }}</span>
                <CraftText :text="m.text.replace(/\n/g, ' / ')" />
                <span class="w-dim" :class="$style.small">Keep this one</span>
              </button>
            </div>
          </div>

          <WTabs v-model="tab" :options="tabs" data-craft-tabs />

          <!-- Prefixes and suffixes -->
          <template v-if="tab === 'prefix' || tab === 'suffix'">
            <div :class="$style.filters">
              <button v-for="f in FILTERS" :key="f.value" class="w-chip" :class="{ on: filter === f.value }" :data-craft-filter="f.value" @click="filter = f.value">{{ f.label }}</button>
              <span class="grow" />
              <span class="w-dim" :class="$style.small" data-craft-slots>{{ slotText }}</span>
            </div>
            <section v-for="g in groups" :key="g.state" :class="$style.group" :data-craft-group="g.state">
              <div :class="$style.groupHead"><b :style="{ color: g.colour }">{{ g.title }}</b><span class="w-dim">{{ g.rows.length }}<template v-if="g.state === 'can' && outcome?.ok && outcome.mode !== 'none'"> · chance per {{ shortName(action!) }}</template></span></div>
              <div v-for="r in g.rows" :key="r.key" :class="$style.rowWrap">
                <div
                  :class="[$style.row, { [$style.dimRow]: r.state === 'blocked' }]"
                  :data-craft-row="r.state"
                  @mouseenter="hover = r.state === 'can' ? r : null"
                  @mouseleave="hover = null"
                  @click="r.tiers.length > 1 && toggle(r.key)">
                  <span><WFoldCaret v-if="r.tiers.length > 1" :open="!!open[r.key]" /></span>
                  <span :class="$style.badge" :style="{ color: g.colour }">{{ r.badge }}</span>
                  <span :class="$style.rowText">
                    <span v-for="(t, j) in r.text.split('\n')" :key="j" class="block"><CraftText :text="t" /></span>
                    <span v-if="r.why" class="block w-dim" :class="$style.small">{{ r.why }}</span>
                  </span>
                  <span class="w-num" :class="$style.chance">{{ r.chance ? pct(r.chance) : '' }}</span>
                </div>
                <div v-if="open[r.key]" :class="$style.tiers" data-craft-tiers>
                  <div v-for="t in r.tiers" :key="t.tier" :class="[$style.tier, { [$style.tierOn]: t.onItem, [$style.dimRow]: t.tooHigh || t.belowGrade }]">
                    <span class="w-num">T{{ t.tier }}</span>
                    <span class="w-num w-dim">lvl {{ t.level }}</span>
                    <span :class="$style.wrap"><CraftText :text="t.text.replace(/\n/g, ' / ')" /></span>
                    <span :class="$style.barCell"><span :class="$style.fill" :style="{ width: barWidth(r, t.chance) }" /></span>
                    <span class="w-num" :class="$style.chance">{{ t.onItem ? 'on item' : t.tooHigh ? 'too high' : t.belowGrade ? 'below' : t.chance != null ? pct(t.chance) : '—' }}</span>
                  </div>
                </div>
              </div>
            </section>
            <div v-if="!groups.length" class="w-dim" :class="$style.small">Nothing here with this filter.</div>
          </template>

          <!-- PoE 2: the desecrated pool -->
          <template v-else-if="tab === 'bones'">
            <div class="w-dim" :class="$style.small">Every desecrated modifier this kind of gear has, from the game's files. A bone adds one unrevealed; at the Well of Souls you see three and keep one. The data has which can show, not how likely each is: the chances take each as likely.</div>
            <section v-for="side in SIDES" :key="side" :class="$style.group" :data-craft-bones="side">
              <div :class="$style.groupHead"><b>Desecrated {{ side === 'prefix' ? 'prefixes' : 'suffixes' }}</b><span class="w-dim">{{ bones[side].length }}</span></div>
              <div v-for="r in bones[side]" :key="r.key" :class="[$style.row, { [$style.dimRow]: r.state === 'blocked' }]" data-craft-bone>
                <span />
                <span :class="$style.badge" :style="{ color: lordColourOf(r.lord) }">{{ r.badge }}</span>
                <span :class="$style.rowText"><span v-for="(t, j) in r.text.split('\n')" :key="j" class="block"><CraftText :text="t" /></span><span class="block w-dim" :class="$style.small">{{ r.why }}</span></span>
                <span class="w-num" :class="$style.chance" :title="r.chance ? 'Chance to be one of the three shown' : ''">{{ r.chance ? pct(r.chance) : '' }}</span>
              </div>
            </section>
          </template>

          <!-- PoE 2: runes, soul cores, Legacy runes -->
          <template v-else-if="tab === 'runes'">
            <div class="w-dim" :class="$style.small">{{ runeHead }}</div>
            <section v-for="g in runeGroups" :key="g.id" :class="$style.group" data-craft-rune-group>
              <div :class="$style.groupHead"><b>{{ g.title }}</b><span class="w-dim">{{ g.sub }}</span></div>
              <div
                v-for="r in g.runes" :key="r.name"
                :class="$style.runeRow"
                data-craft-rune
                @mouseenter="hoverRune = r"
                @mouseleave="hoverRune = null">
                <WIcon :item="r.name" size="md" fallback="fas fa-gem" />
                <span v-item-tip="{ name: r.name }" class="w-trunc">{{ r.name }}</span>
                <span :class="$style.wrap">
                  <span v-for="(l, j) in r.lines" :key="j" class="block"><CraftText :text="l" /></span>
                  <span v-if="runeNote(r)" class="block w-accent" :class="$style.small">{{ runeNote(r) }}</span>
                </span>
                <button class="w-btn" :disabled="!freeRuneSockets || item.corrupted" data-craft-socket @click="putRune(r)">Socket it</button>
              </div>
            </section>
          </template>

          <!-- Vaal Orb -->
          <template v-else-if="tab === 'corrupt'">
            <div class="w-dim" :class="$style.small">What a Vaal Orb can do here. The odds of each aren't published: the simulator takes each as likely.</div>
            <div v-for="o in corruptList" :key="o.id" :class="$style.rowWrap" data-craft-corrupt>
              <div :class="$style.row" @click="o.list && toggle(`vaal|${o.id}`)">
                <span><WFoldCaret v-if="o.list" :open="!!open[`vaal|${o.id}`]" /></span>
                <span :class="$style.badge" style="color: var(--w-mod-corrupted)">Vaal</span>
                <span :class="$style.rowText">{{ o.label }}<span v-if="o.list" class="w-dim"> ({{ o.list.length }})</span></span>
                <span />
              </div>
              <div v-if="o.list && open[`vaal|${o.id}`]" :class="$style.tiers">
                <div v-for="e in o.list" :key="e" :class="$style.tier"><span /><span /><span :class="$style.wrap"><CraftText :text="e" /></span><span /><span class="w-num w-dim">1 in {{ o.list.length }}</span></div>
              </div>
            </div>
          </template>

          <div class="w-faint" :class="$style.small">Data: {{ dataSource }}.</div>
        </div>
      </div>
    </div>
  </WPanel>
</template>

<script setup lang="ts">
import { computed, shallowRef, ref, watch } from 'vue'
import { parseClipboard } from '@/parser'
import { isPoe2Data } from '@/assets/data'
import { dataFileUrl } from '@/web/woke/app/live-data'
import { WPanel, WEmpty, WIcon, WKbd, WPrice, WTabs, vItemTip } from '../ui'
import WFoldCaret from '../ui/WFoldCaret.vue'
import { usePrice } from '../shared/price'
import type { CraftWidget } from './widget'
import type { CraftPress } from './early'
import { ModPool, loadCraftModFile, type CraftGame, type CraftMod, type CraftModFile, type EssenceMod, type Gen } from './pool'
import { matchMods, poe1KindOf, readCraftItem, gameClassOf, type KindOf } from './item'
import { essenceOutcome, outcomeOf, slotsOf, type Outcome } from './engine'
import { actionsFor, omensFor, omensOf, actionFamily, type CraftAction } from './actions'
import { press as pressOrb, pressEssence, freeOf, revealPool, drawReveal, reveal, socket, freeSockets, simItemOf, lordOf, corruptOutcomes, transformLine, type SimItem, type Step } from './sim'
import { modRows, boneRows, type ModRow, type RowState } from './rows'
import { weaponBaseOf, weaponWith, implicitLines, cleanLine, type WeaponBase } from './weapon'
import type { Rune, RuneGroup } from './poe2/runes'
import CraftItemCard, { type CardPreview } from './CraftItemCard.vue'
import CraftText from './CraftText.vue'

const props = defineProps<{ config: CraftWidget, press: CraftPress | null }>()
const emit = defineEmits<{ close: [] }>()

const SIDES: Gen[] = ['prefix', 'suffix']
// Big by default: most of the screen, up to 110rem on a wide one.
const WIDTH = 'min(calc(94vw / var(--w-ui-scale, 1)), 110rem)'
const game: CraftGame = isPoe2Data() ? 'poe2' : 'poe1'
const ACTIONS = actionsFor(game)
const OMENS = omensFor(game)
const FILTERS: Array<{ value: 'all' | RowState, label: string }> = [
  { value: 'all', label: 'All' }, { value: 'can', label: 'Can roll' }, { value: 'blocked', label: 'Blocked' }, { value: 'special', label: 'Special' }
]
const LORDS: Record<string, string> = { Ulaman: '#7fd0ff', Amanamu: '#ff8a6a', Kurgal: '#c58bff' }

type Tab = 'prefix' | 'suffix' | 'bones' | 'runes' | 'corrupt'

const file = shallowRef<CraftModFile | null>(null)
const loadError = shallowRef(false)
const notCraftable = shallowRef<string | null>(null)
const pool = shallowRef<ModPool | null>(null)
const copy = shallowRef('')
const steps = shallowRef<Step[]>([])
const pos = shallowRef(0)
const fresh = shallowRef(false)
const tick = shallowRef(0)
const essence = shallowRef<EssenceMod | null>(null)
const showEssences = shallowRef(false)
const tab = shallowRef<Tab>('prefix')
const filter = shallowRef<'all' | RowState>('all')
const open = ref<Record<string, boolean>>({})
const hover = shallowRef<ModRow | null>(null)
const hoverRune = shallowRef<Rune | null>(null)
const well = shallowRef<{ at: number, opts: CraftMod[], echoed: boolean } | null>(null)
const runes = shallowRef<Rune[]>([])
const enchants = shallowRef<string[]>([])
const weaponBase = shallowRef<WeaponBase | null>(null)
let kindOf: KindOf | null = null

const modLines = (i: SimItem) => i.mods.filter(m => !m.unrevealed).flatMap(m => m.lines.map(cleanLine))

async function read (p: CraftPress) {
  loadError.value = false
  notCraftable.value = null
  try {
    file.value ??= await loadCraftModFile(game)
    kindOf ??= game === 'poe2' ? (await import('./poe2/kind')).poe2KindOf : poe1KindOf
  } catch {
    loadError.value = true
    steps.value = []
    return
  }
  const parsed = parseClipboard(p.clipboard).unwrapOr(null)
  if (!parsed) {
    steps.value = []
    notCraftable.value = "Couldn't read that item."
    return
  }
  const raw = readCraftItem(game, p.clipboard, parsed, file.value, kindOf)
  if (!raw.kind) {
    steps.value = []
    notCraftable.value = `No mod list for ${raw.itemClass || 'that item'} yet.`
    return
  }
  const pl = new ModPool(game, raw.kind, file.value)
  pool.value = pl
  copy.value = p.clipboard
  const start = simItemOf(matchMods(raw, pl), game === 'poe2' ? parsed.runeSockets ?? 0 : 0, parsed.runeMods ?? [])
  weaponBase.value = weaponBaseOf(p.clipboard, [...modLines(start), ...start.runeLines])
  steps.value = [{ item: start, label: 'Your item', note: 'The item as you copied it', odds: '' }]
  pos.value = 0
  fresh.value = false
  essence.value = null
  well.value = null
  open.value = {}
  if (tab.value !== 'prefix' && tab.value !== 'suffix') tab.value = 'prefix'
  runes.value = []
  enchants.value = []
  if (game === 'poe2') loadPoe2Extras(raw.itemClass)
}
watch(() => props.press, (p) => { if (p) read(p) }, { immediate: true })

async function loadPoe2Extras (itemClass: string) {
  runes.value = (await import('./poe2/runes')).runesFor(itemClass)
  try {
    const f = await (await fetch(dataFileUrl('poe2/corruption.json'))).json() as { enchants: Array<{ text: string, on: Record<string, string | null> }> }
    const cls = gameClassOf(itemClass)
    enchants.value = f.enchants.filter(e => cls in e.on).map(e => e.text)
  } catch { enchants.value = [] }
}

const item = computed<SimItem | null>(() => steps.value[pos.value]?.item ?? null)
const prevItem = computed(() => fresh.value && pos.value > 0 ? steps.value[pos.value - 1].item : null)

// History
function push (step: Step) {
  steps.value = [...steps.value.slice(0, pos.value + 1), step]
  pos.value = steps.value.length - 1
  fresh.value = true
  tick.value++
  well.value = null
  hover.value = null
  hoverRune.value = null
}
function go (i: number) {
  if (i < 0 || i >= steps.value.length) return
  pos.value = i
  fresh.value = false
  well.value = null
}
function reset () {
  steps.value = steps.value.slice(0, 1)
  go(0)
}
function keys (e: KeyboardEvent) {
  if (!e.ctrlKey) return
  if (e.key === 'z') { go(pos.value - 1); e.preventDefault() } else if (e.key === 'y') { go(pos.value + 1); e.preventDefault() }
}

// The rail: the orbs this item's rarity takes, Normal / Greater / Perfect under them.
const family = (a: CraftAction | null | undefined) => a ? actionFamily(a) : ''
const railActions = computed(() => {
  const i = item.value
  if (!i) return []
  return ACTIONS.filter(a => {
    if (a.op === 'desecrate') return a.name.startsWith('Preserved') && !!a.classes?.test(i.itemClass) && a.takes.includes(i.rarity)
    return !a.id.includes(':') && a.takes.includes(i.rarity)
  })
})
function gradesOf (a: CraftAction) {
  const list = a.op === 'desecrate'
    ? ACTIONS.filter(x => x.op === 'desecrate' && x.classes === a.classes)
    : ACTIONS.filter(x => x.id.split(':')[0] === a.id)
  return list.map(x => ({
    id: x.id,
    short: x.op === 'desecrate' ? x.name[0] : x.id.endsWith(':greater') ? 'G' : x.id.endsWith(':perfect') ? 'P' : 'N',
    title: `${x.name}${x.minLevel ? `: modifiers of level ${x.minLevel} or more` : ''}`
  }))
}
const shortName = (a: CraftAction) => a.op === 'essence' ? 'essence' : a.op === 'desecrate' ? a.name : a.name.replace(/^Orb of /, '').replace(/ Orb$/, '')

const essenceAction = computed<CraftAction | null>(() => essence.value
  ? { id: 'essence', name: essence.value.essence, game, group: 'other', takes: ['normal', 'magic', 'rare'], op: 'essence', text: game === 'poe1' ? 'Rerolls the item as a rare with this mod' : 'Adds this mod: a magic item turns rare; Perfect ones swap a mod on a rare' }
  : null)
const action = computed<CraftAction | null>(() => {
  if (essence.value) return essenceAction.value
  return ACTIONS.find(a => a.id === props.config.action) ?? null
})

const omenChoices = computed(() => action.value ? omensOf(action.value, OMENS) : [])
const activeOmens = computed(() => omenChoices.value.filter(o => props.config.omens.includes(o.name)))

function pick (id: string) {
  essence.value = null
  const a = ACTIONS.find(x => x.id === id)
  if (family(a) !== family(action.value)) props.config.omens = []
  props.config.action = id
  if (a?.op === 'corrupt') tab.value = 'corrupt'
  else if (a?.op === 'desecrate') tab.value = 'bones'
  else if (tab.value === 'corrupt' || tab.value === 'bones') tab.value = 'prefix'
}
function pickEssence (e: EssenceMod) {
  if (essence.value?.essence === e.essence) { essence.value = null; return }
  if (family(action.value) !== 'essence') props.config.omens = []
  essence.value = e
}
function toggleOmen (name: string) {
  const omen = OMENS.find(o => o.name === name)!
  const on = props.config.omens.includes(name)
  // Omens that pull the same way don't stack: Sinistral and Dextral, two counts, two lords.
  let next = props.config.omens.filter(n => n !== name)
  if (!on) {
    next = next.filter(n => {
      const o = OMENS.find(x => x.name === n)
      return !o || !((o.side && omen.side) || (o.count && omen.count) || (o.most && omen.most) || (o.lord && omen.lord))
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
const canUse = computed(() => !!outcome.value?.ok && !item.value?.corrupted)

function usable (a: CraftAction) {
  const i = item.value
  const p = pool.value
  return !!i && !!p && outcomeOf(i, p, a).ok
}

function use () {
  const i = item.value
  const p = pool.value
  const a = action.value
  if (!i || !p || !a) return
  const r = essence.value
    ? pressEssence(i, p, essence.value, a, activeOmens.value, Math.random)
    : pressOrb(i, p, a, activeOmens.value, Math.random, { game, corruptions: enchants.value })
  if (!r) return
  push({ item: r.item, label: shortName(a), note: r.note, odds: r.odds, used: a.name })
}

// The Well of Souls
const veiled = computed(() => item.value?.mods.find(m => m.unrevealed) ?? null)
const wellPool = computed(() => item.value && pool.value && veiled.value ? revealPool(item.value, pool.value, veiled.value) : [])
const wellText = computed(() => {
  const n = wellPool.value.length
  if (!n) return 'Nothing in the data fits this unrevealed modifier.'
  if (well.value) return well.value.echoed ? 'Rerolled once. Keep one.' : `Keep one. ${n} could have shown; the data has no weights for these, so each is as likely.`
  return `This ${veiled.value!.gen} comes from ${n} possible desecrated modifiers${veiled.value!.veil?.lord ? ` (${veiled.value!.veil.lord} only)` : ''}.`
})
function drawWell (echoed: boolean) {
  well.value = { at: pos.value, opts: drawReveal(wellPool.value, Math.random), echoed }
  tick.value++
}
function pickReveal (m: CraftMod) {
  const i = item.value
  if (!i || !veiled.value) return
  const next = reveal(i, veiled.value, m, Math.random)
  const got = next.mods.find(x => x.mod === m)!
  push({ item: next, label: 'Reveal', note: `Revealed ${got.lines.join(' / ')}`, odds: `Kept 1 of ${well.value?.opts.length ?? 3} shown, from ${wellPool.value.length} possible (each as likely)` })
}
const lordName = (m: CraftMod) => lordOf(m) ?? 'Abyss'
const lordColour = (m: CraftMod) => LORDS[lordOf(m) ?? ''] ?? 'var(--w-mod-desecrated)'
const lordColourOf = (l: string | null | undefined) => LORDS[l ?? ''] ?? 'var(--w-mod-desecrated)'

// Runes
const transform = computed(() => {
  const t: Record<string, string> = {}
  for (const name of item.value?.runes ?? []) Object.assign(t, runes.value.find(r => r.name === name)?.effect.transform ?? {})
  return Object.keys(t).length ? t : undefined
})
const runeText = (name: string) => runes.value.find(r => r.name === name)?.lines ?? []
const freeRuneSockets = computed(() => item.value ? freeSockets(item.value) : 0)
function putRune (r: Rune) {
  const i = item.value
  if (!i || !freeRuneSockets.value) return
  push({ item: socket(i, r), label: 'Rune', note: `Socketed ${r.name}: ${r.lines.join(' / ')}`, odds: 'A rune always gives this', used: r.name })
}
const GROUPS: Array<[RuneGroup, string, string]> = [
  ['special', 'Changes what the item can have', 'they change the lists, not only add a line'],
  ['legacy', 'Legacy runes', 'several lines each'],
  ['rune', 'Runes', 'the best tier of each'],
  ['named', 'Named runes', ''],
  ['core', 'Soul cores', ''],
  ['other', 'Idols and others', '']
]
const runeGroups = computed(() => GROUPS.map(([id, title, sub]) => ({ id, title, sub, runes: runes.value.filter(r => r.group === id) })).filter(g => g.runes.length))
const runeHead = computed(() => {
  const i = item.value
  if (!i) return ''
  if (!i.sockets) return 'This item has no rune sockets.'
  if (i.corrupted) return 'Corrupted: no rune can be added now.'
  if (i.runeLines.length) return 'Its sockets already hold runes (the copy shows their lines, not which runes). Hover one to compare.'
  return `${freeRuneSockets.value} of ${i.sockets} sockets free. Hover a rune to see it on the item and the DPS change.`
})
function runeNote (r: Rune) {
  const e = r.effect
  if (e.extra?.suffix) return `Room for ${e.extra.suffix} more suffix: full suffixes open up`
  if (e.extra?.prefix) return `Room for ${e.extra.prefix} more prefix`
  if (e.transform) return `Turns ${Object.keys(e.transform).join(', ')} modifiers to ${Object.values(e.transform)[0]}: hover to see the item`
  if (e.unlocks) return `Its ${e.unlocks} modifiers aren't in our mod list yet`
  return ''
}

// The weapon block
const statLines = (i: SimItem, t = transform.value, extraRunes: string[] = []) => [
  ...modLines(i).map(l => transformLine(l, t)),
  ...i.runeLines,
  ...i.runes.flatMap(runeText),
  ...extraRunes
]
const stats = computed(() => item.value && weaponBase.value ? weaponWith(weaponBase.value, statLines(item.value)) : null)
const prevStats = computed(() => prevItem.value && weaponBase.value ? weaponWith(weaponBase.value, statLines(prevItem.value)) : null)
const implicits = computed(() => copy.value ? implicitLines(copy.value) : [])

// What hovering a row or a rune would put on the item
const previews = computed<CardPreview[]>(() => {
  const out: CardPreview[] = []
  const h = hover.value
  if (h) out.push({ tag: h.gen === 'prefix' ? '+ P' : '+ S', text: h.text.replace(/\n/g, ' / '), colour: '#b9b2ff' })
  const r = hoverRune.value
  const i = item.value
  if (r && i) {
    for (const l of r.lines) out.push({ tag: '+ Rune', text: l, colour: '#8fd8ff' })
    if (r.effect.transform) {
      const t = { ...transform.value, ...r.effect.transform }
      for (const l of modLines(i)) {
        const after = transformLine(l, t)
        if (after !== l) out.push({ tag: 'Turns', text: after, colour: '#ffcf8a' })
      }
    }
  }
  return out
})
const previewDps = computed(() => {
  const r = hoverRune.value
  const i = item.value
  if (!r || !i || !weaponBase.value) return null
  const t = r.effect.transform ? { ...transform.value, ...r.effect.transform } : transform.value
  return weaponWith(weaponBase.value, statLines(i, t, r.lines))?.dps ?? null
})

const free = computed(() => item.value ? freeOf(item.value) : { prefix: 0, suffix: 0 })
const slotText = computed(() => {
  const i = item.value
  if (!i) return ''
  const s = slotsOf(i)
  return `Prefixes ${s.used.prefix}/${s.limits.prefix} · Suffixes ${s.used.suffix}/${s.limits.suffix}`
})

const BURST: Record<string, string> = { exalt: 'rgba(226,187,94,.85)', chaos: 'rgba(143,180,90,.85)', annul: 'rgba(185,200,216,.85)', divine: 'rgba(243,220,154,.85)', vaal: 'rgba(192,57,43,.85)', bone: 'rgba(197,139,255,.85)' }
const burst = computed(() => {
  const s = steps.value[pos.value]
  if (s?.label === 'Rune') return 'rgba(143,216,255,.85)'
  if (s?.label === 'Reveal') return 'rgba(197,139,255,.85)'
  const a = ACTIONS.find(x => x.name === s?.used)
  return BURST[family(a)] ?? 'rgba(226,187,94,.7)'
})

// The lists
const rowsFor = (side: Gen) => item.value && pool.value ? modRows(item.value, pool.value, side, outcome.value, action.value) : []
const prefixRows = computed(() => rowsFor('prefix'))
const suffixRows = computed(() => rowsFor('suffix'))
const GROUP_LOOK: Record<RowState, [string, string]> = {
  on: ['On the item', 'var(--w-gold, #d9b25a)'],
  can: ['Can roll', 'var(--w-up)'],
  special: ['Special: an essence\'s only', '#c98bff'],
  blocked: ['Blocked right now', 'var(--w-text-dim)']
}
const groups = computed(() => {
  if (tab.value !== 'prefix' && tab.value !== 'suffix') return []
  const rows = tab.value === 'prefix' ? prefixRows.value : suffixRows.value
  return (['on', 'can', 'special', 'blocked'] as RowState[])
    .filter(s => filter.value === 'all' || filter.value === s)
    .map(s => ({
      state: s,
      title: GROUP_LOOK[s][0],
      colour: GROUP_LOOK[s][1],
      rows: rows.filter(r => r.state === s).sort((a, b) => (b.chance ?? 0) - (a.chance ?? 0))
    }))
    .filter(g => g.rows.length)
})
const bones = computed(() => ({
  prefix: tab.value === 'bones' && item.value && pool.value ? boneRows(item.value, pool.value, 'prefix') : [],
  suffix: tab.value === 'bones' && item.value && pool.value ? boneRows(item.value, pool.value, 'suffix') : []
}))
const corruptList = computed(() => corruptOutcomes(game, enchants.value).filter(o => o.id !== 'enchant' || o.list?.length))

const tabs = computed(() => {
  const i = item.value
  const p = pool.value
  const out: Array<{ value: Tab, label: string, count?: number }> = [
    { value: 'prefix', label: 'Prefixes', count: prefixRows.value.length },
    { value: 'suffix', label: 'Suffixes', count: suffixRows.value.length }
  ]
  if (game === 'poe2' && p?.desecrated.length) out.push({ value: 'bones', label: 'Bones', count: p.desecrated.length })
  if (game === 'poe2' && i?.sockets) out.push({ value: 'runes', label: 'Runes', count: runes.value.length })
  out.push({ value: 'corrupt', label: 'Corruption' })
  return out
})

const essenceList = computed(() => {
  const p = pool.value
  if (!p) return []
  return [...p.essences].sort((a, b) => a.family.localeCompare(b.family) || b.level - a.level || a.essence.localeCompare(b.essence))
})

function toggle (key: string) { open.value = { ...open.value, [key]: !open.value[key] } }
function barWidth (r: ModRow, p: number | null) {
  const max = Math.max(0, ...r.tiers.map(t => t.chance ?? 0))
  return p && max ? `${Math.round(p / max * 100)}%` : '0%'
}
function pct (p: number) {
  const v = p * 100
  if (v >= 10) return `${v.toFixed(0)}%`
  if (v >= 0.1) return `${v.toFixed(1)}%`
  return v > 0 ? '<0.1%' : '0%'
}

const prices = usePrice()
const price = (name: string) => prices.priceOf(name, { ns: 'ITEM' })?.chaos ?? null
const spent = computed(() => {
  const used = steps.value.slice(1, pos.value + 1).map(s => s.used).filter((u): u is string => !!u)
  return { count: used.length, chaos: used.reduce<number | null>((n, u) => { const p = price(u); return p == null ? n : (n ?? 0) + p }, null) }
})

const dataSource = computed(() => file.value ? `${file.value.source}, ${file.value.built}` : '')
</script>

<style module>
.page { display: flex; flex-direction: column; gap: var(--w-s2); }
.bar { display: flex; align-items: center; gap: var(--w-s2); flex-wrap: wrap; }
.steps { display: flex; gap: var(--w-s1); flex: 1; min-width: 0; overflow-x: auto; }
.step { display: flex; align-items: center; gap: var(--w-s1); padding: 2px var(--w-s2); border: 1px solid var(--w-chip-line, var(--w-border)); border-radius: var(--w-r-sm); font-size: var(--w-fs-sm); white-space: nowrap; }
.step img { width: 16px; height: 16px; object-fit: contain; }
.stepOn { border-color: var(--w-accent); box-shadow: 0 0 0 1px var(--w-accent) inset; }
.stepAfter { opacity: 0.5; }
.layout { display: grid; grid-template-columns: minmax(16rem, 0.75fr) auto minmax(22rem, 1.5fr); gap: var(--w-s3); align-items: start; }
.left { position: sticky; top: 0; display: flex; flex-direction: column; gap: var(--w-s2); min-width: 0; }
.last { border: 1px solid var(--w-border); border-radius: var(--w-r-md); padding: var(--w-s2); display: flex; flex-direction: column; gap: 2px; font-size: var(--w-fs-md); overflow-wrap: anywhere; }
.label { font-family: var(--w-caps-face); text-transform: var(--w-caps-case); font-size: var(--w-fs-caps, var(--w-fs-xs)); color: var(--w-text-dim); }
.small { font-size: var(--w-fs-sm); }
.wrap { min-width: 0; overflow-wrap: anywhere; }
.rail { display: flex; flex-direction: column; gap: var(--w-s1); position: sticky; top: 0; }
.railItem { display: flex; flex-direction: column; align-items: center; gap: 2px; }
.orb { width: 42px; height: 42px; display: flex; align-items: center; justify-content: center; overflow: hidden; border: 1px solid var(--w-chip-line, var(--w-border)); border-radius: var(--w-r-sm); background: var(--w-chip-ground, transparent); }
.orb img { width: 34px; height: 34px; object-fit: contain; }
.orb:hover { border-color: var(--w-accent); }
.grades { display: flex; gap: 1px; }
.grade { width: 14px; height: 16px; font-size: var(--w-fs-xs); line-height: 1; border: 1px solid var(--w-chip-line, var(--w-border)); border-radius: 2px; color: var(--w-text-dim); padding: 0; }
.gradeOn { border-color: var(--w-accent); color: var(--w-text); background: var(--w-chip-on, rgba(255, 255, 255, 0.08)); }
.on { opacity: 1; border-color: var(--w-accent); box-shadow: 0 0 0 1px var(--w-accent) inset; }
.off { opacity: 0.35; }
.main { min-width: 0; display: flex; flex-direction: column; gap: var(--w-s2); }
.picked { border: 1px solid var(--w-chip-line, var(--w-border)); border-radius: var(--w-r-md); padding: var(--w-s2); display: flex; flex-direction: column; gap: var(--w-s1); }
.pickedTop { display: flex; gap: var(--w-s2); align-items: center; }
.pickedName { font-size: var(--w-fs-md); font-weight: 600; }
.omens { display: flex; align-items: center; gap: var(--w-s1); flex-wrap: wrap; }
.omen { width: 30px; height: 30px; display: flex; align-items: center; justify-content: center; overflow: hidden; border: 1px solid var(--w-chip-line, var(--w-border)); border-radius: var(--w-r-sm); opacity: 0.6; }
.omen img { width: 24px; height: 24px; object-fit: contain; }
.omen:hover { opacity: 1; }
.essences { display: flex; flex-direction: column; gap: 2px; max-height: 16rem; overflow-y: auto; }
.essence { display: grid; grid-template-columns: auto 12rem minmax(0, 1fr); gap: var(--w-s2); align-items: center; text-align: left; padding: 2px var(--w-s1); border-radius: var(--w-r-sm); border: 1px solid transparent; font-size: var(--w-fs-sm); }
.essence:hover { border-color: var(--w-border); }
.well { border: 1px solid var(--w-mod-desecrated); border-radius: var(--w-r-md); padding: var(--w-s2); display: flex; flex-direction: column; gap: var(--w-s2); }
.wellTop { display: flex; align-items: center; gap: var(--w-s2); }
.wellName { font-family: var(--w-head); color: var(--w-mod-desecrated); }
.wellOpts { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: var(--w-s2); }
.wellOpt { text-align: left; display: flex; flex-direction: column; gap: var(--w-s1); padding: var(--w-s2); border: 1px solid var(--w-border); border-radius: var(--w-r-md); font-size: var(--w-fs-sm); overflow-wrap: anywhere; animation: rise 0.4s ease-out; }
.wellOpt:hover { border-color: var(--w-mod-desecrated); }
.lord { font-weight: 700; font-size: var(--w-fs-xs); }
.filters { display: flex; align-items: center; gap: var(--w-s1); flex-wrap: wrap; }
.group { display: flex; flex-direction: column; gap: 1px; }
.groupHead { display: flex; gap: var(--w-s2); align-items: baseline; border-bottom: 1px solid var(--w-border); padding: var(--w-s1) 0 2px; font-size: var(--w-fs-md); }
.rowWrap { display: flex; flex-direction: column; }
.row { display: grid; grid-template-columns: 1em 6.5rem minmax(0, 1fr) 3.4rem; gap: var(--w-s2); align-items: baseline; font-size: var(--w-fs-md); padding: 2px var(--w-s1); border-radius: var(--w-r-sm); cursor: default; }
.row:hover { background: var(--w-row-fade, rgba(255, 255, 255, 0.04)); }
.dimRow { opacity: 0.6; }
.badge { font-size: var(--w-fs-xs); font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.rowText { min-width: 0; overflow-wrap: anywhere; }
.chance { text-align: right; white-space: nowrap; font-size: var(--w-fs-sm); }
.tiers { display: flex; flex-direction: column; gap: 1px; margin: 0 0 var(--w-s1) 22px; border-left: 2px solid var(--w-border); padding-left: var(--w-s2); }
.tier { display: grid; grid-template-columns: 2.2rem 3.6rem minmax(0, 1fr) 4rem 3.6rem; gap: var(--w-s2); align-items: center; font-size: var(--w-fs-sm); }
.tierOn { background: var(--w-chip-on, rgba(217, 178, 90, 0.12)); }
.barCell { height: 6px; background: var(--w-well, rgba(255, 255, 255, 0.05)); border-radius: 3px; overflow: hidden; }
.fill { display: block; height: 100%; background: var(--w-accent); }
.runeRow { display: grid; grid-template-columns: auto 13rem minmax(0, 1fr) auto; gap: var(--w-s2); align-items: center; padding: 2px var(--w-s1); border-radius: var(--w-r-sm); font-size: var(--w-fs-md); }
.runeRow img { width: 20px; height: 20px; object-fit: contain; }
.runeRow:hover { background: var(--w-row-fade, rgba(255, 255, 255, 0.04)); }
@keyframes rise { from { opacity: 0; transform: translateY(6px); } to { opacity: 1; transform: none; } }
@media (prefers-reduced-motion: reduce) { .wellOpt { animation: none; } }
</style>
