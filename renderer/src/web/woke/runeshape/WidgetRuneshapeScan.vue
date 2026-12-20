<template>
  <Widget :config="config" move-handles="corners" :inline-edit="false">
    <DockItem :menu="dockMenu" id="runeshape-scan" title="Expedition Solver" :show="!!config.iconOn || ((running || paused) && !readOnce) || !!message || carriedRunes.length > 0"
      :game-click="modeOnOff"
      :led="message ? 'error' : paused ? 'warn' : running && !readOnce ? 'on' : null"
      :wm-id="config.wmId" card-width="20rem">
      <template #card>
        <div v-if="message" class="w-warn" :class="$style.cardMsg">{{ message }}</div>
        <div v-else-if="paused" class="w-dim" :class="$style.cardMsg">Paused while another scan runs. It resumes when that stops.</div>
        <!-- Guy's pick B: a Passive / Always on switch, three steps with the marks legend under step 2. -->
        <div :class="$style.watchRow" data-testid="runeshape-card">
          <div :class="$style.mode" role="group" aria-label="Mode">
            <button type="button" :class="[$style.modeBtn, { [$style.picked]: !watching }]" :aria-pressed="!watching" data-testid="runeshape-passive"
              @click="watching && modeOnOff()">Passive</button>
            <button type="button" :class="[$style.modeBtn, { [$style.picked]: watching, [$style.live]: watching }]" :aria-pressed="watching" data-testid="runeshape-watch"
              @click="!watching && modeOnOff()"><span v-if="watching" :class="$style.dot" />Always on</button>
          </div>
          <span :class="$style.hint">{{ watching
            ? 'Re-reads the screen whenever a panel below is open. Stops by itself after 30 min out of game.'
            : paused
              ? 'Another scan has the screen. Always on takes it over.'
              : (config.scanHotkey ? `Reads only when you press ${config.scanHotkey}. Always on re-reads by itself; a left-click on the dock icon switches too.` : 'Always on re-reads the screen by itself; a left-click on the dock icon switches too.') }}</span>
        </div>
        <ol :class="$style.steps">
          <li><span :class="$style.n">1</span><div>Open the <b>Expedition Combinations</b> panel in game.<template v-if="watching"> Marks appear on their own, no key needed.</template></div></li>
          <li>
            <span :class="$style.n">2</span>
            <div>
              <template v-if="!watching && config.scanHotkey">Press <WKbd :keys="config.scanHotkey" />: reads the panel once (OCR) and marks each gilded rune. Marks clear at your next click in game.</template>
              <template v-else-if="!watching">Click Always on: it reads the panel (OCR) and marks each gilded rune.</template>
              <template v-else>What the marks mean:</template>
              <div :class="$style.legend" data-testid="runeshape-legend">
                <span :class="[$style.sw, $style.gold]" /><span>weight above 2: worth carrying</span>
                <span :class="$style.sw"><i :class="['fas fa-star', $style.lstar]" /></span><span>best pick: top new rune of the best row (only when weights differ)</span>
                <span :class="[$style.sw, $style.under]" /><span>weight 2 or less</span>
                <span :class="[$style.sw, $style.slash]" /><span>already in your list below</span>
                <span :class="$style.sw"><b :class="$style.lq">?</b></span><span>not recognised: name it once in the Expedition Solver window</span>
                <span v-if="config.showPrices" :class="$style.lprice">price</span><span v-if="config.showPrices">reward price (poe.ninja); green is the highest</span>
              </div>
            </div>
          </li>
          <li>
            <span :class="$style.n">3</span>
            <div>Taking a rune? Hover it, press <template v-if="config.carryHotkey"><WKbd :keys="config.carryHotkey" /> (or right-click it while marked)</template><template v-else>right-click on it while it's marked</template>. Adds it to the list below; again removes it.</div>
          </li>
        </ol>
        <div v-if="!watching && config.scanHotkey && config.showRumours" :class="$style.note"><WKbd :keys="config.scanHotkey" /> also rates <b>Island Rumours</b> (S+ to D) and a charted island's tooltip.</div>
        <div :class="$style.carriedHead">
          <span class="flex-1">Taking to the next Remnant</span>
          <span v-if="carriedRunes.length" class="w-count">{{ carriedRunes.length }}</span>
        </div>
        <CarriedGrid v-if="carriedRunes.length" :slots="carriedRunes" />
        <div v-if="carriedRunes.length" :class="$style.clearRow">
          <WButton size="sm" variant="ghost" data-testid="runeshape-clear" title="Forget these runes. You can undo." @click="resetRun('icon')"><i class="fas fa-redo" /> Clear list</WButton>
          <WKbd v-if="config.resetHotkey" :keys="config.resetHotkey" />
        </div>
        <div v-else :class="$style.empty" data-runeshape-empty>Empty.</div>
      </template>
    </DockItem>
    <WPanel ref="panel" :title="config.wmTitle || 'Expedition Solver'" icon="runeshape" width="21rem">
      <template #actions>
        <!-- The scan area as a chip (Guy's pick A): a click opens the box. -->
        <WChip clickable :class="$style.areaChip" data-goto-spot="scan-area" data-testid="runeshape-area-open"
          :title="config.area ? 'Scan area set by hand. Click: show it and move it' : 'Scan area: the built-in place. Click: show it and move it'"
          @click="startAreaSetup()">{{ areaChipLabel(config.area) }} <i class="fas fa-pen" :class="$style.pen" /></WChip>
      </template>
      <div v-if="message" class="w-warn text-xs px-3 pt-2">{{ message }}</div>
      <div v-else-if="setupProblem" class="w-warn text-xs px-3 pt-2"><i class="fas fa-exclamation-triangle" /> {{ setupProblem }}</div>
      <!-- Two tiles say the state (Guy's pick A, as Map mods' scan tiles):
           the running one lit with its light inside; a click starts or stops it. -->
      <div :class="$style.tiles">
        <div :class="[$style.tile, { [$style.tileOn]: tiles.read === 'on', [$style.tilePaused]: tiles.read === 'paused' }]">
          <button type="button" :class="$style.tileMain" data-testid="runeshape-tile-read" :aria-pressed="tiles.read !== 'off'"
            :title="tiles.read === 'paused' ? 'Paused while another scan runs' : tiles.read === 'on' ? 'Reading the screen until your next click in game. Click: stop' : 'Read the screen once: the Combinations panel or a charted island. Any click in game puts it away'"
            @click="readNow().catch(() => {})">
            <span :class="$style.led" /><span :class="$style.tname">Read once</span>
          </button>
          <WKbd v-if="config.scanHotkey" :keys="config.scanHotkey" />
          <button v-else type="button" :class="$style.addKey" data-testid="runeshape-read-key" title="Set the read key" @click="openKeySettings()">+ key</button>
        </div>
        <div :class="[$style.tile, { [$style.tileOn]: tiles.watch === 'on', [$style.tilePaused]: tiles.watch === 'paused' }]">
          <button type="button" :class="$style.tileMain" data-testid="runeshape-tile-watch" :aria-pressed="tiles.watch !== 'off'"
            :title="tiles.watch === 'paused' ? 'Paused while another scan runs. Click: take the screen over' : tiles.watch === 'on' ? 'Watching: marks each panel as it opens. Click: stop' : 'Watch: re-reads the screen whenever a panel is open, till stopped'"
            @click="modeOnOff()">
            <span :class="$style.led" /><span :class="$style.tname">Watch</span>
          </button>
          <WKbd v-if="config.hotkey" :keys="config.hotkey" />
          <button v-else type="button" :class="$style.addKey" data-testid="runeshape-watch-key" title="Set the Watch key" @click="openKeySettings()">+ key</button>
        </div>
      </div>
      <div :class="$style.carriedHead">
        <span class="flex-1">Taking to the next Remnant<span v-if="carriedRunes.length" class="w-count">{{ carriedRunes.length }}</span></span>
        <button v-if="carriedRunes.length" type="button" class="w-icon-btn" data-testid="runeshape-clear-panel"
          :title="config.resetHotkey ? `Clear the list (${config.resetHotkey}). You can undo.` : 'Clear the list. You can undo.'" @click="resetRun()"><i class="fas fa-redo" /></button>
      </div>
      <CarriedGrid :slots="carriedRunes" removable add-slot :carry-key="config.carryHotkey" @remove="toggleCarried" @set-key="openKeySettings()" />
      <div v-if="unnamed.length" :class="$style.carriedHead"><span class="flex-1">Name these once (the reward beside them can't be read)</span></div>
      <div v-for="u in unnamed" :key="u.carryId" :class="$style.nameRow" data-testid="runeshape-unnamed">
        <span class="flex-1 w-trunc w-dim">{{ u.where }}</span>
        <select class="rounded w-input px-1" :value="''" data-no-item-tip="Runeshape glyph names, not items" @change="nameGlyph(u, ($event.target as HTMLSelectElement).value)">
          <option value="" disabled>Which rune?</option>
          <option v-for="r in RUNES_BY_NAME" :key="r.id" :value="r.id">{{ r.name }}</option>
        </select>
      </div>
    </WPanel>
    <Teleport to="body">
      <div v-if="running && combos" :class="$style.layer" data-testid="runeshape-marks">
        <template v-for="(row, ri) in combos" :key="ri">
          <div v-for="(k, ki) in row.keys" :key="`${ri}-${ki}`"
            :class="[$style.mark, $style[k.mark], { [$style.pick]: k.topPick }]" :style="rectStyle(k.rect)"
            :data-rune="k.runeId ?? 'unknown'" :data-mark="k.mark" :title="runeTitle(k)">
            <span v-if="k.topPick" :class="$style.star"><i class="fas fa-star" /></span>
            <span v-else-if="!k.runeId" :class="$style.unknown" title="Not named yet: name it in the Expedition Solver panel">?</span>
          </div>
          <!-- The best-paying reward: a green outline round its text, and its chip lit. -->
          <div v-if="config.showPrices && isBest(row)" :class="$style.bestRow" :style="rectStyle(row.textRect)" data-testid="runeshape-best" />
          <div v-if="config.showPrices && row.reward" :class="[$style.priceChip, { [$style.best]: isBest(row) }]" :style="chipStyle(row.textRect)"
            data-testid="runeshape-price" :data-priced="row.price != null" :data-best="isBest(row)"
            v-item-tip="{ name: row.pool ? row.pool.top.name : row.reward.name }">
            <i v-if="isBest(row)" class="fas fa-arrow-up" />
            <span v-if="row.pool" :class="$style.upTo" data-testid="runeshape-pool">up to</span>
            <WPrice :chaos="row.price" :divine="divine" none="No poe.ninja price for this reward" />
          </div>
        </template>
      </div>
      <div v-if="running && rumours && config.showRumours" :class="$style.layer" data-testid="runeshape-rumours">
        <div v-for="(l, i) in rumours.lines" :key="i" :class="$style.rumour" :style="rumourStyle(l.rect)">
          <template v-if="l.rumour">
            <span :class="$style.rmap">{{ l.rumour.map }}</span>
            <span class="w-dim w-trunc">{{ l.rumour.mods }}</span>
            <span :class="[$style.tier, { [$style.tbest]: l.best }]" :style="{ color: tierColor(l.rumour.rating) }">
              <i v-if="l.best" class="fas fa-star" :class="$style.rstar" title="Best rumour here" /> {{ l.rumour.rating }}
            </span>
          </template>
          <span v-else class="w-faint">Can't read this one</span>
        </div>
      </div>
      <div v-if="running && mapTip && config.showRumours" :class="$style.layer" data-testid="runeshape-map-tip">
        <div :class="[$style.rumour, $style.big]" :style="mapTipStyle(mapTip)">
          <template v-if="mapTip.rumour">
            <span :class="$style.rmap">{{ mapTip.rumour.name }}</span>
            <span class="w-dim w-trunc">{{ mapTip.rumour.mods }}</span>
            <span :class="$style.tier" :style="{ color: tierColor(mapTip.rumour.rating) }">{{ mapTip.rumour.rating }}</span>
          </template>
          <template v-else>
            <span :class="$style.rmap">{{ mapTip.title }}</span>
            <span class="w-faint" data-testid="runeshape-map-unrated">not rated</span>
          </template>
        </div>
      </div>
      <AreaSetup v-if="areaInitial" :initial="areaInitial" @save="saveArea" @auto="saveArea(null)" @cancel="areaInitial = null" />
    </Teleport>
  </Widget>
</template>

<script lang="ts">
import { widgetRuneshapeScanSpec } from '../widget-specs'

export default { widget: widgetRuneshapeScanSpec }
</script>

<script setup lang="ts">
import { computed, inject, onUnmounted, shallowRef, watch } from 'vue'
import AreaSetup from './AreaSetup.vue'
import { saveConfig } from '@/web/Config'
import { useGoto } from '../tab-bar/goto'
import { MainProcess } from '@/web/background/IPC'
import { usePoeninja } from '@/web/background/Prices'
import type { WidgetManager } from '@/web/overlay/interfaces'
import Widget from '@/web/overlay/Widget.vue'
import { WPanel, WButton, WChip, WKbd, WPrice, toast, vItemTip } from '../ui'
import { hostRequest } from '../shared/host'
import DockItem from '../dock/DockItem.vue'
import type { DockMenuAction } from '../dock/dock'
import { dockConfig, dockIconEl, hideWhilePlaying, isDismissed, openOverlay, openSettingsPage, wakeIcon } from '../dock/dock'
import CarriedGrid from './CarriedGrid.vue'
import { areaChipLabel, carriedSlot, solverTiles } from './solver-view'
import { matchRumourMap, rateRumourLines } from './rumours'
import type { Rumour } from './rumours'
import { RUNES, bestPriceOf, loadCombinations, rewardOf, runeById, runeFromTooltip, scoreRows } from './runes'
import { ITEM_BY_REF, isPoe2Data } from '@/assets/data'
import type { Poe2UniqueInfo } from '@/assets/data/poe2/wiki'
import type { ScannedRow, ScoredKey, ScoredRow } from './runes'
import { isUniquePool, uniquePoolPrice } from './unique-pool'
import type { PoolPrice } from './unique-pool'
import { initRuneshapeScanWidget, normalizeRuneshapeScanWidget, parseRuneshapeHotkeyTarget } from './widget'
import type { RuneshapeScanWidget } from './widget'

const props = defineProps<{ config: RuneshapeScanWidget }>()
const wm = inject<WidgetManager>('wm')!

if (props.config.wmFlags[0] === 'uninitialized') {
  initRuneshapeScanWidget(props.config)
  wm.show(props.config.wmId)
}
normalizeRuneshapeScanWidget(props.config)
hideWhilePlaying(props.config)

type Frac = { x: number, y: number, width: number, height: number }
type Panel =
  | { kind: 'combos', rows: ScannedRow[] }
  | { kind: 'rumours', body: Frac, lines: Array<{ text: string, rect: Frac }> }
  | { kind: 'map', title: string, rect: Frac, mods?: Frac }

const running = shallowRef(false)
const paused = shallowRef(false)
const message = shallowRef<string | null>(null)
const panelRead = shallowRef<Panel | null>(null)

const ninja = usePoeninja()
ninja.queuePricesFetch()
const divine = computed(() => ninja.xchgRate.value ?? null)
// Reads the prices' age, so chips follow a new download; none before the first.
function priceOf (name: string): number | null {
  if (ninja.updatedAt.value == null) return null
  if (name === 'Chaos Orb') return 1
  return ninja.findPriceByQuery({ ns: 'ITEM', name, variant: undefined })?.chaos ?? null
}

type ComboRow = ScoredRow & { reward: { name: string, quantity: number } | null, price: number | null, pool: PoolPrice | null }
// The Combinations table loads after startup (PoE 2 only): rows are named
// again once it's here.
const tableAt = shallowRef(0)
if (isPoe2Data()) loadCombinations().then(() => { tableAt.value++ }).catch(() => {})

// Slot rewards ("Unique Belt") are priced at the dearest unique that can
// come out (unique-pool.ts), from poe2wiki's unique list: loaded the first
// time a panel shows one.
const uniqueList = shallowRef<Record<string, Poe2UniqueInfo> | null>(null)
let uniquesAsked = false
function askUniques () {
  if (uniquesAsked || !isPoe2Data()) return
  uniquesAsked = true
  import('@/assets/data/poe2/wiki')
    .then(m => m.loadPoe2Uniques())
    .then(u => { uniqueList.value = u.file.uniques })
    .catch(() => { uniquesAsked = false })
}
const poolCache = new Map<string, PoolPrice | null>()
let poolCacheAt: number | null = null
function poolOf (rewardName: string): PoolPrice | null {
  const list = uniqueList.value
  const at = ninja.updatedAt.value
  if (!list || at == null) return null
  if (poolCacheAt !== at) { poolCache.clear(); poolCacheAt = at }
  if (!poolCache.has(rewardName)) {
    poolCache.set(rewardName, uniquePoolPrice(rewardName, list,
      base => ITEM_BY_REF('ITEM', base)?.[0]?.craftable?.category,
      (name, base) => (ninja.findPriceByQuery({ ns: 'UNIQUE', name, variant: base }) ?? ninja.findRowByName('UNIQUE', name))?.chaos ?? null))
  }
  return poolCache.get(rewardName) ?? null
}

const combos = computed<ComboRow[] | null>(() => {
  const p = tableAt.value >= 0 ? panelRead.value : null
  if (p?.kind !== 'combos') return null
  return scoreRows(p.rows, { weights: props.config.weights, carried: props.config.carried, glyphs: props.config.glyphs }).map(r => {
    const reward = rewardOf(r.text)
    if (reward && isUniquePool(reward.name)) {
      askUniques()
      const pool = poolOf(reward.name)
      return { ...r, reward, price: pool ? pool.top.chaos * reward.quantity : null, pool }
    }
    const each = reward ? priceOf(reward.name) : null
    return { ...r, reward, price: each == null || !reward ? null : each * reward.quantity, pool: null }
  })
})

// The best-paying reward on screen (bestPriceOf): green outline.
const bestPrice = computed(() => bestPriceOf((combos.value ?? []).map(r => r.price)))
const isBest = (row: ComboRow) => bestPrice.value != null && row.price != null && row.price >= bestPrice.value * 0.995

const rumours = computed(() => {
  const p = panelRead.value
  if (p?.kind !== 'rumours') return null
  const rated = rateRumourLines(p.lines.map(l => l.text))
  return { body: p.body, lines: p.lines.map((l, i) => ({ rect: l.rect, rumour: rated[i].rumour as Rumour | null, best: rated[i].best })) }
})

// A charted island's tooltip: the rumour its map came from.
const mapTip = computed(() => {
  const p = panelRead.value
  if (p?.kind !== 'map') return null
  // An island off the tier list still shows its name: the read worked.
  const rumour = matchRumourMap(p.title)?.rumour ?? null
  return { rect: p.rect, mods: p.mods, title: p.title, rumour }
})

const TIER_COLORS: Record<string, string> = {
  'S+': 'rgb(244,128,246)',
  'S': 'rgb(244,128,246)',
  'A+': 'rgb(255,236,110)',
  'A': 'rgb(120,216,120)',
  'B+': 'rgb(96,176,232)',
  'B': 'rgb(96,176,232)',
  'C+': 'rgb(176,176,176)',
  'C': 'rgb(176,176,176)',
  'D': 'rgb(214,96,96)'
}
const tierColor = (rating: string) => TIER_COLORS[rating.trim().toUpperCase()] ?? 'rgb(176,176,176)'

const pct = (v: number) => `${(v * 100).toFixed(3)}%`
const rectStyle = (r: Frac) => ({ left: pct(r.x), top: pct(r.y), width: pct(r.width), height: pct(r.height) })
// Just before the reward's name, centred on its line.
// Right of the rows, in one column: past the widest reward text, so every
// chip starts at the same place whatever its row says.
const chipColumn = computed(() => Math.max(0, ...(combos.value ?? []).map(r => r.textRect.x + r.textRect.width)))
const chipStyle = (r: Frac) => ({ left: pct(chipColumn.value), top: pct(r.y + r.height / 2) })
// Beside the panel, on the rumour's own line.
// Left of the panel, ending at its edge (as picked): over the atlas, never
// past the screen's edge as the panel sits on the right.
const rumourStyle = (r: Frac) => ({ right: pct(1 - (rumours.value?.body.x ?? 0) + 0.006), top: pct(r.y + r.height / 2) })

// Above the map's name, centred on it (the tooltip's own header is below).
// Right of the tooltip, on its title's line: clear of the cursor, which sits
// on the island above it. Without the mod lines' width: above the title.
const mapTipStyle = (t: { rect: Frac, mods?: Frac }) => {
  const right = Math.max(t.rect.x + t.rect.width, t.mods ? t.mods.x + t.mods.width : 0)
  return t.mods
    ? { left: pct(right), top: pct(t.rect.y + t.rect.height / 2), transform: 'translate(4vh, -50%)' }
    : { left: pct(t.rect.x + t.rect.width / 2), top: pct(t.rect.y), transform: 'translate(-50%, calc(-100% - 8px))' }
}

function runeTitle (k: ScoredKey) {
  const r = runeById(k.runeId)
  const name = r ? `${r.name}: ${r.effect}` : 'Unknown rune'
  const what = k.mark === 'carried' ? 'carried already' : k.topPick ? 'best pick here' : k.mark === 'valuable' ? 'worth carrying' : 'new'
  return `${name} (${what}, weight ${k.weight})`
}

// Gilded runes on screen that neither the reward nor a known glyph names.
const RUNES_BY_NAME = [...RUNES].sort((a, b) => a.name.localeCompare(b.name))
const unnamed = computed(() => {
  const seen = new Set<string>()
  const out: Array<{ carryId: string, hash: string, hue: number, where: string }> = []
  for (const row of combos.value ?? []) {
    for (const k of row.keys) {
      if (k.runeId || seen.has(k.carryId)) continue
      seen.add(k.carryId)
      out.push({ carryId: k.carryId, hash: k.hash, hue: k.hue, where: `${(row.reward?.name ?? row.text.trim()) || 'A row'}, rune ${k.cellIndex + 1} of ${k.cellCount}` })
    }
  }
  return out
})

function nameGlyph (u: { carryId: string, hash: string, hue: number }, runeId: string) {
  if (!runeById(runeId)) return
  // Named again: the new name replaces the old one.
  props.config.glyphs = [...props.config.glyphs.filter(g => g[0] !== u.hash || g[1] !== u.hue), [u.hash, u.hue, runeId]]
  // Carried while unnamed: carried by its name from now on.
  if (props.config.carried.includes(u.carryId)) {
    setCarried([...new Set(props.config.carried.map(id => id === u.carryId ? runeId : id))])
  }
}

const carriedRunes = computed(() => props.config.carried.map(id => carriedSlot(id)))

// The keys are set on Settings › Expedition Solver ("+ key" on a tile).
function openKeySettings () {
  openSettingsPage(wm, 'Expedition Solver')
}

function setCarried (list: string[]) {
  props.config.carried = list
}

function toggleCarried (id: string) {
  const list = props.config.carried
  setCarried(list.includes(id) ? list.filter(x => x !== id) : [...list, id])
}

const panel = shallowRef<InstanceType<typeof WPanel> | null>(null)
// Watching (Expedition mode): reads again each time a panel opens, till stopped.
// Alt + Q's one read isn't watching.
const watching = computed(() => running.value && !readOnce.value && !paused.value)
// The window's two tiles: which one is lit.
const tiles = computed(() => solverTiles({ running: running.value, readOnce: readOnce.value, paused: paused.value }))
function resetRun (from?: 'icon') {
  const before = props.config.carried
  if (!before.length) return
  setCarried([])
  toast('Taking to the next Remnant: list cleared', { anchor: from === 'icon' ? dockIconEl('runeshape-scan') : panel.value?.el, dock: from === 'icon', undo: () => { setCarried(before) } })
}

// The gilded rune at a point (window fractions): on its cell, or just beside it.
function keyAt (at: { x: number, y: number }): ScoredKey | null {
  let best: ScoredKey | null = null
  let bestD = Infinity
  for (const k of (combos.value ?? []).flatMap(r => r.keys)) {
    const cx = k.rect.x + k.rect.width / 2
    const cy = k.rect.y + k.rect.height / 2
    const d = Math.hypot((at.x - cx) / k.rect.width, (at.y - cy) / k.rect.height)
    if (d < 0.75 && d < bestD) { best = k; bestD = d }
  }
  return best
}

// The carry key: the gilded rune under the mouse is taken (or not after all).
// Off the Combinations panel, a socketed rune's tooltip names it instead.
async function carryUnderMouse () {
  if (combos.value) {
    const at = await hostRequest('runeshape-scan-cursor', null).catch(() => null)
    const k = at ? keyAt(at) : null
    if (k) { toggleCarried(k.carryId); return }
  }
  const tip = await hostRequest('runeshape-scan-tooltip', null).catch(() => null)
  const rune = tip ? runeFromTooltip(tip.lines) : null
  if (!rune) {
    toast('No rune under the mouse: hover a gilded rune or a socketed rune\'s tooltip', { anchor: dockIconEl('runeshape-scan'), dock: true })
    return
  }
  const was = props.config.carried.includes(rune.id)
  toggleCarried(rune.id)
  toast(was ? `${rune.name}: off the list` : `${rune.name}: taking to the next Remnant`, { anchor: dockIconEl('runeshape-scan'), dock: true })
}

const setupProblem = shallowRef<string | null>(null)
hostRequest('ocr-check', null)
  .then(c => { setupProblem.value = c.ok ? null : c.message })
  .catch(() => {})

const events = MainProcess.onEvent('MAIN->CLIENT::woke-event', ({ topic, data }) => {
  if (topic !== 'runeshape-scan') return
  const d = data as { type: string, running?: boolean, paused?: boolean, message?: string, reading?: { data?: Panel }, at?: { x: number, y: number } }
  if (d.type === 'state') {
    running.value = Boolean(d.running)
    paused.value = Boolean(d.paused)
    message.value = d.message ?? null
    if (!running.value) panelRead.value = null
  } else if (d.type === 'clear') {
    panelRead.value = null
  } else if (d.type === 'right-click' && d.at) {
    // A right-click on a gilded rune: taken (or not after all).
    const k = keyAt(d.at)
    if (k) toggleCarried(k.carryId)
  } else if (d.type === 'reading') {
    panelRead.value = d.reading?.data ?? null
  }
})

// `once` only from the read key: a button's click event must never count as
// it (the panel's Start was a one-off read that the next click stopped).
async function toggle (once?: boolean) {
  once = once === true
  message.value = null
  const stopping = running.value && !paused.value
  try {
    if (stopping) {
      await hostRequest('runeshape-scan-stop', null)
      running.value = false
      panelRead.value = null
    } else {
      const res = await hostRequest('runeshape-scan-start', once ? { once: true } : null)
      running.value = res.running
      if (res.running && !once) iconStays()
      if (res.running) wm.show(props.config.wmId)
    }
  } catch (err) {
    message.value = err instanceof Error ? err.message : String(err)
    wm.show(props.config.wmId)
  }
}

// The read key (Alt + Q): what's on screen now, put away by any click. With Expedition mode on it
// reads again; off, it scans until the panel or tooltip is gone (or nothing
// shows at all), then stops by itself. Pressed again while reading: stops.
const readOnce = shallowRef(false)
let readTimer: ReturnType<typeof setTimeout> | null = null
// Nothing of ours on screen this long after the key: the read stops.
const NOTHING_MS = 3000
const GONE_MS = 1500
function armReadStop (ms: number) {
  if (readTimer) clearTimeout(readTimer)
  readTimer = setTimeout(() => {
    readTimer = null
    if (!readOnce.value || !running.value) return
    // A stop, not toggle(): paused by another scan, toggle() would start it.
    hostRequest('runeshape-scan-stop', null)
      .then(() => { running.value = false; panelRead.value = null })
      .catch(() => {})
  }, ms)
}
async function readNow () {
  if (running.value && !readOnce.value) {
    await hostRequest('runeshape-scan-reread', null)
    return
  }
  if (running.value) { await toggle(); return }
  readOnce.value = true
  await toggle(true)
  // The first reading may be here already (it can beat the start's reply):
  // then the panel is up, and its going away stops the read.
  // Still a one-off read while it runs (main stops it at the next click):
  // only a read that didn't start is over.
  if (!running.value) readOnce.value = false
  else if (!panelRead.value) armReadStop(NOTHING_MS)
}
watch(panelRead, (p, was) => {
  if (!readOnce.value) return
  if (p) {
    if (readTimer) clearTimeout(readTimer)
    readTimer = null
  } else if (was) armReadStop(GONE_MS)
})
watch(running, (r) => {
  if (r) return
  readOnce.value = false
  if (readTimer) clearTimeout(readTimer)
  readTimer = null
})

// Expedition mode on or off: its key, or a click on the dock icon. Reading
// once (Alt + Q) turns into watching from here.
function modeOnOff () {
  if (readOnce.value && running.value) {
    readOnce.value = false
    if (readTimer) clearTimeout(readTimer)
    readTimer = null
    // Main drops the read's "any click puts it away" too.
    hostRequest('runeshape-scan-start', null).then((res) => {
      running.value = res.running
      if (res.running) iconStays()
    }).catch((err) => {
      message.value = err instanceof Error ? err.message : String(err)
    })
    return
  }
  toggle().catch(() => {})
}

// Expedition mode turned on: the icon is back in the row (unless dismissed for
// good) and stays there, on or off, until it's dismissed.
function iconStays () {
  props.config.iconOn = true
  wakeIcon('runeshape-scan')
}
watch(() => isDismissed('runeshape-scan') || dockConfig().hidden.includes('runeshape-scan'), (gone) => {
  if (gone && props.config.iconOn) props.config.iconOn = false
}, { immediate: true })

const hotkeys = MainProcess.onEvent('MAIN->CLIENT::widget-action', (e) => {
  const t = parseRuneshapeHotkeyTarget(e.target)
  if (t?.id !== props.config.wmId) return
  if (t.what === 'read') readNow().catch(() => {})
  else if (t.what === 'scan') modeOnOff()
  else if (t.what === 'carry') carryUnderMouse().catch(() => {})
  else resetRun('icon')
})

hostRequest('runeshape-scan-status', null)
  .then(s => { running.value = s.running; paused.value = Boolean(s.paused) })
  .catch(() => {})

onUnmounted(() => {
  events.abort()
  if (readTimer) clearTimeout(readTimer)
  hotkeys.abort()
  // Removed or switched off: nothing else could stop the screenshots.
  if (running.value) hostRequest('runeshape-scan-stop', null).catch(() => {})
})

// What's new's Show me: the panel is open already; the spot flashes.
useGoto(props.config, 'woke-runeshape-scan', { panel: () => {}, spots: { 'scan-area': () => {} } })

// The scan area: main reads the Combinations panel there.
type Area = NonNullable<RuneshapeScanWidget['area']>
const areaInitial = shallowRef<Area | null>(null)
watch(() => props.config.area, (area) => {
  hostRequest('runeshape-scan-area', { area: area ?? null }).catch(() => {})
}, { immediate: true, deep: true })

// The box needs the mouse: the overlay opens with it (from the dock menu it
// isn't open), and back in the game the box goes, so it never sits there.
watch(() => wm.active.value, (a) => { if (!a) areaInitial.value = null })

async function startAreaSetup () {
  openOverlay()
  const res = await hostRequest('runeshape-scan-area', { area: props.config.area ?? null }).catch(() => null)
  areaInitial.value = props.config.area ?? res?.auto ?? { x: 0.03, y: 0.14, width: 0.26, height: 0.5 }
}

function saveArea (area: Area | null) {
  areaInitial.value = null
  props.config.area = area
  saveConfig()
  toast(area ? 'Scan area saved' : 'Scan area: automatic again', { anchor: dockIconEl('runeshape-scan'), dock: true })
}

const dockMenu = computed<DockMenuAction[]>(() => [
  { label: running.value && !paused.value ? 'Stop scanning' : 'Start scanning', icon: running.value && !paused.value ? 'fas fa-stop' : 'fas fa-play', action: () => { toggle().catch(() => {}) } },
  { label: 'Clear rune list', icon: 'fas fa-redo', disabled: !props.config.carried.length, action: () => { resetRun('icon') } },
  { label: 'Set scan area', icon: 'fas fa-vector-square', action: () => { startAreaSetup().catch(() => {}) } }
])
</script>

<style module>
/* The two scan tiles, as Map mods' (MapScanBox): lit gold while running,
   the light inside. Hover only lights the edge. */
.tiles { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 8px; padding: 8px var(--w-pad) 2px; }
.tile {
  display: flex; flex-direction: column; align-items: center; gap: 4px; padding: 8px 6px;
  border: 1px solid var(--w-line); border-radius: var(--w-r-md); background: var(--w-panel-2);
  color: var(--w-fg); text-align: center;
}
.tile:hover { border-color: color-mix(in srgb, var(--w-accent) 50%, var(--w-line)); }
.tile:focus-within { outline: 1px solid var(--w-accent); outline-offset: 1px; }
.tileOn { border-color: var(--w-accent); background: color-mix(in srgb, var(--w-accent) 12%, transparent); box-shadow: 0 0 8px color-mix(in srgb, var(--w-accent) 30%, transparent); }
.tileMain { display: inline-flex; align-items: center; justify-content: center; gap: 6px; width: 100%; cursor: pointer; color: inherit; }
.tname { font-weight: 600; }
.led { width: 8px; height: 8px; border-radius: 50%; background: var(--w-faint); flex: none; }
.tileOn .led { background: var(--w-up); box-shadow: 0 0 5px var(--w-up); }
.tilePaused .led { background: var(--w-warn); }
.addKey { font-family: var(--w-num); font-size: var(--w-fs-xs); line-height: calc(14px * var(--w-text-scale, 1)); color: var(--w-dim); padding: 0 5px; border: 1px dashed var(--w-line-strong); border-radius: var(--w-r-sm); }
.addKey:hover { color: var(--w-gold-hi, var(--w-fg)); }
.areaChip { cursor: pointer; }
.pen { font-size: 0.8em; opacity: 0.7; }
.carriedHead { display: flex; align-items: center; gap: 6px; padding: 6px var(--w-pad) 2px; font-size: var(--w-fs-sm); color: var(--w-dim); }
.watchRow { display: flex; align-items: center; flex-wrap: wrap; gap: 4px 8px; padding: 8px var(--w-pad) 2px; }
.mode { display: inline-flex; border: 1px solid var(--w-frame); border-radius: var(--w-r-sm); overflow: hidden; }
.modeBtn { padding: 2px 10px; font-size: var(--w-fs-sm); color: var(--w-dim); background: var(--w-well); display: inline-flex; align-items: center; }
.modeBtn + .modeBtn { border-left: 1px solid var(--w-frame); }
.modeBtn:hover { color: var(--w-gold-hi); }
.modeBtn.picked { background: var(--w-head-ground); color: var(--w-gold-hi); box-shadow: inset 0 -2px 0 var(--w-frame-hi); }
.modeBtn.live { color: var(--w-up); box-shadow: inset 0 -2px 0 var(--w-up); }
.hint { flex-basis: 100%; min-width: 0; font-size: var(--w-fs-xs); line-height: 1.35; color: var(--w-dim); }
.dot { display: inline-block; width: 7px; height: 7px; border-radius: 50%; background: var(--w-up); margin-right: 5px; vertical-align: 1px; box-shadow: 0 0 5px var(--w-up); }
.steps { list-style: none; margin: 6px 0 0; padding: 0 var(--w-pad); display: grid; gap: 6px; font-size: var(--w-fs-sm); line-height: 1.35; --n: calc(18px * var(--w-text-scale, 1)); }
/* The circle sits on the middle of its step's first line. */
.steps li { display: grid; grid-template-columns: var(--n) minmax(0, 1fr); overflow-wrap: anywhere; gap: 6px; align-items: start; }
.steps b { color: var(--w-gold-hi); font-weight: 400; }
.n { box-sizing: border-box; width: var(--n); height: var(--n); margin-top: calc((1.35 * var(--w-fs-sm) - var(--n)) / 2); border-radius: 50%; border: 1px solid var(--w-frame-hi); color: var(--w-gold); font: 600 var(--w-fs-xs)/1 var(--w-num); display: grid; place-items: center; }
.legend { display: grid; grid-template-columns: calc(38px * var(--w-text-scale, 1)) minmax(0, 1fr); gap: 4px 6px; align-items: center; margin-top: 5px; padding: 5px 7px; background: var(--w-well); border: 1px solid var(--w-line-soft); font-size: var(--w-fs-xs); color: var(--w-dim); line-height: 1.25; }
.sw { position: relative; justify-self: center; width: 18px; height: 18px; border-radius: 2px; background: var(--w-panel-2); display: grid; place-items: center; }
.sw.gold { outline: 2px solid #ffe2a0; box-shadow: 0 0 6px 1px rgba(255, 226, 160, 0.55); }
.sw.under::after { content: ''; position: absolute; left: 15%; right: 15%; bottom: 2px; height: 2px; background: #6fd36f; border-radius: 1px; }
.sw.slash { background: rgba(5, 4, 4, 0.62) linear-gradient(to top right, transparent 46%, #ff8a7a 47% 53%, transparent 54%); outline: 1px solid #8a3a30; }
.lstar { position: absolute; top: -5px; right: -5px; width: 14px; height: 14px; box-sizing: border-box; border-radius: 50%; background: radial-gradient(circle at 35% 30%, #a8743a, #5c3a17); border: 1px solid #c99a5b; color: #ffd76a; font-size: var(--w-fs-xs); display: grid; place-items: center; }
.lq { font-weight: 700; font-size: var(--w-fs-xs); color: var(--w-dim); }
.lprice { justify-self: center; white-space: nowrap; overflow-wrap: normal; font-family: var(--w-num); font-size: var(--w-fs-xs); font-weight: 600; color: var(--w-up); border: 1.5px solid var(--w-up); border-radius: 2px; padding: 0 2px; }
.note { margin: 6px var(--w-pad) 0; font-size: var(--w-fs-xs); line-height: 1.35; color: var(--w-dim); }
.cardMsg { padding: 8px var(--w-pad) 0; font-size: var(--w-fs-xs); line-height: 1.35; }
.empty { padding: 2px var(--w-pad) 8px; font-size: var(--w-fs-xs); color: var(--w-faint); }
.note b { color: var(--w-gold-hi); font-weight: 400; }
.clearRow { display: flex; align-items: center; gap: 6px; padding: 0 var(--w-pad) 8px; }

.layer { position: fixed; inset: 0; pointer-events: none; z-index: 1000; }
.mark { position: absolute; box-sizing: border-box; border-radius: 2px; }
/* Carried already: dimmed, with a slash corner to corner (as picked). */
.mark.carried {
  background: rgba(5, 4, 4, 0.62) linear-gradient(to top right, transparent 47%, #ff8a7a 48% 52%, transparent 53%);
  outline: 1px solid #8a3a30;
}
/* Worth carrying: a gold glow. */
.mark.valuable { outline: 2px solid #ffe2a0; box-shadow: 0 0 0 3px rgba(10, 8, 6, 0.85), 0 0 10px 2px rgba(255, 226, 160, 0.55); }
/* New, normal weight: a thin green line under it. */
.mark.new::after {
  content: ''; position: absolute; left: 18%; right: 18%; bottom: -5px; height: 2px;
  background: #6fd36f; border-radius: 1px; box-shadow: 0 0 2px #000;
}
.star {
  position: absolute; top: -9px; right: -9px; width: 20px; height: 20px; border-radius: 50%;
  display: flex; align-items: center; justify-content: center;
  background: radial-gradient(circle at 35% 30%, #a8743a, #5c3a17);
  border: 1px solid #c99a5b; color: #ffd76a; font-size: var(--w-fs-xs); box-shadow: 0 0 4px #000;
}
.priceChip {
  position: absolute; transform: translate(8px, -50%);
  display: inline-flex; align-items: center; gap: 4px;
  padding: 2px 8px; border-radius: var(--w-r-sm);
  background: rgba(12, 10, 8, 0.92); border: 1px solid var(--w-line-strong);
  font-family: var(--w-body); font-size: var(--w-fs-lg); font-weight: 600; color: var(--w-fg);
  pointer-events: auto; white-space: nowrap;
}
.priceChip.best {
  border: 2px solid var(--w-up); color: var(--w-up);
  box-shadow: 0 0 8px 1px rgba(108, 199, 122, 0.55);
}
.upTo { font-size: var(--w-fs-xs); font-weight: 400; color: var(--w-dim); }
.bestRow {
  position: absolute; box-sizing: border-box; pointer-events: none;
  border: 2px solid var(--w-up); border-radius: var(--w-r-sm);
  box-shadow: 0 0 8px 1px rgba(108, 199, 122, 0.45);
}
.rumour {
  position: absolute; transform: translateY(-50%);
  display: flex; align-items: center; gap: 6px; max-width: 26rem;
  padding: 2px 3px 2px 7px; border-radius: var(--w-r-md);
  background: rgba(12, 10, 8, 0.9); border: 1px solid var(--w-line-strong); box-shadow: var(--w-shadow);
  font-family: var(--w-body); font-size: var(--w-fs-lg); color: var(--w-fg); white-space: nowrap;
}
/* The charted island's tip: one thing on screen, so big. */
.rumour.big { font-size: var(--w-fs-xl); gap: 10px; padding: 6px 6px 6px 12px; max-width: 40rem; }
.rumour.big .tier { min-width: 40px; padding: 2px 8px; }
/* The game's look, as picked: gold Fontin text, the tier in small caps in its colour. */
.rumour { font-family: Fontin, Georgia, serif; color: #d9c08a; }
.tier {
  flex: none; min-width: 26px; text-align: center; border-radius: 2px; padding: 1px 5px;
  font-family: FontinSmallCaps, Georgia, serif; background: #0a0806; border: 1px solid #6b5636;
}
.tbest { border-color: #a8884f; box-shadow: 0 0 6px rgba(255, 226, 160, 0.45); }
.rmap { flex: none; color: #e8d3a0; }
.unknown {
  position: absolute; top: -8px; right: -8px; width: 16px; height: 16px; border-radius: 50%;
  display: flex; align-items: center; justify-content: center;
  background: rgba(12, 10, 8, 0.9); border: 1px solid var(--w-line-strong); color: var(--w-dim);
  font-family: var(--w-body); font-size: var(--w-fs-xs); font-weight: 700;
}
.nameRow { display: flex; align-items: center; gap: 6px; padding: 2px var(--w-pad); font-size: var(--w-fs-sm); }
.rstar { color: #ffd76a; flex: none; }
</style>
