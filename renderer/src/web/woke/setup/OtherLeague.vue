<template>
  <div v-if="state === 'loading'" class="w-dim"><i class="fas fa-circle-notch fa-spin" /> Loading leagues…</div>
  <div v-else-if="state === 'failed'" :class="noteClass">
    <i class="fas fa-exclamation-triangle w-down" /> Couldn't load the league list from pathofexile.com.
    <w-button size="sm" @click="load">Try again</w-button>
  </div>
  <league-chips v-else align="start" :chip-class="chipClass" :chip-on-class="chipOnClass" :model-value="saved()" :leagues="ids"
    @update:model-value="save($event)" />
</template>

<script setup lang="ts">
// Setup on Automatic with both games installed: the league of the game this
// window isn't for. useLeagues (background/Leagues.ts) holds one game's only.
import { shallowRef, watch } from 'vue'
import { AppConfig, poeWebApi } from '@/web/Config'
import { readLeagues, startLeague } from '@/web/background/Leagues'
import { ensureWokeConfig } from '../modules'
import { WButton } from '../ui'
import LeagueChips from '../settings/LeagueChips.vue'
import type { Game } from '../game-profile'

const props = defineProps<{ game: Game, chipClass?: string, chipOnClass?: string, noteClass?: string }>()
const emit = defineEmits<{ (e: 'save'): void }>()
const poe2 = props.game === 'poe2'

const state = shallowRef<'loading' | 'failed' | 'ready'>('loading')
const ids = shallowRef<string[]>([])

const saved = () => poe2 ? AppConfig().woke?.poe2?.leagueId : AppConfig().leagueId
function save (id: string | undefined) {
  if (id === saved()) return
  if (poe2) {
    const { woke } = ensureWokeConfig(AppConfig())
    woke.poe2 = { ...woke.poe2, leagueId: id }
  } else {
    AppConfig().leagueId = id
  }
  emit('save')
}

let asked = 0
async function load () {
  const mine = ++asked
  state.value = 'loading'
  try {
    const list = (await readLeagues(poe2)).map(l => l.id)
    if (mine !== asked) return
    ids.value = list
    save(startLeague(list, saved(), poe2))
    state.value = 'ready'
  } catch {
    if (mine === asked) state.value = 'failed'
  }
}
// PoE 1's list comes from the game language's own site.
watch(() => poeWebApi(poe2), load, { immediate: true })
</script>
