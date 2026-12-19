<template>
  <div :class="$style.page">
    <w-setting-section title="League">
      <w-setting-row label="League" :hint="poe1 ? 'Price check, market, lab gems, trade searches and sessions all use this one.' : 'Price check, market, trade searches and your sales all use this one.'">
        <!-- One chip row, private leagues included, as in setup (settings polish pick A). -->
        <league-chips v-if="listIds.length || leagueId" :model-value="leagueId" :leagues="listIds" @update:model-value="leagueId = $event">
          <span v-if="!listIds.length" class="w-dim" :class="$style.small">{{ leagues.isLoading.value ? 'Loading leagues…' : 'Couldn\'t load the league list' }}</span>
          <w-button size="sm" icon="fas fa-sync-alt" :disabled="leagues.isLoading.value" title="Load the league list again" @click="leagues.load()" />
        </league-chips>
        <template v-else>
          <span v-if="leagues.isLoading.value" class="w-dim">Loading leagues…</span>
          <span v-else class="w-dim">Couldn't load the league list</span>
          <w-button size="sm" icon="fas fa-sync-alt" :disabled="leagues.isLoading.value" title="Load the league list again" @click="leagues.load()" />
        </template>
      </w-setting-row>
      <!-- PoE 2: item data is English only, and its trade site is the international one. -->
      <w-setting-row v-if="poe1" label="Game language" show-hint hint="Must match the game, or item text won't be read.">
        <w-select :model-value="config.language" :options="LANGUAGES" @update:model-value="setLanguage($event as Config['language'])" />
      </w-setting-row>
      <p v-else class="w-dim" :class="$style.small" style="margin: 0;" data-qa="poe2-english">{{ profile.name }} is read in English: set the game client to English for price checks.</p>
      <!-- woke: the log-reading tools only know the English game text (WOKEPOET-91). -->
      <!-- One line; what the log tools miss is in its "?" (settings polish pick A). -->
      <p v-if="poe1 && config.language !== 'en'" class="text-xs" :class="$style.warnLine" data-qa="log-language-warning">
        <i class="fas fa-exclamation-triangle" /> Log tools read English only
        <w-info :text="LOG_LANGUAGE_HELP" />
      </p>
      <w-setting-row v-if="poe1 && config.language === 'cmn-Hant'" label="Realm">
        <w-select :model-value="config.realm" :options="REALMS" @update:model-value="setRealm($event as Config['realm'])" />
      </w-setting-row>
      <w-setting-row v-if="poe1 && config.language !== 'en' && config.realm === 'pc-ggg'" label="Trade site" :show-hint="forcedIntl"
        :hint="forcedIntl ? 'Always the international site for this language.' : 'Search on the international site instead of your language\'s.'">
        <w-toggle v-model="config.useIntlSite" :disabled="forcedIntl">www.pathofexile.com</w-toggle>
      </w-setting-row>
    </w-setting-section>

    <!-- woke: the unit every price reads in, this game's pick (ui/price-unit.ts). -->
    <w-setting-section title="Prices">
      <w-setting-row label="Prices in" data-setting="Prices in" :reset="unitReset"
        :hint="poe1 ? 'Under a divine in chaos, or every price in divines. Also on a right-click on any price.' : 'Under a divine in exalts or chaos, or every price in divines. Also on a right-click on any price.'">
        <w-segmented v-model="priceUnit" :options="unitOptions" />
      </w-setting-row>
    </w-setting-section>

    <w-setting-section title="Game folders">
      <w-setting-row stack label="Game log (Client.txt)"
        hint="Zones, level-ups and chat come from here. Leave empty to follow the running game automatically.">
        <w-path-field v-model="clientLog" kind="file" :extensions="['txt']" empty-text="Found automatically"
          :placeholder="`…\\${profile.folder}\\logs\\Client.txt`">
          <w-button size="sm" :disabled="finding" @click="findLog">{{ finding ? 'Looking…' : 'Find' }}</w-button>
        </w-path-field>
        <div v-if="found.length" :class="$style.found">
          <button v-for="f in found" :key="f.path" type="button" :class="$style.pick" @click="clientLog = f.path; found = []">
            <span class="w-mono w-trunc">{{ f.path }}</span><span class="w-dim">{{ f.source === 'running' ? 'running game' : `written ${agoPhrase(f.modified)}` }}</span>
          </button>
        </div>
        <div v-else-if="foundNone" class="w-dim" :class="$style.small">No Client.txt found. Start the game once, or use Browse.</div>
      </w-setting-row>
      <w-setting-row stack :label="`Game settings (${profile.configFile})`" hint="Used to read your in-game keys, like the one that opens chat.">
        <w-path-field v-model="gameConfigPath" kind="file" :extensions="['ini']" empty-text="Not set"
          :placeholder="`…\\Documents\\My Games\\${profile.folder}\\${profile.configFile}`" />
      </w-setting-row>
      <!-- The loot filter editor's row, while it's a tool of this game. -->
      <w-setting-row v-if="lootFilterHere" stack label="Loot filter folder" :disabled="!lootFilter" :show-hint="!lootFilter"
        :hint="lootFilter ? 'Where the loot filter editor finds your filters.' : 'Used by the loot filter editor once you add it.'">
        <w-path-field v-if="lootFilter" :model-value="lootFilter.folder || null" kind="dir" empty-text="Default folder"
          :placeholder="`Documents\\My Games\\${profile.folder}`" @update:model-value="lootFilter.folder = $event ?? ''" />
      </w-setting-row>
    </w-setting-section>

    <w-setting-section title="Character">
      <w-setting-row label="Follow character"
        :hint="followHint">
        <w-field :model-value="character" placeholder="Latest from Client.txt" @update:model-value="setCharacter(String($event))" />
      </w-setting-row>
      <w-setting-row label="Account name" :hint="poe1 ? 'Highlights your own listings in price check, and syncs the challenge guide from your public profile.' : 'Highlights your own listings in price check.'">
        <w-field v-model="config.accountName" placeholder="Account name" />
      </w-setting-row>
    </w-setting-section>
    <w-setting-section title="Per hour">
      <w-setting-row label="Time counted" show-hint :hint="rateHint">
        <!-- The live value, as in every tool (not this window's copy), so both stay in step. -->
        <RateTimePick data-rate-time />
      </w-setting-row>
    </w-setting-section>
    <StashSignIn v-if="personalOn" />
  </div>
</template>

<script setup lang="ts">
import { computed, defineAsyncComponent, shallowRef } from 'vue'
import type { Config } from '@/web/Config'
import { AppConfig } from '@/web/Config'
import { useLeagues } from '@/web/background/Leagues'
import { WButton, WField, WPathField, WSegmented, WSelect, WSettingRow, WSettingSection, WToggle, agoPhrase } from '../ui'
import WInfo from '../ui/WInfo.vue'
import LeagueChips from './LeagueChips.vue'
import { resetTo } from '../ui/setting-reset'
import { priceUnitFor, priceUnitOptions, setPriceUnitFor } from '../ui/price-unit'
import { setSmallUnitPick, type PriceUnit } from '../ui/small-unit'
import RateTimePick from '../shared/RateTimePick.vue'
import { hostRequest } from '../shared/host'
import { personalOn } from '../personal'
import { gameProfile } from '../game'
import { MODULES, ensureWokeConfig } from '../modules'
import { gamePath, setGamePath } from '../game-paths'
import { followChar, setFollowChar } from '../campaign/follow-char'
import type { FollowHolder } from '../campaign/follow-char'

// Personal only (personal.flag): never loaded otherwise.
const StashSignIn = defineAsyncComponent(() => import('../net-worth/StashSignIn.vue'))

const props = defineProps<{ config: Config }>()

// The unit prices read in: saved for this game and shown everywhere at once.
const unitOptions = priceUnitOptions(gameProfile().id).map(o => ({ value: o.unit, label: o.label }))
const priceUnit = computed<string>({
  get: () => priceUnitFor(props.config, gameProfile().id),
  set (v) {
    setPriceUnitFor(props.config, gameProfile().id, v as PriceUnit)
    setSmallUnitPick(v as PriceUnit)
  }
})

// The unit before any pick: chaos in PoE 1, exalts in PoE 2 (price-unit.ts).
const unitReset = computed(() => resetTo(priceUnit.value, gameProfile().id === 'poe2' ? 'ex' : 'chaos', v => { priceUnit.value = v },
  v => unitOptions.find(o => o.value === v)?.label ?? v))

const LANGUAGES = [
  { value: 'en', label: 'English' },
  { value: 'ru', label: 'Русский' },
  { value: 'cmn-Hant', label: '正體中文' },
  { value: 'ko', label: '한국어' }
]
const REALMS = [{ value: 'pc-ggg', label: 'International' }, { value: 'pc-garena', label: 'Garena (Taiwan)' }]

// This start's game: PoE 2 keeps its own league (woke.poe2, as Leagues.ts).
const profile = gameProfile()
const poe1 = profile.id === 'poe1'
// Tools not in this game's list are gone from MODULES (game.ts hideForGame).
const lootFilterHere = MODULES.some(m => m.id === 'loot-filter')
const leagueId = computed<string | undefined>({
  get: () => poe1 ? props.config.leagueId : props.config.woke?.poe2?.leagueId,
  set (id) {
    if (poe1) { props.config.leagueId = id; return }
    const woke = ensureWokeConfig(props.config).woke
    woke.poe2 = { ...woke.poe2, leagueId: id }
  }
})

const followHint = `The campaign guide and run timer follow this ${poe1 ? '' : `${profile.name} `}character's level-ups. Empty: whoever you played last.`
// PoE 2 has no stash reader or strategy runs: its per hour numbers are the sessions'.
const rateHint = `Every per hour number uses this: ${poe1 ? 'Net worth, strategy runs, ' : ''}Session story, Session analytics and [[Ctrl + Space]].
- **Play** counts only maps and other areas.
- **Play + hideout** adds hideout and town.
- **All time** also counts AFK and the game closed.`

// This game's own Client.txt and settings file (game-paths.ts).
const clientLog = computed<string | null>({
  get: () => gamePath(props.config, 'clientLog', profile.id),
  set: (v) => { setGamePath(ensureWokeConfig(props.config), 'clientLog', v, profile.id) }
})
const gameConfigPath = computed<string | null>({
  get: () => gamePath(props.config, 'gameConfig', profile.id),
  set: (v) => { setGamePath(ensureWokeConfig(props.config), 'gameConfig', v, profile.id) }
})

const leagues = useLeagues()
if (!leagues.list.value.length && !leagues.isLoading.value) leagues.load()
const listIds = computed(() => leagues.list.value.map(l => l.id))

const LOG_LANGUAGE_HELP = `Tools that read the game's log know English game text only: campaign, run timer, trades, death recap, drop counter and league mechanics.
- With the game in another language they still follow zone changes and map counts.
- They miss zone names, level-ups, boss splits, whispers, deaths and the death recap's map list.`

const forcedIntl = computed(() => props.config.realm === 'pc-ggg' && props.config.language === 'cmn-Hant')
function setLanguage (value: Config['language']) {
  props.config.language = value
  AppConfig().language = value
  if (value !== 'cmn-Hant') props.config.realm = 'pc-ggg'
  props.config.useIntlSite = props.config.realm === 'pc-ggg' && value === 'cmn-Hant'
}
function setRealm (value: Config['realm']) {
  props.config.realm = value
  props.config.useIntlSite = value === 'pc-ggg' && props.config.language === 'cmn-Hant'
}

type W = { wmType: string } & Record<string, unknown>
const widget = (type: string) => (props.config.widgets as unknown as W[]).find(w => w.wmType === type)
const lootFilter = computed(() => widget('woke-loot-filter') as ({ folder: string } & W) | undefined)

// One character for both the campaign guide and the run timer, this game's
// (follow-char.ts: PoE 2 keeps its own).
const character = computed(() => {
  for (const t of ['woke-campaign', 'woke-run-timer']) {
    const w = widget(t) as (FollowHolder & W) | undefined
    const name = w ? followChar(w) : ''
    if (name.trim()) return name
  }
  return ''
})
function setCharacter (v: string) {
  for (const t of ['woke-campaign', 'woke-run-timer']) {
    const w = widget(t) as (FollowHolder & W) | undefined
    if (w) setFollowChar(w, v.trim())
  }
}

interface FoundLog { path: string, source: string, modified: number }
const found = shallowRef<FoundLog[]>([])
const foundNone = shallowRef(false)
const finding = shallowRef(false)
async function findLog () {
  finding.value = true
  foundNone.value = false
  try {
    const list = await hostRequest('setup-game-logs', null, 60_000)
    found.value = list.slice(0, 4)
    foundNone.value = !list.length
  } catch {
    foundNone.value = true
  } finally {
    finding.value = false
  }
}
</script>

<style module>
.page { display: flex; flex-direction: column; gap: var(--w-s5); }
.found { display: flex; flex-direction: column; gap: 2px; }
.pick {
  display: flex; justify-content: space-between; gap: var(--w-s3); text-align: left;
  padding: var(--w-s1) var(--w-s2); border-radius: var(--w-r-sm); font-size: var(--w-fs-sm); color: var(--w-fg);
  background: var(--w-panel-2); border: 1px solid var(--w-line);
}
.pick:hover { border-color: var(--w-accent); }
.small { font-size: var(--w-fs-sm); }
.warnLine { display: flex; align-items: center; gap: var(--w-s2); margin: 0; color: var(--w-warn); }
</style>
