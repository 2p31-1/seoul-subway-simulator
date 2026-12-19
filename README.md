# 서울 지하철 시뮬레이터 · macOS Metal

[시작하기](#시작하기) · [조작](#조작) · [둘러보기](#둘러보기) · [명령줄](#명령줄과-화면-저장) · [제한 사항](#제한-사항) · [라이선스](#라이선스) · [상세 문서](native/metal/README.md)

서울 1~9호선과 수도권 전철 **38개 운행 계통**을 Mac에서 직접 운전하는 3D 시뮬레이터입니다. Rust와 winit으로 창을 열고 wgpu의 Metal 백엔드로 그립니다. 빌드한 뒤에는 브라우저나 Node.js 없이 실행됩니다.

이 프로젝트는 게임에 등장하는 철도·버스 운영사, 자동차 제조사 및 편의점 등 각 브랜드의 소유 기업과 무관한 비공식 프로젝트입니다.

![3호선 운전실에서 동호대교 트러스를 지나며 압구정으로 향하는 화면](docs/images/seoul/metal/oksu.png)

| 1호선 한강철교 · 드론 시점 | 7호선 청담대교 하층 · 22시 |
| --- | --- |
| ![한강 위 철교를 건너는 1호선 전동차와 수면에 비친 강변 건물](docs/images/seoul/metal/hangang.png) | ![야간 청담대교 하층 선로와 강 건너 불 켜진 건물](docs/images/seoul/metal/cheongdam-night.png) |
| 경춘선 가평 → 굴봉산 | 노선도(G) |
| ![북한강을 건너는 경춘선의 청록색 아치교](docs/images/seoul/metal/gapyeong.jpg) | ![지형 위에 표시한 노선과 역, 운행 중인 열차 위치](docs/images/seoul/metal/route-map.png) |

모든 사진은 이 저장소의 Metal 앱으로 렌더링한 게임 화면입니다. 위 사진들은 `--legacy`로 여는 기존 Rust 장면입니다.

### 기본 화면: 웹판과 같은 장면

옵션 없이 실행하면 열리는 화면입니다. 웹판의 운행·장면·소리·화면을 Rust로 옮긴 코드가 Metal로 그리며 JavaScript를 실행하지 않습니다([설명](#javascript-없는-화면)). 차종별 운전대와 CCTV, 좌석과 입석 승객, 반대편 열차, 날씨, 시작 화면과 조작판이 웹판과 같습니다. 기존 Rust 장면은 `--legacy`로 엽니다. `--live`는 웹 코드를 앱 안의 JavaScriptCore에서 실행하는 비교용 화면이며, 이때만 그 코드를 포함해 빌드합니다.

```sh
./native/metal/scripts/run.sh
./native/metal/scripts/run.sh --live --query '?route=K7&station=자양'
./native/metal/scripts/run.sh --route K7 --station 자양
./native/metal/scripts/run.sh --legacy
```

| 3호선 동호대교 · 운전실 | 3호선 동호대교 · 외부 |
| --- | --- |
| ![운전대 계기와 CCTV 너머로 주황색 동호대교 트러스가 보이는 운전실](docs/images/seoul/metal/live-cab.jpg) | ![동호대교 진입로를 달리는 오금행 3호선 전동차](docs/images/seoul/metal/live-train.jpg) |
| 3호선 객실 | 7호선 청담대교 · 20:30 |
| ![승객이 앉고 서 있는 3호선 객실](docs/images/seoul/metal/live-saloon.jpg) | ![청담대교 하층을 달리는 야간 운전실](docs/images/seoul/metal/live-night.jpg) |
| 1호선 한강철교 · 드론과 조작판 | 2호선 한양대역 · 드론 |
| ![조작판을 띄운 채 강 위에서 내려다본 한강철교의 1호선 전동차](docs/images/seoul/metal/live-drone.jpg) | ![한양대역 지붕과 왕십리로의 차량, 보도블록](docs/images/seoul/metal/live-hanyang.jpg) |

![노선도와 계통 카드가 있는 시작 화면](docs/images/seoul/metal/live-select.jpg)

같은 위치와 카메라에서 왼쪽은 웹판(WebGL), 오른쪽은 이 화면입니다. 위에서부터 1호선 한강철교 드론 시점, 9호선 급행 운전실, 시작 화면이며 앞의 두 장에는 조작판이 있습니다. 비교 방법과 남은 차이는 [일치 작업 현황](docs/metal-parity/status.md)에 있습니다.

![한강철교 드론 시점, 9호선 급행 운전실, 시작 화면을 웹판과 Metal판으로 나란히 비교한 화면](docs/images/seoul/metal/web-compare.jpg)

### JavaScript 없는 화면

기본 화면은 웹판의 장면, 운행, 소리, 화면을 Rust로 옮긴 코드만으로 실행합니다. 시작 화면에서 노선을 골라 운전하고 시점을 바꾸는 데까지 동작합니다. 비교용 3D 화면 238개와 조작판·메뉴 화면 14개를 웹판과 견주었고, [아직 다른 곳](docs/metal-parity/status.md#javascript-없는-경로에-남은-차이)은 따로 적어 둡니다. 실제 창에서의 크기 조절, 전체 화면, 긴 주행과 스피커로 나오는 소리는 아직 확인하지 않았습니다.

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

인수 없이 실행하면 노선도가 있는 시작 화면이 열립니다. 노선과 출발역, 방향, 시각을 고르고 **직접 운전**을 누르세요. `--legacy`로 실행하면 **운행 선택**이 열립니다. 기본은 3호선 옥수역 오금 방향입니다. **← →**로 계통, **V**로 방향, **↑ ↓**로 출발역을 고르고 네 자리로 **출발 시각**(예: `0745`)을 입력한 뒤 **Enter**를 누르거나 **운전 시작**을 클릭하세요.

처음에는 문이 닫혀 있고 역전기는 전진입니다. **0.8초 출발 부저가 끝난 뒤** **W**로 가속하고 **N**으로 중립, **S**로 제동합니다. 승강장의 정차표 앞뒤 1.25m 안에서 완전히 멈추면 왼쪽 위에 **정위치**가 뜨고, **Space**로 문을 엽니다.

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
| ↑ / ↓ 또는 `[` `\` `]` | 정차·노치 N에서 역전기 전진·중립·후진 |
| Space / X | 정차 시 문 열기·닫기 / 자동·수동 출입문 전환 |
| F | 지원 계통에서 다음 정차역까지 자동운전(ATO) 또는 해제 |
| 2 · 3 · 4 · 5 · 6 · 7 | 운전실 · 전방 · 외부 추적 · 드론 추적 · 승강장 · 객실 |
| 9 / 0 / C | 자유 / 비행 / 다음 시점 |
| 마우스 드래그 · 휠 / Y | 시선 회전 · 시야각 / 마우스 따라보기 |
| U / O / L | 전조등 / 안개등 / 주야간 전환(시계 12시간 이동) |
| G / Tab / F1 | 노선도 / 운행 선택 / 조작 도움말 |
| Esc / P / M / T | 일시정지 메뉴 / 일시정지 / 음소거 / 구동음 샘플 |

전체 키와 수인분당선 분리형 손잡이 등 계통별 차이는 [Metal 상세 문서의 조작](native/metal/README.md#조작)을 참고하세요. Mac 키보드에 따라 기능 키와 Page Up·Down은 Fn 조합이 필요합니다.

- **정차를 지나쳤다면** 승강장 안에서 **초과**가 주황색으로 표시됩니다. 완전히 멈춘 뒤 N → `]`로 후진을 고르고 최고 5km/h로 되돌아오세요. [정차와 제동](native/metal/README.md#정차와-제동)
- **Esc**는 열차와 시계를 멈추고 메뉴를 엽니다. **멈춘 채 둘러보기**를 고르면 비행 시점에서 W/S·A/D·Space/E·Shift/Q로 자유롭게 움직이고, 휠로 이동 속도(1~180m/s)를 바꿉니다. **2**로 운전실에 돌아와 **P**로 재개합니다. [일시정지와 자유비행](native/metal/README.md#일시정지와-자유비행)
- **G** 노선도에서는 드래그·핀치로 지도를 움직이고 역을 클릭해 **Enter**로 새 운행을 시작합니다. 운전 중에는 열차 위치가 표시됩니다. [노선도](native/metal/README.md#노선도)

## 둘러보기

### 운전과 시점

해의 방향, 하늘색, 그림자와 밝기가 게임 시계에 따라 바뀝니다. HDR 환경광, 햇빛과 전조등 그림자, 4배 멀티샘플링과 접촉 음영을 적용하고, Retina 화면에서는 메뉴와 운전 안내를 실제 픽셀 해상도로 그립니다.

운전대 계기는 제동 노치와 속도에 따라 회생·공기제동 분담과 제동통 압력을 보여 줍니다. 구동음·제동음·출입문 경고음은 48kHz 스테레오로 합성하고, 출발·접근 안내는 macOS에 설치된 한국어·영어 음성으로 재생합니다.

| 9호선 급행 자동운전 | 경의중앙선 덕소 부근 화물열차 |
| --- | --- |
| ![9호선 급행이 다음 정차역까지 자동운전하는 화면](docs/images/seoul/metal/express-ato.png) | ![원통형 시멘트 화차를 끄는 전기기관차](docs/images/seoul/metal/freight.jpg) |

경의중앙선 망우~지평과 경부선 구간에는 시멘트 화차·컨테이너 화차를 끄는 배경 화물열차가 20분 간격으로 다닙니다.

### 역과 승강장

**6**으로 정차역 승강장에서 열차를, **7**로 첫 칸 객실을 봅니다. 승강장과 객실에는 시각에 따라 대기·착석 승객이 늘고 줄며, 열 가지 승객 모델이 고개와 무게중심을 움직입니다. 공통형 승강장 안전문과 일부 역의 전용 안전문은 승하차 쪽 차량문과 함께 약 0.8초에 걸쳐 열리고 닫힙니다.

| 2호선 한양대 · 왕십리로 쪽 | 2호선 건대입구 · 반높이 안전문 |
| --- | --- |
| ![한양대역 도로 쪽 승강장의 유리창과 안전문](docs/images/seoul/metal/hanyang-inner.jpg) | ![건대입구 철골 지붕 아래 반높이 안전문과 벤치](docs/images/seoul/metal/konkuk.jpg) |
| 신분당선 강남 08:00 객실 | 2호선 객실 |
| ![신분당선 객실의 일반석과 비워 둔 임산부석](docs/images/seoul/metal/Kg-saloon.jpg) | ![2호선 첫 칸 긴 좌석의 착석 승객과 손잡이](docs/images/seoul/metal/K2-saloon.jpg) |

한양대역은 두 승강장 각 210m 전 구간과 안전문 40쌍, 옹벽·지붕·터널 입구까지 배치했습니다. 이 밖에 네 차례에 걸쳐 1~9호선과 수도권 전철의 여러 승강장에 기둥·천장·조명·안전문 등을 역별로 구분했고, 나머지 역은 공용 형상을 씁니다. 역 목록은 [역과 선로 주변](native/metal/README.md#역과-선로-주변)에 있습니다.

| 7호선 자양 | 6호선 신내 | 수인분당선 고잔 |
| --- | --- | --- |
| ![자양역의 격자형 철골 지붕과 유리벽](docs/images/seoul/metal/jayang.jpg) | ![신내역 안전문 위로 이어지는 조명과 덕트](docs/images/seoul/metal/sinnae.jpg) | ![고잔역의 녹색 곡면 지붕](docs/images/seoul/metal/gojan.jpg) |
| **1호선 구로 · 드론** | **인천공항 자기부상철도 1터미널** | **3호선 원당** |
| ![구로의 여러 승강장과 선로](docs/images/seoul/metal/guro.jpg) | ![자기부상철도 승강장의 높은 천장과 흰색 보](docs/images/seoul/metal/maglev-t1.jpg) | ![선로를 덮는 원당역 철골 박공지붕](docs/images/seoul/metal/wondang.jpg) |

| 1호선 구로 남쪽 입체교차 · 드론 | 1호선 구일 · 상하층 승강장 |
| --- | --- |
| ![경부선 단선 고가가 경인선 선로 위로 넘어가는 구로 남쪽 입체교차](docs/images/seoul/metal/guro-junction.jpg) | ![인천행 완행만 위층을 쓰는 구일역 상하층 승강장](docs/images/seoul/metal/guil.jpg) |

구로 남쪽에서는 경부선 단선 고가가 경인선 완행·급행 4선 위로 넘어가고, 구일역은 인천행 완행만 위층을 씁니다. 선형과 교차 순서는 OSM 지도를 따랐습니다. 자갈 도상, 회색 콘크리트 고가와 T형·문형 교각, 청록·회색 난간, 구일 아래층 지붕 색은 사진과 주행 영상을 대조했습니다. 고가 높이, 교각 간격, 승강장 폭과 구일 위층 지붕은 추정값입니다.

| 1호선 한강철교 · 차창 높이 고정 시점 | 1호선 한강철교 · 실제 객실 | 여의도 동쪽 둔치 · 비행 시점 |
| --- | --- | --- |
| ![리벳 사재와 점검로 난간 너머 강 건너 63빌딩](docs/images/seoul/metal/hangang-window.jpg) | ![객실 창으로 보이는 초록 이중 사재와 강](docs/images/seoul/metal/hangang-saloon.jpg) | ![밝은 호안과 자전거길, 수목 뒤의 63빌딩](docs/images/seoul/metal/yeouido-park.jpg) |

한강철교 1호선 완행선(D선)은 북단에서 500~1111m 구간이 리벳 트러스입니다. 패널마다 이중 사재와 덧판을 두고 점검로 난간을 따로 그렸으며, 나란한 A·B·C선 트러스와 겹치지 않게 했습니다. 첫 장면은 북단에서 700m 지점, 차창 높이에 둔 고정 카메라로 D·C선 트러스 너머 63빌딩을 담았습니다. 실제 객실 시점(둘째 장면)에서는 63빌딩이 창틀 위로 벗어나 보이지 않습니다. 셋째 장면은 여의도 동쪽 둔치 위 비행 시점으로, 차창 장면이 아닙니다. 자전거길과 산책로 선형은 OSM을 따랐고, 호안 높이·폭과 수목 배치, 트러스 판재 치수는 사진을 보고 정한 추정값입니다.

### 선로 주변과 거리

주행 위치 주변 약 2.2km의 지형·건물·도로를 백그라운드에서 갱신하고, 원경 지형은 약 12km까지 이어집니다. 한강 수면에는 교각과 강변 건물이 물결을 따라 일렁입니다. 선로 가까운 건물은 아파트 발코니·사무실 유리창·평지붕 설비를 구분하고, 일부 상가에는 상호를 표시합니다.

건대입구 등 일부 인도에는 보행자가 걷고, 차도에는 승용차와 시내버스가 오른쪽 차선을 따라 달립니다. 차량 위치는 시뮬레이션 시각에서 계산하므로 일시정지하면 비행 중에도 그 자리에 멈춥니다.

| 건대입구 인도 | 성수역 서쪽 |
| --- | --- |
| ![건대입구역 주변 인도를 걷는 보행자와 차도의 승용차](docs/images/seoul/metal/konkuk-sidewalk.jpg) | ![아차산로 차선과 고가 교각, 선로 옆 저층 건물](docs/images/seoul/metal/seongsu-west-1.jpg) |
| 경의중앙선 운길산 → 양수 | 2호선 차량 측면 |
| ![철도 복선과 옆의 갈색 구교](docs/images/seoul/metal/yangsu.jpg) | ![2호선 전동차의 차체와 출입문](docs/images/seoul/metal/K2-flank.jpg) |

다른 화면: [한양대역 승강장](docs/images/seoul/metal/hanyang-platform.jpg) · [한양대역 교정 쪽](docs/images/seoul/metal/hanyang-outer.jpg) · [2호선 하부](docs/images/seoul/metal/K2-underfloor.jpg) · [GTX-A 객실](docs/images/seoul/metal/Ko-saloon.jpg) · [신도림](docs/images/seoul/metal/sindorim.jpg) · [도림천](docs/images/seoul/metal/dorimcheon.jpg) · [신정네거리](docs/images/seoul/metal/sinjeongnegeori.jpg)

## 명령줄과 화면 저장

```sh
./native/metal/scripts/run.sh --list                       # 계통 코드와 시종점
./native/metal/scripts/run.sh --route K2 --station 성수 --view platform --time 11:00
./native/metal/scripts/run.sh --route K5M --station 강동 --offset 430 --map
```

`--station`은 역명이나 역 번호, `--direction -1`은 반대 방향, `--offset`은 선택한 역에서 진행 방향으로 이동할 거리(m)입니다. `--view`는 `cab`, `front`, `chase`, `drone`, `platform`, `saloon`, `free`, `flight`를 받습니다. `--night`, `--ato`, `--paused`, `--mute`, `--speed`, `--notch` 등은 [명령줄과 검사](native/metal/README.md#명령줄과-검사)에 정리했습니다.

출시 빌드 후 실행 파일에 `--headless`를 주면 창과 소리 없이 1440×810 PNG를 저장합니다.

```sh
native/metal/target/release/seoul-metal --headless --route K3 --station 옥수 --offset 417 --view cab \
  --speed 71 --notch 3 --capture oksu.png
```

README의 Metal 이미지는 `./native/metal/scripts/refresh-readme.sh`(Python 3·ImageMagick 7 필요)로 같은 카메라와 시각에서 다시 만듭니다. 장면 검사는 `native/metal`에서 `./scripts/check.sh`로 실행합니다.

## 제한 사항

- 한 편성의 직접 운전과 다음 정차역까지의 자동운전만 지원합니다. 시각표 기반 주변 열차, 신호 연동, 승하차, 차량 선택, 기상 변화는 없습니다. 자동운전은 시각표 출발 시각을 기다리지 않습니다.
- 객실 시점은 첫 번째 차량에 고정됩니다. 섬식·단선 승강장에는 대기 승객이 없고, GTX-A와 공항철도 직통열차의 독립 좌석에는 승객을 배치하지 않습니다.
- 도로에는 화물차·승합차, 교차로 신호 대기, 버스 노선 표시가 없습니다. 맞은편 화물열차는 실제 운행표와 연동하지 않는 배경입니다.
- 건물 입면, 역 구조물 치수, 교각·가선·신호 위치에는 추정이 포함됩니다. 역이나 터널 입구에서 지형과 구조물이 겹치거나 외부 카메라가 구조물을 통과할 수 있습니다. 신호와 기기 표시는 게임용 모사입니다.
- 앱은 로컬 실행용 임시 서명이며 Apple 공증을 포함하지 않습니다. MetalFX, DLSS, 하드웨어 레이 트레이싱은 사용하지 않습니다.
- 네이티브 앱에는 [Pretendard](native/fonts/README.md) Regular·Medium·Bold(v1.3.9, SIL OFL 1.1)를 라이선스와 함께 포함합니다. 서울남산체·코레일체 원본 파일은 배포하지 않습니다. 빌드하는 컴퓨터에 설치돼 있으면 해당 역의 역명 표기만 빌드 시 생성해 넣고, 설치돼 있지 않으면 Pretendard Bold로 대체합니다. 구동음 샘플 WAV는 포함하지 않으며, 샘플이 없으면 합성음만 사용합니다.

## 문서

- [Metal 상세 문서](native/metal/README.md): 전체 조작, 역별 구현 범위, 검사 스크립트
- [전 역 검토 기록](docs/seoul-station-audit.md): 38개 계통 양방향 승강장 렌더 2,088장
- [데이터 갱신 절차](scripts/seoul/README.md)

## 라이선스

코드는 [MIT License](LICENSE)를 따릅니다. 지도·음원·이미지 등은 [자산별 이용 조건](ASSETS.md), [서울 자료 출처](public/licenses/seoul.md), [지형·재질 자료 출처](public/licenses/data.md)를 따릅니다.
