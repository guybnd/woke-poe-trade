// What build/notices.mjs adds to THIRD_PARTY_NOTICES.txt besides the npm
// packages it finds on its own: code we started from or ported, fonts, data,
// and game material. Add an entry when something new from outside comes in
// (and a row on Settings > Credits, renderer/src/web/woke/settings/credits.ts).
//
// `file` is a licence text, relative to the repo root. `notice` is printed
// when there is no file, or above it.

/** @typedef {{ name: string, url: string, license: string, notice?: string, file?: string }} Source */

/** @type {{ title: string, sources: Source[] }[]} */
export const SOURCE_GROUPS = [
  {
    title: 'Woke PoE Trade and the app it is built on',
    sources: [
      { name: 'Woke PoE Trade, built on Awakened PoE Trade by SnosMe', url: 'https://github.com/SnosMe/awakened-poe-trade', license: 'MIT', file: 'LICENSE' }
    ]
  },
  {
    title: 'Code we ported or copy',
    sources: [
      { name: 'Exile-UI', url: 'https://github.com/Lailloken/Exile-UI', license: 'MIT', file: 'renderer/src/web/woke/poe2/campaign/LICENSE-exile-ui.txt' },
      { name: 'exile-leveling', url: 'https://github.com/HeartofPhos/exile-leveling', license: 'MIT', file: 'renderer/src/web/woke/campaign/route/LICENSE-exile-leveling.txt' },
      { name: 'Exiled Exchange 2', url: 'https://github.com/Kvan7/Exiled-Exchange-2', license: 'MIT', file: 'main/build/notices/texts/exiled-exchange-2.txt' },
      { name: 'GemCheck', url: 'https://github.com/Lebedevsd/GemCheck', license: 'MIT', file: 'main/build/notices/texts/gemcheck.txt' },
      { name: 'poe-disenchant-tool', url: 'https://github.com/deronek/poe-disenchant-tool', license: 'MIT', file: 'main/build/notices/texts/poe-disenchant-tool.txt' },
      { name: 'Sidekick', url: 'https://github.com/Sidekick-Poe/Sidekick', license: 'MIT', file: 'main/build/notices/texts/sidekick.txt' },
      { name: 'NeverSink filters (PoE 1 and PoE 2) and alert sounds', url: 'https://github.com/NeverSinkDev/NeverSink-Filter', license: 'MIT', file: 'renderer/public/sounds/neversink/LICENSE.txt' },
      { name: 'Path of Building Community (item and mod data)', url: 'https://github.com/PathOfBuildingCommunity/PathOfBuilding', license: 'MIT', file: 'main/build/notices/texts/path-of-building.txt' },
      { name: 'RePoE and repoe-fork (game data)', url: 'https://github.com/repoe-fork/repoe', license: 'MIT', file: 'main/build/notices/texts/repoe.txt' }
    ]
  },
  {
    title: 'Native libraries',
    sources: [
      { name: 'electron-overlay-window', url: 'https://github.com/SnosMe/electron-overlay-window', license: 'MIT', file: 'main/native/overlay-window/source/LICENSE' },
      { name: 'uiohook-napi', url: 'https://github.com/SnosMe/uiohook-napi', license: 'MIT', file: 'main/native/uiohook/source/LICENSE' },
      {
        name: 'libuiohook (inside uiohook-napi.node)',
        url: 'https://github.com/kwhat/libuiohook',
        license: 'LGPL-3.0',
        notice: 'Copyright (C) 2006-2023 Alexander Barker. libuiohook, with changes by SnosMe, is built into resources\\app.asar.unpacked\\native\\uiohook\\prebuilds\\win32-x64\\uiohook-napi.node, which you may replace with your own build. The source it was built from, the changes and how to build it are in main/native of https://github.com/guybnd/woke-poe-trade; the originals are at https://github.com/kwhat/libuiohook and https://github.com/SnosMe/uiohook-napi. The GNU LGPL 3.0 and the GNU GPL 3.0 it builds on follow.',
        file: 'main/build/notices/texts/lgpl-3.0.txt'
      },
      { name: 'GNU General Public License 3.0 (part of the LGPL above)', url: 'https://www.gnu.org/licenses/gpl-3.0.html', license: 'GPL-3.0 text', file: 'main/build/notices/texts/gpl-3.0.txt' },
      { name: 'Tesseract (screen reading, resources\\cv-ocr) and OpenCV (whose colour and scaling sums our image code follows)', url: 'https://github.com/tesseract-ocr/tesseract', license: 'Apache-2.0', notice: 'Tesseract: Copyright Google and the Tesseract contributors, https://github.com/tesseract-ocr/tesseract, with its trained language data (*.traineddata), https://github.com/tesseract-ocr/tessdata_fast. OpenCV: Copyright (C) 2000-2024 OpenCV Foundation and contributors, https://github.com/opencv/opencv; its files no longer ship, but our image code for screen reading reproduces its colour conversion and scaling. All are under the Apache License 2.0:', file: 'main/build/notices/texts/apache-2.0.txt' }
    ]
  },
  {
    title: 'Fonts and art',
    sources: [
      { name: 'Exo 2', url: 'https://github.com/googlefonts/Exo-2.0', license: 'OFL-1.1', file: 'main/build/notices/texts/exo2.txt' },
      { name: 'Fontin and Fontin SmallCaps', url: 'https://www.exljbris.com/fontin.html', license: 'exljbris Free Font License', notice: 'Fontin by Jos Buivenga (exljbris), used under the exljbris Free Font License Agreement: https://www.exljbris.com/eula.html' },
      { name: 'Hero Patterns', url: 'https://heropatterns.com/', license: 'CC BY 4.0', notice: 'Background textures (Temple, Texture) by Steve Schoger, https://heropatterns.com/, under Creative Commons Attribution 4.0: https://creativecommons.org/licenses/by/4.0/' }
    ]
  },
  {
    title: 'Data',
    sources: [
      { name: 'Path of Exile Wiki', url: 'https://www.poewiki.net/', license: 'CC BY-NC-SA 3.0', notice: 'Drop sources (data/item-drop.json) and vault data (data/league/vaults.json) are made from the Path of Exile Wiki by its contributors, under Creative Commons Attribution-NonCommercial-ShareAlike 3.0 (https://creativecommons.org/licenses/by-nc-sa/3.0/). Those files are shared under the same licence.' },
      { name: 'Path of Exile 2 Wiki', url: 'https://www.poe2wiki.net/', license: 'CC BY-NC-SA 3.0', notice: 'PoE 2 uniques, bosses, and gem and stackable item text (data/poe2/uniques.json, data/poe2/bosses.json, data/poe2/item-text.json) are made from the Path of Exile 2 Wiki by its contributors, under Creative Commons Attribution-NonCommercial-ShareAlike 3.0 (https://creativecommons.org/licenses/by-nc-sa/3.0/). Those files are shared under the same licence.' },
      { name: 'poedb and poe2db', url: 'https://poedb.tw/', license: 'no licence published', notice: 'Delve and Temple mod tiers, map mod bonuses, bestiary and pantheon data (the delve: and incursion: rows of data/mod-tiers.json, data/map-bonuses.json, data/bestiary-data.json, data/pantheon-data.json, and for PoE 2 data/poe2/mod-tiers.json, data/poe2/corruption-special.json and data/runeshape-combinations.json) come from poedb.tw and poe2db.tw, with thanks.' },
      { name: 'divicards', url: 'https://github.com/shonya3/divicards-site', license: 'no licence published', notice: 'Divination card drop locations (data/card-drops.json) come from divicards by shonya3, with thanks.' },
      { name: 'Prohibited Library', url: 'https://docs.google.com/spreadsheets/d/1PmGES_e1on6K7O5ghHuoorEjruAVb7dQ5m7PGrW7t80', license: 'no licence published', notice: 'Stacked Deck card weights are a snapshot of the Prohibited Library\'s community research, with thanks.' }
    ]
  },
  {
    title: 'Grinding Gear Games',
    sources: [
      { name: 'Path of Exile game art, sounds and data', url: 'https://www.pathofexile.com/', license: '(c) Grinding Gear Games', notice: 'Path of Exile, its interface art, item art, alert and drop sounds, item and stat text and passive tree data are (c) Grinding Gear Games. Woke PoE Trade is an unofficial fan project, not affiliated with or endorsed by Grinding Gear Games.' }
    ]
  }
]
