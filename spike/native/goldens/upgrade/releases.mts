// Runs inside a checkout of one release (releases.sh): the settings that
// release makes and saves, made up here, never anybody's own.
// @ts-expect-error -- beside it once copied
import base from './vitest.config.mts'

// Packages since dropped: the settings don't need them.
const gone = {
  name: 'gone',
  enforce: 'pre' as const,
  async resolveId (this: any, id: string, from?: string) {
    if (!from || !/^@?[a-z]/.test(id) || id.startsWith('@/') || id.startsWith('@ipc')) return null
    if (id === 'vuedraggable' || id === 'vue3-apexcharts') return '\0gone'
    return (await this.resolve(id, from, { skipSelf: true })) ?? '\0gone'
  },
  load: (id: string) => id === '\0gone' ? 'export default {}' : null
}

export default {
  ...base,
  plugins: [gone, ...(base.plugins ?? [])],
  root: import.meta.dirname,
  server: { fs: { strict: false } },
  test: { ...base.test, dir: import.meta.dirname, include: ['zz-release.golden.ts'], globals: true, testTimeout: 600_000, hookTimeout: 300_000 }
}
