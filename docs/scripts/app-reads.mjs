// Which of the app's files the website is built from. The Tests workflow
// checks the website only when docs/ or one of these changes, so one that's
// missing here would go unchecked: this fails the website check instead.
//   node docs/scripts/app-reads.mjs
// A new one goes in APP_FILES and in the site=true lines of
// .github/workflows/test.yml (testing/main/ci-scope.test.ts compares them).
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const ROOT = fileURLToPath(new URL('../../', import.meta.url))
export const APP_FILES = [
  'main/package.json',
  'renderer/src/assets/font/Fontin-SmallCaps-Hinted.ttf',
  'renderer/src/web/woke/settings/credits.ts'
]

export function appReads () {
  const site = path.join(ROOT, 'docs/.vitepress')
  const files = [path.join(site, 'config.js'),
    ...fs.readdirSync(path.join(site, 'theme'), { recursive: true }).map(f => path.join(site, 'theme', f))]
    .filter(f => /\.(js|ts|mjs|vue|css)$/.test(f))
  const reads = new Set(files.flatMap(f =>
    [...fs.readFileSync(f, 'utf8').matchAll(/(?:\.\.\/)+((?:renderer|main|testing|ipc)\/[\w./-]+)/g)].map(m => m[1])))
  // The credits must bring nothing else in.
  const credits = 'renderer/src/web/woke/settings/credits.ts'
  if (/^\s*(import\b|export .* from\b)/m.test(fs.readFileSync(path.join(ROOT, credits), 'utf8'))) reads.add(`(an import in ${credits})`)
  return [...reads].sort()
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const extra = appReads().filter(f => !APP_FILES.includes(f))
  if (extra.length) {
    console.error(`The website reads app files that aren't listed: ${extra.join(', ')}\nAdd them to docs/scripts/app-reads.mjs and .github/workflows/test.yml.`)
    process.exit(1)
  }
  console.log('The website reads only the listed app files.')
}
