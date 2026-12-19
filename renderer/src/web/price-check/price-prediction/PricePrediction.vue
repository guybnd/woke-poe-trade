<template>
  <!-- One height whether loading, priced or failed, so nothing below moves when it lands (pick A, 2026-12-20). -->
  <div v-if="works" :class="$style.hold">
    <!-- Loading: grey bars in the result's shape: the price row (2rem + its 1rem gap), then the button row. -->
    <div v-if="loading" data-testid="price-prediction-skel" aria-busy="true"
      aria-label="Getting price prediction... Powered by poeprices.info" title="Getting price prediction... Powered by poeprices.info">
      <div class="flex items-center pb-4">
        <div class="flex-1 h-8 flex items-center justify-center"><span class="w-pc-skel" :class="$style.skelPrice" /></div>
        <div class="h-8 flex items-center"><span class="w-pc-skel" :class="$style.skelConf" /></div>
      </div>
      <div class="flex justify-between items-center h-6">
        <span class="w-pc-skel" :class="$style.skelBtn" />
        <span class="w-pc-skel" :class="$style.skelSmall" />
      </div>
    </div>
    <div v-else-if="price">
      <div class="flex items-center pb-4">
        <item-quick-price class="flex-1 text-base justify-center"
          :price="price"
          :item-img="item.info.icon"
          :item-base="item.uniqueBase ?? item.info"
          approx
        />
        <div class="text-center">
          <div class="leading-tight">
            <i v-if="price.confidence < 78" class="fas fa-exclamation-triangle pr-1 text-orange-400"></i>
            <span>{{ price.confidence }}{{ '\u2009' }}%</span>
          </div>
          <div class="text-xs text-gray-500 leading-none">Confidence</div>
        </div>
      </div>
      <div v-if="!showContrib" class="flex justify-between items-center">
        <button @click="showContrib = true" class="btn">Contribution to predicted price<i class="fas fa-chevron-down btn-icon ml-2"></i></button>
        <div class="flex" v-if="!feedbackSent && (price.confidence < 83)">
          <button class="btn opacity-50 mr-1 flex items-center"
            @click="openWebsite"><i class="fas fa-external-link-alt"></i></button>
          <feedback-option :item="item" :prediction="price" @sent="feedbackSent = true" option="low" />
          <feedback-option :item="item" :prediction="price" @sent="feedbackSent = true" option="fair" />
          <feedback-option :item="item" :prediction="price" @sent="feedbackSent = true" option="high" />
        </div>
        <button v-else
          class="btn opacity-50" @click="openWebsite">by poeprices.info</button>
      </div>
      <table v-else>
        <thead>
          <th></th>
          <th class="text-gray-500 text-left font-normal pl-2">
            <button @click="showContrib = false">Contribution to predicted price<i class="fas fa-chevron-up btn-icon ml-2"></i></button>
          </th>
        </thead>
        <tbody class="align-top">
          <tr v-for="expl in price.explanation" :key="expl.name">
            <td class="text-right text-gray-500 whitespace-nowrap">{{ expl.contrib }}&nbsp;%</td>
            <td class="pl-2 truncate w-full" style="max-width: 0;">{{ expl.name }}</td>
          </tr>
        </tbody>
      </table>
    </div>
    <ui-error-box v-else-if="error">
      <template #name>Failed to get price prediction</template>
      <p>Error: {{ error }}</p>
    </ui-error-box>
  </div>
</template>

<script lang="ts">
import { defineComponent, watch, ref, PropType, computed } from 'vue'
import UiErrorBox from '@/web/ui/UiErrorBox.vue'
import { getExternalLink, poepricesWorks, RareItemPrice, requestPoeprices } from './poeprices'
import FeedbackOption from './FeedbackOption.vue'
import ItemQuickPrice from '@/web/ui/ItemQuickPrice.vue'
import { ParsedItem } from '@/parser'
import { artificialSlowdown } from '../trade/artificial-slowdown'
// The listings' grey loading bar (.w-pc-skel).
import '@/web/woke/price-insight/price-table.css'

const slowdown = artificialSlowdown(800)

export default defineComponent({
  name: 'PricePrediction',
  components: { FeedbackOption, ItemQuickPrice, UiErrorBox },
  props: {
    item: {
      type: Object as PropType<ParsedItem>,
      required: true
    }
  },
  setup (props) {
    watch(() => props.item, (item) => {
      slowdown.reset(item)
    }, { immediate: true })

    const price = ref<RareItemPrice | null>(null)
    const error = ref<string | null>(null)
    const loading = ref(false)
    const showContrib = ref(false)
    const feedbackSent = ref(false)

    // woke: nothing to show in PoE 2 (poeprices.info is PoE 1 only).
    const works = poepricesWorks()

    watch(() => props.item, async () => {
      if (!works) return
      try {
        loading.value = true
        error.value = null
        price.value = null
        showContrib.value = false
        feedbackSent.value = false
        price.value = await requestPoeprices(props.item)
      } catch (err) {
        error.value = (err as Error).message
      } finally {
        loading.value = false
      }
    }, { immediate: true })

    function openWebsite () {
      window.open(getExternalLink(props.item))
    }

    return {
      works,
      price,
      error,
      loading: computed(() => loading.value || !slowdown.isReady.value),
      showContrib,
      feedbackSent,
      openWebsite
    }
  }
})
</script>

<style module>
/* The result's height (price row 2rem + 1rem gap + button row 1.5rem), held while loading too. */
.hold { min-height: 4.5rem; }
.skelPrice { width: 8rem; }
.skelConf { width: 2.5rem; }
.skelBtn { width: 14rem; }
.skelSmall { width: 4rem; }
</style>
