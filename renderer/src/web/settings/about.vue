<template>
  <div class="p-2 flex flex-col h-full items-center">
    <div class="flex flex-col items-center p-2 mb-4">
      <img class="w-12 h-12" :src="markUrl" alt="">
      <p class="text-base">Woke PoE Trade</p>
      <p class="">{{ t('app.version', [version]) }}</p>
      <p class="text-gray-500">Built on <a class="border-b" href="https://github.com/SnosMe/awakened-poe-trade" target="_blank">Awakened PoE Trade</a> by SnosMe</p>
      <p class="text-gray-500">Unofficial fan project, not affiliated with or endorsed by Grinding Gear Games</p>
      <div class="flex gap-2">
        <a class="border-b" href="https://github.com/guybnd/woke-poe-trade/releases" target="_blank">{{ t('app.release_notes') }}</a>
        <a class="border-b" href="#" @click.prevent="openReportDialog()">{{ t('app.report_bug') }}</a>
        <a class="border-b" :href="DISCORD_URL" target="_blank">Join the Discord</a>
        <a class="border-b" href="#" @click.prevent="openCrashFolder()">Crash reports folder</a>
      </div>
    </div>
    <!-- woke: the version's updates live on Install & updates (one place, settings polish pick A). -->
    <button type="button" class="btn" data-updates-link @click="emit('open', 'install')">Updates <i class="fas fa-arrow-right" /></button>
    <div class="text-center mt-auto py-8">
      <p>{{ t('app.contact_me') }} <br><span class="font-sans text-gray-500 select-all">@whec</span></p>
      <ul class="flex justify-center gap-4">
        <li><img class="rounded inline" src="/images/dc_reddit.png"> <a class="border-b" href="https://discord.gg/pathofexile" target="_blank">r/pathofexile</a></li>
      </ul>
    </div>
  </div>
</template>

<script lang="ts">
import { defineComponent, computed } from 'vue'
import { useI18n } from '@/web/i18n'
import { Host } from '@/web/background/IPC'
import { openReportDialog, openCrashFolder, DISCORD_URL } from '@/web/woke/app/report'
import { AppConfig } from '@/web/Config'
import { appIconUrl } from '@/web/woke/ui/app-icon'

export default defineComponent({
  name: 'settings.about',
  inheritAttrs: false,
  emits: ['open'],
  setup (_props, { emit }) {
    const { t } = useI18n()

    return {
      t,
      emit,
      version: Host.version,
      markUrl: computed(() => appIconUrl(AppConfig().appIcon)),
      openReportDialog,
      DISCORD_URL,
      openCrashFolder
    }
  }
})
</script>
