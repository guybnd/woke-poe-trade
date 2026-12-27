<template>
  <div hidden />
</template>

<script setup lang="ts">
// The native app reads, shows and saves the filter itself. A second one here
// would hold 10 MB more, and could switch the strictness or save on its own.
import { useStartSettings } from './start-settings'
import type { LootFilterWidget } from './widget'

const props = defineProps<{ config: LootFilterWidget }>()
useStartSettings(props)
</script>
