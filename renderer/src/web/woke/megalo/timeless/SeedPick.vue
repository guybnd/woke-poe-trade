<template>
  <span v-if="node" v-mod-tip="tip" :class="[$style.pick, { [$style.mine]: taken.has(node.id) }]" :aria-label="node.name" data-qa="timeless-pick" :data-mine="taken.has(node.id) || undefined">
    <PassiveIcon :node="node" :size="18" />
  </span>
</template>

<script setup lang="ts">
// The ascendancy notable a seed of Zorath's jewel changes: ringed in red when
// your build takes it, dim when it doesn't.
import PassiveIcon from '../../pob-builds/PassiveIcon.vue'
import type { TreeNode } from '../../pob-builds/passive-tree'
import { vModTip } from '../../ui/tooltip/mod-line-tip'
import type { ModLine } from '../../ui/tooltip/mod-line-tip'

defineProps<{ node: TreeNode | undefined, taken: ReadonlySet<number>, tip: ModLine | null }>()
</script>

<style module>
.pick { display: inline-flex; border-radius: 50%; opacity: 0.55; vertical-align: middle; }
.mine { opacity: 1; box-shadow: 0 0 0 1.5px var(--w-down); }
</style>
