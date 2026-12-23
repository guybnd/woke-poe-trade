<template>
  <!-- woke: every message here is a one-line banner in the game look (Guy's
       pick 6 A, 2026-12-20): amber for a notice, red for a failure. -->
  <WBanner v-if="updateInfo" tone="warn" :class="$style.banner" data-testid="update-notice">
    {{ updateInfo.str1 }} <span :class="$style.dim">{{ updateInfo.str2 }}</span>
  </WBanner>
  <WBanner v-if="offer" tone="warn" :class="$style.banner" data-testid="new-league-offer">
    {{ offer }} is open.
    <template #actions>
      <WButton size="sm" @click="leagues.settleOffer(true)">Price in {{ offer }}</WButton>
      <WButton size="sm" @click="leagues.settleOffer(false)">Stay in {{ leagues.selectedId.value }}</WButton>
    </template>
  </WBanner>
  <!-- woke: with last launch's list there is a league to price in, and a failed read retries by itself. -->
  <WBanner v-if="leagues.isLoading.value && !leagues.list.value.length" tone="info" :class="$style.banner" data-testid="leagues-loading">
    {{ t('app.leagues_loading') }}</WBanner>
  <WBanner v-else-if="leagues.error.value && !leagues.list.value.length" tone="error" :class="$style.banner" data-testid="league-list-failed">
    <b :class="$style.name">{{ t('app.leagues_failed') }}</b> <span :class="$style.dim">{{ t('app.leagues_failed_help') }}</span>
    <template #actions>
      <WButton size="sm" @click="leagues.load()">{{ t('Retry') }}</WButton>
      <WButton size="sm" @click="openCaptcha">{{ t('Browser') }}</WButton>
    </template>
  </WBanner>
  <WBanner v-else-if="leagues.error.value" tone="error" :class="$style.banner" data-testid="league-list-stale">
    Couldn't read the league list. Using last launch's.
    <template #actions>
      <WButton size="sm" @click="leagues.load()">{{ t('Retry') }}</WButton>
      <WButton size="sm" @click="openCaptcha">{{ t('Browser') }}</WButton>
    </template>
  </WBanner>
</template>

<script setup lang="ts">
import { computed, inject } from 'vue'
import { useI18n } from '@/web/i18n'
import { useLeagues } from '@/web/background/Leagues'
import { Host } from '@/web/background/IPC'
import { poeWebApi } from '@/web/Config'

import WBanner from '@/web/woke/ui/WBanner.vue'
import WButton from '@/web/woke/ui/WButton.vue'

const showBrowser = inject<(url: string) => void>('builtin-browser')!

const { t } = useI18n()

const updateInfo = computed(() => {
  const rawInfo = Host.updateInfo.value
  switch (rawInfo.state) {
    case 'update-downloaded':
      return { str1: t('updates.available', [rawInfo.version]), str2: t(rawInfo.whenClosed ? 'updates.installed_when_closed' : 'updates.installed_on_exit') }
    case 'update-available':
      return (rawInfo.noDownloadReason)
        ? { str1: t('updates.available', [rawInfo.version]), str2: (rawInfo.noDownloadReason === 'not-supported') ? t('updates.download_manually') : t('updates.download_disabled') }
        : null
    default:
      return null
  }
})

const leagues = useLeagues()
// Gone once the league is picked some other way, such as in Settings.
const offer = computed(() => {
  const id = leagues.offer.value
  return id && id !== leagues.selectedId.value ? id : null
})

function openCaptcha () {
  showBrowser(`https://${poeWebApi()}/api/leagues?type=main&realm=pc`)
}
</script>

<style module>
.banner { margin: var(--w-s2) var(--w-s4) 0; border-radius: var(--w-r-sm); }
.name { font-weight: 600; }
.dim { color: var(--w-dim); }
</style>
