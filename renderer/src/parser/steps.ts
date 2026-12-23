// How an item copy is read: a list of steps, in order. The copy is split into
// sections at its dashed lines, and each section belongs to at most one step.
import type { BaseType } from '@/assets/data'
import type { ParsedItem } from './ParsedItem'

/** The item while it is being read. */
export interface ParserState extends ParsedItem {
  /** Its name line, less what the steps took off it ("Superior", "Foulborn"...). */
  name: string
  /** The line under the name, when the copy has one. */
  baseType: string | undefined
  /** Every item the data has under the name; pickVariant settles which. */
  infoVariants: BaseType[]
}

/** Looks for its own section among those left. */
export interface SectionStep {
  /** Items this can be on; every item without it. */
  when?: (item: ParserState) => boolean
  /** Reads a section, and says if it was this step's. */
  read: (section: string[], item: ParserState) => boolean
  /** How many such sections an item can have. */
  times?: number
}

/** Works on what was read so far. Returns an error code when the item can't be read. */
export type ItemStep = (item: ParserState) => string | undefined | void

export type ParserStep = SectionStep | ItemStep

/** Runs the steps; returns the error code of the one that failed. */
export function runSteps (steps: readonly ParserStep[], sections: string[][], item: ParserState): string | undefined {
  const left = [...sections]
  for (const step of steps) {
    if (typeof step === 'function') {
      const error = step(item)
      if (error) return error
      continue
    }
    if (step.when && !step.when(item)) continue
    for (let i = step.times ?? 1; i > 0; i -= 1) {
      const own = left.findIndex(section => step.read(section, item))
      if (own < 0) break
      left.splice(own, 1)
    }
  }
}
