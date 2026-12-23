<template>
  <!-- As the game draws an item (Guy, 17 Dec): its header bar with a small art
       beside the name and base (his pick B), then each section centred between
       the game's separators. -->
  <div :key="tick" :class="[$style.card, $style[item.rarity], fresh && $style.thump]" :style="sepStyle" data-craft-card>
    <div v-if="fresh" :class="$style.burst" :style="{ '--burst': burst }" />
    <header :class="[$style.head, double && $style.double, headArt && $style.headArt]" :style="headArt" data-craft-head>
      <span :class="$style.art" data-craft-art><WIcon :item="art" size="lg" title="" /></span>
      <span :class="$style.names">
        <span :class="$style.name" data-no-item-tip="the crafted item itself: its mods are listed below">{{ item.name }}</span>
        <span v-if="double" :class="$style.base"><span v-item-tip="{ name: item.base }">{{ item.base }}</span></span>
      </span>
    </header>

    <!-- Its properties, in the game's order: class, quality, damage or defences. -->
    <div :class="$style.block">
      <div :class="$style.label">{{ item.itemClass }}</div>
      <div v-if="item.quality" data-craft-quality><span :class="$style.label">Quality: </span><b class="w-num" :style="{ color: AUG }">+{{ item.quality }}%</b></div>
      <div v-if="stats" data-craft-weapon>
        <div v-for="p in weaponProps" :key="p.label"><span :class="$style.label">{{ p.label }}: </span><template v-if="p.base"><b class="w-num" :class="$style.value">{{ p.base }}</b><span :class="$style.label"> → </span></template><b class="w-num" :style="{ color: p.colour === 'inherit' ? 'var(--w-text)' : p.colour }">{{ p.value }}</b></div>
      </div>
      <div v-if="defenceProps.length" data-craft-defence>
        <div v-for="p in defenceProps" :key="p.label"><span :class="$style.label">{{ p.label }}: </span><template v-if="p.base != null"><b class="w-num" :class="$style.value" data-craft-base>{{ p.base }}</b><span :class="$style.label"> → </span></template><b class="w-num" :style="{ color: AUG }">{{ p.value }}</b><b v-if="p.delta" class="w-num" :class="$style.delta" :style="{ color: p.delta > 0 ? 'var(--w-up)' : 'var(--w-down)' }"> {{ p.delta > 0 ? '+' : '' }}{{ p.delta }}</b></div>
      </div>
      <div v-if="item.sockets" :class="$style.sockets">
        <span :class="$style.label">Sockets:</span>
        <span v-for="(s, i) in socketList" :key="i" :class="[$style.socket, s.fresh && $style.pop]" :style="{ background: s.colour }" :title="s.name" />
      </div>
    </div>
    <div :class="$style.block"><div><span :class="$style.label">Item Level: </span><b class="w-num" :class="$style.value">{{ item.itemLevel }}</b></div></div>

    <div v-if="item.destroyed" :class="$style.destroyed" data-craft-destroyed>{{ item.destroyed === true ? 'Destroyed' : item.destroyed }}</div>
    <div v-if="implicits.length || item.enchant || item.anoints?.length" :class="$style.block">
      <div v-for="a in item.anoints ?? []" :key="a" :class="[$style.enchant, fresh && !prev?.anoints?.includes(a) && $style.new]" data-craft-anoint>Allocates <span :class="$style.anoint" data-no-item-tip="a passive notable, not an item">{{ a }}</span></div>
      <div v-for="(l, i) in implicits" :key="i" :class="$style.implicit"><CraftText :text="l" /></div>
      <div v-if="item.enchant" :class="[$style.enchant, fresh && !prev?.enchant && $style.new]"><CraftText :text="item.enchant" /></div>
      <div v-if="item.enchant2" :class="[$style.enchant, fresh && !prev?.enchant2 && $style.new]" data-craft-enchant2><CraftText :text="item.enchant2" /></div>
    </div>

    <div v-if="runeLines.length" :class="$style.block">
      <div v-for="(l, i) in runeLines" :key="i" :class="[$style.rune, l.fresh && $style.new]"><span :class="$style.tag">Rune</span><CraftText :text="l.text" /></div>
    </div>

    <div :class="$style.block">
      <div
        v-for="(m, i) in modRows" :key="i"
        :class="[$style.mod, $style[m.state], m.anim && $style[m.anim], m.mod && $style.live, m.mod?.unique && $style.uniq, m.mod && glows(m.mod) && $style.glow]"
        :data-craft-mod="m.anim === 'ghost' ? undefined : m.gen"
        :data-craft-marked="m.mod?.mark?.kind"
        :data-craft-glow="m.mod && glows(m.mod) ? '' : undefined"
        @click.stop="!rollDragBusy() && emit('pick', m.mod ?? null)"
        @contextmenu.prevent.stop="m.mod && emit('menu', m.mod, $event)">
        <!-- Side in its colour, tier as a badge (better = brighter); the range shows on hover (Guy, 17 Dec, pick A). -->
        <span :class="$style.tag"><span :style="{ color: m.tagColour }">{{ m.side }}</span><span v-if="m.tier" :class="[$style.tb, $style[tierClass(m.tier)]]" data-craft-tier-badge>{{ m.tier }}</span></span>
        <span :class="$style.lines">
          <span v-for="(l, j) in m.lines" :key="j" :class="['block', m.rolls[j]?.length && m.mod && $style.withRolls]">
            <CraftText :text="m.rolls[j]?.length ? noRange(draftLine(m, j, l)) : l" />
            <!-- Each number's place in its range: drag it or scroll over it to set the roll.
                 Shown while the row is hovered, with the range's ends beside it (Guy, 19 Dec).
                 Kept on a row that just changed: a set roll is a step too, and its bar must stay. -->
            <span v-if="m.rolls[j]?.length && m.mod" :class="[$style.rolls, !rollable && $style.rollsOff, isDraft(m, j) && $style.rollsOn]" data-craft-rolls>
              <span v-for="(v, k) in m.rolls[j]" :key="k" :class="$style.rollSet">
                <span :class="$style.rollEnd" data-craft-roll-lo>{{ v.lo }}</span>
                <input
                  type="range" :class="[$style.roll, shown(m, j, k, v) >= v.hi && $style.max]"
                  :min="v.lo" :max="v.hi" :step="v.step" :value="shown(m, j, k, v)"
                  :style="{ '--fill': `${v.hi === v.lo ? 100 : ((shown(m, j, k, v) - v.lo) / (v.hi - v.lo)) * 100}%` }"
                  :title="`${v.now} of ${v.lo}–${v.hi}: drag or scroll to set it`"
                  :aria-label="`Roll ${v.now} of ${v.lo} to ${v.hi}`"
                  data-craft-roll-bar
                  @click.stop
                  @pointerdown="rollDragStart"
                  @input="draft = { mod: m.mod!, j, k, value: Number(($event.target as HTMLInputElement).value) }"
                  @change="commit(m.mod!, j, k, Number(($event.target as HTMLInputElement).value))"
                  @wheel.prevent="rollWheel(m.mod!, j, k, v, $event)">
                <span :class="$style.rollEnd" data-craft-roll-hi>{{ v.hi }}</span>
              </span>
            </span>
          </span>
        </span>
        <span :class="$style.chips">
          <span v-if="m.state === 'fractured'" :class="$style.fracChip" data-craft-fractured>Fractured</span>
          <span v-if="m.mod?.mark?.kind === 'upgrade'" :class="$style.markChip" data-craft-mark="upgrade">Forgemarked</span>
        </span>
      </div>
      <div v-for="(p, i) in previews" :key="`p${i}`" :class="$style.preview" :style="{ '--tone': p.colour }" data-craft-preview>
        <span :class="$style.tag">{{ p.tag }}</span><span>{{ p.text }}</span><span />
      </div>
      <div v-if="!modRows.length && !previews.length" :class="$style.dim">No modifiers</div>
    </div>

    <div v-if="item.fractured || item.corrupted" :class="$style.block">
      <div v-if="item.fractured" :class="$style.fracturedItem">Fractured Item</div>
      <div v-if="item.corrupted" :class="$style.corrupted" data-craft-corrupted>{{ item.enchant2 ? 'Twice Corrupted' : 'Corrupted' }}</div>
    </div>
    <!-- Slots as pips: filled taken, hollow open, red when a side is full. -->
    <div v-if="!item.corrupted && item.rarity !== 'unique'" :class="[$style.block, $style.pipRow]" :title="openText" data-craft-open>
      <span v-for="p in pips" :key="p.side" :class="[$style.pips, p.full && $style.full]" :data-craft-pips="p.side"><span :class="$style.pipSide">{{ p.label }}</span><b v-for="n in p.limit" :key="n" :class="n > p.used && $style.empty" /></span>
    </div>

    <div v-if="stats" :class="$style.dps">
      <span>Physical <b class="w-num">{{ stats.pdps.toFixed(1) }}</b></span>
      <span>Elemental <b class="w-num">{{ (stats.edps + stats.cdps).toFixed(1) }}</b></span>
      <span>DPS <b class="w-num" :class="$style.total">{{ stats.dps.toFixed(1) }}</b><b v-if="previewDps != null" class="w-num" :style="{ color: previewDps >= stats.dps ? 'var(--w-up)' : 'var(--w-down)' }" data-craft-dps-preview> → {{ previewDps.toFixed(1) }}</b></span>
      <span v-if="fresh && delta" :class="$style.float" :style="{ color: delta > 0 ? 'var(--w-up)' : 'var(--w-down)' }">{{ delta > 0 ? '+' : '' }}{{ delta.toFixed(1) }} DPS</span>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, shallowRef } from 'vue'
import { vItemTip, WIcon } from '../ui'
import { gameIcon } from '../ui/game-icons'
import type { WeaponStats } from '@/web/woke/ui/tooltip/weapon-stats'
import CraftText from './CraftText.vue'
import { copiedSockets, markLabel, transformLine, type SimItem } from './sim'
import type { ItemMod } from './item'
import { cleanLine } from './weapon'
import { slotsOf } from './engine'
import { rollsOf, noRange, stepRoll, setRoll, rollDragStart, rollDragBusy, type LineRoll } from './rolls'
import { headerArt, separatorArt } from '../ui/tooltip/tip-art'
// The line as the card shows it: markers off, the roll's tier range kept (CraftText dims it).
const withRange = (l: string) => l.replace(/ \((?:desecrated|fractured|crafted|rune|implicit|enchant|augmented)\)$/, '')
import { DEFENCE_LABEL, type Defences, type DefenceKey } from './defence'

export interface CardPreview { tag: string, text: string, colour: string }

const props = defineProps<{
  item: SimItem
  // The item before the last press, when it was just pressed (for the animation).
  prev: SimItem | null
  fresh: boolean
  tick: number
  stats: WeaponStats | null
  prevStats: WeaponStats | null
  implicits: string[]
  // Each socketed rune's lines, and the copy's own rune lines.
  runeText: (name: string) => string[]
  transform?: Record<string, string>
  previews: CardPreview[]
  previewDps: number | null
  free: { prefix: number, suffix: number }
  burst: string
  defence?: Defences | null
  prevDefence?: Defences | null
  // The base item's own numbers (no mods, no quality), shown before the total.
  baseStats?: WeaponStats | null
  baseDefence?: Defences | null
  // Lines to light up: what a hovered outcome would touch ('all', or these mods).
  glow?: 'all' | ItemMod[] | null
  // The roll bars take the mouse only with nothing held: with a currency in
  // hand, a click anywhere on a mod uses it.
  rollable?: boolean
}>()
const emit = defineEmits<{ pick: [ItemMod | null], menu: [ItemMod, MouseEvent], roll: [ItemMod, number, number, number] }>()

const glows = (m: ItemMod) => props.glow === 'all' ? !m.unique : !!props.glow?.includes(m)
// A tier badge's tone: T1 gold, then fading the lower it goes.
const tierClass = (t: number) => t <= 1 ? 't1' : t <= 3 ? 't3' : t <= 5 ? 't5' : 't8'
// While a bar is dragged, the line and the bar follow it here and nothing is
// committed: one step goes in when the mouse lets go (Guy, 17 Dec: a commit on
// every move redrew the card and ended the drag after one notch).
const draft = shallowRef<{ mod: ItemMod, j: number, k: number, value: number } | null>(null)
const isDraft = (m: { mod: ItemMod | null }, j: number, k?: number) => !!draft.value && draft.value.mod === m.mod && draft.value.j === j && (k == null || draft.value.k === k)
const shown = (m: { mod: ItemMod | null }, j: number, k: number, v: LineRoll) => isDraft(m, j, k) ? draft.value!.value : v.now
const draftLine = (m: { mod: ItemMod | null }, j: number, l: string) => isDraft(m, j) ? setRoll(l, draft.value!.k, draft.value!.value) : l
function commit (m: ItemMod, j: number, k: number, value: number) {
  draft.value = null
  emit('roll', m, j, k, value)
}
function rollWheel (m: ItemMod, j: number, k: number, v: LineRoll, e: WheelEvent) {
  if (!e.deltaY) return
  const n = stepRoll(v, e.deltaY < 0)
  if (n !== v.now) emit('roll', m, j, k, n)
}
const pips = computed(() => {
  const s = slotsOf(props.item)
  return (['prefix', 'suffix'] as const).map(side => ({ side, label: side === 'prefix' ? 'P' : 'S', used: s.used[side], limit: s.limits[side], full: s.used[side] >= s.limits[side] }))
})

const defenceProps = computed(() => {
  const d = props.defence
  if (!d) return []
  return (['ar', 'ev', 'es'] as DefenceKey[]).filter(k => d[k]).map(k => ({
    label: DEFENCE_LABEL[k],
    value: d[k],
    base: props.baseDefence && props.baseDefence[k] !== d[k] ? props.baseDefence[k] : null,
    delta: props.fresh && props.prevDefence ? d[k] - props.prevDefence[k] : 0
  }))
})

const ELE: Record<string, string> = { physical: '#d8cfbc', fire: '#ff7a52', cold: '#6cc0ff', lightning: '#ffd84a', chaos: '#d77bff' }
const AUG = 'var(--w-mod-crafted)'

const weaponProps = computed(() => {
  const s = props.stats
  if (!s) return []
  const b = props.baseStats
  const out: Array<{ label: string, value: string, colour: string, base?: string }> = []
  // The base's own value first when the mods changed it.
  const was = (now: string, then: string | undefined) => then && then !== now ? then : undefined
  for (const [type, hit] of Object.entries(s.damage)) {
    if (!hit) continue
    const aug = type === 'physical' ? s.aug.physical : true
    const value = `${hit[0]}-${hit[1]}`
    const own = type === 'physical' && b?.damage.physical ? `${b.damage.physical[0]}-${b.damage.physical[1]}` : undefined
    out.push({ label: `${type[0].toUpperCase()}${type.slice(1)} Damage`, value, colour: type === 'physical' ? (aug ? AUG : 'inherit') : ELE[type], base: was(value, own) })
  }
  const crit = `${s.crit.toFixed(2)}%`
  out.push({ label: props.item.game === 'poe2' ? 'Critical Hit Chance' : 'Critical Strike Chance', value: crit, colour: s.aug.crit ? AUG : 'inherit', base: was(crit, b ? `${b.crit.toFixed(2)}%` : undefined) })
  const aps = s.aps.toFixed(2)
  out.push({ label: 'Attacks per Second', value: aps, colour: s.aug.aps ? AUG : 'inherit', base: was(aps, b?.aps.toFixed(2)) })
  return out
})
const socketList = computed(() => Array.from({ length: props.item.sockets }, (_, i) => {
  // The copy's own first, then those socketed here.
  const copied = copiedSockets(props.item)
  const at = i - copied
  const name = props.item.runes[at]
  const full = !!name || i < copied
  return { name: name ?? (full ? 'A rune (the copy doesn\'t say which)' : 'Empty socket'), colour: full ? 'linear-gradient(135deg, #bfe6ff, #1f5a8a)' : 'var(--w-well, #14120d)', fresh: props.fresh && !!name && at >= (props.prev?.runes.length ?? 0) }
}))

const runeLines = computed(() => {
  const out = props.item.runeLines.map(text => ({ text, fresh: false }))
  props.item.runes.forEach((r, i) => props.runeText(r).forEach(text => out.push({ text, fresh: props.fresh && i >= (props.prev?.runes.length ?? 0) })))
  return out
})

// The game's header bar for its rarity: two lines (name and base) for a rare or unique.
const double = computed(() => props.item.base !== props.item.name)
const headArt = computed(() => headerArt(props.item.rarity, double.value, { poe2: props.item.game === 'poe2' }))
const sepStyle = computed(() => {
  const sep = separatorArt(props.item.rarity, { poe2: props.item.game === 'poe2' })
  return sep ? { '--sep': sep } : undefined
})

// A unique's own art when the data has it, else its base's.
const art = computed(() => props.item.rarity === 'unique' && gameIcon(props.item.name) ? props.item.name : props.item.base)

// A Forgemark's crimson (the league's metals and Bloodvials).
const MARK = '#e0624f'

const tierTag = (m: ItemMod) => {
  if (m.unique) return ''
  const side = m.gen === 'prefix' ? 'P' : 'S'
  if (m.unrevealed) return `${side} ?`
  if (m.desecrated) return `${side} Des`
  return side
}
const tierOf = (m: ItemMod): number => !m.unique && !m.unrevealed && !m.desecrated && m.tier ? m.tier : 0

// The same mod before and after a step. One with no mod id (read off a pasted
// item) is the one in its place with the same words, so a set roll on it reads
// as a change, not as a new mod beside a struck-through old one.
const shape = (m: ItemMod) => m.lines.map(l => l.replace(/-?\d+(?:\.\d+)?/g, '#')).join('\n')
const same = (p: ItemMod, m: ItemMod, before: ItemMod[]) => p === m ||
  (p.mod ? p.mod === m.mod && p.gen === m.gen
    : !m.mod && p.gen === m.gen && before.indexOf(p) === props.item.mods.indexOf(m) && shape(p) === shape(m))

const modRows = computed(() => {
  const prev = props.fresh ? props.prev : null
  const rows = props.item.mods.map(m => {
    const was = prev?.mods.find(p => same(p, m, prev.mods))
    const anim = prev ? (!was ? 'new' : was.lines.join() !== m.lines.join() ? 'rr' : '') : ''
    return {
      mod: m as ItemMod | null,
      gen: m.gen,
      side: tierTag(m),
      tier: tierOf(m),
      tagColour: m.mark ? MARK : m.unrevealed || m.desecrated ? 'var(--w-mod-desecrated)' : m.fractured ? 'var(--w-mod-fractured)' : m.unique ? 'var(--w-r-unique, #af6025)' : m.gen === 'prefix' ? '#c9a45a' : '#7fb0c9',
      state: m.mark && m.mark.kind !== 'upgrade' ? 'marked' : m.unrevealed ? 'veiled' : m.fractured ? 'fractured' : m.desecrated ? 'desecrated' : m.crafted ? 'crafted' : 'magic',
      anim,
      lines: m.mark && m.mark.kind !== 'upgrade' ? [markLabel(m)] : m.unrevealed ? [`Unrevealed Desecrated ${m.gen === 'prefix' ? 'Prefix' : 'Suffix'}${m.veil?.lord ? ` (${m.veil.lord})` : ''}`] : m.lines.map(l => transformLine(withRange(l), props.transform)),
      rolls: m.mark && m.mark.kind !== 'upgrade' ? [] : m.unrevealed ? [] : m.lines.map(l => rollsOf(withRange(l)))
    }
  })
  // What the press took off: shown once, fading out.
  if (prev) {
    for (const p of prev.mods) {
      if (props.item.mods.some(m => same(p, m, prev.mods))) continue
      // A reveal swaps the unrevealed line for its mod: nothing was taken off.
      if (p.unrevealed && props.item.mods.length === prev.mods.length) continue
      // So does the Reforging Bench for a mark.
      if (p.mark) continue
      rows.push({ mod: null, gen: p.gen, side: tierTag(p), tier: tierOf(p), tagColour: 'var(--w-text-faint, #6f6858)', state: 'magic', anim: 'ghost', lines: p.unrevealed ? ['Unrevealed'] : p.lines.map(cleanLine), rolls: [] })
    }
  }
  return rows.sort((a, b) => (a.gen === b.gen ? 0 : a.gen === 'prefix' ? -1 : 1))
})

const delta = computed(() => props.stats && props.prevStats ? Math.round((props.stats.dps - props.prevStats.dps) * 10) / 10 : 0)

const openText = computed(() => {
  const f = props.free
  const s = (n: number, w: string) => `${n} ${w}${n === 1 ? '' : 'es'}`
  return `Open: ${s(f.prefix, 'prefix')} · ${s(f.suffix, 'suffix')}`
})
</script>

<style module>
/* As GameTooltip: the game's tooltip background, edge in the rarity's colour. */
.card { --tip: var(--w-r-normal); --tip-rgb: 200, 200, 200; position: relative; border: 1px solid rgba(var(--tip-rgb), 0.55); background: var(--w-tip-bg, rgba(6, 5, 4, 0.96)); text-align: center; font-family: var(--w-head); font-size: var(--w-fs-md); line-height: 1.3; display: flex; flex-direction: column; overflow: hidden; box-shadow: 0 6px 24px rgba(0, 0, 0, 0.6); }
.normal { --tip: var(--w-r-normal); --tip-rgb: 200, 200, 200; }
.magic { --tip: var(--w-r-magic); --tip-rgb: 136, 136, 255; }
.rare { --tip: var(--w-r-rare); --tip-rgb: 255, 255, 119; }
.unique { --tip: var(--w-r-unique); --tip-rgb: 175, 96, 37; }
/* The header bar: the game's art (ends fixed, middle repeated), else a colour band. */
.head { padding: 5px 34px; color: var(--tip); background: linear-gradient(90deg, rgba(var(--tip-rgb), 0.08), rgba(var(--tip-rgb), 0.26) 22%, rgba(var(--tip-rgb), 0.26) 78%, rgba(var(--tip-rgb), 0.08)); border-bottom: 1px solid rgba(var(--tip-rgb), 0.7); }
.headArt { display: flex; flex-direction: row; align-items: center; justify-content: center; min-height: 34px; padding: 2px 34px; background-position: left center, right center, center; background-size: auto 100%; background-repeat: no-repeat, no-repeat, repeat-x; border-bottom: 0; }
.headArt.double { min-height: 54px; padding: 2px 46px; }
/* The art: a small icon left of the name and base, as a PoE 2 skill gem's tooltip has it (Guy's pick B). */
.head { display: flex; flex-direction: row; align-items: center; justify-content: center; gap: var(--w-s2); }
.names { display: flex; flex-direction: column; min-width: 0; }
.name { font-size: var(--w-fs-xl, var(--w-fs-lg)); line-height: 1.2; }
.base { font-size: var(--w-fs-xl, var(--w-fs-lg)); line-height: 1.2; }
.art { display: flex; flex: none; align-items: center; }
.art :global(img) { width: auto !important; height: auto !important; max-height: 2.6rem; max-width: 2rem; object-fit: contain; filter: drop-shadow(0 2px 4px rgba(0, 0, 0, 0.9)); }
.block { display: flex; flex-direction: column; gap: 2px; padding: 5px var(--w-s2); }
/* The game's separator between sections, else a line fading at both ends. */
.block + .block { background: var(--sep, none) center top / auto 8px no-repeat, linear-gradient(90deg, transparent, rgba(var(--tip-rgb), 0.5), transparent) top / 80% 1px no-repeat; padding-top: 9px; }
.label { color: var(--w-faint, #7f7f7f); }
.value { color: var(--w-text); }
.dim { color: var(--w-text-dim); font-size: var(--w-fs-sm); }
.sockets { display: flex; justify-content: center; align-items: center; gap: var(--w-s2); }
.socket { width: 12px; height: 12px; transform: rotate(45deg); border: 1px solid var(--w-frame-hi, #8a6d33); display: inline-block; }
.implicit { color: var(--w-r-magic, #8888ff); }
.enchant { color: var(--w-mod-enchant); }
.anoint { color: var(--w-gold-hi, #ffe2a0); }
.rune { color: var(--w-mod-enchant); display: grid; grid-template-columns: 3.2rem minmax(0, 1fr) 3.2rem; }
/* The tag in a left gutter and the chips in a right one as wide: the line stays centred, as in game. */
.mod { display: grid; grid-template-columns: 3.2rem minmax(0, 1fr) 3.2rem; align-items: baseline; gap: var(--w-s1); border-radius: var(--w-r-sm); }
/* A marked line: its tag and chip level with the words, not with the room its roll bar takes; a chip as wide as it needs, never over the words. */
.mod.fractured, .mod.marked { align-items: center; }
.mod:is(.fractured, .marked):has(.withRolls) > :is(.tag, .chips) { padding-bottom: 7px; }
.mod:has(.fracChip, .markChip) { grid-template-columns: 3.2rem minmax(0, 1fr) minmax(3.2rem, auto); }
.chips { display: flex; justify-content: flex-end; align-self: center; min-width: 0; }
.mod.uniq { display: block; text-align: center; }
.mod.uniq .tag { display: none; }
.tag { font-family: var(--w-small); font-size: var(--w-fs-xs); text-align: left; white-space: nowrap; display: inline-flex; align-items: center; gap: 4px; }
.tb { font-family: var(--w-num-face, inherit); font-size: calc(11px * var(--w-text-scale, 1)); line-height: 1.3; padding: 0 3px; min-width: 22px; text-align: center; border: 1px solid; border-radius: 2px; }
.tb::before { content: 'T'; }
.t1 { color: #ffd76a; border-color: #b8913a; background: rgba(184, 145, 58, 0.18); }
.t3 { color: #e8d4a0; border-color: #7a6a48; }
.t5 { color: #b8ab90; border-color: #5a4e3a; }
.t8 { color: #8a8070; border-color: #3e372c; }
/* The roll bars: thin, gold to where the roll sits, bright at the top of its range. */
/* Under the line's text, in its own padding: the row's middle stays on the text, so a click there opens or uses the mod. */
.withRolls { position: relative; padding-bottom: 7px; }
/* Hidden until the row is hovered (or a bar is focused or dragged); the space stays, so nothing moves. */
/* Two rolls on a line ("Adds 9(8-10) to 15(14-16)") share the line's width: the bars shrink, the ends stay. */
.rolls { position: absolute; left: 0; right: 0; bottom: 1px; height: 5px; display: flex; justify-content: center; gap: var(--w-s3, 12px); pointer-events: none; opacity: 0; transition: opacity 0.12s; }
.live:hover .rolls, .rolls:has(:focus-visible), .rolls.rollsOn { opacity: 1; }
.rollSet { display: flex; align-items: center; gap: 4px; flex: 0 1 auto; min-width: 0; }
.rollSet > .roll { pointer-events: auto; flex: 0 1 6.5rem; min-width: 2rem; }
.rollEnd { flex: none; font-size: calc(11px * var(--w-text-scale, 1)); line-height: 0; color: var(--w-text-faint, #6f6858); font-variant-numeric: tabular-nums; }
.rollsOff { visibility: hidden; }
/* !important over the game look's own sliders (controls.css), which are 16px tall with a bronze handle. */
.roll { -webkit-appearance: none !important; appearance: none !important; display: block; width: 6.5rem; height: 5px !important; margin: 0; padding: 0; border: 0; border-radius: 2px; cursor: ew-resize !important; background: linear-gradient(90deg, var(--w-gold-fade, #7a6340) var(--fill), var(--w-well-line, #3a3023) var(--fill)) !important; }
.roll.max { background: linear-gradient(90deg, var(--w-gold-hi, #ffe2a0) var(--fill), var(--w-well-line, #3a3023) var(--fill)) !important; }
.roll::-webkit-slider-runnable-track { height: 5px !important; background: transparent !important; border: 0 !important; box-shadow: none !important; }
.roll::-webkit-slider-thumb { -webkit-appearance: none !important; width: 6px !important; height: 9px !important; margin-top: -2px !important; border-radius: 1px; background: var(--w-gold, #d9c08a) !important; border: 1px solid #000 !important; box-shadow: none !important; opacity: 0; }
.live:hover .roll::-webkit-slider-thumb, .rollsOn .roll::-webkit-slider-thumb, .roll:focus-visible::-webkit-slider-thumb { opacity: 1; }
.roll:focus-visible { outline: 1px solid var(--w-accent); outline-offset: 2px; }
.glow { box-shadow: 0 0 0 1px rgba(255, 226, 160, 0.55), 0 0 10px rgba(255, 200, 90, 0.35); background: rgba(255, 210, 120, 0.07); }
.pipRow { flex-direction: row; justify-content: center; gap: var(--w-s4); }
.pips { display: inline-flex; align-items: center; gap: 3px; }
.pips b { width: 7px; height: 7px; border-radius: 50%; background: var(--w-gold, #d9c08a); }
.pips b.empty { background: transparent; border: 1px solid var(--w-gold-fade, #7a6340); }
.pips.full b { background: #c06a4a; }
.pipSide { font-family: var(--w-num-face, inherit); font-size: var(--w-fs-xs); color: var(--w-text-dim); margin-right: 2px; }
.lines { min-width: 0; }
.live { cursor: pointer; }
.live:hover { background: var(--w-row-fade, rgba(255, 255, 255, 0.06)); }
.delta { font-size: var(--w-fs-sm); }
.magic { color: var(--w-r-magic, #8888ff); }
.crafted { color: var(--w-mod-crafted); }
.fractured { color: var(--w-mod-fractured); box-shadow: -3px 0 0 var(--w-mod-fractured); background: rgba(162, 145, 98, 0.12); }
.fracChip { margin-left: auto; align-self: center; flex: none; padding: 0 6px; font-size: var(--w-fs-xs); font-weight: 600; border-radius: 999px; color: #d8c48c; border: 1px solid rgba(216, 196, 140, 0.6); background: rgba(162, 145, 98, 0.18); }
.fracturedItem { color: #d8c48c; font-weight: 600; }
.desecrated { color: var(--w-mod-desecrated); }
.veiled { color: var(--w-mod-desecrated); font-style: italic; }
.marked { color: #e0624f; font-style: italic; box-shadow: -3px 0 0 #e0624f; background: rgba(224, 98, 79, 0.1); }
.markChip { margin-left: auto; align-self: center; flex: none; padding: 0 6px; font-size: var(--w-fs-xs); font-weight: 600; border-radius: 999px; color: #f08a78; border: 1px solid rgba(224, 98, 79, 0.6); background: rgba(224, 98, 79, 0.15); }
.preview { display: grid; grid-template-columns: 3.2rem minmax(0, 1fr) 3.2rem; color: var(--tone); border: 1px dashed var(--tone); border-radius: var(--w-r-sm); padding: 0 var(--w-s1); }
.corrupted { color: var(--w-mod-corrupted); font-weight: 600; }
.destroyed { position: absolute; inset: 40% 10% auto; z-index: 3; padding: var(--w-s2); text-align: center; font-family: var(--w-head); font-size: 1.6em; color: #ff5a4a; border: 2px solid #ff5a4a; background: rgba(20, 0, 0, 0.85); transform: rotate(-6deg); pointer-events: none; }
.dps { display: flex; flex-wrap: wrap; justify-content: center; gap: var(--w-s1) var(--w-s3); border-top: 1px solid rgba(var(--tip-rgb), 0.3); padding: var(--w-s1) var(--w-s2); color: var(--w-text-dim); position: relative; font-size: var(--w-fs-sm); }
.dps b { color: var(--w-text); }
.total { font-size: var(--w-fs-md); }
.float { position: absolute; right: 0; top: -4px; font-weight: 700; animation: floatUp 1.4s var(--w-ease, ease-out) forwards; }

.thump { animation: thump 0.32s var(--w-ease, ease-out); }
.burst { position: absolute; inset: 0; pointer-events: none; background: radial-gradient(circle at 50% 40%, var(--burst), transparent 65%); animation: burst 0.7s ease-out forwards; }
.new { animation: newLine 1.1s ease-out; }
.rr { animation: reroll 0.9s ease-out; }
.ghost { animation: ghost 1.2s ease-out forwards; text-decoration: line-through; }
.pop { animation: pop 0.5s ease-out; }

@keyframes thump { 0% { transform: scale(1); } 35% { transform: scale(1.015); } 100% { transform: scale(1); } }
@keyframes burst { from { opacity: 0.9; } to { opacity: 0; } }
@keyframes newLine { 0% { background: rgba(143, 224, 138, 0.35); transform: translateX(-6px); } 100% { background: transparent; transform: none; } }
@keyframes reroll { 0% { background: rgba(255, 216, 74, 0.3); } 100% { background: transparent; } }
@keyframes ghost { 0% { opacity: 0.8; } 70% { opacity: 0.5; max-height: 3em; } 100% { opacity: 0; max-height: 0; } }
@keyframes pop { 0% { transform: rotate(45deg) scale(0.2); } 70% { transform: rotate(45deg) scale(1.4); } 100% { transform: rotate(45deg) scale(1); } }
@keyframes floatUp { 0% { opacity: 0; transform: translateY(6px); } 20% { opacity: 1; } 100% { opacity: 0; transform: translateY(-18px); } }

@media (prefers-reduced-motion: reduce) {
  .thump, .burst, .new, .rr, .ghost, .pop, .float { animation: none; }
  .ghost { display: none; }
}
</style>
