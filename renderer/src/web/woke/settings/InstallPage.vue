<template>
  <div :class="$style.page">
    <w-setting-section title="Updates">
      <!-- The one place for the version and updates; About links here. -->
      <w-setting-row label="Version" data-setting="Check for updates" show-hint :hint="`Made for PoE 1: ${LEAGUES.poe1} · PoE 2: ${LEAGUES.poe2}`">
        <span class="w-num">{{ prefs?.version ?? '…' }}</span>
        <span v-if="status" :class="[$style.status, status.tone === 'error' ? $style.statusBad : status.tone === 'ok' ? $style.statusOk : status.tone === 'busy' ? $style.statusBusy : $style.statusNew]" role="status" data-update-status>
          <i v-if="status.tone === 'ok'" class="fas fa-check" />{{ status.text }}
        </span>
        <a v-if="status?.link" :href="status.link.url" target="_blank" class="w-accent" title="Opens the release page on GitHub in your browser">{{ status.link.label }}</a>
        <w-button v-if="installNow" size="sm" variant="primary" @click="quitAndInstall">Install now</w-button>
        <w-button size="sm" :disabled="updateCheck.checking" :title="prefs?.canAutoUpdate ? 'Asks for a new version now' : 'Asks GitHub for the newest release now'" @click="runUpdateCheck()">{{ updateCheck.checking ? 'Checking…' : 'Check now' }}</w-button>
      </w-setting-row>
      <rollback-rows />
      <w-setting-row label="Update automatically" :disabled="prefs ? !prefs.canAutoUpdate : true"
        :show-hint="prefs != null && !prefs.canAutoUpdate" :hint="prefs && !prefs.canAutoUpdate ? 'This copy updates by hand (portable or development build).' : 'Downloads in the background. Installs when you open the app, when Path of Exile is closed, or when you quit.'">
        <w-toggle :model-value="!!prefs?.autoUpdate" :disabled="!prefs?.canAutoUpdate" @update:model-value="set({ autoUpdate: $event })" />
      </w-setting-row>
      <w-setting-row v-if="prefs?.canAutoUpdate" label="Restart to update while playing" :disabled="!prefs?.autoUpdate" data-setting="Restart to update while playing"
        hint="Installs a ready update after 3 minutes without using the overlay. The game keeps running; timers and pinned panels start again.">
        <w-toggle :model-value="!!prefs?.updateWhilePlaying" :disabled="!prefs?.autoUpdate" @update:model-value="set({ updateWhilePlaying: $event })" />
      </w-setting-row>
    </w-setting-section>
    <w-setting-section v-if="experimentalUnlocked" title="Game">
      <w-setting-row label="Game" :show-hint="true"
        :hint="gameRestartNeeded ? 'Takes effect after a restart.' : 'Auto follows the game you start. PoE 2 support is early: most tools are hidden there.'">
        <w-segmented :model-value="prefs?.game ?? 'auto'" :options="GAME_OPTIONS" @update:model-value="set({ game: $event as Prefs['game'] })" />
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
        :hint="restartNeeded ? (prefs?.canRestart ? 'Takes effect after a restart.' : 'Takes effect when the development build restarts.') : CARD_HINT">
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
import { checkLine, hostLine, runUpdateCheck, updateCheck } from './update-check'
import { Host } from '@/web/background/IPC'
import RollbackRows from '../app/RollbackRows.vue'
import { openDiscord, openReportDialog } from '../app/report'
import { inNativeApp } from '../shared/native'
import LEAGUES from '../shared/leagues.json'

interface Prefs {
  version: string
  autoUpdate: boolean
  updateWhilePlaying: boolean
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
// The native app's own windows always use the card; the switch is its browser's.
const CARD_HINT = inNativeApp()
  ? 'For the tools only: the price check, the loot filter and the toolbar always use it. Off by default, as the game needs the card. Turn it on if your processor is slow.'
  : 'Off by default: with the game running it can slow the overlay to about 30 fps. Turn it on if your processor is slow.'
const GAME_OPTIONS = [
  { value: 'auto', label: 'Auto', title: 'The game that is running, else the last one played' },
  { value: 'poe1', label: 'PoE 1' },
  { value: 'poe2', label: 'PoE 2' }
]
const prefs = shallowRef<Prefs | null>(null)
const error = shallowRef<string | null>(null)
// This page's last check, else what the updater itself last found.
const fromHost = computed(() => hostLine(Host.updateInfo.value))
// An update the updater found or downloaded since is newer news than an older check's answer.
const hostAhead = computed(() => Host.updateInfo.value.state === 'update-downloaded' || Host.updateInfo.value.state === 'update-available')
const status = computed(() => updateCheck.value.checking
  ? { text: 'Checking…', link: null, tone: 'busy' as const }
  : hostAhead.value || !updateCheck.value.result ? fromHost.value : checkLine(updateCheck.value.result))
const installNow = computed(() => !updateCheck.value.checking && fromHost.value?.installNow === true)
function quitAndInstall () {
  Host.sendEvent({ name: 'CLIENT->MAIN::user-action', payload: { action: 'update-and-restart' } })
}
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
.status {
  display: inline-flex; align-items: center; gap: 4px; font-size: var(--w-fs-xs); white-space: nowrap;
  border: 1px solid currentColor; padding: 0 8px; line-height: calc(18px * var(--w-text-scale, 1));
}
.statusOk { color: var(--w-up); }
.statusNew { color: var(--w-accent); }
.statusBad { color: var(--w-warn); }
.statusBusy { color: var(--w-dim); }
:global([data-woke-art]) .status { border-radius: var(--w-r-sm); }
</style>
