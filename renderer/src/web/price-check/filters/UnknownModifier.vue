<template>
  <div class="py-2 border-b border-gray-700 flex flex-col">
    <div class="pb-1 flex items-baseline">
      <i v-if="!plain" class="w-5 shrink-0 fas fa-exclamation-triangle text-orange-400"></i>
      <span v-else class="w-5 shrink-0"></span>
      <div class="search-text mr-1 relative flex min-w-0" style="line-height: calc(1rem * var(--w-text-user, 1));">
        <span class="truncate"><ItemModifierText :text="stat.text" /></span>
        <span class="search-text-full whitespace-pre-wrap cursor-default"><ItemModifierText :text="stat.text" /></span>
      </div>
    </div>
    <div class="ml-5 text-xs leading-none">
      <span class="text-gray-600">{{ t(stat.type) }} &mdash; </span>
      <!-- woke: a unique's line the trade site has no filter for (Wayfarer's
        "Has 6 Augment Sockets (Hidden)"): part of the unique, which the search
        finds by name, so nothing is wrong. test/woke/unique-mod-sweep.test.ts
        fails on a unique line the trade site does list. -->
      <span v-if="plain" class="text-gray-600" data-unique-untradable
        title="The trade site has no filter for this line. It comes with the unique, so searching by its name already covers it.">no trade filter</span>
      <span v-else class="text-orange-400">{{ t('Not recognized modifier') }}</span>
    </div>
  </div>
</template>

<script setup lang="ts">
import { useI18n } from '@/web/i18n'
import { ParsedItem } from '@/parser'

import ItemModifierText from '../../ui/ItemModifierText.vue'

defineProps<{
  stat: ParsedItem['unknownModifiers'][number]
  /** woke: shown as an ordinary line, not a warning (a unique's untradable line). */
  plain?: boolean
}>()

const { t } = useI18n()
</script>
