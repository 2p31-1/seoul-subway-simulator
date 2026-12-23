#!/bin/bash
# 대표 자세를 찍고, 직전 판과 가장 좋았던 판 옆에 나란히 놓는다. 창은 열지 않는다.
#   look-watch.sh <실행 파일> <결과 폴더> [--jobs N] [--against 폴더]... [이름...]
# --against 폴더마다 같은 이름의 그림을 왼쪽부터 붙이고, 맨 오른쪽이 이번 그림이다.
# 결과 폴더의 changed.txt에 자세별 평균 차이(0-1)를 큰 순서로 적는다. 판정은 눈으로 한다.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
bin=$1 out=$2 jobs=2
shift 2
against=() names=" "
while (($#)); do
    case $1 in
        --jobs) jobs=$2; shift 2 ;;
        --against) against+=("$2"); shift 2 ;;
        *) names+="$1 "; shift ;;
    esac
done
mkdir -p "$out/side"
: > "$out/changed.tmp"
one() {
    local name=$1
    shift
    "$bin" --mute --date 2026-03-20 --time 12:00 "$@" --capture "$out/$name.png" > "$out/$name.log" 2>&1 || { echo "실패 $name"; return; }
    magick "$out/$name.png" -quality 92 "$out/$name.jpg" && rm "$out/$name.png" "$out/$name.log"
    local row=() dir
    for dir in ${against[@]+"${against[@]}"}; do [[ -f $dir/$name.jpg ]] && row+=("$dir/$name.jpg"); done
    ((${#row[@]})) || return 0
    magick "${row[@]}" "$out/$name.jpg" -resize 960x +append -quality 88 "$out/side/$name.jpg"
    echo "$(magick compare -metric MAE "${row[0]}" "$out/$name.jpg" null: 2>&1 | sed 's/.*(\(.*\)).*/\1/') $name" >> "$out/changed.tmp"
}
while read -r name args; do
    [[ -z $name || $name == \#* ]] && continue
    [[ $names == " " || $names == *" $name "* ]] || continue
    while (($(jobs -rp | wc -l) >= jobs)); do sleep 0.2; done
    # shellcheck disable=SC2086
    one "$name" $args &
done < "$here/look-poses.txt"
wait
sort -rn "$out/changed.tmp" > "$out/changed.txt"
rm "$out/changed.tmp"
echo "끝: $(ls "$out"/*.jpg | wc -l | tr -d ' ')장"
