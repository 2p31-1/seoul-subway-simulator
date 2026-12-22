#!/bin/bash
# 통화·전경 복귀 때 소리 세션의 상태 순서를 이 Mac에서 검사한다(장치·시뮬레이터 없음).
set -euo pipefail
cd "$(dirname "$0")/.."
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
xcrun swiftc -swift-version 5 SeoulMetal/AudioActivationState.swift checks/audio-state/main.swift -o "$out/check"
"$out/check"
