<template>
  <div class="max-w-xl p-2 flex flex-col gap-3">
    <input class="w-input rounded px-1 w-48" placeholder="Widget title" v-model="title" />
    <div class="flex items-center gap-2 w-dim text-sm">
      How it works
      <w-info v-if="poe2" :text="HELP_POE2" />
      <w-info v-else :text="HELP_POE1" />
    </div>
    <w-toggle v-model="autoStart">Start a new run when a character enters {{ poe2 ? 'The Riverbank' : 'The Twilight Strand' }}</w-toggle>
    <w-toggle v-if="poe2" v-model="subSplits">Sub-splits for each act's last boss (Count Geonor, Jamanra, Doryani…), timed when you enter their area</w-toggle>
    <w-toggle v-else v-model="subSplits">Sub-splits for key bosses (Brutus, Merveil, Dominus, Kitava…), timed when they first speak, or when you enter their area</w-toggle>
    <div class="grid gap-2 items-center" style="grid-template-columns: auto 1fr;">
      <span>Hotkey: pause/resume</span>
      <w-hotkey-cell v-model="hotkeyPause" />
      <span>Hotkey: show/hide splits</span>
      <w-hotkey-cell v-model="hotkeySplits" />
    </div>
    <label class="flex flex-col gap-1">
      <span>Character name (optional)</span>
      <input v-model="charName" class="w-input rounded px-1 leading-6 w-64"
        placeholder="Only follow this character's level-ups">
    </label>
    <div class="flex items-center gap-2">
      <span class="w-dim">{{ savedRuns }} saved {{ poe2 ? 'PoE 2 ' : '' }}{{ savedRuns === 1 ? 'run' : 'runs' }}</span>
      <button class="btn" :disabled="!savedRuns" @click="confirmClear = true" v-if="!confirmClear">Clear past runs</button>
      <template v-else>
        <span>Delete every saved run, including your PB?</span>
        <button class="btn" @click="clearHistory">Delete</button>
        <button class="btn" @click="confirmClear = false">Keep</button>
      </template>
    </div>
  </div>
</template>

<script lang="ts">
import WToggle from '../ui/WToggle.vue'
import { computed, defineComponent, shallowRef } from 'vue'
import WHotkeyCell from '../ui/WHotkeyCell.vue'
import WInfo from '../ui/WInfo.vue'
import { configProp, configModelValue } from '@/web/settings/utils'
import { migrateRunTimer, runRules, timerStore } from './run-timer'
import type { RunTimerWidget } from './run-timer'
import { followChar, setFollowChar } from './follow-char'

const HELP_POE1 = 'Times your campaign from Client.txt (set its path in Settings).\n- A run splits when you first enter each act and ends at the Epilogue after Kitava.\n- The strip\'s buttons start, pause or end a run by hand (overlay active).\n- With the campaign tracker placed, the time shows in its strip and this shows only the splits.'
const HELP_POE2 = 'Times your PoE 2 campaign from Client.txt (set its path in Settings).\n- A run splits when you first enter each act, and ends at The Ziggurat Refuge.\n- PoE 2 runs and PB are kept apart from PoE 1\'s.\n- The strip\'s buttons start, pause or end a run by hand (overlay active).\n- With the campaign tracker placed, the time shows in its strip and this shows only the splits.'

export default defineComponent({
  name: 'Run timer',
  components: { WToggle, WHotkeyCell, WInfo },
  props: configProp<RunTimerWidget>(),
  setup (props) {
    migrateRunTimer(props.configWidget)
    const confirmClear = shallowRef(false)
    // PoE 2 keeps its own runs and PB; this page shows and clears the game's own.
    const poe2 = computed(() => runRules.value.game === 'poe2')
    // One Campaign just added has nothing yet: its window fills it in a moment later.
    const savedRuns = computed(() => (timerStore(props.configWidget)?.history as unknown[] | undefined)?.length ?? 0)
    return {
      confirmClear,
      poe2,
      savedRuns,
      HELP_POE1,
      HELP_POE2,
      title: configModelValue(() => props.configWidget, 'wmTitle'),
      autoStart: configModelValue(() => props.configWidget, 'autoStart'),
      subSplits: configModelValue(() => props.configWidget, 'subSplits'),
      hotkeyPause: configModelValue(() => props.configWidget, 'hotkeyPause'),
      hotkeySplits: configModelValue(() => props.configWidget, 'hotkeySplits'),
      // This game's (follow-char.ts): PoE 2 keeps its own.
      charName: computed({ get: () => followChar(props.configWidget), set: (v: string) => { setFollowChar(props.configWidget, v) } }),
      clearHistory () {
        const st = timerStore(props.configWidget)
        if (st) {
          st.history = []
          st.compareTo = null
        }
        confirmClear.value = false
      }
    }
  }
})
</script>
