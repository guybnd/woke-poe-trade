import json, sys
# Writes renderer/src/web/price-check/filters/wanted-mods-data.ts from curated.json (+ Guy's
# picks from the tuning page, picks.json: {"poe1-boots": {"mods": {text: "W"|"-"|"N"}}}) and pools.json.
import re
pools = json.load(open('pools.json', encoding='utf8'))
cur = json.load(open('curated.json', encoding='utf8'))
try: picks = json.load(open('picks.json', encoding='utf8'))
except FileNotFoundError: picks = {}
slug = lambda s: re.sub(r'[^a-z0-9]+', '-', s.lower()).strip('-')
out = {}
for game in ('poe1', 'poe2'):
    out[game] = {}
    for group, rows in pools[game].items():
        c = cur[game][group]
        st = {r['text']: '-' for r in rows}
        for t in c['W']: st[t] = 'W'
        for t in c['N']: st[t] = 'N'
        for t, s in (picks.get(f'{game}-{slug(group)}', {}).get('mods') or {}).items(): st[t] = s
        out[game][group] = {
            'wanted': [t for t, s in st.items() if s == 'W'],
            'never': [t for t, s in st.items() if s == 'N'],
            'share': {r['text']: r['share'] for r in rows},
        }
ts = '''// Generated from the wanted-mods tuning page (Guy, 2026-12-16): for each kind of
// rare gear, the mods buyers search for (wanted), the ones nobody does (never),
// and every mod's spawn weight share in % (low = rare), which breaks ties among
// the rest. Texts are stat refs without a leading "+". See wanted-mods.ts.
/* eslint-disable */
import type { WantedModTable } from './wanted-mods'

export const WANTED_MODS: WantedModTable = ''' + json.dumps(out, indent=1, ensure_ascii=False) + '\n'
open(sys.argv[1], 'w', encoding='utf8', newline='\n').write(ts)
print('ok', len(ts))
