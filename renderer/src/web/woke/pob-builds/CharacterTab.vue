<template>
  <div>
    <div class="flex items-center gap-2 pt-1">
      <span v-if="snapshot" class="w-trunc">
        {{ snapshot.character.name }} · {{ snapshot.character.class }}<template v-if="snapshot.character.level != null"> {{ snapshot.character.level }}</template>
        <span class="w-faint text-xs"> · read {{ ago }}</span>
      </span>
      <span v-else-if="status.pending" class="w-dim">Reading your character…</span>
      <span v-else class="w-dim">Your character hasn't been read yet.</span>
      <WButton size="sm" class="ml-auto" icon="fas fa-sync-alt" :disabled="status.pending" title="Read your character from pathofexile.com" @click="readNow">Read now</WButton>
      <WButton v-if="snapshot && personalSignedIn && config.characterLiveBuild !== false" size="sm" icon="fas fa-external-link-alt" :title="`Open ${snapshot.character.name} in Path of Building (${liveBuildPath(snapshot.character.name)})`" @click="openLive">Open in PoB</WButton>
    </div>
    <div v-if="status.error" class="w-down text-xs pt-1">{{ status.error }}</div>
    <div v-if="openError" class="w-down text-xs pt-1">{{ openError }}</div>
    <div class="w-faint text-xs pt-1">Kept apart from the build: reading your character never changes it.</div>

    <template v-if="diff">
      <CharDiffRows :diff="diff" :no-socket="{ short: 'Cluster', title: 'A socket on a cluster jewel' }" :compare="wornCompare" @tree="emit('tree', $event)">
        <!-- Resists and attributes -->
        <template v-if="defences">
          <div :class="$style.heading">Resists and attributes</div>
          <div :class="$style.defGrid">
            <span />
            <span class="w-faint text-xs">You</span>
            <span v-if="defences.withBuild" class="w-faint text-xs">With the build's gear</span>
            <template v-for="r in RESISTS" :key="r">
              <span :class="$style[`res${r}`]">{{ r }}</span>
              <span class="w-num" :class="resTone(r, defences.now)" :title="`Maximum ${defences.now.max[r]}%`">{{ resText(r, defences.now) }}</span>
              <span v-if="defences.withBuild" class="w-num" :class="resTone(r, defences.withBuild)">{{ resText(r, defences.withBuild) }}</span>
            </template>
            <template v-for="a in ATTRIBUTES" :key="a">
              <span class="w-dim">{{ a }}</span>
              <span class="w-num">{{ defences.now.attr[a] }}</span>
              <span v-if="defences.withBuild" class="w-num">{{ defences.withBuild.attr[a] }}</span>
            </template>
          </div>
          <div class="w-faint text-xs pt-1">From your gear, tree, jewels and auras, after the acts' penalty. Pantheon, flasks, charges, abyss jewels in gear and other buffs aren't counted.</div>
          <template v-if="defences.needs.length">
            <div :class="$style.heading">Can't use yet</div>
            <div v-for="n in defences.needs" :key="n.key" :class="$style.need">
              <span v-item-tip="n.kind === 'gem' ? gemTip(n.what.replace(/ \d+$/, '')) : itemRefFromName(n.what)" class="w-trunc" :class="n.kind === 'gem' ? 'w-rarity-gem' : ''">{{ n.what }}</span>
              <span class="w-down text-xs">needs {{ n.short.join(', ') }}</span>
            </div>
          </template>
        </template>
      </CharDiffRows>

      <!-- Gems -->
      <div :class="$style.heading">Gems</div>
      <div v-if="!diff.gems.length" class="w-dim text-xs">No gem links in the build's skill set.</div>
      <div v-for="(g, i) in diff.gems" :key="i" :class="$style.gems">
        <span class="w-faint text-xs">{{ slotLabel(g.slot) }}</span>
        <span v-for="x in g.gems" :key="x.name" v-item-tip="gemTip(x.name)" :class="[$style.gem, x.have ? 'w-rarity-gem' : $style.missing]" :title="x.have ? 'Socketed' : 'Missing on your character'">{{ x.name.replace(/ Support$/, '') }}</span>
        <span v-for="x in g.extra" :key="'x' + x" v-item-tip="gemTip(x)" :class="[$style.gem, $style.extra]" title="Socketed with these, not in the build">{{ x.replace(/ Support$/, '') }}</span>
      </div>
    </template>
    <div v-else-if="snapshot && !details" class="w-dim pt-2">Loading the build…</div>
  </div>
</template>

<script setup lang="ts">
// The Character tab: this build against your character, slot by slot.
import { computed, onBeforeUnmount, shallowRef, toRef } from 'vue'
import { WButton } from '../ui'
import { agoLong } from '../ui/format'
import { vItemTip } from '../ui/tooltip/item-tip'
import { itemRefFromName } from '../ui/tooltip/item-text-ref'
import CharDiffRows from './CharDiffRows.vue'
import { gemData } from './gems'
import { liveBuildPath } from './live-pob'
import { personalSignedIn } from '../personal'
import { pobApi } from './widget'
import { wornCompare } from './worn-compare'
import { ATTRIBUTES, RESISTS } from './char-defences'
import type { Defences, Resist } from './char-defences'
import { useCharacterDefences } from './char-defences-view'
import { useActiveBuild } from './active'
import { slotLabel } from './build-model'
import { characterStatus, readCharacterNow, useCharacterDiff } from './character'
import type { LoadoutPick, PobBuildsWidget, PobDetails } from './widget'

const props = defineProps<{ config: PobBuildsWidget, details: PobDetails | null, pick: LoadoutPick | undefined }>()
const emit = defineEmits<{ (e: 'tree', title: string): void }>()

const build = useActiveBuild()
const status = characterStatus
const snapshot = computed(() => status.value.snapshot)
const diff = useCharacterDiff(toRef(props, 'details'), build.level, build.act, toRef(props, 'pick'))

// Resists, attributes and requirements against the build.
const defences = useCharacterDefences(toRef(props, 'details'), build.level, build.act, toRef(props, 'pick'))
function resText (r: Resist, d: Defences) {
  const v = d.res[r]
  return v > d.max[r] ? `${d.max[r]}% (${v})` : `${v}%`
}
function resTone (r: Resist, d: Defences) {
  if (d.res[r] >= d.max[r]) return 'w-up'
  return r === 'Chaos' && d.res[r] >= 0 ? 'w-dim' : 'w-down'
}

// A gem chip's own game tooltip.
function gemTip (name: string) {
  return { name: gemData(name)?.name ?? name, type: 'SkillGem', noPrice: true }
}

const now = shallowRef(Date.now())
const tick = setInterval(() => { now.value = Date.now() }, 30_000)
onBeforeUnmount(() => clearInterval(tick))
const ago = computed(() => snapshot.value ? agoLong(snapshot.value.readAt, now.value) : '')

// Your character's own build (Live/<name>.xml, saved on each read), not the one picked.
const openError = shallowRef('')
function openLive () {
  const s = snapshot.value
  if (!s) return
  openError.value = ''
  pobApi.open(props.config, liveBuildPath(s.character.name)).catch((e: Error) => {
    openError.value = /no .* in the builds folder yet/.test(e.message) ? 'Not saved as a PoB build yet: sign in under Net worth, then press Read now.' : e.message
  })
}

function readNow () {
  readCharacterNow(build.charName.value)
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
  color: var(--w-accent);
}
.extra {
  color: var(--w-down);
  text-decoration: line-through;
}
</style>
