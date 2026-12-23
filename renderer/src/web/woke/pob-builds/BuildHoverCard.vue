<template>
  <div v-if="details" :class="$style.card">
    <div class="w-dim text-xs">
      {{ details.ascendClassName || details.className }}<template v-if="level != null"> · Level {{ level }}</template>
      <template v-if="set"> · <span class="w-accent">{{ set.title }}</span></template>
    </div>

    <template v-if="links.length">
      <div :class="$style.k">{{ poe2 ? 'Your skills' : 'Your links' }}</div>
      <div v-for="(g, i) in links" :key="i" :class="$style.link">
        <SocketDots v-if="!poe2" :colours="linkColours(g)" />
        <span class="w-rarity-gem w-trunc">{{ orderedGems(g).map(x => x.name.replace(/ Support$/, '')).join(' · ') }}</span>
      </div>
    </template>

    <button v-if="!poe2" type="button" class="w-btn" :class="$style.draw" @click="drawTree">
      <i class="fas fa-diagram-project" /> {{ drawn ? 'Hide build on passive tree' : 'Draw build on passive tree' }}
      <span v-if="isNew" :class="$style.new">New</span>
      <WKbd v-if="hotkey" :keys="hotkey" class="ml-auto" />
    </button>

    <template v-if="nextTree">
      <div :class="$style.k">Next</div>
      <div class="flex">
        <span class="w-trunc">{{ nextTree.title }}</span>
        <span v-if="treeData" class="ml-auto pl-2 w-dim text-xs whitespace-nowrap"><span class="w-up">+{{ nextDiff.added }}</span> {{ nextDiff.added === 1 ? 'point' : 'points' }}</span>
      </div>
    </template>

    <template v-if="details.pantheonMajor || details.pantheonMinor">
      <div :class="$style.k">Pantheon</div>
      <div>{{ pantheon }}</div>
    </template>

    <template v-if="saved">
      <div :class="$style.k">Saved in PoB<template v-if="details.statsSet"> · {{ details.statsSet }}</template></div>
      <div class="w-dim text-xs">{{ saved }}</div>
    </template>
  </div>
</template>

<script setup lang="ts">
// The build in use, for the dock icon's hover card.
import { computed, shallowRef, watch } from 'vue'
import SocketDots from './SocketDots.vue'
import { useActiveBuild } from './active'
import { linkColours, linkGroups, loadoutOf, orderedGems, realSets, shortNumber, statLine, treeStep } from './build-model'
import { loadPassiveTree, treeDiff } from './passive-tree'
import { passiveIds } from './passive-ids'
import { toggleBuildTree, treeOn, treeOverlaySeen } from './tree-toggle'
import { treeHotkeyOf } from './widget'
import { WKbd } from '../ui'
import { activeGame } from '../game'
import type { TreeNode } from './passive-tree'

const build = useActiveBuild()
// PoE 2: no sockets to link, no drawing on the game's tree yet.
const poe2 = activeGame.value === 'poe2'

// Open the tree in game first; the card stays clear of the tree's middle.
const drawn = treeOn
const hotkey = computed(() => build.pobWidget.value ? treeHotkeyOf(build.pobWidget.value) : null)
const isNew = computed(() => !treeOverlaySeen.value)
async function drawTree () {
  await toggleBuildTree()
}
const details = build.details
const level = build.level

const loadout = computed(() => details.value ? loadoutOf(details.value, build.level.value, build.act.value, build.loadout.value) : null)
const set = computed(() => loadout.value?.skillSet?.item ?? null)
const links = computed(() => set.value ? linkGroups(set.value.groups, 3) : [])

const treeData = shallowRef<Map<number, TreeNode> | null>(null)
const step = computed(() => treeStep(realSets(details.value?.trees ?? []), loadout.value))
const nextTree = computed(() => step.value.to)
watch(nextTree, (t) => {
  if (t) loadPassiveTree().then(data => { treeData.value = data }, () => {})
}, { immediate: true })
const nextDiff = computed(() => treeDiff(treeData.value, passiveIds(step.value.from), passiveIds(nextTree.value), { className: details.value?.className, ascendancy: nextTree.value?.ascendancy }))

// PoB's ids run the words together: "TheBrineKing".
function godName (id: string) {
  return id.replace(/([a-z])([A-Z])/g, '$1 $2')
}

const pantheon = computed(() => [details.value?.pantheonMajor, details.value?.pantheonMinor]
  .filter((id): id is string => Boolean(id)).map(godName).join(' + '))

const saved = computed(() => {
  const st = details.value?.stats
  if (!st) return ''
  return [
    statLine(st),
    st.Life && st.Life > 1 ? `${shortNumber(st.Life)} life` : '',
    st.EnergyShield ? `${shortNumber(st.EnergyShield)} ES` : ''
  ].filter(Boolean).join(' · ')
})
</script>

<style module>
.card {
  padding: 6px var(--w-pad) 8px;
}
.k {
  padding-top: 7px;
  font-size: var(--w-fs-caps);
  text-transform: var(--w-caps-case);
  letter-spacing: 0.08em;
  color: var(--w-faint);
  font-family: var(--w-caps-face);
}
.draw {
  display: flex;
  align-items: center;
  gap: 6px;
  width: 100%;
  margin-top: 6px;
}
.new {
  padding: 0 4px;
  border-radius: 2px;
  background: var(--w-accent);
  color: var(--w-bg, #000);
  font-size: var(--w-fs-xs);
}
.link {
  display: flex;
  align-items: center;
  gap: 6px;
  min-width: 0;
}
</style>
