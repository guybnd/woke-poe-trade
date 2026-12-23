// Base ranks (Gear tab): the moves a base can make, the pick bar's buttons.
import type { Lane } from './gear'

export type GearMove = Lane | 'build' | 'unbuild' | 'exotic' | 'exotichi'
