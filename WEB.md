# 서울 지하철 시뮬레이터

[**브라우저에서 바로 운전하기**](https://2p31-1.github.io/seoul-subway-simulator/) · [노선과 차량](#재현-범위) · [조작법](#운전과-시점) · [배포 상태](https://github.com/2p31-1/seoul-subway-simulator/actions/workflows/pages.yml)

서울 1~9호선과 수도권 전철 38개 운행 계통을 운전하거나 승객으로 탑승하는 3D 시뮬레이터입니다. 처음이라면 [용산역](https://2p31-1.github.io/seoul-subway-simulator/?route=K1&station=용산)에서 인천 방면을 선택하고 한강철교를 건너 보세요.

이 프로젝트는 게임에 등장하는 철도·버스 운영사, 자동차 제조사 및 편의점 등 각 브랜드의 소유 기업과 무관한 비공식 프로젝트입니다.

![한강철교를 건너는 1호선 전동차 운전실](docs/images/seoul/hangang.jpg)

## 1호선 지상 구간

| [방학 → 도봉](https://2p31-1.github.io/seoul-subway-simulator/?route=K1&station=방학&dir=-1) | [소사 → 역곡](https://2p31-1.github.io/seoul-subway-simulator/?route=K1&station=소사&dir=-1) |
| --- | --- |
| ![창이 있는 양측 방음벽](docs/images/seoul/banghak.jpg) | ![경인선 방음벽과 복복선](docs/images/seoul/sosa.jpg) |
| [연천 → 전곡](https://2p31-1.github.io/seoul-subway-simulator/?route=K1&station=연천) | [용산 → 노량진](https://2p31-1.github.io/seoul-subway-simulator/?route=K1&station=용산) |
| ![경원선 전철주와 수목](docs/images/seoul/yeoncheon.jpg) | ![노량진 선상역사](docs/images/seoul/noryangjin.jpg) |
| ![도봉 접근 운전실](docs/images/seoul/dobong-cab.jpg) | ![야간 한강철교 북단](docs/images/seoul/night-han.jpg) |

Chrome에서 위치를 고정해 촬영했습니다. 노량진역은 선상역사를 용산 쪽에 두고 완행과 경인 급행 승강장을 구분했습니다.

웹과 Metal은 같은 방음벽 구간표를 사용합니다. [2호선 동부](docs/noise-walls/k2-east.md)에서는 건대입구에서 구의 쪽으로 가며 가로 골판 위의 채광창을, [서남부·성수지선](docs/noise-walls/k2-west.md)에서는 낮은 측벽과 철망을 볼 수 있습니다. 당산철교 중앙은 양쪽이 열립니다. [경춘선](docs/noise-walls/kf-urban.md) 신내에서 춘천 방향으로 출발하면 오른쪽 녹색 하부판 위로 여러 단의 투명창이 보이고 터널을 지나면 연두색 불투명판으로 바뀝니다. 1호선·경의중앙선·공항철도 등도 일부 구간만 반영했습니다. 영상과 지도에서 좌우를 구분했으며 시종점·높이·색은 추정입니다.

### 노량진역에서 보는 선로

위 사진은 용산 정차점에서 인천 방면으로 2,440m 주행한 **선두 전방**입니다. 선상역사를 지나면 오른쪽으로 운동장 담장과 노량진수산시장이 보입니다.

| 용산 출발 2,414m 지점의 보수 자재와 가선 | 2,440m 지점의 야간 전방 |
| --- | --- |
| ![복선별 전차선주와 예비 레일](docs/images/seoul/noryangjin-yard.jpg) | ![노량진역 진입 야간](docs/images/seoul/noryangjin-night.jpg) |
| **구 일반열차용 6·7번 저상홈** | **[노량진 출발](https://2p31-1.github.io/seoul-subway-simulator/?route=K1&station=노량진) 35m 지점에서 오른쪽을 본 모습** |
| ![지붕과 스크린도어가 없는 저상홈](docs/images/seoul/noryangjin-low.jpg) | [![수산시장 동측 간판과 담](docs/images/seoul/noryangjin-market.jpg)](docs/images/seoul/noryangjin-market-night.jpg) |

경인·경부 완행과 청량리 방면을 오가는 경부 급행은 한강철교 D선을 지나 노량진 4·5번 승강장을 사용합니다. 경인 급행과 용산~구로 급행선 열차는 B·A선과 1·2번 승강장을 사용합니다. 지상 서울역을 오가는 **초록급행**은 C선으로 용산·노량진을 통과합니다. [선로별 참고 자료](public/licenses/seoul.md#노량진역과-한강철교)에서 방향별 경로를 확인할 수 있습니다.

### 용산 북단에서 인천까지

| 용산역 남쪽에서 본 아이파크몰 옥상 | 자유 시점으로 내려다본 남측 선로 |
| --- | --- |
| ![드론으로 본 두 층의 풋살장](docs/images/seoul/yongsan-drone.jpg) | ![아이파크몰 주차층과 그 아래를 지나는 선로](docs/images/seoul/yongsan-south.jpg) |

[용산역에서 출발](https://2p31-1.github.io/seoul-subway-simulator/?route=K1&station=용산)한 직후 **8**을 누르면 남쪽에서 아이파크몰 옥상을 볼 수 있습니다. **9**를 누르고 **R**로 위치를 초기화하면 건물 아래로 들어가는 선로가 보입니다. 건물 외곽은 지도와 영상을 참고했고 각 층 높이와 기둥 간격은 추정했습니다.

| 용산 북쪽의 경의중앙선·고속열차 연결선 | 영등포 5번 승강장에서 본 전철선과 일반열차선 |
| --- | --- |
| ![남영에서 용산으로 진입하는 1호선 위의 고가](docs/images/seoul/yongsan-north.jpg) | ![영등포역 광명셔틀 양쪽의 지상 승강장](docs/images/seoul/yeongdeungpo.jpg) |
| **구일역 4번 상층에서 본 안양천과 하층 선로** | **인천역 1번 도착선의 차막이** |
| ![구일역 상층 인천 방면](docs/images/seoul/guil-upper.jpg) | ![인천역 1호선 지상 종점](docs/images/seoul/incheon-terminal.jpg) |

구로역은 남쪽 선상역사와 신도림 쪽 환승육교를 분리했습니다. 구로 착발 일반열차는 구일역 하층을 이용하고 개봉과 오류동 사이에서 바깥 선로로 합류합니다. 개봉부터 동인천까지 18개 역에 섬식 승강장을 두 개씩 배치했습니다. 오류동 화물 유치선은 경관용입니다. 경인선 3등식 신호기의 진행등 색은 영상에서 추정했으며, 중간 정차역에 접근한다는 이유만으로 주의 신호가 켜지지 않습니다. [배선과 지형 자료](public/licenses/seoul.md#구로-분기와-경인선)에서 기준을 확인할 수 있습니다.

## 지하 구간

| 9호선 여의도 부근 직사각형 터널 | 9호선 샛강 부근 복선 아치형 터널 |
| --- | --- |
| ![여의도 부근 장방형 중간 기둥](docs/images/seoul/yeouido-box.jpg) | ![샛강 부근 중앙 기둥 없는 아치 단면](docs/images/seoul/saetgang-arch.jpg) |
| **9호선 공항시장~신방화** | **9호선 샛강~노량진** |
| ![중앙 격벽으로 나뉜 복선 아치](docs/images/seoul/gonghang-divider.jpg) | ![두 아치 사이의 환기구와 반대편 열차](docs/images/seoul/saetgang-vent.jpg) |
| **9호선 석촌 부근 원형 실드터널** | **신분당선 판교 부근 R-Bar 강체 전차선** |
| ![석촌 부근 원형 터널의 이음부](docs/images/seoul/seokchon-shield.jpg) | ![판교 부근 강체 전차선과 지지물](docs/images/seoul/pangyo-rbar.jpg) |

9호선 일반과 급행은 같은 역 사이에서 같은 단면을 사용합니다. 공항시장~신방화는 아치 중앙에 격벽을 설치했고, 당산~국회의사당~여의도에서는 원형 터널과 직사각형 터널을 오갑니다. 샛강에서 노량진으로 가면 두 복선 아치 사이에 약 31m 길이의 직사각형 환기구 구간이 나옵니다. [서울시 공사 자료와 주행 영상](public/licenses/seoul.md#지하-터널과-강체-전차선)에서 확인한 단면을 역 사이 구간에 적용했습니다. 터널 단면이 바뀌는 위치와 지지물 간격은 추정값입니다.

### 9호선의 일반·급행 승강장

| [가양역 일반](https://2p31-1.github.io/seoul-subway-simulator/?route=K9&station=가양) | [가양역 급행](https://2p31-1.github.io/seoul-subway-simulator/?route=K9X&station=가양) |
| --- | --- |
| ![가양역 일반 승강장에서 바라본 급행 안내](docs/images/seoul/gayang-local.jpg) | ![가양역 급행 승강장과 계단](docs/images/seoul/gayang-express.jpg) |
| **샛강역 1단계 승강장** | **석촌역 3단계 승강장** |
| ![샛강역의 타일 벽면과 점자블록](docs/images/seoul/saetgang.jpg) | ![석촌역의 기둥과 발광 역명판](docs/images/seoul/seokchon.jpg) |

가양에서는 시각표에 따라 옆 선로에 급행이 정차하면 해당 승강장 안전문도 열립니다. 김포공항은 중앙보훈병원·서울역 방면이 지하 3층, 개화·인천공항 방면이 지하 4층입니다. [설계도와 사진](public/licenses/seoul.md#9호선-지하-승강장)을 바탕으로 가양과 김포공항의 구조를 따로 만들고 다른 지하역에는 건설 단계별 공통 모델을 적용했습니다.

## 로컬 실행과 배포

Node.js 26과 Chrome에서 확인했습니다. 저장소 루트에서 다음 명령을 실행합니다.

```sh
npm ci
npm run dev
```

[로컬 수도권 노선도](http://127.0.0.1:5287/)에서 운행 계통과 출발역을 고릅니다. 제작한 데이터와 3D 모델은 로컬에 포함되어 있어 Python, Blender, 외부 API 키가 필요 없습니다. 배포용 빌드는 `npm run build` 후 `npm start`로 확인합니다.

`main`에 변경을 올리면 [GitHub Actions](.github/workflows/pages.yml)가 테스트와 빌드를 실행하고 성공한 정적 파일만 GitHub Pages에 배포합니다. 프로젝트 경로에 맞춘 빌드는 `BASE_PATH=/seoul-subway-simulator/ npm run build`로 재현할 수 있습니다. 서버 API가 필요한 [기존 도쿄 모드](README.tokyo.md)는 [로컬 서버](http://127.0.0.1:5287/tokyo.html)에서 실행합니다.

### Rust와 macOS

웹은 주행할 때 [Rust 주행 모듈](native/core/src/lib.rs)을 WebAssembly로 불러옵니다. 가속도·구배 저항·속도와 이동 거리를 계산하며, WebAssembly를 사용할 수 없으면 같은 계산을 JavaScript로 처리합니다. 시각표와 운전 규칙은 TypeScript, 화면은 Three.js와 WebGL 2를 사용합니다. 일반 웹 실행에는 저장소에 포함된 WASM 파일을 사용하며 Pages 배포 시 Rust 코드에서 다시 빌드합니다.

macOS에서 다음 두 버전을 실행할 수 있습니다. 먼저 저장소 루트에서 `npm ci`로 의존성을 설치하세요. 로컬 앱 빌드에는 Rust와 Xcode 명령행 도구가 필요합니다.

| 버전 | 실행 방법과 범위 |
| --- | --- |
| [네이티브 Metal 앱](native/metal/README.md) | 브라우저 없이 Rust와 wgpu로 그립니다. 웹판과 선형·주행 계산을 공유하며 한 편성을 직접 운전하거나 지원 계통에서 다음 정차역까지 자동운전합니다. |
| [WebKit 앱](native/desktop/README.md) | Rust로 앱에 동봉한 게임 파일을 제공하고 시스템 WebKit에서 웹 버전 전체를 표시합니다. 별도 개발 서버가 필요 없습니다. |

```sh
# Metal 앱을 빌드하고 별도 복사본을 검사한 뒤 한양대역에서 시작
native/package-metal.sh --smoke-test
open native/metal/target/release/SeoulMetal.app --args --route K2 --station 한양대 --direction -1 --time 08:07

# 웹 버전의 모든 기능이 필요할 때는 WebKit 앱을 사용
npm run build
native/desktop/build-app.sh dist/client
open native/desktop/build/release/SeoulSubway.app
```

창이나 소리 없이 Metal 화면만 저장하려면 위 빌드 후 저장소 루트에서 `open` 대신 실행 파일을 직접 호출하세요. `--headless`에는 `--capture` 또는 `--frames`가 필요합니다.

```sh
native/metal/target/release/seoul-metal --headless --route K3 --station 옥수 --capture oksu.png
native/metal/target/release/seoul-metal --headless --view flight --frames 60 --capture final.png
```

두 앱은 로컬 실행용으로 임시 서명하며 Apple 공증은 포함하지 않습니다. Metal 앱은 Apple GPU에서 wgpu의 Metal 백엔드를 사용합니다. 브라우저와 WebKit의 WebGL 2 가속 방식은 기기와 브라우저가 결정합니다. [MetalFX](https://developer.apple.com/documentation/metalfx), [DLSS](https://developer.nvidia.com/rtx/dlss), 레이 트레이싱은 현재 사용하지 않습니다.

#### Metal에서 운전하기

인수 없이 열면 **운행 선택**이 먼저 나옵니다. **← →**로 계통, **V**로 방향, **↑ ↓**로 출발역을 고른 뒤 **Enter**를 누르거나 **운전 시작**을 클릭하세요. 운전 중에는 **Tab**으로 다시 선택할 수 있습니다. Retina 화면에서는 메뉴와 운전 안내를 창의 실제 픽셀 해상도로 그립니다.

출발 부저가 끝나면 **W**로 가속하고 **N**으로 중립, **S**로 제동합니다. 운전대 계기는 저속에서 회생제동이 줄고 공기제동이 늘어나는 과정을 보여 줍니다. 왼쪽 위에 **정위치**가 뜨고 완전히 멈추면 **Space**로 문을 여세요. **초과**가 뜨면 [후진해서 다시 정차](native/metal/README.md#정차와-제동)하세요.

**G**로 [노선도](native/metal/README.md#노선도)를 열면 운행 중인 열차의 위치를 확인하거나 역을 골라 새 운행을 시작할 수 있습니다. 기존 운전을 이어가려면 **Enter** 대신 **Esc**로 지도를 닫으세요.

**F**는 한 정차역 자동운전, **6**은 승강장, **7**은 객실, **F1**은 [조작 도움말](native/metal/README.md#조작)입니다.

운전 중 **Esc**를 누르면 열차와 시계가 멈추고 [일시정지 메뉴](native/metal/README.md#일시정지와-자유비행)가 열립니다. 메뉴에서 **Esc**나 **P**를 누르면 운행을 재개합니다. **멈춘 채 둘러보기**나 시점을 선택하면 운행은 멈춘 채 메뉴만 닫힙니다. **2**로 운전실에 돌아온 뒤 **P**로 재개하세요.

**9**(자유)는 수평으로, **0**(비행)은 시선을 따라 전후진합니다. 운전 중 바로 누르면 운행은 멈추지 않습니다. 두 시점 모두 마우스로 방향을 돌리고 **W/S**로 전후, **A/D**로 좌우, **Space 또는 E**로 상승, **Shift 또는 Q**로 하강합니다. 휠이나 `=` / `-`로 이동 속도를 바꾸고 **R**로 열차 근처에 돌아옵니다. 이때 이동 키는 가속·제동이나 문 조작에 쓰이지 않습니다.

선로에서 멀어지면 카메라 주변의 지형과 도로, 건물을 불러옵니다. 지하역에서 비행 시점으로 지상에 올라가면 터널 밖의 밝기로 바뀝니다. [자유비행 검사 방법](native/metal/README.md#주행과-장면-검사)

**T**로 [구동음 샘플](native/metal/README.md#음향과-안내)을 켜거나 끕니다(`--sampled-traction on|off`, 기본 `on`). 4호선은 `SEOUL_METAL_K4_WAV`, 5호선은 `SEOUL_METAL_K5_WAV` 환경 변수에 직접 준비한 WAV 파일 경로를 지정할 수 있습니다. 해당 계통에 사용할 샘플이 없으면 합성음만 납니다.

| 3호선 옥수 → 압구정 | 1호선 용산 → 노량진 |
| --- | --- |
| ![동호대교의 운전실과 주행 계기](docs/images/seoul/metal/oksu.png) | ![한강철교를 지나는 1호선의 드론 시점](docs/images/seoul/metal/hangang.png) |
| 경의중앙선 덕소역 부근 | 2호선 객실 |
| ![원통형 시멘트 화차를 끄는 전기기관차](docs/images/seoul/metal/freight.jpg) | ![2호선 첫 번째 차량의 착석 승객과 손잡이](docs/images/seoul/metal/K2-saloon.jpg) |

Metal에서 **7**을 누르면 첫 칸의 긴 좌석에 앉은 승객을 볼 수 있습니다. **6**으로 [건대입구역 승강장](docs/images/seoul/metal/konkuk.jpg)을 보면 철골 지붕 아래 반높이 안전문과 벽 쪽 벤치가 보입니다. 비행 시점에서는 [역 주변 인도를 걷는 사람](docs/images/seoul/metal/konkuk-sidewalk.jpg)도 볼 수 있습니다.

**Metal 출입문**은 정위치(±1.25m)에 완전히 정차한 뒤 운전실에서 **Space**로 여닫습니다. 공통형 승강장 안전문(PSD)과 2호선 한양대역의 안전문은 정차한 열차의 승하차 쪽 차량문과 함께 약 0.8초에 걸쳐 열리거나 닫힙니다. 문이 움직일 때 **Esc → 멈춘 채 둘러보기**를 선택하면 비행 중에도 두 문이 멈춘 상태를 볼 수 있습니다. **P**로 그 위치부터 개폐를 재개합니다. 승객이 문을 통과하는 승하차는 지원하지 않습니다.

2호선 건대입구의 반높이 안전문과 인천1호선 계양·공항철도 일반열차 인천공항1터미널·GTX-A 수서의 전용 안전문도 차량문과 연동합니다. 반대쪽 문은 닫혀 있고, 직접 운전에서는 정차 오차만큼 두 문 위치가 어긋날 수 있습니다.

**한양대역**은 [도로 쪽](docs/images/seoul/metal/hanyang-inner.jpg)과 [교정 쪽](docs/images/seoul/metal/hanyang-outer.jpg) 두 승강장 각각 210m 전 구간에 바닥·벽·천장과 안전문 40쌍을 배치했습니다. 외부에서는 옹벽과 지붕, 왕십리 쪽 터널 입구와 뚝섬 쪽 고가 연결부, 양쪽 계단과 출입구를 볼 수 있습니다. 계단 치수와 외부 계단참 위치는 추정치이며, 역사 전체의 실측 모형이나 보행 경로는 아닙니다.

7호선 청담대교 하부와 2호선 당산철교 점검 통로, 노량진수산시장과 옛 시장 터 운동장을 모델링했습니다. 뚝섬·이촌 주차장의 차량은 움직이지 않습니다. 선로 주변 도로에는 폭과 여유 공간에 따라 가로수·가로등·전주·보행자 난간을 배치합니다. 가까이에서는 아스팔트의 바퀴 자국과 보수 흔적, 경계석과 배수구, 보도블록 줄눈을 볼 수 있습니다.

[한강철교](docs/images/seoul/metal/hangang.png)와 [야간 청담대교](docs/images/seoul/metal/cheongdam-night.png)에서는 강변 건물과 교각이 물결을 따라 일렁입니다. 열차와 보행자처럼 움직이는 물체는 수면에 비치지 않습니다.

[성수역 서쪽](docs/images/seoul/metal/seongsu-west-1.jpg)에서는 아차산로 차선과 횡단보도, 차도를 피해 세운 고가 교각과 선로 옆 작업장의 파란 박공지붕을 볼 수 있습니다. 이 구역 밖의 가까운 일부 건물에는 상가 자료의 상호를 표시합니다. [웹·Metal 화면과 사진 비교 스크립트](native/metal/scripts/check-photo-web-metal.py)

Metal에서는 선로 가까이에서 아파트의 발코니 난간과 사무실의 유리창, 평지붕의 계단실과 실외기를 구분할 수 있습니다. [한강 너머 고층 건물](docs/images/seoul/metal/hangang.png)은 거리가 멀어질수록 여러 층의 창을 한 줄로 묶고, 더 먼 곳에는 윤곽만 남깁니다. 건물별 창 배치와 옥상 설비는 추정입니다.

[38개 계통의 양방향 검토 기록](docs/seoul-station-audit.md)은 실제 사진이 아닌 시뮬레이터 화면 2,088장을 기준으로 합니다. 한양대역과 기존 13개 역에 이어 2차로 **5~8호선 승강장 17곳**의 기둥·천장·안전문 등을 역별로 구분하고 의정부경전철 범골역 서쪽 운동장을 추가했습니다.

3차로 **1~3호선 승강장 14곳**에 사진을 참고해 동대문의 벽돌 벽, 건대입구의 철골 지붕, 충무로의 아치형 천장 등을 반영했습니다. 환승역의 다른 노선 승강장에는 적용하지 않았습니다. 나머지 역은 주로 공용 형상을 씁니다. [성수역 입체교차와 건넘선](docs/seongsu-track-layout.md) · [역·구간별 구현 범위](native/metal/README.md#역과-선로-주변) · [화면 재현과 검사](native/metal/README.md#명령줄과-검사)

4차로 **18곳**의 승강장을 손보고 동작대교의 아치와 양수철교의 신·구교, 자갈 선로의 침목과 잠실·뚝섬 일부 호안을 구분했습니다. [역별 실사 대조표](docs/photo-audit/index.md)의 노선·역번호 807건 모두에 사진 출처가 있습니다. 외관이나 표지만 보이는 사진도 포함하므로 모든 승강장을 검증했다는 뜻은 아닙니다.

| 수인분당선 고잔 | 경의중앙선 운길산 → 양수 |
| --- | --- |
| ![고잔역의 녹색 곡면 지붕](docs/images/seoul/metal/gojan.jpg) | ![철도 복선과 갈색 구교](docs/images/seoul/metal/yangsu.jpg) |

7호선 [자양역](docs/images/seoul/metal/jayang.jpg)에서는 곡면 지붕을 받치는 격자 보와 승강장 끝 유리벽을, 6호선 [신내역](docs/images/seoul/metal/sinnae.jpg)에서는 안전문 위로 길게 이어지는 조명과 노출 덕트를 볼 수 있습니다.

1호선 [신도림](docs/images/seoul/metal/sindorim.jpg)과 [구로](docs/images/seoul/metal/guro.jpg)에서는 계통과 진행 방향에 따라 열차가 서는 승강장 면이 달라집니다. 3호선 [원당](docs/images/seoul/metal/wondang.jpg)은 두 선로 위로 박공지붕이 이어집니다. 2호선 신정지선은 [도림천](docs/images/seoul/metal/dorimcheon.jpg)의 가로 방향 천장등과 [신정네거리](docs/images/seoul/metal/sinjeongnegeori.jpg)의 긴 두 줄 조명을 구분했습니다.

| 인천공항 자기부상철도 인천공항1터미널 | 경춘선 가평 → 굴봉산 |
| --- | --- |
| ![자기부상철도 승강장의 높은 천장과 흰색 보](docs/images/seoul/metal/maglev-t1.jpg) | ![북한강을 건너는 경춘선의 청록색 아치](docs/images/seoul/metal/gapyeong.jpg) |

맞은편 화물열차는 배경 교통입니다. 시각표에 따른 주변 열차 운행과 승하차는 웹판 또는 WebKit 앱에서 이용하세요.

## 모바일에서 시작하기

첫 방문 때 설치 안내가 열립니다. iPhone은 Safari의 **공유 → 홈 화면에 추가**, Android는 표시되는 **앱 설치** 버튼 또는 Chrome 메뉴를 이용하세요. 안내를 닫은 뒤에는 **환경 설정 → 홈 화면에 추가**에서 다시 열 수 있습니다. 지도를 두 손가락으로 확대하고, 출발역을 선택한 뒤 **직접 운전**을 누르세요.

주행 중에는 화면 대부분을 3D 장면으로 채웁니다. 오른쪽 레버를 위로 밀면 역행, 아래로 당기면 제동이고 손을 떼도 노치는 유지됩니다. 레버 위아래를 짧게 누르면 한 칸씩, 길게 누르면 연속으로 움직이며 N을 누르면 타행합니다. 비상제동은 **비상**을 길게 누르거나 레버를 B8 아래로 끝까지 당깁니다. **시점**, **운전대**, **메뉴**에서 나머지 기능을 열고, 문과 ATO 버튼은 쓸 수 있을 때 나타납니다. 화면을 한 번 누르면 노선과 시각, 버튼 이름이 잠시 보입니다. 왼손으로 조작하려면 **환경 설정 → 왼손 배치**를 켜세요. 설계와 측정값은 [모바일 화면 설계](docs/mobile-immersive-ui.md)에 있습니다.

설치와 오프라인 저장은 HTTPS 또는 로컬호스트에서 배포용 빌드로 동작합니다. 최초 접속 후 홈 화면과 일부 이용한 자료를 저장합니다. 모든 노선의 오프라인 운행을 보장하지 않으므로 처음 운행하는 구간에서는 네트워크 연결을 유지하세요.

## 승객과 거리

신분당선 첫 칸의 긴 좌석 42자리 중 파란색 30자리는 일반석, 주황색 10자리는 노약자석입니다. 양쪽 중앙 줄에서 분홍색 임산부석 한 자리씩은 비워 둡니다. 혼잡도가 높아져도 먼저 앉은 승객은 자리를 옮기지 않습니다.

| 웹 · 강남역 08:00 | Metal · 강남역 08:00 |
| --- | --- |
| ![웹 신분당선 객실](docs/images/seoul/kg-saloon.jpg) | ![Metal 신분당선 객실](docs/images/seoul/metal/Kg-saloon.jpg) |

[한양대역 객실](docs/images/seoul/hanyang-boarding.jpg)과 [Metal 2호선 객실](docs/images/seoul/metal/K2-saloon.jpg)은 같은 열 가지 승객 모델을 씁니다. 얼굴형과 머리 모양, 안경과 마스크, 옷깃과 소매가 다릅니다. 휴대전화를 내려다보거나 가방에 손을 얹은 모습도 볼 수 있습니다.

승객은 일반석 양 끝에 먼저 앉고 이미 앉은 사람과 거리가 먼 자리를 고릅니다. 노약자석에는 게임에서 노년 남녀만 배치합니다. [서울시의 배려석 안내](https://news.seoul.go.kr/traffic/archives/13937)를 참고해 2~8호선은 중앙 좌석 한 줄의 양 끝을 임산부석으로 비워 둡니다. 차량별 색과 설치 면은 일부 추정했습니다.

게임 시각과 역 주변의 도심·환승 특성으로 혼잡도를 추정합니다. 하차객은 승강장에서 가까운 계단이나 출구로 걸어갑니다. 인도에는 보행자, 가로수와 보호틀을 배치하고 대학 안쪽은 지도상의 차로와 보행로를 구분했습니다. 환경 설정의 **승객·보행자**로 인물 표시를 전환합니다.

| 한양대 교내 도로와 보행로 | 회기역 주변 교차로 |
|---|---|
| ![한양대 교정의 도로, 계단과 가로수](docs/images/seoul/hanyang-campus.jpg) | ![회기역 앞 차로와 횡단보도](docs/images/seoul/hoegi-streets.jpg) |
| **왕십리로에서 본 한양대역과 교정** | **왕십리 방면 터널 진입부** |
| ![한양대역과 산자락을 따라 이어지는 왕십리로](docs/images/seoul/hanyang-road.jpg) | ![승강장 끝에서 이어지는 왕십리 방면 터널](docs/images/seoul/hanyang-portal.jpg) |
| **뚝섬 방면 승강장 창가** | **왕십리 방면 승강장 안쪽** |
| ![도로 쪽 창문](docs/images/seoul/hanyang-windows.jpg) | ![교정 아래 타일 벽](docs/images/seoul/hanyang-wall.jpg) |
| **2호선 한양대역 오전 8시 7분** | **5호선 여의도역 오후 10시 비행** |
| ![한양대역 정차 중인 객실](docs/images/seoul/hanyang-boarding.jpg) | ![비행 모드로 본 여의도 야경](docs/images/seoul/yeouido-glide.jpg) |

2호선 한양대역은 [반지상·반지하 구조](public/licenses/seoul.md#2호선-한양대역)입니다. 왕십리 쪽 선로는 교정 아래로 이어지고, 뚝섬 쪽은 고가로 나갑니다. 교내 차도·보행로·야외 계단은 [OpenStreetMap 기여자](https://www.openstreetmap.org/copyright)의 지도에서 추출했습니다. 계단 단수와 가로수 위치, 신호 주기, 보행자 동선은 게임에서 추정합니다. 지하철 선로와 겹치는 곳은 일부 길이 끊길 수 있습니다.

## 운전과 시점

출발역을 고르고 **출발 시각**을 입력하면 매번 그 시각부터 자유 운행을 시작합니다. **고정**을 다시 누르면 현재 시각으로 돌아갑니다. 지정한 시각으로 시간표 검색을 시작할 수도 있습니다. 열차를 선택하면 그 편성의 운행 시각을 따릅니다.

**Y**로 마우스 따라보기를 켜면 화면 중앙에서 커서를 움직여 시선을 돌릴 수 있습니다. 환경 설정에서도 전환할 수 있습니다. 기본 조작은 드래그입니다. **1**은 비상제동이며 **↑ / ↓**는 정차 중 노치 N에서 역전기를 조작합니다.

- [남영 출발](https://2p31-1.github.io/seoul-subway-simulator/?route=K1&station=남영)에서 인천 방면으로 탑승하면 용산역과 한강철교를 차례로 지납니다. 낮 조명에서 **6**을 눌러 전방, **2**로 운전실, **5**로 차량 외부를 봅니다.
- [성수 출발](https://2p31-1.github.io/seoul-subway-simulator/?route=K2&station=성수)에서 **3**으로 객실, **4**로 창가 시점을 확인합니다. [이촌 출발](https://2p31-1.github.io/seoul-subway-simulator/?route=K4&station=이촌)에서는 오이도 방면 동작대교를 건넙니다.
- [가양 출발](https://2p31-1.github.io/seoul-subway-simulator/?route=K9&station=가양)에서 시간표를 열고 평일 07시의 중앙보훈병원행 일반 C9030을 선택하면 대피 안내를 볼 수 있습니다. [용산 출발](https://2p31-1.github.io/seoul-subway-simulator/?route=K1&station=용산)에서는 급행·직통 필터로 동인천행을 찾을 수 있습니다.
- **W / S**는 가속 쪽과 제동 쪽으로 한 칸씩 움직입니다. **A**는 현재 위치에서 중립 쪽으로 한 칸, **N**은 즉시 중립입니다. 길게 누르면 약 0.31초 뒤부터 연속으로 움직이며 **A**는 중립에서 멈춥니다.
- **원핸들**은 **Q / Z**로 제동과 역행 사이를 이동합니다. **투핸들**은 **Q / Z**로 역행만 줄이거나 늘리고, **, / .**로 제동을 풀거나 더합니다. 제동을 넣으면 역행은 해제됩니다. 가속하려면 먼저 완해하세요. **1**, **B** 또는 **/**는 비상제동입니다. 노치 단계는 게임 공통으로 P5와 B8까지입니다.
- **직접 운전**에서는 정차한 위치, 제동 노치와 역전기 선택을 유지합니다. 정차점 앞뒤 1.25m 안에 완전히 멈춰야 출입문을 열 수 있습니다. 지나쳤다면 직접 후진해서 제동하세요.
- **Space**로 출입문을 여닫습니다. **X**로 자동문을 켜면 정차 후 문이 열리고 대기 시간이 지나면 닫힙니다. Space로 먼저 닫을 수 있고 다시 열면 수동으로 바뀝니다. 문이 잠긴 뒤 **0.8초 부저**가 끝나야 출발할 수 있습니다. 부저 중 누른 가속 입력은 예약되지 않습니다.
- **↑ / ↓**는 정차 후 노치가 N일 때 역전기를 한 단계씩 전환합니다. `[` 전진, `\` 중립, `]` 후진을 직접 선택할 수 있습니다. 후진은 현재 구간에서 최고 5km/h로 제한되며 이미 통과한 전원 전환 경계를 거슬러 올라갈 수 없습니다.
- **← / →**로 고개를 돌리고 **Shift + ↑ / ↓**로 위아래를 봅니다. **Page Up / Page Down** 또는 **Shift + 휠**로 운전실 앞뒤를 이동합니다. Mac에서는 **Fn + ↑ / ↓**도 쓸 수 있습니다. 휠·핀치 또는 **− / +**로 화각을 조절합니다. **R**로 시선과 위치를 초기화합니다.
- **U**로 전조등, **O**로 안개등을 켜고 끕니다. 두 조명은 선두 등기구를 공유하며 안개등은 낮고 넓은 범위를 따뜻한 색으로 비춥니다. **F3** 또는 환경 설정에서 초당 렌더링 프레임 수를 표시합니다.
- **F**로 ATO 출발을 지시합니다. 지원 노선에서 직접 운전할 때 **Space**로 문을 닫고 부저가 끝난 뒤 역전기 전진·노치 N에서 누르세요. 지정된 시각표가 있으면 출발 시각에 맞춰 다음 정차역까지 운전합니다. 수동 조작이나 **F**로 해제됩니다. 2호선은 실증 운전을 가정한 선택 기능입니다.
- 직접 운전 중 **J**는 1·4호선 교직 전환, **K**는 금정역의 신호 방식 전환입니다. **I**로 회생제동을 개방하면 공기제동으로 보충하며, 다시 누르면 복귀합니다. [구간과 조작법](docs/seoul-changeover.md)에서 게임용 예고 거리와 절연구간 위치를 확인하세요.
- 차량별 제동통과 주공기통 압력, 회생 상태는 제동력 분담과 공기 소비를 계산해 표시합니다. [차종별 구동음](docs/seoul-audio.md)은 녹음 주파수를 참고해 합성하며 실제 차량의 음색과 압력에는 차이가 있습니다. [편성별 소리와 한계](docs/traction.md)를 참고하세요.
- **7**은 2~8호선 운전실 오른쪽의 열차 위치 화면과 시각표를 확대합니다. **2**로 정면에 복귀합니다. 본인 열차는 시뮬레이션 위치, 주변 열차는 저장된 시각표상의 위치입니다. 자유 운전에서는 시각표 없이 역 순서만 표시합니다.
- **8**은 열차를 따라가는 드론입니다. **W / S**나 휠로 거리를 조절하고 **A / D**로 열차 주위를 돕니다. 터널에서는 열차 앞에서 선두를 바라봅니다.
- **9**는 자유 시점입니다. 드론에서 전환하면 그 자리에 카메라가 남고 열차는 계속 움직입니다. **W / S**로 앞뒤, **A / D**로 좌우로 이동합니다. 드래그로 시선을 돌리고 휠로 화각을 조절합니다.
- 두 시점에서 **E / Q**로 상승·하강하고 **Shift**로 빠르게 움직입니다. **R**은 현재 열차 근처로 복귀, **V**는 시점 순환입니다. 모바일은 화면의 이동 버튼과 드래그, 두 손가락 확대를 사용하세요. **Q**와 **A**는 이때 카메라에 쓰이므로 열차 운전에는 **Z / N / 마침표**와 **쉼표**를 사용하세요.
- **0**은 서울 상공을 활공하는 비행 모드입니다. **W / S**로 가속·감속, **A / D**로 선회, **E / Q**로 상승·강하합니다. **Shift**는 충전식 추진입니다. **R**을 누르면 열차 위에서 다시 출발합니다. 열차 운행은 계속됩니다. 지표와 일반 건물의 지붕을 표본으로 회피하며 특수 구조물이나 좁은 장애물을 통과할 수 있습니다.
- **환경 설정**에서 날씨와 시각을 바꾸고 지형, 도로, 자동차·버스, 승객·거리 보행자를 각각 표시하거나 숨깁니다. 시간표 운전 중 시각을 바꿔도 운행 시계는 유지됩니다. 도로를 숨기고 차량만 보일 때는 차도 바닥이 남습니다.
- **C**로 자동 운행과 직접 운전을 전환합니다. **Space**는 출입문, **W**는 가속, **N**은 타행, **S**는 제동, **1** 또는 **B**는 비상제동입니다. **L**로 정차역과 종단면, **G**로 지도, **T**로 배속, **H**로 화면 표시를 조작합니다.

| 용산역 승강장 | 1호선 311047 |
| --- | --- |
| ![용산역과 전차선](docs/images/seoul/yongsan.jpg) | ![한강철교 위 1호선](docs/images/seoul/311000.jpg) |
| **운전실** | **성수역의 2호선 객실** |
| ![1호선 운전실](docs/images/seoul/cab.jpg) | ![2호선 객실](docs/images/seoul/seongsu.jpg) |
| **수도권 노선도** | **가양역 열차 운행도** |
| ![노선도](docs/images/seoul/map.jpg) | ![운행도](docs/images/seoul/diagram.jpg) |

위 이미지는 브라우저에서 캡처했습니다. 일부는 위치와 시점을 고정해 촬영했습니다.

| 312025 전두부 | 1호선 객실 |
| --- | --- |
| ![1호선 312025](docs/images/seoul/312025.jpg) | ![객실과 실시간 안내 표시](docs/images/seoul/saloon.jpg) |
| **한강철교 북단 진입** | **야간 한강철교** |
| ![야간 용산 출발](docs/images/seoul/approach.jpg) | ![야간 노량진 방면](docs/images/seoul/night.jpg) |
| **4호선 동작대교** | **7호선 청담대교** |
| ![동작대교](docs/images/seoul/dongjak.jpg) | ![청담대교](docs/images/seoul/cheongdam.jpg) |

### 정차 위치와 야간 조명

| [자양역](https://2p31-1.github.io/seoul-subway-simulator/?route=K7&station=자양)의 8량 정차표 | [용산역](https://2p31-1.github.io/seoul-subway-simulator/?route=K1&station=용산&dir=-1)의 정위치 안내기 |
| --- | --- |
| ![운전실 오른쪽 측창에서 본 8량 표지](docs/images/seoul/jayang-stop.jpg) | ![200mm 덜 간 위치에서 보이는 안내 화면](docs/images/seoul/yongsan-stop.jpg) |
| 7호선 청담대교 하부 전차선과 지지대 | 312025 소등 · 전조등 · 안개등 · 동시 점등 |
| ![청담대교 하부의 전차선](docs/images/seoul/cheongdam-wire.jpg) | ![같은 위치에서 비교한 네 가지 조명](docs/images/seoul/312025-lights.jpg) |

## 주행 안내와 종점 정지

![9호선 급행 운전실에서 다음 정차역과 공항시장 통과 시각 확인](docs/images/seoul/drive-guide.jpg)

직접 운전하면 왼쪽 위에 정차 목표와 남은 거리, 다음 제한속도와 변경 지점이 표시됩니다. 왼쪽 아래 속도계에서 현재 제한을 확인하세요. 곡선이나 제한속도 변경점에 가까워지면 감속 예고가 켜집니다.

- **급행**은 다음 통과역까지의 거리도 보여줍니다. ‘목표’는 시간표에 기록된 통과 시각이고 ‘추정 목표’는 앞뒤 정차역의 시각과 거리로 보간한 값입니다. 자유 운전 중 ‘도달 예상’은 현재 속도에서 가속해 주행하는 경우의 예상 시각입니다.
- **종점 방호**는 7호선 장암행에 ATC, 1호선과 수인분당선 인천행에 ATS로 표시됩니다. 해당 종점 진입 시 0 km/h 정지 목표와 허용속도를 표시하고, 제동 보조를 꺼도 과속하면 자동으로 제동합니다. 제동 곡선과 지상 설비 위치는 게임용 추정입니다.
- **탈선**은 서울 직접 운전에서 선로나 곡선의 제한속도를 크게 넘긴 채 계속 달리거나 다른 열차의 차체 또는 차막이와 충돌하면 발생합니다. 과속 경고 때 실제로 감속하면 위험이 줄어듭니다. 충격 후 3.6초 동안 차량 움직임을 보여 주고 사고 원인과 속도를 기록합니다. 다시 운전하거나 노선도로 돌아갈 수 있습니다.
- 차막이 충돌은 1호선 인천, 개화, 수인분당선 인천, 에버라인 기흥, 의정부경전철 차량기지임시승강장의 종착 선로에 적용했습니다. 승객 모드와 ATO 운행에는 탈선을 적용하지 않습니다. 충돌과 탈선은 플레이를 위한 단순화된 모형입니다.

## 노선별 운행 화면

왼쪽은 낮, 오른쪽은 밤에 게임에서 촬영했습니다. 역 이름을 누르면 해당 노선과 출발 방향이 선택됩니다. 거리는 출발역 정차점 기준입니다.

| [8호선 남위례](https://2p31-1.github.io/seoul-subway-simulator/?route=K8&station=남위례&dir=-1) | [7호선 장암 · 눈](https://2p31-1.github.io/seoul-subway-simulator/?route=K7&station=장암&dir=1) |
| --- | --- |
| ![8호선 남위례 주간](docs/images/seoul/namwirye.jpg) | ![7호선 장암 · 눈 야간](docs/images/seoul/jangam.jpg) |
| [공항철도 인천공항1터미널](https://2p31-1.github.io/seoul-subway-simulator/?route=Ke&station=인천공항1터미널&dir=1) | [광명셔틀 광명](https://2p31-1.github.io/seoul-subway-simulator/?route=K1G&station=광명&dir=-1) |
| ![공항철도 인천공항1터미널 주간](docs/images/seoul/airport-t1.jpg) | ![광명셔틀 광명 야간](docs/images/seoul/gwangmyeong.jpg) |
| [2호선 당산 +625m](https://2p31-1.github.io/seoul-subway-simulator/?route=K2&station=당산&dir=1) | [4호선 동작 +848m](https://2p31-1.github.io/seoul-subway-simulator/?route=K4&station=동작&dir=-1) |
| ![2호선 당산 +625m 주간](docs/images/seoul/dangsan.jpg) | ![4호선 동작 +848m 야간](docs/images/seoul/dongjak-night.jpg) |
| [수인분당선 소래포구 +690m · 흐림](https://2p31-1.github.io/seoul-subway-simulator/?route=Kd&station=소래포구&dir=-1) | [6호선 신내 · 비](https://2p31-1.github.io/seoul-subway-simulator/?route=K6&station=신내&dir=-1) |
| ![수인분당선 소래포구 +690m · 흐림 주간](docs/images/seoul/soraepogu.jpg) | ![6호선 신내 · 비 야간](docs/images/seoul/sinnae.jpg) |

<details>
<summary>경의중앙선·공항철도·광화문·가양·가평·의정부시청·기흥·옥수 보기</summary>

| [경의중앙선 운길산 +576m](https://2p31-1.github.io/seoul-subway-simulator/?route=Kc&station=운길산&dir=1) | [공항철도 디지털미디어시티 +3,240m](https://2p31-1.github.io/seoul-subway-simulator/?route=Ke&station=디지털미디어시티&dir=1) |
| --- | --- |
| ![경의중앙선 운길산 +576m 주간](docs/images/seoul/ungilsan.jpg) | ![공항철도 디지털미디어시티 +3,240m 야간](docs/images/seoul/dmc.jpg) |
| [5호선 광화문](https://2p31-1.github.io/seoul-subway-simulator/?route=K5&station=광화문&dir=1) | [9호선 가양](https://2p31-1.github.io/seoul-subway-simulator/?route=K9&station=가양&dir=1) |
| ![5호선 광화문 주간](docs/images/seoul/gwanghwamun.jpg) | ![9호선 가양 야간](docs/images/seoul/gayang.jpg) |
| [경춘선 가평 +1,670m](https://2p31-1.github.io/seoul-subway-simulator/?route=Kf&station=가평&dir=1) | [의정부경전철 의정부시청](https://2p31-1.github.io/seoul-subway-simulator/?route=Kj&station=의정부시청&dir=1) |
| ![경춘선 가평 +1,670m 주간](docs/images/seoul/gapyeong.jpg) | ![의정부경전철 의정부시청 야간](docs/images/seoul/uijeongbu.jpg) |
| [에버라인 기흥 +260m](https://2p31-1.github.io/seoul-subway-simulator/?route=Kk&station=기흥&dir=1) | [3호선 옥수 +236m](https://2p31-1.github.io/seoul-subway-simulator/?route=K3&station=옥수&dir=1) |
| ![에버라인 기흥 +260m 주간](docs/images/seoul/giheung.jpg) | ![3호선 옥수 +236m 야간](docs/images/seoul/oksu.jpg) |

</details>

## 한강과 지상 구간

[자양역에서 청담 방면](https://2p31-1.github.io/seoul-subway-simulator/?route=K7&station=자양)으로 출발해 **6**을 누르면 청담대교 철도층에서 한강을 건넙니다. 위 사진은 자양역 정차점에서 440m 이동한 장면입니다. 위성영상과 토지피복을 대조해 교량 아래 수면과 뚝섬한강공원을 구분했습니다.

| [서빙고](https://2p31-1.github.io/seoul-subway-simulator/?route=Kc&station=서빙고&dir=-1) 지상 선로와 도로 고가 | [한남에서 서빙고 방면](https://2p31-1.github.io/seoul-subway-simulator/?route=Kc&station=한남&dir=-1) |
| --- | --- |
| ![서빙고 운동장과 창고 옆 선로](docs/images/seoul/seobinggo-crossing.jpg) | ![강변북로 옆을 달리는 문산행 열차](docs/images/seoul/hannam-train.jpg) |
| **청담대교 아래를 통과하는 한강버스** | **옥수 선착장과 경의중앙선** |
| ![청담대교 철도층과 한강버스](docs/images/seoul/cheongdam-riverbus.jpg) | ![옥수동 아파트와 선착장](docs/images/seoul/oksu-riverbus.jpg) |

[이촌](https://2p31-1.github.io/seoul-subway-simulator/?route=Kc&station=이촌)에서 서빙고와 한남을 거쳐 옥수로 가는 길에는 지상 선로와 둑, 도로를 건너는 짧은 철교가 이어집니다. [창밖 영상과 건널목 자료](public/licenses/seoul.md#경원선과-뚝섬)를 대조해 선로 양쪽 지면과 고가도로의 높이를 조정했습니다. 지형의 높이는 게임용 추정치입니다.

한강버스는 2026년 12월~2027년 2월 [서울시 동절기 시각표](https://scpm.seoul.go.kr/seoul-policy/evt0324)를 고정해 8개 선착장 사이를 하루 양방향 합계 32회 운항합니다. 게임 시간을 낮 12시 20분으로 맞춰 청담대교를 보거나 12시 55분에 옥수 선착장을 살펴보세요. 실제 결항과 항로 변경은 반영하지 않습니다.

| 옥수 상공에서 잠실을 본 낮 풍경 | 같은 위치의 야경 |
| --- | --- |
| ![옥수에서 본 롯데월드타워](docs/images/seoul/oksu-day.jpg) | ![교량 조명과 강변 야경](docs/images/seoul/oksu-night.jpg) |
| **[3호선 옥수역과 경의중앙선](https://2p31-1.github.io/seoul-subway-simulator/?route=K3&station=옥수)** | **[7호선 자양역과 뚝섬한강공원](https://2p31-1.github.io/seoul-subway-simulator/?route=K7&station=자양)** |
| ![옥수역 환승통로와 동호대교](docs/images/seoul/oksu-drone.jpg) | ![자양역에서 바라본 청담대교 진입로와 수영장](docs/images/seoul/jayang-drone.jpg) |
| **뚝섬한강공원 자벌레** | **청담대교 야간 조명과 반영** |
| ![자벌레 입구와 나들목](docs/images/seoul/j-bug.jpg) | ![한강에 비친 청담대교](docs/images/seoul/cheongdam-night.jpg) |

맑은 날에는 저화질에서도 약 12km까지 높고 큰 건물의 외곽을 표시합니다. 비나 안개가 낀 날은 가시거리가 짧아집니다. 수면 반사는 고화질에서 볼 수 있습니다. 뚝섬 수영장은 여름 풍경으로 고정했습니다.

광명역과 인천공항 두 터미널의 승강장, 영종대교 하부와 마곡철교, 수색직결선, 사리역 강체 전차선, 남위례역, 경의선 수색~문산과 중앙선 양수철교 일대에 구간별 구조물을 넣었습니다. 확인한 자료와 추정한 범위는 [촬영 자료](docs/seoul-footage.md)와 [출처 목록](public/licenses/seoul.md)에 정리했습니다.

일부 병행선에는 무궁화호, ITX-새마을, KTX, 산천, 이음, 청룡이 지나갑니다. 승객이 탈 수 없는 배경 열차입니다. 자유 운행은 한국 시각을, 시간표 운행은 평일 월요일과 휴일 일요일을 기준으로 합니다. 공개 시각표를 보간하므로 통과 시각과 차종별 실제 배선에 오차가 있습니다. 별도 선로가 짧은 곳에서는 편성 일부만 보일 수 있습니다.

| 서울 시내버스와 도로 차량 | 야간 버스 전광판 |
| --- | --- |
| ![주간 노량진 일대](docs/images/seoul/road-seoul.jpg) | ![노량진 야간 654번](docs/images/seoul/bus-night.jpg) |

도로 사진은 게임에서 카메라를 도로 높이로 옮겨 촬영했습니다. 서울시 정류장과 노선 자료를 이용해 버스 생성 지점 240m 안의 인접 정류장에 맞춰 번호를 고릅니다. 실제 차량의 GPS 위치나 배차는 반영하지 않습니다. 서울택시, 세단, SUV, 트럭, 승합차와 간선·지선버스가 운행합니다. 편의점은 지도에 점포가 있고 건물과 도로가 맞는 곳에 배치하며, 점포별 외관과 내부는 브랜드별 공용 모델입니다.

| 뚝섬역 주변 카페 | 동인천역 인근 노점 |
| --- | --- |
| ![유리벽 너머 진열대와 야간 조명](docs/images/seoul/ttukseom-cafe.jpg) | ![보도 위 가판과 차양](docs/images/seoul/dongincheon-stalls.jpg) |
| **교차로와 횡단보도** | **과속방지턱** |
| ![교차로 통행과 보행 신호](docs/images/seoul/road-junction.jpg) | ![이면도로 과속방지턱](docs/images/seoul/road-hump.jpg) |

상가 자료의 상호·업종·층을 지도 건물 7,285동에 연결했습니다. 후보 점포 18,961곳 중 도로 방향과 벽면 크기, 선로와의 거리 등에 맞는 곳을 표시합니다. 실제 점포 경계와 출입구 위치, 노점 영업 여부는 달라질 수 있습니다. 교차로와 과속방지턱은 지도 표식을 이용하며 신호 주기는 게임에서 계산합니다.

## 역명판과 차내 안내

| 6호선 연신내의 벽면 색띠 | 수인분당선 수원의 역번호와 이웃역 |
| --- | --- |
| ![연신내역 방향 화살표](docs/images/seoul/station-yeonsinnae.jpg) | ![수원역 벽면 역명판](docs/images/seoul/station-suwon.jpg) |
| **1호선 시청역 전광판** | **2호선 성수역에서 본 객실 노선도** |
| ![시청역 열차 위치와 칸별 혼잡도](docs/images/seoul/board-cityhall.jpg) | ![순환선과 지선을 표시한 노선도](docs/images/seoul/map-seongsu.jpg) |
| **경의중앙선 321017 객실** | **GTX-A 객실** |
| ![파란 좌석과 자주색 손잡이](docs/images/seoul/saloon-kc.jpg) | ![GTX-A의 독립 좌석과 출입문](docs/images/seoul/saloon-gtx.jpg) |

**3**으로 객실에 들어가 문 위 노선도와 안내 화면을 확인할 수 있습니다. 안내 화면은 차량에 따라 LED 문자, 행선·출입문 안내, 환승 정보, 광고 등을 번갈아 보여 줍니다. 방향별로 확인한 [환승 경로 326건](https://data.seoul.go.kr/dataList/OA-22521/F/1/datasetView.do)은 해당 안내 화면에 빠른 환승 위치도 표시합니다. 광고는 게임용으로 제작했고 열차 위치와 혼잡도는 게임 안에서 계산합니다. [현장 사진과 영상](public/licenses/seoul.md#안내-표지와-객실-설비)을 확인한 일부 역과 차량을 제외하면 같은 운영사나 세대의 공용 디자인을 사용합니다.

## 차량별 외형

| 2호선 본선 | 2호선 신정지선 | 3호선 | 4호선 |
| --- | --- | --- | --- |
| ![2017](public/art/seoul/2.webp) | ![2045](public/art/seoul/2D.webp) | ![3016](public/art/seoul/3.webp) | ![4058](public/art/seoul/4.webp) |
| **5호선** | **6호선** | **7호선** | **8호선** |
| ![5101](public/art/seoul/5.webp) | ![6017](public/art/seoul/6.webp) | ![7062](public/art/seoul/7.webp) | ![8017](public/art/seoul/8.webp) |
| **9호선** | **경의중앙선** | **수인분당선** | **경춘선** |
| ![9017](public/art/seoul/9.webp) | ![321017](public/art/seoul/c.webp) | ![351017](public/art/seoul/d.webp) | ![361004](public/art/seoul/f.webp) |

차량 선택 화면도 주행에 쓰는 모델을 촬영했습니다. [차량별 참고 사진과 게임 모델](docs/seoul-fleet.md)에서 양쪽 운전실의 차호와 노선별 외형을 비교할 수 있습니다. 2호선 본선과 성수지선은 같은 세대의 10량·4량, 신정지선은 다른 전면을 가진 6량입니다. 9호선 일반과 급행은 같은 차종에 행선 표시가 다릅니다.

## 공항철도 일반열차 223편성

[영종역에서 출발](https://2p31-1.github.io/seoul-subway-simulator/?route=Ke&station=영종)해 운전대 화면을 확인하거나, [검암역에서 탑승](https://2p31-1.github.io/seoul-subway-simulator/?route=Ke&station=검암)해 객실의 노선도와 출입문 표시등을 볼 수 있습니다. 차량과 운전대는 공항철도 신차 도입 영상을 참고했습니다.

| 전면과 행선 표시기 | 운전대와 차량 상태 |
| --- | --- |
| ![신형 일반열차](docs/images/seoul/arex223.jpg) | ![운전대 화면 3개](docs/images/seoul/arex223-cab.jpg) |
| **객실과 연결통로** | **출입문 개방과 안내 화면** |
| ![공항철도 승객](docs/images/seoul/arex223-saloon.jpg) | ![검암역 정차 중](docs/images/seoul/arex223-door.jpg) |

## 1호선과 분기 운전

용산에서 인천 방면으로 142m 진행한 같은 지점에서 **5번** 외부 시점으로 촬영했습니다. 차호를 누르면 해당 차량이 선택됩니다.

| [5111](https://2p31-1.github.io/seoul-subway-simulator/?route=K1&station=용산&vehicle=5111) | [311047](https://2p31-1.github.io/seoul-subway-simulator/?route=K1&station=용산&vehicle=311047) |
| --- | --- |
| ![5111의 분할 전면창과 사각 등화](docs/images/seoul/korail-5111.jpg) | ![311047의 붉은 곡면과 원형 등화](docs/images/seoul/korail-311047.jpg) |
| **[312014](https://2p31-1.github.io/seoul-subway-simulator/?route=K1&station=용산&vehicle=312014)** | **[312025](https://2p31-1.github.io/seoul-subway-simulator/?route=K1&station=용산&vehicle=312025)** |
| ![312014의 파란 측면 테두리](docs/images/seoul/korail-312014.jpg) | ![312025의 흰 외곽과 중앙 차호](docs/images/seoul/korail-312025.jpg) |

- [용산역에서 312025 운전](https://2p31-1.github.io/seoul-subway-simulator/?route=K1&station=용산&vehicle=312025)을 선택하고 **직접 운전**을 누릅니다. **Space**로 문을 닫고 부저가 끝나면 **Z**로 출발합니다. **Q**와 **Z**는 제동·역행 방향으로 각각 한 단계씩, **A**는 중립 쪽으로 한 단계씩 움직입니다. **쉼표**는 제동 완해, **마침표**는 제동 증가, **/**는 비상제동입니다. 승객 모드에서는 **A**로 왼쪽으로 이동합니다.
- 첫 화면의 차량 목록에서 312025, 311047, 5111, 312014를 선택합니다. 역사적 도색과 현재 운행을 함께 체험할 수 있습니다. 신형 312025와 312014의 오른쪽 화면은 선두 차량 객실을 비춥니다. TGIS는 속도, 제어기, 역명과 출입문 상태를 시뮬레이션에 연결한 재구성 화면입니다.
- 자유 운행 중 문을 연 상태에서 왼쪽 분기 버튼을 누르면 현재 역부터 새 운행 계통을 불러옵니다. 정차 기록과 누적 시간·거리는 유지됩니다. [구로](https://2p31-1.github.io/seoul-subway-simulator/?route=K1&station=구로)에서 인천·신창·서동탄·광명 방면, [강동](https://2p31-1.github.io/seoul-subway-simulator/?route=K5&station=강동)에서 하남검단산·마천 방면을 선택할 수 있습니다. 시간표 운행은 지정된 행선지를 따릅니다.
- 출입문 경고음과 구동음은 합성했습니다. 출발과 역 접근 시 브라우저가 한국어에 이어 영어를 읽습니다. 안내방송을 들으려면 음소거를 풀고 기기에 두 언어의 음성이 설치되어 있는지 확인하세요. 문 닫힘 안내는 한국어로 나옵니다.
- 환승역에 접근하면 음악이 먼저 시작되고 안내가 나올 때 음량이 낮아집니다. [코레일 계열 미리듣기](docs/audio/transfer-korail.mp3)와 [서울교통공사 계열 미리듣기](docs/audio/transfer-metro.mp3)는 직접 작곡·합성한 두 가지 예시입니다. 공식 음원이나 성우 녹음은 포함하지 않았습니다. 운영사별 모든 문구, 병기역명, 안내 특례를 재현하지는 않았습니다. 배속 주행에서는 다음 방송이 앞선 안내를 끊을 수 있습니다.

## 재현 범위

- **38개 운행 계통**에 1호선 경원·경인·경부·장항선과 서동탄·광명 지선, 2호선 순환·성수·신정 지선, 5호선 마천 지선, 6호선 응암 순환, 9호선 급행이 포함됩니다. 인천 1·2호선, 경의중앙, 수인분당, 공항철도, 경춘, 신분당, 경강, 서해, 의정부·용인 경전철, 우이신설, 김포골드, 신림, GTX-A 두 구간과 공항 자기부상 체험도 선택할 수 있습니다. 전체 운행 계통은 게임용으로 구성해 실제 열차의 기종점과 다를 수 있습니다.
- **18개 노선군 시간표**는 서울 1~9호선, 인천 1·2호선, 경의중앙, 수인분당, 공항철도, 경춘, 신분당, 경강, 서해선입니다. 기존 12,780편에 신분당선 599편을 추가했습니다. 신분당선은 역별 출발 분과 정자행 표기를 기준으로 열차번호와 운행 연결, 초 단위 시각과 도착 시각을 추정합니다. 적용일은 2022~2026년으로 서로 다릅니다. 미수록 구간은 자유 운행입니다. 실시간 정보와 실제 연동장치 동작은 제공하지 않습니다. 급행은 경로 자료가 있는 구간에 별도 선로를 적용했습니다. 일부 대피는 시각표를 비교한 추정입니다.
- **선형과 캔트**는 방향별 OSM 선로를 따라 계산했습니다. 양방향 터널 태그를 이용하고 불확실한 구간은 역의 지상·지하 여부에 맞춰 보간했습니다. 차체 기울기는 곡률과 설정 속도를 바탕으로 추정하며 캔트 상한은 게임 내 130 mm입니다. 한강철교에는 일반열차용 복선, 전철 완행용 복선, 급행용 단선 두 개를 구분했습니다. 일부 인접 선로는 경관용입니다.
- **높이와 구배**는 서울교통공사 역사심도정보 277건, 지형 고도와 추정 심도를 사용했습니다. 역 구내는 평탄하게 하고 역 사이를 보간하면서 게임 내 상한을 1·4호선, 경의중앙·수인분당·공항철도·경춘·신분당·경강·서해·GTX-A는 30‰, 나머지는 35‰로 설정했습니다. 측량 종단면을 확보하지 못한 구간에는 오차가 있습니다.
- **차량과 풍경**은 노선별 대표 차량 사양과 공용 부품을 사용합니다. 승강장과 터널은 배선 및 구조별로 조합하며 용산역, 성수역, 한강철교, 동작대교 등은 개별 형상을 추가했습니다. 위성 영상, 지형, OSM 건물·도로·선로를 결합했습니다. 차량 세대, 승강장 번호와 폭, 건물 입면과 높이, 신호 위치, 음향은 근사치입니다. 이촌동 방음벽과 아파트, [새남터 기념성당](docs/images/seoul/saenamteo.jpg)은 거리 사진과 주행 영상을 참고했습니다. 역별 정밀 스캔과 브이월드 원본 모델은 포함하지 않았습니다.

[자료 출처와 이용 조건](public/licenses/seoul.md) · [데이터 다시 만들기와 브라우저 검사](scripts/seoul/README.md)

---

## 재현 범위와 검증

- [구간별 영상과 시점](docs/seoul-footage.md)에서 진행 방향과 해당 지점의 비교 대상을 확인할 수 있습니다. 역과 차종에 따라 공용 모델을 사용합니다.
- [구배 검사](docs/seoul-gradients.md)는 방향별 게임 선형을 검사합니다. [ATO 적용 범위](docs/seoul-ato.md)에는 운전 방식의 가정과 실제로 확인한 내용을 구분했습니다.
- 2~8호선 열차 위치 화면의 선행·후속 열차는 시각표를 바탕으로 계산합니다. 자유 운전에서는 한국 시각 오전 3시를 영업일 경계로 사용하며, 2026·2027년의 지정 공휴일과 주말에는 휴일표를 사용합니다. 나머지 연도에는 주말만 적용합니다.
- 승객 표시를 켜면 정차 중 입석 승객이 열린 문을 통해 내리고 탑니다. 문별 입석 한 자리와 시간대·환승에 따른 대기열을 모사합니다. 좌석은 고정이며 종착역에서는 입석 승객 하차 결과가 바로 표시됩니다.

## 라이선스

코드는 [MIT](LICENSE), 지도·음원 등은 [자산별 이용 조건](ASSETS.md)과 [서울 자료 출처](public/licenses/seoul.md)를 따릅니다.
