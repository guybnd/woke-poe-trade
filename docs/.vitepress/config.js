import { defineConfig } from 'vitepress'
import { readFileSync } from 'node:fs'
import { NAME, TAGLINE, DESCRIPTION, REPO, RELEASES, DISCORD, BASE, SITE_URL } from './theme/landing/site.js'

// The app's version, so download links name the right files.
const APP_VERSION = JSON.parse(readFileSync(new URL('../../main/package.json', import.meta.url), 'utf8')).version
export default defineConfig({
  title: NAME,
  // The landing page's sticky bars.
  scrollOffset: 112,
  description: DESCRIPTION,
  base: BASE,
  // Not MPA: the landing page's game picker and Strictness need Vue running in the browser.
  mpa: false,
  // The landing page reads the app's fonts and credits (renderer/).
  vite: {
    server: { fs: { allow: ['..'] } },
    // %NAME% and %REPO% in the help pages are the app's (landing/site.js).
    plugins: [{
      name: 'site-names',
      enforce: 'pre',
      transform: (code, id) => id.endsWith('.md') ? code.replaceAll('%NAME%', NAME).replaceAll('%REPO%', REPO) : undefined
    }]
  },
  transformPageData (page) {
    if (page.frontmatter.layout === 'landing') return { title: NAME, titleTemplate: TAGLINE }
  },
  head: [
    ['link', { rel: 'shortcut icon', type: 'image/png', href: `${BASE}favicon.png` }],
    ['meta', { name: 'theme-color', content: '#100e0d' }],
    ['meta', { property: 'og:image', content: `${SITE_URL}shots/readme-banner.webp` }],
    // ?game=poe2 opens on that game: known before the first paint, so the other game's features never flash.
    ['script', {}, "try{var g=(new URLSearchParams(location.search).get('game')||'').replace(/^([12])$/,'poe$1');if(g!=='poe1'&&g!=='poe2')g=localStorage.getItem('site.game')||'poe1';document.documentElement.dataset.game=g}catch(e){}"]
  ],
  markdown: {
    theme: 'light-plus',
    attrs: {
      leftDelimiter: '{:',
      rightDelimiter: '}'
    }
  },
  themeConfig: {
    // logo: 'TODO', https://github.com/vuejs/vitepress/issues/1401
    appVersion: APP_VERSION,
    github: {
      releasesUrl: RELEASES
    },
    socialLinks: [
      {
        text: 'Home',
        color: '#8a6420',
        link: BASE
      },
      {
        text: 'GitHub',
        color: '#181717',
        link: REPO
      },
      {
        text: 'Discord',
        color: '#5865f2',
        link: DISCORD
      }
    ],
    sidebar: [
      {
        items: [{
          text: 'Download',
          link: '/download'
        }, {
          text: 'Quick Start',
          link: '/quick-start'
        }, {
          text: 'Tools',
          link: '/tools'
        }]
      },
      {
        items: [{
          text: 'Chat commands',
          link: '/chat-commands'
        }, {
          text: 'OCR Guide',
          link: '/ocr-guide'
        }]
      },
      {
        items: [{
          text: 'Common issues',
          link: '/issues'
        }, {
          text: 'FAQ',
          link: '/faq'
        }]
      }
    ]
  }
})
