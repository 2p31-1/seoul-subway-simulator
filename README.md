# 서울 지하철 시뮬레이터 · macOS Metal

[시작하기](#시작하기) · [조작](#조작) · [둘러보기](#둘러보기) · [명령줄](#명령줄과-화면-저장) · [제한 사항](#제한-사항) · [라이선스](#라이선스) · [상세 문서](native/metal/README.md)

서울 1~9호선과 수도권 전철 **38개 운행 계통**을 Mac에서 직접 운전하는 3D 시뮬레이터입니다. Rust와 winit으로 창을 열고 wgpu의 Metal 백엔드로 그립니다. 빌드한 뒤에는 브라우저나 Node.js 없이 실행됩니다.

> **이 가지(`feature/web`)는 웹판을 이어서 고치는 곳입니다.** 앱(`native/`)은 44회차 배포 때의 코드에서 멈춰 있고, 새 앱 개발은 다른 가지에서 합니다. 앱에서 먼저 바뀌어 웹으로 옮길 것은 그 가지의 `docs/web-port-list.md`에 적습니다.

## 웹판 실행과 시험

Node.js 22.18 이상이 필요합니다. 화면을 찍는 도구에는 Chrome도 필요합니다. 저장소 루트에서 실행합니다.

```sh
npm ci
npm run dev                        # 개발 서버, http://127.0.0.1:5287/
npm run build && npm start         # 배포본을 만들어 같은 주소로 열기
PORT=5300 npm run dev              # 다른 포트
```

| 고친 것 | 돌릴 검사 |
| --- | --- |
| 무엇이든 | `npx tsc --noEmit`, `npm test`, `npm run build` |
| 시험 파일 하나만 | `node --test tests/concourse.test.mjs` |
| 역, 계단, 대합실, 출구 | `node scripts/seoul/audit-walk.mjs K2 --only 한양대,뚝섬` |
| 선로 가까이의 구조물 | `node scripts/seoul/audit-envelope.mjs --stations --jobs 1 K2` |
| 땅과 옹벽 | `node scripts/seoul/audit-cuts.mjs --runs K4` |

노선 기호(`K1`, `Kc` 등)와 나머지 검사는 [서울 자료와 검사 안내](scripts/seoul/README.md)에 있습니다. 전 노선 걷기 검사는 오래 걸리니 고친 노선만 고르는 편이 좋습니다. 장면 코드는 `src/scene/`, 노선과 역 자료는 `src/seoul/`과 `public/data/`, 소리는 `public/audio/`에 있습니다.

이 프로젝트는 게임에 등장하는 철도·버스 운영사, 자동차 제조사 및 편의점 등 각 브랜드의 소유 기업과 무관한 비공식 프로젝트입니다.

![조작판을 띄운 3호선 운전실에서 동호대교 트러스를 지나며 압구정으로 향하는 화면](docs/images/seoul/metal/oksu.png)

| 1호선 한강철교 · 드론 시점 | 7호선 청담대교 하층 · 22시 |
| --- | --- |
| ![한강 위 철교를 건너는 1호선 전동차와 수면에 비친 강변 건물](docs/images/seoul/metal/hangang.png) | ![야간 청담대교 하층 선로와 강 건너 불 켜진 건물](docs/images/seoul/metal/cheongdam-night.png) |
| 경춘선 가평 → 굴봉산 | 운행도(G) |
| ![북한강 다리를 건너는 경춘선 전동차](docs/images/seoul/metal/gapyeong.jpg) | ![지형 위에 표시한 노선과 역, 운행 중인 열차 위치](docs/images/seoul/metal/route-map.png) |

모든 사진은 이 저장소의 Metal 앱으로 렌더링한 게임 화면입니다. 웹판의 운행·장면·소리·화면을 Rust로 옮긴 코드가 Metal로 그리며 JavaScript를 실행하지 않습니다([설명](#웹판과-같은-화면)). 차종별 운전대와 CCTV, 좌석과 입석 승객, 반대편 열차, 날씨, 시작 화면과 조작판이 웹판과 같습니다.

| 3호선 동호대교 · 운전실 | 3호선 동호대교 · 외부 |
| --- | --- |
| ![운전대 계기와 CCTV 너머로 주황색 동호대교 트러스가 보이는 운전실](docs/images/seoul/metal/live-cab.jpg) | ![동호대교 진입로를 달리는 오금행 3호선 전동차](docs/images/seoul/metal/live-train.jpg) |
| 3호선 객실 | 7호선 청담대교 · 20:30 |
| ![승객이 앉고 서 있는 3호선 객실](docs/images/seoul/metal/live-saloon.jpg) | ![청담대교 하층을 달리는 야간 운전실](docs/images/seoul/metal/live-night.jpg) |
| 1호선 한강철교 · 드론과 조작판 | 2호선 한양대역 · 드론 |
| ![조작판을 띄운 채 강 위에서 내려다본 한강철교의 1호선 전동차](docs/images/seoul/metal/live-drone.jpg) | ![한양대역 지붕과 왕십리로의 차량, 보도블록](docs/images/seoul/metal/live-hanyang.jpg) |

제한속도를 크게 넘긴 채 계속 달리면 탈선합니다. 차량의 꺾임과 파손, 긴급차량의 자리는 실제 사고를 계산한 것이 아니라 보기에 맞게 정한 연출입니다([설명](docs/metal-parity/derailment.md)).

| 탈선 · 추적 시점 | 탈선 · 결과 창 |
| --- | --- |
| ![가운데가 끊어진 차량과 지그재그로 꺾인 1호선 전동차](docs/images/seoul/metal/derail-chase.jpg) | ![도로에 소방차와 구급차가 서 있는 현장과 결과 창](docs/images/seoul/metal/derail-report.jpg) |

![노선도와 계통 카드가 있는 시작 화면](docs/images/seoul/metal/live-select.jpg)

같은 위치와 카메라에서 왼쪽은 웹판(WebGL), 오른쪽은 이 화면입니다. 위에서부터 1호선 한강철교 드론 시점, 9호선 급행 운전실, 시작 화면이며 앞의 두 장에는 조작판이 있습니다. 비교 방법과 남은 차이는 [일치 작업 현황](docs/metal-parity/status.md)에 있습니다.

![한강철교 드론 시점, 9호선 급행 운전실, 시작 화면을 웹판과 Metal판으로 나란히 비교한 화면](docs/images/seoul/metal/web-compare.jpg)

### 웹판과 같은 화면

시작 화면에서 노선을 골라 운전하고 시점을 바꾸는 데까지 웹판과 같습니다. 비교용 3D 화면 499개와 조작판·메뉴 화면 20개를 웹판과 견주었고, [아직 다른 곳](docs/metal-parity/status.md#javascript-없는-경로에-남은-차이)은 따로 적어 둡니다. 실제 창에서의 크기 조절, 전체 화면, 긴 주행과 스피커로 나오는 소리는 아직 확인하지 않았습니다.

웹 코드를 앱 안의 JavaScriptCore에서 실행하는 비교용 경로(`run.sh --live`)는 Cargo 기능 `web-oracle`로 빌드할 때만 들어갑니다. 이전에 따로 만들었던 Metal 전용 장면과 `--legacy` 옵션은 지웠습니다.

macOS TestFlight 앱도 2612190608 다음 빌드부터 이 화면을 엽니다. 웹 코드를 실행하던 이전 화면은 배포본에 없고 되돌리는 설정도 없습니다. 이전 화면이 필요하면 TestFlight에서 2612190608 이하의 빌드를 설치하거나, `web-oracle` 기능을 켜고 직접 빌드해 `--live`로 여세요.

![Rust로 옮긴 코드만으로 청담대교를 달리는 7호선 운전실과 조작판](docs/images/seoul/metal/native-cab.jpg)

아래에서 왼쪽은 웹판, 오른쪽은 이 장면입니다. 위에서부터 3호선 옥수역 운전실, 옥수역 드론 시점, 7호선 청담대교의 밤입니다.

![옥수역 운전실과 드론 시점, 청담대교 야간 화면을 웹판과 Rust 이식판으로 나란히 비교한 화면](docs/images/seoul/metal/native-compare.jpg)

## 시작하기

Metal을 지원하는 Mac, Xcode 명령줄 도구, rustup의 stable 도구 모음, Node.js 22.18 이상이 필요합니다. Node.js는 빌드 중 저장소의 노선·운행 자료를 변환할 때만 씁니다. Cargo 의존성은 최초 빌드 때 내려받습니다. 저장소 루트에서 실행합니다.

```sh
npm ci
./native/metal/scripts/run.sh
```

인수 없이 실행하면 노선도가 있는 시작 화면이 열립니다. 노선과 출발역, 방향, 시각을 고르고 **직접 운전**을 누르세요.

처음에는 문이 열려 있고 역전기는 전진입니다. **Space**로 문을 닫고 **출발 부저가 끝난 뒤** **W**로 가속, **N**으로 중립, **S**로 제동합니다. 승강장의 정차표 앞뒤 1.25m 안에서 완전히 멈춘 뒤 **Space**로 문을 엽니다.

### Finder에서 실행할 앱 만들기

지형·도로·건물 자료를 포함한 로컬 임시 서명 앱을 만듭니다. `--smoke-test`는 별도 폴더에 복사한 앱으로 2호선 화면을 저장해 자료 읽기와 PNG 크기를 검사합니다.

```sh
native/package-metal.sh --smoke-test
open native/metal/target/release/SeoulMetal.app --args --route K2 --station 한양대 --direction -1 --time 08:07
```

## 조작

| 키 | 동작 |
| --- | --- |
| W / S | 역행 5단 ↔ 중립 ↔ 제동 8단을 한 단계씩 |
| N / 1 | 중립 / 비상제동 |
| ↑ / ↓ 또는 `[` `\` `]` | 정차 후 노치 N이나 제동에서 역전기 전진·중립·후진 |
| Space / X | 정차 시 문 열기·닫기 / 자동·수동 출입문 전환 |
| F | 지원 계통에서 다음 정차역까지 자동운전(ATO) 또는 해제 |
| 2 · 3 · 4 · 5 · 6 | 운전실 · 객실 · 창가 · 외부 · 전방 |
| 8 / 9 / 0 / V | 드론 / 걷기 / 날기 / 다음 시점 |
| C | 직접 운전과 승객 모드 전환 |
| 마우스 드래그 · 휠 / Y | 시선 회전 · 시야각 / 마우스 따라보기 |
| U / O / T | 전조등 / 안개등 / 배속 1·2·4배 |
| G / L | 운행도 / 정차역 목록 |
| Esc 또는 P / H / M | 일시정지 / 운전 안내 표시 / 음소거 |

전체 키와 수인분당선 분리형 손잡이 등 계통별 차이는 [Metal 상세 문서의 조작](native/metal/README.md#조작)을 참고하세요. Mac 키보드에 따라 기능 키와 Page Up·Down은 Fn 조합이 필요합니다.

- **정차를 지나쳤다면** 승강장 안에서 **초과**가 주황색으로 표시됩니다. 완전히 멈춘 뒤 제동을 건 채 `]`로 후진을 고르고 최고 25km/h로 되돌아오세요. [정차와 제동](native/metal/README.md#정차와-제동)
- **Esc**는 열차와 시계를 멈추고 메뉴를 엽니다. 다시 누르면 재개합니다. [일시정지와 자유비행](native/metal/README.md#일시정지와-자유비행)
- **9** 걷기 시점에서는 승강장을 걷고 계단으로 거리의 출구를 드나듭니다. Space를 두 번 누르면 날고, 땅에 닿으면 다시 걷습니다. 지하 대합실을 모두 만든 것은 아니어서 계단 끝에서 바로 이어지며, 지도 자료에 출구가 없는 역의 출구 자리는 추정입니다.
- **계속하기**: 운행 도중 앱이 꺼지면 시작 화면의 지도 왼쪽 아래에서 마지막 저장 지점부터 이을 수 있습니다. 운행 중 5초마다 저장합니다. [규칙과 시험](docs/metal-parity/saved-ride.md)
- **G** 운행도는 지형 위에 노선과 열차 위치를 보여 줍니다. [운행도](native/metal/README.md#운행도)

## 둘러보기

역, 차량, 승객, 거리, 한강의 구현 범위와 근거는 [웹판 설명](WEB.md)과 같습니다.

| 2호선 한양대 | 2호선 건대입구 |
| --- | --- |
| ![한양대역 승강장의 안전문과 안내](docs/images/seoul/metal/hanyang-platform.jpg) | ![건대입구역 승강장](docs/images/seoul/metal/konkuk.jpg) |
| 신분당선 강남 08:00 객실 | 2호선 객실 |
| ![신분당선 객실의 승객과 좌석](docs/images/seoul/metal/Kg-saloon.jpg) | ![2호선 객실의 승객과 손잡이](docs/images/seoul/metal/K2-saloon.jpg) |

| 7호선 자양 | 6호선 신내 | 수인분당선 고잔 |
| --- | --- | --- |
| ![자양역 승강장](docs/images/seoul/metal/jayang.jpg) | ![신내역 승강장](docs/images/seoul/metal/sinnae.jpg) | ![고잔역 승강장](docs/images/seoul/metal/gojan.jpg) |
| **1호선 구로 · 드론** | **인천공항 자기부상철도 1터미널** | **3호선 원당** |
| ![구로의 여러 승강장과 선로](docs/images/seoul/metal/guro.jpg) | ![자기부상철도 승강장](docs/images/seoul/metal/maglev-t1.jpg) | ![원당역 승강장](docs/images/seoul/metal/wondang.jpg) |

| 1호선 구로 남쪽 입체교차 · 드론 | 1호선 구일 · 상하층 승강장 |
| --- | --- |
| ![경부선 단선 고가가 경인선 선로 위로 넘어가는 구로 남쪽 입체교차](docs/images/seoul/metal/guro-junction.jpg) | ![인천행 완행만 위층을 쓰는 구일역 상하층 승강장](docs/images/seoul/metal/guil.jpg) |
| 1호선 한강철교 · 차창 높이 고정 시점 | 여의도 동쪽 둔치 · 비행 시점 |
| ![트러스 너머 강 건너 여의도](docs/images/seoul/metal/hangang-window.jpg) | ![한강 둔치와 63빌딩](docs/images/seoul/metal/yeouido-park.jpg) |
| 성수역 서쪽 | 경의중앙선 운길산 → 양수 |
| ![고가 선로와 저층 건물이 있는 성수역 서쪽](docs/images/seoul/metal/seongsu-west-1.jpg) | ![북한강을 건너는 경의중앙선 전동차와 옆의 옛 철교](docs/images/seoul/metal/yangsu.jpg) |

다른 화면: [한양대역 반대 방향](docs/images/seoul/metal/hanyang-outer.jpg) · [GTX-A 객실](docs/images/seoul/metal/Ko-saloon.jpg) · [2호선 외부](docs/images/seoul/metal/K2-flank.jpg) · [1호선 한강철교 창가](docs/images/seoul/metal/hangang-saloon.jpg) · [신도림](docs/images/seoul/metal/sindorim.jpg) · [도림천](docs/images/seoul/metal/dorimcheon.jpg) · [신정네거리](docs/images/seoul/metal/sinjeongnegeori.jpg)

## 명령줄과 화면 저장

```sh
./native/metal/scripts/run.sh --list                       # 계통 코드와 시종점
./native/metal/scripts/run.sh --route K2 --station 성수 --view front --time 11:00
```

`--station`은 역명이나 역 번호, `--direction -1`은 반대 방향입니다. `--view`는 `cab`, `front`, `passenger`, `window`, `exterior`, `drone`, `free`, `glide`를 받습니다. 나머지는 [명령줄과 검사](native/metal/README.md#명령줄과-검사)에 정리했습니다.

출시 빌드 후 실행 파일에 `--capture`를 주면 창과 소리 없이 1440×810 PNG를 저장합니다.

```sh
native/metal/target/release/seoul-metal --route K3 --station 옥수 --offset 417 \
  --speed 71 --notch 3 --capture oksu.png
```

README의 Metal 이미지는 `./native/metal/scripts/refresh-readme.sh`(ImageMagick 7 필요)로 같은 카메라와 시각에서 다시 만듭니다. 장면 검사는 `native/metal`에서 `./scripts/check.sh`로 실행합니다.

## 제한 사항

- 한 편성의 직접 운전, 승객 모드, 다음 정차역까지의 자동운전을 지원합니다. 신호와 기기 표시는 게임용 모사입니다.
- 건물 입면, 역 구조물 치수, 교각·가선·신호 위치에는 추정이 포함됩니다. 역이나 터널 입구에서 지형과 구조물이 겹치거나 외부 카메라가 구조물을 통과할 수 있습니다.
- 앱은 로컬 실행용 임시 서명이며 Apple 공증을 포함하지 않습니다. MetalFX, DLSS, 하드웨어 레이 트레이싱은 사용하지 않습니다.

## 문서

- [Metal 상세 문서](native/metal/README.md): 전체 조작, 명령줄, 검사 스크립트
- [전 역 검토 기록](docs/seoul-station-audit.md): 지운 Metal 전용 장면으로 찍은 승강장 렌더 2,088장
- [지하 승강장의 공용 마감과 배치](docs/seoul-underground-platforms.md): 바닥·벽·기둥·안전문 규칙과 역별 근거 사진
- [경의중앙·수인분당·경춘선 지상 승강장](docs/seoul-railway-platforms.md): 골판 지붕·보·의자·문 앞 점자블록과 근거 사진
- [데이터 갱신 절차](scripts/seoul/README.md)

## 라이선스

코드는 [MIT License](LICENSE)를 따릅니다. 지도·음원·이미지 등은 [자산별 이용 조건](ASSETS.md), [서울 자료 출처](public/licenses/seoul.md), [지형·재질 자료 출처](public/licenses/data.md)를 따릅니다.
