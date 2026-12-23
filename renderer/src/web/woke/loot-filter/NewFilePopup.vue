<template>
  <div v-if="newFilePopup && wm.active.value" :class="$style.place">
    <!-- Esc closes only the pop-up, not the window behind it. -->
    <div ref="box" data-w-popup data-filter-new-popup role="dialog" aria-labelledby="new-filter-title" tabindex="-1" :class="$style.dialog" @keydown.stop="onKey">
      <div id="new-filter-title" :class="$style.head">One step left in game</div>
      <div :class="$style.body">
        <p>Your filter is saved, but {{ gameProfile().name }} can't see a new filter until you reload its list. You do this once for each new filter.</p>
        <ol :class="$style.steps">
          <li><span>In game, open <em>Options</em> and go to the <em>Game</em> tab.</span></li>
          <li><span>Next to <em>Item Filter</em>, press <em>Reload</em>.</span></li>
          <li><span>Pick <em>{{ newFilePopup.name }}</em> in that list.</span></li>
        </ol>
        <!-- The row to look for in the game's options, with Reload lit. -->
        <div :class="$style.row" aria-hidden="true">
          <span>Item Filter</span>
          <span :class="$style.list"><span :class="$style.name">{{ newFilePopup.name }}</span><i class="fas fa-caret-down" /></span>
          <span :class="[$style.icon, $style.lit]"><i class="fas fa-redo" /></span>
          <span :class="$style.icon"><i class="fas fa-folder-open" /></span>
        </div>
      </div>
      <div :class="$style.foot">
        <w-button size="sm" variant="ghost" title="Your filter stays saved. The loot filter icon keeps these steps." @click="later">Later</w-button>
        <w-button size="sm" variant="primary" @click="newFilePopup.done()">I've done it</w-button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
// Shown over the overlay after saving a filter the game can't load yet
// (new-file.ts). Closing the overlay to follow the steps keeps it: it's back,
// with "I've done it", when the overlay opens again.
import { inject, shallowRef, watch } from 'vue'
import type { WidgetManager } from '@/web/overlay/interfaces'
import { WButton } from '../ui'
import { gameProfile } from '../game'
import { newFilePopup } from './new-file'

const wm = inject<WidgetManager>('wm')!
const box = shallowRef<HTMLElement | null>(null)
// Focus the pop-up, not a button: Enter must not answer it by accident.
watch(box, el => { el?.focus() })

function later () { newFilePopup.value = null }
function onKey (e: KeyboardEvent) {
  if (e.key === 'Escape') later()
}
</script>

<style module>
.place {
  position: fixed;
  left: 50%;
  top: 18%;
  transform: translateX(-50%);
  /* The pop-up band, as ReportDialog. */
  z-index: 1001;
}
.dialog {
  width: 25rem;
  max-width: calc(100vw - 32px);
  display: flex;
  flex-direction: column;
  font-family: var(--w-body);
  font-size: var(--w-fs-md);
  color: var(--w-fg);
  background: var(--w-panel);
  border: 1px solid var(--w-line-strong);
  border-radius: var(--w-r-md, 6px);
  box-shadow: var(--w-shadow);
  zoom: var(--w-ui-scale, 1);
  outline: none;
}
.head { padding: var(--w-s2) var(--w-s3); font-family: var(--w-title, inherit); color: var(--w-accent); }
.body { display: flex; flex-direction: column; gap: var(--w-s3); padding: var(--w-s3); }
.body p { margin: 0; }
.body em { font-style: normal; color: var(--w-accent); }
.steps { display: flex; flex-direction: column; gap: var(--w-s2); margin: 0; padding: 0; list-style: none; counter-reset: step; }
.steps li { display: flex; gap: var(--w-s2); counter-increment: step; }
.steps li::before {
  content: counter(step);
  flex: none;
  width: 20px;
  height: 20px;
  display: grid;
  place-items: center;
  border: 1px solid var(--w-line-strong);
  color: var(--w-accent);
  font-size: var(--w-fs-sm);
  line-height: 1;
}
.row {
  display: flex;
  align-items: center;
  gap: var(--w-s2);
  padding: var(--w-s2);
  white-space: nowrap;
  background: var(--w-panel-2);
  border: 1px solid var(--w-line);
}
.list { flex: 1; min-width: 0; display: flex; align-items: center; justify-content: space-between; gap: var(--w-s2); padding: 2px var(--w-s2); border: 1px solid var(--w-line); color: var(--w-dim); }
.name { overflow: hidden; text-overflow: ellipsis; }
.icon { flex: none; width: 26px; height: 26px; display: grid; place-items: center; border: 1px solid var(--w-line); color: var(--w-dim); }
.lit { border-color: var(--w-accent); color: var(--w-accent); box-shadow: 0 0 0 2px color-mix(in srgb, var(--w-accent) 25%, transparent); }
.foot { display: flex; justify-content: flex-end; gap: var(--w-s2); padding: var(--w-s2) var(--w-s3) var(--w-s3); }
</style>
