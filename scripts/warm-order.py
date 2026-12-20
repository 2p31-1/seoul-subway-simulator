"""Put the shaders that first pictures need at the front of the warm list.

    python3 scripts/warm-order.py native/metal/src/render/web/warm.json used...

Each `used` file holds what one first picture needs. Start it with "[]" and let
the app fill it: seoul-metal --native --mute --collect used.json --play trip.txt
The order in the list is the order in which the shaders are made.
"""
import json
import sys


def name(entry):
    return json.dumps(entry["params"], sort_keys=True), entry["key"]


target, *used = sys.argv[1:]
if not used:
    sys.exit(__doc__)
needs = [set(map(name, json.load(open(f)))) for f in used]
lines = [line.rstrip(",\n") for line in open(target) if line.startswith("{")]
lines.sort(key=lambda line: -sum(name(json.loads(line)) in n for n in needs))
with open(target, "w") as f:
    f.write("[\n" + ",\n".join(lines) + "\n]\n")
