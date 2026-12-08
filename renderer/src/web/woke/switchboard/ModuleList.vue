<template>
  <div>
    <template v-for="group in groups" :key="group.id">
      <div class="w-group-label" @click="onGroupLabel(group.id, $event)">{{ group.label }}</div>
      <div v-for="m in group.modules" :key="m.id" :class="$style.row">
        <button type="button" role="switch" :aria-checked="isOn(m)" :aria-label="m.name"
          :class="[$style.switch, { [$style.on]: isOn(m) }]" @click="toggle(m)" />
        <div class="min-w-0">
          <div :class="$style.name">{{ m.name }}</div>
          <div :class="$style.desc" class="w-trunc">{{ showStatus ? statusLine(m) : m.description }}</div>
        </div>
        <div :class="$style.tags">
          <span v-if="showStatus" :class="$style.live">
            <i :class="$style[status(m)]" />{{ m.group === 'apt' ? (isOn(m) ? 'On' : 'Off') : STATUS_LABEL[status(m)] }}
          </span>
          <template v-else>
            <span v-for="n in visibleNeeds(m)" :key="n" :class="[$style.need, $style[`need-${n}`]]">{{ NEED_LABEL[n] }}</span>
          </template>
        </div>
      </div>
      <template v-if="showStatus && isElectron && group.id === 'economy'">
        <stash-reader-row />
        <poe2-stash-sync-row v-if="personalOn && activeGame === 'poe2'" />
        <experimental-rows v-if="experimentalUnlocked" />
      </template>
    </template>
  </div>
</template>

<script setup lang="ts">
import { computed, defineAsyncComponent } from 'vue'
import {
  MODULES, MODULE_GROUPS, isModuleOn, isModuleRunning, setModuleOn, widgetCount
} from '../modules'
import type { ModuleDef, ModuleGroup, ModuleNeed, WokeModulesConfig } from '../modules'
import { Host } from '@/web/background/IPC'
import { experimentalUnlocked, personalOn } from '../personal'
import { activeGame } from '../game'

// Settings only: kept out of the overlay's startup code.
const StashReaderRow = defineAsyncComponent(() => import('./StashReaderRow.vue'))
// PoE 2 only, once the stash reader is on (its ops live with the reader).
const Poe2StashSyncRow = defineAsyncComponent(() => import('./Poe2StashSyncRow.vue'))
// Only once unlocked: no cost for everyone else.
const ExperimentalRows = defineAsyncComponent(() => import('./ExperimentalRows.vue'))
const isElectron = Host.isElectron

const props = defineProps<{
  config: { woke: WokeModulesConfig, widgets: Array<{ wmType: string }> }
  // Settings shows live status; setup shows what each module costs to run.
  showStatus?: boolean
  // Setup hides APT feature rows to keep the first screen short.
  includeApt?: boolean
}>()

const NEED_LABEL: Partial<Record<ModuleNeed, string>> = {
  poll: 'poe.ninja',
  prices: 'prices',
  log: 'Client.txt',
  ocr: 'OCR',
  hotkeys: 'hotkeys',
  account: 'account name'
}
const STATUS_LABEL = { running: 'Running', idle: 'Not placed', off: 'Off' } as const

const groups = computed(() => MODULE_GROUPS
  .filter(g => props.includeApt || g.id !== 'apt')
  // The stash reader's module has its own row (StashReaderRow).
  .map(g => ({ ...g, modules: MODULES.filter(m => m.group === g.id && !m.optIn) })))

// Clicking Economy 5 times in Settings shows the experimental rows, the AI
// link (experimental.ts, loaded on the first click).
function onGroupLabel (id: ModuleGroup, e: MouseEvent) {
  if (!props.showStatus || id !== 'economy' || !Host.isElectron) return
  if (experimentalUnlocked.value) return
  const at = Date.now()
  const anchor = (e.currentTarget as Element | null)?.closest('[data-w-settings]') ?? null
  import('./experimental').then(m => m.tapEconomy(at, anchor)).catch(() => {})
}

function isOn (m: ModuleDef) { return isModuleOn(props.config, m.id) }
function toggle (m: ModuleDef) { setModuleOn(props.config, m.id, !isOn(m)) }

function visibleNeeds (m: ModuleDef) {
  return m.needs.filter(n => NEED_LABEL[n])
}

function status (m: ModuleDef): keyof typeof STATUS_LABEL {
  if (!isOn(m)) return 'off'
  return isModuleRunning(props.config, m) ? 'running' : 'idle'
}

function statusLine (m: ModuleDef) {
  if (m.group === 'apt' || !m.widgetTypes.length) return m.description
  if (m.runsWithoutWidget && !widgetCount(props.config, m)) return m.description
  const n = widgetCount(props.config, m)
  const placed = n === 0 ? 'no widget placed' : n === 1 ? '1 widget' : `${n} widgets`
  return `${m.description} · ${placed}`
}
</script>

<style module>
.row {
  display: grid;
  grid-template-columns: 34px minmax(0, 1fr) auto;
  gap: 10px;
  align-items: center;
  padding: 6px var(--w-pad);
  border-bottom: 1px solid var(--w-line-soft);
}
.name { font-weight: 500; color: var(--w-fg); }
.desc { font-size: var(--w-fs-sm); color: var(--w-dim); }
.tags { display: flex; gap: 4px; flex-wrap: wrap; justify-content: flex-end; }
.switch {
  width: 30px;
  height: 16px;
  border-radius: var(--w-r-pill);
  background: var(--w-panel-3);
  border: 1px solid var(--w-line-strong);
  position: relative;
  cursor: pointer;
}
.switch::after {
  content: "";
  position: absolute;
  top: 2px;
  left: 2px;
  width: 10px;
  height: 10px;
  border-radius: 50%;
  background: var(--w-faint);
  transition: left .12s;
}
.switch.on { background: var(--w-accent); border-color: var(--w-accent); }
.switch.on::after { left: 16px; background: var(--w-accent-fg); }
.switch:focus-visible { outline: 2px solid var(--w-accent); outline-offset: 2px; }
/* The game look: the switch is the game's checkbox coin, ticked when on; tags are square. */
:global([data-woke-art]) .switch {
  width: 28px; height: 28px; border: 0; border-radius: 0;
  background: var(--art-checkbox-off) center / contain no-repeat;
}
:global([data-woke-art]) .switch.on { background-image: var(--art-checkbox-on); }
:global([data-woke-art]) .switch:hover { filter: brightness(1.15); }
:global([data-woke-art]) .switch::after { display: none; }
:global([data-woke-art]) .row { border-bottom-color: rgba(61, 49, 33, 0.6); }
:global([data-woke-art]) .name { font-family: Fontin, Georgia, serif; color: #e7d3a8; }
:global([data-woke-art]) .need { border-radius: 0; background: rgba(0, 0, 0, 0.5); }
.need {
  font-size: var(--w-fs-xs);
  line-height: calc(15px * var(--w-text-scale, 1));
  padding: 0 6px;
  border-radius: var(--w-r-pill);
  border: 1px solid var(--w-line-strong);
  color: var(--w-dim);
  white-space: nowrap;
}
.need-poll { color: var(--w-info); border-color: color-mix(in srgb, var(--w-info) 35%, transparent); }
.need-log { color: var(--w-corrupt); border-color: color-mix(in srgb, var(--w-corrupt) 35%, transparent); }
.need-ocr { color: var(--w-warn); border-color: color-mix(in srgb, var(--w-warn) 40%, transparent); }
.live { display: inline-flex; align-items: center; gap: 5px; font-size: var(--w-fs-xs); color: var(--w-dim); white-space: nowrap; }
.live i { width: 7px; height: 7px; border-radius: 50%; display: inline-block; }
.running { background: var(--w-up); }
.idle { background: var(--w-warn); }
.off { background: var(--w-faint); }
</style>
