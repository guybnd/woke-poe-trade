<template>
  <div :class="$style.page">
    <w-setting-section title="Updates">
      <w-setting-row label="Version"><span class="w-num">{{ prefs?.version ?? '…' }}</span></w-setting-row>
      <w-setting-row label="Check for updates">
        <span v-if="line" :class="[$style.result, line.tone === 'error' ? 'w-warn' : line.tone === 'ok' ? 'w-dim' : undefined]" role="status">{{ line.text }}</span>
        <a v-if="line?.link" :href="line.link.url" target="_blank" class="w-accent" title="Opens the release page on GitHub in your browser">{{ line.link.label }}</a>
        <w-button size="sm" :disabled="updateCheck.checking" :title="prefs?.canAutoUpdate ? 'Asks for a new version now' : 'Asks GitHub for the newest release now'" @click="runUpdateCheck()">{{ updateCheck.checking ? 'Checking…' : 'Check now' }}</w-button>
      </w-setting-row>
      <w-setting-row label="Update automatically" :disabled="prefs ? !prefs.canAutoUpdate : true"
        :show-hint="prefs != null && !prefs.canAutoUpdate" :hint="prefs && !prefs.canAutoUpdate ? 'This copy updates by hand (portable or development build).' : 'Downloads in the background and installs when Path of Exile is closed, or when you quit.'">
        <w-toggle :model-value="!!prefs?.autoUpdate" :disabled="!prefs?.canAutoUpdate" @update:model-value="set({ autoUpdate: $event })" />
      </w-setting-row>
    </w-setting-section>
    <w-setting-section v-if="experimentalUnlocked" title="Game">
      <w-setting-row label="Game" :show-hint="true"
        :hint="gameRestartNeeded ? (prefs?.canRestart ? 'Takes effect after a restart.' : 'Takes effect when the development build restarts.') : 'Auto follows the game you start. PoE 2 support is early: most tools are hidden there.'">
        <w-segmented :model-value="prefs?.game ?? 'poe1'" :options="GAME_OPTIONS" @update:model-value="set({ game: $event as Prefs['game'] })" />
        <w-button v-if="gameRestartNeeded && prefs?.canRestart" size="sm" @click="hostRequest('app-restart', null)">Restart now</w-button>
      </w-setting-row>
    </w-setting-section>
    <w-setting-section title="Windows">
      <w-setting-row label="Start with Windows" :disabled="!prefs?.canOpenAtLogin">
        <w-toggle :model-value="!!prefs?.openAtLogin" :disabled="!prefs?.canOpenAtLogin" @update:model-value="set({ openAtLogin: $event })" />
      </w-setting-row>
    </w-setting-section>
    <w-setting-section title="Drawing">
      <w-setting-row label="Use the graphics card" :show-hint="restartNeeded"
        :hint="restartNeeded ? (prefs?.canRestart ? 'Takes effect after a restart.' : 'Takes effect when the development build restarts.') : 'Smoother dragging and scrolling of big windows, at some graphics memory. Turn it off from the tray icon if the game screen goes black.'">
        <w-toggle :model-value="!!prefs?.gpuDrawing" @update:model-value="set({ gpuDrawing: $event })" />
        <w-button v-if="restartNeeded && prefs?.canRestart" size="sm" @click="hostRequest('app-restart', null)">Restart now</w-button>
      </w-setting-row>
    </w-setting-section>
    <w-setting-section title="When something breaks">
      <w-setting-row label="Offer to report a crash" hint="After a crash, the next start asks whether to open a ready-made report. Nothing is sent by itself.">
        <w-toggle :model-value="!!prefs?.crashPrompt" @update:model-value="set({ crashPrompt: $event })" />
      </w-setting-row>
      <w-setting-row label="Crash reports folder">
        <w-button size="sm" @click="hostRequest('crash-folder', null)">Open folder</w-button>
      </w-setting-row>
      <w-setting-row label="Report an issue" hint="A bug or an idea. Opens a pre-filled GitHub issue in your browser; nothing is sent by itself.">
        <w-button size="sm" icon="fas fa-bug" @click="openReportDialog()">Report an issue…</w-button>
      </w-setting-row>
      <w-setting-row label="Discord" hint="Ask questions and share ideas with other players. Opens in your browser.">
        <w-button size="sm" icon="fab fa-discord" data-discord-link @click="openDiscord()">Join the Discord</w-button>
      </w-setting-row>
    </w-setting-section>
    <w-setting-section title="Setup">
      <w-setting-row label="Setup window" hint="The first-run guide: finds the game log and picks modules. Opens as its own window.">
        <w-button size="sm" @click="hostRequest('setup-open', null)">Open setup again</w-button>
      </w-setting-row>
    </w-setting-section>
    <div v-if="error" class="w-dim">Couldn't read the app's settings: {{ error }}</div>
  </div>
</template>

<script setup lang="ts">
import { computed, shallowRef } from 'vue'
import { WButton, WSegmented, WSettingRow, WSettingSection, WToggle } from '../ui'
import { experimentalUnlocked } from '../personal'
import { hostRequest } from '../shared/host'
import { checkLine, runUpdateCheck, updateCheck } from './update-check'
import { openDiscord, openReportDialog } from '../app/report'

interface Prefs {
  version: string
  autoUpdate: boolean
  crashPrompt: boolean
  openAtLogin: boolean
  canOpenAtLogin: boolean
  canAutoUpdate: boolean
  gpuDrawing: boolean
  gpuDrawingNow: boolean
  canRestart: boolean
  game: 'auto' | 'poe1' | 'poe2'
  gameNow: 'poe1' | 'poe2'
}
const GAME_OPTIONS = [
  { value: 'auto', label: 'Auto', title: 'The game that is running, else the last one played' },
  { value: 'poe1', label: 'PoE 1' },
  { value: 'poe2', label: 'PoE 2' }
]
const prefs = shallowRef<Prefs | null>(null)
const error = shallowRef<string | null>(null)
const line = computed(() => updateCheck.value.result ? checkLine(updateCheck.value.result) : null)
// Auto keeps this start's game when nothing says otherwise yet.
const gameRestartNeeded = computed(() => prefs.value != null && prefs.value.game !== 'auto' && prefs.value.game !== prefs.value.gameNow)
const restartNeeded = computed(() => prefs.value != null && prefs.value.gpuDrawing !== prefs.value.gpuDrawingNow)
;(hostRequest('setup-prefs', null) as Promise<Prefs>).then(p => { prefs.value = p }).catch(e => { error.value = String(e) })

async function set (patch: Partial<Prefs>) {
  try {
    prefs.value = await (hostRequest('setup-prefs-set', patch) as Promise<Prefs>)
  } catch (e) {
    error.value = String(e)
  }
}
</script>

<style module>
.page { display: flex; flex-direction: column; gap: var(--w-s5); }
.result { font-size: var(--w-fs-sm); text-align: right; }
</style>
