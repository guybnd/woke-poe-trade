<template>
  <div data-poe2-stash-sync-row>
    <div :class="$style.row" data-setting="PoE 2 stash sync (experimental)">
      <w-toggle :model-value="on === true || asking" :disabled="busy || on === null" aria-label="PoE 2 stash sync" @update:model-value="onToggle" />
      <div class="min-w-0">
        <div :class="$style.name">PoE 2 stash sync <span :class="$style.tag">experimental</span></div>
        <div :class="$style.desc">{{ on ? 'Net worth reads your public PoE 2 tabs from the trade site, between maps at most once an hour.' : 'Net worth in PoE 2 can count your public tabs, read from the trade site.' }}</div>
      </div>
    </div>
    <div v-if="on && exclusions" :class="$style.exclude" data-poe2-stash-exclude>
      <span :class="$style.excludeLabel">Leave out of the sync</span>
      <button v-for="o in exclusions.options" :key="o.key" type="button" :class="[$style.chip, { [$style.chipOff]: exclusions.excluded.includes(o.key) }]"
        :aria-pressed="exclusions.excluded.includes(o.key)" :disabled="busy" :data-exclude="o.key"
        :title="exclusions.excluded.includes(o.key) ? `${o.label}: left out (not searched, read or counted). Click to count them again.` : `${o.label}: counted. Click to leave out (saves trade requests).`"
        @click="toggleExclude(o.key)">{{ o.label }}</button>
    </div>
    <div v-if="asking" :class="$style.confirm" role="alertdialog" aria-labelledby="w-poe2-stash-confirm-title" data-poe2-stash-confirm>
      <div id="w-poe2-stash-confirm-title" :class="$style.title">Turn on PoE 2 stash sync?</div>
      <ul :class="$style.list">
        <li>It reads your <b>public</b> PoE 2 stash tabs through the trade site. Only public tabs are read: private ones are never counted.</li>
        <li>Items in public tabs are visible to buyers and sell at the tab's price note.</li>
        <li>It uses part of the same trade site allowance as price checks (at most a third, and it waits while a price check runs).</li>
        <li>It is experimental: totals may be incomplete for a big stash.</li>
      </ul>
      <div :class="$style.btns">
        <w-button size="sm" :disabled="busy" @click="asking = false">Cancel</w-button>
        <w-button size="sm" variant="primary" :disabled="busy" data-poe2-stash-confirm-on @click="set(true)">Turn on</w-button>
      </div>
    </div>
    <w-banner v-if="error" tone="error">{{ error }}</w-banner>
  </div>
</template>

<script setup lang="ts">
// PoE 2 stash sync's switch, under the stash reader's row in PoE 2 (Settings ›
// Modules › Economy). Off by default; turning it on shows the warning first.
import { onMounted, shallowRef } from 'vue'
import { WBanner, WButton, WToggle } from '../ui'
import { askPoe2StashOn, loadPoe2Exclusions, poe2Exclusions as exclusions, poe2StashOn as on, setPoe2Exclusions, setPoe2StashOn } from '../net-worth/poe2-stash-store'

const asking = shallowRef(false)
const busy = shallowRef(false)
const error = shallowRef('')

onMounted(() => {
  askPoe2StashOn().catch(() => {})
  loadPoe2Exclusions().catch(() => {})
})

function toggleExclude (key: string) {
  const now = exclusions.value?.excluded ?? []
  const next = now.includes(key) ? now.filter(k => k !== key) : [...now, key]
  busy.value = true
  setPoe2Exclusions(next)
    .catch(() => { error.value = "Couldn't save that. Try again in a moment." })
    .finally(() => { busy.value = false })
}

function onToggle (value: boolean) {
  error.value = ''
  if (value) { asking.value = true; return }
  if (asking.value) { asking.value = false; return }
  set(false).catch(() => {})
}

async function set (value: boolean) {
  busy.value = true
  try {
    await setPoe2StashOn(value)
    asking.value = false
  } catch {
    error.value = "Couldn't change the switch. Try again in a moment."
  } finally {
    busy.value = false
  }
}
</script>

<style module>
.row {
  display: grid;
  grid-template-columns: 34px minmax(0, 1fr);
  gap: 10px;
  align-items: center;
  padding: 6px var(--w-pad);
  border-bottom: 1px solid var(--w-line-soft);
}
.name { font-weight: 500; color: var(--w-fg); }
.tag { font-size: var(--w-fs-xs, 0.7rem); color: var(--w-warn); border: 1px solid color-mix(in srgb, var(--w-warn) 55%, transparent); border-radius: 3px; padding: 0 4px; margin-left: 4px; }
.desc { font-size: var(--w-fs-sm); color: var(--w-dim); }
.confirm {
  margin: 6px var(--w-pad);
  padding: 10px 12px;
  display: flex;
  flex-direction: column;
  gap: 8px;
  font-size: var(--w-fs-sm);
  color: var(--w-fg);
  border: 1px solid color-mix(in srgb, var(--w-warn) 55%, transparent);
  border-radius: var(--w-r-md);
  background: var(--w-panel-2);
}
.title { font-family: var(--w-head); font-size: var(--w-fs-md); color: var(--w-warn); }
.list { margin: 0; padding-left: 1.1em; display: flex; flex-direction: column; gap: 4px; list-style: disc; }
.btns { display: flex; justify-content: flex-end; gap: var(--w-s1); }
.exclude { display: flex; flex-wrap: wrap; align-items: center; gap: 4px; padding: 6px var(--w-pad) 8px 54px; border-bottom: 1px solid var(--w-line-soft); }
.excludeLabel { font-size: var(--w-fs-sm); color: var(--w-dim); margin-right: 4px; }
.chip { font-size: var(--w-fs-sm); padding: 1px 8px; border-radius: 10px; border: 1px solid var(--w-line); background: var(--w-panel-2); color: var(--w-fg); }
.chipOff { color: var(--w-dim); text-decoration: line-through; border-style: dashed; }
</style>
