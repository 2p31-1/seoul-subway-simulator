# 운행·HUD·시작 화면·음향

요소별 격차 표는 [inventory.md](../inventory.md)의 "운행·화면·음향" 절에 있다.

웹 경로는 `src/` 기준이다. 저장소 루트의 파일은 `(루트)`로 표시했다. Metal 파일은 `native/metal/src/` 기준이다. HUD 좌표는 웹은 CSS px, Metal은 1280x720 설계 좌표이며 실제 화소 크기로 그린다.

## 셰이더·렌더링 특이사항

이 영역의 파일에는 `onBeforeCompile`, `ShaderMaterial`, `customProgramCacheKey`, `RenderTarget`, `blending`, `emissive`, `alphaTest`, `renderOrder`, `layers`, `PointLight`가 없다. 화면은 DOM·CSS·SVG·2D 캔버스로 그린다. 대신 다음을 Metal UI에서 새로 만들어야 한다.

- `hud.css`, `style.css`, `seoul/style.css`: `backdrop-filter: blur(20px)`(HUD 판), `blur(7px)`(메뉴), `blur(6px)`(시작 화면 창). 장면 색 버퍼를 줄여 흐린 뒤 판 뒤에 까는 패스가 필요하다.
- `hud.ts:gaugeHTML`: SVG 호 `pathLength=100`에 `stroke-dasharray`로 속도를 채운다. 눈금 31개는 -200.17°에서 220.34°를 나눈다.
- `hud.ts:verticalProfile`: 320x53 SVG에 181점 고저선과 13% 투명 채움, 역 점, 현재 위치 원.
- `seoul/map.ts:MapView`: `Path2D` 4층과 노선. 선 굵기가 화면 px 기준이라 확대율로 나눈다.
- `seoul/diagram.ts:drawDiagram`: 2배 해상도 캔버스, 다른 지선은 4·3 px 점선, 표 영역으로 자르기.
- `identity.ts:drawMark`: 캔버스 노선 표지. 서울 코드(`K1`, `314` 등)는 노선색 원에 흰 글자로 그린다. 장면의 역명판과 차량 LCD도 이 함수를 쓴다.
- 탈선 중 시점 변경은 이 구역의 `game.ts:open`이 외부 시점으로 바꾸는 것까지다. 카메라와 차체 변형은 `scene/world.ts`, `scene/derailment.ts`에 있다.

## 동적 요소

| 대상 | 입력 | 갱신 |
| --- | --- | --- |
| `Simulation` | 경과 시간 x 배속 | 매 프레임 전 구간을 1/60초 이하로 나눠 적분 |
| HUD 글자·게이지 | phase, 속도, 노치, 제한, 남은 거리, 시각표 | 40 ms마다. 바뀐 글자만 교체 |
| 속도 제한 예고 | 위치 | 변화점 목록을 처음 한 번 만들고 앞뒤로 이동하며 찾음 |
| 조작대 단추의 켜짐 | phase, 역전기, 정지, 노치, 부저, 전환 상태 | 상태 문자열이 바뀔 때만 다시 그림 |
| `ChangeoverState` | 위치, 모드, 운전자 전환 | 매 적분 단계 |
| `BrakeBlend` | 요구 제동, 속도, 비상, 가압 여부 | 매 적분 단계. 값이 같고 충기 중이 아니면 건너뜀 |
| `Dispatch` (관제 화면) | 시각표, 게임 시각 | 주변 열차는 1초마다, 자기 위치는 매 프레임 |
| 음향 프레임 | 속도, 위치, 시점, 문, 제동, 터널, 교행 거리 | 40 ms마다 전달하고 워클릿이 128표본 단위로 보간 |
| 방송·환승곡 | close, depart, approach 이벤트 | 사건 때 한 번. 새 문안이 오면 앞의 것을 끊음 |
| 분기 단추 | phase(open, end) | phase가 바뀔 때 |
| 시작 화면 시계 | 실제 시각 | 1초 |
| 종착 뒤 승객 하차 | 실제 시간 | 결과 화면 뒤에서 50 ms마다 최대 45초 렌더링 |
| 시계·환경 시각 | `environmentStart + elapsed` | 설정에서 시각을 바꾸면 시작점만 옮기고 운행 시각은 유지 |

## 실행 환경 의존

순수 계산이라 Node에서 그대로 도는 파일: `simulation.ts`, `course.ts`(`loadTracks` 제외), `lines.ts`(`loadNetwork` 제외), `seoul/network.ts`, `seoul/guro-profile.ts`, `seoul/gyeongin-platforms.ts`, `seoul/gyeongin-profile.ts`, `seoul/yongsan-profile.ts`, `seoul/rail-curves.ts`, `seoul/track-spacing.ts`, `seoul/stock.ts`, `seoul/branches.ts`, `seoul/calendar.ts`, `seoul/changeover.ts`, `seoul/brake-blend.ts`, `seoul/drive-guide.ts`, `seoul/terminal.ts`, `seoul/cover.ts`, `seoul/announcement-scripts.ts`, `(루트) public/audio/rail.js`(`RailMixer`). `routes.mjs`와 `announcement.mjs`가 이미 이 방식으로 빌드한다. 이번에도 `seoulNetwork`와 `branchOptions`를 Node로 직접 실행해 확인했다.

브라우저에 묶인 위치:

- fetch: `seoul/main.ts:19`, `seoul/map.ts:21`, `course.ts:21`, `lines.ts:75`, `audio.ts:77`, `city.ts:3`(+`DecompressionStream` `city.ts:5`), `seoul/dynamics.ts:23`, `main.ts:109`(도쿄)
- WebAssembly: `seoul/dynamics.ts:27` (없으면 JS로 동작)
- localStorage: `ui.ts:48`, `ui.ts:51`, `seoul/install.ts:18`, `seoul/install.ts:51`, `i18n.ts:24`, `i18n.ts:46`. `ui.ts`는 불러오는 순간 저장값을 읽지만 try로 감싸 Node에서도 죽지 않는다.
- document·window: `seoul/main.ts` 전체, `hud.ts` 전체, `game.ts:176-183`, `i18n.ts:29`와 `identity.ts:38`(없으면 기본값으로 동작), `seoul/install.ts:28-43`, `seoul/install.ts:10-11`(불러오는 순간 `navigator`·`matchMedia`를 읽어 Node에서 실패)
- import.meta.env: `seoul/install.ts:8`, `seoul/main.ts:240` (Vite 필요)
- 2D 캔버스·글꼴 폭: `seoul/map.ts:98-171`, `seoul/diagram.ts:10`, `identity.ts:148`(Path2D), `map.ts`, `city.ts:22`
- 시각: `simulation.ts:39`(`environmentStart=Date.now()`), `game.ts:81`, `game.ts:95`, `game.ts:112`, `game.ts:139`, `game.ts:448`, `game.ts:457`, `seoul/main.ts:92`, `seoul/main.ts:107`, `seoul/main.ts:245`, `seoul/main.ts:282`. 재현 시험에서는 고정해야 한다.
- 음성·오디오: `seoul/announcement.ts:34`(`speechSynthesis`), `audio.ts:87-115`, `seoul/transfer-music.ts:130`(`createBuffer`). 환승곡의 계산부는 `createBuffer`만 흉내 내면 Node에서 실행해 기준 파형을 뽑을 수 있다.
- Math.random: 이 영역의 파일에는 없다. 음향 잡음은 시드가 고정된 자체 난수(`rail.js`의 `random`, `koreanDoors`의 1911, 환승곡 149/811)라 같은 입력이면 같은 파형이 나온다.

결론: 운행 로직과 음향은 브라우저 없이 실행해 기준값을 뽑을 수 있다. HUD와 시작 화면은 DOM이 필요하므로 값(문구·좌표)만 표로 옮기고 그림은 브라우저 캡처와 비교해야 한다.

## 검증 포즈 제안

화면 비교용 URL은 시작 화면 선택까지만 하므로 `탑승하기`/`직접 운전`을 한 번 눌러야 한다. Metal은 `--route --station --direction --offset --time --view`로 맞춘다.

1. K3 옥수, 방향 1, 직접 운전 시작 직후, 운전실, 12:00, 맑음. HUD 전체 배치, 속도계, 조작대. 문 상태를 양쪽 모두 닫힘으로 맞춘 뒤 비교한다.
2. K1 회기 출발, 방향 1(인천행), 회기–청량리 중점 300 m 앞, 운전실. 절연구간 예고, 전원 패널, J 전환.
3. K4 범계 출발, 방향 1, 금정 300 m 앞, 운전실. 신호 전환 예고와 ATC→ATS.
4. K9X 가양, 방향 1, 염창 접근 중, 운전실, 08:00. 통과역 안내, 제한 예고.
5. K9 일반 시각표 열차(평일, 대피편 필터), 대피역 정차 중, 운전실. 대피 문구와 출발 대기. Metal은 구현 뒤 비교한다.
6. K7 도봉산 출발, 방향 -1(장암행), 장암 400 m 앞, 운전실. ATC 종착 방호 표시.
7. K1 동인천 출발, 방향 1(인천행), 인천 정차점 60 m 앞, 전방 시점. ATS 종착 방호와 차막이.
8. K2 충정로 출발, 방향 1, 시청 앞뒤 200 m, 운전실. 순환 기점에서 거리·다음 역 표시가 이어지는지 본다.
9. K1 종각→시청 급곡선, 방향 1, 운전실, 시속 60 km 이상. 곡선 제한, 감속 예고, 탈선 위험 막대.
10. K1 구로, 방향 1, 문 열림, 운전실. 분기 단추 세 개.
11. 시작 화면 K9 가양, 시각표 창 평일 07:00. 다이아의 완급 선 색과 대피 표시.
12. 음향: K3 옥수 P5 0→60 km/h 22초, K1 312025 B5 60→0 km/h. 양쪽 믹서를 오프라인으로 실행해 주파수 스펙트럼을 비교한다.

## 위험·주의

- 웹 물리의 기준점은 편성 중심이다. 차막이, 터널 입구, 소리는 앞머리나 선택한 차량 위치로 환산한다.
- `doors`와 `notch`의 의미가 다르다. 웹 승객 모드에서는 문을 닫을 때 노치를 0으로 만들지만 직접 운전에서는 제동 노치를 유지한다. 역행에 놓인 채 멈추면 N으로 되돌리기 전에는 출발하지 않는다.
- `docs`와 도움말의 ATO 조건은 `부저 종료, 전진, N`이지만 코드는 phase가 `closed`인 것까지 본다. Metal처럼 공차만 보면 도착 직후 바로 출발하는 다른 동작이 된다.
- 상용·비상 제동의 감속도는 회생 개방과 무관하다. 압력과 소리만 바뀐다. 두 값을 감속도에 다시 곱하지 않는다.
- 탈선 한계는 HUD의 제한속도가 아니라 곡선 권장속도를 5 km/h로 올림한 값이다. 정차역 앞에서 0으로 떨어지는 안내속도(`suggested`)를 쓰면 오판한다.
- 시각표 색인은 K9 기준이다. K9X는 첫 역이 빠져 색인에서 1을 빼고, K2는 43으로 나눈 나머지와 중복 종점을, K6은 응암 루프의 앞 6칸 반전을, K5와 K5M은 색인 38까지만 공유한다는 점을 처리해야 한다.
- 시각 값은 운행일 0시 기준 초이며 24시를 넘는다. `formatTime`은 나머지로 표시한다. 다이아의 시각 입력은 03:00 전이면 하루를 더한다.
- `run[1]`(종별)이 선로를 고른다. `일반`과 `경원 급행`만 완행선이고 `일반·급행선`은 이름과 달리 급행선을 달린다. 신분당선은 `일반·추정`이라 `== 일반` 비교를 쓰면 급행으로 처리된다. 다이아와 방송은 `startsWith('일반')`을 쓴다.
- 방송에서 이름이 없거나 빈 문자열인 경우(중간역 출발, 일부 닫힘 영어)는 정상이다. 빈 한국어면 환승곡도 틀지 않는다.
- Metal 문 경고음은 코드와 시험에는 있지만 실제 게임 경로에서는 `buzzer > 0` 조건 때문에 들리지 않는다. 문 동작 시간을 옮길 때 웹처럼 닫기 시작에 경고음을 붙여야 한다.
- Metal의 숫자 시점 키와 L, Tab은 웹과 의미가 충돌한다. 새 시점을 덧붙이기 전에 배정을 먼저 바꾼다.
- Metal은 유휴 상태에서 1초에 한 번만 다시 그린다. 승강장 승객, 주변 열차, 종착 하차, 방송 자막처럼 정차 중에도 움직이는 요소를 넣으면 `Game::continuous` 조건을 함께 고쳐야 한다.
- 방송은 `say` 프로세스라 음량, 배속, 환승곡과의 덕킹을 함께 다룰 수 없다. AVSpeechSynthesizer로 바꾸면 웹과 같은 제어가 가능하다.
