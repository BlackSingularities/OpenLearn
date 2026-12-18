"""Czytnik plików SketchUp 2026 (.skp) do pomiarów.

Program nie wczytuje cudzych ani gotowych siatek – modele A320 są budowane w kodzie z równań i tablic.
Ten skrypt wyciąga z modeli referencyjnych właściciela projektu geometrię do mierzenia (przekroje kadłuba,
obrysy skrzydła i usterzenia, położenia elementów) i zapisuje ją jako trójkąty w metrach.

Plik .skp 2026 to nagłówek UTF-16 i archiwum ZIP; geometria jest w `model.dat`: zagnieżdżone rekordy
(znacznik u16, długość u32, treść). Ważniejsze rekordy:

  01f4/01f6/1388       encje modelu (najwyższy poziom)
  01f4/01f9/1770/1771  definicje komponentów i grup: 157c (1388 – encje, 157e – nazwa)
  01f4/01f7            materiały: 32c8 (32cc – nazwa)
  encje 1388:          07d0/05dc/05de – identyfikator, 1389 – wierzchołki (09c4: 09c5 = 3×f64, cale),
                       138a – krawędzie (0bb8: 0bb9, 0bba – wierzchołki), 138b – ściany (0dac: 0daf – materiał,
                       0dae – pętle 1195 z użyciami krawędzi: 0fa1 – krawędź, 0fa2 – odwrócona),
                       138c – grupy (1964), 138d – wystąpienia komponentów (1d4c/1964)
  wystąpienie 1964:    1966 – 13×f64 (osie X, Y, Z, początek, w), 1967 – identyfikator definicji
Identyfikatory to liczby little-endian o długości rekordu (1–3 bajty).

  python skp.py <plik.skp> <wynik.npz>     → tris (N×3×3, m), mat (N), path (N), paths, mats
"""

import io
import struct
import sys
import zipfile

import mapbox_earcut as ec
import numpy as np

INCH = 0.0254


class Skp:
    def __init__(self, path):
        raw = open(path, 'rb').read()
        z = zipfile.ZipFile(io.BytesIO(raw[raw.find(b'PK\x03\x04'):]))
        self.d = z.read('model.dat')
        top = self.child(0, len(self.d), 0x01f4)
        self.mats = {}
        mt = self.child(*top, 0x01f7)
        if mt:
            for _, v, l in self.kids(*mt):
                for _, v2, l2 in self.kids(v, l):
                    for t3, v3, l3 in self.kids(v2, l2):
                        if t3 == 0x32c8:
                            nm = self.child(v3, l3, 0x32cc)
                            self.mats[self.eid(v3, l3)] = self.raw(nm).decode('utf-8', 'replace') if nm else '?'
        self.defs = {}
        df = self.path(top, [0x01f9, 0x1770, 0x1771])
        if df:
            for t, v, l in self.kids(*df):
                if t != 0x157c:
                    continue
                ent = self.child(v, l, 0x1388)
                nm = self.child(v, l, 0x157e)
                if ent:
                    self.defs[self.eid(*ent)] = (self.raw(nm).decode('utf-8', 'replace') if nm else '?', ent)
        self.root = self.path(top, [0x01f6, 0x1388])

    # ---------------------------------------------------------------- rekordy
    def kids(self, off, ln):
        d, end, out = self.d, off + ln, []
        while off + 6 <= end:
            tag, l = struct.unpack_from('<HI', d, off)
            if off + 6 + l > end:
                return []
            out.append((tag, off + 6, l))
            off += 6 + l
        return out if off == end else []

    def child(self, v, l, tag):
        for t, a, b in self.kids(v, l):
            if t == tag:
                return a, b
        return None

    def path(self, p, tags):
        for t in tags:
            if p is None:
                return None
            p = self.child(*p, t)
        return p

    def raw(self, p):
        return self.d[p[0]:p[0] + p[1]]

    def num(self, p):
        return int.from_bytes(self.raw(p), 'little') if p else None

    def eid(self, v, l):
        h = self.child(v, l, 0x07d0) or (v, l)
        x = self.child(*h, 0x05dc)
        return self.num(self.child(*x, 0x05de)) if x else None

    # ---------------------------------------------------------------- geometria
    def entities(self, ent):
        """Wierzchołki, ściany (lista pętli wierzchołków, materiał) i wystąpienia (macierz 4×4, definicja)."""
        V, E, F, I = {}, {}, [], []
        for t, v, l in self.kids(*ent):
            if t == 0x1389:
                for _, a, b in self.kids(v, l):
                    p = self.child(a, b, 0x09c5)
                    V[self.eid(a, b)] = struct.unpack_from('<3d', self.d, p[0])
            elif t == 0x138a:
                for _, a, b in self.kids(v, l):
                    E[self.eid(a, b)] = (self.num(self.child(a, b, 0x0bb9)), self.num(self.child(a, b, 0x0bba)))
            elif t == 0x138b:
                for _, a, b in self.kids(v, l):
                    mat = self.num(self.child(a, b, 0x0daf))
                    loops = []
                    lp = self.child(a, b, 0x0dae)
                    for _, c, e in self.kids(*lp) if lp else []:
                        for t4, c2, e2 in self.kids(c, e):
                            if t4 != 0x1195:
                                continue
                            loop = []
                            for _, c3, e3 in self.kids(c2, e2):
                                ed = self.num(self.child(c3, e3, 0x0fa1))
                                rv = self.d[self.child(c3, e3, 0x0fa2)[0]]
                                loop.append((ed, rv))
                            loops.append(loop)
                    F.append((mat, loops))
            elif t in (0x138c, 0x138d):
                for t2, a, b in self.kids(v, l):
                    i = (a, b) if t2 == 0x1964 else self.child(a, b, 0x1964)
                    if not i:
                        continue
                    m = struct.unpack_from('<13d', self.d, self.child(*i, 0x1966)[0])
                    M = np.eye(4)
                    M[:3, 0], M[:3, 1], M[:3, 2], M[:3, 3] = m[0:3], m[3:6], m[6:9], m[9:12]
                    M[:3] /= m[12] if m[12] else 1.0
                    I.append((M, self.num(self.child(*i, 0x1967))))
        return V, E, F, I

    def triangles(self):
        """Wszystkie trójkąty modelu w metrach: (tris, mat, path, paths)."""
        tris, mats, pids, paths = [], [], [], ['']
        cache = {}

        def faces(ent):
            key = ent
            if key in cache:
                return cache[key]
            V, E, F, I = self.entities(ent)
            out = []
            for mat, loops in F:
                polys = []
                try:
                    for loop in loops:
                        vs = [(E[ed][1] if rv else E[ed][0]) for ed, rv in loop]
                        polys.append(np.array([V[x] for x in vs]))
                except KeyError:
                    continue
                if not polys or len(polys[0]) < 3:
                    continue
                P = polys[0]
                n = np.zeros(3)
                for k in range(len(P)):
                    a, b = P[k], P[(k + 1) % len(P)]
                    n += [(a[1] - b[1]) * (a[2] + b[2]), (a[2] - b[2]) * (a[0] + b[0]), (a[0] - b[0]) * (a[1] + b[1])]
                ax = int(np.argmax(abs(n)))
                keep = [k for k in range(3) if k != ax]
                allp = np.vstack(polys)
                try:
                    idx = ec.triangulate_float64(allp[:, keep], np.cumsum([len(p) for p in polys]).astype(np.uint32))
                except Exception:
                    continue
                if len(idx):
                    out.append((allp[np.array(idx).reshape(-1, 3)], mat))
            cache[key] = (out, I)
            return cache[key]

        def walk(ent, M, path, depth):
            out, I = faces(ent)
            if out:
                pid = len(paths)
                paths.append(path)
                for t, mat in out:
                    h = np.concatenate([t, np.ones(t.shape[:2] + (1,))], -1) @ M.T
                    tris.append(h[..., :3])
                    mats.append(np.full(len(t), -1 if mat is None else mat))
                    pids.append(np.full(len(t), pid))
            if depth > 24:
                return
            for Mi, di in I:
                if di in self.defs:
                    name, sub = self.defs[di]
                    walk(sub, M @ Mi, path + '/' + name, depth + 1)

        walk(self.root, np.eye(4), '', 0)
        T = np.vstack(tris) * INCH if tris else np.zeros((0, 3, 3))
        return T, np.concatenate(mats) if mats else np.zeros(0, int), np.concatenate(pids) if pids else np.zeros(0, int), paths


if __name__ == '__main__':
    s = Skp(sys.argv[1])
    T, mat, pid, paths = s.triangles()
    np.savez_compressed(sys.argv[2], tris=T.astype(np.float32), mat=mat, path=pid, paths=np.array(paths), mats=np.array([f'{k}={v}' for k, v in s.mats.items()]))
    lo, hi = T.reshape(-1, 3).min(0), T.reshape(-1, 3).max(0)
    print(f'{len(T)} trójkątów, {len(paths) - 1} ścieżek komponentów, {len(s.defs)} definicji; zakres [m] {lo.round(2)} … {hi.round(2)}')
