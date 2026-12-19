#!/bin/zsh
# 다른 작업이 없는 구간에서 정해진 순서로 잰다. 중요한 것부터 돌고, 끝낼 시각(HHMM)이 지나면 남은 것은 건너뛴다.
# scripts/perf/suite.sh 결과폴더 끝낼시각 [실행 앞에 붙일 명령...]
set -u
out=$1 until=$2; shift 2
here=${0:A:h}
part() {
  local name=$1; shift
  if (( $(date +%H%M) >= until )); then echo "건너뜀 $name"; return; fi
  echo "== $name $(date +%T) 유휴 $(top -l 2 -n 0 -s 1 | awk '/CPU usage/{v=$7} END{print v}')"
  "${before[@]}" node $here/measure.mjs --out $out/$name "$@"
}
before=("$@"); (( $# )) || before=(env)
export PERF_TRY=
# 변경한 것만 다시 준비하는 실험(keep)을 번갈아 잰다.
for k in 1 2 3; do
  PERF_TRY= part off-$k cab-k3-oksu cab-k3-dongho
  PERF_TRY=keep part keep-$k cab-k3-oksu cab-k3-dongho
done
PERF_TRY=keep part cold --cold --frames 2 --repeat 3 cab-k3-oksu
PERF_TRY=keep part warm --frames 2 --repeat 3 cab-k3-oksu
PERF_TRY=keep part poses --frames 200 cab-k1-yongsan cab-k2-gangnam cab-k7-night front-hangang front-tunnel-k5 front-yeoncheon ext-k3-oksu drone-oksu drone-hangang drone-seongsu
PERF_TRY=keep part half --size 720x405 cab-k3-oksu drone-oksu
PERF_TRY=keep part double --size 2880x1620 --frames 150 cab-k3-oksu drone-oksu
PERF_TRY=keep,noclear part noclear cab-k3-oksu
PERF_TRY=keep,nosolid part nosolid cab-k3-oksu
# 달리면서 새 칸을 만드는 순간은 최대값과 95%에 나타난다.
PERF_TRY=keep part stream --frames 1800 cab-k3-dongho cab-ke-arex
