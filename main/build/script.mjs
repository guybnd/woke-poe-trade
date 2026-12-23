// @ts-check
// Bundles the app's main process into dist/. Run from main/:
//
//   node build/script.mjs           keeps building, and runs the app after each good build
//   node build/script.mjs --prod    builds once, for the installer
import child_process from 'child_process'
import fs from 'fs'
import electron from 'electron'
import esbuild from 'esbuild'

const isProd = process.argv.includes('--prod')

// ---------- What went into the bundles ----------

// npm packages esbuild bundles into the app, for build/notices.mjs (licence texts).
/** @type {Set<string>} */
const bundled = new Set()
/** @param {import('esbuild').Metafile | undefined} meta */
function notePackages (meta) {
  for (const input of Object.keys(meta?.inputs ?? {})) {
    // The innermost package folder, e.g. node_modules/a/node_modules/b.
    const m = /^(.*node_modules\/(?:@[^/]+\/)?[^/]+)\//.exec(input.replace(/\\/g, '/'))
    if (m) bundled.add(m[1])
  }
}

// ---------- The app, running from the last good build ----------

/** @type {import('child_process').ChildProcess | undefined} */
let running

function runApp () {
  running?.kill()
  const args = [
    // The overlay addon talks to X11 (native/overlay-window), also on a Wayland desktop.
    ...(process.platform === 'linux' ? ['--ozone-platform', 'x11'] : []),
    // Extra Electron flags from scripts/woke-dev.ps1 (the debug port).
    ...(process.env.WOKE_ELECTRON_ARGS ?? '').split(' ').filter(Boolean),
    '.'
  ]
  // In Node, importing electron gives the path of its program.
  running = child_process.spawn(/** @type {string} */ (/** @type {unknown} */ (electron)), args, { stdio: 'inherit' })
}

/** @type {import('esbuild').Plugin} */
const electronRunner = {
  name: 'electron-runner',
  setup (build) {
    build.onEnd(({ errors }) => {
      if (!errors.length) runApp()
    })
  }
}

// ---------- The bundles ----------

/** @type {{ bundle: true, platform: 'node', metafile: true }} */
const common = { bundle: true, platform: 'node', metafile: true }

// Reads the screen off the main thread. Never minified.
notePackages((await esbuild.build({
  ...common,
  entryPoints: ['src/vision/link-worker.ts'],
  outfile: 'dist/vision.js'
})).metafile)

// Reads pasted pictures of a tree off the main thread (woke/tree-overlay.ts).
notePackages((await esbuild.build({
  ...common,
  entryPoints: ['src/woke/picture-worker.ts'],
  outfile: 'dist/picture.js',
  minify: isProd
})).metafile)

const main = await esbuild.context({
  ...common,
  entryPoints: ['src/main.ts'],
  outfile: 'dist/main.js',
  minify: isProd,
  external: ['electron'],
  define: {
    // Where the page comes from in development (renderer/: npm run dev).
    'process.env.VITE_DEV_SERVER_URL': isProd ? 'null' : '"http://localhost:5173"'
  },
  plugins: isProd ? [] : [electronRunner]
})

if (isProd) {
  notePackages((await main.rebuild()).metafile)
  await main.dispose()
  fs.writeFileSync('dist/bundled-packages.json', JSON.stringify([...bundled].sort(), null, 1))
} else {
  await main.watch()
}
