import { watch } from 'vue'
import { uiArt } from './ui-art'
// Bundled so text looks the same on every PC and works offline (P19).
import '@fontsource/inter/400.css'
import '@fontsource/inter/500.css'
import '@fontsource/inter/600.css'
import '@fontsource/jetbrains-mono/400.css'
import './theme.css'
import './controls.css'
import './game-look.css'
import './item-words.css'
import './patterns.css'
import './art-sets.css'
import './poe-frame.css'
import './poe-options.css'
import './poe-content.css'
import './poe-price.css'
import './scale'
import './density'
import './panel-opacity'
import './app-colors'

/** The space the art keeps clear inside each side of a window (--w-frame-inset in poe-frame.css). */
export const ART_FRAME_INSET = 11

function apply () {
  document.documentElement.dataset.wokeArt = uiArt.value
}

apply()
watch(uiArt, apply)
