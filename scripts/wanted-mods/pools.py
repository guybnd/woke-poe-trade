import json, re, sys, collections
# Per gear group: each single stat line's spawn weight share, from both games' mod files.
root = sys.argv[1]
GROUPS = {
  'poe1': {
    'Helmet': ['Helmet'], 'Body Armour': ['Body Armour'], 'Gloves': ['Gloves'], 'Boots': ['Boots'],
    'Shield': ['Shield'], 'Belt': ['Belt'], 'Amulet': ['Amulet'], 'Ring': ['Ring'], 'Quiver': ['Quiver'],
    'Attack weapon': ['Claw', 'Dagger', 'One Hand Axe', 'One Hand Mace', 'One Hand Sword', 'Thrusting One Hand Sword',
                      'Two Hand Axe', 'Two Hand Mace', 'Two Hand Sword', 'Warstaff', 'Bow'],
    'Caster weapon': ['Wand', 'Sceptre', 'Rune Dagger', 'Staff'],
  },
  'poe2': {
    'Helmet': ['Helmet'], 'Body Armour': ['Body Armour'], 'Gloves': ['Gloves'], 'Boots': ['Boots'],
    'Shield': ['Shield', 'Buckler'], 'Focus': ['Focus'], 'Belt': ['Belt'], 'Amulet': ['Amulet'], 'Ring': ['Ring'],
    'Quiver': ['Quiver'],
    'Attack weapon': ['One Hand Mace', 'Two Hand Mace', 'Spear', 'Warstaff', 'Talisman', 'Bow', 'Crossbow', 'TrapTool'],
    'Caster weapon': ['Wand', 'Staff', 'Sceptre'],
  },
}
FILES = {'poe1': 'renderer/public/data/craft-mods.json', 'poe2': 'renderer/public/data/poe2/mod-tiers.json'}

def norm (line):
    line = re.sub(r'\[[^|\]]*\|([^\]]*)\]', r'\1', line)
    line = re.sub(r'\[([^\]]*)\]', r'\1', line)
    line = re.sub(r'\(?-?[\d.]+(-[\d.]+)?\)?', '#', line)
    return line.lstrip('+').strip()

out = {}
for game, groups in GROUPS.items():
    d = json.load(open(root + '/' + FILES[game], encoding='utf8'))
    T = d['texts']
    out[game] = {}
    for group, classes in groups.items():
        w = collections.Counter(); gen = {}; best = {}
        kinds = [c for c in d['classes'].values() if c['cls'] in classes]
        for c in kinds:
            for m in c['mods']:
                for line in T[m[3]].split('\n'):
                    k = norm(line)
                    w[k] += m[5]
                    gen[k] = 'prefix' if m[0] == 1 else 'suffix'
        tot = sum(w.values()) or 1
        out[game][group] = sorted(
            [{'text': k, 'gen': gen[k], 'share': round(100 * v / tot, 2)} for k, v in w.items() if v > 0],
            key=lambda r: -r['share'])
json.dump(out, open(sys.argv[2], 'w', encoding='utf8'), indent=1)
for g in out:
    for grp, rows in out[g].items(): print(g, grp, len(rows))
