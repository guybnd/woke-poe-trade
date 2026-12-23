<script setup>
// The landing page (index.md, layout: landing), "Loot pile": every feature of
// the picked game drops as a loot label, coloured and sized by how much it
// matters. Strictness hides the small ones, as it does in the game, and a label
// jumps to its card in the wall below. Features and texts are in features.js,
// pictures in shots.json, the app's name and links in site.js.
import { computed, nextTick, onMounted, ref } from 'vue'
import { withBase } from 'vitepress'
import { CREDIT_GROUPS } from '../../../../renderer/src/web/woke/settings/credits.ts'
import { NAME, SHORT_NAME, TAGLINE, REPO, DOWNLOAD, DISCORD } from './site.js'
import { AREAS, STEPS, featuresOf } from './features.js'
import SIZES from './shot-sizes.json'

const LEVELS = ['Soft', 'Regular', 'Strict', 'Very strict', 'Uber strict']
const GAMES = [['poe1', 'PoE 1'], ['poe2', 'PoE 2']]
// How many labels a phone shows before "Show all".
const PHONE_LABELS = 26

// The built page is PoE 1's; the head script (config.js) knows the asked game
// before the first paint, and `ready` shows the page once it is that game's.
const game = ref('poe1')
const ready = ref(false)
const strictness = ref(0)
const allLabels = ref(false)

const all = computed(() => featuresOf(game.value))
const shown = computed(() => all.value.filter(f => STEPS.indexOf(f.step) >= strictness.value))
const groups = computed(() => AREAS
  .map(a => ({ ...a, features: shown.value.filter(f => f.area === a.id) }))
  .filter(a => a.features.length))

// A pile, not a list: the order is mixed, the same on every visit. The biggest
// labels come first on a phone, which shows only some.
const mixed = (id) => { let h = 7; for (const c of id) h = (h * 31 + c.charCodeAt(0)) % 9973; return h }
const pile = computed(() => {
  const rows = [...shown.value].sort((a, b) => mixed(a.id) - mixed(b.id))
  const first = new Set([...rows].sort((a, b) => STEPS.indexOf(b.step) - STEPS.indexOf(a.step)).slice(0, PHONE_LABELS))
  return rows.map(f => ({ ...f, more: !first.has(f) }))
})

const picture = (name) => withBase(`/f/${name}.webp`)
const size = (name) => SIZES[name] ?? [1100, 800]

function pick (g) {
  if (g === game.value) return
  game.value = g
  document.documentElement.dataset.game = g
  try { localStorage.setItem('site.game', g) } catch {}
  const url = new URL(location.href)
  url.searchParams.set('game', g)
  if (!all.value.some(f => `#${f.id}` === url.hash)) url.hash = ''
  history.replaceState(history.state, '', url)
}

const viewer = ref(null)
const viewing = ref(null)
function view (f) {
  viewing.value = f
  viewer.value.showModal()
}

onMounted(async () => {
  const asked = document.documentElement.dataset.game
  if (asked === 'poe2') game.value = asked
  await nextTick()
  ready.value = true
  // A link to one feature: its card is only there once its game is.
  const target = location.hash && document.getElementById(location.hash.slice(1))
  if (!target) return
  await document.fonts.ready
  // The browser moves the page once more for the cards that changed above it.
  requestAnimationFrame(() => requestAnimationFrame(() => target.scrollIntoView()))
})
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
        <p class="how">Every label below is a feature. The bigger and brighter it is, the more it matters. Pick one to see it.</p>
      </div>

      <div class="bar">
        <label for="strictness">Strictness</label>
        <input id="strictness" v-model.number="strictness" type="range" min="0" :max="LEVELS.length - 1" :aria-valuetext="LEVELS[strictness]">
        <output for="strictness"><b>{{ LEVELS[strictness] }}</b> {{ shown.length === all.length ? `All ${all.length} features` : `${shown.length} of ${all.length} features` }}</output>
        <span class="bar-how">Hides the small labels, as a loot filter does with drops.</span>
      </div>

      <nav :key="game" class="pile" :class="{ all: allLabels }" aria-label="Features">
        <a v-for="(f, i) in pile" :key="f.id" class="label" :class="[f.step, { more: f.more }]" :style="{ '--i': i }" :href="`#${f.id}`">{{ f.name }}</a>
        <button v-if="pile.some(f => f.more)" type="button" class="show-all" @click="allLabels = !allLabels">{{ allLabels ? 'Show fewer' : `Show all ${pile.length}` }}</button>
      </nav>

      <section v-for="g in groups" :key="g.id" class="area" :aria-labelledby="`area-${g.id}`">
        <h2 :id="`area-${g.id}`">{{ g.name }}</h2>
        <div class="wall">
          <article v-for="f in g.features" :id="f.id" :key="f.id">
            <h3><span class="label" :class="f.step">{{ f.name }}</span><span v-if="f.keys" class="keys"><kbd v-for="k in f.keys" :key="k">{{ k }}</kbd></span></h3>
            <button type="button" class="shot" :aria-label="`Enlarge the ${f.name} picture`" @click="view(f)">
              <img :key="f.shot" :src="picture(f.shot)" :width="size(f.shot)[0]" :height="size(f.shot)[1]" :alt="f.name" loading="lazy" decoding="async">
            </button>
            <p>{{ f.text }}</p>
          </article>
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

.bar {
  position: sticky; top: 64px; z-index: 4;
  display: flex; flex-wrap: wrap; align-items: center; justify-content: center; gap: 4px 18px;
  padding: 9px var(--side);
  background: #100e0df5; border-block: 1px solid var(--line);
}
.bar label { font: 19px var(--caps); }
.bar input { width: 260px; height: 32px; accent-color: #cdb184; cursor: pointer; }
.bar output { min-width: 15.5em; color: var(--dim); font-variant-numeric: tabular-nums; }
.bar output b { margin-right: 6px; font-weight: 600; color: var(--ink); }
.bar-how { color: var(--dim); }

.label {
  display: inline-block; padding: .38em .6em .42em; border: 1px solid;
  font: 400 var(--size, 19px)/1 var(--caps); white-space: nowrap; text-decoration: none;
}
.landing .tink { --size: 28px; background: #fff; color: var(--red); border-color: var(--red); }
.landing .big { --size: 24px; background: #e8622c; color: #000; border-color: #000; }
.landing .decent { --size: 21px; background: #d9a520; color: #000; border-color: #000; }
.landing .normal { --size: 19px; background: #cdb184; color: #000; border-color: #000; }
.landing .small { --size: 17px; background: #000c; color: #d8c39a; border-color: #8f7a52; }

.pile {
  position: relative;
  display: flex; flex-wrap: wrap; align-items: center; align-content: center; justify-content: center; gap: 6px 7px;
  max-width: 1500px; margin: 0 auto; padding: 26px var(--side) 40px;
}
.pile .label { animation: drop .45s calc(var(--i) * 9ms) both cubic-bezier(.2, 1.3, .5, 1); }
.pile .label:hover { outline: 2px solid #fff; outline-offset: 1px; z-index: 1; }
@keyframes drop { from { opacity: 0; transform: translateY(-60px); } }
.landing .show-all { display: none; }

.area { max-width: 1500px; margin: 0 auto; padding: 34px var(--side) 0; }
.area h2 { padding-bottom: 8px; border-bottom: 1px solid var(--line); font: 34px/1.1 var(--caps); color: #fff; }
.wall { columns: 3 340px; column-gap: 28px; padding-top: 26px; }
article { break-inside: avoid; padding-bottom: 38px; text-align: center; scroll-margin-top: 134px; }
article h3 { display: flex; flex-wrap: wrap; align-items: center; justify-content: center; gap: 6px 10px; }
article h3 .label { white-space: normal; }
.keys { display: inline-flex; gap: 4px; }
kbd { padding: 5px 8px; font: 600 14px/1 Barlow, sans-serif; background: #2b2621; color: var(--ink); }
.shot { display: block; width: 100%; margin-top: 10px !important; background: #000 !important; cursor: zoom-in !important; }
.shot img { width: 100%; max-height: 560px; object-fit: cover; object-position: 50% 0; }
article p { margin-top: 10px; text-align: left; color: #d2cabd; }

.last { padding: 20px var(--side) 60px; text-align: center; }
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
  .bar { position: relative; top: 0; justify-content: flex-start; }
  .bar input { flex: 1; width: auto; min-width: 0; height: 44px; }
  .bar output { width: 100%; }
  .pile { padding-block: 18px 26px; gap: 7px 6px; }
  .pile .label { font-size: calc(var(--size, 19px) * .84); padding-block: .6em .64em; }
  .pile:not(.all) .label.more { display: none; }
  .landing .show-all { display: block; width: 100%; min-height: 46px; margin-top: 8px; font: 18px var(--caps); color: var(--gold); border: 1px solid var(--gold); }
  .area h2 { font-size: 28px; }
  .area { padding-top: 24px; }
  article { scroll-margin-top: 76px; }
}
@media (prefers-reduced-motion: reduce) {
  .pile .label { animation: none; }
}
</style>
