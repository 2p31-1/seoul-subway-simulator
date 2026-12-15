# 서울 지하철 시뮬레이터 · macOS Metal

macOS에서 Rust와 winit으로 창을 열고 wgpu의 Metal 백엔드로 그리는 직접 운전용 프로그램입니다. 웹판과 선형·정차역, 노치 전환 규칙, 종방향 가감속 계산을 공유합니다. 실행 중에는 브라우저나 Node.js가 필요하지 않습니다.

## 시작하기

저장소 루트에서 실행합니다. Metal을 지원하는 Mac, Xcode 명령줄 도구, rustup의 stable 도구 모음, TypeScript를 직접 읽을 수 있는 Node.js 22.18 이상과 저장소의 npm 의존성이 필요합니다. Cargo 의존성은 최초 빌드 때 내려받습니다.

```sh
./native/metal/scripts/run.sh
./native/metal/scripts/run.sh --menu
./native/metal/scripts/run.sh --list
./native/metal/scripts/run.sh --route K1 --station 용산 --direction 1 --view cab
./native/metal/scripts/run.sh --route K7 --station 자양 --offset 360 --view front --night
```

기본 위치는 3호선 옥수역 오금 방향입니다. 처음에는 문이 닫혀 있습니다. W를 길게 눌러 역행한 뒤 N으로 중립에 두고 S로 제동합니다. 정거장 중심에서 5m 이내에 정차하면 Space로 문을 열 수 있습니다. 문을 닫아야 다시 출발할 수 있습니다.

Tab으로 **운행 선택**을 열고 ← →로 계통, V로 반대 방향, ↑ ↓로 출발역을 고릅니다. Enter로 출발하거나 Esc로 기존 운전을 이어갑니다. 통과역과 종점은 메뉴에서 출발역으로 선택되지 않습니다. 진행 방향 자체를 바꾸는 것과 지금 타고 있는 선로에서 후진하는 것은 별개입니다.

루트에서 `native/package-metal.sh`를 실행하면 지형·도로·건물 등 구동 자료를 포함한 `native/metal/target/release/SeoulMetal.app`을 만듭니다. 로컬 임시 서명 앱입니다. 별도 개발 서버 없이 Finder로 열 수 있습니다.

## 조작

| 키 | 동작 |
| --- | --- |
| W / S | 제동 8단부터 중립을 거쳐 역행 5단까지 한 단계씩 가속·제동 |
| Z / A / Q | 역행 쪽 한 단계 / 중립 쪽 한 단계 / 제동 쪽 한 단계 |
| , / . | 제동 완해 / 제동 투입 |
| N / B 또는 슬래시 | 중립 / 비상제동 |
| ↑ / ↓ | 정차하고 노치를 N에 둔 뒤 전진·중립·후진을 한 단계씩 전환 |
| Space 또는 D | 정차 시 문 열기·닫기 |
| 1 / 2 / 3 / 4 | 운전실 / 전방 / 외부 추적 / 드론 추적 |
| ← → / Shift + ↑ ↓ | 좌우·상하 시선 회전 |
| 마우스 드래그 / 휠 | 시선 회전 / 시야각 조절 |
| Page Up / Page Down / R | 운전실 앞 / 뒤 이동, Shift와 함께 높이 조절 / 현재 시점 초기화 |
| U / O / L | 전조등 / 안개등 / 주야간 전환 |
| P / H / F3 / M | 일시정지 / 운전 안내 표시 / FPS / 음소거 |
| F | 지원 계통에서 다음 정차역까지 ATO 운전 또는 해제 |
| Tab / F1 | 운행 선택 / 조작 도움말 |

기본 수인분당선처럼 손잡이가 분리된 차량에서는 Q가 중립에서 멈추며 제동 중 Z로 제동이 풀리지 않습니다. 쉼표와 마침표로 제동을 조작하거나 W와 S를 사용합니다. 노치 키는 310ms 이후 135ms 간격으로 반복됩니다. Mac 키보드에 따라 기능 키와 Page Up·Down은 Fn 조합이 필요합니다.

후진은 재정차를 위해 최고 5km/h로 직전 정차역까지 가능합니다. 운행 계통을 반대로 바꾸려면 Tab에서 V를 누르세요. 운전실에서 Shift와 휠을 같이 사용해도 앞뒤로 움직입니다.

### 한 정차역 자동운전

웹판과 같은 계통에서 정차 후 전진 방향, 출입문 닫힘, 노치 N 상태로 F를 누르세요. 2호선은 실증 운전을 가정합니다. 급행은 통과역을 건너뛰고 다음 정차역에서 문을 엽니다. F를 다시 누르거나 노치를 조작하면 직접 운전으로 전환합니다. 네이티브판은 역까지 남은 거리와 앞 구간의 제한속도, 구배를 바탕으로 속도를 조절합니다. 시각표에 맞춰 출발 시각을 기다리는 기능은 웹판에서 이용하세요.

### 음향과 안내

48kHz 스테레오 구동음·제동음과 출입문 경고음은 Rust에서 합성합니다. 녹음에서 확인한 대역과 추정치는 [편성별 구동음](../../docs/traction.md)을 참고하세요. 웹판과 합성 방식과 음색이 일부 다릅니다. 안내 문안은 웹판의 출발·접근 안내를 공유하며 macOS에서 한국어와 영어 음성을 각각 찾아 재생합니다. 설치되지 않은 언어의 음성은 생략합니다. M은 합성음과 안내를 함께 켜거나 끕니다.

## 명령줄과 검사

`--list`에서 계통 코드와 정방향 시종점을 확인합니다. `--direction -1`은 반대 방향입니다. `--station`은 역명 또는 역 번호입니다. `--offset`은 선택한 역에서 운행 방향을 따라 이동하는 거리(m)입니다. `--view`는 `cab`, `front`, `chase`, `drone`을 지원합니다. `--yaw`와 `--pitch`는 기본 시선에서 회전할 각도(°)입니다.

```sh
cd native/metal
cargo test --release --locked
./scripts/check.sh
WINDOW_TEST=1 ./scripts/check.sh
target/release/seoul-metal --route K3 --station 옥수 --notch 5 --seconds 22 --capture target/oksu.png
target/release/seoul-metal --route K1 --station 용산 --offset 1400 --hide-hud --view drone --capture target/hangang.png
```

`--ato`는 지원 역에서 자동운전을 시작합니다. `--mute`는 소리를 끕니다. `--capture`와 `--frames` 검사는 무음입니다. `--capture`는 같은 Metal 렌더러로 1440×810 PNG를 저장합니다. `--speed`로 초기 속도(km/h), `--notch`로 초기 노치(-9~5), `--seconds`로 렌더링 전 물리 연산 시간을 지정합니다. `--frames 120`은 실제 창에서 120프레임 후 종료합니다.

일반 단위 시험은 선형·역 선택과 노치 반복, 출입문, 정차·후진, 시점·등화, 유휴 상태를 검사합니다. `check.sh`는 Metal 기기에서 38개 계통의 정방향 주간과 반대 방향 야간마다 P5로 22초 가속한 뒤 화면을 그립니다. `target/check/routes/`에 76장을, `target/check/`에 대표 시점들을 저장합니다. `WINDOW_TEST=1`이면 창을 열어 추가로 실행합니다. 렌더 성공 검사는 구간별 육안 검수와 구분됩니다.

## 데이터와 구현 범위

- 빌드할 때 `scripts/routes.mjs`가 [서울 노선 데이터](../../public/data/seoul.json)와 웹판의 Course·운행계획을 읽어 양방향 선형을 4m 간격으로 표본화합니다. 구배·캔트·궤도 간격·터널·제한속도와 역 위치를 실행 파일에 포함합니다. 웹판의 노치 규칙도 이때 변환합니다. 주행 물리에는 [공유 Rust 모듈](../core)을 씁니다.
- 실행 중 `public/data/`의 `seoul-buildings.bin`, `seoul-cover.bin`, `seoul-dem.bin`, `seoul-hills.bin`, `seoul-han-water.bin`, `seoul-infill.bin`, `seoul-streets.bin`, `seoul-yards.bin`을 읽습니다. `SEOUL_DATA`를 설정하면 해당 폴더를 먼저 사용합니다. 앱 번들은 `Contents/Resources/data/`를 사용합니다. 글꼴은 macOS 시스템 한글 글꼴을 읽습니다. [자료 출처와 라이선스](../../public/licenses/seoul.md)를 참조하세요.
- 주행 위치 주변 최대 약 2.2km의 지형과 구조물을 구성하고 이동하면서 백그라운드에서 갱신합니다. 원경 지형은 128m 격자로 주변 약 12km까지 이어집니다. 수목은 웹판의 투명 이미지 4종을 사용합니다. 근거리 햇빛 그림자, 4배 멀티샘플링, 절차적 하늘과 수면, 전조등과 안개등을 사용합니다. 드론은 열차를 따라갑니다. 정지하거나 운행 선택을 열면 입력·화면 변경이 있을 때만 다시 그립니다. FPS 표시와 프레임 검사는 연속 렌더링합니다.
- 차량과 선로 주변은 계통별 데이터를 적용한 공용 형상과 일부 개별 구조물을 사용합니다. 건물 입면과 교각·가선·신호의 위치에는 추정이 포함됩니다. 역이나 터널 입구에서 지형과 구조물이 겹치거나 외부 카메라가 구조물을 통과할 수 있습니다.
- 네이티브판의 운전 범위는 한 편성의 직접 운전과 한 정차역 ATO입니다. 웹판의 시각표 기반 주변 열차와 신호 연동, 승객·객실, 차량 선택, 기상 변화는 포함하지 않습니다. 신호와 기기 표시는 게임용 모사입니다. DLSS나 하드웨어 레이 트레이싱은 사용하지 않습니다.
