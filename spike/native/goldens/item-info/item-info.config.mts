// Runs today's TypeScript Item info (its pages, tabs, keys, damage and dust) on every
// item the tests have, and saves what it gives for the Rust tests of crates/item-info.
// From renderer/:
//   node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/item-info/item-info.config.mts
import path from 'path'
import { fileURLToPath } from 'url'
import base from '../price/price.config.mts'

const here = path.dirname(fileURLToPath(import.meta.url))
export default { ...base, test: { ...base.test, dir: here, include: ['**/item-info-*.golden.ts'], testTransformMode: { web: ['**/item-info-*.golden.ts'] } } }
