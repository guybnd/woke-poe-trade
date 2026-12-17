<template>
  <!-- A tooltip model drawn in place, as the game tooltip draws it
       (GameTooltip.vue): a PoE 2 gem's side in Ctrl+Space shows its own
       tooltip instead of rows of labels. The name is already the card's title,
       so it's no item-tip target of its own. -->
  <div
    :class="[$style.tip, $style[shown.frame]]" data-no-item-tip="the item's own tooltip, drawn in place"
    :data-tip-game="poe2 ? 'poe2' : 'poe1'" :data-tip-gem="shown.frame.startsWith('gem-') || undefined" :data-tip-frame="shown.frame"
    :style="sepArt ? { '--sep': sepArt } : undefined" @wheel="poe2 ? undefined : onWheel($event)"
  >
    <img v-if="poe2 && model.skillArt" :src="model.skillArt" alt="" :class="$style.skillArt" data-tip-art>
    <header :class="[$style.head, { [$style.headArt]: headArt, [$style.double]: !!shown.base, [$style.gemHead]: skillHead }]" :style="headArt" :data-skill-head="skillHead || undefined">
      <img v-if="shown.icon" :src="shown.icon" alt="" :class="$style.headIcon" :data-skill-icon="skillHead || undefined">
      <span v-if="poe2 && model.sockets" :class="[$style.sockets, { [$style.besideBadge]: hasBadge(shown.source) }]" :style="{ '--socket-art': `url(${SUPPORT_SOCKET_ART})` }" data-gem-sockets><i v-for="n in model.sockets" :key="n" /></span>
      <div>{{ shown.name }}</div>
      <div v-if="shown.base" :class="$style.sub" :data-skill-kind="skillHead || undefined"><KwText v-if="skillHead" :text="shown.base" live /><template v-else>{{ shown.base }}</template></div>
      <TipSourceBadge v-if="hasBadge(shown.source)" :source="shown.source" />
    </header>
    <!-- PoE 2 says "Level: 7" in its lines, as the game does; the wheel still moves it. -->
    <TipLevelBar v-if="shown.level && !poe2" :level="shown.level" />
    <TipSections :model="shown" :block-class="$style.block" live item-links>
      <!-- PoE 2: the wheel moves the level only in this box by its line, not over the whole tooltip. -->
      <template v-if="poe2 && shown.level && at" #level>
        <span :class="$style.levelBox" data-level-wheel @wheel="onWheel">
          <span :class="$style.levelTrack"><i :style="{ width: levelPct }" /><b :style="{ left: levelPct }" /></span>
          <span :class="$style.levelRange">{{ shown.level.min }}–{{ shown.level.max }}</span>
          <svg width="12" height="18" viewBox="0 0 14 20" aria-hidden="true"><rect x="1" y="1" width="12" height="18" rx="6" fill="none" stroke="currentColor" stroke-width="1.4" /><line x1="7" y1="4.5" x2="7" y2="8" stroke="#e8e3da" stroke-width="1.8" stroke-linecap="round" /></svg>
          <span :class="$style.levelHint"><svg width="8" height="12" viewBox="0 0 10 14" aria-hidden="true"><path d="M5 1 L8.5 5 H1.5 Z M5 13 L8.5 9 H1.5 Z" fill="currentColor" /></svg>Scroll: level</span>
        </span>
      </template>
    </TipSections>
    <img v-if="shown.art" :src="shown.art" alt="" :class="$style.art">
  </div>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import type { TipModel } from './tip-content'
import TipLevelBar from './TipLevelBar.vue'
import TipSourceBadge from './TipSourceBadge.vue'
import { hasBadge } from './tip-content'
import TipSections from './TipSections.vue'
import { SUPPORT_SOCKET_ART, headerArt, separatorArt } from './tip-art'
import { isPoe2Data } from '@/assets/data'
import './tip-tones.css'
import './skill-tip.css'
import KwText from './KwText.vue'
import { loadKeywords } from './keywords'
import { levelWheel } from './level-wheel'
import type { LevelWheel } from './level-wheel'

// `at`: the same tooltip at another level; the mouse wheel over it moves
// through the model's level range.
const props = defineProps<{ model: TipModel, at?: (level: number) => TipModel }>()
const level = ref<number | null>(null)
// Another item: back to its own level. (A new model of the same gem, from a
// price update, keeps the level the wheel picked.)
watch(() => props.model.name, () => { level.value = null })
// The level shown, for a level table under it (Ctrl+Space lights that row).
const emit = defineEmits<{ (e: 'level', level: number | null): void }>()
watch(level, l => emit('level', l))
const shown = computed(() => level.value != null && props.at ? props.at(level.value) : props.model)
loadKeywords()
const poe2 = isPoe2Data()
// A PoE 2 gem: the game's skill tooltip header (skill-tip.css).
const skillHead = computed(() => poe2 && !!shown.value.icon && shown.value.frame.startsWith('gem-'))
// Where the level sits in its range, for the level box's bar.
const levelPct = computed(() => {
  const l = shown.value.level
  return l && l.max > l.min ? `${(l.at - l.min) / (l.max - l.min) * 100}%` : '0%'
})
const headArt = computed(() => headerArt(shown.value.frame, !!shown.value.base))
const sepArt = computed(() => separatorArt(shown.value.frame))

// level-wheel.ts: at either end the wheel isn't taken, so the pane scrolls on
// to the level table under it.
const state: LevelWheel = { px: 0, dir: 0 }
function onWheel (e: WheelEvent) {
  const range = props.model.level
  if (!range || !props.at) return
  const from = level.value ?? range.at
  const step = levelWheel(state, e, from, range)
  if (!step.take) return
  e.preventDefault()
  level.value = step.at
}
</script>

<style module>
.tip {
  --tip: var(--w-r-normal);
  --tip-rgb: 200, 200, 200;
  /* The skill picture sits behind the text, inside it. */
  position: relative;
  isolation: isolate;
  margin: var(--w-s2) auto 0;
  width: max-content;
  max-width: 100%;
  min-width: 240px;
  text-align: center;
  font-family: var(--w-head);
  font-size: var(--w-fs-lg);
  line-height: 1.25;
  background: var(--w-tip-bg);
  border: 1px solid rgba(var(--tip-rgb), 0.55);
}
.normal { --tip: var(--w-r-normal); --tip-rgb: 200, 200, 200; }
.unique { --tip: var(--w-r-unique); --tip-rgb: 175, 96, 37; }
.currency { --tip: var(--w-r-currency); --tip-rgb: 170, 158, 130; }
/* A PoE 2 skill's picture, as the game's skill tooltip: top right, behind the
 * text, fading out to the left (the fade is in the art). */
.skillArt { position: absolute; top: 0; right: 0; z-index: -1; width: 72%; height: auto; opacity: .6; pointer-events: none; }
.card { --tip: var(--w-r-divination); --tip-rgb: 127, 181, 214; }
.quest { --tip: var(--w-r-quest); --tip-rgb: 74, 230, 58; }
.art { display: block; margin: 0 auto var(--w-s2); max-height: 96px; }
.gem-r { --tip: var(--w-gem-r); --tip-rgb: 234, 111, 95; }
.gem-g { --tip: var(--w-gem-g); --tip-rgb: 114, 207, 100; }
.gem-b { --tip: var(--w-gem-b); --tip-rgb: 127, 168, 242; }
.gem-w { --tip: var(--w-gem-w); --tip-rgb: 230, 226, 216; }
.head {
  position: relative;
  padding: 5px 34px;
  color: var(--tip);
  font-size: var(--w-fs-xl);
  background: linear-gradient(90deg, rgba(var(--tip-rgb), 0.08), rgba(var(--tip-rgb), 0.26) 22%, rgba(var(--tip-rgb), 0.26) 78%, rgba(var(--tip-rgb), 0.08));
  border-bottom: 1px solid rgba(var(--tip-rgb), 0.7);
}
.block { padding: 5px 14px; }
.block + .block { background: var(--sep, none) center top / var(--sep-size, auto 8px) no-repeat, linear-gradient(90deg, transparent, var(--tt-sep, rgba(var(--tip-rgb), var(--sep-line, 0.6))), transparent) top / 80% 1px no-repeat; }
/* The game's header art (tip-art.ts): ends fixed, the middle repeats. */
.headArt {
  display: flex;
  flex-direction: column;
  justify-content: center;
  min-height: 34px;
  padding: 2px 34px;
  background-position: left center, right center, center;
  background-size: auto 100%;
  background-repeat: no-repeat, no-repeat, repeat-x;
  border-bottom: 0;
}
.headArt.double { min-height: 54px; padding: 2px 46px; }
.sub { color: var(--tt-sub, inherit); font-size: var(--w-fs-lg); }
/* A PoE 2 gem, as the game's skill tooltip: its icon framed on the left, the
 * name and kind beside it, left-aligned. */
.gemHead {
  display: grid;
  grid-template-columns: auto 1fr;
  grid-template-rows: auto auto;
  column-gap: 10px;
  align-items: center;
  padding: 8px 14px 4px;
  text-align: left;
  background: none;
  border-bottom: 0;
}
.gemHead > .headIcon { position: static; grid-row: 1 / 3; width: 52px; height: 52px; transform: none; border: 1px solid #616161; background: #000; }
.gemHead > .sub { align-self: start; }
.gemHead > :not(.headIcon):not(.sub):not(.sockets) { align-self: end; }

/* A listed PoE 2 gem's support sockets: the game's rings in the header's top right. */
.sockets { position: absolute; top: 8px; right: 10px; display: flex; gap: 2px; }
.besideBadge { right: 46px; }

/* The badge and rings sit in the header's corner, not in the icon's grid cell
 * (an absolute grid child is placed in its own cell otherwise). */
.gemHead > :global([data-tip="gem-source"]), .gemHead > .sockets { grid-column: 1 / -1; grid-row: 1 / -1; }
.gemHead > :global([data-tip="gem-source"]) { top: 8px; transform: none; }
/* PoE 2's level box: the wheel moves the level while the pointer is in it. */
.levelBox { position: relative; display: inline-flex; align-items: center; gap: 6px; margin-left: 8px; padding: 2px 7px; vertical-align: middle; color: #a38d6d; border: 1px solid #3b362c; border-radius: 4px; cursor: ns-resize; }
.levelBox:hover { border-color: #a38d6d; background: rgba(163, 141, 109, 0.12); }
.levelTrack { position: relative; width: 84px; height: 5px; background: #2b2620; border-radius: 3px; }
.levelTrack > i { position: absolute; inset: 0 auto 0 0; background: var(--tt-mod, #8888ff); border-radius: 3px; }
.levelTrack > b { position: absolute; top: -4px; width: 3px; height: 13px; margin-left: -1px; background: #e8e3da; }
.levelRange { font-family: var(--w-body); font-size: var(--w-fs-xs); font-variant: normal; }
.levelHint { position: absolute; bottom: calc(100% + 5px); left: 50%; display: flex; align-items: center; gap: 5px; padding: 2px 7px; white-space: nowrap; font-family: var(--w-body); font-size: var(--w-fs-xs); font-variant: normal; color: #e8e3da; background: #000; border: 1px solid #6f6550; opacity: 0; transform: translateX(-50%); pointer-events: none; }
.levelBox:hover > .levelHint { opacity: 1; }
.sockets > i { width: 24px; height: 24px; background: var(--socket-art) center / contain no-repeat; }
.headIcon { position: absolute; left: 6px; top: 50%; width: 40px; height: 40px; transform: translateY(-50%); object-fit: contain; }
</style>
