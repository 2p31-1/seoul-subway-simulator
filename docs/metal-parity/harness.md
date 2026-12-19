# 웹·Metal 화면 비교 도구

[`scripts/parity/`](../../scripts/parity/)는 포즈 하나를 웹판과 Metal판에서 캡처하고 좌우 이미지, 차이 지도와 지표를 만든다. 창은 띄우지 않는다. 웹은 헤드리스 Chrome, Metal은 `--capture`의 오프스크린 렌더러를 사용한다.

## 실행

기준 웹판을 빌드해 정적 배포본으로 서비스하고, Metal판을 빌드한 다음 저장소 루트에서 실행한다. Chrome과 Node.js 22.18 이상이 필요하다.

```sh
npm run build && PORT=5390 npm start
(cd native/metal && cargo build --release --locked --target-dir target)
node scripts/parity/run.mjs --run before                 # 전체
node scripts/parity/run.mjs --run tunnel @tunnel         # 태그
node scripts/parity/run.mjs --run cab 'cab-*' hud-doors  # 접두사, 포즈 id
node scripts/parity/run.mjs --run after --before before @core
node scripts/parity/run.mjs --run app --native 'hud-*' 'menu-*' # 기본 창과 같은 앱 전체. 조작판과 메뉴 포함
node scripts/parity/run.mjs --run live --live 'hud-*' 'menu-*' # 조작판과 메뉴까지 웹 코드 전체. 기능 web-oracle 필요
node scripts/parity/run.mjs --list
```

| 설정 | 뜻 |
| --- | --- |
| `PARITY_OUT` | 결과를 둘 폴더. 기본 `outputs/parity` |
| `PARITY_WEB` | 웹 기준 주소. 기본 `http://127.0.0.1:5390` |
| `METAL_BIN` | 다른 위치의 Metal 실행 파일 |
| `CHROME` | Chrome 실행 파일. 기본은 설치된 Chrome |

`<run>/index.html`이 갤러리, `summary.md`가 표, `results.json`이 카메라와 지표 전체다. 포즈별 폴더에 `web.jpg`, `metal.jpg`, `diff.jpg`, `compare.jpg`가 있다. 같은 이름으로 일부 포즈만 다시 실행하면 나머지 결과는 유지된다. 웹 화면은 배포본의 HTML, 포즈, 캡처 코드의 해시가 같으면 `web-cache`에서 재사용한다. `--fresh`로 다시 찍는다.

## 포즈

[poses.json](../../scripts/parity/poses.json)의 `defaults`에 각 포즈를 덮어쓴다.

| 필드 | 뜻 |
| --- | --- |
| `route`, `dir`, `station`, `offset` | 계통 코드, 방향 `1`·`-1`, 역명 또는 역 번호, 진행 방향 거리(m). 열차 중심 기준 |
| `view` | `cab` `front` `passenger` `window` `exterior` `drone` `free` `glide` |
| `yaw`, `pitch` | 기본 시선에서의 회전(°). 오른쪽과 위가 양수. 드론의 `yaw`는 열차를 도는 각도 |
| `fov` | 세로 화각(°). 생략하면 시점 기본값 |
| `orbit` | 드론의 `radius`, `height`(m) |
| `spot` | 자유 시점을 열차 기준으로 놓는다. `[전방, 우측, 레일면 위]`(m) |
| `world` | 자유 시점을 월드 좌표로 놓는다. 눈과 표적 `[x,y,z,x,y,z]`(m). 기존 Metal `--eye`·`--look-at` 장면을 그대로 옮길 때 쓴다 |
| `time`, `date`, `weather` | 시각, 날짜(해 뜨고 지는 시각에 영향), `clear` `cloudy` `rain` `snow` `fog` |
| `speed`, `notch`, `doors`, `headlight`, `foglight` | 속도(km/h), 노치(-9~5), 문 열림, 등화 |
| `vehicle` | 1호선 편성: 312025(기본), 311047, 5111, 312014 |
| `prefs` | 환경 설정. `quality` `high`·`low`, `terrain` `roads` `cars` `passengers` `true`·`false`. 쓰지 않은 값은 기본(높음, 모두 켬) |
| `service` | `HH:MM`부터 출발역을 처음 떠나는 평일 시간표 열차. 웹에서는 시간표 창에서 고른다. `--scene native`·`app`만 지원 |
| `hud`, `screen` | 운전 안내 표시, `select` `help` `settings` `pause` `stops` `schedule` `search` `chart` |
| `size`, `elapsed` | 화면 크기, 주행 시작 후 흐른 시간(초) |

태그 `core`는 병합할 때 확인하는 대표 장면, `world`는 월드 좌표 장면, `options`는 낮은 화질·설정·시간표·1호선 편성 장면이다. 미구현 여부는 실행할 때 정한다. Metal에 없는 화면은 [metal.mjs](../../scripts/parity/metal.mjs)의 `screens`에 없어 오른쪽이 비고, 날씨처럼 카메라와 장면만 재현되고 효과가 빠지는 포즈에는 `capture.rs`의 `unsupported` 항목이 표시된다. 기능을 구현하면 이 목록에서도 지운다.

## 같은 장면을 만드는 방법

**웹.** 배포본 파일은 고치지 않는다. 브라우저가 받는 `game-*.js` 사본에서 `begin()`만 바꿔 게임 객체를 얻고 프레임 반복을 시작하지 않는다. 이후 위치·속도·문·시각을 직접 넣고 `render()`를 호출한다. 달력과 난수는 고정하고 차체 흔들림은 끈다. 서비스 워커는 막는다.

캡처 시점은 다음을 모두 만족한 뒤다.

- `Game.open()`이 끝났다. 노선별 건물·지형·수계 자료, 재질, 글꼴, 셰이더 준비를 포함한다.
- 진행 중인 네트워크 요청이 없다. 위성사진과 풀 재질은 `open()` 이후에 도착한다.
- 단계별로 만드는 역사 중 남은 작업이 없다.
- 축소 화면의 해시와 삼각형·그리기 호출 수가 네 번 연속 같다.

여덟 장면(운전실, 비, 야간 교량, 외부, 드론, 비행, 문 열린 객실, 승강장)과 시간표 화면을 두 번씩 새로 찍었다. 웹 이미지는 모두 같았고 Metal은 여덟 장 중 일곱 장이 같았다. Metal은 실행에 따라 일부 화소의 밝기가 조금 달라지는 경우가 있다. 그래픽은 같은 Mac의 Chrome·ANGLE Metal, 높음 설정이다. 다른 GPU에서는 웹 화면도 달라질 수 있다.

**Metal.** 물리 계산을 진행하지 않고 상태를 그대로 그린다. 아래 인자는 `--capture`에서만 동작하며 기존 인자와 창의 시점은 바꾸지 않는다. 구현은 `capture.rs`와 `lens.rs`에 있다.

| 인자 | 동작 |
| --- | --- |
| `--view passenger\|window\|exterior\|glide` | 웹 시점 이름. `saloon`, `chase`, `flight`와 같은 장면을 쓴다. `window`는 창에서 고를 수 없는 시점이다 |
| `--camera web\|native` | 웹 카메라 수식 또는 기존 Metal 시점(기본) |
| `--lens x,y,z,fx,fy,fz,ux,uy,uz` | 눈 위치, 시선, 위쪽 방향을 직접 지정 |
| `--near`, `--spot`, `--orbit` | 근평면, 자유 시점 위치, 드론 거리·높이. 화각은 기존 `--fov` |
| `--size`, `--doors`, `--screen help\|pause` | 화면 크기, 문 열림, 화면. 운행 선택과 지도는 기존 `--menu`, `--map` |
| `--elapsed` | 시각은 그대로 두고 보행자와 도로 차량의 경과 시간만 지정(초) |
| `--weather`, `--headlight`, `--foglight` | 날씨, 등화. 맑음 이외의 날씨는 미지원 목록에만 기록한다 |
| `--state file.json` | 실제 카메라, 수식으로 구한 카메라, 미지원 항목 |

## 카메라

두 판의 좌표계는 같다. x는 동쪽, y는 위, z는 남쪽이며 단위는 m다. 도구는 기본적으로 웹에서 읽은 카메라를 `--lens`로 전달하므로 화면 차이에 카메라 차이가 섞이지 않는다. 투영은 양쪽 모두 세로 화각 기준이다. 웹의 원평면은 13km, Metal은 무한대다.

별도로 `lens.rs`는 `RailWorld.locate`, `exterior.ts`, `flight.ts`의 수식을 옮긴 것이다. 차종별 눈 위치와 역·터널 구간은 빌드할 때 `cameras.mjs`가 내보낸다. 결과의 **카메라 수식 차**는 이 값과 웹 카메라의 거리·각도다. `world` 포즈에는 계산하지 않는다. `--camera web`으로 이 수식을 쓴 화면을 만든다. 실제 주행 창은 아직 기존 시점을 쓴다.

| 시점 | 화각 | 웹의 기본 위치 | 기존 Metal |
| --- | ---: | --- | --- |
| 운전실 | 68° | 차종별 기관사석, 아래로 9.7° | 64°, 전 차종 공통 위치 |
| 전방 | 67° | 앞면 앞 0.22m, 바닥 위 1.36m | 64°, 앞 0.15m |
| 객실 / 창가 | 65° / 61° | 선두차 마지막 문 부근, 앞을 봄 | 64°, 선두차 앞쪽에서 뒤를 봄 / 없음 |
| 외부 | 53° | 앞면 앞 약 5m, 승강장·벽에 맞춰 제한 | 64°, 앞 7.8m 또는 13m |
| 드론 | 57° | 반경 78m, 높이 54m. 용산은 274m, 102m | 64°, 뒤 68m, 높이 37m. 터널과 일부 역은 따로 |
| 승강장 | – | 없음 | 49°, 정차역 승강장 |
| 자유 / 비행 | 66° / 80° | 앞머리 옆 12m, 높이 13m / 상공 115m | 64°, 직전 외부 시점에서 시작 |

자유·비행은 웹과 같이 눈 주변의 풍경을 불러오고 드론은 열차 주변을 불러온다. 공중 시점의 근평면은 웹과 같이 지면 위 높이에 따라 0.035~8m다. 드론·자유·비행의 높이는 지형을 참조하므로 지형 모델이 다르면 수식 차도 커진다. 2026년 12월 기준 89개 포즈에서 차이는 최대 0.024m, 0.021°였다. 비행 시점은 건물 옥상 회피를 반영하지 않는다. 웹의 승객 착석, 탈선 시점과 마우스 따라보기도 옮기지 않았다.

Metal 선형표는 4m 간격이고 웹은 2m 간격이다. Metal의 절대 좌표는 32비트여서 원점에서 먼 곳의 위치 간격이 커진다. 30km 부근에서 약 2mm, 60km 부근에서 약 4mm다.

## 웹 장면 묶음을 Metal로 그려 비교

`--scene chrome`을 붙이면 Metal의 Rust 장면 대신, 같은 포즈에서 웹 장면 코드를 실행해 만든 [장면 묶음](scn-format.md)을 Metal 렌더러로 그린다. 형상, 카메라, 캔버스가 모두 웹에서 오므로 남는 차이는 렌더러의 것이다. `node`는 캔버스 화소 없이 빠르게 확인할 때 쓴다.

```sh
node scripts/parity/run.mjs --run scene --scene chrome @platform
```

`--scene app`은 기능 `web-oracle`로 빌드한 실행 파일이 JavaScriptCore로 장면을 만들고 캔버스도 CoreGraphics로 그린다. Chrome이 그린 화소가 들어가지 않으므로 앱 경로의 실제 결과를 잰다. 실행 파일을 `native/metal/jit.entitlements`로 서명하지 않으면 매우 느리다([빌드](host.md#빌드)). `--scene native`는 이식한 장면을 그리며 기본 빌드로 된다.

`빠진 그리기`가 표시되면 번역하지 못한 재질이 있다는 뜻이다. 웹 화면은 JPEG(품질 95)라 같은 화면이어도 SSIM은 0.985~0.99, ΔE는 0.7~0.9에서 멈춘다. 구도가 0.998보다 낮으면 실제 차이를 찾는다.

### 움직이는 장면

정지 화면은 전체 묶음 하나로 그리지만 앱은 변경분만 받는다. `motion.mjs`는 웹 장면을 몇 초 진행시키며 걸음마다 묶음을 저장하고, Metal이 누적해서 그린 화면과 같은 순간의 전체 묶음으로 그린 화면을 비교한다. 안전문, 자동 발판, 전광판, 걷는 승객이 대상이다. 전체 묶음에는 한 번만 찍는 화면(운전실 CCTV, 역 반사 프로브)이 들어가지 않는다. 운전실이 아닌 포즈를 쓰고, 지하역은 마지막 순간에 프로브를 다시 찍어 비교하므로 문짝에 비친 상이 조금 다르다.

```sh
node scripts/parity/motion.mjs /tmp/motion free-k2-sicheong-open              # 출입문을 여닫는다
node scripts/parity/motion.mjs /tmp/motion front-k1-deokjeong --act run --seconds 14  # 5노치로 달린다
node scripts/parity/motion.mjs /tmp/motion free-k1-terminal-alight --seconds 16 --canvas app --web
```

`--canvas app`은 묶음에서 Chrome의 캔버스 화소를 지워 앱처럼 명령으로 그리게 한다. `--web`은 전체 묶음 대신 실제 웹 화면과 비교한다. 종착역에서 문을 열면 시험이 하차에 걸리는 시간을 장면에 넘기므로 승객이 내려 걸어간다.

## 다른 검사 도구와의 구분

- [readme-web.mjs](../../scripts/seoul/readme-web.mjs)는 개발 서버에서 웹 문서용 이미지를 만든다. 크기와 시점이 장면마다 정해져 있다.
- [check-photo-web-metal.py](../../native/metal/scripts/check-photo-web-metal.py)와 [blind-comparison.py](../../native/metal/scripts/blind-comparison.py)는 실사 사진과의 대조에 쓴다.
- [compare-stations.py](../../native/metal/scripts/compare-stations.py)와 `check-*.sh`는 Metal 장면의 앞뒤 비교와 형식 검사다.

이 도구는 그중 웹·Metal의 같은 카메라 비교만 맡는다.

## 지표

| 지표 | 계산 | 주로 나타내는 것 |
| --- | --- | --- |
| SSIM | 원래 크기 명도의 8화소 창, 4화소 간격 | 세부 윤곽과 무늬 |
| 구도 | 가로세로 1/4 크기의 SSIM | 큰 형태의 위치 |
| ΔE | 1/4 크기에서 Lab 거리(CIE76)의 평균 | 색과 명암 |
| MAE | RGB 절대 차의 평균(0~255) | 전체 화소 차이 |
| 명도 | Lab L*의 평균, 웹→Metal | 전체 노출 차이 |

차이 지도는 채널별 최대 차이를 확대한 색이다. 이미지는 JPEG로 저장하므로 아주 작은 차이는 지표에 쓰지 않는다.
