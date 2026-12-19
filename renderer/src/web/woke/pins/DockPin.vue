<template>
  <div v-if="host.props.headAction" :class="$style.acts">
    <button type="button" class="w-focusable" :class="$style.act" :title="host.props.headAction.label" :aria-label="host.props.headAction.label"
      v-bind="host.props.headAction.attr ? { [`data-${host.props.headAction.attr}`]: '' } : {}" @click="host.props.headAction.action()">
      <i :class="host.props.headAction.icon" /> {{ host.props.headAction.label }}
    </button>
  </div>
  <SlotOut :entry="host" />
  <template v-for="ex in extras" :key="ex.key">
    <div :class="$style.extraHead"><ToolIcon :art="dockArt(ex.props)" :icon="dockIcon(ex.props)" :class="$style.extraIcon" /> {{ ex.props.title }}</div>
    <SlotOut :entry="ex" />
  </template>
</template>

<script setup lang="ts">
// A dock card taken off the dock: the same card, kept open where you put it.
import { defineComponent, onUnmounted, watch } from 'vue'
import type { PropType } from 'vue'
import { dockArt, dockIcon, holdOpen } from '../dock/dock'
import ToolIcon from '../tab-bar/ToolIcon.vue'
import type { DockEntry } from '../dock/dock'

const props = defineProps<{ host: DockEntry, extras: DockEntry[] }>()

// The card's widget only keeps its card up to date while someone shows it.
const held = new Set<DockEntry>()
function sync (now: DockEntry[]) {
  for (const e of held) if (!now.includes(e)) { holdOpen(e, false); held.delete(e) }
  for (const e of now) if (!held.has(e)) { holdOpen(e, true); held.add(e) }
}
watch(() => [props.host, ...props.extras], sync, { immediate: true })
onUnmounted(() => { sync([]) })

const SlotOut = defineComponent({
  props: { entry: { type: Object as PropType<DockEntry>, required: true } },
  setup (p) {
    return () => p.entry.slots.card?.() ?? null
  }
})
</script>

<style module>
/* The card's head button (What's new: Dismiss all) lives in the dock head, which a pin doesn't show. */
.acts { display: flex; justify-content: flex-end; padding: 2px var(--w-pad) 0; }
.act { font-size: var(--w-fs-sm); color: var(--w-dim); background: none; border: 0; cursor: pointer; padding: 2px 4px; }
.act:hover { color: var(--w-gold-hi, var(--w-text)); }
.extraIcon { --w-icon-md: 14px; --w-fs-lg: var(--w-fs-caps); }
.extraHead {
  display: flex;
  align-items: center;
  gap: 4px;
  padding: 4px var(--w-pad) 2px;
  border-top: 1px solid var(--w-line);
  font-size: var(--w-fs-caps);
  text-transform: var(--w-caps-case);
  letter-spacing: 0.08em;
  color: var(--w-faint);
  font-family: var(--w-caps-face);
}
</style>
