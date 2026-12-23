<template>
  <WEmpty icon="fas fa-coins" data-nw-sign-in>
    {{ text }}
    <div class="text-xs" :class="$style.note">{{ COPY.confirmBody }}</div>
    <template #actions>
      <WButton size="sm" variant="primary" :disabled="opening" data-nw-sign-in-open @click="signIn">{{ opening ? 'Waiting for sign-in…' : 'Sign in' }}</WButton>
    </template>
  </WEmpty>
</template>

<script setup lang="ts">
// Net worth before you've signed in, in both games: what signing in gives, the
// risk (as the switch in Settings asks it) and the button.
import { shallowRef } from 'vue'
import { WButton, WEmpty } from '../ui'
import { hostRequest } from '../shared/host'
import { COPY } from '../switchboard/stash-switch'

defineProps<{ text: string }>()
const emit = defineEmits<{ (e: 'signed-in'): void }>()
const opening = shallowRef(false)

async function signIn () {
  opening.value = true
  try {
    // Waits until the sign-in window closes.
    const auth = await hostRequest('stash-sign-in', null, 30 * 60_000)
    if (auth.signedIn) emit('signed-in')
  } catch {} finally {
    opening.value = false
  }
}
</script>

<style module>
.note { margin-top: var(--w-s2); }
</style>
