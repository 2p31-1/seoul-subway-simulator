# 서울 지하철 시뮬레이터 · macOS Metal

[시작하기](#시작하기) · [조작](#조작) · [둘러보기](#둘러보기) · [명령줄](#명령줄과-화면-저장) · [제한 사항](#제한-사항) · [라이선스](#라이선스) · [상세 문서](native/metal/README.md)

서울 1~9호선과 수도권 전철 **38개 운행 계통**을 Mac에서 직접 운전하는 3D 시뮬레이터입니다. Rust와 winit으로 창을 열고 wgpu의 Metal 백엔드로 그립니다. 빌드한 뒤에는 브라우저나 Node.js 없이 실행됩니다.

이 프로젝트는 게임에 등장하는 철도·버스 운영사, 자동차 제조사 및 편의점 등 각 브랜드의 소유 기업과 무관한 비공식 프로젝트입니다.

![조작판을 띄운 3호선 운전실에서 동호대교 트러스를 지나며 압구정으로 향하는 화면](docs/images/seoul/metal/oksu.png)

| 1호선 한강철교 · 드론 시점 | 7호선 청담대교 하층 · 22시 |
| --- | --- |
| ![한강 위 철교를 건너는 1호선 전동차와 수면에 비친 강변 건물](docs/images/seoul/metal/hangang.png) | ![야간 청담대교 하층 선로와 강 건너 불 켜진 건물](docs/images/seoul/metal/cheongdam-night.png) |
| 경춘선 가평 → 굴봉산 | 운행도(G) |
| ![북한강 다리를 건너는 경춘선 전동차](docs/images/seoul/metal/gapyeong.jpg) | ![지형 위에 표시한 노선과 역, 운행 중인 열차 위치](docs/images/seoul/metal/route-map.png) |

모든 사진은 이 저장소의 Metal 앱으로 렌더링한 게임 화면입니다. 운행, 장면, 소리, 화면이 모두 Rust 코드이며 JavaScript를 실행하지 않습니다. 역과 차량, 거리의 모습은 [실제 사진에 맞춰](#실제-사진에-맞추기) 고칩니다.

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
| ![고가 위에서 탈선해 가운데 차량이 찢어진 1호선 전동차](docs/images/seoul/metal/derail-chase.jpg) | ![도로에 소방차와 구급차가 서 있는 현장과 결과 창](docs/images/seoul/metal/derail-report.jpg) |

![노선도와 계통 카드가 있는 시작 화면](docs/images/seoul/metal/live-select.jpg)

![청담대교를 달리는 7호선 운전실과 조작판](docs/images/seoul/metal/native-cab.jpg)

### 실제 사진에 맞추기

처음에는 웹판을 Rust로 옮겨 만들었고, 지금은 실제 역과 열차의 사진에 맞춰 이 앱만 고칩니다. 그래서 웹판과 모습이 다릅니다. 38개 계통이 모두 한 지도를 함께 씁니다. 다만 1호선은 급행, 완행, 서동탄, 광명셔틀 가운데 무엇을 타는지에 따라 주변 선로와 땅이 다르게 보이는 자리가 남아 있습니다.

**지금 이 가지는 전체 시험을 거치지 않은 중간판입니다.** 바뀐 곳의 시험과 그림만 확인했습니다. 실제 창에서의 긴 주행과 스피커로 나오는 소리는 확인하지 않았습니다. 확인한 범위와 남은 흠은 [작업 현황](docs/metal-parity/status.md)에 있습니다.

| 청량리 · 일반열차 승강장 | GTX-A 동탄 · 고속열차 쪽 바닥 |
| --- | --- |
| ![초록 타일 승강장 양쪽에 파란 열차가 서 있고 기둥과 역명판에 청량리라고 적힌 승강장](docs/images/seoul/metal/cheongnyangni.jpg) | ![줄무늬 기둥과 에스컬레이터, 고속열차 안전문이 늘어선 동탄역 지하 승강장](docs/images/seoul/metal/dongtan-low.jpg) |
| **GTX-A 동탄 · 열차 앞** | **1호선 안양 · 간선 승강장** |
| ![벽의 동탄 역명판과 보라색 안전문 사이로 뻗은 터널 선로](docs/images/seoul/metal/dongtan-front.jpg) | ![초록 지붕 승강장 양옆으로 전차선과 선로가 이어진 안양역](docs/images/seoul/metal/anyang.jpg) |
| **1호선 남영 · 역명판** | **2호선 강남 · 08:10** |
| ![초록 지붕 아래 매단 남영 역명판과 안전문](docs/images/seoul/metal/namyeong.jpg) | ![문이 열린 열차와 줄을 선 승객, 광고판이 있는 강남역 승강장](docs/images/seoul/metal/gangnam-platform.jpg) |
| **상봉 · 한 지도를 쓰는 경의중앙선과 경춘선** | **경의중앙선 수색** |
| ![지붕 셋이 나란히 놓인 상봉역의 승강장과 옆 큰길](docs/images/seoul/metal/sangbong.jpg) | ![파란 물결 지붕의 승강장과 역사, 옆의 차량기지](docs/images/seoul/metal/susaek.jpg) |

## 시작하기

Metal을 지원하는 Mac, Xcode 명령줄 도구, rustup의 stable 도구 모음이 필요합니다. Cargo 의존성은 최초 빌드 때 내려받습니다. 저장소 루트에서 실행합니다.

```sh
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

역, 차량, 거리, 한강 자료의 출처는 [서울 자료 출처](native/assets/licenses/seoul.md)에 있습니다.

| 2호선 한양대 | 2호선 건대입구 |
| --- | --- |
| ![한양대역 승강장의 안전문과 안내](docs/images/seoul/metal/hanyang-platform.jpg) | ![건대입구역 승강장](docs/images/seoul/metal/konkuk.jpg) |
| 신분당선 강남 · 08:00 객실 | 2호선 강남 · 08:10 객실 |
| ![신분당선 객실의 승객과 좌석](docs/images/seoul/metal/Kg-passengers.jpg) | ![2호선 객실의 승객과 손잡이](docs/images/seoul/metal/K2-passengers.jpg) |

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

다른 화면: [5호선 신정 1번 출구](docs/images/seoul/metal/sinjeong-exit.jpg) · [9호선 삼성중앙](docs/images/seoul/metal/samseongjungang.jpg) · [한양대역 반대 방향](docs/images/seoul/metal/hanyang-outer.jpg) · [GTX-A 객실](docs/images/seoul/metal/Ko-saloon.jpg) · [2호선 외부](docs/images/seoul/metal/K2-flank.jpg) · [1호선 한강철교 창가](docs/images/seoul/metal/hangang-saloon.jpg) · [신도림](docs/images/seoul/metal/sindorim.jpg) · [도림천](docs/images/seoul/metal/dorimcheon.jpg) · [신정네거리](docs/images/seoul/metal/sinjeongnegeori.jpg)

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
- 앱은 로컬 실행용 임시 서명이며 Apple 공증을 포함하지 않습니다. MetalFX 업스케일링과 프레임 보간, 하드웨어 레이 트레이싱은 지원하는 기기의 설정에서 켤 수 있고 기본은 꺼짐입니다. DLSS는 사용하지 않습니다.

## 문서

- [Metal 상세 문서](native/metal/README.md): 전체 조작, 명령줄, 검사 스크립트
- [전 역 검토 기록](docs/seoul-station-audit.md): 지운 Metal 전용 장면으로 찍은 승강장 렌더 2,088장
- [지하 승강장의 공용 마감과 배치](docs/seoul-underground-platforms.md): 바닥·벽·기둥·안전문 규칙과 역별 근거 사진
- [경의중앙·수인분당·경춘선 지상 승강장](docs/seoul-railway-platforms.md): 골판 지붕·보·의자·문 앞 점자블록과 근거 사진
- [구현 문서 목록](docs/metal-parity/README.md)
- [데이터 갱신 절차](scripts/seoul/README.md)
- 웹판은 [`feature/web`](https://github.com/2p31-1/seoul-subway-simulator/tree/feature/web) 가지에 있습니다. 문서와 주석에 나오는 `src/` 경로는 그 가지의 파일을 가리킵니다.

## 라이선스

코드는 [MIT License](LICENSE)를 따릅니다. 지도·음원·이미지 등은 [자산별 이용 조건](ASSETS.md), [서울 자료 출처](native/assets/licenses/seoul.md), [지형·재질 자료 출처](native/assets/licenses/data.md)를 따릅니다.

## 개인정보

앱의 [개인정보처리방침](PRIVACY.md)입니다.
