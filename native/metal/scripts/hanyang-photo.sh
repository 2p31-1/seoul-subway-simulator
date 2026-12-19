#!/bin/bash
# Approximate eye and axis of LERK's 2018-09-16 platform photograph.
# Render geometry only. No reference pixels are read by the game.
set -eu
cd "$(dirname "$0")/.."
target/release/seoul-metal --mute --route K2 --station 한양대 --direction -1 \
  --offset -310 --time 09:52 --hide-hud \
  --eye 5800.98,25.19,1073.00 --look-at 5811.93,20.26,1113.00 --fov 49 \
  --capture "${1:-target/hanyang-photo.png}"
