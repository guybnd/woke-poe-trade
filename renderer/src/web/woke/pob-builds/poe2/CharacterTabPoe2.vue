<template>
  <div>
    <div class="flex items-center gap-2 pt-1">
      <span v-if="char" class="w-trunc">
        {{ char.name || entryName }} · {{ char.details.ascendClassName || char.details.className }}<template v-if="char.details.level != null"> {{ char.details.level }}</template>
        <span class="w-faint text-xs" :title="`${char.entry.relPath} in your PoB builds folder`"> · PoB import {{ ago }}</span>
      </span>
      <span v-else-if="state.pending || !state.looked" class="w-dim">Looking for your character's PoB import…</span>
      <span v-else-if="name" class="w-dim">No PoB import of {{ name }} yet.</span>
      <span v-else class="w-dim">No PoB import of a character yet.</span>
      <WButton size="sm" class="ml-auto" icon="fas fa-sync-alt" :disabled="state.pending" title="Look in the builds folder again, after importing or re-importing in Path of Building" @click="look">Look again</WButton>
      <WButton v-if="char" size="sm" icon="fas fa-external-link-alt" :title="`Open ${entryName} in Path of Building, to re-import it there (Import/Export Build)`" @click="openImport">Open in PoB</WButton>
    </div>
    <div v-if="candidates.length > 1" class="flex items-center gap-2 pt-1 text-xs">
      <span class="w-faint">Several builds came from this import:</span>
      <WSelect :model-value="char?.entry.relPath ?? ''" :options="candidateOptions" aria-label="Which build is your character" @update:model-value="pickBuild" />
    </div>
    <div v-if="state.error" class="w-down text-xs pt-1">{{ state.error }}</div>
    <div v-if="openError" class="w-down text-xs pt-1">{{ openError }}</div>
    <div v-if="!char && state.looked && !state.pending" class="w-faint text-xs pt-1">
      In Path of Building (PoE 2): Import/Export Build › Import from website, pick {{ name || 'your character' }} and save. PoE 2's characters can only be read signed in, as PoB is, so the import stands in for your character. Re-import it there to bring it up to date.
    </div>
    <div v-else class="w-faint text-xs pt-1">Your character as PoB last imported it, kept apart from the build: this never changes either.</div>

    <div v-if="char && isImport" class="w-dim pt-2">This build is your character's import: pick the build you follow to compare with it.</div>
    <template v-else-if="diff">
      <CharDiffRows :diff="diff" :no-socket="{ short: 'Socket', title: 'A jewel socket' }" buy-testid="poe2-char-buy" @tree="emit('tree', $event)">
        <!-- Resists and attributes (Guy's pick B), from PoB's own numbers. -->
        <template v-if="defences">
          <div :class="$style.heading">Resists and attributes</div>
          <div :class="$style.defGrid" data-testid="poe2-char-defences">
            <span />
            <span class="w-faint text-xs">You</span>
            <span v-if="defences.withBuild" class="w-faint text-xs">With the build's gear</span>
            <template v-for="r in POE2_RESISTS" :key="r">
              <span :class="$style[`res${r}`]">{{ r }}</span>
              <span class="w-num" :class="resTone(r, defences.now)" :title="resTitle(r, defences.now)">{{ resText(r, defences.now) }}</span>
              <span v-if="defences.withBuild" class="w-num" :class="resTone(r, defences.withBuild)" :title="resTitle(r, defences.withBuild)">{{ resText(r, defences.withBuild) }}</span>
            </template>
            <template v-for="[k, name] in POE2_ATTRIBUTES" :key="k">
              <span class="w-dim">{{ name }}</span>
              <span class="w-num">{{ defences.now.attr[k] }}</span>
              <span v-if="defences.withBuild" class="w-num">{{ defences.withBuild.attr[k] }}</span>
            </template>
          </div>
          <div class="w-faint text-xs pt-1">As Path of Building worked them out when each file was saved.</div>
          <template v-if="defences.needs.length">
            <div :class="$style.heading">Can't use yet</div>
            <div v-for="n in defences.needs" :key="n.attr" :class="$style.need">
              <span>The build's gear and skills, with your gear now</span>
              <span class="w-down text-xs">need {{ n.need }} {{ n.attr }}, you have {{ n.have }}</span>
            </div>
          </template>
        </template>
      </CharDiffRows>

      <!-- Skills -->
      <div :class="$style.heading">Skills</div>
      <div v-if="!diff.gems.length" class="w-dim text-xs">No skills in the build's skill set.</div>
      <div v-for="(g, i) in diff.gems" :key="i" :class="$style.gems">
        <GemName v-for="x in g.gems" :key="x.name" :name="x.name.replace(/ Support$/, '')" size="sm" :class="[$style.gem, { [$style.missing]: !x.have }]" :title="x.have ? 'On your character' : 'Missing on your character'" />
        <GemName v-for="x in g.extra" :key="'x' + x" :name="x.replace(/ Support$/, '')" size="sm" struck :class="[$style.gem, $style.extra]" title="On your character with these, not in the build" />
      </div>
    </template>
    <div v-else-if="char && !details" class="w-dim pt-2">Loading the build…</div>
  </div>
</template>

<script setup lang="ts">
// PoE 2's Character tab (poe2/character.ts): the build against your character
// as Path of Building (PoE 2) imported it.
import { computed, onBeforeUnmount, onMounted, shallowRef, toRef, watch } from 'vue'
import { WButton, WSelect } from '../../ui'
import { pobApi } from '../widget'
import { slotLabel } from '../build-model'
import { readAgo } from '../character'
import type { LoadoutPick, PobBuildsWidget, PobDetails } from '../widget'
import CharDiffRows from '../CharDiffRows.vue'
import GemName from '../GemName.vue'
import { POE2_ATTRIBUTES, POE2_RESISTS, lookForCharacter, poe2CharName, poe2Character, poe2CharacterCandidates, poe2CharacterState, poe2Defences, usePoe2CharacterDiff } from './character'
import type { Poe2Resist, Poe2Side } from './character'

const props = defineProps<{ config: PobBuildsWidget, details: PobDetails | null, pick: LoadoutPick | undefined, relPath: string }>()
const emit = defineEmits<{ (e: 'tree', title: string): void }>()

const state = poe2CharacterState
const char = poe2Character
const name = computed(() => poe2CharName())
const entryName = computed(() => char.value?.entry.name ?? '')
const isImport = computed(() => char.value?.entry.relPath === props.relPath)
const diff = usePoe2CharacterDiff(toRef(props, 'details'), toRef(props, 'pick'), toRef(props, 'relPath'))

function look () { lookForCharacter(props.config).catch(() => {}) }
onMounted(look)

// Resists and attributes: PoB's numbers for you and for the build.
const defences = computed(() => char.value && props.details && !isImport.value ? poe2Defences(char.value, props.details) : null)
const resText = (r: Poe2Resist, d: Poe2Side) => d.over[r] > 0 ? `${d.res[r]}% (+${d.over[r]})` : `${d.res[r]}%`
const resTitle = (r: Poe2Resist, d: Poe2Side) => d.over[r] > 0 ? `${d.over[r]}% over the cap` : `${r} resistance`
function resTone (r: Poe2Resist, d: Poe2Side) {
  if (d.res[r] >= 75) return 'w-up'
  return r === 'Chaos' && d.res[r] >= 0 ? 'w-dim' : 'w-down'
}

// Playing another character: its own import.
watch(name, look)

// PoB keeps the import's tag on builds saved from it: pick which is you.
const candidates = poe2CharacterCandidates
const candidateOptions = computed(() => candidates.value.map(b => ({ value: b.relPath, label: b.name })))
function pickBuild (relPath: string) {
  props.config.poe2CharacterBuild = relPath
  look()
}

const now = shallowRef(Date.now())
const tick = setInterval(() => { now.value = Date.now() }, 30_000)
onBeforeUnmount(() => clearInterval(tick))
const ago = computed(() => char.value ? readAgo(char.value.entry.mtime, now.value) : '')

const openError = shallowRef('')
function openImport () {
  const c = char.value
  if (!c) return
  openError.value = ''
  pobApi.open(props.config, c.entry.relPath).catch((e: Error) => { openError.value = e.message })
}
</script>

<style module>
.heading {
  padding: 8px 0 2px;
  font-size: var(--w-fs-caps);
  text-transform: var(--w-caps-case);
  letter-spacing: 0.08em;
  color: var(--w-faint);
  font-family: var(--w-caps-face);
}
.defGrid {
  display: grid;
  grid-template-columns: 6rem auto auto;
  justify-content: start;
  column-gap: 16px;
  row-gap: 1px;
  align-items: baseline;
}
.resFire { color: #d9543f; }
.resCold { color: #6a9fd8; }
.resLightning { color: #ffd700; }
.resChaos { color: #d02090; }
.need {
  display: flex;
  gap: 8px;
  align-items: baseline;
  justify-content: space-between;
  min-width: 0;
}
.gems {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
  align-items: baseline;
  padding: 2px 0;
}
.gem {
  padding: 0 4px;
  border: 1px solid var(--w-border, #333);
  border-radius: 2px;
}
.missing {
  border-style: dashed;
  border-color: var(--w-accent);
}
.extra {
  color: var(--w-down);
}
</style>
