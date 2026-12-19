<template>
  <div class="max-w-xl p-2 flex flex-col gap-3">
    <div class="grid gap-2 items-center" style="grid-template-columns: auto 1fr;">
      <span>Hotkey: read the screen once (any click puts it away)</span>
      <w-hotkey-cell v-model="scanHotkey" />
      <span>Hotkey: Expedition mode on/off (keeps watching)</span>
      <w-hotkey-cell v-model="hotkey" />
      <span>Hotkey: add the rune under the mouse to Taking to the next Remnant (press again to take it off)</span>
      <w-hotkey-cell v-model="carryHotkey" />
      <span>Hotkey: clear Taking to the next Remnant</span>
      <w-hotkey-cell v-model="resetHotkey" />
    </div>
    <WToggle v-model="showPrices">Price each Combinations reward (poe.ninja)</WToggle>
    <WToggle v-model="showRumours">Rate Island Rumours beside the Uncharted Waters panel</WToggle>
    <div>
      <div class="flex items-center gap-2 mb-1">
        <span class="flex-1">Rune weights: higher is more worth carrying. Above {{ HIGH }} gets the gold glow.</span>
        <button v-if="changed" type="button" class="btn text-sm" @click="weights = {}">Shipped weights</button>
      </div>
      <div class="grid gap-x-3 gap-y-1" style="grid-template-columns: repeat(2, minmax(0, 1fr));">
        <label v-for="r in runes" :key="r.id" class="flex items-center gap-2" :title="`${r.name}: ${r.effect}${r.tier ? ` (${r.tier} tier)` : ''}`" :style="tierStyle(r.tier)"
          data-no-item-tip="A Runeshape glyph, not an item: its effect shows on hover">
          <img v-if="icon(r.id)" :src="icon(r.id)!" alt="" style="width: 20px; height: 20px;">
          <span class="flex-1 w-trunc">{{ r.name.replace(/ Rune$/, '') }}</span>
          <input type="number" min="0" step="1" class="rounded w-input px-1 block" style="width: 4rem;"
            :value="weightOf(r.id)" @change="setWeight(r.id, ($event.target as HTMLInputElement).valueAsNumber)">
        </label>
      </div>
    </div>
    <div v-if="glyphs.length">
      <div class="mb-1">Glyphs you named</div>
      <div v-for="(g, i) in glyphs" :key="g[0] + g[1]" class="flex items-center gap-2" data-no-item-tip="A Runeshape glyph, not an item">
        <img v-if="icon(g[2])" :src="icon(g[2])!" alt="" style="width: 20px; height: 20px;">
        <span class="flex-1 w-trunc">{{ runeName(g[2]) }}</span>
        <button type="button" class="btn text-sm" title="Forget this name: the glyph shows ? again" @click="forgetGlyph(i)">Forget</button>
      </div>
    </div>
    <div class="flex items-center gap-2 text-sm" style="color: var(--w-dim);">
      How it decides
      <w-info :text="'Reads the screen while it runs (PoE 2); you pick the runes yourself.\n- **Gold glow:** worth carrying. **Green line:** new. **Slash:** you carry it already.\n- **Star:** the best pick: the heaviest new rune in the row whose new runes weigh the most.\n- Each gilded rune is named from the reward beside it, or from its glyph.\n- **Island Rumours:** each gets its tier, the map it charts and what it holds; a star on the best.\n\nWeights and tiers are from RuneTracker. Needs Windows and the OCR files.'" />
    </div>
  </div>
</template>

<script lang="ts">
import { computed, defineComponent } from 'vue'
import WHotkeyCell from '../ui/WHotkeyCell.vue'
import WToggle from '../ui/WToggle.vue'
import { WInfo } from '../ui'
import { configProp, configModelValue } from '@/web/settings/utils'
import { HIGH_VALUE_WEIGHT, RUNES, runeIconUrl, runeWeight } from './runes'
import type { RuneshapeScanWidget } from './widget'

export default defineComponent({
  name: 'Expedition Solver',
  components: { WHotkeyCell, WToggle, WInfo },
  props: configProp<RuneshapeScanWidget>(),
  setup (props) {
    const weights = configModelValue(() => props.configWidget, 'weights')
    const glyphs = configModelValue(() => props.configWidget, 'glyphs')
    // Heaviest first, as the scan ranks them.
    const runes = computed(() => [...RUNES].sort((a, b) => runeWeight(b.id, { weights: weights.value }) - runeWeight(a.id, { weights: weights.value }) || a.name.localeCompare(b.name)))
    return {
      HIGH: HIGH_VALUE_WEIGHT,
      runes,
      weights,
      glyphs,
      runeName: (id: string) => RUNES.find(r => r.id === id)?.name ?? id,
      forgetGlyph: (i: number) => { glyphs.value = glyphs.value.filter((_, j) => j !== i) },
      changed: computed(() => Object.keys(weights.value).length > 0),
      icon: runeIconUrl,
      // The glyph's colour in the game: blue, purple or gold tier.
      tierStyle: (tier?: string) => ({ borderLeft: `3px solid ${tier === 'gold' ? '#e6c35c' : tier === 'purple' ? '#b07cff' : tier === 'blue' ? '#5aa0ff' : 'transparent'}`, paddingLeft: '4px' }),
      weightOf: (id: string) => runeWeight(id, { weights: weights.value }),
      setWeight: (id: string, v: number) => {
        const shipped = RUNES.find(r => r.id === id)?.weight
        const keep = !(!Number.isFinite(v) || v < 0 || v === shipped)
        const next = Object.fromEntries(Object.entries(weights.value).filter(([k]) => k !== id))
        if (keep) next[id] = v
        weights.value = next
      },
      hotkey: configModelValue(() => props.configWidget, 'hotkey'),
      scanHotkey: configModelValue(() => props.configWidget, 'scanHotkey'),
      carryHotkey: configModelValue(() => props.configWidget, 'carryHotkey'),
      resetHotkey: configModelValue(() => props.configWidget, 'resetHotkey'),
      showPrices: configModelValue(() => props.configWidget, 'showPrices'),
      showRumours: configModelValue(() => props.configWidget, 'showRumours')
    }
  }
})
</script>
