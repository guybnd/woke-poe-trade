<template>
  <Widget :config="config" move-handles="corners" :inline-edit="false">
    <div class="flex gap-2 min-h-0 items-start">
      <!-- While you play: an icon in the dock, only in a zone with a mechanic;
           resting the mouse on it shows the glance card. -->
      <DockItem :menu="dockMenu" id="mechanics" :art="mechanicIcon(dockMech.id).src" :icon="dockMech.icon" :title="dockMech.label" :show="dockShow" :wm-id="config.wmId"
        card-width="19rem" @activate="openFull">
        <template #card>
          <div v-if="wm.active.value" class="flex justify-end" style="padding: 2px 6px 0;">
            <button class="w-icon-btn" title="Expand" @click="openFull"><i class="fas fa-expand-alt" /></button>
          </div>
          <MechanicGlance :mech="dockMech" :config="config" :items="items" :divine="divine" :vendor="zoneVendor" />
          <!-- 3.30 Wickerman module (remove with the league). -->
          <WickermanLine v-if="wickermanOn" />
          <!-- PoE 2: Expedition Solver reads the Runeshape panel on a key. -->
          <WTipLine v-if="runeshapeKey" :id="RUNESHAPE_KEY_HINT" anywhere>
            On the Runeshape Combinations panel, press <WKbd :keys="runeshapeKey" /> to scan it.
          </WTipLine>
        </template>
      </DockItem>

      <!-- Expanded: rail of mechanics, prices, then scarabs and tips. -->
      <WPanel v-if="config.expanded" :icon="mech.id" :title="config.wmTitle || 'League mechanics'" :updated="prices.snapshot.value?.ts ?? null" :fresh-min="40" :stale-min="180" :width="config.railNames ? '45rem' : '40rem'" max-height="70vh" :scroll="false">
        <template #actions>
          <button class="w-icon-btn" title="Collapse to icon" @click="collapse"><i class="fas fa-compress-alt" /></button>
        </template>
        <div :class="$style.split">
          <div :class="[$style.rail, { [$style.railWide]: config.railNames }]" class="w-scroll w-rule-r" role="tablist">
            <button v-for="m in visible" :key="m.id" type="button" role="tab" :aria-selected="m.id === mech.id"
              :class="[$style.railBtn, { [$style.railOn]: m.id === mech.id }]" :title="m.label" @click="config.tab = m.id">
              <WIcon :mechanic="m.id" :fallback="m.icon" size="md" /><span>{{ config.railNames ? m.label : m.short }}</span>
              <i v-if="m.id === zoneMech" :class="$style.dot" title="Your current zone" />
            </button>
            <button type="button" :class="$style.railToggle" :title="config.railNames ? 'Short names' : 'Show full names'" :aria-label="config.railNames ? 'Short names' : 'Show full names'"
              :aria-pressed="!!config.railNames" @click="config.railNames = !config.railNames">
              <i :class="config.railNames ? 'fas fa-angle-double-left' : 'fas fa-angle-double-right'" />
            </button>
          </div>

          <div class="w-scroll w-rule-r" :class="$style.col">
            <WBanner v-if="!hasPrices" tone="info">Waiting for poe.ninja prices.</WBanner>
            <!-- Remove when WOKEPOET-156 rewrites the guide for 3.30. -->
            <WBanner v-if="!poe2" tone="warn">Written for 3.29. Many mechanics change in 3.30; this guide is being updated.</WBanner>
            <template v-if="mech.id === 'betrayal'">
              <div :class="$style.toolbar">
                <WSegmented v-model="division" :options="DIVISIONS.map((d, i) => ({ value: String(i), label: d.slice(0, 5) }))" />
              </div>
              <div v-for="row in betrayalRows" :key="row.key" class="w-row" :class="$style.btrGrid">
                <button class="w-icon-btn" :class="{ 'w-icon-btn--on': row.starred }" @click="toggleStar(row.key)" :title="row.starred ? 'Unstar' : 'Star this slot'">
                  <i :class="row.starred ? 'fas fa-star' : 'far fa-star'" />
                </button>
                <span class="w-trunc">{{ row.member }}</span>
                <span class="w-trunc w-dim" :title="rewardTitle(row)">{{ row.reward }}</span>
                <WPrice :chaos="row.chaos" :divine="divine" class="justify-end" :class="{ 'w-up': isHot(row.chaos) }" />
              </div>
            </template>
            <template v-else>
              <div v-if="mech.groups.length" :class="$style.toolbar">
                <WChip clickable :active="config.skipThin !== false" title="Leave thin-market prices out: poe.ninja had no price on 3 or more of the last 7 days, so they're easy to fake."
                  @click="config.skipThin = config.skipThin === false"><i class="fas fa-exclamation-circle" /> Skip low confidence</WChip>
              </div>
              <MechanicPrices :mech="mech" :items="items" :divine="divine" :skip-thin="config.skipThin !== false" />
            </template>
          </div>

          <div class="w-scroll" :class="$style.col">
            <div v-if="mech.id === 'betrayal'" :class="$style.toolbar">
              <WButton size="sm" icon="fas fa-th" @click="showBoard = !showBoard">{{ showBoard ? 'Hide board' : 'Full board' }}</WButton>
            </div>
            <template v-if="mech.id === 'betrayal'">
              <div class="w-group-label">Goals <span class="w-faint">(starred slots)</span></div>
              <div v-if="!goals.length" class="w-dim text-xs" :class="$style.pad">Star the slots you want (left) and this turns into a to-do list.</div>
              <div v-for="g in goalRows" :key="g.member" :class="$style.goal">
                <span class="w-trunc"><i :class="g.done ? 'fas fa-check-circle w-up' : 'far fa-circle w-accent'" /> {{ g.member }} → {{ DIVISIONS[g.di] }}</span>
                <span :class="$style.where" :title="`Where is ${g.member} now?`">
                  <button v-for="(d, di) in DIVISIONS" :key="d" type="button" :title="d"
                    :class="[$style.whereBtn, { [$style.whereOn]: betrayalAt[g.member] === di }]"
                    @click="setAt(g.member, di)">{{ d[0] }}</button>
                </span>
              </div>
              <template v-if="goals.length">
                <div class="w-group-label">When you meet</div>
                <div :class="$style.pad">
                  <WSelect v-model="metMember" :options="MEMBERS.map(m => ({ value: m, label: m }))" />
                  <div class="text-xs mt-1" :class="ADVICE_CLASS[metAdvice.kind]">{{ metAdvice.text }}</div>
                  <div class="flex items-center gap-1 mt-1 text-xs w-dim">
                    <span>{{ metMember }} is now in</span>
                    <button v-for="(d, di) in DIVISIONS" :key="d" type="button" :title="d"
                      :class="[$style.whereBtn, { [$style.whereOn]: betrayalAt[metMember] === di }]"
                      @click="setAt(metMember, di)">{{ d[0] }}</button>
                  </div>
                </div>
              </template>
            </template>
            <template v-if="scarabs.length">
              <div class="w-group-label">{{ scarabs.some(s => s.item.type === 'Scarab') ? 'Scarabs' : 'Thread' }}</div>
              <div v-for="s in scarabs" :key="s.item.name" class="w-row" :class="$style.scarabGrid">
                <span v-item-tip="s.item" class="w-trunc">{{ shortScarab(s.item.name) }}</span>
                <WPrice bulk :chaos="s.chaos" :divine="divine" class="justify-end" />
              </div>
            </template>
            <div class="w-group-label">Rules of thumb</div>
            <ul class="w-slot" :class="$style.tips">
              <li v-for="tip in mech.tips" :key="tip">{{ tip }}</li>
            </ul>
          </div>
        </div>
      </WPanel>

      <WPanel v-if="config.expanded && mech.id === 'betrayal' && showBoard" size-key="board" title="Syndicate board" width="auto" max-width="70vw">
        <template #actions>
          <WInfo text="Click a slot to star it. Green = top 10% by value now." />
          <WField v-model="boardQuery" icon="fas fa-search" placeholder="Search rewards" style="width: 12rem;" />
          <button class="w-icon-btn" @click="showBoard = false" title="Close"><i class="fas fa-times" /></button>
        </template>
        <div :class="$style.board">
          <span />
          <span v-for="m in MEMBERS" :key="m" :class="$style.boardHead">{{ m }}</span>
          <template v-for="(d, di) in DIVISIONS" :key="d">
            <span :class="$style.boardDiv">{{ d }}</span>
            <button v-for="m in MEMBERS" :key="m" type="button"
              :class="[$style.cell, {
                [$style.cellOn]: config.betrayalStars.includes(slotKey(m, di)),
                [$style.cellDim]: !boardMatch(m, d, rewardText(m, di))
              }]"
              @click="toggleStar(slotKey(m, di))">
              <span>{{ rewardText(m, di) }}</span>
              <span v-if="boardPrice(m, di) != null" class="text-xs" :class="isHot(boardPrice(m, di)) ? 'w-up' : 'w-faint'">
                <WPrice :chaos="boardPrice(m, di)" :divine="divine" />
              </span>
            </button>
          </template>
        </div>
      </WPanel>
    </div>
  </Widget>
</template>

<script lang="ts">
import { widgetMechanicsSpec } from '../widget-specs'
import type { MechanicsWidget } from './widget'
import type { Mechanic } from './data'

export default { widget: widgetMechanicsSpec }
</script>

<script setup lang="ts">
import { inject, computed, defineAsyncComponent, onUnmounted, shallowRef, watch } from 'vue'
import type { WidgetManager } from '@/web/overlay/interfaces'
import Widget from '@/web/overlay/Widget.vue'
import { toast, WInfo, WPanel, WSegmented, WButton, WPrice, WField, WSelect, WBanner, WIcon, WChip, WKbd, vItemTip } from '../ui'
import WTipLine from '../ui/WTipLine.vue'
import { retireHint } from '../shared/hints'
import { MainProcess } from '@/web/background/IPC'
import { RUNESHAPE_SCAN_TYPE, parseRuneshapeHotkeyTarget } from '../runeshape/widget'
import type { RuneshapeScanWidget } from '../runeshape/widget'
import { usePriceIndex } from '../market/price-index'
import DockItem from '../dock/DockItem.vue'
import { isModuleOn } from '../modules'
import { AppConfig } from '@/web/Config'
import type { DockMenuAction } from '../dock/dock'
import { mechanicIcon } from '../ui/game-icons'
import { useGoto } from '../tab-bar/goto'
import { dockIconEl, hideWhilePlaying, saveDock } from '../dock/dock'
import MechanicPrices from './MechanicPrices.vue'
import MechanicGlance from './MechanicGlance.vue'
import { gameMechanics, mechanicById, priceScarabs } from './data'
import { hiddenOf, isPoe2Mechanics, setHidden, usePoe2PriceItems, useGameMechanics } from './poe2-set'
import { DIVISIONS, MEMBERS, adviceFor, slotKey } from './betrayal'
import { useBetrayalSlots } from './betrayal-slots'
import type { AdviceKind } from './betrayal'
import { useMechanicZone } from './zone'
import { mechanicsAnchor } from '../ui/window-anchor'
import { usePoeninja } from '@/web/background/Prices'
import { divineRate } from '../shared/price-row'
import { formatPrice } from '../ui/format'

const props = defineProps<{
  config: MechanicsWidget
}>()

const wm = inject<WidgetManager>('wm')!

if (props.config.wmFlags[0] === 'uninitialized') {
  props.config.wmFlags = ['invisible-on-blur']
  props.config.wmTitle = 'League mechanics'
  // Above the stash and inventory panels, so the glance never covers them,
  // and clear of the tool rail.
  props.config.anchor = mechanicsAnchor()
  props.config.posChecked = true
  props.config.tab = 'delve'
  props.config.expanded = false
  props.config.autoSwitch = true
  props.config.hidden = []
  props.config.betrayalStars = []
  props.config.betrayalOverrides = {}
}

// What's new › Show me: the full panel on that mechanic. Before the check
// below, so a window Show me just made isn't hidden as a collapsed icon.
useGoto(props.config, 'woke-mechanics', {
  settlers: () => {
    if (hiddenOf(props.config).includes('settlers')) setHidden(props.config, hiddenOf(props.config).filter(id => id !== 'settlers'))
    props.config.tab = 'settlers'
    props.config.expanded = true
  },
  // PoE 2's What's new line opens on its first mechanic.
  breach: () => {
    if (hiddenOf(props.config).includes('breach')) setHidden(props.config, hiddenOf(props.config).filter(id => id !== 'breach'))
    props.config.tab = 'breach'
    props.config.expanded = true
  },
  // PoE 2's league, Conquerors of Wraeclast.
  conquerors: () => {
    if (hiddenOf(props.config).includes('conquerors')) setHidden(props.config, hiddenOf(props.config).filter(id => id !== 'conquerors'))
    props.config.tab = 'conquerors'
    props.config.expanded = true
  },
  // PoE 2's citadels and the Tower of Origins.
  citadels: () => {
    if (hiddenOf(props.config).includes('citadels')) setHidden(props.config, hiddenOf(props.config).filter(id => id !== 'citadels'))
    props.config.tab = 'citadels'
    props.config.expanded = true
  }
})

// The expanded window shows only with the overlay open; the dock covers play.
hideWhilePlaying(props.config)

// Open means the panel is showing, so the launcher opens it. The dock icon
// doesn't depend on this: it stays while the widget is hidden.
if (!props.config.expanded && props.config.wmWants === 'show') wm.hide(props.config.wmId)
watch(() => [props.config.wmWants, props.config.expanded] as const, ([wants, expanded], [wantsBefore]) => {
  if (wants !== 'show') return
  if (wantsBefore !== 'show') props.config.expanded = true
  else if (!expanded) wm.hide(props.config.wmId)
})

// Icons placed before: the old default spot (left edge, 30% down) is inside
// the stash grid. Move it above, once.
if (!props.config.posChecked) {
  const a = props.config.anchor
  if (a && a.pos === 'tl' && a.x < 30 && a.y >= 12 && a.y <= 85) props.config.anchor = { ...a, y: 8 }
  props.config.posChecked = true
}

const prices = usePriceIndex()
// PoE 2: the loaded poe.ninja prices (its market index is PoE 1's only).
const poe2Items = isPoe2Mechanics() ? usePoe2PriceItems() : null
const items = computed(() => poe2Items ? poe2Items.value : prices.snapshot.value?.items ?? [])
// One divine rate in every window: live poe.ninja's, else the saved prices' (shared/price-row.ts).
const liveRate = usePoeninja().xchgRate
const divine = computed(() => divineRate(liveRate.value, prices.snapshot.value?.divine))
const hasPrices = computed(() => items.value.length > 0)

// PoE 2: its own mechanics (poe2/mechanics.ts), loaded before any shows.
useGameMechanics()
const poe2 = isPoe2Mechanics()
const PLACEHOLDER: Mechanic = { id: 'loading', label: 'League mechanics', short: '…', icon: 'fas fa-puzzle-piece', groups: [], tips: [''] }
const visible = computed(() => gameMechanics.value.filter(m => !hiddenOf(props.config).includes(m.id)))
const mech = computed(() => {
  const m = mechanicById(props.config.tab)
  // A fresh window (or a hidden pick) opens on the first mechanic that isn't
  // the league's own: Breach in PoE 2, not Conquerors.
  return (m && !hiddenOf(props.config).includes(m.id)) ? m : (visible.value.find(x => !x.notDefault) ?? visible.value[0] ?? gameMechanics.value[0] ?? PLACEHOLDER)
})

const zoneMech = shallowRef<string | null>(null)
const zoneVendor = shallowRef<string | null>(null)
useMechanicZone((id) => {
  zoneMech.value = id
  if (id && props.config.autoSwitch && !hiddenOf(props.config).includes(id)) props.config.tab = id
}, (vendor) => { zoneVendor.value = vendor })
// The icon is contextual: it shows only in a zone with a mechanic.
const dockShow = computed(() => zoneMech.value != null && !hiddenOf(props.config).includes(zoneMech.value))
// So it always stands for the zone, whatever the full window was last left on.
const WickermanLine = defineAsyncComponent(() => import('../wickerman/MechanicsLine.vue'))
const wickermanOn = computed(() => isModuleOn(AppConfig(), 'wickerman'))

// PoE 2's Expedition card: a tip with Expedition Solver's read-once key (or
// its mode key, when that's the only one). Gone with ×, or the first time
// either key is pressed.
const RUNESHAPE_KEY_HINT = 'expedition-runeshape-key'
const runeshapeKey = computed(() => {
  if (!poe2 || dockMech.value.id !== 'expedition' || !isModuleOn(AppConfig(), 'runeshape-scan')) return null
  const w = AppConfig().widgets.find(w => w.wmType === RUNESHAPE_SCAN_TYPE) as RuneshapeScanWidget | undefined
  return w?.scanHotkey ?? w?.hotkey ?? null
})
const runeshapeKeyUsed = MainProcess.onEvent('MAIN->CLIENT::widget-action', (e) => {
  const what = parseRuneshapeHotkeyTarget(e.target)?.what
  if (what === 'read' || what === 'scan') retireHint(RUNESHAPE_KEY_HINT)
})
onUnmounted(() => runeshapeKeyUsed.abort())
const dockMech = computed(() => (zoneMech.value && mechanicById(zoneMech.value)) || mech.value)

function openFull () {
  props.config.tab = dockMech.value.id
  props.config.expanded = true
  wm.show(props.config.wmId)
}

function collapse () {
  props.config.expanded = false
  wm.hide(props.config.wmId)
}

const scarabs = computed(() => mech.value.scarabs ? priceScarabs(mech.value.scarabs, items.value) : [])

function shortScarab (name: string) {
  return name.replace(/ Scarab( of)?/, ':').replace(/:$/, '')
}

// ---- Betrayal ----
const division = shallowRef('2')
const showBoard = shallowRef(false)
const boardQuery = shallowRef('')

const { rewardText, slots, goals, betrayalAt, goalRows } = useBetrayalSlots(() => props.config, items)
const slotByKey = computed(() => new Map(slots.value.map(s => [s.key, s])))

const hotCut = computed(() => {
  const vals = slots.value.map(s => s.chaos).filter((c): c is number => c != null).sort((a, b) => b - a)
  return vals.length ? vals[Math.max(0, Math.ceil(vals.length * 0.1) - 1)] : Infinity
})
function rewardTitle (row: { bestName?: string, upTo?: number, count?: number, chaos: number | null }) {
  if (!row.bestName || row.upTo == null) return undefined
  if ((row.count ?? 1) <= 1) return row.bestName
  return `Typical value (median of ${row.count} possible items). Up to ${formatPrice(row.upTo)}: ${row.bestName}`
}

function boardPrice (m: string, di: number) { return slotByKey.value.get(slotKey(m, di))?.chaos ?? null }
function isHot (chaos: number | null) { return chaos != null && chaos >= hotCut.value }

const betrayalRows = computed(() => slots.value
  .filter(s => s.di === Number(division.value))
  .sort((a, b) => Number(b.starred) - Number(a.starred) || (b.chaos ?? -1) - (a.chaos ?? -1)))

function toggleStar (key: string) {
  const stars = props.config.betrayalStars
  props.config.betrayalStars = stars.includes(key) ? stars.filter(k => k !== key) : [...stars, key]
}

function setAt (member: string, di: number) {
  props.config.betrayalAt = { ...betrayalAt.value, [member]: di }
}
const metMember = shallowRef<string>(MEMBERS[0])
const metAdvice = computed(() => adviceFor(metMember.value, goals.value, betrayalAt.value))
const ADVICE_CLASS: Record<AdviceKind, string> = { move: 'w-accent', keep: 'w-up', execute: 'w-down', any: 'w-dim' }

function boardMatch (member: string, div: string, reward: string) {
  const q = boardQuery.value.trim().toLowerCase()
  if (!q) return true
  return member.toLowerCase().includes(q) || div.toLowerCase().includes(q) || reward.toLowerCase().includes(q)
}

// The icon's right-click menu.
const dockMenu = computed<DockMenuAction[]>(() => [
  {
    label: 'Switch mechanic by zone',
    icon: 'fas fa-random',
    checked: !!props.config.autoSwitch,
    action: () => { props.config.autoSwitch = !props.config.autoSwitch; saveDock() }
  },
  ...(zoneMech.value
    ? [{
        label: `Never show ${mechanicById(zoneMech.value)?.label ?? 'this mechanic'}`,
        icon: 'fas fa-eye-slash',
        action: () => {
          const id = zoneMech.value
          if (!id) return
          const el = dockIconEl('mechanics')
          setHidden(props.config, [...hiddenOf(props.config), id])
          saveDock()
          toast(`${mechanicById(id)?.label ?? 'Mechanic'} won't show`, {
            anchor: el,
            dock: true,
            undo: () => { setHidden(props.config, hiddenOf(props.config).filter(x => x !== id)); saveDock() }
          })
        }
      }]
    : [])
])
</script>

<style module>
.pad { padding: 4px var(--w-pad) 8px; }
.goal { display: flex; align-items: center; gap: 6px; padding: 3px var(--w-pad); font-size: var(--w-fs-md); }
.goal > :first-child { flex: 1; min-width: 0; }
.where { display: inline-flex; gap: 2px; }
.whereBtn {
  width: 20px;
  height: 20px;
  font-size: var(--w-fs-xs);
  border-radius: var(--w-r-sm);
  border: 1px solid var(--w-line);
  color: var(--w-dim);
  background: var(--w-panel-2);
}
.whereOn { color: var(--w-accent-fg); background: var(--w-accent); border-color: var(--w-accent); }
.split {
  display: grid;
  grid-template-columns: auto minmax(0, 1.3fr) minmax(0, 1fr);
  min-height: 0;
  height: 60vh;
  max-height: 30rem;
}
/* The rail always scrolls (17 mechanics), so its column sizes to the buttons
   plus a kept scrollbar gutter: the game look's 14px bar clipped a fixed 52px. */
.rail {
  display: flex;
  flex-direction: column;
  overflow-x: hidden;
  scrollbar-gutter: stable;
  gap: 2px;
  padding: 6px 4px;
  border-right: 1px solid var(--w-line);
}
.railBtn {
  position: relative;
  width: 42px;
  min-height: 38px;
  display: grid;
  place-items: center;
  gap: 1px;
  padding: 3px 0;
  border-radius: var(--w-r-sm);
  color: var(--w-dim);
  font-size: var(--w-fs-xs);
  font-weight: 600;
  letter-spacing: 0.04em;
}
.railBtn > i:first-child { font-size: var(--w-fs-lg); }
/* Full names: icon and name on one row. */
.railWide .railBtn {
  width: auto;
  min-width: 42px;
  grid-auto-flow: column;
  grid-template-columns: 20px max-content;
  justify-content: start;
  gap: 6px;
  padding: 3px 14px 3px 8px;
  letter-spacing: 0;
}
/* Sits at the rail's foot while the list scrolls. */
.railToggle {
  position: sticky;
  bottom: -6px;
  margin-top: auto;
  flex: none;
  min-height: 24px;
  color: var(--w-dim);
  background: var(--w-panel);
  border-top: 1px solid var(--w-line);
}
.railToggle:hover { color: var(--w-fg); }
.railBtn:hover { color: var(--w-fg); background: var(--w-panel-3); }
.railOn { color: var(--w-accent); background: var(--w-accent-soft); }
.dot { position: absolute; top: 4px; right: 5px; width: 6px; height: 6px; border-radius: 50%; background: var(--w-up); }
.col { min-height: 0; }
.col + .col { border-left: 1px solid var(--w-line); }
/* The game look: the open mechanic sits in a bag slot; the bronze bars between columns are poe-content.css's. */
:global([data-woke-art]) .col + .col { border-left: 0; }
:global([data-woke-art]) .railBtn { border-radius: 0; color: #ab774c; font-family: var(--w-label); }
:global([data-woke-art]) .railBtn:hover { background: none; color: #e7d3a8; }
:global([data-woke-art]) .railOn,
:global([data-woke-art]) .railOn:hover {
  color: #e3c48d; background: rgba(0, 0, 0, 0.55);
  box-shadow: inset 0 0 0 1px var(--w-slot-edge), inset 0 0 0 2px #000, inset 0 0 12px #000;
}
:global([data-woke-art]) .tips li::marker { color: #ab774c; }
.toolbar { display: flex; align-items: center; gap: 8px; padding: 8px var(--w-pad) 4px; }
.btrGrid { grid-template-columns: 22px 70px minmax(0, 1fr) 60px; }
.scarabGrid { grid-template-columns: minmax(0, 1fr) minmax(64px, max-content); }
.tips {
  margin: 2px var(--w-pad) 10px;
  padding: 6px 10px 6px 24px;
  list-style: disc;
  background: var(--w-panel-2);
  border: 1px solid var(--w-line);
  border-radius: var(--w-r-sm);
  display: grid;
  gap: 4px;
}
.tips li::marker { color: var(--w-accent); }

.board {
  display: grid;
  grid-template-columns: 96px repeat(17, minmax(80px, 1fr));
  font-size: var(--w-fs-sm);
  overflow-x: auto;
}
.boardHead {
  padding: 6px 4px;
  text-align: center;
  font-family: var(--w-head);
  border-bottom: 1px solid var(--w-line);
  position: sticky;
  top: 0;
  background: var(--w-panel-2);
}
.boardDiv {
  padding: 6px 8px;
  color: var(--w-accent);
  font-family: var(--w-head);
  border-right: 1px solid var(--w-line);
  position: sticky;
  left: 0;
  background: var(--w-panel-2);
}
.cell {
  display: grid;
  gap: 2px;
  align-content: start;
  text-align: left;
  min-height: 56px;
  padding: 5px;
  border-right: 1px solid var(--w-line-soft);
  border-bottom: 1px solid var(--w-line-soft);
}
.cell:hover { background: var(--w-accent-soft); }
.cellOn { background: var(--w-accent-soft); box-shadow: inset 0 0 0 1px var(--w-line-strong); }
.cellDim { opacity: 0.28; }
</style>
