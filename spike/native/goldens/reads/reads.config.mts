// Saves what today's Wickerman, Soul cores and Expedition Solver tables come to, for crates/reads/tests. From renderer/:
// node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/reads/reads.config.mts
import path from 'path'
import { fileURLToPath } from 'url'
import base from '../../../../renderer/vitest.config.mts'

const here = path.dirname(fileURLToPath(import.meta.url))
const cfg = base as { test?: object }
export default { ...cfg, root: path.resolve(here, '../../../../renderer'), test: { ...cfg.test, dir: here, include: ['**/*.golden.ts'], globals: true, testTimeout: 600_000 } }
