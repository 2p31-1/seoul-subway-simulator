# 서울 지하철 시뮬레이터

서울 1~9호선과 수도권 전철을 브라우저에서 운전하거나 승객으로 탑승할 수 있습니다. 기본 화면은 서울이고 기존 도쿄 시뮬레이터는 [도쿄 화면](http://127.0.0.1:5287/tokyo.html)에 있습니다.

이 프로젝트는 게임에 등장하는 철도·버스 운영사, 자동차 제조사 및 편의점 등 각 브랜드의 소유 기업과 무관한 비공식 프로젝트입니다.

![한강철교를 건너는 1호선 전동차 운전실](docs/images/seoul/hangang.jpg)

## 1호선 지상 구간

| [방학 → 도봉](http://127.0.0.1:5287/?route=K1&station=방학&dir=-1) | [소사 → 역곡](http://127.0.0.1:5287/?route=K1&station=소사&dir=-1) |
| --- | --- |
| ![창이 있는 양측 방음벽](docs/images/seoul/banghak.jpg) | ![경인선 방음벽과 복복선](docs/images/seoul/sosa.jpg) |
| [연천 → 전곡](http://127.0.0.1:5287/?route=K1&station=연천) · [변경 전](docs/images/seoul/yeoncheon-before.jpg) | [용산 → 노량진](http://127.0.0.1:5287/?route=K1&station=용산) · [변경 전](docs/images/seoul/noryangjin-before.jpg) |
| ![경원선 전철주와 수목](docs/images/seoul/yeoncheon.jpg) | ![노량진 선상역사](docs/images/seoul/noryangjin.jpg) |
| ![도봉 접근 운전실](docs/images/seoul/dobong-cab.jpg) | ![야간 한강철교 북단](docs/images/seoul/night-han.jpg) |

같은 시점에서 비교할 수 있도록 Chrome에서 위치를 고정해 촬영했습니다. 1호선과 경의중앙선·수인분당선·공항철도 등 52개 역 사이 구간에 방음벽 위치를 지정했습니다. 영상과 지도에서 확인한 진행 방향을 기준으로 양쪽과 한쪽을 구분했으며, 시종점과 높이는 추정치입니다. 노량진역은 선상역사를 용산 쪽에 두고 완행과 경인 급행 승강장을 구분했습니다.

## 실행

Node.js 26과 Chrome에서 확인했습니다. 저장소 루트에서 다음 명령을 실행합니다.

```sh
npm ci
npm run dev
```

[수도권 노선도](http://127.0.0.1:5287/)에서 운행 계통과 출발역을 고릅니다. 제작한 데이터와 3D 모델은 로컬에 포함되어 있어 Python, Blender, 외부 API 키가 필요 없습니다. 배포용 빌드는 `npm run build` 후 `npm start`로 확인합니다.

## 모바일에서 시작하기

첫 방문 때 설치 안내가 열립니다. iPhone은 Safari의 **공유 → 홈 화면에 추가**, Android는 표시되는 **앱 설치** 버튼 또는 Chrome 메뉴를 이용하세요. 안내를 닫은 뒤에는 **환경 설정 → 홈 화면에 추가**에서 다시 열 수 있습니다. 지도를 두 손가락으로 확대하고, 출발역을 선택한 뒤 **직접 운전**을 눌러 터치 운전대를 사용하세요.

설치와 오프라인 저장은 HTTPS 또는 로컬호스트에서 배포용 빌드로 동작합니다. 최초 접속 후 홈 화면과 일부 이용한 자료를 저장합니다. 모든 노선의 오프라인 운행을 보장하지 않으므로 처음 운행하는 구간에서는 네트워크 연결을 유지하세요.

## 운전과 시점

- [남영 출발](http://127.0.0.1:5287/?route=K1&station=남영)에서 인천 방면으로 탑승하면 용산역과 한강철교를 차례로 지납니다. 낮 조명에서 **5**를 눌러 전방, **1**로 운전실, **4**로 차량 외부를 봅니다.
- [성수 출발](http://127.0.0.1:5287/?route=K2&station=성수)에서 **2**로 객실, **3**으로 창가 시점을 확인합니다. [이촌 출발](http://127.0.0.1:5287/?route=K4&station=이촌)에서는 오이도 방면 동작대교를 건넙니다.
- [가양 출발](http://127.0.0.1:5287/?route=K9&station=가양)에서 시간표를 열고 평일 07시의 중앙보훈병원행 일반 C9030을 선택하면 대피 안내를 볼 수 있습니다. [용산 출발](http://127.0.0.1:5287/?route=K1&station=용산)에서는 급행·직통 필터로 동인천행을 찾을 수 있습니다.
- 직접 운전에서 **Q / A / Z**로 제동, 중립, 가속을 조작합니다. 쉼표는 제동 완해, 마침표는 제동 강화, 슬래시는 비상제동입니다.
- **F**로 ATO 출발을 지시합니다. 지원 노선에서 직접 운전할 때 **Space**로 문을 닫고 중립에서 누르세요. 지정된 시각표가 있으면 출발 시각에 맞춰 다음 정차역까지 운전합니다. 수동 조작이나 **F**로 해제됩니다. 2호선은 실증 운전을 가정한 선택 기능입니다.
- 직접 운전 중 **J**는 1·4호선 교직 전환, **K**는 금정역의 신호 방식 전환입니다. **I**로 회생제동을 개방하면 공기제동으로 보충하며, 다시 누르면 복귀합니다. [구간과 조작법](docs/seoul-changeover.md)에서 게임용 예고 거리와 절연구간 위치를 확인하세요.
- 차량별 제동통과 주공기통 압력, 회생 상태는 제동력 분담과 공기 소비를 계산해 표시합니다. [차종별 구동음](docs/seoul-audio.md)은 녹음 주파수를 참고해 합성하며 실제 차량의 음색과 압력에는 차이가 있습니다.
- **6**은 2~8호선 운전실 오른쪽의 열차 위치 화면과 시각표를 확대합니다. **1**로 정면에 복귀합니다. 본인 열차는 시뮬레이션 위치, 주변 열차는 저장된 시각표상의 위치입니다. 자유 운전에서는 시각표 없이 역 순서만 표시합니다.
- **환경 설정**에서 날씨와 시각을 바꾸고 지형, 도로, 자동차·버스, 승객을 각각 표시하거나 숨깁니다. 시간표 운전 중 시각을 바꿔도 운행 시계는 유지됩니다. 도로를 숨기고 차량만 보일 때는 차도 바닥이 남습니다.
- **C**로 자동 운행과 직접 운전을 전환합니다. **Space**는 출입문, **↑**는 가속, **N**은 타행, **↓**는 제동, **B**는 비상제동입니다. **L**로 정차역과 종단면, **G**로 지도, **T**로 배속, **H**로 화면 표시를 조작합니다.

| 용산역 승강장 | 1호선 311047 |
| --- | --- |
| ![용산역과 전차선](docs/images/seoul/yongsan.jpg) | ![한강철교 위 1호선](docs/images/seoul/311000.jpg) |
| **운전실** | **성수역의 2호선 객실** |
| ![1호선 운전실](docs/images/seoul/cab.jpg) | ![2호선 객실](docs/images/seoul/seongsu.jpg) |
| **수도권 노선도** | **가양역 열차 운행도** |
| ![노선도](docs/images/seoul/map.jpg) | ![운행도](docs/images/seoul/diagram.jpg) |

위 이미지는 실제 브라우저 렌더링을 캡처했습니다. 일부는 화면 비교를 위해 시험용으로 위치와 시점을 고정했습니다. 같은 방향에서 본 한강철교의 [초기 화면](docs/images/seoul/earlier.jpg)과 [지형·교량 적용 화면](docs/images/seoul/river.jpg)도 비교할 수 있습니다.

| 312025 전두부 | 1호선 객실 |
| --- | --- |
| ![1호선 312025](docs/images/seoul/312025.jpg) | ![객실과 실시간 안내 표시](docs/images/seoul/saloon.jpg) |
| **한강철교 북단 진입** | **야간 한강철교** |
| ![야간 용산 출발](docs/images/seoul/approach.jpg) | ![야간 노량진 방면](docs/images/seoul/night.jpg) |
| **4호선 동작대교** | **7호선 청담대교** |
| ![동작대교](docs/images/seoul/dongjak.jpg) | ![청담대교](docs/images/seoul/cheongdam.jpg) |

## 한강과 지상 구간

[자양역에서 청담 방면](http://127.0.0.1:5287/?route=K7&station=자양)으로 출발해 **5**를 누르면 청담대교 철도층에서 한강을 건넙니다. 위 사진은 자양역 정차점에서 440m 이동한 장면입니다. 위성영상과 토지피복을 대조해 교량 아래 수면과 뚝섬한강공원을 구분했습니다.

광명역과 인천공항 두 터미널의 승강장, 영종대교 하부와 마곡철교, 수색직결선, 사리역 강체 전차선, 남위례역, 경의선 수색~문산과 중앙선 양수철교 일대에 구간별 구조물을 넣었습니다. 확인한 자료와 추정한 범위는 [촬영 자료](docs/seoul-footage.md)와 [출처 목록](public/licenses/seoul.md)에 정리했습니다.

일부 병행선에는 무궁화호, ITX-새마을, KTX, 산천, 이음, 청룡이 지나갑니다. 승객이 탈 수 없는 배경 열차입니다. 자유 운행은 한국 시각을, 시간표 운행은 평일 월요일과 휴일 일요일을 기준으로 합니다. 공개 시각표를 보간하므로 통과 시각과 차종별 실제 배선에 오차가 있습니다. 별도 선로가 짧은 곳에서는 편성 일부만 보일 수 있습니다.

| 서울 시내버스와 도로 차량 | 야간 버스 전광판 |
| --- | --- |
| ![주간 노량진 일대](docs/images/seoul/road-seoul.jpg) | ![노량진 야간 654번](docs/images/seoul/bus-night.jpg) |

도로 사진은 게임에서 카메라를 도로 높이로 옮겨 촬영했습니다. 서울시 정류장과 노선 자료를 이용해 버스 생성 지점 240m 안의 인접 정류장에 맞춰 번호를 고릅니다. 실제 차량의 GPS 위치나 배차는 반영하지 않습니다. 서울택시, 세단, SUV, 트럭, 승합차와 간선·지선버스가 운행합니다. 편의점은 지도에 점포가 있고 건물과 도로가 맞는 곳에 배치하며, 점포별 외관과 내부는 브랜드별 공용 모델입니다.

## 공항철도 일반열차 223편성

[영종역에서 출발](http://127.0.0.1:5287/?route=Ke&station=영종)해 운전대 화면을 확인하거나, [검암역에서 탑승](http://127.0.0.1:5287/?route=Ke&station=검암)해 객실의 노선도와 출입문 표시등을 볼 수 있습니다. 차량과 운전대는 공항철도 신차 도입 영상을 참고했습니다.

| 전면과 행선 표시기 | 운전대와 차량 상태 |
| --- | --- |
| ![신형 일반열차](docs/images/seoul/arex223.jpg) | ![운전대 화면 3개](docs/images/seoul/arex223-cab.jpg) |
| **객실과 연결통로** | **출입문 개방과 안내 화면** |
| ![공항철도 승객](docs/images/seoul/arex223-saloon.jpg) | ![검암역 정차 중](docs/images/seoul/arex223-door.jpg) |

## 1호선과 분기 운전

- [용산역에서 312025 운전](http://127.0.0.1:5287/?route=K1&station=용산&vehicle=312025)을 선택하고 **직접 운전**을 누릅니다. **Space**로 문을 닫고 잠금이 끝나면 **Z**로 출발합니다. **Q**와 **Z**는 제동·역행 방향으로 각각 한 단계씩, **A**는 중립입니다. **쉼표**는 제동 완해, **마침표**는 제동 증가, **/**는 비상제동입니다. 승객 모드에서는 **A**로 왼쪽으로 이동합니다.
- 첫 화면의 차량 목록에서 312025, 311047, 5111, 312014를 선택합니다. 역사적 도색과 현재 운행을 함께 체험할 수 있습니다. 신형 312025와 312014의 오른쪽 화면은 선두 차량 객실을 비춥니다. TGIS는 속도, 제어기, 역명과 출입문 상태를 시뮬레이션에 연결한 재구성 화면입니다.
- 자유 운행 중 문을 연 상태에서 왼쪽 분기 버튼을 누르면 현재 역부터 새 운행 계통을 불러옵니다. 정차 기록과 누적 시간·거리는 유지됩니다. [구로](http://127.0.0.1:5287/?route=K1&station=구로)에서 인천·신창·서동탄·광명 방면, [강동](http://127.0.0.1:5287/?route=K5&station=강동)에서 하남검단산·마천 방면을 선택할 수 있습니다. 시간표 운행은 지정된 행선지를 따릅니다.
- 출입문 경고음과 구동음은 합성했습니다. 출발과 역 접근 시 브라우저가 한국어에 이어 영어를 읽습니다. 안내방송을 들으려면 음소거를 풀고 기기에 두 언어의 음성이 설치되어 있는지 확인하세요. 문 닫힘 안내는 한국어로 나옵니다.
- 환승역에 접근하면 음악이 먼저 시작되고 안내가 나올 때 음량이 낮아집니다. [코레일 계열 미리듣기](docs/audio/transfer-korail.mp3)와 [서울교통공사 계열 미리듣기](docs/audio/transfer-metro.mp3)는 직접 작곡·합성한 두 가지 예시입니다. 공식 음원이나 성우 녹음은 포함하지 않았습니다. 운영사별 모든 문구, 병기역명, 안내 특례를 재현하지는 않았습니다. 배속 주행에서는 다음 방송이 앞선 안내를 끊을 수 있습니다.

## 재현 범위

- **38개 운행 계통**에 1호선 경원·경인·경부·장항선과 서동탄·광명 지선, 2호선 순환·성수·신정 지선, 5호선 마천 지선, 6호선 응암 순환, 9호선 급행이 포함됩니다. 인천 1·2호선, 경의중앙, 수인분당, 공항철도, 경춘, 신분당, 경강, 서해, 의정부·용인 경전철, 우이신설, 김포골드, 신림, GTX-A 두 구간과 공항 자기부상 체험도 선택할 수 있습니다. 전체 운행 계통은 게임용으로 구성해 실제 열차의 기종점과 다를 수 있습니다.
- **18개 노선군 시간표**는 서울 1~9호선, 인천 1·2호선, 경의중앙, 수인분당, 공항철도, 경춘, 신분당, 경강, 서해선입니다. 기존 12,780편에 신분당선 599편을 추가했습니다. 신분당선은 역별 출발 분과 정자행 표기를 기준으로 열차번호와 운행 연결, 초 단위 시각과 도착 시각을 추정합니다. 적용일은 2022~2026년으로 서로 다릅니다. 미수록 구간은 자유 운행입니다. 실시간 정보와 실제 연동장치 동작은 제공하지 않습니다. 급행은 경로 자료가 있는 구간에 별도 선로를 적용했습니다. 일부 대피는 시각표를 비교한 추정입니다.
- **선형과 캔트**는 방향별 OSM 선로를 따라 계산했습니다. 양방향 터널 태그를 이용하고 불확실한 구간은 역의 지상·지하 여부에 맞춰 보간했습니다. 차체 기울기는 곡률과 설정 속도를 바탕으로 추정하며 캔트 상한은 게임 내 130 mm입니다. 한강철교에는 일반열차용 복선, 전철 완행용 복선, 급행용 단선 두 개를 구분했습니다. 일부 인접 선로는 경관용입니다.
- **높이와 구배**는 서울교통공사 역사심도정보 277건, 지형 고도와 추정 심도를 사용했습니다. 역 구내는 평탄하게 하고 역 사이를 보간하면서 게임 내 상한을 1·4호선, 경의중앙·수인분당·공항철도·경춘·신분당·경강·서해·GTX-A는 30‰, 나머지는 35‰로 설정했습니다. 측량 종단면을 확보하지 못한 구간에는 오차가 있습니다.
- **차량과 풍경**은 26종의 대표 차량 사양과 공용 부품을 사용합니다. 승강장과 터널은 배선 및 구조별로 조합하며 용산역, 성수역, 한강철교, 동작대교 등은 개별 형상을 추가했습니다. 위성 영상, 지형, OSM 건물·도로·선로를 결합했습니다. 차량 세대, 승강장 번호와 폭, 건물 입면과 높이, 신호 위치, 음향은 근사치입니다. 이촌동 방음벽과 아파트, [새남터 기념성당](docs/images/seoul/saenamteo.jpg)은 거리 사진과 주행 영상을 참고했습니다. 역별 정밀 스캔과 브이월드 원본 모델은 포함하지 않았습니다.

[자료 출처와 이용 조건](public/licenses/seoul.md) · [데이터 다시 만들기와 브라우저 검사](scripts/seoul/README.md)

---

# Tokyo Subway Simulator

[Play in English](https://tokyo-subway-sim-13r.virtualreality602693.chatgpt.site/?lang=en) · [日本語で遊ぶ](https://tokyo-subway-sim-13r.virtualreality602693.chatgpt.site/?lang=ja) · [日本語](README.ja.md) · [Contributing](CONTRIBUTING.md) · [Propose another city](docs/adding-a-city.md)

Drive or ride Tokyo's 13 subway lines and the Hōnanchō branch in a browser. Pick a train from the map, walk through the carriage or take over in the cab. The map and controls are available in English and Japanese. The game uses real station names, fictional railway brands and one metre per 3D world unit.

![Driving on the Aoyama Line near Kyobashi](docs/images/en-cab.png)

This is an unofficial personal project built with Codex, TypeScript, Three.js and Web Audio. Track paths follow geographic data for each direction. Station interiors, rolling stock, signals, sound and gradients are approximations. For actual travel, consult the operators.

## Language in v1.1

Select **日本語** or **EN** on the map. During a trip, press **G** to open the map, switch language, then resume in the same seat or cab. The simulator remembers this choice on your device. A shared link ending in `?lang=en` or `?lang=ja` overrides it for that visit. Otherwise, the first visit follows your browser’s language preferences.

Search by English or Japanese station name, or use a station code like **AY09**. In English mode, the cab instruments, switches and stop list are in English. Station signs stay bilingual and the ads stay in Japanese. English status messages summarize service conditions.

## First ride

1. Start at **銀座 Ginza (AY09)** toward **浅草 Asakusa**. Select **Ride** to board. The doors close automatically.
2. Use **1** for the cab or **2** for the cabin. Press **C** to take over. Use **↑** for power, **N** to coast and **↓** to brake. At a stop, use **Space** for the doors.
3. For the transition from tunnel to daylight, select the **Fukagawa Line (FK)** and ride from **南砂町 Minami-sunamachi** toward **西葛西 Nishi-kasai**.

| Control | Action |
| --- | --- |
| **Drive** | Start as driver. Close the doors with Space and wait for the interlock before applying power. |
| **1–5** or **V** | Cab, Interior, Window, Exterior and Front views |
| **W A S D** | Walk while standing in the passenger area |
| **Drag** / **wheel** / **R** | Look around, zoom or reset the view |
| **G** / **L** | Map or route profile |
| **P** / **H** / **M** | Pause, toggle HUD or mute |

<p><img src="docs/images/en-map.png" width="49%" alt="English network map with the Aoyama Line selected"> <img src="docs/images/en-train.png" width="49%" alt="Fukagawa Line crossing the river"></p>

## Run locally

Use Node.js 24, npm and a WebGL 2 browser. The repository includes the map, train geometry, sound bank, textures and fallback service data. No API key is required.

```sh
git clone https://github.com/oneplus7profan-jpg/tokyo-subway-simulator.git
cd tokyo-subway-simulator
npm ci
npm test
npm run build
npm start
```

Open [127.0.0.1:5287](http://127.0.0.1:5287/). For development, run `npm run dev` instead of the build and start commands. Stop one server before starting the other. Both listen on loopback and accept a `PORT` override.

- `npm test` runs offline tests for route geometry, all train types, driving, audio and feed handling.
- `npm run test:browser` checks station search, boarding, language changes mid-trip, acceleration, driving and exiting. Leave the server running in another terminal. Set `CHROME` to a local Chrome executable or run `npx playwright install chromium` first.
- `npm run test:live` makes network requests to check the service providers. Interruptions and overnight closures can affect the result.

## What the map shows

| Map label | Interpretation |
| --- | --- |
| Live (interpolated) | Toei vehicle observations identify stations or station pairs. Movement between reports is interpolated. |
| Timetable estimate | Timetable-based position, including gaps in Toei coverage. |
| Frequency estimate | Simulated train from service counts and pooled running times. All individual Tokyo Metro positions are estimates. |

The server checks service conditions for both operators. A ride runs in the local simulation. Automatic driving at 1× can refer to a selected train's fresh observations. The hosted demo and this repository use the same routes and fictional identities. The repository pools segment times for Metro estimates, so simulated train positions may differ.

The browser loads static files from `dist/client` and requests `/api/live` from the bundled worker in `dist/server`. For local playback use the included preview server. A purely static host cannot serve the live endpoint by itself.

## Contributing

English and Japanese issues and pull requests are welcome. For New York or another network, start with [one pair of stations or a single vehicle](docs/adding-a-city.md). Tokyo is the only playable network today.

## License

The original code is under the [MIT License](LICENSE). Media, marks and data have [separate terms and credits](ASSETS.md). Adapted map databases are available under [ODbL 1.0](public/data/README.md). See the [geographic sources](public/licenses/data.md), [service data](public/licenses/live.md) and [audio credits](public/licenses/audio.md).


## 재현 범위와 검증

- [구간별 영상과 시점](docs/seoul-footage.md)에서 진행 방향과 해당 지점의 비교 대상을 확인할 수 있습니다. 역과 차종에 따라 공용 모델을 사용합니다.
- [구배 검사](docs/seoul-gradients.md)는 방향별 게임 선형을 검사합니다. [ATO 적용 범위](docs/seoul-ato.md)에는 운전 방식의 가정과 실제로 확인한 내용을 구분했습니다.
- 2~8호선 열차 위치 화면의 선행·후속 열차는 시각표를 바탕으로 계산합니다. 자유 운전에서는 한국 시각 오전 3시를 영업일 경계로 사용하며, 2026·2027년의 지정 공휴일과 주말에는 휴일표를 사용합니다. 나머지 연도에는 주말만 적용합니다.
- 승객 표시를 켜면 정차 중 입석 승객이 열린 문을 통해 내리고 탑니다. 문별 입석 한 자리와 시간대·환승에 따른 대기열을 모사합니다. 좌석은 고정이며 종착역에서는 입석 승객 하차 결과가 바로 표시됩니다.
