"""12 km skyline apron. Run after satellite.py dem and satellite.py cover.

Keep the existing 64 m grid in the rail corridors. Only the missing 4 km
tiles outside those corridors need a new 128 m elevation and land-cover grid.
Coordinates and source attributions are the same as satellite.py.
"""

from concurrent.futures import ThreadPoolExecutor
import gzip
import json
import math
from pathlib import Path
import struct

import numpy as np
from PIL import Image
import rasterio as rio

from satellite import cache, fetch, size

data = Path('native/assets/data')


def missing_tiles():
    with gzip.open(data / 'seoul-dem.bin') as src:
        near = {tuple(map(int, key.split(','))) for key in json.load(src)}
    margin = math.ceil(12000 / size)
    return sorted({(x + i, z + j) for x, z in near
                   for i in range(-margin, margin + 1)
                   for j in range(-margin, margin + 1)} - near)


def grid(i, j):
    return (126.978 + (size * i + np.arange(33) * 128) / 88400,
            37.566 - (size * j + np.arange(33) * 128) / 110990)


def terrarium(i, j):
    lon, lat = grid(i, j)
    return (((lon + 180) / 360 * 2048 * 256).astype(int),
            ((1 - np.arcsinh(np.tan(np.deg2rad(lat))) / math.pi) * 1024 * 256).astype(int))


def download(tile):
    i, j = tile
    path = cache / f'{i}-{j}.png'
    fetch(f'https://s3.amazonaws.com/elevation-tiles-prod/terrarium/11/{i}/{j}.png', path)
    with Image.open(path) as image:
        a = np.asarray(image.convert('RGB'), dtype=float)
    h = np.rint(a[:, :, 0] * 256 + a[:, :, 1] - 32768 + a[:, :, 2] / 256)
    return tile, h.astype(np.int16)


def elevation(i, j, sources):
    x, z = terrarium(i, j)
    result = np.empty((33, 33), dtype=np.int16)
    for u in np.unique(x // 256):
        for v in np.unique(z // 256):
            a, b = x // 256 == u, z // 256 == v
            result[np.ix_(b, a)] = sources[u, v][np.ix_(z[b] % 256, x[a] % 256)]
    return result


def surface(i, j, cover):
    lon, lat = grid(i, j)
    offset = np.arange(-2, 3) * 25
    x = ((lon[:, None] + offset / 88400 - cover.bounds.left) / cover.res[0]).astype(int).ravel()
    z = ((cover.bounds.top - lat[:, None] + offset / 110990) / cover.res[1]).astype(int).ravel()
    window = rio.windows.Window(x[0], z[0], x[-1] - x[0] + 1, z[-1] - z[0] + 1)
    cells = cover.read(1, window=window)[np.ix_(z - z[0], x - x[0])].reshape(33, 5, 33, 5)
    classes = ([0, 50, 60, 70, 95, 100], [80], [10], [40], [20, 30, 90])
    return np.argmax([np.isin(cells, ids).sum(axis=(1, 3)) for ids in classes], axis=0)


def main():
    tiles = missing_tiles()
    required = {(u, v) for tile in tiles for x, z in [terrarium(*tile)]
                for u in np.unique(x // 256) for v in np.unique(z // 256)}
    with ThreadPoolExecutor(4) as pool:
        sources = dict(pool.map(download, sorted(required)))
    # Signed tile coordinates followed by 33 x 33 little-endian words.
    # The low 13 bits encode metres above -1024, high 3 bits land use.
    payload = bytearray()
    with rio.open(cache / 'worldcover.tif') as cover:
        for i, j in tiles:
            h = elevation(i, j, sources)
            if h.min() < -1024 or h.max() > 7167:
                raise ValueError((i, j, h.min(), h.max()))
            values = h + 1024 + (surface(i, j, cover) << 13)
            payload += struct.pack('<hh', i, j) + values.astype('<u2').tobytes()
    path = data / 'seoul-hills.bin'
    path.write_bytes(gzip.compress(payload, mtime=0))
    print(len(tiles), 'tiles', len(sources), 'sources', path.stat().st_size, 'bytes')


if __name__ == '__main__':
    main()
