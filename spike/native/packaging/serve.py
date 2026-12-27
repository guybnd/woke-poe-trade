#!/usr/bin/env python3
"""A local stand-in for the release page, for update tests: python3 serve.py <folder> [port].

<folder>/<version>/ holds one release each; the highest version is the newest,
or the one named in <folder>/newest.txt. Listens on this PC only."""
import http.server, os, re, sys

root, port = os.path.abspath(sys.argv[1]), int(sys.argv[2]) if len(sys.argv) > 2 else 8765

def newest():
    try:
        with open(os.path.join(root, "newest.txt"), encoding="utf-8") as f: return f.read().strip()
    except OSError:
        all = [d for d in os.listdir(root) if re.fullmatch(r"\d+\.\d+\.\d+", d)]
        return max(all, key=lambda d: [int(n) for n in d.split(".")])

class One(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    def do_GET(self):
        m = re.fullmatch(r"/(latest|\d+\.\d+\.\d+)/([\w.-]+)", self.path)
        file = m and os.path.join(root, newest() if m[1] == "latest" else m[1], m[2])
        if not file or not os.path.isfile(file):
            self.send_response(404); self.send_header("Content-Length", "0"); self.end_headers(); return
        size = os.path.getsize(file)
        r = re.fullmatch(r"bytes=(\d+)-(\d+)", self.headers.get("Range", ""))
        a, b = (int(r[1]), min(int(r[2]) + 1, size)) if r else (0, size)
        self.send_response(206 if r else 200)
        if r: self.send_header("Content-Range", f"bytes {a}-{b - 1}/{size}")
        self.send_header("Content-Length", str(b - a)); self.end_headers()
        with open(file, "rb") as f:
            f.seek(a); left = b - a
            while left > 0:
                part = f.read(min(1 << 18, left))
                if not part: break
                self.wfile.write(part); left -= len(part)

print(f"{root} at http://127.0.0.1:{port}, newest {newest()}", flush=True)
http.server.ThreadingHTTPServer(("127.0.0.1", port), One).serve_forever()
