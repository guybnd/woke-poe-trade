<template>
  <!-- A passive as a chip with its frame (pick atlnodes A): round notable,
       diamond keystone. Hover: the game-look passive tip, and the tree rings
       it; click: the tree shows it. -->
  <button type="button" :class="[$style.chip, tone && $style[tone]]" class="w-focusable" :data-passive="node.id"
    @mouseenter="enter" @mouseleave="leave" @focus="enter" @blur="leave" @click="show">
    <span :class="[$style.frame, isKey ? $style.key : undefined]" aria-hidden="true"><span v-if="sprite" :class="$style.sprite" :style="sprite" /></span>
    <span :class="[$style.name, isKey ? 'w-accent' : undefined]">{{ node.name }}</span>
    <span v-if="pick" :class="$style.pick" class="w-num">{{ pick }}</span>
  </button>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount } from 'vue'
import { hideTip, showTip } from '../ui/tooltip/tooltip'
import { passiveFrame } from '../ui/tooltip/passive-frame'
import type { AtlasNode } from './tree'
import type { AtlasTreeModel } from './atlas-tree'
import { totalsHover, treeFocus } from './totals-hover'

const props = defineProps<{
  node: AtlasNode
  model: AtlasTreeModel | null
  // The picked type's number among the notable's types, and its text.
  pick?: string
  pickText?: string
  mechanic?: string
  tone?: 'add' | 'rem'
}>()
const emit = defineEmits<{ (e: 'show'): void }>()

const isKey = computed(() => props.node.kind === 'keystone')

// The passive's own art from the atlas sheets, when the tree is loaded.
const SIZE = 14
const sprite = computed(() => {
  const icon = props.model?.nodes.get(props.node.id)?.icon
  if (!icon) return null
  for (const kind of isKey.value ? ['keystoneActive', 'notableActive'] : ['notableActive', 'keystoneActive']) {
    const sheet = props.model!.art.sprites[kind]
    const c = sheet?.coords[icon]
    if (!c) continue
    return { width: `${c[2]}px`, height: `${c[3]}px`, backgroundImage: `url("${sheet.url}")`, backgroundPosition: `-${c[0]}px -${c[1]}px`, zoom: String(SIZE / Math.max(c[2], c[3])) }
  }
  return null
})

const inTree = computed(() => !!props.model?.nodes.has(props.node.id))

function enter (e: Event) {
  totalsHover.value = [props.node.id]
  const stats = props.pickText ? props.node.stats.map(s => `${s}: ${props.pickText}`) : props.node.stats
  showTip(e, {
    kind: 'passive',
    name: props.node.name,
    stats: stats.length ? stats : props.pickText ? [props.pickText] : [],
    frame: passiveFrame(props.node),
    note: [props.mechanic, inTree.value ? 'Click: show on the tree' : ''].filter(Boolean).join(' · ')
  })
}
function leave () {
  if (totalsHover.value?.length === 1 && totalsHover.value[0] === props.node.id) totalsHover.value = null
  hideTip()
}
function show () {
  if (!inTree.value) return
  treeFocus.value = { id: props.node.id }
  emit('show')
}
onBeforeUnmount(() => {
  if (totalsHover.value?.[0] === props.node.id) {
    totalsHover.value = null
    // Gone while hovered: its tooltip goes with it.
    hideTip()
  }
})
</script>

<style module>
.chip {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  max-width: 100%;
  padding: 1px 6px 1px 2px;
  border: 1px solid var(--w-line-strong);
  border-radius: 10px;
  background: var(--w-panel-solid-base);
  font-size: var(--w-fs-sm);
  color: var(--w-fg);
  white-space: nowrap;
}
.chip:hover { border-color: var(--w-accent); }
.add { border-color: color-mix(in srgb, var(--w-up) 55%, transparent); }
.rem { border-color: color-mix(in srgb, var(--w-down) 55%, transparent); }
.frame {
  flex: none;
  display: inline-grid;
  place-items: center;
  width: 16px;
  height: 16px;
  overflow: hidden;
  border-radius: 50%;
  border: 2px solid #9a7c48;
  background: radial-gradient(#5a4a2c, #241c10);
}
.key {
  border-radius: 3px;
  border-color: #d8b26a;
  transform: rotate(45deg) scale(0.85);
}
.key .sprite { transform: rotate(-45deg); }
.sprite { display: block; background-repeat: no-repeat; flex: none; }
.name { overflow: hidden; text-overflow: ellipsis; }
.pick { color: var(--w-dim); font-size: var(--w-fs-caps); }
</style>
