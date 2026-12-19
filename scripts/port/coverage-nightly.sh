#!/bin/sh
# 이식 전체 검사: 수학 WASM → Rust 시험 → Rust 출력 저장 → 웹 장면과 대조 → 진행표.
#   scripts/port/coverage-nightly.sh [coverage.mjs run에 넘길 인자...]
# PORT_GATE    무거운 명령 앞에 붙일 명령(예: 공용 세마포어)
# PORT_OUT     결과 폴더(기본 .cache/coverage)
# PORT_REFS    진행표에 함께 셀 병합 전 브랜치(예: 'metal/p-*')
# PORT_PARTS_AT 선로 칸을 따로 대조할 입력(정규식, 기본은 계통마다 한 방향의 한 곳씩, 'none'이면 건너뜀)
# PORT_JOBS    웹 장면을 동시에 몇 개 실행할지(기본 2, 하나에 메모리 약 1 GB)
set -eu
cd "$(dirname "$0")/../.."
out=${PORT_OUT:-$PWD/.cache/coverage}
mkdir -p "$out"
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-3}
unset CARGO_TARGET_DIR
cargo_run(){ (cd native/metal && ${PORT_GATE:-} nice -n 10 cargo "$@" --release --target-dir target); }

cargo_run build -p seoul-math --target wasm32-unknown-unknown
# Rust 시험은 PORT_DUMP가 있으면 <폴더>/<입력>/<이름>.pmd 를 쓴다. 지난 결과가 섞이지 않게 새 폴더를 쓴다.
native=$(mktemp -d "$out/native.XXXXXX")
trap 'rm -rf "$native"' EXIT
status=0
PORT_DUMP=$native PORT_INPUTS=$PWD/scripts/port/coverage-inputs.json cargo_run test -p seoul-port --no-fail-fast >"$out/cargo-test.log" 2>&1 || status=$?
grep -E '^(error|test result)' "$out/cargo-test.log" | sort | uniq -c || true

# Rust 출력은 밤마다 달라지므로 처음부터 다시 잰다. 이어서 돌리려면 PORT_RESUME=1.
[ -n "${PORT_RESUME:-}" ] || set -- --fresh "$@"
nice -n 10 node scripts/port/coverage.mjs run "$@" --jobs "${PORT_JOBS:-2}" --out "$out" --native "$native" || status=1
# 장면 전체를 만드는 Rust 코드가 아직 없어도 선로 칸은 따로 비교할 수 있다.
at=${PORT_PARTS_AT:-'/a-hall$|^K.*b-bridge$|^K.*a-surface$/'}
if [ "$at" != none ];then
  parts=$out/parts
  rm -rf "$parts"
  nice -n 10 node scripts/port/coverage-parts.mjs cases "$parts" "$at"
  if PORT_PARTS=$parts PORT_DUMP=$parts cargo_run test -p seoul-port --features oracle --test coverage >"$out/parts-test.log" 2>&1;then :;else status=1;echo "선로 칸 시험 실패: $out/parts-test.log";fi
  # 일부 입력만 만들지 못했어도 만든 것은 비교한다.
  [ -z "$(find "$parts" -name '*.pmd' | head -1)" ] || nice -n 10 node scripts/port/coverage-parts.mjs compare "$parts" "$at" "${PORT_JOBS:-2}" >"$out/parts.log" || status=1
fi
node scripts/port/coverage-report.mjs --results "$out" --tests "$out/cargo-test.log" ${PORT_REFS:+--refs "$PORT_REFS"}
exit "$status"
