"""Saves the window on a screen of ours as a picture, once it stops changing.
picture.py <the screen's file> <out.png> <display>"""
import hashlib, struct, subprocess, sys, time
from PIL import Image

def window():
    """Where the app's window is on the screen, or None before there is one."""
    found = subprocess.run(['xdotool', 'search', '--onlyvisible', '--name', 'woke-look'], capture_output=True, text=True).stdout.split()
    if not found:
        return None
    said = subprocess.run(['xdotool', 'getwindowgeometry', '--shell', found[-1]], capture_output=True, text=True).stdout
    at = dict(line.split('=') for line in said.split() if '=' in line)
    return tuple(int(at[k]) for k in ('X', 'Y', 'WIDTH', 'HEIGHT')) if 'WIDTH' in at else None


def pixels(screen, box):
    raw = open(screen, 'rb').read()
    head = struct.unpack('>25I', raw[:100])
    start, wide, high, line = head[0] + head[19] * 12, head[4], head[5], head[12]
    full = Image.frombuffer('RGB', (wide, high), raw[start:start + line * high], 'raw', 'BGRX', line, 1)
    x, y, w, h = box
    return full.crop((x, y, min(x + w, wide), min(y + h, high)))


if __name__ == '__main__':
    screen, out, display = sys.argv[1:]
    end, last, since = time.time() + 1500, None, time.time()
    shown = None
    while time.time() < end:
        box = window()
        if box:
            now = pixels(screen, box)
            mark = hashlib.md5(now.tobytes()).digest()
            if mark != last:
                last, since, shown = mark, time.time(), now
            plain = len(now.resize((64, 64)).getcolors(4096)) < 4
            first = time.time() - since
            # Hints come after a rest; an empty window may still be loading.
            if first > (6 if plain else 1.2):
                shown.save(out)
                print(f'{out} {shown.width}x{shown.height}')
                sys.exit(0)
        time.sleep(.1)
    sys.exit('the window never came to rest')
