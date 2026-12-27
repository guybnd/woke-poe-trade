// Runs today's TypeScript trade client, poe.ninja prices and listing table on
// saved answers and made-up lists, and saves what they say for the Rust tests.
//   sh run.sh poe1 | poe2
import path from 'path'
import { fileURLToPath } from 'url'
import base from '../../../../renderer/vitest.config.mts'

const here = path.dirname(fileURLToPath(import.meta.url))

export default {
  ...base,
  root: path.resolve(here, '../../../../renderer'),
  test: {
    ...base.test,
    dir: here,
    include: ['**/net-*.golden.ts'],
    globals: true,
    testTimeout: 1_200_000,
    hookTimeout: 300_000
  }
}
