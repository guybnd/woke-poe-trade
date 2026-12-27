<template>
  <div :class="$style.page">
    <settings-about :config="config" @open="emit('open', $event)" />
    <w-setting-section title="Support Woke PoE Trade">
      <w-setting-row label="Leave a tip" hint="Woke PoE Trade is free. If it helps you, you can leave a tip. Opens in your browser.">
        <w-button size="sm" icon="fas fa-heart" @click="openKofi()">Tip on Ko-fi</w-button>
      </w-setting-row>
      <w-setting-row label="Discord" hint="Ask questions and share ideas with other players. Opens in your browser.">
        <w-button size="sm" icon="fab fa-discord" @click="openDiscord()">Join the Discord</w-button>
      </w-setting-row>
    </w-setting-section>
  </div>
</template>

<script setup lang="ts">
import type { Config } from '@/web/Config'
import SettingsAbout from '@/web/settings/about.vue'
import { openDiscord, openKofi } from '../app/report'
import { WButton, WSettingRow, WSettingSection } from '../ui'

defineProps<{ config: Config }>()
const emit = defineEmits<{ (e: 'open', page: string): void }>()
</script>

<style module>
.page { display: flex; flex-direction: column; gap: var(--w-s5); }
</style>
