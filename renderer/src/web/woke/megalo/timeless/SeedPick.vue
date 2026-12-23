<template>
  <span v-if="node" v-mod-tip="tip" :class="[$style.pick, { [$style.mine]: taken.has(node.id) }]" :aria-label="node.name" data-qa="timeless-pick" :data-mine="taken.has(node.id) || undefined">
    <StatIcon :src="src" :colour="taken.has(node.id) ? 'var(--w-down)' : 'var(--w-line-strong)'" />
  </span>
</template>

<script setup lang="ts">
// The ascendancy notable a seed of Zorath's jewel changes: ringed in red when
// your build takes it, dim when it doesn't.
import type { TreeNode } from '../../pob-builds/passive-tree'
import { vModTip } from '../../ui/tooltip/mod-line-tip'
import type { ModLine } from '../../ui/tooltip/mod-line-tip'
import StatIcon from './StatIcon.vue'

defineProps<{ node: TreeNode | undefined, src: string | undefined, taken: ReadonlySet<number>, tip: ModLine | null }>()
</script>

<style module>
.pick { opacity: 0.55; }
.mine { opacity: 1; }
</style>
