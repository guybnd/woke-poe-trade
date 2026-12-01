<template>
  <!-- PoE 2's Share page: your changes as a code or file another Woke player
       can import in PoE 2, and theirs into yours. -->
  <div :class="$style.wrap" class="w-scroll" data-loot2-share>
    <section :class="$style.box">
      <div class="flex items-center gap-2">
        <i class="fas fa-share-alt w-dim" aria-hidden="true" />
        <span :class="$style.title">Share your changes</span>
        <WInfo :text="`A code or file other Woke players can import in PoE 2.\n- NeverSink's version, style and strictness stay out.\n- So do your filter's name and reload settings.`" />
      </div>
      <div :class="$style.parts" role="group" aria-label="Parts to share">
        <label v-for="p in SHARE_PARTS2" :key="p.key" :class="$style.part">
          <input type="checkbox" :checked="out.has(p.key)" :data-loot2-share-part="p.key" @change="tick(out, p.key, ($event.target as HTMLInputElement).checked)">
          <span class="grow min-w-0 w-trunc">{{ p.label }}</span>
          <span class="w-faint text-xs w-num">{{ mineCount(p.key) }}</span>
        </label>
      </div>
      <div class="flex items-center gap-2 flex-wrap">
        <WButton size="sm" variant="primary" :icon="copied === 'code' ? 'fas fa-check' : 'fas fa-copy'" :disabled="!out.size" data-loot2-copy-code @click="copyCode">{{ copied === 'code' ? 'Copied' : 'Copy code' }}</WButton>
        <WButton size="sm" icon="far fa-save" :disabled="!out.size" @click="saveFile">Save file…</WButton>
        <span v-if="size" class="text-xs w-faint w-num">{{ size }}</span>
      </div>
    </section>

    <section :class="$style.box">
      <div class="flex items-center gap-2">
        <i class="fas fa-file-import w-dim" aria-hidden="true" />
        <span :class="$style.title">Import a shared filter</span>
        <WInfo :text="`Paste a PoE 2 code from another Woke player, or open their file.\n- Nothing changes until you press Use.\n- Each ticked part replaces yours; History's Undo takes it back.`" />
      </div>
      <div class="flex items-center gap-2">
        <WField v-model="input" placeholder="Paste a code (WOKE2F1.…)" aria-label="Share code" style="flex: 1; min-width: 0;" data-loot2-code-input @keydown.enter.prevent="read" />
        <WButton size="sm" :disabled="!input.trim()" data-loot2-read @click="read">Read</WButton>
        <WButton size="sm" variant="ghost" icon="far fa-folder-open" @click="openFile">Open file…</WButton>
      </div>
      <template v-if="code">
        <div class="text-xs w-dim" data-loot2-code-says>This code holds {{ describeShared2(code) }}.</div>
        <div :class="$style.parts" role="group" aria-label="Parts to use">
          <label v-for="p in inCode" :key="p.key" :class="$style.part">
            <input type="checkbox" :checked="use.has(p.key)" :data-loot2-use-part="p.key" @change="tick(use, p.key, ($event.target as HTMLInputElement).checked)">
            <span class="grow min-w-0 w-trunc">{{ p.label }}</span>
            <span class="w-faint text-xs w-num">{{ p.key === 'ladder' ? (code.ladder?.on ? 'on' : 'off') : partCount(code, p.key) }}</span>
          </label>
        </div>
        <div class="flex items-center gap-2">
          <WButton size="sm" variant="primary" :disabled="!use.size" data-loot2-use @click="useCode">Use</WButton>
          <span class="text-xs w-faint">Replaces your {{ [...use].map(k => SHARE_PARTS2.find(p => p.key === k)!.label.toLowerCase()).join(', ') }}.</span>
        </div>
      </template>
    </section>
  </div>
</template>

<script setup lang="ts">
import { computed, reactive, ref, watch } from 'vue'
import { WButton, WField, WInfo, toast, useCopy } from '../../ui'
import { hostRequest } from '../../shared/host'
import { SHARE_PARTS2, decode2, describeShared2, encode2, partCount, partsIn, partsOf } from './share2'
import type { SharePart2, Shared2 } from './share2'
import type { Loot2Store } from './store'
import type { Poe2LootState } from './edits'

const props = defineProps<{ store: Loot2Store, state: Poe2LootState }>()

const EXT = ['wokefilter2', 'txt']
// A file dialog waits on the player.
const DIALOG_WAIT = 3_600_000
const { copied, copy } = useCopy()

const mine = computed<Shared2>(() => partsOf(props.state, new Set(SHARE_PARTS2.map(p => p.key))))
function mineCount (k: SharePart2): string {
  if (k === 'ladder') return props.state.auto.on ? 'on' : 'off'
  const n = partCount(mine.value, k)
  return n ? `${n} set` : 'none'
}

// Parts with something in them start ticked.
const out = reactive(new Set<SharePart2>(SHARE_PARTS2.map(p => p.key).filter(k => k === 'ladder' || partCount(mine.value, k))))
function tick (set: Set<SharePart2>, k: SharePart2, on: boolean) {
  if (on) set.add(k)
  else set.delete(k)
}

async function makeCode () {
  return encode2(partsOf(props.state, out))
}

const size = ref('')
watch([() => [...out], mine], async () => {
  if (!out.size) { size.value = ''; return }
  const n = (await makeCode()).length
  size.value = n > 1000 ? `${(n / 1000).toFixed(1)} k characters` : `${n} characters`
}, { immediate: true })

async function copyCode () {
  copy(await makeCode(), 'code')
}

async function saveFile () {
  try {
    const path = await hostRequest('text-file-save', { name: 'PoE 2 loot filter.wokefilter2', text: await makeCode(), title: 'Save your PoE 2 loot filter changes', extensions: EXT }, DIALOG_WAIT)
    if (path) toast(`Saved to ${path}`)
  } catch (e) {
    toast(`Couldn't save the file: ${(e as Error).message}`)
  }
}

const input = ref('')
const code = ref<Shared2 | null>(null)
const use = reactive(new Set<SharePart2>())
const inCode = computed(() => code.value ? SHARE_PARTS2.filter(p => partsIn(code.value!).includes(p.key)) : [])

async function read () {
  try {
    code.value = await decode2(input.value)
    use.clear()
    for (const k of partsIn(code.value)) use.add(k)
  } catch (e) {
    code.value = null
    toast((e as Error).message)
  }
}

async function openFile () {
  try {
    const f = await hostRequest('text-file-open', { title: 'Open a shared PoE 2 loot filter', extensions: EXT }, DIALOG_WAIT)
    if (!f) return
    input.value = f.text.trim()
    await read()
  } catch (e) {
    toast(`Couldn't open that file: ${(e as Error).message}`)
  }
}

function useCode () {
  if (!code.value || !use.size) return
  const c = code.value
  const what = describeShared2(Object.fromEntries([...use].map(k => [k, c[k]])) as Shared2)
  const undo = props.store.importShared(c, use)
  toast(`Used ${what}. Save to write it to the game.`, { undo })
  code.value = null
  input.value = ''
}
</script>

<style module>
.wrap { flex: 1 1 auto; min-width: 0; overflow-y: auto; display: flex; flex-direction: column; gap: 10px; padding: 8px; }
.box { display: grid; gap: 8px; max-width: 34rem; padding: 8px 10px; background: var(--w-panel-2); border-radius: var(--w-r-sm); }
.title { font-family: var(--w-head); font-size: var(--w-fs-lg); }
.parts { display: grid; gap: 2px; }
.part { display: flex; align-items: center; gap: 8px; padding: 2px 4px; font-size: var(--w-fs-sm); cursor: pointer; }
</style>
