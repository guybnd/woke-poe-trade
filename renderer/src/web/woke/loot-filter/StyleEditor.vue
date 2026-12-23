<template>
  <!-- The one style editor: a rule, a step, a section and an item all open
       this one (kind). -->
  <div :class="[$style.editor, { [$style.compact]: compact }]" data-look-box>
    <div v-if="scope" :class="$style.head">
      <LabelPreview :text="previewText" :style-override="shown" visibility="Show" :extras="false" :scale="0.75" />
      <span class="grow" />
      <span class="w-faint text-xs">{{ scope }}</span>
      <button type="button" class="w-icon-btn" :disabled="!custom" :title="`Back to ${backTo}`" :aria-label="`Look back to ${backTo}`" data-look-box-reset @click="emit('reset')"><i class="fas fa-undo" aria-hidden="true" /></button>
    </div>
    <template v-else-if="kind === 'rule'">
      <div :class="$style.preview">
        <LabelPreview :text="previewText" :style-override="shown" :visibility="visibility" :scale="1.3" />
      </div>
      <WSegmented :model-value="visibility" :options="visibilityOptions" @update:model-value="emit('visibility', $event as Visibility)" />
    </template>

    <div :class="$style.grid">
      <span class="w-dim">Size</span>
      <span class="flex items-center gap-2">
        <input type="range" min="18" max="45" :value="look.fontSize ?? DEFAULT_FONT" class="grow" aria-label="Label size" data-look-box-size
          @change="emit('patch', { fontSize: Number(($event.target as HTMLInputElement).value) })">
        <span class="w-num" style="width: 2ch;">{{ look.fontSize ?? DEFAULT_FONT }}</span>
      </span>

      <template v-if="kind !== 'step'">
        <span class="w-dim">Colours</span>
        <span class="flex items-center flex-wrap" :class="$style.colours">
          <span v-for="c in colourRows" :key="c.key" class="flex items-center gap-1" :title="c.value ? c.value.slice(0, 3).join(' ') : 'none'">
            <input type="color" :value="draft?.key === c.key ? draft.value : hex(c.value)" :class="$style.swatch" :aria-label="c.label" :data-look-box-colour="c.key"
              @input="drag(c.key, ($event.target as HTMLInputElement).value)" @change="drag(c.key, ($event.target as HTMLInputElement).value)" @blur="commitDraft">
            <span class="w-dim text-xs">{{ c.short }}</span>
            <button v-if="c.key === 'border' && c.value" class="w-icon-btn" title="No border" @click="emit('patch', { border: null })"><i class="fas fa-times" /></button>
          </span>
        </span>
      </template>
    </div>

    <!-- One extra line at a time keeps the rest in view. Compact: the three
         side by side, the open one's line under them (Guy's D, 2026-12-16). -->
    <div :class="$style.folds">
    <div v-if="!noSound" :class="$style.foldRow">
      <button type="button" class="w-focusable" :class="$style.fold" :aria-expanded="open === 'sound'" @click="toggle('sound')">
        <i aria-hidden="true" :class="open === 'sound' ? 'fas fa-chevron-down' : 'fas fa-chevron-right'" />Sound
        <span class="grow" /><span class="w-dim text-xs w-trunc">{{ look.sound ? `${soundLabel(look.sound.id)}, ${look.sound.volume}` : 'None' }}</span>
      </button>
      <WToggle :model-value="Boolean(look.sound)" :title="look.sound ? 'Turn sound off' : 'Turn sound on'" :aria-label="'Sound'" @update:model-value="switchSound" />
    </div>
    <div v-if="open === 'sound' && !noSound" :class="$style.foldBody">
      <span class="flex flex-col gap-1" style="min-width: 0;">
        <select class="w-select" :value="look.sound?.id ?? ''" :class="$style.select" style="width: 100%; min-width: 0;" aria-label="Alert sound"
          @change="setSound(($event.target as HTMLSelectElement).value, look.sound?.volume ?? 300)">
          <option value="">None</option>
          <optgroup label="NeverSink's sound pack (plays here)">
            <option v-for="s in NEVERSINK_SOUNDS" :key="s.file" :value="s.file">{{ s.label }}</option>
          </optgroup>
          <optgroup v-if="ownSounds.length" label="Your sounds in the filter folder">
            <option v-for="f in ownSounds" :key="f" :value="f">{{ f }}</option>
          </optgroup>
          <optgroup label="Game sounds (from your game install)">
            <option v-for="id in SOUND_IDS" :key="id" :value="id">{{ id }}{{ GAME_SOUND_NAMES[id] ? ` ${GAME_SOUND_NAMES[id]}` : '' }}{{ uses.get(id)?.length ? ` · ${uses.get(id)!.slice(0, 3).join(', ')}` : '' }}</option>
            <option v-for="id in SH_SOUNDS" :key="id" :value="id">{{ id }}{{ uses.get(id)?.length ? ` · ${uses.get(id)!.slice(0, 3).join(', ')}` : '' }}</option>
          </optgroup>
          <option v-if="look.sound && !known(look.sound.id)" :value="look.sound.id">{{ soundLabel(look.sound.id) }}</option>
        </select>
        <span v-if="look.sound" class="flex items-center gap-2">
          <button type="button" class="w-icon-btn" :class="{ [$style.cantPlay]: !canPreview(look.sound.id) }"
            :title="canPreview(look.sound.id) ? 'Play' : 'This sound can\'t be played here'" :aria-label="`Play ${soundLabel(look.sound.id)}`"
            @click="play(look.sound!.id, look.sound!.volume)"><i class="fas fa-play" /></button>
          <input type="range" min="0" max="300" step="10" :value="look.sound.volume" class="grow" style="min-width: 0;" aria-label="Volume"
            :title="`Volume ${look.sound.volume}`"
            @change="setSound(look.sound!.id, Number(($event.target as HTMLInputElement).value))">
          <span class="w-num w-faint text-xs">{{ look.sound.volume }}</span>
        </span>
      </span>

    </div>

    <div :class="$style.foldRow">
      <button type="button" class="w-focusable" :class="$style.fold" :aria-expanded="open === 'beam'" @click="toggle('beam')">
        <i aria-hidden="true" :class="open === 'beam' ? 'fas fa-chevron-down' : 'fas fa-chevron-right'" />Beam
        <span class="grow" /><span v-if="look.effect" :class="$style.beam" :style="{ background: poeColour(look.effect.color) }" /><span class="w-dim text-xs">{{ look.effect ? `${look.effect.color}${look.effect.temp ? ', on drop' : ''}` : 'None' }}</span>
      </button>
      <WToggle :model-value="Boolean(look.effect)" :title="look.effect ? 'Turn beam off' : 'Turn beam on'" :aria-label="'Beam'" @update:model-value="switchEffect" />
    </div>
    <div v-if="open === 'beam'" :class="$style.foldBody">
      <span class="flex items-center gap-1 flex-wrap" data-layout-ok="the beam colours wrap Only on drop to a second line in a narrow side list (flex-wrap)">
        <template v-if="kind !== 'step'">
          <button type="button" :class="[$style.dot, $style.none, { [$style.picked]: !look.effect }]" title="No beam" aria-label="No beam"
            @click="setEffect('', false)"><i class="fas fa-ban" /></button>
          <button v-for="c in POE_COLOURS" :key="c" type="button" :class="[$style.dot, { [$style.picked]: look.effect?.color === c }]" :title="c" :aria-label="`${c} beam`"
            @click="setEffect(c, look.effect?.temp ?? false)">
            <span :class="$style.beam" :style="{ background: `linear-gradient(to top, ${poeColour(c)}, transparent)` }" />
          </button>
        </template>
        <span v-else class="w-faint text-xs">Colour: each section's own.</span>
        <WToggle v-if="look.effect" :model-value="look.effect.temp" class="text-xs" style="margin-left: 6px;" title="A temporary beam shows for a few seconds when the item drops"
          @update:model-value="setEffect(look.effect!.color, $event)">Only on drop</WToggle>
      </span>

    </div>

    <div :class="$style.foldRow">
      <button type="button" class="w-focusable" :class="$style.fold" :aria-expanded="open === 'icon'" @click="toggle('icon')">
        <i aria-hidden="true" :class="open === 'icon' ? 'fas fa-chevron-down' : 'fas fa-chevron-right'" />Map icon
        <span class="grow" /><span v-if="look.icon" :style="{ color: poeColour(look.icon.color) }">{{ shapeGlyph(look.icon.shape) }}</span><span class="w-dim text-xs">{{ look.icon ? `${kind === 'section' ? '' : ['Large', 'Medium', 'Small'][look.icon.size] ?? ''} ${look.icon.color.toLowerCase()}` : 'None' }}</span>
      </button>
      <WToggle :model-value="Boolean(look.icon)" :title="look.icon ? 'Turn map icon off' : 'Turn map icon on'" :aria-label="'Map icon'" @update:model-value="switchIcon" />
    </div>
    <div v-if="open === 'icon'" :class="$style.foldBody">
      <span class="flex flex-col gap-1">
        <span class="flex items-center gap-1">
          <button type="button" :class="[$style.dot, $style.none, { [$style.picked]: !look.icon }]" title="No minimap icon" aria-label="No minimap icon"
            @click="setIcon({ size: '' })"><i class="fas fa-ban" /></button>
          <button v-for="sz in (kind === 'section' ? [] : ICON_SIZES)" :key="sz.value" type="button" :class="[$style.dot, $style.shape, { [$style.picked]: look.icon && String(look.icon.size) === sz.value }]"
            :title="`${sz.label} icon`" :aria-label="`${sz.label} icon`" :style="{ color: look.icon ? poeColour(look.icon.color) : 'var(--w-dim)', fontSize: `${[15, 11, 8][Number(sz.value)]}px` }"
            @click="setIcon({ size: sz.value })">{{ shapeGlyph(look.icon?.shape ?? 'Circle') }}</button>
        </span>
        <span v-if="kind === 'step'" class="w-faint text-xs">Shape and colour: each section's own.</span>
        <template v-else-if="look.icon">
          <span class="flex items-center gap-1 flex-wrap">
            <button v-for="c in POE_COLOURS" :key="c" type="button" :class="[$style.dot, { [$style.picked]: look.icon.color === c }]" :title="c" :aria-label="`${c} icon`"
              @click="setIcon({ color: c })"><span :class="$style.fill" :style="{ background: poeColour(c) }" /></button>
          </span>
          <span class="flex items-center gap-1 flex-wrap" data-layout-ok-rules="row-wrap" data-layout-ok="twelve icon shapes wrap to a second line in a narrow side list (flex-wrap)">
            <button v-for="sh in ICON_SHAPES" :key="sh" type="button" :class="[$style.dot, $style.shape, { [$style.picked]: look.icon.shape === sh }]" :title="sh" :aria-label="`${sh} icon`"
              :style="{ color: poeColour(look.icon.color) }" @click="setIcon({ shape: sh })">{{ shapeGlyph(sh) }}</button>
          </span>
        </template>
      </span>
    </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useOneOpen } from '../ui/fold'
import { WSegmented, WToggle, toast } from '../ui'
import LabelPreview from './LabelPreview.vue'
import type { Visibility } from './parse'
import { DEFAULT_BG, DEFAULT_FONT, DEFAULT_TEXT } from './edits'
import type { Colour, StylePatch } from './edits'
import { ICON_SHAPES, ICON_SIZES, POE_COLOURS, SOUND_IDS, poeColour, shapeGlyph } from './colours'
import { useActiveFilter } from './active-filter'
import { NEVERSINK_SOUNDS, SH_SOUNDS, canPreview, installPackSounds, isPackSound, listFolderSounds, GAME_SOUND_NAMES, playSound, soundLabel, soundUses } from './sounds'

const active = useActiveFilter()

const props = withDefaults(defineProps<{
  look: StylePatch
  previewText: string
  // What it edits. A rule has Show / Hide too. A step has no colours: they
  // are each section's own. A section's text colour and map icon tint its
  // steps, which keep their own icon sizes.
  kind?: 'rule' | 'step' | 'section' | 'item'
  visibility?: Visibility
  // How the label really draws, when that isn't just `look` (a section's
  // colour tints its steps).
  drawn?: StylePatch
  // The look without your change: what a part switched back on starts from.
  base?: StylePatch
  // Who the change is for ("Chaos Orb only"), with its reset: `custom` when
  // there is something to reset, `backTo` what it goes back to.
  scope?: string
  custom?: boolean
  backTo?: string
  // Gold's steps never play a sound.
  noSound?: boolean
}>(), { kind: 'rule', visibility: 'Show' })

const emit = defineEmits<{
  (e: 'patch', patch: StylePatch): void
  (e: 'visibility', v: Visibility): void
  (e: 'reset'): void
}>()

// Beside other settings: sound, beam and map icon side by side.
const compact = computed(() => props.kind !== 'rule')

// The game only takes Minimal in a Ruthless filter.
const visibilityOptions = computed(() => [
  { value: 'Show', label: 'Show', icon: 'fas fa-eye', tone: 'up' as const },
  ...(active.value?.doc.value?.ruthless || props.visibility === 'Minimal' ? [{ value: 'Minimal', label: 'Minimal', icon: 'fas fa-low-vision' }] : []),
  { value: 'Hide', label: 'Hide', icon: 'fas fa-eye-slash', tone: 'down' as const }
])

const colourRows = computed(() => [
  { key: 'text' as const, label: props.kind === 'section' ? 'Colour' : 'Text', short: props.kind === 'section' ? 'colour' : 'text', value: props.look.text ?? DEFAULT_TEXT },
  { key: 'border' as const, label: 'Border', short: 'border', value: props.look.border ?? null },
  { key: 'background' as const, label: 'Background', short: 'back', value: props.look.background ?? DEFAULT_BG }
])

const open = useOneOpen<'sound' | 'beam' | 'icon'>('style-editor')
function toggle (which: 'sound' | 'beam' | 'icon') {
  open.value = open.value === which ? null : which
}

function hex (c: Colour | null): string {
  if (!c) return '#000000'
  return '#' + c.slice(0, 3).map(n => Math.max(0, Math.min(255, n)).toString(16).padStart(2, '0')).join('')
}

function toColour (key: ColourKey, value: string): Colour {
  const prev = props.look[key] ?? (key === 'background' ? DEFAULT_BG : DEFAULT_TEXT)
  const rgb = [1, 3, 5].map(i => parseInt(value.slice(i, i + 2), 16))
  return [rgb[0], rgb[1], rgb[2], prev?.[3] || 255]
}

// The colour picker fires on every step of a drag. Saving each step rebuilt
// the whole filter, so the preview trailed the picker, and each late redraw
// pushed an old colour back into the open picker. A drag now lives here: the
// preview and swatch follow it at once, and it's saved once the drag rests,
// or before anything else is clicked or typed.
type ColourKey = 'text' | 'border' | 'background'
const draft = ref<{ key: ColourKey, value: string } | null>(null)
let restTimer: ReturnType<typeof setTimeout> | undefined
const REST_MS = 300

const shown = computed<StylePatch>(() => draft.value
  ? { ...(props.drawn ?? props.look), [draft.value.key]: toColour(draft.value.key, draft.value.value) }
  : props.drawn ?? props.look)

function drag (key: ColourKey, value: string) {
  if (!/^#[0-9a-f]{6}$/i.test(value)) return
  // Another slot's drag still waiting is saved first.
  if (draft.value && draft.value.key !== key) commitDraft()
  draft.value = { key, value }
  clearTimeout(restTimer)
  restTimer = setTimeout(commitDraft, REST_MS)
  listenForLeave(true)
}

function commitDraft () {
  clearTimeout(restTimer)
  listenForLeave(false)
  const d = draft.value
  if (!d) return
  // The parent redraws with the saved colour in the same frame.
  draft.value = null
  emit('patch', { [d.key]: toColour(d.key, d.value) })
}

// A click or key anywhere saves a waiting drag before it can switch the
// editor to another tier (the save goes to whichever tier is open).
let listening = false
function listenForLeave (on: boolean) {
  if (on === listening) return
  listening = on
  const f = on ? document.addEventListener : document.removeEventListener
  f.call(document, 'pointerdown', commitDraft, true)
  f.call(document, 'keydown', commitDraft, true)
  // The overlay losing focus (a new sample from the game) saves it too.
  ;(on ? window.addEventListener : window.removeEventListener).call(window, 'blur', commitDraft)
}
onBeforeUnmount(commitDraft)

const dir = computed(() => active.value?.config.folder ?? '')
const uses = computed(() => soundUses(active.value?.doc.value ?? null))
const ownSounds = ref<string[]>([])
onMounted(async () => {
  ownSounds.value = (await listFolderSounds(dir.value)).filter(f => !isPackSound(f))
})

function known (id: string): boolean {
  return SOUND_IDS.includes(id) || (SH_SOUNDS as readonly string[]).includes(id) || isPackSound(id) || ownSounds.value.includes(id)
}

async function play (id: string, volume: number) {
  if (!canPreview(id)) {
    toast(`${soundLabel(id)} can't be played here`)
    return
  }
  const failed = await playSound(id, volume, dir.value)
  if (failed) toast(failed)
}

function setSound (id: string, volume: number) {
  emit('patch', { sound: id ? { id, volume } : null })
  if (!id || !canPreview(id)) return
  play(id, volume)
  // The game plays pack sounds from the filter folder: put it there now.
  if (isPackSound(id)) installPackSounds([id], dir.value).catch(() => toast('Couldn\'t copy the sound into your filter folder'))
}

function setEffect (color: string, temp: boolean) {
  emit('patch', { effect: color ? { color, temp } : null })
}

function setIcon (change: { size?: string, color?: string, shape?: string }) {
  if (change.size === '') { emit('patch', { icon: null }); return }
  const cur = props.look.icon ?? { size: 1, color: 'White', shape: 'Circle' }
  emit('patch', {
    icon: {
      size: change.size != null ? Number(change.size) : cur.size,
      color: change.color ?? cur.color,
      shape: change.shape ?? cur.shape
    }
  })
}

// ---- the on/off switches on the Sound, Beam and Map icon rows ----

// What each one was before you switched it off, so on brings it back.
// Without one, on uses the look without your change, else a plain default.
type Switchable = 'sound' | 'effect' | 'icon'
const before = ref<Partial<Pick<StylePatch, Switchable>>>({})
// Another step or item starts from its own settings, not the last one's.
watch(() => `${props.previewText}|${JSON.stringify(props.base)}`, () => {
  before.value = { sound: props.look.sound ?? undefined, effect: props.look.effect ?? undefined, icon: props.look.icon ?? undefined }
})
watch(() => [props.look.sound, props.look.effect, props.look.icon] as const, ([sound, effect, icon]) => {
  if (sound) before.value.sound = sound
  if (effect) before.value.effect = effect
  if (icon) before.value.icon = icon
}, { immediate: true })

const SWITCH_DEFAULTS: Required<Pick<StylePatch, Switchable>> = {
  sound: { id: '2', volume: 300 },
  effect: { color: 'White', temp: false },
  icon: { size: 1, color: 'White', shape: 'Circle' }
}
function switchOn<K extends Switchable> (key: K): NonNullable<StylePatch[K]> {
  return { ...(before.value[key] ?? props.base?.[key] ?? SWITCH_DEFAULTS[key]) } as NonNullable<StylePatch[K]>
}

function switchSound (on: boolean) {
  const s = on ? switchOn('sound') : null
  if (s) setSound(s.id, s.volume)
  else emit('patch', { sound: null })
}
function switchEffect (on: boolean) {
  emit('patch', { effect: on ? switchOn('effect') : null })
}
function switchIcon (on: boolean) {
  emit('patch', { icon: on ? switchOn('icon') : null })
}
</script>

<style module>
.editor {
  display: flex;
  flex-direction: column;
  gap: 10px;
}
.folds { display: contents; }
.compact { gap: 6px; }
.head { display: flex; align-items: center; gap: 8px; }
.compact .folds { display: flex; flex-wrap: wrap; gap: 4px; }
.compact .folds .foldRow { flex: 1 1 0; min-width: 0; }
.compact .folds .foldBody { flex-basis: 100%; }
.preview {
  display: flex;
  justify-content: center;
  align-items: center;
  min-height: 56px;
  padding: 10px;
  background: #2b2a26;
  border-radius: var(--w-r-sm);
}
.grid {
  display: grid;
  grid-template-columns: 3.5rem minmax(0, 1fr);
  gap: 8px 10px;
  align-items: center;
  font-size: var(--w-fs-sm);
}
.colours { gap: 4px 10px; }
.cantPlay { opacity: 0.45; }
.foldBody {
  padding: 2px 6px 6px;
  font-size: var(--w-fs-sm);
}
.fold {
  display: flex;
  align-items: center;
  gap: 6px;
  width: 100%;
  padding: 3px 6px;
  background: var(--w-panel-2);
  border: 1px solid transparent;
  border-radius: var(--w-r-sm);
  color: var(--w-dim);
  font-size: var(--w-fs-sm);
  text-align: left;
  cursor: pointer;
}
.fold:hover { border-color: var(--w-line); }
.foldRow {
  display: flex;
  align-items: center;
  gap: 6px;
  padding-right: 6px;
  background: var(--w-panel-2);
  border-radius: var(--w-r-sm);
}
.foldRow > .fold {
  flex: 1;
  width: auto;
  min-width: 0;
}
.fold i { font-size: 0.75em; width: 1em; }
.swatch {
  width: 22px;
  height: 22px;
  padding: 0;
  border: 1px solid var(--w-line-strong);
  background: none;
  cursor: pointer;
}
.dot {
  position: relative;
  width: 20px;
  height: 20px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border: 1px solid var(--w-line);
  border-radius: var(--w-r-sm);
  background: #1b1a17;
  cursor: pointer;
  overflow: hidden;
  padding: 0;
}
.dot:hover { border-color: var(--w-line-strong); }
.picked { border-color: var(--w-accent); box-shadow: 0 0 0 1px var(--w-accent); }
.none { color: var(--w-faint); font-size: var(--w-fs-xs); }
.beam {
  width: 4px;
  height: 16px;
  border-radius: var(--w-r-sm);
}
.fill {
  width: 10px;
  height: 10px;
  border-radius: 50%;
}
.shape {
  font-size: calc(13px * var(--w-text-scale, 1));
  line-height: 1;
}
.select {
  background: var(--w-panel-2);
  color: var(--w-fg);
  border: 1px solid var(--w-line);
  border-radius: var(--w-r-sm);
  padding: 2px 4px;
  font-size: var(--w-fs-sm);
}
</style>
