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

웹 화면의 JPEG 잡음 때문에 같은 그림도 SSIM이 0.99를 넘지 못한다. 두 화면을 조금 흐리게 한 뒤 비교하면 실제로 다른 곳만 남는다. 포즈를 남은 화소 수로 줄 세우고 가장 다른 자리를 잘라 보여 준다(Pillow 필요).

```sh
python3 scripts/parity/residual.py outputs/parity/<run> --crops /tmp/residual.jpg
python3 scripts/parity/residual.py outputs/parity/<run> --web-before outputs/parity/<이전 run> --crops /tmp/web.jpg
```

둘째 줄은 두 실행의 웹 화면끼리 견준다. 웹과 앱이 똑같이 틀리면 지표에는 나타나지 않으므로, 장면을 바꾼 뒤에는 의도하지 않은 포즈가 달라지지 않았는지 이것으로 본다.

## 포즈

[poses.json](../../scripts/parity/poses.json)의 `defaults`에 각 포즈를 덮어쓴다.

| 필드 | 뜻 |
| --- | --- |
| `route`, `dir`, `station`, `offset` | 계통 코드, 방향 `1`·`-1`, 역명 또는 역 번호, 진행 방향 거리(m). 열차 중심 기준 |
| `view` | `cab` `front` `passenger` `window` `exterior` `drone` `free` `glide` |
| `yaw`, `pitch` | 기본 시선에서의 회전(°). 오른쪽과 위가 양수. 드론의 `yaw`는 열차를 도는 각도 |
| `fov` | 세로 화각(°). 생략하면 시점 기본값 |
| `orbit` | 드론의 `radius`, `height`(m) |
| `spot` | 자유 시점을 열차 가운데 기준으로 놓는다. `[전방, 우측, 레일면 위]`(m). 앞면은 편성 길이의 절반보다 앞이다 |
| `world` | 자유 시점을 월드 좌표로 놓는다. 눈과 표적 `[x,y,z,x,y,z]`(m). 기존 Metal `--eye`·`--look-at` 장면을 그대로 옮길 때 쓴다 |
| `time`, `date`, `weather` | 시각, 날짜(해 뜨고 지는 시각에 영향), `clear` `cloudy` `rain` `snow` `fog` |
| `speed`, `notch`, `doors`, `headlight`, `foglight` | 속도(km/h), 노치(-9~5), 문 열림, 등화 |
| `vehicle` | 1호선 편성: 312025(기본), 311047, 5111, 312014 |
| `prefs` | 환경 설정. `quality` `high`·`low`, `terrain` `roads` `cars` `passengers` `true`·`false`. 쓰지 않은 값은 기본(높음, 모두 켬) |
| `service` | `HH:MM`부터 출발역을 처음 떠나는 평일 시간표 열차. 웹에서는 시간표 창에서 고른다. `--live`는 지원하지 않는다 |
| `derail` | 이 자리에서 탈선시킨다. `cause`, `t`(사고 뒤 초), `after`(멈춘 뒤 초), `car`, `side`. 시점 `side`, `top`, `scene`은 이때만 쓴다([탈선 연출](derailment.md)) |
| `then` | 장면이 다 그려진 뒤에 바꿀 설정. `prefs`의 값과 `time`, `weather`. 웹에서는 환경 설정 창을 조작한다. `--scene native`와 `--native`만 지원. 낮은 화질의 운전실 CCTV는 네 칸을 천천히 차례로 다시 찍으므로, 승객이나 날씨를 함께 바꾸면 찍는 때에 따라 옛 칸이 남는다 |
| `hud`, `screen` | 운전 안내 표시, `select` `help` `settings` `pause` `stops` `schedule` `search` `chart` |
| `size`, `elapsed` | 화면 크기, 주행 시작 후 흐른 시간(초) |

태그 `core`는 병합할 때 확인하는 대표 장면, `world`는 월드 좌표 장면, `options`는 낮은 화질·설정·시간표·1호선 편성 장면이다. 조작판과 화면(`screen`)은 `--scene`으로는 찍지 못한다.

## 같은 장면을 만드는 방법

**웹.** 배포본 파일은 고치지 않는다. 브라우저가 받는 `game-*.js` 사본에서 `begin()`만 바꿔 게임 객체를 얻고 프레임 반복을 시작하지 않는다. 이후 위치·속도·문·시각을 직접 넣고 `render()`를 호출한다. 달력과 난수는 고정하고 차체 흔들림은 끈다. 서비스 워커는 막는다.

캡처 시점은 다음을 모두 만족한 뒤다.

- `Game.open()`이 끝났다. 노선별 건물·지형·수계 자료, 재질, 글꼴, 셰이더 준비를 포함한다.
- 진행 중인 네트워크 요청이 없다. 위성사진과 풀 재질은 `open()` 이후에 도착한다.
- 단계별로 만드는 역사 중 남은 작업이 없다.
- 축소 화면의 해시와 삼각형·그리기 호출 수가 네 번 연속 같다.

여덟 장면(운전실, 비, 야간 교량, 외부, 드론, 비행, 문 열린 객실, 승강장)과 시간표 화면을 두 번씩 새로 찍었다. 웹 이미지는 모두 같았고 Metal은 여덟 장 중 일곱 장이 같았다. Metal은 실행에 따라 일부 화소의 밝기가 조금 달라지는 경우가 있다. 그래픽은 같은 Mac의 Chrome·ANGLE Metal, 높음 설정이다. 다른 GPU에서는 웹 화면도 달라질 수 있다.

**Metal.** 옵션이 없으면 이식한 장면만 그리고(`--scene native`), 조작판이나 메뉴가 있는 포즈는 앱 전체로 찍는다(`--native`). 포즈 JSON을 그대로 넘기며 구현은 `native/metal/src/host/pose.rs`에 있다. `--native`는 시작 화면부터 여는 앱 전체를, `--live`는 웹 코드로 도는 앱 전체를 쓴다. 장면이 열리기를 기다리는 동안 화면의 애니메이션은 계속 가지만 화면 위 시계의 시각은 멈추므로, 컴퓨터가 바빠도 같은 초가 찍힌다.

포즈 파일 없이 한 장만 필요하면 `seoul-metal --capture a.png --route K3 --offset 417 …`처럼 같은 값을 옵션으로 준다(`--help`). 이 화면에는 조작판이 있고 `--hide-hud`로 뺀다.

두 판의 좌표계는 같다. x는 동쪽, y는 위, z는 남쪽이며 단위는 m다. 투영은 양쪽 모두 세로 화각 기준이다. 시점마다의 위치와 화각은 이식한 코드(`scene/world/view.rs`, `scene/flight.rs`)가 같은 포즈에서 계산하므로, 카메라가 다르면 화면 차이로 나타난다.

## 웹 장면 묶음을 Metal로 그려 비교

`--scene chrome`을 붙이면 이식한 장면 대신, 같은 포즈에서 웹 장면 코드를 실행해 만든 [장면 묶음](scn-format.md)을 Metal 렌더러로 그린다. 형상, 카메라, 캔버스가 모두 웹에서 오므로 남는 차이는 렌더러의 것이다. `node`는 캔버스 화소 없이 빠르게 확인할 때 쓴다.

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
