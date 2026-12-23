<template>
  <div :class="$style.wizard" data-w-window>
    <nav class="w-rule-r" :class="$style.rail" aria-label="Setup steps">
      <div :class="$style.brand">
        <img :src="appIconUrl(config.appIcon)" alt="" :class="$style.logo">
        <div>
          <div :class="$style.name">Woke PoE Trade</div>
          <div class="w-faint">v{{ version }}</div>
        </div>
      </div>
      <button v-for="(s, i) in STEPS" :key="s.id" type="button"
        :class="[$style.stepBtn, { [$style.on]: i === step, [$style.done]: i < step }]"
        :aria-current="i === step ? 'step' : undefined"
        @click="go(i)">
        <span :class="$style.n">{{ i < step ? '✓' : i + 1 }}</span>{{ s.label }}
      </button>
    </nav>

    <main :class="$style.body">
      <!-- 1. Game -->
      <section v-if="STEPS[step].id === 'game'" :class="$style.page">
        <!-- Which game: unless only a Path of Exile 1 install is in sight. -->
        <template v-if="showGamePick">
          <h1 :class="$style.h">Which game do you play?</h1>
          <div :class="$style.chips" role="radiogroup" aria-label="Game" data-qa="setup-game">
            <button v-for="g in GAME_OPTIONS" :key="g.id" type="button" role="radio"
              :aria-checked="gameChoice === g.id"
              :class="[$style.chip, { [$style.chipOn]: gameChoice === g.id }]"
              @click="pickGame(g.id)">{{ g.label }}</button>
          </div>
          <p class="w-faint">{{ choiceHint }}</p>
        </template>
        <h1 :class="$style.h">Where is {{ profile.name }}?</h1>
        <p v-if="game === 'poe1'" class="w-dim">
          The campaign tracker, run timer, league mechanics and loot filter tools read the game's log file,
          <span class="w-num">Client.txt</span>. Price checks work without it.
        </p>
        <p v-else class="w-dim">
          Tools that follow your zones and runs read the game's log file,
          <span class="w-num">Client.txt</span>. Price checks work without it.
        </p>
        <p v-if="prefs?.migration === 'apt-settings'" :class="$style.note">
          <i class="fas fa-check w-up" /> Your Awakened PoE Trade settings (league, hotkeys, language) were brought over.
        </p>
        <p v-else-if="prefs?.migration === 'toolkit'" :class="$style.note">
          <i class="fas fa-check w-up" /> Your settings and market history from the earlier build were brought over.
        </p>

        <div :class="$style.list" role="radiogroup" aria-label="Log file">
          <label :class="[$style.opt, { [$style.optOn]: logChoice === '' }]">
            <input v-model="logChoice" type="radio" value="">
            <div class="min-w-0">
              <div>Automatic <span :class="$style.rec">recommended</span></div>
              <div class="w-faint">Follows whichever copy of the game is running, on any drive.</div>
            </div>
          </label>
          <label v-for="log in logs" :key="log.path" :class="[$style.opt, { [$style.optOn]: logChoice === log.path }]">
            <input v-model="logChoice" type="radio" :value="log.path">
            <div class="min-w-0">
              <div class="w-num w-trunc" :title="log.path">{{ log.path }}</div>
              <div class="w-faint">{{ SOURCE_LABEL[log.source] }} · written {{ ago(log.modified) }}</div>
            </div>
          </label>
          <label v-if="logChoice && !logs.some(l => l.path === logChoice)" :class="[$style.opt, $style.optOn]">
            <input v-model="logChoice" type="radio" :value="logChoice">
            <div class="min-w-0">
              <div class="w-num w-trunc" :title="logChoice">{{ logChoice }}</div>
              <div class="w-faint">Picked by you</div>
            </div>
          </label>
          <div v-if="searching" :class="$style.opt" class="w-dim"><i class="fas fa-circle-notch fa-spin" /> Looking on every drive…</div>
          <div v-else-if="!logs.length" :class="$style.opt" class="w-dim">
            No Client.txt found yet. That's fine: Automatic picks it up when you start the game.
          </div>
        </div>
        <div class="flex gap-2 items-center">
          <w-button size="sm" icon="fas fa-folder-open" @click="browse">Browse…</w-button>
          <w-button size="sm" variant="ghost" icon="fas fa-sync" :disabled="searching" @click="findLogs">Search again</w-button>
        </div>
      </section>

      <!-- 2. League -->
      <section v-else-if="STEPS[step].id === 'league'" :class="$style.page">
        <h1 :class="$style.h">Which league do you play?</h1>
        <p class="w-dim">Price checks, poe.ninja prices and trade searches use this league.</p>
        <h2 v-if="bothGames" :class="$style.h2">{{ profile.name }}</h2>
        <div v-if="leagues.isLoading.value" class="w-dim"><i class="fas fa-circle-notch fa-spin" /> Loading leagues…</div>
        <div v-else-if="leagues.error.value" :class="$style.note">
          <i class="fas fa-exclamation-triangle w-down" /> Couldn't load the league list from pathofexile.com.
          <w-button size="sm" @click="leagues.load()">Try again</w-button>
          <span class="w-dim">You can also pick it later in the overlay's settings.</span>
        </div>
        <!-- The same league chips as Settings › Game & league, private leagues included. -->
        <league-chips v-else align="start" :chip-class="$style.chip" :chip-on-class="$style.chipOn" :model-value="leagues.selectedId.value" :leagues="leagues.list.value.map(l => l.id)"
          @update:model-value="leagues.selectedId.value = $event; persist()" />
        <!-- Automatic with both games here: the other one's league too. -->
        <template v-if="bothGames">
          <h2 :class="$style.h2">{{ GAME_PROFILES[otherGame].name }}</h2>
          <other-league :game="otherGame" :chip-class="$style.chip" :chip-on-class="$style.chipOn" :note-class="$style.note" data-qa="setup-other-league" @save="persist()" />
        </template>

        <!-- PoE 2's item data is English only (assets/data langDir). -->
        <template v-if="game === 'poe1' || bothGames">
          <h2 :class="$style.h2">Game language</h2>
          <div :class="$style.chips" role="radiogroup" aria-label="Game language">
            <button v-for="l in LANGUAGES" :key="l.id" type="button" role="radio"
              :aria-checked="config.language === l.id"
              :class="[$style.chip, { [$style.chipOn]: config.language === l.id }]"
              @click="setLanguage(l.id)">{{ l.label }}</button>
          </div>
          <p class="w-faint">Must match the game client's language, or price checks can't read items.</p>
        </template>
        <p v-if="game === 'poe2' || bothGames" class="w-faint" data-qa="setup-poe2-english">Path of Exile 2 is read in English: set the game client to English for price checks.</p>
      </section>

      <!-- 3. Tools -->
      <section v-else-if="STEPS[step].id === 'tools'" :class="[$style.page, $style.pageFlush]">
        <div :class="$style.pad">
          <h1 :class="$style.h">Which tools do you want?</h1>
          <p class="w-dim">Switched-off tools don't load, don't take hotkeys and don't poll anything. Price check is always on.</p>
          <p v-if="bothGames" class="w-faint" data-qa="setup-tools-game">These are {{ profile.name }}'s tools. Tools only {{ GAME_PROFILES[otherGame].name }} has are in Settings while you play it.</p>
        </div>
        <preset-bar :config="wokeConfig" />
        <module-list :config="wokeConfig" />
      </section>

      <!-- 4. Updates -->
      <section v-else-if="STEPS[step].id === 'updates'" :class="$style.page">
        <h1 :class="$style.h">Updates and problems</h1>
        <div v-if="prefs" :class="$style.list">
          <label v-if="prefs.canAutoUpdate" :class="$style.toggle">
            <div class="min-w-0">
              <div>Install updates automatically</div>
              <div class="w-faint">Downloads in the background and installs when Path of Exile is closed, or when you quit. Never in the middle of a map.</div>
            </div>
            <w-toggle :model-value="prefs.autoUpdate" :aria-label="TOGGLE_LABEL.autoUpdate" @update:model-value="v => setPref({ autoUpdate: v })" />
          </label>
          <div v-else :class="$style.toggle">
            <div class="min-w-0">
              <div>Updates</div>
              <div class="w-faint">This copy can't update itself (portable or development build). Get new versions from the releases page.</div>
            </div>
          </div>
          <label :class="$style.toggle">
            <div class="min-w-0">
              <div>Offer to report crashes</div>
              <div class="w-faint">If the app crashes, it asks next time whether to report it. Nothing is sent unless you press Report, and you see the report first.</div>
            </div>
            <w-toggle :model-value="prefs.crashPrompt" :aria-label="TOGGLE_LABEL.crashPrompt" @update:model-value="v => setPref({ crashPrompt: v })" />
          </label>
          <label v-if="prefs.canOpenAtLogin" :class="$style.toggle">
            <div class="min-w-0">
              <div>Start with Windows</div>
              <div class="w-faint">Waits in the tray, ready when the game is.</div>
            </div>
            <w-toggle :model-value="prefs.openAtLogin" :aria-label="TOGGLE_LABEL.openAtLogin" @update:model-value="v => setPref({ openAtLogin: v })" />
          </label>
        </div>
        <div v-else class="w-dim"><i class="fas fa-circle-notch fa-spin" /></div>
      </section>

      <!-- 5. Ready -->
      <section v-else :class="$style.page">
        <h1 :class="$style.h">You're set</h1>
        <p class="w-dim">Open {{ profile.name }}, then use these keys in game:</p>
        <p v-if="prefs && game !== appGame" :class="$style.note" data-qa="setup-restart-note">
          <i class="fas fa-info-circle" />
          {{ prefs.canRestart ? `The app restarts for ${profile.name} when you press Finish.` : `Quit the app and start it again to use it with ${profile.name}.` }}
        </p>
        <div :class="$style.keys">
          <template v-for="k in keys" :key="k.label + k.key">
            <w-kbd :keys="k.key" />
            <span>{{ k.label }}</span>
          </template>
        </div>
        <p class="w-dim">
          Settings are behind the cog once the overlay is open. Every key can be changed in Settings → Hotkeys.
          The app keeps running in the tray: right-click its icon to quit or run this setup again.
        </p>
      </section>

      <footer :class="$style.foot">
        <span v-if="saveError" class="w-down flex-1">Couldn't save: {{ saveError }}</span>
        <span v-else class="w-faint flex-1">You can change all of this later in Settings.</span>
        <w-button v-if="step > 0" variant="ghost" @click="go(step - 1)">Back</w-button>
        <w-button v-if="step < STEPS.length - 1" variant="primary" @click="go(step + 1)">Next</w-button>
        <w-button v-else variant="primary" :disabled="finishing" @click="finish">Finish</w-button>
      </footer>
    </main>
  </div>
</template>

<script setup lang="ts">
import { computed, shallowRef, watch } from 'vue'
import { relativeTime } from '@/util/relative-time'
import { AppConfig, saveConfig, pushHostConfig, updateConfig, upgradedConfig } from '@/web/Config'
import type { Config } from '@/web/Config'
import { Host } from '@/web/background/IPC'
import { useLeagues } from '@/web/background/Leagues'
import { WButton, WKbd, WToggle } from '../ui'
import LeagueChips from '../settings/LeagueChips.vue'
import OtherLeague from './OtherLeague.vue'
import { hostRequest } from '../shared/host'
import { configTaken } from '../shared/apply-config'
import { appIconUrl } from '../ui/app-icon'
import { ensureWokeConfig, WOKE_CONFIG_VERSION } from '../modules'
import PresetBar from '../switchboard/PresetBar.vue'
import ModuleList from '../switchboard/ModuleList.vue'
import { fieldKey, hotkeyFields } from '../settings/hotkey-fields'
import { startWelcome } from '../tab-bar/welcome'
import { mergeConfigs } from '../settings/merge-live'
import { SETUP_GAME_PARAM, activeGame, appGame, gameProfile } from '../game'
import { GAME_PROFILES, type Game, type GameChoice } from '../game-profile'
import { gamePath, setGamePath } from '../game-paths'

interface FoundLog { path: string, source: 'running' | 'standalone' | 'steam' | 'folder', modified: number, size: number }
interface Prefs {
  wizardShown: boolean
  autoUpdate: boolean
  crashPrompt: boolean
  openAtLogin: boolean
  canOpenAtLogin: boolean
  canAutoUpdate: boolean
  version: string
  platform: string
  migration: 'none' | 'toolkit' | 'apt-settings'
  // The game picked (next start's).
  game: GameChoice
  canRestart: boolean
}

const STEPS = [
  { id: 'game', label: 'Game' },
  { id: 'league', label: 'League' },
  { id: 'tools', label: 'Tools' },
  { id: 'updates', label: 'Updates' },
  { id: 'ready', label: 'Ready' }
] as const

const TOGGLE_LABEL = {
  autoUpdate: 'Install updates automatically',
  crashPrompt: 'Offer to report crashes',
  openAtLogin: 'Start with Windows'
}

const SOURCE_LABEL: Record<FoundLog['source'], string> = {
  running: 'Running now',
  standalone: 'Standalone client',
  steam: 'Steam',
  folder: 'Found on disk'
}

const GAME_OPTIONS: Array<{ id: GameChoice, label: string }> = [
  { id: 'auto', label: 'Automatic' },
  { id: 'poe1', label: GAME_PROFILES.poe1.name },
  { id: 'poe2', label: GAME_PROFILES.poe2.name }
]

const LANGUAGES: Array<{ id: Config['language'], label: string }> = [
  { id: 'en', label: 'English' },
  { id: 'ru', label: 'Русский' },
  { id: 'cmn-Hant', label: '正體中文' },
  { id: 'ko', label: '한국어' }
]

// Always read through AppConfig(): another window's save comes back as
// config-changed, and is written into it.
const config = computed(() => AppConfig())
const wokeConfig = computed(() => ensureWokeConfig(AppConfig()))
// The settings as this window last saved, loaded or was sent them. The overlay
// keeps saving while setup is open (quietly, which never reaches this window),
// so a save from here merges what this window changed since into the settings
// as they are now, instead of writing its own old copy over them: that once
// lost tool windows and settings.
ensureWokeConfig(AppConfig())
let base = JSON.stringify(AppConfig())
const saveError = shallowRef('')
const version = Host.version

// Kept in the address, so a switch of game (a page reload) stays on its step.
const STEP_PARAM = 'setup-step'
const step = shallowRef(Math.max(0, STEPS.findIndex(s => s.id === new URLSearchParams(window.location.search).get(STEP_PARAM))))
const finishing = shallowRef(false)

// ── Game ───────────────────────────────────────────────
// The whole setup is for one game (game.ts setupGame). Its tools, leagues and
// art are set when the page loads, so picking the other game loads it again.
// The app itself changes over at Finish.
const game = activeGame.value
const profile = gameProfile()
const gameChoice = computed<GameChoice>(() => prefs.value?.game ?? 'auto')
// The other game's logs, only to tell whether it's installed here.
const otherLogs = shallowRef<FoundLog[]>([])
const otherGame: Game = game === 'poe1' ? 'poe2' : 'poe1'
hostRequest('setup-game-logs', { game: otherGame, quick: true }, 60_000).then(l => { otherLogs.value = l }).catch(() => {})
// This game's search has answered (a failed one says nothing).
const searched = shallowRef(false)
const showGamePick = computed(() => game === 'poe2' || otherLogs.value.length > 0 || gameChoice.value !== 'auto' || (searched.value && !logs.value.length))
// Automatic plays both: each gets its league.
const bothGames = computed(() => prefs.value?.game === 'auto' && (logs.value.length > 0 || !!logChoice.value) && otherLogs.value.length > 0)
const choiceHint = computed(() => {
  const c = gameChoice.value
  return c === 'auto'
    ? 'Automatic follows the game you start, and switches when you start the other one.'
    : `Always ${GAME_PROFILES[c].name}, even when the other game is running.`
})
// Saves what this window holds and loads it again for the game picked, or on
// Automatic for the one `found` here.
// False when the save failed: the page stays, and the error shows by Next.
async function loadFor (found?: Game): Promise<boolean> {
  try {
    await persist()
    // An answer after the save says main has it: the new page reads it back.
    await hostRequest('setup-prefs', {})
  } catch { return false }
  const url = new URL(window.location.href)
  url.search = ''
  if (found) url.searchParams.set(SETUP_GAME_PARAM, found)
  if (step.value > 0) url.searchParams.set(STEP_PARAM, STEPS[step.value].id)
  // Not location.search: the same address again wouldn't load.
  history.replaceState(null, '', url)
  window.location.reload()
  return true
}

async function pickGame (choice: GameChoice) {
  const before = gameChoice.value
  if (choice === before && (choice === 'auto' || choice === game)) return
  await setPref({ game: choice })
  if (gameChoice.value !== choice) return
  // Not switched: the pick goes back too, so it never says a game this page isn't on.
  if ((choice === 'auto' ? appGame.value : choice) !== game && !await loadFor()) await setPref({ game: before })
}

const logs = shallowRef<FoundLog[]>([])
const searching = shallowRef(false)
// This game's own pick (game-paths.ts): PoE 2's never replaces PoE 1's.
const logChoice = shallowRef<string>(gamePath(AppConfig(), 'clientLog', game) ?? '')

async function findLogs () {
  searching.value = true
  try {
    logs.value = await hostRequest('setup-game-logs', { game }, 60_000)
    searched.value = true
  } catch {
    logs.value = []
  } finally {
    searching.value = false
  }
}
findLogs()

async function browse () {
  try {
    const picked = await hostRequest('setup-browse-log', {}, 10 * 60_000)
    if (picked) logChoice.value = picked
  } catch {}
}

watch(logChoice, (choice) => {
  if ((gamePath(AppConfig(), 'clientLog', game) ?? '') === choice) return
  setGamePath(ensureWokeConfig(AppConfig()), 'clientLog', choice || null, game)
  persist()
})
// Another window's save swaps this window's settings: that is the new
// starting point, and the log shown follows it.
watch(configTaken, () => {
  const c = AppConfig()
  ensureWokeConfig(c)
  base = JSON.stringify(c)
  logChoice.value = gamePath(c, 'clientLog', game) ?? ''
})
// Tools picked or switched off are saved straight away too.
watch(() => JSON.stringify(AppConfig().woke?.off ?? []), () => { persist() })

function ago (ms: number) {
  return relativeTime(ms) ?? 'a while ago'
}

// ── League ─────────────────────────────────────────────
const leagues = useLeagues()
leagues.load()

function setLanguage (id: Config['language']) {
  if (AppConfig().language === id) return
  AppConfig().language = id
  persist()
  // The league list comes from the language's own site.
  leagues.load()
}

// ── Updates ────────────────────────────────────────────
const prefs = shallowRef<Prefs | null>(null)
;(hostRequest('setup-prefs', {}) as Promise<Prefs>).then(p => { prefs.value = p }).catch(() => {})

async function setPref (patch: Partial<Prefs>) {
  const before = prefs.value
  if (prefs.value) prefs.value = { ...prefs.value, ...patch }
  try {
    prefs.value = await (hostRequest('setup-prefs-set', patch) as Promise<Prefs>)
  } catch {
    prefs.value = before
  }
}

// Automatic when only the other game is on this PC: setup is for that one.
// Once per pick of Automatic (the address says so), so it can't go back and forth.
// Only on a first setup: later on, a game not found here may still be played.
watch(() => prefs.value?.game === 'auto' && !AppConfig().woke?.setupDone && !finishing.value && searched.value && !searching.value && !logs.value.length && !logChoice.value && otherLogs.value.length > 0, (onlyOther) => {
  if (onlyOther && !new URLSearchParams(window.location.search).has(SETUP_GAME_PARAM)) loadFor(otherGame)
})

// ── Ready ──────────────────────────────────────────────
const keys = computed(() => {
  // Worked out when the step opens, after module picks.
  if (STEPS[step.value].id !== 'ready') return []
  const fields = hotkeyFields(AppConfig()).filter(f => !f.off && fieldKey(f))
  const out: Array<{ key: string, label: string }> = [{ key: AppConfig().overlayKey, label: 'Open or close the overlay' }]
  const pc = fields.find(f => f.id === 'pc') ?? fields.find(f => f.id === 'pc-locked')
  if (pc) out.push({ key: fieldKey(pc)!, label: 'Price check the item under your cursor' })
  // Then the toolkit's own keys (fields of a placed widget: "<wmId>-…").
  for (const f of fields) {
    if (out.length >= 10) break
    if (!/^\d/.test(f.id)) continue
    out.push({ key: fieldKey(f)!, label: f.label })
  }
  return out
})

// ── Flow ───────────────────────────────────────────────
let saving: Promise<void> = Promise.resolve()
function persist (): Promise<void> {
  const run = saving.then(saveMerged)
  saving = run.then(() => { saveError.value = '' }, (e: unknown) => {
    saveError.value = e instanceof Error ? e.message : String(e)
    console.warn('[setup] save failed', e)
  })
  return run
}

async function saveMerged () {
  const mineText = JSON.stringify(AppConfig())
  // Nothing changed here since the last save (or since another window's).
  if (mineText === base) return
  const mine = JSON.parse(mineText) as Config
  const since = base
  // The overlay saves what it holds first, then the file is read.
  const text = await hostRequest('config-fresh', { waitMs: 3000 }, 15_000)
  const onDisk = upgradedConfig(text)
  // A file that's there but can't be brought to today's shape is never
  // written over with this window's copy.
  if (text && !onDisk) throw new Error("the settings file couldn't be read")
  if (onDisk) {
    ensureWokeConfig(onDisk)
    let next = mergeConfigs(mine, JSON.parse(since) as Config, onDisk)
    // Another window's save swapped this window's settings meanwhile (base
    // moved): only clicks made after that swap are added again. Otherwise,
    // clicks made while the file was on its way.
    const ref = base !== since ? base : mineText
    const now = JSON.stringify(AppConfig())
    if (now !== ref) next = mergeConfigs(JSON.parse(now) as Config, JSON.parse(ref) as Config, next)
    updateConfig(next)
  }
  saveConfig()
  // Hotkeys and game files are the running app's: not from a setup for the other game.
  if (game === appGame.value) pushHostConfig()
  base = JSON.stringify(AppConfig())
}

function go (i: number) {
  persist()
  step.value = Math.max(0, Math.min(STEPS.length - 1, i))
}

async function finish () {
  finishing.value = true
  const woke = ensureWokeConfig(AppConfig()).woke
  // Only the first Finish: "Run setup again" isn't a first run.
  if (!woke.setupDone) startWelcome(woke)
  woke.setupDone = true
  // A fresh config is already in today's shape: no woke fix-up is due on it.
  woke.version ??= WOKE_CONFIG_VERSION
  try {
    await persist()
  } catch {
    // Kept open: closing now would lose the picks. The error shows by Finish.
    finishing.value = false
    return
  }
  try {
    await hostRequest('setup-finish', { game })
  } catch {
    window.close()
  }
}
</script>

<style module>
.wizard {
  position: fixed;
  inset: 0;
  display: grid;
  grid-template-columns: 200px 1fr;
  background: var(--w-panel-2);
  color: var(--w-fg);
  font-family: var(--w-body);
  font-size: var(--w-fs-md);
}
.rail {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 16px 10px;
  background: var(--w-panel);
  border-right: 1px solid var(--w-line);
}
.brand { display: flex; gap: 10px; align-items: center; padding: 0 6px 16px; }
.logo { width: 32px; height: 32px; }
.name { white-space: nowrap; font-family: var(--w-head); font-size: var(--w-fs-lg); color: var(--w-accent); letter-spacing: var(--w-head-track); }
.stepBtn {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 6px 10px;
  border-radius: var(--w-radius-sm);
  color: var(--w-dim);
  text-align: left;
}
.stepBtn:hover { color: var(--w-fg); }
.on { background: var(--w-accent-soft); color: var(--w-fg); }
.done { color: var(--w-up); }
.n { width: 16px; font-family: var(--w-num); font-size: var(--w-fs-xs); text-align: center; }
.body { display: flex; flex-direction: column; min-width: 0; min-height: 0; }
.page {
  flex: 1;
  overflow-y: auto;
  padding: 22px 26px;
  display: flex;
  flex-direction: column;
  gap: 12px;
}
.pageFlush { padding: 0 0 12px; gap: 0; }
.pad { padding: 22px 26px 0; display: flex; flex-direction: column; gap: 8px; }
.page p { max-width: 62ch; }
.h { font-family: var(--w-head); font-size: var(--w-fs-xl); color: var(--w-fg); letter-spacing: var(--w-head-track); }
.h2 { font-family: var(--w-head); font-size: var(--w-fs-lg); color: var(--w-fg); margin-top: 10px; }
.note {
  display: flex; flex-wrap: wrap; gap: 8px; align-items: center;
  padding: 8px 10px;
  border: 1px solid var(--w-line);
  border-radius: var(--w-radius-sm);
  background: var(--w-panel);
}
.rec { margin-left: 6px; font-size: var(--w-fs-caps); letter-spacing: 0.06em; text-transform: var(--w-caps-case); color: var(--w-accent); font-family: var(--w-caps-face); }
.list { display: flex; flex-direction: column; border: 1px solid var(--w-line); border-radius: var(--w-radius-sm); overflow: hidden; }
.opt, .toggle {
  display: flex;
  gap: 10px;
  align-items: center;
  padding: 8px 12px;
  border-top: 1px solid var(--w-line-soft);
  cursor: pointer;
}
.opt:first-child, .toggle:first-child { border-top: 0; }
.opt input { accent-color: var(--w-accent); flex: none; }
.optOn { background: var(--w-accent-soft); }
.toggle { justify-content: space-between; cursor: default; }
.chips { display: flex; flex-wrap: wrap; gap: 8px; }
.chip { padding: 3px 12px; border-radius: var(--w-r-pill); border: 1px solid var(--w-line); color: var(--w-dim); }
.chip:hover { color: var(--w-fg); }
.chipOn { border-color: var(--w-accent); color: var(--w-accent); background: var(--w-accent-soft); }
/* The game look: the steps read like the Options window's list, the open one lit
   with the game's copper arrow; lists and notes sit in bag slots; choices are
   the game's button plates. Floor, rule and slots are poe-content.css's. */
:global([data-woke-art]) .wizard { background-color: #0a0807; }
:global([data-woke-art]) .rail { background: none; }
:global([data-woke-art]) .name { font-family: var(--w-label); color: #e3c48d; }
:global([data-woke-art]) .stepBtn {
  position: relative; padding: 6px 10px 6px 30px; border-radius: 0;
  font-family: Fontin, Georgia, serif; font-size: var(--w-fs-lg); color: #ab774c;
}
:global([data-woke-art]) .stepBtn:hover { color: #e7d3a8; }
:global([data-woke-art]) .on { background: none; color: #fff3d6; }
:global([data-woke-art]) .on::before {
  content: ""; position: absolute; left: 6px; top: 50%; width: 18px; height: 13px; margin-top: -6px;
  background: var(--art-marker) center / contain no-repeat;
}
:global([data-woke-art]) .done { color: #8f9a6a; }
:global([data-woke-art]) .h { font-family: var(--w-label); font-size: calc(var(--w-fs-xl) * 1.2); color: #e3c48d; }
:global([data-woke-art]) .h2 { font-family: var(--w-label); color: #e3c48d; }
:global([data-woke-art]) :is(.list, .note) {
  border: 1px solid var(--w-slot-edge); border-radius: 0; background: rgba(0, 0, 0, 0.55);
  box-shadow: inset 0 0 0 1px #000, inset 0 2px 6px #000, inset 0 0 16px rgba(0, 0, 0, 0.9), 0 1px 0 rgba(255, 235, 200, 0.06);
}
:global([data-woke-art]) .optOn { background: none; box-shadow: inset 0 0 0 1px #a8834c, inset 0 0 14px rgba(168, 131, 76, 0.35); }
:global([data-woke-art]) :is(.opt, .toggle) { border-top-color: rgba(61, 49, 33, 0.6); }
:global([data-woke-art]) .chip {
  border: solid transparent; border-width: 0 var(--w-btn-end); border-image: var(--art-button) 0 var(--w-btn-slice) fill / 0 var(--w-btn-end) stretch; border-radius: 0; min-height: 28px;
  padding: 0 10px; color: #a38d6d; filter: brightness(0.8);
}
:global([data-woke-art]) .chip:hover { color: #fff3d6; filter: none; border-image-source: var(--art-button-hover); }
:global([data-woke-art]) .chipOn { background: none; color: #fff3d6; filter: none; border-image-source: var(--art-button-hover); }
:global([data-woke-art]) .rec { color: #e3c48d; }
:global([data-woke-art]) .foot { background: none; border-top: 0; box-shadow: 0 -6px 10px -6px #000; position: relative; }
.keys { display: grid; grid-template-columns: max-content 1fr; gap: 8px 14px; align-items: center; }
.foot {
  display: flex;
  gap: 8px;
  align-items: center;
  padding: 10px 16px;
  border-top: 1px solid var(--w-line);
  background: var(--w-panel);
}
</style>
