"""Tracks laid anew since the map was drawn, for yards.py and sidings.py.

Jangam moved to a temporary platform on 31 October 2026. The map still has the old road
(way 321131946) and the siding beyond it (201236013). The points are those of
native/metal/src/port/seoul/map/jangam.rs.
"""
import re
from pathlib import Path

GONE = {201236013}
MOVED = {321131946}

def jangam():
    """From the points where the road leaves the map to where it joins it again, in decimetres."""
    text = Path('native/metal/src/port/seoul/map/jangam.rs').read_text()
    def points(name):
        rows = re.search(r'const ' + name + r': \[XY; \d+\] = \[(.*?)\];', text, re.S)[1]
        return [tuple(round(float(v) * 10) for v in p) for p in re.findall(r'\[(-?[\d.]+), (-?[\d.]+)\]', rows)]
    beyond = points('BEYOND')
    return [(65174, -147293), (65291, -147503), (65385, -147660)] + points('ROAD')[::-1] + beyond[:beyond.index((67634, -150468)) + 1]
