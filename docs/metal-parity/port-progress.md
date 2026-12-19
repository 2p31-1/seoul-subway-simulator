# 이식 진행표

웹 장면 코드를 Rust로 옮긴 정도를 장면 전체에서 잰 결과와 재는 방법이다. 이식 원칙과 담당은 [rust-port.md](rust-port.md)에 있다. 함수 하나를 비교하는 시험은 각 모듈이 갖고, 여기서는 38개 계통 전체의 장면을 비교한다.

## 방법

1. **기준 입력.** `scripts/port/coverage-inputs.json`에 계통과 방향마다 출발역, 지하역, 지상역, 터널, 강 위 교량, 지상 구간, 갱구를 한 곳씩 둔다(노선에 그런 곳이 있을 때만). 위치는 노선 자료로 정하고 시각 5가지, 날씨 5가지, 계절 4가지, 시점 8가지를 돌아가며 붙인다. 모든 위치에서 모든 조합을 보는 것은 아니다. 손으로 더한 입력은 `coverage-extra.json`에 둔다.
2. **웹 장면.** 웹 장면 코드를 Node에서 실행해 정점, 인스턴스, 재질을 얻는다([host.md](host.md)의 실행 환경). 시계와 `Math.random`을 고정하므로 같은 입력은 바이트까지 같다. `Math.sin` 등은 Rust와 같은 구현(`seoul-math`)의 WebAssembly로 바꾼다. Node와 Chrome의 끝자리가 다르기 때문이다. `pow`와 `hypot`은 두 쪽이 같아 Node의 것을 쓴다.
3. **출처.** 한 그리기에는 여러 모듈의 정점이 섞인다. `Batch`와 `CoachMesh`에 넣을 때마다 부른 웹 파일을 기록해, 합쳐진 뒤에도 구간마다 만든 모듈을 안다. `geometry.ts`처럼 정점을 쌓아 주기만 하는 파일은 건너뛰고 그 앞의 호출자를 적는다.
4. **비교.** Rust 시험이 적은 출력을 웹의 같은 모듈 몫과 비교한다. 비트 동일, f32 끝자리 1개 이내, 그보다 큰 차이, 빠짐, 남음으로 나누고 그림자·순서·레이어·재질 값도 본다. 모듈이 나오는 모든 입력에서 큰 차이와 빠짐과 남음이 없어야 "대조 통과"다.

```sh
scripts/port/coverage-nightly.sh                                  # 전체 검사와 아래 표 갱신
node scripts/port/coverage.mjs run K3a-bridge '/^K9/' --jobs 2    # 일부만. 결과는 .cache/coverage/results.jsonl
node scripts/port/coverage.mjs pick src/scene/way.ts              # 이 모듈이 나오는 입력, 작은 장면부터
node scripts/port/coverage.mjs dump K3a-bridge src/scene/way.ts -o way.pmd   # 웹 출력에서 이 모듈의 몫
node scripts/port/coverage.mjs gaps                               # 어떤 입력도 부르지 않는 함수
node scripts/port/coverage-inputs.mjs                             # 노선 자료가 바뀌었을 때 입력 목록 갱신
```

모듈별 대조 사례(`scripts/port/cases/`)에서 같은 위치를 쓰려면 `import {place} from '../../coverage-inputs.mjs'` 뒤 `await place('K3a-bridge')`를 부른다. 노선(`course`, Rust에 줄 `input`)과 열차 위치 `d`를 돌려준다.

장면 전체를 만드는 Rust 코드가 없어도 선로 칸은 따로 비교할 수 있다. 같은 노선과 거리로 열차가 있는 칸과 앞뒤 한 칸씩(180 m)을 양쪽에서 만든다.

```sh
node scripts/port/coverage-parts.mjs cases <폴더> '/K3a-bridge/'     # 노선과 칸
(cd native/metal && PORT_PARTS=<폴더> PORT_DUMP=<폴더> cargo test -p seoul-port --release --features oracle --test coverage -- --ignored)   # 폴더는 절대 경로
node scripts/port/coverage-parts.mjs compare <폴더> '/K3a/' 4        # 모듈별 차이. 끝 숫자는 동시 실행 수
```

거리에 따라 바뀌는 물체(자갈, 풀)는 모든 단계를 비교하고, 도시가 싣는 나무 재질은 양쪽에 똑같이 넣는다. 인덱스는 자료형(웹 u16, Rust u32)이 아니라 값을 비교한다. `-0`과 `0`은 같게 본다. Rust가 만들지 못한 입력도 실패로 친다.

장면 전체는 `world-scene`이 만든다. `scene/world/`의 조립부는 단위 시험이 거의 지나지 않으므로 이 대조로 확인한다.

```sh
(cd native/metal && cargo run --release -p seoul-port --features oracle --example world-scene -- <폴더> K3a-bridge K9a-hall)
node scripts/port/coverage.mjs run K3a-bridge K9a-hall --native <폴더> --fresh
```

장면 하나에 한가한 기계에서 CPU 시간 약 15초, 메모리 약 1 GB를 쓴다. `run`은 이미 끝난 입력을 건너뛰므로 중간에 멈춰도 이어서 돈다. 웹 코드나 `seoul-math`가 바뀌면 `--fresh`로 처음부터 돌린다.

## Rust 출력 형식(PMD1)

시험에서만 쓰는 파일이다. 앱은 `Model`을 렌더러에 바로 넘기며 이 형식을 거치지 않는다. 시험은 환경 변수 `PORT_DUMP`가 있을 때 `<PORT_DUMP>/<입력 이름>/<아무 이름>.pmd`를 쓴다.

| 위치 | 내용 |
|---|---|
| 0 | `PMD1` |
| 4 | u32 LE, JSON 바이트 수 |
| 8 | u32 LE, 이진 덩어리 바이트 수 |
| 12 | u32, 0 |
| 16 | JSON. 뒤를 16바이트 경계까지 공백으로 채움 |
| 그다음 | 배열. 각각 16바이트 경계에서 시작 |

```
{input, module, draws:[{shape:{attributes:{position, normal, uv, color, railFinish, railSlide, ...: 배열}, index: 배열|null},
  instances: 배열|null, material:{name, ...값}, world[16], kind, order, layers, cast, receive, culled, visible, range, instance_extra}]}
```

- 배열은 `{at, bytes, type, size, count}`이고 뜻은 [scn-format.md](scn-format.md)와 같다. 속성의 이름, 성분 수, 형식은 웹의 것과 같아야 한다.
- `instances`는 `model.rs`의 `Instance`를 그대로 적은 f32 15개(행렬 열마다 위의 3개, 선형 색)다.
- `module`은 `src/scene/way.ts` 같은 웹 경로다. 이 모듈만 실행했다는 뜻이며 웹에서도 이 모듈의 몫만 떼어 비교한다. `null`이면 장면 전체로 보고 모든 모듈을 비교한다.
- `material`의 이름과 값은 [scn-format.md](scn-format.md)의 재질과 같은 이름으로 적는다. 적힌 값은 모두 비교하고, 이름이 다르면 다른 것으로 센다. 웹에서 이름이 없는 재질은 값만 본다. 텍스처는 종류, 색공간, 비등방성만 본다. 그림은 `PORT_CANVAS=1` 대조가 본다.
- `range`는 거리에 따라 보이는 물체(LOD)의 표시 거리다. 웹 묶음에는 이 값이 없어 값끼리 견주지 않고, 본 화면 카메라에서 거리를 재어 보이는지만 정한다.
- 짝이 없는데 본 화면에도 나오지 않는 것(표시 거리 밖, 숨긴 물체)은 `unseen`으로 따로 세고 차이로 치지 않는다.
- 웹 도형에 그리는 구간(`drawRange`)이 있으면 그 안의 인덱스만 비교한다.
- 도로 표지(`Street signage`)의 인스턴스 색 가운데 시트의 자리를 나타내는 두 수는 비교하지 않는다. 같은 글자라도 받은 자리가 다를 수 있다.
- `instance_extra`와 모프 가중치는 아직 비교하지 않는다.

## 표 읽는 법

- **상태**: `없음` → `병합 전`(다른 브랜치에서 작성 중) → `작성 중`(소스에 `todo!`가 남음) → `일부`(Rust 줄이 웹의 절반 미만) → `옮김` → `함수 대조`(모듈의 `oracle::check` 시험이 모두 통과. 비교한 사례에서만 같다는 뜻) → `대조 n/m`(입력 m개 중 n개에서 같음) → `대조 통과`. `옮김`은 파일이 채워졌다는 뜻일 뿐 맞다는 뜻이 아니다.
- **시험**: 이 모듈의 단위 시험 가운데 통과한 수다. 웹과 비교하지 않는 시험도 들어 있어 이것만으로는 대조로 보지 않는다.
- **남은 JS**: 웹 코드 줄(주석과 빈 줄 제외)과 장면 출력(정점과 인스턴스 수) 두 가지로 센다. 장면 출력이 없는 모듈(계산, 자료, 재질)은 앞의 것에만 들어간다.
- **불린 함수**: 한 번도 부르지 않은 함수 안의 함수는 엔진이 알려 주지 않아 전체 수가 조금 적게 잡힌다.
- 장면 묶음에 들어가지 않는 조작 화면, 지도, 음향은 세지 않는다.

## 현황

<!-- 여기부터 coverage-report.mjs가 쓴다 -->

2026-12-19 측정. Rust 소스는 모든 이식 가지를 모은 `metal/port-all` 3c8dff1c에 컴파일 오류 5곳의 수정을 더한 것이다. 모듈별 단위 시험은 이번에 함께 돌리지 않아 시험 열과 "함수 대조"가 비어 있다. 다른 가지에서 대조된 모듈도 여기에는 나타나지 않는다. 장면 전체를 Rust로 만드는 시험은 아직 없어 "장면 대조까지 통과"는 0이다.

132개 입력(전체 434개)의 웹 장면 109,967,188개(정점과 인스턴스의 합)를 기준으로 했다. 입력이 부른 함수는 4857/5274개(92.1%)다.

| 기준 | 모듈 | 남은 JS(웹 코드 줄) | 남은 JS(장면 출력) |
|---|---:|---:|---:|
| 장면 대조까지 통과 | 0/240 | 100.0% | 100.0% |
| 함수 대조까지 통과 | 0/240 | 100.0% | 100.0% |
| 현재 소스에 옮겨짐(todo 없음) | 232/240 | 3.3% | 3.5% |

### 장면

| 웹 모듈 | 상태 | 웹 줄 | Rust 줄 | 시험 | 나오는 입력(서로 다른 출력) | 출력 비중 | 불린 함수 |
|---|---|---:|---:|---:|---:|---:|---:|
| scene/adaptive | 옮김 | 40 | 68 |  |  |  | 5/6 |
| scene/airport-stations | 옮김 | 154 | 240 |  | 2(2) | 0.0% | 6/6 |
| scene/arex-west | 옮김 | 152 | 247 |  |  |  | 11/22 |
| scene/ballast | 옮김 | 255 | 394 |  | 89(88) | 4.0% | 22/22 |
| scene/board | 옮김 | 178 | 486 |  |  |  | 11/17 |
| scene/boarding | 옮김 | 135 | 397 |  |  |  | 9/12 |
| scene/bridges | 옮김 | 35 | 85 |  |  |  | 10/11 |
| scene/buffer-stop-model | 옮김 | 70 | 90 |  | 3(3) | 0.0% | 7/7 |
| scene/buffer-stop | 옮김 | 37 | 32 |  |  |  | 4/4 |
| scene/building-clearance | 옮김 | 91 | 139 |  |  |  | 7/7 |
| scene/bus-routes | 옮김 | 40 | 115 |  |  |  | 6/7 |
| scene/bus-shelter | 옮김 | 129 | 276 |  | 39(37) | 0.0% | 13/13 |
| scene/campus | 옮김 | 223 | 423 |  | 13(13) | 0.0% | 26/26 |
| scene/catenary-types | 옮김 | 36 | 98 |  |  |  | 5/5 |
| scene/catenary | 옮김 | 514 | 828 |  | 85(85) | 0.6% | 37/37 |
| scene/cheongdam | 옮김 | 321 | 553 |  | 5(3) | 0.1% | 29/29 |
| scene/cityscape | 옮김 | 347 | 603 |  | 6(1) |  | 22/26 |
| scene/clearance | 옮김 | 72 | 137 |  |  |  | 7/7 |
| scene/concrete-weathering | 일부 | 83 | 34 |  | 75(3) |  | 10/10 |
| scene/derailment | 옮김 | 48 | 161 |  |  |  | 2/4 |
| scene/distant-city | 옮김 | 105 | 148 |  | 27(27) | 0.1% | 10/11 |
| scene/dobong | 옮김 | 140 | 196 |  | 2(2) | 0.0% | 11/11 |
| scene/dongho-truss | 옮김 | 38 | 66 |  |  |  | 5/5 |
| scene/exterior | 옮김 | 32 | 51 |  |  |  | 3/3 |
| scene/far-bridges | 옮김 | 364 | 658 |  | 57(48) | 0.1% | 30/31 |
| scene/far-corridor | 없음 | 456 |  |  | 27(27) | 3.5% | 49/51 |
| scene/far-land | 옮김 | 172 | 223 |  | 27(27) | 1.8% | 14/15 |
| scene/farmland | 옮김 | 195 | 383 |  | 91(89) | 0.2% | 13/14 |
| scene/fields | 옮김 | 119 | 125 |  |  |  | 6/6 |
| scene/flight | 옮김 | 144 | 198 |  |  |  | 8/11 |
| scene/gaehwa | 옮김 | 521 | 865 |  | 3(2) | 0.1% | 39/39 |
| scene/gayang | 옮김 | 257 | 493 |  | 2(2) | 0.0% | 18/19 |
| scene/geometry | 옮김 | 178 | 391 |  |  |  | 29/29 |
| scene/gimpo-transfer | 옮김 | 218 | 351 |  | 2(2) | 0.0% | 16/16 |
| scene/glide | 옮김 | 123 | 165 |  |  |  | 9/13 |
| scene/guideway | 옮김 | 36 | 92 |  | 4(4) | 0.4% | 3/4 |
| scene/guil | 옮김 | 327 | 586 |  | 2(2) | 0.0% | 32/32 |
| scene/guro-junction | 옮김 | 262 | 630 |  | 5(5) | 0.1% | 26/27 |
| scene/guro-station | 옮김 | 224 | 334 |  | 3(3) | 0.0% | 16/16 |
| scene/guro-yard | 옮김 | 205 | 538 |  | 5(5) | 0.4% | 28/28 |
| scene/gwangmyeong | 옮김 | 294 | 528 |  | 1(1) | 0.0% | 21/21 |
| scene/gyeonggang | 옮김 | 353 | 527 |  | 2(2) | 0.0% | 22/23 |
| scene/gyeongin-station | 옮김 | 108 | 238 |  | 1(1) | 0.0% | 18/24 |
| scene/gyeongui | 옮김 | 136 | 200 |  | 2(2) | 0.0% | 7/11 |
| scene/gyeongwon-river | 옮김 | 244 | 459 |  | 3(3) | 0.0% | 21/21 |
| scene/gyeongwon-road | 옮김 | 254 | 349 |  | 1(1) | 0.0% | 27/32 |
| scene/gyeongwon-station | 옮김 | 388 | 560 |  | 3(3) | 0.0% | 34/34 |
| scene/gyeongwon-verge | 옮김 | 478 | 655 |  | 4(4) | 0.0% | 32/33 |
| scene/gyeongwon-yard | 옮김 | 264 | 473 |  | 2(2) | 0.1% | 40/40 |
| scene/han-crossings | 옮김 | 128 | 226 |  |  |  | 13/13 |
| scene/han | 옮김 | 105 | 164 |  |  |  | 12/12 |
| scene/hanyang-platform | 옮김 | 136 | 200 |  | 2(2) | 0.0% | 11/11 |
| scene/hanyang-seoul | 옮김 | 148 | 194 |  | 1(1) | 0.0% | 14/14 |
| scene/hanyang-yard | 옮김 | 79 | 175 |  | 2(2) | 0.0% | 13/13 |
| scene/incheon-terminal | 옮김 | 285 | 440 |  | 1(1) | 0.0% | 27/27 |
| scene/infill | 옮김 | 10 | 83 |  |  |  | 4/4 |
| scene/intercity | 옮김 | 280 | 294 |  |  |  | 27/33 |
| scene/jayang | 옮김 | 531 | 799 |  | 4(2) | 0.1% | 44/44 |
| scene/jungang | 옮김 | 159 | 241 |  | 2(2) | 0.0% | 8/11 |
| scene/konkuk | 옮김 | 30 | 45 |  | 1(1) | 0.0% | 6/6 |
| scene/korean-cafes | 옮김 | 311 | 570 |  | 43(43) | 0.0% | 20/20 |
| scene/korean-stalls | 옮김 | 310 | 704 |  | 1(1) | 0.0% | 18/18 |
| scene/koreanSigns | 옮김 | 769 | 1433 |  |  |  | 45/45 |
| scene/magok | 옮김 | 107 | 181 |  |  |  | 5/7 |
| scene/materials | 옮김 | 293 | 294 |  | 132(107) |  | 32/34 |
| scene/mountain-tunnel | 옮김 | 167 | 282 |  | 3(3) | 0.0% | 29/30 |
| scene/namwirye | 옮김 | 227 | 314 |  | 2(2) | 0.0% | 18/18 |
| scene/nine-signs | 옮김 | 255 | 571 |  |  |  | 28/30 |
| scene/nine-station | 옮김 | 211 | 423 |  | 3(3) | 0.0% | 13/13 |
| scene/noryangjin-market | 옮김 | 65 | 134 |  | 1(1) | 0.0% | 8/8 |
| scene/oksu-bank | 옮김 | 130 | 362 |  |  |  | 17/17 |
| scene/oksu-park | 옮김 | 726 | 1295 |  | 5(5) | 0.1% | 70/70 |
| scene/oksu-station | 옮김 | 698 | 1115 |  | 2(2) | 0.0% | 31/31 |
| scene/openStation | 옮김 | 1249 | 2942 |  | 102(97) | 0.8% | 53/53 |
| scene/oryu-yard | 옮김 | 184 | 415 |  |  |  | 8/16 |
| scene/park-bikes | 옮김 | 45 | 55 |  | 8(2) | 0.0% | 5/5 |
| scene/passengers | 옮김 | 555 | 1539 |  | 132(131) | 0.0% | 40/42 |
| scene/platform-access | 옮김 | 85 | 180 |  | 105(98) | 0.6% | 14/14 |
| scene/platform-screens | 옮김 | 445 | 1030 |  |  |  | 27/31 |
| scene/post | 없음 | 245 |  |  |  |  | 6/10 |
| scene/powerlines | 옮김 | 280 | 602 |  | 85(83) | 0.4% | 30/31 |
| scene/rail-ground | 옮김 | 389 | 619 |  | 79(79) | 0.4% | 45/45 |
| scene/rigid-ocs | 옮김 | 155 | 257 |  | 48(45) | 0.7% | 16/18 |
| scene/riverbus-route | 옮김 | 105 | 326 |  |  |  | 9/9 |
| scene/riverbus | 옮김 | 605 | 1114 |  | 39(24) | 0.8% | 31/33 |
| scene/rivers | 옮김 | 332 | 207 |  | 132(18) | 0.0% | 12/13 |
| scene/riverside | 옮김 | 389 | 335 |  | 132(1) | 0.3% | 31/38 |
| scene/road-commercial | 옮김 | 187 | 286 |  |  |  | 13/13 |
| scene/road-crossing | 옮김 | 239 | 354 |  | 87(74) | 0.0% | 13/15 |
| scene/road-features | 옮김 | 98 | 185 |  | 41(38) | 0.0% | 11/11 |
| scene/road-flow | 옮김 | 186 | 355 |  |  |  | 15/16 |
| scene/road-grade | 옮김 | 282 | 511 |  |  |  | 18/19 |
| scene/road-junction | 옮김 | 53 | 57 |  |  |  | 5/5 |
| scene/road-models | 옮김 | 546 | 970 |  | 94(1) |  | 37/37 |
| scene/road-signs | 옮김 | 78 | 190 |  |  |  | 5/5 |
| scene/road-survey | 옮김 | 85 | 138 |  |  |  | 6/6 |
| scene/road-traffic | 옮김 | 240 | 582 |  | 93(92) | 0.0% | 14/15 |
| scene/seongsu | 옮김 | 108 | 152 |  | 4(4) | 0.1% | 8/8 |
| scene/seoul-bridges | 옮김 | 361 | 528 |  | 14(14) | 0.4% | 21/21 |
| scene/seoul-facades | 옮김 | 816 | 1487 |  | 94(94) | 10.4% | 43/43 |
| scene/seoul-icons | 옮김 | 501 | 549 |  | 51(38) | 0.5% | 54/55 |
| scene/seoul-land | 옮김 | 748 | 389 |  | 91(91) | 6.2% | 60/62 |
| scene/seoul-landmarks | 옮김 | 291 | 417 |  | 14(14) | 0.0% | 24/24 |
| scene/seoul-roads | 옮김 | 360 | 709 |  | 89(87) | 0.5% | 27/27 |
| scene/seoul-tunnel | 옮김 | 239 | 368 |  | 51(48) | 1.5% | 33/35 |
| scene/shop-map | 옮김 | 21 | 55 |  |  |  | 5/6 |
| scene/shopfronts | 옮김 | 354 | 697 |  | 63(63) | 0.1% | 35/35 |
| scene/sidetrack-support | 옮김 | 151 | 237 |  | 54(52) | 0.0% | 14/14 |
| scene/signReadings | 옮김 | 662 | 668 |  |  |  | 2/2 |
| scene/signal-traffic | 옮김 | 75 | 227 |  |  |  | 5/5 |
| scene/signs | 옮김 | 487 | 1165 |  | 105(104) |  | 60/70 |
| scene/sindorim | 옮김 | 210 | 377 |  | 2(2) | 0.0% | 15/15 |
| scene/station-plaques | 옮김 | 455 | 819 |  |  |  | 21/27 |
| scene/station | 옮김 | 820 | 2034 |  | 111(105) | 0.8% | 49/51 |
| scene/stop-guide | 옮김 | 102 | 249 |  | 105(98) | 0.0% | 8/8 |
| scene/storefronts | 옮김 | 269 | 602 |  | 16(16) | 0.0% | 19/19 |
| scene/street-finish | 옮김 | 339 | 579 |  | 92(91) | 0.2% | 39/39 |
| scene/street-signals | 옮김 | 100 | 228 |  | 74(72) | 0.1% | 11/11 |
| scene/street-trees | 옮김 | 133 | 201 |  | 75(73) | 0.1% | 12/12 |
| scene/street-walkers | 옮김 | 185 | 371 |  | 91(91) | 0.0% | 10/12 |
| scene/terminal-markers | 옮김 | 58 | 89 |  | 1(1) | 0.0% | 7/8 |
| scene/traffic | 옮김 | 212 | 337 |  |  |  | 15/24 |
| scene/train-contact | 옮김 | 86 | 210 |  |  |  | 2/8 |
| scene/ttukseom | 옮김 | 798 | 1434 |  | 5(5) | 0.0% | 59/61 |
| scene/turnout | 옮김 | 94 | 149 |  | 17(17) | 0.0% | 16/16 |
| scene/verge | 옮김 | 262 | 431 |  | 57(55) | 0.3% | 26/26 |
| scene/way | 옮김 | 947 | 2082 |  | 132(129) | 7.7% | 104/125 |
| scene/wayside | 옮김 | 221 | 568 |  | 130(126) | 0.0% | 17/17 |
| scene/waysideBoards | 옮김 | 137 | 386 |  | 130(127) | 0.0% | 17/18 |
| scene/waysidePlan | 옮김 | 218 | 603 |  |  |  | 18/18 |
| scene/weather | 옮김 | 405 | 296 |  | 66(66) | 0.0% | 17/20 |
| scene/woodland | 옮김 | 21 | 54 |  |  |  | 3/3 |
| scene/world | 옮김 | 696 | 1571 |  | 132(127) | 0.0% | 40/66 |
| scene/yard-supplies | 옮김 | 141 | 224 |  | 2(2) | 0.0% | 12/12 |
| scene/yeongdeungpo | 옮김 | 298 | 617 |  | 2(2) | 0.2% | 36/36 |
| scene/yeongjong | 옮김 | 173 | 262 |  | 1(1) | 0.0% | 15/15 |
| scene/yongsan-flyover | 옮김 | 238 | 337 |  | 3(3) | 0.0% | 19/19 |
| scene/yongsan-north-yard | 옮김 | 179 | 331 |  | 2(2) | 0.0% | 22/25 |
| scene/yongsan-roof | 옮김 | 94 | 168 |  | 3(3) | 0.0% | 8/9 |
| scene/yongsan-tracks | 옮김 | 131 | 307 |  |  |  | 12/12 |
| scene/yongsan-traffic | 옮김 | 47 | 76 |  |  |  | 6/7 |

### 열차

| 웹 모듈 | 상태 | 웹 줄 | Rust 줄 | 시험 | 나오는 입력(서로 다른 출력) | 출력 비중 | 불린 함수 |
|---|---|---:|---:|---:|---:|---:|---:|
| train/agt | 옮김 | 87 | 134 |  | 3(2) | 0.1% | 6/6 |
| train/airport-desk | 옮김 | 113 | 171 |  | 7(1) | 0.2% | 13/13 |
| train/airport-display | 옮김 | 140 | 203 |  |  |  | 10/10 |
| train/airport-interior | 옮김 | 210 | 341 |  | 7(1) | 0.5% | 28/28 |
| train/arex | 옮김 | 169 | 283 |  | 7(1) | 0.2% | 60/60 |
| train/automated | 옮김 | 221 | 404 |  | 4(3) | 0.1% | 37/37 |
| train/cab | 옮김 | 461 | 878 |  | 128(23) | 2.3% | 41/42 |
| train/carriage-diagram | 옮김 | 60 | 191 |  |  |  | 5/5 |
| train/carriage-map | 옮김 | 522 | 1015 |  |  |  | 73/73 |
| train/carriage-signs | 옮김 | 316 | 475 |  |  |  | 38/38 |
| train/cctv | 옮김 | 59 | 87 |  | 70(68) | 0.0% | 5/6 |
| train/coatings | 일부 | 700 | 209 |  | 132(130) |  | 9/10 |
| train/conventional | 옮김 | 248 | 431 |  |  |  | 16/20 |
| train/crew-window | 옮김 | 25 | 73 |  |  |  | 5/5 |
| train/cushion-data | 옮김 | 9 | 133 |  |  |  | 2/2 |
| train/dx-lcd | 옮김 | 99 | 206 |  |  |  | 9/11 |
| train/emu-ktx | 옮김 | 206 | 340 |  |  |  | 3/10 |
| train/equipment | 옮김 | 377 | 599 |  | 130(26) | 9.4% | 14/15 |
| train/fittings | 옮김 | 70 | 115 |  |  |  | 2/3 |
| train/fleet | 옮김 | 137 | 269 |  |  |  | 15/15 |
| train/geometry | 옮김 | 287 | 448 |  |  |  | 55/55 |
| train/gtx-interior | 옮김 | 116 | 223 |  | 2(1) | 0.1% | 22/22 |
| train/gtx-lcd | 옮김 | 105 | 199 |  |  |  | 13/16 |
| train/handle-layout | 옮김 | 19 | 45 |  |  |  | 4/4 |
| train/index | 옮김 | 205 | 600 |  | 132(127) | 0.0% | 12/13 |
| train/intercity | 옮김 | 386 | 492 |  | 2(2) | 0.1% | 58/60 |
| train/interior | 옮김 | 351 | 602 |  | 132(30) | 0.6% | 10/15 |
| train/korail-seats | 옮김 | 5 | 10 |  |  |  | 3/3 |
| train/korail | 옮김 | 437 | 501 |  | 29(1) | 1.5% | 60/69 |
| train/lcd | 옮김 | 670 | 1527 |  |  |  | 34/43 |
| train/light-rail-interior | 옮김 | 108 | 208 |  | 9(6) | 0.1% | 10/10 |
| train/light-rail-lcd | 옮김 | 203 | 420 |  |  |  | 16/17 |
| train/line-nine-lcd | 옮김 | 152 | 298 |  |  |  | 8/13 |
| train/line2-controls | 옮김 | 85 | 131 |  | 16(1) | 0.5% | 8/8 |
| train/line5 | 옮김 | 28 | 55 |  |  |  | 9/9 |
| train/metro-desk | 옮김 | 217 | 407 |  | 70(42) | 1.2% | 22/23 |
| train/metro-display | 옮김 | 447 | 863 |  |  |  | 48/53 |
| train/nose | 옮김 | 467 | 618 |  |  |  | 4/49 |
| train/passenger-art | 옮김 | 191 | 346 |  |  |  | 13/13 |
| train/passenger-transfer | 옮김 | 75 | 118 |  |  |  | 4/5 |
| train/photo/K2 | 옮김 | 322 | 327 |  | 16(6) | 0.6% | 58/59 |
| train/photo/K3 | 옮김 | 174 | 273 |  | 4(2) | 0.1% | 37/37 |
| train/photo/K4 | 옮김 | 208 | 368 |  | 6(2) | 0.2% | 32/32 |
| train/photo/K6 | 옮김 | 171 | 312 |  | 2(2) | 0.1% | 36/36 |
| train/photo/K7 | 옮김 | 198 | 300 |  | 7(3) | 0.2% | 44/44 |
| train/photo/K8 | 옮김 | 157 | 266 |  | 3(2) | 0.1% | 29/29 |
| train/photo/K9 | 옮김 | 192 | 325 |  | 9(2) | 0.3% | 39/39 |
| train/photo/Ka | 옮김 | 148 | 292 |  | 4(4) | 0.1% | 48/49 |
| train/photo/Kb | 옮김 | 104 | 158 |  | 2(2) | 0.0% | 18/18 |
| train/photo/Kc | 옮김 | 267 | 495 |  | 14(1) | 0.9% | 51/51 |
| train/photo/Kd | 옮김 | 212 | 356 |  | 6(2) | 0.3% | 49/49 |
| train/photo/KeX | 옮김 | 215 | 372 |  |  |  | 2/7 |
| train/photo/Kf | 옮김 | 191 | 355 |  | 7(3) | 0.3% | 46/47 |
| train/photo/Kg | 옮김 | 171 | 279 |  | 2(1) | 0.1% | 26/26 |
| train/photo/Kh | 옮김 | 24 | 38 |  | 4(1) | 0.0% | 6/6 |
| train/photo/Ki | 옮김 | 150 | 247 |  | 2(1) | 0.1% | 36/36 |
| train/photo/Kl | 옮김 | 73 | 151 |  | 1(1) | 0.0% | 17/17 |
| train/photo/Km | 옮김 | 156 | 325 |  | 5(3) | 0.1% | 28/32 |
| train/photo/Ko | 옮김 | 156 | 260 |  | 2(1) | 0.1% | 33/33 |
| train/photo/Kp | 옮김 | 86 | 199 |  | 2(1) | 0.0% | 18/18 |
| train/photo/index | 옮김 | 41 | 64 |  |  |  | 5/5 |
| train/printing | 옮김 | 906 | 1733 |  |  |  | 107/116 |
| train/saloon-profile | 옮김 | 133 | 257 |  |  |  | 10/11 |
| train/saloon-seats | 옮김 | 166 | 408 |  | 113(18) | 3.5% | 18/18 |
| train/seated-load | 옮김 | 90 | 137 |  |  |  | 10/10 |
| train/seoul-saloon | 옮김 | 462 | 932 |  | 113(20) | 10.7% | 46/47 |
| train/shell | 옮김 | 645 | 898 |  | 132(42) | 19.7% | 22/24 |
| train/woojin-interior | 옮김 | 89 | 170 |  | 3(1) | 0.2% | 14/14 |
| train/woojin | 옮김 | 197 | 229 |  | 3(1) | 0.1% | 40/40 |

### 운행 자료

| 웹 모듈 | 상태 | 웹 줄 | Rust 줄 | 시험 | 나오는 입력(서로 다른 출력) | 출력 비중 | 불린 함수 |
|---|---|---:|---:|---:|---:|---:|---:|
| seoul/brake-blend | 옮김 | 45 | 62 |  |  |  | 8/8 |
| seoul/calendar | 옮김 | 18 | 39 |  |  |  | 3/3 |
| seoul/changeover | 옮김 | 89 | 271 |  |  |  | 11/15 |
| seoul/cover | 옮김 | 11 | 43 |  |  |  | 3/4 |
| seoul/dispatch | 옮김 | 88 | 165 |  |  |  | 11/13 |
| seoul/dynamics | 일부 | 36 | 1 |  |  |  | 2/9 |
| seoul/environment | 옮김 | 16 | 136 |  |  |  | 4/4 |
| seoul/guro-profile | 옮김 | 91 | 95 |  |  |  | 10/11 |
| seoul/gyeongin-platforms | 옮김 | 34 | 47 |  |  |  | 3/3 |
| seoul/gyeongin-profile | 옮김 | 53 | 45 |  |  |  | 6/6 |
| seoul/ko | 옮김 | 55 | 207 |  |  |  | 4/5 |
| seoul/network | 옮김 | 464 | 1071 |  |  |  | 31/40 |
| seoul/noise-w1 | 옮김 | 19 | 20 |  |  |  | 2/2 |
| seoul/noise-w2 | 옮김 | 15 | 16 |  |  |  | 2/2 |
| seoul/noise-w3 | 옮김 | 22 | 23 |  |  |  | 2/2 |
| seoul/noise | 옮김 | 161 | 264 |  |  |  | 16/16 |
| seoul/rail-curves | 옮김 | 86 | 141 |  |  |  | 3/5 |
| seoul/seongsu | 옮김 | 155 | 295 |  |  |  | 29/29 |
| seoul/service | 옮김 | 96 | 393 |  |  |  | 8/10 |
| seoul/stock | 옮김 | 55 | 107 |  |  |  | 3/3 |
| seoul/terminal | 옮김 | 6 | 10 |  |  |  | 1/2 |
| seoul/track-spacing | 옮김 | 93 | 149 |  |  |  | 12/12 |
| seoul/yongsan-profile | 옮김 | 28 | 47 |  |  |  | 8/8 |

### 공통

| 웹 모듈 | 상태 | 웹 줄 | Rust 줄 | 시험 | 나오는 입력(서로 다른 출력) | 출력 비중 | 불린 함수 |
|---|---|---:|---:|---:|---:|---:|---:|
| city | 없음 | 107 |  |  |  |  | 3/3 |
| course | 옮김 | 214 | 451 |  |  |  | 31/32 |
| i18n | 일부 | 104 | 32 |  |  |  | 8/10 |
| identity | 옮김 | 138 | 323 |  |  |  | 9/10 |
| lines | 옮김 | 95 | 145 |  |  |  | 10/12 |
| simulation | 옮김 | 524 | 1093 |  |  |  | 15/52 |
| ui | 없음 | 60 |  |  |  |  | 2/2 |

### 선로 칸만 따로 만든 대조

열차나 도시 없이 선로 칸 세 개(180 m)만 양쪽에서 만들어 비교했다. 입력 75곳의 결과이고, 숫자는 그리기에서 비교한 정점과 인스턴스의 수다. 재질의 텍스처 그림은 비교하지 않는다.

| 웹 모듈 | 같은 입력 | 비트 동일 | 끝자리 1 | 큰 차이 | 빠짐 | 남음 | 그림자·순서·재질 값 | 처음 발견된 차이 |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| scene/ballast | 40/40 | 685360 | 0 | 0 | 0 | 0 | 0 |  |
| scene/catenary | 41/41 | 38912 | 0 | 0 | 0 | 0 | 0 |  |
| scene/guideway | 4/4 | 65664 | 0 | 0 | 0 | 0 | 0 |  |
| scene/mountain-tunnel | 9/9 | 61754 | 0 | 0 | 0 | 0 | 0 |  |
| scene/namwirye | 1/1 | 5209 | 0 | 0 | 0 | 0 | 0 |  |
| scene/rail-ground | 38/38 | 47796 | 0 | 0 | 0 | 0 | 0 |  |
| scene/rigid-ocs | 32/32 | 101290 | 0 | 0 | 0 | 0 | 0 |  |
| scene/seoul-facades | 23/23 | 11038 | 0 | 0 | 0 | 0 | 0 |  |
| scene/seoul-tunnel | 26/26 | 82441 | 0 | 0 | 0 | 0 | 0 |  |
| scene/verge | 23/23 | 16673 | 0 | 0 | 0 | 0 | 0 |  |
| scene/way | 75/75 | 834934 | 0 | 0 | 0 | 0 | 0 |  |
| scene/wayside | 56/56 | 4039 | 0 | 0 | 0 | 0 | 0 |  |
| scene/waysideBoards | 64/64 | 649 | 0 | 0 | 0 | 0 | 0 |  |
| scene/yeongjong | 1/1 | 3300 | 0 | 0 | 0 | 0 | 0 |  |

<!-- 여기까지 -->
