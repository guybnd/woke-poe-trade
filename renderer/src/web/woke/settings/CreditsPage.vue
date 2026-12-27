<template>
  <div :class="$style.page">
    <div :class="$style.thanks">
      <img src="/images/peepoLove2x.webp" alt="" :class="$style.peepo">
      <div>
        <div :class="$style.thanksTitle">Thank you, exiles</div>
        <p :class="$style.thanksText">
          Path of Exile has one of the most generous communities in gaming. The people below build tools,
          run sites, dig through game data and write guides on their own time, mostly for free, and this
          toolkit stands on their work. If one of these projects helps you, go tell them, star the repo or
          support them. Stay sane, exile.
        </p>
      </div>
    </div>
    <w-setting-section v-for="g in groups" :key="g.id" :title="g.title">
      <div v-for="c in g.credits" :key="c.name" :class="$style.row" :data-setting="c.name">
        <div :class="$style.text">
          <a :href="c.url" target="_blank" class="w-accent hover:underline">{{ c.name }}</a>
          <div class="w-dim" :class="$style.use">{{ c.use }}</div>
        </div>
        <span v-if="c.license" :class="$style.license">{{ c.license }}</span>
      </div>
    </w-setting-section>
    <w-setting-section title="Licence texts" data-setting="Licence texts">
      <p class="w-dim" :class="$style.note">
        The full licence of every project above and of every package inside the app. It is also
        THIRD_PARTY_NOTICES.txt in the install folder.
      </p>
      <div v-if="notices === null" :class="$style.noticeBar">
        <w-button size="sm" icon="fas fa-scroll" :disabled="loading" @click="loadNotices">{{ loading ? 'Loading…' : 'Show licence texts' }}</w-button>
        <span v-if="noticeError" class="w-dim" :class="$style.note">{{ noticeError }}</span>
      </div>
      <pre v-else :class="$style.notices">{{ notices }}</pre>
    </w-setting-section>
    <p class="w-dim" :class="$style.note">
      Woke PoE Trade is an unofficial fan project, not affiliated with or endorsed by Grinding Gear Games.
    </p>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import type { Config } from '@/web/Config'
import { WButton, WSettingSection } from '../ui'
import { creditGroups } from './credits'
import { inNativeApp } from '../shared/native'

defineProps<{ config: Config }>()

const groups = creditGroups(inNativeApp())

// THIRD_PARTY_NOTICES.txt is written at packaging time (main/build/notices.mjs),
// so a dev build has none.
const notices = ref<string | null>(null)
const loading = ref(false)
const noticeError = ref('')
async function loadNotices () {
  loading.value = true
  noticeError.value = ''
  try {
    const res = await fetch(`${import.meta.env.BASE_URL}THIRD_PARTY_NOTICES.txt`)
    const text = res.ok ? await res.text() : ''
    if (!text.includes('third-party notices')) throw new Error('missing')
    notices.value = text
  } catch {
    noticeError.value = 'Only the installed app has them.'
  } finally {
    loading.value = false
  }
}
</script>

<style module>
.page { display: flex; flex-direction: column; gap: var(--w-s5); }
.thanks {
  display: flex; align-items: center; gap: var(--w-s3); padding: var(--w-s3);
  background: var(--w-accent-soft); border: 1px solid var(--w-line); border-radius: var(--w-r-md);
}
.peepo { width: 40px; height: 40px; flex: none; }
.thanksTitle { font-family: var(--w-head); font-size: var(--w-fs-lg); color: var(--w-accent); letter-spacing: var(--w-head-track); }
.thanksText { font-size: var(--w-fs-md); line-height: 1.5; padding-top: var(--w-s1); }
.row { display: flex; align-items: center; gap: var(--w-s3); padding: var(--w-s2) 0; border-bottom: 1px solid var(--w-line); }
.text { flex: 1; min-width: 0; }
.use { font-size: var(--w-fs-sm); line-height: 1.4; padding-top: 2px; }
.license {
  flex: none; font-size: var(--w-fs-xs); line-height: calc(18px * var(--w-text-scale, 1)); padding: 0 var(--w-s2); color: var(--w-dim);
  border: 1px solid var(--w-line); border-radius: var(--w-r-pill);
}
.note { font-size: var(--w-fs-sm); line-height: 1.5; }
.noticeBar { display: flex; align-items: center; gap: var(--w-s3); flex-wrap: wrap; padding-top: var(--w-s2); }
.notices {
  margin-top: var(--w-s2); max-height: 360px; overflow: auto; padding: var(--w-s3);
  font-family: var(--w-mono); font-size: var(--w-fs-xs); line-height: 1.45; white-space: pre-wrap;
  background: var(--w-panel-3); border: 1px solid var(--w-line); border-radius: var(--w-r-md); user-select: text;
}
</style>
