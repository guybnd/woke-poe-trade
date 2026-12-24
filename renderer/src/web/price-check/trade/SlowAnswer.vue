<template>
  <div v-if="waited" class="w-pc-wait mb-2" role="status" data-slow-answer
    title="The search went out and the trade site hasn't answered yet. It usually takes about a second.">
    <div class="w-pc-wait-line">
      <i class="fas fa-hourglass-half w-pc-wait-icon" />
      <span class="w-pc-wait-label">Trade site slow to answer</span>
      <b class="w-pc-wait-clock">{{ waitClock(waited) }}</b>
      <span class="grow" />
      <span v-if="again?.isAskedAgain" class="w-pc-wait-old">asked again</span>
      <button v-else-if="again?.isReady" type="button" class="w-pc-bulk" data-ask-again :disabled="retryIn > 0"
        title="Ask the trade site once more. The first request keeps waiting too, and whichever is answered first shows. Uses one more of your trade requests."
        @click="press">Try again<span v-if="retryIn > 0" class="ml-1">{{ waitClock(retryIn) }}</span></button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { shallowRef, watch } from 'vue'
import type { AskAgain } from './ask-again'
import { useRetryCountdown, waitClock } from './retry-countdown'
import { useSlowAnswer } from './slow-answer'

const props = defineProps<{ asked: object | null, again?: AskAgain }>()
const waited = useSlowAnswer(() => props.asked)

// The rate limit has no place for another request yet: the button counts down to it.
const refused = shallowRef<string | null>(null)
const { retryIn } = useRetryCountdown(refused)
// Another question, or another search: the wait was the last one's.
watch(() => props.again?.isReady, (isReady) => { if (!isReady) refused.value = null })
watch(retryIn, (left) => { if (left === 0) refused.value = null })
function press () { refused.value = props.again?.press() ?? null }
</script>
