<template>
  <Widget :config="config" move-handles="corners" :inline-edit="false">
    <DockItem :menu="dockMenu" id="challenges" title="Challenges" :show="config.dockIcon === true"
      :badge="summaryFresh ? config.summary!.done : null" :wm-id="config.wmId" card-width="20rem">
      <template #card>
        <div v-if="config.summary && !summaryFresh" :class="$style.cardHead" title="A new league started: open the guide to see its challenges" data-challenges-new-league>
          <span :class="$style.cardKey">{{ newLeague }}</span><WChip>0</WChip>
        </div>
        <div v-else-if="config.summary" style="padding-bottom: 4px;">
          <div :class="$style.cardHead">
            <span :class="$style.cardKey">Next</span>
            <WChip v-if="config.lastSynced" :title="`Synced from your profile ${agoPhrase(config.lastSynced)}. The list is from when you last opened the guide.`">
              <i class="fas fa-sync-alt" /> {{ agoPhrase(config.lastSynced) }}
            </WChip>
          </div>
          <div v-for="c in config.summary.next" :key="c.n" :class="[$style.cardRow, { [$style.started]: partDone(c) != null }]">
            <span :class="$style.tick"><i class="far fa-circle" /></span>
            <span class="w-trunc flex-1">{{ c.n }} {{ c.name }}</span>
            <span v-if="c.need != null" class="w-num text-xs" :class="partDone(c) != null ? $style.countOn : 'w-dim'">{{ c.have }}/{{ c.need }}</span>
            <i v-if="partDone(c) != null" :class="$style.part" :style="{ width: `${partDone(c)! * 100}%` }" />
          </div>
          <div v-if="!config.summary.next.length" style="padding: 2px var(--w-pad);">All {{ config.summary.total }} done.</div>
        </div>
        <div v-else class="w-dim text-xs" style="padding: 6px var(--w-pad);">Open the guide once to see your next challenges.</div>
      </template>
    </DockItem>
    <WPanel size-key="guide" :title="config.wmTitle || 'Challenges'" :scroll="false" max-height="none"
      width="70vw" height="85vh" :hotkey="config.hotkey" :busy="syncing">
      <template #actions>
        <span v-if="rows.length" :class="$style.progress" class="mr-1" data-challenges-progress>
          <span class="w-num text-xs">{{ summary.done }}</span>
          <span :class="$style.pbar" :title="`${summary.done} of ${summary.total} done`">
            <i :class="$style.pfill" :style="{ width: `${summary.done / summary.total * 100}%` }" />
            <b v-for="n in notches" :key="n" :class="[$style.notch, { [$style.notchOn]: summary.done >= n }]"
              :style="{ left: `${n / summary.total * 100}%` }" :title="rewardTip(n, summary.done)" />
          </span>
          <span class="w-num w-faint text-xs">{{ summary.total }}</span>
        </span>
        <button class="w-icon-btn mr-1" :disabled="syncing" :title="syncTitle" @click="sync"><i class="fas fa-sync-alt" /></button>
        <button class="w-icon-btn" title="Open in your browser" @click="openExternal"><i class="fas fa-external-link-alt" /></button>
      </template>
      <template v-if="problem" #banner>
        <WBanner tone="warn" :title="problemTitle" data-challenges-problem>{{ problem }}
          <template v-if="problemKind !== 'account'" #actions>
            <WButton size="sm" icon="fas fa-redo" :disabled="syncing" @click="sync">Try again</WButton>
            <button v-if="problemKind === 'private'" class="w-icon-btn" title="Open your privacy settings on pathofexile.com" @click="openPrivacy">
              <i class="fas fa-external-link-alt" />
            </button>
          </template>
        </WBanner>
      </template>
      <div class="flex w-full h-full min-h-0">
        <div :class="$style.list" class="pointer-events-auto">
          <div :class="$style.filter">
            <WField v-model="filter" placeholder="Filter challenges" />
            <WChip clickable :active="hideDone" :aria-pressed="hideDone" :title="hideDone ? 'Show finished' : 'Hide finished'" data-challenges-hide-done @click="hideDone = !hideDone">
              <i class="fas fa-check" /> Done {{ summary.done }}
            </WChip>
          </div>
          <div class="w-scroll flex-1 min-h-0">
            <div v-for="r in shown" :key="r.n"
              :class="[$style.row, { [$style.done]: r.done, [$style.at]: at === r.anchor, [$style.next]: r === nextRow, [$style.started]: partDone(r) != null }]"
              :title="r === nextRow ? 'Next challenge' : undefined" :data-challenge-next="r === nextRow ? '' : undefined" @click="goTo(r.anchor)">
              <button :class="$style.tick" :title="r.done ? 'Mark as not done' : 'Mark as done'" @click.stop="toggle(r.n)">
                <span v-if="r === nextRow" :class="$style.diamond" aria-hidden="true" />
                <i v-else :class="r.done ? 'fas fa-check' : 'far fa-circle'" />
              </button>
              <span class="w-trunc flex-1">{{ r.n }} {{ r.name }}</span>
              <span v-if="r.need != null && !r.done" class="w-num text-xs" :class="partDone(r) != null ? $style.countOn : 'w-dim'">{{ r.have }}/{{ r.need }}</span>
              <i v-if="partDone(r) != null" :class="$style.part" :style="{ width: `${partDone(r)! * 100}%` }" />
            </div>
            <WSkeleton v-if="!rows.length" :rows="8" :value="false" />
            <WNoMatch v-else-if="!shown.length && filterMisses" :query="filter" @clear="filter = ''" />
            <div v-else-if="!shown.length" class="w-dim text-xs" style="padding: 6px var(--w-pad);">{{ hideDone ? 'The matches are done (hidden).' : 'No challenges match.' }}</div>
          </div>
          <div class="w-dim text-xs" :class="$style.credit">Guide by CraniumCarnage</div>
        </div>
        <webview v-if="started" ref="guideEl" :src="url" class="pointer-events-auto flex-1 h-full flex" />
      </div>
      <!-- Reads the profile page; only exists during a sync. It has to be
           rendered to load, so it's a 1px speck rather than hidden. -->
      <webview v-if="syncing" ref="profileEl" :src="profileSrc" :class="$style.reader" />
    </WPanel>
  </Widget>
</template>

<script lang="ts">
import { widgetChallengesSpec } from '../widget-specs'
import type { ChallengesWidget } from './widget'

export default { widget: widgetChallengesSpec }
</script>

<script setup lang="ts">
import { popupAnchor } from '../ui/window-anchor'
import { computed, inject, nextTick, onUnmounted, shallowRef, watch } from 'vue'
import { Host, MainProcess } from '@/web/background/IPC'
import { AppConfig } from '@/web/Config'
import { useLeagues } from '@/web/background/Leagues'
import type { WidgetManager } from '@/web/overlay/interfaces'
import Widget from '@/web/overlay/Widget.vue'
import WNoMatch from '../ui/WNoMatch.vue'
import { WBanner, WButton, WChip, WField, WPanel, WSkeleton } from '../ui'
import { agoPhrase, formatTimeOfDay } from '../ui/format'
import DockItem from '../dock/DockItem.vue'
import type { DockMenuAction } from '../dock/dock'
import { hideWhilePlaying, showWithOverlay, tickWhile } from '../dock/dock'
import {
  READ_GUIDE_JS, READ_PROFILE_JS, guideSkinCss, guideUrl, matchesFilter, mergeProgress, parseHotkeyTarget, partDone,
  profileUrl, readProfile, rewardNotches, rewardTip, scrollToJs, summarize, tickJs, toggleTickJs
} from './widget'
import type { GuideRow, ProfilePage, ProfileRow } from './widget'

const props = defineProps<{
  config: ChallengesWidget
}>()

type WebviewEl = HTMLElement & {
  executeJavaScript: (code: string) => Promise<unknown>
  insertCSS: (css: string) => Promise<string>
}

const RESYNC_MS = 5 * 60 * 1000

const wm = inject<WidgetManager>('wm')!

if (props.config.wmFlags[0] === 'uninitialized') {
  props.config.wmFlags = ['invisible-on-blur']
  props.config.wmTitle = 'Challenges'
  props.config.anchor = popupAnchor()
  props.config.url = ''
  props.config.hotkey = null
  props.config.dockIcon = false
  props.config.summary = null
  props.config.lastSynced = null
  wm.show(props.config.wmId)
}
hideWhilePlaying(props.config)

const url = computed(() => guideUrl(props.config.url))
const guideEl = shallowRef<WebviewEl | null>(null)
const profileEl = shallowRef<WebviewEl | null>(null)
const started = shallowRef(false)
const guide = shallowRef<GuideRow[]>([])
const profile = shallowRef<ProfileRow[] | null>(null)
const syncing = shallowRef(false)
const profileSrc = shallowRef('')
const problem = shallowRef<string | null>(null)
// Which problem: all but a missing account name get Try again; a private
// profile also gets the way to its privacy settings.
type ProblemKind = 'account' | 'not-found' | 'private' | 'failed' | 'mismatch'
const problemKind = shallowRef<ProblemKind | null>(null)
const problemTitle = shallowRef<string | undefined>(undefined)
function setProblem (kind: ProblemKind | null, text: string | null = null, title?: string) {
  problemKind.value = kind
  problem.value = text
  problemTitle.value = title
}
const NO_ACCOUNT = 'Set your account name in Settings under Challenge guide to sync. Manual ticks still work.'
const PRIVACY_URL = 'https://www.pathofexile.com/my-account/privacy'
const filter = shallowRef('')
const hideDone = shallowRef(false)
const at = shallowRef<string | null>(null)
let ticksPending = false

const merged = computed(() => mergeProgress(guide.value, profile.value))
const rows = computed(() => merged.value.rows)
const summary = computed(() => summarize(rows.value))
// The next challenge leads the list, lit; a click on it goes there in the guide.
const nextRow = computed(() => rows.value.find(r => !r.done) ?? null)
const shown = computed(() => {
  const list = rows.value.filter(r => matchesFilter(r, filter.value) && !(hideDone.value && r.done))
  const next = nextRow.value
  const i = next ? list.indexOf(next) : -1
  return i > 0 ? [next!, ...list.slice(0, i), ...list.slice(i + 1)] : list
})
const notches = computed(() => rewardNotches(summary.value.total))
// The filter itself finds nothing (not just done ones hidden): the no-match line.
const filterMisses = computed(() => !!filter.value.trim() && !rows.value.some(r => matchesFilter(r, filter.value)))
const syncTitle = computed(() => {
  const when = props.config.lastSynced
  return when ? `Sync from your profile (last ${formatTimeOfDay(when)})` : 'Sync from your profile'
})

const onScreen = computed(() => props.config.wmWants === 'show' && wm.active.value)

// The site's look stays out; its content and tick buttons stay in.
function onGuideLoaded () {
  const el = guideEl.value
  if (!el) return
  const bg = getComputedStyle(el).getPropertyValue('--w-panel-2-base').trim() || '#1d1a16'
  el.insertCSS(guideSkinCss(bg)).catch(() => {})
}
watch(guideEl, (el, old) => {
  old?.removeEventListener('did-stop-loading', onGuideLoaded)
  el?.addEventListener('did-stop-loading', onGuideLoaded)
})

// Ticks can change on the page too, so keep reading while it's on screen.
async function readGuide () {
  const el = guideEl.value
  if (!el) return
  try {
    const read = await el.executeJavaScript(READ_GUIDE_JS) as GuideRow[]
    if (JSON.stringify(read) !== JSON.stringify(guide.value)) guide.value = read
    // Read in this league now: its count is this league's.
    if (read.length && props.config.summaryLeague !== leagues.selectedId.value) props.config.summaryLeague = leagues.selectedId.value ?? null
  } catch { /* Not ready yet. */ }
  applyTicks()
}
const stopReading = tickWhile(() => onScreen.value && started.value, () => { readGuide() }, 1500)

// Once per sync, so unticking something the game calls done sticks until the next one.
function applyTicks () {
  const el = guideEl.value
  if (!ticksPending || !el || !guide.value.length) return
  ticksPending = false
  if (profile.value && !merged.value.matched) {
    setProblem('mismatch', "Your profile's challenges don't match this guide. It may be for another league.")
    return
  }
  for (const n of merged.value.toTick) el.executeJavaScript(tickJs(n)).catch(() => {})
}

watch(summary, (s) => {
  if (guide.value.length && JSON.stringify(s) !== JSON.stringify(props.config.summary)) props.config.summary = s
})

// The dock count belongs to the challenge league it was read in. Hardcore,
// SSF and Ruthless share their league's challenges; Standard and private
// leagues say nothing about which league it is.
const leagues = useLeagues()
function challengeLeague (id: string | undefined | null): string | null {
  if (!id || /^Standard$|\(PL\d+\)/i.test(id) || /^(Hardcore|SSF Standard|SSF Hardcore|Ruthless)$/i.test(id)) return null
  return id.replace(/^(Hardcore |HC |SSF |Ruthless )+/i, '').trim() || null
}
// A new league's name for the icon's card, before the guide is opened in it.
const newLeague = computed(() => challengeLeague(leagues.selectedId.value) ?? leagues.selectedId.value ?? 'New league')
const summaryFresh = computed(() => {
  if (!props.config.summary) return false
  const was = challengeLeague(props.config.summaryLeague)
  const now = challengeLeague(leagues.selectedId.value)
  return !was || !now || was === now
})

const wait = (ms: number) => new Promise(resolve => setTimeout(resolve, ms))

async function sync () {
  if (syncing.value || !Host.isElectron) return
  const account = AppConfig().accountName.trim()
  if (!account) {
    setProblem('account', NO_ACCOUNT)
    return
  }
  setProblem(null)
  profileSrc.value = profileUrl(account)
  syncing.value = true
  try {
    await nextTick()
    const result = await readProfilePage()
    if (result === 'not-found') setProblem('not-found', `No profile found for ${account}. Check the account name in Settings.`)
    else if (result === 'private') setProblem('private', 'Profile challenges may be private', 'No challenges visible on your profile. It may be private: public profiles are needed to sync.')
    else if (result === 'failed') setProblem('failed', "Couldn't read your profile")
    else {
      profile.value = result
      props.config.lastSynced = Date.now()
      ticksPending = true
      applyTicks()
    }
  } finally {
    syncing.value = false
  }
}

async function readProfilePage (): Promise<ProfileRow[] | 'not-found' | 'private' | 'failed'> {
  let empty = 0
  for (let i = 0; i < 20; i++) {
    await wait(1000)
    const el = profileEl.value
    if (!el) return 'failed'
    let page: ProfilePage
    try {
      page = await el.executeJavaScript(READ_PROFILE_JS) as ProfilePage
    } catch { continue }
    const read = readProfile(page, ++empty)
    if (read === 'ok') return page.rows
    if (read !== 'waiting') return read
  }
  return 'failed'
}

// Opening starts the page, and syncs when the last sync is getting old.
watch(onScreen, (yes) => {
  if (!yes) return
  started.value = true
  const last = props.config.lastSynced ?? 0
  if (!profile.value || Date.now() - last > RESYNC_MS) {
    if (AppConfig().accountName.trim()) sync()
    else setProblem('account', NO_ACCOUNT)
  }
}, { immediate: true })

function goTo (anchor: string) {
  if (!anchor) return
  at.value = anchor
  guideEl.value?.executeJavaScript(scrollToJs(anchor)).catch(() => {})
}

function toggle (n: number) {
  guideEl.value?.executeJavaScript(toggleTickJs(n))
    .then(() => readGuide())
    .catch(() => {})
}

function openPrivacy () {
  window.open(PRIVACY_URL)
}

function openExternal () {
  window.open(url.value)
}

function focusGame () {
  if (Host.isElectron) Host.sendEvent({ name: 'OVERLAY->MAIN::focus-game', payload: undefined })
}

function close () {
  wm.hide(props.config.wmId)
}

const hotkeys = MainProcess.onEvent('MAIN->CLIENT::widget-action', (e) => {
  if (parseHotkeyTarget(e.target) !== props.config.wmId) return
  if (!Host.isElectron) {
    openExternal()
    return
  }
  // The hotkey also gives the overlay focus. Pressed again, it returns to the game.
  if (onScreen.value) {
    close()
    focusGame()
    return
  }
  wm.show(props.config.wmId)
  wm.bringToTop(props.config.wmId)
})
onUnmounted(() => {
  hotkeys.abort()
  stopReading()
})

// The icon's right-click menu.
const dockMenu = computed<DockMenuAction[]>(() => [
  {
    label: 'Sync from your profile',
    icon: 'fas fa-sync-alt',
    disabled: syncing.value,
    action: () => {
      showWithOverlay(wm, props.config.wmId)
      nextTick(() => { sync().catch(() => {}) })
    }
  },
  { label: 'Open in your browser', icon: 'fas fa-external-link-alt', action: openExternal }
])
</script>

<style module>
.list {
  width: 17rem; flex: none; display: flex; flex-direction: column; min-height: 0;
  border-right: 1px solid var(--w-line);
}
.filter { display: flex; align-items: center; gap: 4px; padding: 6px; }
.filter > :first-child { flex: 1; min-width: 0; }
.row { display: flex; align-items: center; gap: 6px; padding: 2px 8px 2px 6px; cursor: pointer; }
.row:hover { background: var(--w-panel-3); }
.at { background: var(--w-accent-soft); }
.next { background: var(--w-accent-soft); box-shadow: inset 2px 0 0 var(--w-accent); }
.diamond { display: inline-block; width: 7px; height: 7px; transform: rotate(45deg); background: var(--w-accent); }
.row, .cardRow { position: relative; }
.started { padding-bottom: 6px; }
.part { position: absolute; left: 6px; bottom: 1px; height: 3px; max-width: calc(100% - 14px); border-radius: 2px; background: var(--w-accent); }
.countOn { color: var(--w-fg); }
.cardHead { display: flex; align-items: center; justify-content: space-between; gap: 6px; padding: 6px var(--w-pad) 4px; }
.cardKey { color: var(--w-dim); font-size: var(--w-fs-sm); }
.cardRow { display: flex; align-items: center; gap: 6px; padding: 2px var(--w-pad) 2px 6px; }
.progress { display: inline-flex; align-items: center; gap: 6px; white-space: nowrap; }
.pbar { position: relative; width: 6rem; height: 4px; border-radius: 2px; background: var(--w-panel-3); }
.pfill { position: absolute; left: 0; top: 0; bottom: 0; border-radius: 2px; background: var(--w-accent); }
.notch { position: absolute; top: -4px; width: 7px; height: 12px; margin-left: -3px; cursor: default; }
.notch::after { content: ''; position: absolute; left: 3px; top: 2px; width: 1px; height: 8px; background: var(--w-faint); }
.notchOn::after { background: var(--w-panel-2); }
.done { color: var(--w-dim); }
.tick { width: 1.2rem; flex: none; color: var(--w-dim); font-size: .8em; }
.done .tick { color: var(--w-accent); }
.credit { padding: 4px 8px; }
.reader { position: absolute; left: 0; bottom: 0; width: 1px; height: 1px; opacity: 0; pointer-events: none; }
</style>
