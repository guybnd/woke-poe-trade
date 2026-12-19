<template>
  <DockItem :menu="dockMenu" :wake="lines.length" id="toolkit" icon="fas fa-exclamation" title="Toolkit" :show="lines.length > 0"
    :badge="lines.length" tone="down" led="error" card-width="22rem">
    <template #card>
      <div :class="$style.body">
        <template v-for="l in lines" :key="l.key">
          <button v-if="l.page" type="button" :class="[$style.line, $style.go]" :title="`Open Settings › ${l.page}`"
            @click="openSettingsPage(wm, l.page)"><i class="fas fa-exclamation-triangle" /> <span>{{ l.text }}</span></button>
          <div v-else :class="$style.line"><i class="fas fa-exclamation-triangle" /> <span>{{ l.text }}</span></div>
        </template>
        <button type="button" :class="['w-faint text-xs', $style.go, $style.hint]" @click="openSettingsPage(wm, 'Hotkeys')">Hotkey problems: <u>Settings › Hotkeys</u></button>
      </div>
    </template>
  </DockItem>
</template>

<script setup lang="ts">
import { computed, inject, watch } from 'vue'
import type { WidgetManager } from '@/web/overlay/interfaces'
import { copyText } from '../ui/copy'
import { openSettingsPage, wakeIcon } from './dock'
import DockItem from './DockItem.vue'
import type { DockMenuAction } from './dock'
import { hasNewProblem, healthProblems, HOTKEY_PROBLEMS, problemSettingsPage } from './health'
import { useHotkeyHealth } from '../switchboard/hotkey-health'

const hotkeys = useHotkeyHealth()
const wm = inject<WidgetManager>('wm')!

// Each line opens the Settings page that fixes it, where there is one.
const lines = computed(() => {
  const out: Array<{ key: string, text: string }> = []
  if (hotkeys.summary.value) out.push({ key: HOTKEY_PROBLEMS, text: hotkeys.summary.value })
  for (const [key, text] of healthProblems) out.push({ key, text })
  return out.map(l => ({ ...l, page: problemSettingsPage(l.key) }))
})

// A problem not shown yet this run brings the icon back, even dismissed and even
// at start-up (DockItem's wake waits 20 s, which would hide start-up problems).
// Dismissed for good stays dismissed: the Toolkit's menu doesn't offer it.
const seen = new Set<string>()
watch(() => lines.value.map(l => l.key), keys => { if (hasNewProblem(seen, keys)) wakeIcon('toolkit') }, { immediate: true })

// The icon's right-click menu.
const dockMenu = computed<DockMenuAction[]>(() => [
  { label: 'Copy the problems', icon: 'far fa-copy', action: () => { copyText(lines.value.map(l => l.text).join('\n')).catch(() => {}) } },
  { label: 'Open Hotkeys', icon: 'far fa-keyboard', action: () => { openSettingsPage(wm, 'Hotkeys') } },
  // A game file not found (Client.txt, the settings file): where to set it.
  ...(healthProblems.has('client-log') || healthProblems.has('game-settings')
    ? [{ label: 'Open Game & league', icon: 'fas fa-gamepad', action: () => { openSettingsPage(wm, 'Game & league') } }]
    : [])
])
</script>

<style module>
.body { display: flex; flex-direction: column; gap: 4px; padding: 6px var(--w-pad) 8px; }
.line { display: flex; gap: 6px; color: var(--w-down); }
.line i { margin-top: 3px; font-size: calc(11px * var(--w-text-scale, 1)); }
/* A line that opens Settings: a plain row that underlines on hover. */
.go { background: none; border: 0; padding: 0; font-family: inherit; line-height: inherit; text-align: left; cursor: pointer; }
.line.go { font-size: inherit; }
.go:hover span { text-decoration: underline; }
.go:hover { filter: brightness(1.2); }
.hint:hover { color: var(--w-text); }
</style>
