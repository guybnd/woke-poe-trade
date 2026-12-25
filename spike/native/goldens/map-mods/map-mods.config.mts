// Runs today's TypeScript Map mods (its lists, searches, Planner, Juice, trials,
// cards and what it fills in the settings) and saves what it gives for the Rust
// tests of crates/map-mods. From renderer/:
//   node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/map-mods/map-mods.config.mts
import path from 'path'
import { fileURLToPath } from 'url'
import base from '../price/price.config.mts'

const here = path.dirname(fileURLToPath(import.meta.url))
export default { ...base, test: { ...base.test, dir: here, include: ['**/map-mods-*.golden.ts'], testTransformMode: { web: ['**/map-mods-*.golden.ts'] } } }
