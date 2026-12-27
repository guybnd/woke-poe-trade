"""Every new picture of the open window, to whoever reads this program: its length in 4 bytes, then a PNG.
follow.py <the folder of the open window>
What comes in is done in the window: a line "click x y", "right x y" or "scroll x y lines", in the picture's own pixels.
It ends when nothing comes in any more, and waits when no window is open."""
import hashlib, io, os, select, struct, subprocess, sys, time
import picture

live = sys.argv[1]
out, last, sent = sys.stdout.buffer, None, None


def do(line, box):
    what, *n = line.split()
    n = [int(v) for v in n]
    x, y = min(max(n[0], 0), box[2] - 1), min(max(n[1], 0), box[3] - 1)
    move = ['mousemove', str(box[0] + x), str(box[1] + y)]
    if what in ('click', 'right'):
        subprocess.run(['xdotool', *move, 'click', '1' if what == 'click' else '3'])
    elif what == 'scroll' and n[2]:
        subprocess.run(['xdotool', *move, 'click', '--repeat', str(min(abs(n[2]), 30)), '4' if n[2] > 0 else '5'])


left, box, looked = b'', None, 0
while True:
    if select.select([0], [], [], 0.15)[0]:
        got = os.read(0, 4096)
        if not got:
            break
        *lines, left = (left + got).split(b'\n')
        for line in lines:
            try:
                if box:
                    do(line.decode(), box)
            except (ValueError, IndexError):
                pass
    try:
        # Asking where the window is costs more than looking at the screen.
        if not box or time.time() - looked > 2:
            os.environ['DISPLAY'] = ':' + open(live + '/display').read().strip()
            box, looked = picture.window(), time.time()
        if not box:
            continue
        now = picture.pixels(live + '/Xvfb_screen0', box)
    except (OSError, struct.error, ValueError):
        box = None
        continue
    mark = hashlib.md5(now.tobytes()).digest()
    # Twice the same: not in the middle of a drawing.
    if mark == last and mark != sent:
        png = io.BytesIO()
        now.save(png, 'PNG', compress_level=1)
        try:
            out.write(struct.pack('>I', png.tell()) + png.getvalue())
            out.flush()
        except BrokenPipeError:
            break
        sent = mark
    last = mark
