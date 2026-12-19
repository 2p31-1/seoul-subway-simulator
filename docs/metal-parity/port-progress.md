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
(cd native/metal && PORT_PARTS=<폴더> PORT_DUMP=<폴더> cargo test -p seoul-port --release --features oracle --test coverage)   # 폴더는 절대 경로
node scripts/port/coverage-parts.mjs compare <폴더> '/K3a/' 4        # 모듈별 차이. 끝 숫자는 동시 실행 수
```

거리에 따라 바뀌는 물체(자갈, 풀)는 모든 단계를 비교하고, 도시가 싣는 나무 재질은 양쪽에 똑같이 넣는다. 인덱스는 자료형(웹 u16, Rust u32)이 아니라 값을 비교한다. `-0`과 `0`은 같게 본다. Rust가 만들지 못한 입력도 실패로 친다.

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
- `material.name`은 웹 재질의 이름이다. 나머지 값은 적은 것만 비교한다.
- `range`와 `instance_extra`, 모프 가중치는 아직 비교하지 않는다.

## 표 읽는 법

- **상태**: `없음` → `병합 전`(다른 브랜치에서 작성 중) → `작성 중`(소스에 `todo!`가 남음) → `일부`(Rust 줄이 웹의 절반 미만) → `옮김` → `함수 대조`(모듈의 `oracle::check` 시험이 모두 통과. 비교한 사례에서만 같다는 뜻) → `대조 n/m`(입력 m개 중 n개에서 같음) → `대조 통과`. `옮김`은 파일이 채워졌다는 뜻일 뿐 맞다는 뜻이 아니다.
- **시험**: 이 모듈의 단위 시험 가운데 통과한 수다. 웹과 비교하지 않는 시험도 들어 있어 이것만으로는 대조로 보지 않는다.
- **남은 JS**: 웹 코드 줄(주석과 빈 줄 제외)과 장면 출력(정점과 인스턴스 수) 두 가지로 센다. 장면 출력이 없는 모듈(계산, 자료, 재질)은 앞의 것에만 들어간다.
- **불린 함수**: 한 번도 부르지 않은 함수 안의 함수는 엔진이 알려 주지 않아 전체 수가 조금 적게 잡힌다.
- 장면 묶음에 들어가지 않는 조작 화면, 지도, 음향은 세지 않는다.

## 현황

<!-- 여기부터 coverage-report.mjs가 쓴다 -->
<!-- 여기까지 -->
