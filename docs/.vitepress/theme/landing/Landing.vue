<script setup>
// The landing page (index.md, layout: landing), "Loot pile": what the overlay
// does for the picked game drops as loot labels, coloured and sized by how much
// each matters. A headline unfolds under its own row: its features by
// subsection, with one picture that follows the picked feature. Headlines,
// features and texts are in features.js, pictures in shots.json, the app's name
// and links in site.js.
import { computed, nextTick, onBeforeUnmount, onMounted, ref } from 'vue'
import { withBase } from 'vitepress'
import { CREDIT_GROUPS } from '../../../../renderer/src/web/woke/settings/credits.ts'
import { NAME, SHORT_NAME, TAGLINE, REPO, DOWNLOAD, DISCORD } from './site.js'
import { FOLDED, headlinesOf } from './features.js'
import SIZES from './shot-sizes.json'

const GAMES = [['poe1', 'PoE 1'], ['poe2', 'PoE 2']]
// The tallest a feature's picture gets on the page; a click shows it whole.
const TALLEST = 560

// The built page is PoE 1's; the head script (config.js) knows the asked game
// before the first paint, and `ready` shows the page once it is that game's.
const game = ref('poe1')
const ready = ref(false)
const open = ref(null)
// The feature picked in each subsection, by headline and name.
const picked = ref({})

const headlines = computed(() => headlinesOf(game.value).map(h => ({
  ...h,
  count: h.subs.reduce((n, s) => n + s.features.length, 0),
  subs: h.subs.map(s => ({ ...s, now: s.features.find(f => f.id === picked.value[`${h.id}/${s.name}`]) ?? s.features[0] }))
})))

const picture = (name) => withBase(`/f/${name}.webp`)
const size = (name) => SIZES[name] ?? [1100, 800]
const width = (name) => { const [w, h] = size(name); return { width: `${Math.round(Math.min(w, TALLEST * w / h))}px` } }

// Where a link points: a headline, or a feature under one.
function find (id) {
  const want = FOLDED[id] ?? id
  for (const h of headlines.value) {
    if (h.id === want) return { headline: h }
    const sub = h.subs.find(s => s.features.some(f => f.id === want))
    if (sub) return { headline: h, sub, feature: want }
  }
}

function setHash (id) {
  const url = new URL(location.href)
  url.hash = id
  history.replaceState(history.state, '', url)
}

async function show (id, behavior) {
  const at = find(id)
  if (!at) return
  open.value = at.headline.id
  if (at.feature) picked.value[`${at.headline.id}/${at.sub.name}`] = at.feature
  await nextTick()
  const row = document.getElementById(at.headline.id)
  const target = at.feature ? document.getElementById(at.feature).closest('.sub') : row
  target.scrollIntoView({ behavior })
}

// Opening a row closes the one above it: the row stays where it was clicked.
async function toggle (h, e) {
  const row = e.currentTarget.closest('.row')
  const before = row.getBoundingClientRect().top
  open.value = open.value === h.id ? null : h.id
  setHash(open.value ?? '')
  await nextTick()
  scrollBy({ top: row.getBoundingClientRect().top - before, behavior: 'instant' })
}

function pickLabel (h) {
  setHash(h.id)
  show(h.id, matchMedia('(prefers-reduced-motion: reduce)').matches ? 'instant' : 'smooth')
}

function pickFeature (h, s, f) {
  picked.value[`${h.id}/${s.name}`] = f.id
  setHash(f.id)
}

function pick (g) {
  if (g === game.value) return
  game.value = g
  document.documentElement.dataset.game = g
  try { localStorage.setItem('site.game', g) } catch {}
  const url = new URL(location.href)
  url.searchParams.set('game', g)
  if (!find(url.hash.slice(1))) url.hash = open.value ?? ''
  history.replaceState(history.state, '', url)
}

const viewer = ref(null)
const viewing = ref(null)
function view (f) {
  viewing.value = f
  viewer.value.showModal()
}

const onHash = () => show(location.hash.slice(1), 'instant')
onMounted(async () => {
  addEventListener('hashchange', onHash)
  const asked = document.documentElement.dataset.game
  if (asked === 'poe2') game.value = asked
  await nextTick()
  ready.value = true
  // A link to one feature: it is only there once its game is.
  if (!location.hash) return
  await document.fonts.ready
  // The router moves the page once more after this.
  requestAnimationFrame(() => requestAnimationFrame(onHash))
})
onBeforeUnmount(() => removeEventListener('hashchange', onHash))
</script>

<template>
  <div class="landing" :class="{ ready }">
    <header class="nav">
      <a class="name" href="#top" :aria-label="NAME"><span class="full">{{ NAME }}</span><span class="short">{{ SHORT_NAME }}</span></a>
      <div class="picker" role="group" aria-label="Game">
        <button v-for="[id, label] in GAMES" :key="id" type="button" :aria-pressed="id === game" @click="pick(id)">{{ label }}</button>
      </div>
      <a class="btn" :href="DOWNLOAD">Download</a>
    </header>

    <main id="top">
      <div class="top">
        <picture :key="game">
          <source media="(max-width: 700px)" :srcset="withBase(`/hero/${game}-hero-phone.webp`)">
          <img :src="withBase(`/hero/${game}-hero.webp`)" alt="" width="2130" height="900">
        </picture>
        <div class="intro">
          <h1>{{ TAGLINE }}</h1>
          <p class="lead">Price checks, loot filter, builds and map tools, drawn over the game. Free, for Windows 10 and up.</p>
          <p class="links">
            <a class="btn" :href="DOWNLOAD">Download</a>
            <a :href="REPO">Source on GitHub</a>
            <a :href="DISCORD">Discord</a>
          </p>
          <p class="note pc-only">Windows SmartScreen may warn on first run: click More info &gt; Run anyway.</p>
          <p class="note phone-only">On a phone? Open this page on your PC to install.</p>
        </div>
        <p class="how">Pick a label to see what's behind it.</p>
      </div>

      <nav :key="game" class="pile" aria-label="Features">
        <a v-for="(h, i) in headlines" :key="h.id" class="label vp-raw" :class="h.step" :style="{ '--i': i }" :href="`#${h.id}`" @click.prevent="pickLabel(h)">{{ h.name }}</a>
      </nav>

      <section v-for="h in headlines" :id="h.id" :key="h.id" class="row" :class="{ open: h.id === open }">
        <div class="head">
          <img class="thumb" :key="h.subs[0].features[0].shot" :src="picture(h.subs[0].features[0].shot)" width="180" height="92" alt="" loading="lazy" decoding="async">
          <div class="what">
            <h2><button type="button" class="label" :class="h.step" :aria-expanded="h.id === open" :aria-controls="`in-${h.id}`" @click="toggle(h, $event)">{{ h.name }}</button></h2>
            <p>{{ h.line }}</p>
          </div>
          <span class="count" aria-hidden="true">{{ h.id === open ? 'Close' : `${h.count} features` }}</span>
        </div>
        <div v-show="h.id === open" :id="`in-${h.id}`" class="subs">
          <div v-for="s in h.subs" :key="s.name" class="sub">
            <h3>{{ s.name }}</h3>
            <ul>
              <li v-for="f in s.features" :key="f.id"><a class="vp-raw" :href="`#${f.id}`" :aria-current="f === s.now ? 'true' : undefined" @click.prevent="pickFeature(h, s, f)">{{ f.name }}</a></li>
            </ul>
            <div class="shows">
              <div v-for="f in s.features" v-show="f === s.now" :id="f.id" :key="f.shot" class="feature">
                <button type="button" class="shot" :style="width(f.shot)" :aria-label="`Enlarge the ${f.name} picture`" @click="view(f)">
                  <img :src="picture(f.shot)" :width="size(f.shot)[0]" :height="size(f.shot)[1]" :alt="f.name" loading="lazy" decoding="async">
                </button>
                <p><span v-if="f.keys" class="keys"><kbd v-for="k in f.keys" :key="k">{{ k }}</kbd></span>{{ f.text }}</p>
              </div>
            </div>
          </div>
        </div>
      </section>
    </main>

    <p class="last"><a class="btn" :href="DOWNLOAD">Download</a></p>

    <section class="credits" aria-labelledby="credits-title">
      <h2 id="credits-title">Credits</h2>
      <p v-for="g in CREDIT_GROUPS" :key="g.id">
        <b>{{ g.title }}:</b>
        <template v-for="(c, i) in g.credits" :key="c.name">
          {{ ' ' }}<a :href="c.url">{{ c.name }}</a>{{ i < g.credits.length - 1 ? ',' : '' }}
        </template>
      </p>
    </section>

    <footer class="foot">
      <span>Built on <a href="https://github.com/SnosMe/awakened-poe-trade">Awakened PoE Trade</a> by SnosMe. Not affiliated with or endorsed by Grinding Gear Games.</span>
      <span class="foot-links">
        <a :href="withBase('/quick-start')">Help</a>
        <a :href="withBase('/faq')">FAQ</a>
        <a :href="REPO">GitHub</a>
        <a :href="DISCORD">Discord</a>
        <a :href="`${REPO}/blob/master/LICENSE`">MIT licence</a>
      </span>
    </footer>

    <dialog ref="viewer" class="viewer" :aria-label="viewing?.name" @click="viewer.close()" @close="viewing = null">
      <button type="button" class="viewer-close" autofocus>Close</button>
      <img v-if="viewing" :src="picture(viewing.shot)" :width="size(viewing.shot)[0]" :height="size(viewing.shot)[1]" :alt="viewing.name">
    </dialog>
  </div>
</template>

<style>
@font-face { font-family: 'Fontin SmallCaps'; src: url('../../../../renderer/src/assets/font/Fontin-SmallCaps-Hinted.ttf') format('truetype'); font-display: swap; }
@font-face { font-family: 'Barlow'; font-weight: 400; src: url('./fonts/barlow-400.woff2') format('woff2'); font-display: swap; }
@font-face { font-family: 'Barlow'; font-weight: 600; src: url('./fonts/barlow-600.woff2') format('woff2'); font-display: swap; }
/* The page is built as PoE 1's: PoE 2's visitors see it once it is theirs. */
html[data-game='poe2'] .landing:not(.ready) main { visibility: hidden; }
</style>

<style scoped>
.landing {
  --ground: #100e0d;
  --ink: #ece6dc;
  --dim: #aaa196;
  --gold: #c8a87a;
  --red: #e01b1b;
  --line: #322c26;
  --caps: 'Fontin SmallCaps', Georgia, serif;
  --side: 24px;
  min-height: 100vh;
  background: var(--ground);
  color: var(--ink);
  font: 400 17px/1.45 Barlow, system-ui, sans-serif;
  color-scheme: dark;
  overflow-x: clip;
}
:where(.landing) :where(h1, h2, h3, p) { margin: 0; font-weight: 400; text-wrap: pretty; }
:where(.landing) :where(button) { font: inherit; color: inherit; background: none; border: 0; padding: 0; cursor: pointer; }
:where(.landing) :where(img) { display: block; max-width: 100%; height: auto; }
.landing :focus-visible { outline: 2px solid #fff; outline-offset: 3px; }
.landing a { color: inherit; }

/* Name, game and Download stay on screen all the way down. */
.nav {
  position: sticky; top: 0; z-index: 5;
  display: flex; align-items: center; gap: 14px;
  height: 64px; padding: 0 var(--side);
  background: #100e0df5; border-bottom: 1px solid var(--line);
}
.name { margin-right: auto; font: 21px var(--caps); white-space: nowrap; text-decoration: none; }
.short { display: none; }
.picker { display: flex; border: 1px solid var(--gold); background: #000; }
.picker button { padding: 8px 16px; min-height: 40px; font: 17px var(--caps); color: var(--gold); white-space: nowrap; }
.picker button:hover { color: #fff; }
.picker [aria-pressed='true'], .picker [aria-pressed='true']:hover { background: var(--gold); color: #000; }
.landing .btn {
  display: inline-block; padding: 8px 18px;
  font: 18px/1.3 var(--caps); white-space: nowrap; text-decoration: none;
  background: #fff; color: var(--red); border: 2px solid var(--red);
}
.landing .btn:hover { background: var(--red); color: #fff; }

.top { position: relative; padding: 56px var(--side) 26px; text-align: center; }
.top > picture img {
  position: absolute; inset: 0 0 auto; width: 100%; height: calc(100% + 420px); object-fit: cover; object-position: 50% 30%;
  filter: brightness(.42);
  -webkit-mask: linear-gradient(#000 45%, #0000); mask: linear-gradient(#000 45%, #0000);
}
.intro, .how { position: relative; }
h1 { font: clamp(40px, 5.4vw, 76px)/1 var(--caps); color: #fff; }
.lead { margin: 16px auto 0; max-width: 46ch; font-size: 20px; }
.links { display: flex; flex-wrap: wrap; align-items: center; justify-content: center; gap: 10px 24px; margin-top: 22px; }
.links .btn { font-size: 22px; padding: 9px 26px; }
.note { margin-top: 12px; font-size: 15px; color: #c9c0b3; }
.landing .phone-only { display: none; }
.how { margin: 40px auto 0; font-size: 19px; color: #fff; }

.label {
  display: inline-block; padding: .38em .6em .42em; border: 1px solid;
  font: 400 var(--size, 19px)/1 var(--caps); white-space: nowrap; text-decoration: none;
}
.landing .tink { --size: 28px; background: #fff; color: var(--red); border-color: var(--red); }
.landing .big { --size: 24px; background: #e8622c; color: #000; border-color: #000; }
.landing .decent { --size: 21px; background: #d9a520; color: #000; border-color: #000; }
.landing .normal { --size: 19px; background: #cdb184; color: #000; border-color: #000; }

.pile {
  position: relative;
  display: flex; flex-wrap: wrap; align-items: center; align-content: center; justify-content: center; gap: 6px 7px;
  max-width: 1300px; margin: 0 auto; padding: 26px var(--side) 48px;
}
.pile .label { max-width: 100%; white-space: normal; animation: drop .45s calc(var(--i) * 35ms) both cubic-bezier(.2, 1.3, .5, 1); }
.pile .label:hover { outline: 2px solid #fff; outline-offset: 1px; z-index: 1; }
@keyframes drop { from { opacity: 0; transform: translateY(-60px); } }

.row { max-width: 1300px; margin: 0 auto; border-top: 1px solid var(--line); scroll-margin-top: 64px; }
.head { position: relative; display: grid; grid-template-columns: 180px 1fr auto; align-items: center; gap: 6px 22px; padding: 14px var(--side); }
.head:hover { background: #1a1714; }
.thumb { width: 180px; height: 92px; object-fit: cover; object-position: 50% 0; }
.what { display: grid; justify-items: start; gap: 8px; }
.head .label { white-space: normal; text-align: left; }
/* The whole row opens it. */
.head .label::after { content: ''; position: absolute; inset: 0; }
.what p { max-width: 64ch; color: #d2cabd; }
.count { font: 18px var(--caps); color: var(--gold); white-space: nowrap; }
.head:hover .count { color: #fff; }

.subs { padding: 8px var(--side) 40px; }
.sub { display: grid; grid-template-columns: minmax(0, 17rem) minmax(0, 1fr); gap: 14px 24px; align-items: start; padding-top: 18px; scroll-margin-top: 64px; }
.sub h3 { grid-column: 1 / -1; padding-bottom: 6px; border-bottom: 1px solid var(--line); font: 25px/1.1 var(--caps); color: #fff; }
.sub ul { margin: 0; padding: 0; list-style: none; }
.sub li a { display: block; padding: 7px 12px; border-left: 2px solid var(--line); color: #d2cabd; text-decoration: none; }
.sub li a:hover { color: #fff; }
.sub li a[aria-current] { border-color: var(--gold); background: #1f1b17; color: #fff; }
.shot { display: block; max-width: 100%; background: #000 !important; cursor: zoom-in !important; }
.shot img { width: 100%; }
.feature p { max-width: 70ch; margin-top: 10px; color: #d2cabd; }
.keys { display: inline-flex; gap: 4px; margin-right: 10px; }
kbd { padding: 4px 7px; font: 600 14px/1 Barlow, sans-serif; background: #2b2621; color: var(--ink); }

.last { padding: 44px var(--side) 60px; text-align: center; }
.last .btn { font-size: 22px; padding: 9px 26px; }
.credits { max-width: 1500px; margin: 0 auto; padding: 24px var(--side); border-top: 1px solid var(--line); font-size: 15px; color: var(--dim); }
.credits h2 { font: 21px var(--caps); color: var(--ink); }
.credits p { margin-top: 8px; }
.credits b { font-weight: 600; color: var(--ink); }
.foot { display: flex; flex-wrap: wrap; justify-content: space-between; gap: 10px 30px; max-width: 1500px; margin: 0 auto; padding: 18px var(--side) 40px; font-size: 15px; color: var(--dim); }
.foot-links { display: flex; flex-wrap: wrap; gap: 8px 20px; }

.viewer { width: 100vw; height: 100dvh; max-width: none; max-height: none; border: 0; padding: 64px 12px 24px; background: #050505f2; overflow: auto; cursor: zoom-out; }
.viewer[open] { display: grid; place-items: center; }
.viewer-close { position: fixed; top: 10px; right: 16px; z-index: 1; padding: 10px 18px !important; background: #2b2621 !important; color: #fff; }

@media (max-width: 800px) {
  .landing { --side: 14px; }
  .nav { height: 58px; gap: 10px; }
  .full { display: none; }
  .short { display: inline; font-size: 20px; }
  .picker button { min-height: 44px; padding: 8px 12px; }
  .landing .nav .btn { padding: 8px 12px; }
  .top { padding-top: 34px; }
  .lead { font-size: 18px; }
  .links { gap: 10px 16px; }
  .links a:not(.btn) { padding: 10px 0; }
  .landing .phone-only { display: block; }
  .landing .pc-only { display: none; }
  .how { margin-top: 26px; font-size: 17px; }
  .pile { padding-block: 18px 30px; gap: 7px 6px; }
  .pile .label, .head .label { font-size: calc(var(--size, 19px) * .84); padding-block: .6em .64em; }
  .row { scroll-margin-top: 58px; }
  .head { grid-template-columns: minmax(0, 1fr); }
  .thumb { display: none; }
  .count { font-size: 16px; }
  .sub { grid-template-columns: minmax(0, 1fr); scroll-margin-top: 58px; }
  .sub ul { display: flex; flex-wrap: wrap; gap: 7px; }
  .sub li a { display: flex; align-items: center; min-height: 42px; border: 1px solid var(--line); }
}
@media (prefers-reduced-motion: reduce) {
  .pile .label { max-width: 100%; white-space: normal; animation: none; }
}
</style>
