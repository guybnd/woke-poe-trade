// PoE 2's "regex movement speed 25" in Ctrl+Space: lookups/regex-words.ts in
// PoE 2's wording. A provider of registry.ts.
import { regexWordsLookup } from '../lookups/regex-words'
import type { Poe2SearchProvider } from './registry'

const lookup = regexWordsLookup('poe2')
export const provider: Poe2SearchProvider = { id: 'regex-words', order: 62, lookup: () => lookup }
