<template>
  <!-- An option's art (Guy's art picks, 21 Dec 2026): a keystone's tree icon, an
       Affinity's tag icon, a gem's icon. Drawing only: the name is beside it. -->
  <PassiveIcon v-if="option.passive" :node="node!" :size="16" />
  <TagIcon v-else-if="option.tag" :tag="option.tag" :size="15" />
  <img v-else-if="gemArt" :src="gemArt" :class="$style.gem" alt="" aria-hidden="true" loading="lazy">
</template>

<script setup lang="ts">
import { computed } from 'vue'
import PassiveIcon from '@/web/woke/pob-builds/PassiveIcon.vue'
import type { TreeNode } from '@/web/woke/pob-builds/passive-tree'
import TagIcon from '@/web/woke/ui/TagIcon.vue'
import { itemArt } from '@/web/woke/ui/game-icons'
import type { PickOption } from './options'

const props = defineProps<{ option: PickOption }>()

const node = computed(() => props.option.passive
  ? { ...props.option.passive, x: 0, y: 0, name: props.option.label, stats: [], out: [], group: 0, radius: 0, angle: 0 } as TreeNode
  : null)
const gemArt = computed(() => props.option.gem ? itemArt({ name: props.option.gem }) ?? itemArt({ name: props.option.gem.replace(/ Support$/, '') }) : null)
</script>

<style module>
.gem { width: 16px; height: 16px; flex: none; object-fit: contain; vertical-align: middle; }
</style>
