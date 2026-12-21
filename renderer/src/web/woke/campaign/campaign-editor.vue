<template>
  <div class="max-w-xl p-2 flex flex-col gap-3">
    <input class="w-input rounded px-1 w-48" placeholder="Widget title" v-model="title" />
    <div class="w-dim text-sm flex items-center gap-1">
      <span>Route from <a :href="source.url" target="_blank" class="underline">{{ source.name }}</a> (MIT)</span>
      <w-info text="Steps move on by themselves as you enter each zone. It reads Client.txt, so check its path in the general settings." />
    </div>

    <div>
      <div class="mb-1">Route</div>
      <div class="flex flex-col gap-1">
        <w-toggle v-if="gameId === 'poe2'" v-model="leagueStart">League start: vendor checks, the Act 1 workshop and other extra stops</w-toggle>
        <w-toggle v-else v-model="leagueStart">League start: trials, the Den and other extra stops</w-toggle>
        <w-toggle v-if="gameId === 'poe1'" v-model="library">Siosa's library gem stop in Act 3</w-toggle>
        <label v-if="gameId === 'poe1'" class="flex items-center gap-2">
          <span>Bandits</span>
          <w-select v-model="bandit" :options="BANDITS" class="w-40" />
        </label>
        <div class="flex items-center gap-2">
          <span class="w-dim">Step {{ Math.min(progress().step + 1, total) }} of {{ total }}</span>
          <button class="btn" @click="progress().step = 0; progress().state.townTrip = undefined">Restart route</button>
        </div>
      </div>
    </div>

    <div>
      <div class="mb-1">Display</div>
      <div class="flex flex-col gap-1">
        <label class="flex items-center gap-2">
          <span>Steps on the card</span>
          <input v-model.number="cardSteps" type="number" min="1" max="8" class="w-input rounded px-1 leading-6 w-16">
        </label>
        <label class="flex items-center gap-2">
          <span>Finished steps on the card</span>
          <input v-model.number="cardBehind" type="number" min="0" max="5" class="w-input rounded px-1 leading-6 w-16">
          <w-info text="Shown faded above the current step, with how long each took. 0 hides them." />
        </label>
        <w-toggle v-if="gameId === 'poe1'" v-model="showBuild">Show the active PoB build's tree and main gems on the card</w-toggle>
      </div>
    </div>

    <div>
      <div class="mb-1 flex items-center gap-2">On screen while levelling <w-info text="Off by default. Times and level sit beside the campaign icon; the step and its hint are a line in the message strip under the icon row.
- The step line's x hides it for this run, or always.
- Never in maps, hideouts or on a character past the campaign.
- Times need the **Run timer**." /></div>
      <div class="flex flex-col gap-1">
        <w-toggle v-for="o in PIN_OPTIONS" :key="o.id" :model-value="configWidget.pins.includes(o.id)" @update:model-value="togglePin(o.id)">{{ o.label }}</w-toggle>
      </div>
    </div>

    <div class="grid gap-2 items-center" style="grid-template-columns: auto 1fr;">
      <span>Hotkey: keep the card open</span>
      <w-hotkey-cell v-model="hotkeyCard" />
      <span>Hotkey: step done</span>
      <w-hotkey-cell v-model="hotkeyNext" />
      <span>Hotkey: step back</span>
      <w-hotkey-cell v-model="hotkeyPrev" />
    </div>

    <label class="flex flex-col gap-1">
      <span>Character name (optional)</span>
      <input v-model="charName" class="w-input rounded px-1 leading-6 w-64"
        placeholder="Only follow this character's level-ups">
    </label>

    <details>
      <summary class="cursor-pointer">Personal notes (optional) <w-info text="Extra reminders shown on the card under the route. You don't need these." /></summary>
      <div class="flex flex-col gap-1">
        <label v-for="act in acts" :key="act" class="grid gap-1 items-start" style="grid-template-columns: 5rem 1fr;">
          <span class="w-dim pt-1">{{ game?.actLabel(act) }}</span>
          <textarea :value="configWidget.actNotes[actKey(act)] ?? ''" @input="setActNote(act, $event)"
            rows="2" class="w-input rounded px-1" placeholder="Note for the whole act" />
        </label>
      </div>
      <div class="mt-2 mb-1">Zone notes</div>
      <div class="flex flex-col gap-2">
        <div v-for="note in configWidget.zoneNotes" :key="note.id" class="grid gap-1" style="grid-template-columns: 1fr auto;">
          <input v-model="note.zone" placeholder="Zone name, e.g. The Ledge" class="w-input rounded px-1 leading-6">
          <button class="leading-none rounded w-btn-soft w-6 h-6" @click="removeZoneNote(note.id)">
            <i class="fas fa-times w-dim" />
          </button>
          <textarea v-model="note.text" rows="2" placeholder="Reminder" class="w-input rounded px-1 col-span-2" />
        </div>
      </div>
      <button class="btn mt-2" @click="addZoneNote">Add zone note</button>
    </details>
  </div>
</template>

<script lang="ts">
import WToggle from '../ui/WToggle.vue'
import WSelect from '../ui/WSelect.vue'

const BANDITS = [
  { value: 'kill', label: 'Kill all' },
  { value: 'oak', label: 'Help Oak' },
  { value: 'kraityn', label: 'Help Kraityn' },
  { value: 'alira', label: 'Help Alira' }
]
import { defineComponent, computed, shallowRef } from 'vue'
import WHotkeyCell from '../ui/WHotkeyCell.vue'
import WInfo from '../ui/WInfo.vue'
import { configProp, configModelValue } from '@/web/settings/utils'
import { nextId } from '../shared/library'
import { PIN_OPTIONS } from './pins'
import type { PinId } from './pins'
import { emptyState, migrateCampaign, migrateFoldedCrafts } from './widget'
import type { CampaignWidget } from './widget'
import { DEFAULT_ROUTE_OPTIONS, stepFromOld } from './route-parse'
import type { RouteOptions } from './route-parse'
import { POE1_CAMPAIGN, loadCampaignGame, progressFor } from './campaign-game'
import type { CampaignGame } from './campaign-game'
import { activeGame } from '../game'
import { followChar, setFollowChar } from './follow-char'

// PoE 2's acts for personal notes: 1.0 has Acts 1-6 and no interludes (the
// run timer's chapters, poe2/run-timer.ts CHAPTERS).
export const POE2_NOTE_ACTS: readonly number[] = [1, 2, 3, 4, 5, 6]

export default defineComponent({
  name: 'Campaign',
  components: { WToggle, WSelect, WHotkeyCell, WInfo },
  props: configProp<CampaignWidget>(),
  setup (props) {
    migrateCampaign(props.configWidget)
    // Each game has its own route and step (campaign-game.ts).
    const gameId = activeGame.value
    // Read through configWidget each time: Undo swaps in a new config object.
    const progress = () => progressFor(props.configWidget, gameId, () => ({ step: 0, state: emptyState(), route: { ...DEFAULT_ROUTE_OPTIONS }, craftsFolded: true }))
    // PoE 2's act notes are their own ("poe2-1"), apart from PoE 1's ("1").
    const actKey = (act: number) => gameId === 'poe2' ? `poe2-${act}` : String(act)
    const game = shallowRef<CampaignGame | null>(gameId === 'poe1' ? POE1_CAMPAIGN : null)
    if (!game.value) loadCampaignGame(gameId).then(g => { game.value = g }).catch(() => {})
    if (gameId === 'poe1') migrateFoldedCrafts(props.configWidget, old => stepFromOld(POE1_CAMPAIGN.route(props.configWidget.route), old))
    function routeOpt<K extends keyof RouteOptions> (key: K) {
      return computed({
        get: () => progress().route[key],
        set: (value: RouteOptions[K]) => { const p = progress(); p.route = { ...p.route, [key]: value } }
      })
    }
    return {
      gameId,
      game,
      actKey,
      progress,
      source: computed(() => (game.value ?? POE1_CAMPAIGN).source),
      BANDITS,
      PIN_OPTIONS,
      togglePin (id: PinId) {
        const pins = props.configWidget.pins
        props.configWidget.pins = pins.includes(id) ? pins.filter(p => p !== id) : [...pins, id]
      },
      acts: gameId === 'poe2' ? POE2_NOTE_ACTS : [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
      total: computed(() => game.value?.route(progress().route).steps.length ?? 0),
      title: configModelValue(() => props.configWidget, 'wmTitle'),
      // This game's (follow-char.ts): PoE 2 keeps its own.
      charName: computed({ get: () => followChar(props.configWidget), set: (v: string) => { setFollowChar(props.configWidget, v) } }),
      showBuild: configModelValue(() => props.configWidget, 'showBuild'),
      cardSteps: configModelValue(() => props.configWidget, 'cardSteps'),
      cardBehind: configModelValue(() => props.configWidget, 'cardBehind'),
      hotkeyCard: configModelValue(() => props.configWidget, 'hotkeyCard'),
      hotkeyNext: configModelValue(() => props.configWidget, 'hotkeyNext'),
      hotkeyPrev: configModelValue(() => props.configWidget, 'hotkeyPrev'),
      leagueStart: routeOpt('leagueStart'),
      library: routeOpt('library'),
      bandit: routeOpt('bandit'),
      setActNote (act: number, e: Event) {
        props.configWidget.actNotes = { ...props.configWidget.actNotes, [actKey(act)]: (e.target as HTMLTextAreaElement).value }
      },
      addZoneNote () {
        props.configWidget.zoneNotes.push({ id: nextId(props.configWidget.zoneNotes), zone: '', text: '' })
      },
      removeZoneNote (id: number) {
        props.configWidget.zoneNotes = props.configWidget.zoneNotes.filter(n => n.id !== id)
      }
    }
  }
})
</script>
