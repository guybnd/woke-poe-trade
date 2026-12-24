// Records play sessions, maps and deaths while the Sessions tool is on. Draws
// nothing: a component, so it stops with the window that holds it.
import { defineComponent } from 'vue'
import type { PropType } from 'vue'
import { recordPlay } from '../session-story/record'
import { recordDeaths } from '../death-recap/record'

export default defineComponent({
  props: { skipAreas: { type: Array as PropType<string[]>, default: undefined } },
  setup (props) {
    recordPlay(() => props.skipAreas)
    recordDeaths()
    return () => null
  }
})
