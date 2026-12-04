"""Wycina z modelu kabiny (OBJ8 z X-Plane, autorski mod kabiny A350) skorupę wnętrza i zapisuje ją jako
klocki do składania kabiny A350-1000 (`assets/kabina.bin`):

  0 PRZĘSŁO – wycinek ściany z jednym oknem, schowkami bocznymi i sufitem (jedna podziałka okien),
  1 DRZWI   – odcinek przy drzwiach (obramowanie drzwi i gładkie ściany po obu stronach),
  2 SUFIT   – panel sufitu pośrodku (tam, gdzie nie ma schowków środkowych),
  3 SCHOWEK – jeden schowek środkowy,
  4, 5      – skrzydło drzwi od środka (lewe i prawe, zamknięte) – program dokleja je do ruchomych drzwi.

Mod jest dla A350-900 (krótszy kadłub), dlatego nie da się go przenieść w całości – program składa kabinę
-1000 z tych klocków: przęsło w miejscu każdego okna, odcinek drzwiowy przy każdych drzwiach.

Osie moda: x w prawo, y w górę, z do tyłu. Zapisywane są w nich (y od podłogi, z od środka klocka).
Format (little-endian): `OLCB`, liczba klocków; dla każdego: liczba wierzchołków, liczba indeksów, długość
klocka (f32), potem wierzchołki (położenie 3 × f32, normalna 3 × f32, u, v jako 2 × u16; v od góry obrazka)
i indeksy (u32).

    python kabina.py <cabin.obj> <wyjście kabina.bin>
"""
import struct
import sys

import numpy as np
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import connected_components

# podłoga kabiny w modzie
FLOOR_Y = 3.47


def parse(path):
    V, I, tris = [], [], []
    for ln in open(path):
        if ln.startswith('VT '):
            V.append([float(t) for t in ln.split()[1:9]])
        elif ln.startswith('IDX10 '):
            I.extend(int(t) for t in ln.split()[1:])
        elif ln.startswith('IDX '):
            I.append(int(ln.split()[1]))
        elif ln.startswith('TRIS '):
            a, b = ln.split()[1:3]
            tris.append((int(a), int(b)))
    return np.array(V, np.float64), np.array(I, np.int64), tris


def components(V, T):
    """Spójne bryły (wierzchołki łączone po położeniu, bo szwy UV je rozdzielają)."""
    pos = np.round(V[:, :3] * 2000).astype(np.int64)
    _, uid = np.unique(pos, axis=0, return_inverse=True)
    uid = uid.ravel()
    Tu = uid[T]
    n = uid.max() + 1
    r = np.concatenate([Tu[:, 0], Tu[:, 1]])
    c = np.concatenate([Tu[:, 1], Tu[:, 2]])
    _, lab = connected_components(coo_matrix((np.ones(len(r)), (r, c)), shape=(n, n)), directed=False)
    return lab[Tu[:, 0]]


def clip(tris, z0, z1):
    """Trójkąty (n × 3 × 8) przycięte do plastra z0 ≤ z ≤ z1, z przeliczonymi normalnymi i UV."""
    out = []
    for t in tris:
        zs = t[:, 2]
        if zs.max() <= z0 or zs.min() >= z1:
            continue
        poly = list(t)
        for plane, sgn in ((z0, 1.0), (z1, -1.0)):
            res = []
            for i in range(len(poly)):
                a, b = poly[i], poly[(i + 1) % len(poly)]
                da, db = sgn * (a[2] - plane), sgn * (b[2] - plane)
                if da >= 0:
                    res.append(a)
                if (da >= 0) != (db >= 0):
                    s = da / (da - db)
                    res.append(a + s * (b - a))
            poly = res
            if len(poly) < 3:
                break
        for k in range(1, len(poly) - 1):
            out.append(np.array([poly[0], poly[k], poly[k + 1]]))
    return out


def pack(tris, zref, length):
    verts, idx, seen = [], [], {}
    for t in tris:
        for v in t:
            n = v[3:6] / max(np.linalg.norm(v[3:6]), 1e-9)
            key = (round(v[0], 4), round(v[1], 4), round(v[2], 4), round(v[6], 5), round(v[7], 5), round(n[0], 2), round(n[1], 2), round(n[2], 2))
            if key not in seen:
                seen[key] = len(verts)
                u = int(round(min(max(v[6], 0.0), 1.0) * 65535))
                w = int(round(min(max(1.0 - v[7], 0.0), 1.0) * 65535))
                verts.append(struct.pack('<6f2H', v[0], v[1] - FLOOR_Y, v[2] - zref, n[0], n[1], n[2], u, w))
            idx.append(seen[key])
    return struct.pack('<IIf', len(verts), len(idx), length) + b''.join(verts) + struct.pack(f'<{len(idx)}I', *idx), len(tris)


def main():
    V, I, tris = parse(sys.argv[1])
    # tylko części nieruchome (bez skrzydeł drzwi), jak w pliku: pierwsze pięć grup i duża grupa kabiny
    static = [(a, b) for a, b in tris if b in (11577, 39900, 150, 336, 20235, 734142, 1056, 168)]
    T = np.concatenate([I[a:a + b] for a, b in static]).reshape(-1, 3)
    lab = components(V, T)
    cnt = np.bincount(lab)
    P = V[T]
    lo = np.array([P[lab == k][:, :, :3].reshape(-1, 3).min(0) if cnt[k] > 150 else np.zeros(3) for k in range(len(cnt))])
    hi = np.array([P[lab == k][:, :, :3].reshape(-1, 3).max(0) if cnt[k] > 150 else np.zeros(3) for k in range(len(cnt))])
    shell = int(np.argmax(cnt))
    # schowki środkowe (pasmo nad przejściami, za drugimi drzwiami) i panel sufitu w klasie biznes
    bins = [k for k in range(len(cnt)) if cnt[k] > 300 and hi[k, 0] < 1.0 and lo[k, 1] > 5.3 and hi[k, 2] - lo[k, 2] > 20]
    ceil = [k for k in range(len(cnt)) if cnt[k] > 300 and hi[k, 0] < 1.5 and lo[k, 1] > 5.8 and hi[k, 2] - lo[k, 2] > 10]
    # obramowania drzwi 2 (przy obu burtach)
    d2 = [k for k in range(len(cnt)) if cnt[k] > 150 and lo[k, 2] > 17.0 and hi[k, 2] < 19.0 and abs(lo[k, 0] + hi[k, 0]) > 4.4 and hi[k, 1] - lo[k, 1] > 1.5]
    print('skorupa', shell, cnt[shell], 'schowki', bins, 'sufit', ceil, 'drzwi', d2)
    assert len(bins) == 1 and len(ceil) == 1 and len(d2) == 2

    sel = lambda ks: P[np.isin(lab, ks)]
    # okna co 0,642 m; przęsło wokół okna w 40,077 m (klasa ekonomiczna)
    pw, wz = 0.642, 40.077
    # drzwi 2: skrzydło 17,49–18,72 m, ostatnie okno przed nimi w 16,515, pierwsze za nimi w 19,676
    dz = 18.1
    # skrzydła drzwi 2 (zamknięte): poszycie od środka i okienko; bez uchwytów, które w pliku leżą obrócone
    leaf = lambda chunks: V[np.concatenate([I[a:a + n] for a, n in chunks]).reshape(-1, 3)]
    leaf_l = leaf([(131664, 2892), (134556, 26712)])
    leaf_r = leaf([(162276, 2892), (165168, 26715)])
    assert leaf_l[:, :, 0].max() < -2.3 and leaf_r[:, :, 0].min() > 2.3
    mods = [
        clip(sel([shell]), wz - pw / 2, wz + pw / 2) + [],
        clip(sel([shell] + d2), 16.515 + pw / 2, 19.676 - pw / 2),
        clip(sel(ceil), 9.19, 10.464),
        clip(sel(bins), 38.411, 39.683),
        list(leaf_l),
        list(leaf_r),
    ]
    refs = [(wz, pw), (dz, 19.676 - 16.515 - pw), (9.19, 1.274), (38.411, 1.272), (dz, 1.23), (dz, 1.23)]
    out = b'OLCB' + struct.pack('<I', len(mods))
    for m, (zr, ln) in zip(mods, refs):
        b, n = pack(m, zr, ln)
        print(f'klocek: {n} trójkątów')
        out += b
    open(sys.argv[2], 'wb').write(out)
    print(f'zapisano {sys.argv[2]}: {len(out) // 1024} kB')


if __name__ == '__main__':
    main()
