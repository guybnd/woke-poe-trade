<template>
  <div :class="$style.box" data-share-box>
    <div class="flex items-center gap-2">
      <i :class="mode === 'share' ? 'fas fa-share-alt' : 'fas fa-file-import'" class="w-dim" aria-hidden="true" />
      <span class="w-group-label" style="padding: 0;">{{ mode === 'share' ? `Share “${profile?.name}”` : 'Import a shared filter' }}</span>
      <WInfo :text="mode === 'share' ? 'Your whole filter as a code or file other Woke players can import. Folders, hotkeys and prices stay out.' : 'Paste a code from another Woke player, or open their file. Nothing changes until you pick where it goes.'" />
      <span class="grow" />
      <WButton size="sm" variant="ghost" icon="fas fa-times" aria-label="Close" @click="emit('close')" />
    </div>

    <template v-if="mode === 'import'">
      <div class="flex items-center gap-2">
        <WField v-model="input" placeholder="Paste a code (WOKEF1.…)" label="Share code" style="flex: 1; min-width: 0;" @keydown.enter.prevent="read" />
        <WButton size="sm" :disabled="!input.trim()" @click="read">Read</WButton>
        <WButton size="sm" variant="ghost" icon="far fa-folder-open" @click="openFile">Open file…</WButton>
      </div>
      <div v-if="code" class="text-xs w-dim" data-share-holds>{{ code.name ? `Profile “${code.name}”` : 'A shared filter' }}<template v-if="!whole">. {{ inCode.length ? `An older code with only part of a filter: ${heldText}. A new profile starts from the defaults for the rest; in “${current.name}” the rest stays yours.` : 'It holds nothing this version can read.' }}</template></div>
    </template>

    <div v-if="mode === 'import' && missing.length" class="text-xs" style="color: var(--w-warn);" data-no-item-tip="a list of names in a warning sentence">
      {{ missing.length }} item{{ missing.length === 1 ? ' isn\'t' : 's aren\'t' }} in your filter and do nothing: {{ missing.slice(0, 5).join(', ') }}{{ missing.length > 5 ? '…' : '' }}
    </div>

    <div v-if="mode === 'share'" class="flex items-center gap-2 flex-wrap">
      <WButton size="sm" variant="primary" :icon="copied === 'code' ? 'fas fa-check' : 'fas fa-copy'" @click="copyCode">{{ copied === 'code' ? 'Copied' : 'Copy code' }}</WButton>
      <WButton size="sm" icon="far fa-save" @click="saveFile">Save file…</WButton>
      <WButton v-if="profile.id === config.activeProfile" size="sm" variant="ghost" icon="fas fa-file-export" :disabled="!store.doc.value" title="The finished .filter as it is now, for players without Woke. Its prices stay as they are today, and it doesn't follow your later changes." @click="saveFilter">Save .filter…</WButton>
      <span v-if="size" class="text-xs w-faint w-num">{{ size }}</span>
    </div>
    <div v-else-if="code" class="flex items-center gap-2 flex-wrap">
      <WButton size="sm" variant="primary" :disabled="!inCode.length" @click="asNew">As a new profile</WButton>
      <WButton size="sm" :disabled="!inCode.length" :title="whole ? `Replaces everything in ${current.name}. Undo works.` : `Replaces only what the code holds: ${heldText}. Undo works.`" @click="intoCurrent">Into “{{ current.name }}”</WButton>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { WButton, WField, WInfo, toast, useCopy } from '../ui'
import { hostRequest } from '../shared/host'
import type { LootFilterStore } from './store'
import type { LootFilterWidget } from './widget'
import { cleanProfileName } from './widget'
import { activeProfile, addProfile, profileNameProblem } from './profiles'
import { defaultPresets, normalizePresets } from './presets'
import type { Presets } from './presets'
import { decodeChanges, encodeChanges } from './share'
import type { SharedChanges } from './share'
import { ALL_PARTS, SHARE_PARTS, mergeParts, partOfKey } from './share-parts'
import type { CatOf, SharePart } from './share-parts'
import { lootRows } from './loot-rows'
import { nextEditId } from './edits'
import type { FilterEdit } from './edits'
import type { OwnRule } from './rules'
import { serializeFilter } from './parse'
import { describeProblem, validateFilter } from './validate'
import { customSoundsIn } from './sounds'

// Share a profile as a code or file, or bring one in
// as a new profile or into the one in use. Opened from the profile tabs.
const props = defineProps<{
  config: LootFilterWidget
  store: LootFilterStore
  mode: 'share' | 'import'
  // The profile to share; the one in use when unset.
  profileId?: number
  anchor?: Element | null
}>()
const emit = defineEmits<{ close: [] }>()

const EXT = ['wokefilter', 'txt']
// A file dialog waits on the player.
const DIALOG_WAIT = 3_600_000
const LOOT_PAGES = new Set<SharePart>(['currency', 'fragments', 'cards', 'uniques', 'gems', 'maps', 'jewels', 'league'])
const { copied, copy } = useCopy()
const current = computed(() => activeProfile(props.config))
const profile = computed(() => props.config.profiles.find(p => p.id === props.profileId) ?? current.value)
// The profile being shared was removed: nothing to share any more.
watch(() => props.profileId != null && !props.config.profiles.some(p => p.id === props.profileId), gone => { if (gone) emit('close') })

// Item name → Loot section, from the filter in use.
const cats = computed(() => {
  const out = new Map<string, string>()
  // Without prices yet, items still come with their guesses.
  for (const it of lootRows(props.store, { unpriced: true })) if (!out.has(it.name)) out.set(it.name, it.cat)
  return out
})
// An imported code's own sections first.
const codeCatOf: CatOf = n => code.value?.itemCats?.[n] ?? cats.value.get(n)

interface Source { presets: Presets, edits: FilterEdit[], rules: OwnRule[] }
const source = computed<Source>(() => {
  const p = profile.value
  if (p.id === props.config.activeProfile) {
    const c = props.config
    return { presets: c.presets, edits: c.edits, rules: c.rules }
  }
  const d = p.data ?? {}
  return { presets: normalizePresets(d.presets, { restored: true }), edits: d.edits ?? [], rules: d.rules ?? [] }
})

// ---- import ----
const input = ref('')
const code = ref<SharedChanges | null>(null)
// Older codes could hold only some parts: those go in, the rest stays.
const inCode = computed<SharePart[]>(() => code.value?.parts ?? ALL_PARTS)
const whole = computed(() => inCode.value.length === ALL_PARTS.length)
const heldText = computed(() => SHARE_PARTS.filter(p => inCode.value.includes(p.key)).map(p => p.label).join('; '))

const missing = computed(() => {
  if (!code.value || !cats.value.size) return []
  return Object.keys(code.value.presets.currency.items).filter(n => !cats.value.has(n) && inCode.value.includes(partOfKey(codeCatOf(n) ?? ''))).sort()
})

async function read () {
  try {
    code.value = await decodeChanges(input.value)
  } catch (e) {
    code.value = null
    toast((e as Error).message, { anchor: props.anchor })
  }
}

async function openFile () {
  try {
    const f = await hostRequest('text-file-open', { title: 'Open a shared loot filter', extensions: EXT }, DIALOG_WAIT)
    if (!f) return
    input.value = f.text.trim()
    await read()
  } catch (e) {
    toast(`Couldn't open that file: ${(e as Error).message}`, { anchor: props.anchor })
  }
}

function unusedName (base: string): string {
  const stem = cleanProfileName(base) || 'Shared'
  if (!profileNameProblem(props.config, stem, null)) return stem
  for (let i = 2; i < 100; i++) {
    const n = `${stem.slice(0, 36)} ${i}`
    if (!profileNameProblem(props.config, n, null)) return n
  }
  return `Shared ${Date.now() % 1000}`
}

// Fresh ids, so imported changes never collide with yours.
const fresh = (s: SharedChanges) => ({
  edits: s.edits.map(e => ({ ...e, id: nextEditId() })),
  rules: s.rules.map(r => ({ ...r, id: nextEditId() }))
})

async function asNew () {
  const s = code.value
  if (!s) return
  if (props.store.switching.value) return
  const parts = inCode.value
  const p = addProfile(props.config, unusedName(s.name ?? 'Shared'), 'blank')
  const d = p.data!
  d.presets = mergeParts(d.presets ?? defaultPresets(), s.presets, parts, codeCatOf, props.store.doc.value?.strictness ?? null)
  // Loot pages without All loot: their Loot tab switch comes along, or they'd do nothing.
  if (!parts.includes('loot') && parts.some(k => LOOT_PAGES.has(k))) d.presets.currency.on = s.presets.currency.on
  if (parts.includes('changes')) {
    const f = fresh(s)
    d.edits = f.edits
    d.rules = f.rules
  }
  props.config.profiles = [...props.config.profiles]
  emit('close')
  const ok = await props.store.switchProfile(p.id)
  toast(ok ? `Added ${p.name} and switched to it` : `Added ${p.name}; click its tab to switch to it`, { anchor: props.anchor })
}

function intoCurrent () {
  const s = code.value
  if (!s) return
  const parts = inCode.value
  const undo = props.store.changeWithUndo(c => {
    c.presets = mergeParts(c.presets, s.presets, parts, codeCatOf, props.store.doc.value?.strictness ?? null)
    if (parts.includes('changes')) {
      const f = fresh(s)
      c.edits = f.edits
      c.rules = f.rules
    }
  })
  emit('close')
  toast(whole.value ? `${current.value.name} is now the shared filter` : `Put ${heldText.value} into ${current.value.name}`, { anchor: props.anchor, undo })
}

// ---- share ----
const lastCode = ref('')
const size = computed(() => lastCode.value ? `${(lastCode.value.length / 1024).toFixed(1)} KB` : '')

async function makeCode (): Promise<string> {
  const src = source.value
  const text = await encodeChanges({
    edits: src.edits,
    rules: src.rules,
    // Leaves out what is never shared (share-parts.ts SKIP_FIELDS).
    presets: mergeParts(defaultPresets(), src.presets, ALL_PARTS, () => undefined),
    name: profile.value.name
  })
  lastCode.value = text
  return text
}

async function copyCode () {
  if (!await copy(await makeCode(), 'code')) toast('Couldn\'t copy to the clipboard', { anchor: props.anchor })
}

// The whole filter as one .filter, for players without Woke: what the game
// would load now, prices as of today.
async function saveFilter () {
  const doc = props.store.doc.value
  if (!doc) return
  const problems = validateFilter(doc)
  if (problems.length) {
    toast(`Not saved, the game would reject it: ${describeProblem(problems[0])}`, { anchor: props.anchor })
    return
  }
  const day = new Date().toISOString().slice(0, 10)
  const sounds = customSoundsIn(doc).length
  const header = [
    `# "${profile.value.name}", exported from the Woke loot filter on ${day}.`,
    '# Prices and tiers are as they were that day; this file does not update itself.',
    ...(sounds ? [`# ${sounds} custom sound${sounds === 1 ? '' : 's'} play only if the sound files are in the same folder.`] : []),
    ''
  ]
  try {
    const path = await hostRequest('text-file-save', { name: `${profile.value.name}.filter`, text: serializeFilter(doc, header), title: 'Save the loot filter for players without Woke', extensions: ['filter'] }, DIALOG_WAIT)
    if (path) toast(`Saved to ${path}. It plays in game for anyone who puts it in their filter folder.`, { anchor: props.anchor })
  } catch (e) {
    toast(`Couldn't save the file: ${(e as Error).message}`, { anchor: props.anchor })
  }
}

async function saveFile () {
  try {
    const path = await hostRequest('text-file-save', { name: `${profile.value.name}.wokefilter`, text: await makeCode(), title: 'Save the shared loot filter', extensions: EXT }, DIALOG_WAIT)
    if (path) toast(`Saved to ${path}`, { anchor: props.anchor })
  } catch (e) {
    toast(`Couldn't save the file: ${(e as Error).message}`, { anchor: props.anchor })
  }
}
</script>

<style module>
.box {
  display: grid;
  gap: 8px;
  max-width: 34rem;
  margin-bottom: 8px;
  padding: 8px 10px;
  background: var(--w-panel-2);
  border: 1px solid var(--w-line-strong);
  border-radius: var(--w-r-md);
}
</style>
