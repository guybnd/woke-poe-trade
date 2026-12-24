// Base ranks (Gear tab): the moves a base can make.
import type { Lane } from './gear'

export type GearMove = Lane | 'never' | 'exotic' | 'exotichi'
