<template>
  <!-- Alt+F in PoE 2: the item's label as the filter shows it, the rule that
       takes it, and its group's ruler with that step open. -->
  <WPanel title="Filter rule for this item" icon="wisdom" width="26rem" max-height="34rem" :resizable="false" data-loot2-card>
    <!-- The first Alt+F's cards (altf-tour.ts), as PoE 1's. -->
    <TourCard v-if="tourOn" :steps="POE2_ALTF_TOUR_STEPS" :tour="POE2_ALTF_TOUR" label="Alt+F tour" scope="[data-loot2-card] " need-first data-altf-tour @end="tourOn = false" />
    <div :class="$style.body">
      <div :class="$style.label" data-no-item-tip="the item's own label, its name is a sample">
        <LabelPreview :text="facts.name || facts.baseType || 'Item'" :actions="match?.actions ?? []" :visibility="match?.visibility ?? 'Show'" :scale="1.4" />
      </div>
      <div v-if="!store.doc.value" class="text-xs w-dim">
        <WSkeleton v-if="store.loading.value" :rows="2" />
        <template v-else>{{ store.error.value ?? 'No filter loaded yet.' }}</template>
      </div>
      <template v-else-if="block && section">
        <div class="text-sm" data-loot2-rule>
          <b>{{ match?.visibility === 'Hide' ? 'Hidden' : 'Shown' }}</b> by {{ section.name }} › {{ step?.name ?? block.tier }}
          <span v-if="state.vis[`${block.type}|${block.tier}`]" class="w-faint text-xs">(your change)</span>
        </div>
        <Loot2Section :key="`${section.type}:${block.tier}`" :section="section" :store="store" :state="state" :focus-tier="block.tier" :needle-item="base" />
        <div v-if="canMove" class="flex items-center gap-2">
          <WButton size="sm" variant="ghost" icon="fas fa-arrows-alt-h" data-loot2-move data-no-item-tip="a button; the label above carries the item" @click="moveMenu">Move {{ base }} to…</WButton>
        </div>
      </template>
<<<<<<< HEAD
      <div v-else-if="ownRule" class="text-sm" data-loot2-own-hit>
        <b>{{ match?.visibility === 'Hide' ? 'Hidden' : 'Shown' }}</b> by your rule “{{ ownRule.name }}”, above NeverSink's.
=======
      <div v-else-if="block?.type === BUILD_RULE_TYPE" class="text-sm" data-loot2-build-rule>
        <b>{{ match?.visibility === 'Hide' ? 'Hidden' : 'Shown' }}</b> by your PoB build's rule: {{ block.comment?.replace(/^.*woke: /, '').replace(/ \(build:.*$/, '') }}.
        <span class="w-faint text-xs">Turn it off in PoB builds › Filter.</span>
>>>>>>> origin/master
      </div>
      <div v-else-if="block" class="text-sm">
        {{ match?.visibility === 'Hide' ? 'Hidden' : 'Shown' }} by a rule with no NeverSink tag (line {{ block.line }}).
      </div>
      <div v-else class="text-sm">No rule takes it: the game shows its plain label.</div>
      <div v-if="match?.uncertain.length" class="text-xs w-dim" data-loot2-unsure>
        {{ match.uncertain.length }} rule{{ match.uncertain.length === 1 ? '' : 's' }} above might take it instead: the item text doesn't say {{ unsureKeys }}.
      </div>
    </div>
    <template #footer>
      <WButton size="sm" variant="ghost" @click="emit('open-editor', block?.type && block.tier ? { type: block.type, tier: block.tier } : undefined)">Open editor</WButton>
      <span class="grow" />
      <WButton v-if="store.dirty.value && state.savedSig != null" size="sm" variant="primary" data-loot2-save @click="saveAndReload">Save and reload</WButton>
      <WButton size="sm" variant="ghost" @click="emit('close')">Close</WButton>
    </template>
  </WPanel>
</template>

<script setup lang="ts">
import { computed, defineAsyncComponent, ref } from 'vue'
import { WButton, WPanel, WSkeleton, openMenu } from '../../ui'
import { hintsOff, isHintDone } from '../../shared/hints'
import { POE2_ALTF_TOUR, POE2_ALTF_TOUR_STEPS } from './altf-tour'
import LabelPreview from '../LabelPreview.vue'
import Loot2Section from './Loot2Section.vue'
import { canTakeItems, homeStepIn } from './store'
import type { Loot2Store } from './store'
import type { Poe2LootState } from './edits'
import { BUILD_RULE_TYPE } from '../build-rules'
import type { ItemFacts2 } from './match'
import { RULE_TYPE, ruleFor } from '../rules'

const props = defineProps<{
  store: Loot2Store
  state: Poe2LootState
  facts: ItemFacts2
}>()
const emit = defineEmits<{ 'close': [], 'open-editor': [at?: { type: string, tier: string }] }>()

const TourCard = defineAsyncComponent(() => import('../../shared/TourCard.vue'))
const tourOn = ref(!hintsOff() && !isHintDone(POE2_ALTF_TOUR))

const match = computed(() => props.store.match(props.facts))
const block = computed(() => match.value?.final?.block ?? null)
const section = computed(() => block.value?.type ? props.store.sections.value.find(s => s.type === block.value!.type) ?? null : null)
const step = computed(() => section.value?.steps.find(s => s.tier === block.value?.tier) ?? null)
// One of your own rules took it (they sit above NeverSink's).
const ownRule = computed(() => block.value?.type === RULE_TYPE ? ruleFor(props.state.rules, block.value.tier) ?? null : null)
const base = computed(() => props.facts.filterBase ?? props.facts.baseType ?? '')
// Movable when its group lists it by name (currency, runes, uniques...).
const canMove = computed(() => !!section.value && !!base.value && !!homeStepIn(section.value, base.value))
const unsureKeys = computed(() => [...new Set(match.value?.uncertain.flatMap(u => u.conditions.filter(c => c.result === null).map(c => c.condition.key)) ?? [])].join(', '))

function moveMenu (e: MouseEvent) {
  const sec = section.value
  if (!sec) return
  const entries = sec.steps
    .filter(s => s.tier !== block.value?.tier && canTakeItems(s))
    .map(s => ({ label: `${s.name}${s.visibility === 'Hide' ? ' (hidden)' : ''}`, action: () => props.store.moveItem(sec.type, base.value, s.tier) }))
  openMenu(e, entries)
}

async function saveAndReload () {
  const res = await props.store.save()
  if (res && !res.created) props.store.reloadIfAllowed()
}
</script>

<style module>
.body { display: flex; flex-direction: column; gap: 8px; padding: 8px; }
.label { display: flex; justify-content: center; padding: 6px; border-radius: var(--w-r-sm); background: var(--w-panel-2); }
</style>
