#!/bin/bash
set -euo pipefail
project="$(cd "$(dirname "$0")" && pwd -P)"
"$project/build-app.sh" --debug "$@"
debug="$project/build/debug"
"$debug/SeoulSubway.app/Contents/MacOS/seoul-subway-desktop" --smoke "$debug/smoke.png"
