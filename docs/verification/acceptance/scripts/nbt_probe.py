#!/usr/bin/env python3
"""Minimal NBT reader: dump level.dat core fields and search for version info."""
import gzip, struct, sys, json, zipfile, os

def read_nbt(f):
    data = f.read()
    if data[:2] == b'\x1f\x8b':
        data = gzip.decompress(data)
    pos = 0
    def rd(fmt, n):
        nonlocal pos
        v = struct.unpack_from(fmt, data, pos)
        pos += n
        return v
    def be16():
        nonlocal pos
        v = struct.unpack_from('>H', data, pos)[0]; pos += 2; return v
    def be32():
        nonlocal pos
        v = struct.unpack_from('>i', data, pos)[0]; pos += 4; return v
    def be64():
        nonlocal pos
        v = struct.unpack_from('>q', data, pos)[0]; pos += 8; return v

    def read_string():
        nonlocal pos
        n = be16()
        s = data[pos:pos+n].decode('utf-8', 'replace'); pos += n
        return s

    def read_payload(tag):
        nonlocal pos
        if tag == 1: v = struct.unpack_from('>b', data, pos)[0]; pos += 1; return v
        if tag == 2: v = struct.unpack_from('>h', data, pos)[0]; pos += 2; return v
        if tag == 3: v = be32(); return v
        if tag == 4: v = be64(); return v
        if tag == 5: v = struct.unpack_from('>f', data, pos)[0]; pos += 4; return v
        if tag == 6: v = struct.unpack_from('>d', data, pos)[0]; pos += 8; return v
        if tag == 7:
            n = be32(); b = data[pos:pos+n]; pos += n; return ('bytes', len(b))
        if tag == 8:
            return read_string()
        if tag == 9:
            et = struct.unpack_from('>b', data, pos)[0]; pos += 1
            n = be32()
            return [read_payload(et) for _ in range(n)]
        if tag == 10:
            d = {}
            while True:
                t = struct.unpack_from('>b', data, pos)[0]; pos += 1
                if t == 0:
                    return d
                name = read_string()
                d[name] = read_payload(t)
        if tag == 11:
            n = be32(); v = [struct.unpack_from('>i', data, pos + 4*i)[0] for i in range(n)]; pos += 4*n; return v
        if tag == 12:
            n = be32(); v = [struct.unpack_from('>q', data, pos + 8*i)[0] for i in range(n)]; pos += 8*n; return v
        raise ValueError(f'unknown tag {tag} at {pos}')
    t = struct.unpack_from('>b', data, pos)[0]; pos += 1
    assert t == 10, f'root tag {t}'
    name = read_string()
    root = {}
    while True:
        t = struct.unpack_from('>b', data, pos)[0]; pos += 1
        if t == 0:
            break
        k = read_string()
        root[k] = read_payload(t)
    return root

def dump(path):
    with open(path, 'rb') as f:
        root = read_nbt(f)
    print('==', path)
    d = root.get('Data', root)
    for k in ['DataVersion', 'Version', 'LevelName', 'lastOpenedWithVersion', 'version', 'DataVersion', 'SpawnX', 'SpawnY', 'SpawnZ', 'GameType', 'hardcore']:
        if k in d:
            print(' ', k, '=', json.dumps(d[k], default=str)[:300])
    print('  top-level keys:', list(root.keys()), ' Data keys:', list(d.keys()))
    return root

if __name__ == '__main__':
    for p in sys.argv[1:]:
        dump(p)
