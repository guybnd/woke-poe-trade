<template>
  <section :class="[$style.box, { [$style.full]: full }]" data-testid="map-scan-box">
    <div class="flex items-center gap-2">
      <span class="w-group-label flex items-center gap-2" style="padding: 0;">
        Map scan
        <WInfo :text="HOW_IT_WORKS" />
      </span>
    </div>
    <!-- The two modes as tiles with their keys (Guy's pick A, map mods polish
         2026-12-19). The running one lights gold with a Scanning mark. -->
    <div :class="$style.tiles">
      <button type="button" :class="[$style.tile, { [$style.tileOn]: running && !paused }]" data-testid="map-scan-tile-scan"
        :aria-pressed="running && !paused" :title="config.scanHotkey ? `Scan mode on or off (${config.scanHotkey})` : 'Scan mode on or off'" @click="toggle">
        <i class="fas fa-crosshairs" :class="$style.art" />
        <span :class="$style.tname" data-tile-name>{{ running && !paused ? 'Stop' : 'Scan' }}</span>
        <WKbd v-if="config.scanHotkey" :keys="config.scanHotkey" />
        <span :class="$style.what">Hover any map</span>
        <span v-if="running && paused" :class="[$style.mark, $style.markPaused]" title="Paused while the essence scan runs">Paused</span>
        <span v-else-if="running" :class="$style.mark">Scanning</span>
      </button>
      <button type="button" :class="[$style.tile, { [$style.tileOn]: rolling }]" data-testid="map-scan-tile-roll"
        :aria-pressed="rolling" :title="config.scanRollHotkey ? `Rolling mode: lock onto the hovered map (${config.scanRollHotkey})` : 'Rolling mode: lock onto the hovered map'" @click="roll">
        <i class="fas fa-dice" :class="$style.art" />
        <span :class="$style.tname" data-tile-name>{{ rolling ? 'Stop rolling' : 'Roll' }}</span>
        <WKbd v-if="config.scanRollHotkey" :keys="config.scanRollHotkey" />
        <span :class="$style.what">Lock onto one map</span>
        <span v-if="rolling" :class="$style.mark">Rolling</span>
      </button>
    </div>
    <div v-if="message" class="w-warn text-xs">{{ message }}</div>
    <div v-else-if="setupProblem" class="w-warn text-xs" :title="setupProblem"><i class="fas fa-exclamation-triangle" /> {{ setupProblem }}</div>
    <div v-else-if="paused" class="w-dim text-xs">Paused while the essence scan runs. It resumes when that stops.</div>
    <div v-if="rolling" :class="$style.roll">
      <div class="flex items-center gap-2 text-xs">
        <i class="fas fa-dice" />
        <span class="font-semibold">Rolling</span>
        <span class="w-dim">{{ locked ? 'locked on tooltip' : 'hover the map…' }}</span>
        <span class="flex-1" />
        <span class="w-num">{{ rolls.length }}</span><span class="w-dim">rerolls</span>
      </div>
      <div v-if="rolls.length" class="flex flex-wrap gap-1">
        <span v-for="r in rolls.slice(-14)" :key="r.n" :class="[$style.rollTag, $style[r.verdict]]"
          :title="`Reroll ${r.n}: ${VERDICT_LABEL[r.verdict]}, juice ${r.juice}`">{{ r.n }}</span>
      </div>
    </div>
    <!-- The tally shows dim at 0 before the first map, so nothing moves when
         scans arrive. -->
    <MapScanTally :class="{ [$style.ghost]: !entries.length }" />
    <template v-if="entries.length">
      <div :class="$style.list">
        <MapScanEntry v-for="e in shown" :key="e.id" :entry="e" show-rerolls :detail="full" />
      </div>
      <div class="flex items-center gap-2 w-dim text-xs">
        <span class="flex-1">{{ entries.length }} scanned</span>
        <button ref="clearBtn" type="button" class="w-icon-btn" title="Clear the scan list. You can undo." @click="clear"><i class="fas fa-eraser" /></button>
      </div>
    </template>
  </section>
</template>

<script setup lang="ts">
import { computed, shallowRef } from 'vue'
import { WInfo, WKbd, toast } from '../ui'
import MapScanTally from './MapScanTally.vue'
import MapScanEntry from './MapScanEntry.vue'
import type { MapModsWidget } from './widget'
import {
  VERDICT_LABEL, clearScan, entries, locked, message, paused, recent, rolling, rolls, running,
  setupProblem, probeOcr, toggleRoll, toggleScan
} from './scan-session'

const props = defineProps<{ config: MapModsWidget, full?: boolean }>()

// The Scan tab lists every map read, newest first; the short form the latest 8.
const shown = computed(() => props.full ? entries.value.slice().reverse() : recent.value)

probeOcr()

const HOW_IT_WORKS = 'Start a scan, then hover your maps: each gets a verdict from this build\'s ratings.\n' +
  '- It reads the tooltip of the map under your mouse, so no key press is needed per map.\n' +
  '- It re-reads when the tooltip changes, so rerolling a map updates the verdict.\n' +
  '- **Roll**, for long reroll sessions: hover the map first, and it reads only that box (faster) until you stop.\n' +
  '- It reads once the cursor rests on a map, and stops after 3 minutes with nothing to read.\n' +
  '- **?** instead of Safe: some lines weren\'t clear. Use the map check hotkey for an exact read.\n' +
  '- Verdicts use this window\'s active build.\n\n' +
  'Needs Windows and the OCR files. Keys are in Settings › Map mods.'

const clearBtn = shallowRef<HTMLElement | null>(null)
function toggle () { toggleScan().catch(() => {}) }
function roll () { toggleRoll().catch(() => {}) }
function clear () {
  const undo = clearScan()
  toast('Scan list cleared', { anchor: clearBtn.value ?? undefined, undo })
}
</script>

<style module>
.box { display: flex; flex-direction: column; gap: 7px; padding: 10px var(--w-pad); border-bottom: 1px solid var(--w-line); }
.full { border-bottom: none; padding: 12px var(--w-pad); gap: 10px; }
.box :global(.w-group-label) { color: var(--w-dim); }
.tiles { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 8px; }
.tile {
  display: flex; flex-direction: column; align-items: center; gap: 4px; padding: 10px 8px;
  border: 1px solid var(--w-line); border-radius: var(--w-r-md); background: var(--w-panel-2);
  color: var(--w-fg); cursor: pointer; text-align: center;
}
.tile:hover { border-color: color-mix(in srgb, var(--w-accent) 50%, var(--w-line)); }
.tile:focus-visible { outline: 1px solid var(--w-accent); outline-offset: 1px; }
.tileOn { border-color: var(--w-accent); background: color-mix(in srgb, var(--w-accent) 12%, transparent); box-shadow: 0 0 8px color-mix(in srgb, var(--w-accent) 30%, transparent); }
.art { font-size: 20px; color: var(--w-accent); }
.tname { font-weight: 600; }
.what { font-size: var(--w-fs-xs); color: var(--w-dim); }
.mark { font-size: var(--w-fs-xs); color: var(--w-up); }
.mark::before { content: '\25CF'; margin-right: 4px; }
.markPaused { color: var(--w-dim); }
.ghost { opacity: .4; }
.list { display: flex; flex-direction: column; margin: 0 calc(-1 * var(--w-pad)); }
.roll {
  display: flex;
  flex-direction: column;
  gap: 5px;
  padding: 6px 8px;
  border-radius: var(--w-r-md);
  background: color-mix(in srgb, var(--w-accent) 8%, transparent);
}
.rollTag {
  min-width: 20px;
  text-align: center;
  font-size: var(--w-fs-xs);
  font-family: var(--w-num);
  border-radius: var(--w-r-sm);
  color: var(--w-accent-fg);
  background: var(--w-faint);
}
.rollTag.run { background: var(--w-up); }
.rollTag.careful { background: var(--w-warn); }
.rollTag.skip { background: var(--w-down); }
</style>
