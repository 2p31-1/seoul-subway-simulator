# 화면 UI와 캔버스

화면 UI에는 두 구현이 있다.

| 구현 | 위치(`native/metal/`) | 쓰임 |
|---|---|---|
| 네이티브 화면 `seoul-ui` | `src/ui/native/`, `src/ui/touch/` | JavaScript, HTML, CSS 없이 Rust로 그린다. macOS와 iOS 앱이 쓰는 화면이다 |
| 웹 UI 실행기 | `src/ui/*.rs`, `js/ui/` | 웹 HTML과 CSS를 앱 안에서 해석한다. 대조할 때만 쓰며 Cargo 기능 `web-oracle`로 빌드해야 들어간다 |

## 네이티브 화면

`seoul-ui`는 `seoul-canvas`와 taffy만 쓰는 작은 크레이트다. 게임, 렌더러, 창을 모른다.

| 파일 | 내용 |
|---|---|
| `core/style.rs` | 길이, 색, 글자, 그림자 등 상자의 모양. 화면마다 `const`로 적는다 |
| `core/layout.rs`, `core/inline.rs` | 한 프레임의 상자 나무. flex와 grid는 taffy, 글줄은 직접 계산 |
| `core/write.rs`, `core/paint.rs` | 그리기 목록을 만들고 직전 목록과 달라진 사각형만 CoreGraphics로 다시 그린다 |
| `core/widget.rs`, `core/motion.rs` | 단추, 아이콘, 포인터가 올라갔을 때의 색 변화 |
| `desk/` | 큰 창의 주행 HUD와 일시 정지, 도착, 탈선, 정차역 화면 |
| `start/` | 시작 화면과 노선도. 휴대폰 세로와 가로 배치 포함 |
| `sheet/` | 역 검색, 시간표와 운행 다이아, 환경 설정, 조작 방법, 선택 목록, 알림, 불러오는 화면 |
| `interface/` | 화면 전환, 포인터와 키 입력, 한글 조합, 스크롤, 접근성 이름. 앱이 만나는 유일한 자리 |
| `../touch/` | 휴대폰과 작은 창의 주행 조작계([touch-ui.md](touch-ui.md)) |

포인터가 마우스이면 `desk`, 손가락이면 `touch`가 주행 화면을 맡는다. `desk`는 작은 창에서 웹의 좁은 배치를 따른다(`Window::pick`: 폭 1080 이하, 폭 820 또는 높이 570 이하, 세로로 긴 폭 665 이하, 가로로 긴 높이 480 이하). `touch`는 따로 그린 그림을 메뉴와 시트 아래에 겹친다.

접근성 요소는 `Interface::elements()`가 화면에 보이는 것만 읽는 순서대로 돌려주고, 누르기는 `activate(id)`로 한다. 시트나 메뉴가 열려 있으면 그 안의 요소만 나온다.

### 문제 신고와 개선 요청

설정 맨 아래와 일시 정지, 도착 화면에 "문제 신고"와 "개선 요청"이 있다. 누르면 새 GitHub 이슈의 주소를 만들어 기본 브라우저에서 연다. macOS는 `NSWorkspace`, iOS는 `UIApplication.open`이다. 앱이 스스로 보내는 것은 없고, 올릴지는 브라우저에서 정한다.

- 양식은 `.github/ISSUE_TEMPLATE`의 `bug.yml`(문제 신고)과 `improve.yml`(개선 요청)이다. GitHub는 기본 가지에 있는 양식만 쓴다. 개선 요청은 사진이나 영상, 촬영일, 촬영시각, 촬영장소와 방향을 묻고, 위치 정보와 시각이 든 원본을 권한다.
- 앱의 문구는 `report.json`, 주소를 만드는 코드는 `report.rs`에 있다. 주소의 칸 이름은 양식의 `id`와 같아야 하고 `the_forms_have_the_fields`가 견준다. 양식이 없을 때 보일 본문(`body`)도 함께 넣는다.
- 채우는 것: 노선, 방향, 역이나 역 사이, 시점, 운행 시계의 시각(뒤의 둘은 운행 중에만), 앱 버전. 문제 신고에는 기기 모델, 운영 체제, 음량과 소리 상태를 더한다. 알 수 없는 칸은 뺀다. 주소에 담기는 것은 설정의 안내 글(`native.note`, `native.improve.note`)에 빠짐없이 적고, 칸을 늘리면 글도 함께 고친다. 앱 버전은 설정의 "앱 정보"에도 보인다(`Interface.app`).
- 높이 440 pt 이하의 화면에서는 일시 정지와 도착의 단추를 두 개씩 나란히 놓아, 운전할 때나 승객일 때나 내리지 않고 모두 보인다.
- 공개된다는 안내는 설정에서는 단추 안에, 일시 정지 화면에서는 단추 바로 위에 있다. 설정에서 고정된 "완료"가 안내를 가린 채 누르면 먼저 단추를 다 보이게 올리고, 다시 누르면 연다.
- 이름, 기기 이름, 위치, 식별자, 파일 경로, 로그는 넣지 않는다.
- 길이: 로그인하지 않은 사람은 주소가 한 번 더 인코딩되어 로그인 화면으로 넘어간다. 그 길이가 7,318자이면 돌아올 주소가 남고, 520자의 한글로 늘린 다음 단계(약 7,900자)에서는 사라졌다(2026-12-26 실측). 그래서 인코딩한 뒤 7,000자를 넘지 않게 소리 상태부터 줄인다.
- GitHub는 올린 JPEG의 EXIF를 지우지 않는다. 공개 이슈의 사진에서 GPS가 남은 것을 2026-12-02 것까지 확인했다. HEIC는 받지 않으므로 원본은 zip으로 올리게 안내한다.

### FPS 표시와 디버그 모드

둘은 따로 켜고 따로 저장한다. FPS 표시(F3)는 초당 프레임 수만 보인다. 디버그 모드(Shift+F3, 설정의 "개발자" 칸)는 `Session.debug`의 수치 줄 뒤에 앱 버전, 노선·방향·역, 위치와 속도를 붙여 `Scene.debug`로 넘기고, 데스크톱은 왼쪽 가운데에 그린다. 계기를 숨기거나 사고 장면을 볼 때도 남는다. 수치(`Pace::lines`)는 1초마다 바뀌고, 지난 10초의 프레임 시간, 화질 단계, 발열, 메모리와 그 프레임의 그리기·삼각형 수를 적는다. iOS는 소리 상태 줄도 디버그 모드에서만 보인다.

### 앱과 주고받는 것

`Interface`는 사건(`Event`)과 운행 상태(`View`)를 받고, 바뀐 화소(`Patch`)와 앱이 할 일(`Request`)을 돌려준다.

```rust
let mut ui = Interface::new(catalog, &ground, pictures, prefs, window);
ui.event(Event::Point { phase: Phase::Down, id, x, y, touch });
for patch in ui.frame(now, clock, view.as_ref()) { pass.apply(&queue, &patch) }
for request in ui.requests.drain(..) { /* 출발, 조작, 설정 저장, 시간표 읽기 */ }
```

- 좌표와 크기는 pt, `Patch`의 사각형은 화소다. 바뀐 것이 없으면 `frame`은 빈 목록을 돌려준다.
- 운행 중 단추는 `Press`, `Tap`, `Release`로 전달한다. 제동과 가속은 누르는 동안 이어지므로 `Tap`만으로는 부족하다.
- 시간표는 `Request::Trains`를 받은 앱이 읽어 `timetable()`로 넘긴다.
- 설정은 웹과 같은 JSON 형식이다(`prefs.rs`).

### 운행과 잇기

`seoul-play`(`src/play/`)의 `Session`이 화면과 운행([port-game.md](port-game.md))을 잇는다. 창, 렌더러, 소리를 가진 쪽은 `Session`만 부른다.

1. `event`, `key`, `edit`로 입력을 넣는다. `event`가 `false`를 돌려주면 카메라 조작이다.
2. 매 프레임 `frame(scene, now, wall, glide)`을 부르고 돌려받은 `Patch`를 올린다.
3. `orders()`를 순서대로 처리한다. `Open`은 장면을 만들라는 뜻이며 다른 스레드에서 해도 된다. 끝나면 `opened(ticket, scene, now)`나 `failed(ticket)`를 부른다. `Sound`는 소리 쪽으로 그대로 넘긴다.

검색 칸의 글자는 끌기, 두 번 누르기(낱말), 세 번 누르기(전체), Shift를 누른 채 누르기, Shift·Option·Command와 방향키, Command-A로 고르고 Command-C·X·V로 복사·잘라내기·붙여넣기한다. 고른 자리의 색과 크기는 Chromium 화면과 대조한다.

취소한 뒤 늦게 완성된 장면은 `ticket`이 맞지 않아 `opened`가 `false`를 돌려주므로 버리면 된다.

`src/play/tests.rs`는 그림 없는 장면으로 시작 화면에서 출발해 문을 닫고 가속하고, 일시 정지, 노선도, 정차역, 설정, 시간표 열차, 분기, 탈선 보고, 작은 창의 레버까지 단추를 눌러 확인한다.

화면을 눈으로 볼 때는 실제 노선과 시간표로 그림을 뽑는다. 창 크기 8개마다 27개 화면을 PPM으로 저장한다. 3D 장면 자리는 단색이다. `SCREENS`로 창 하나만 고를 수 있다.

```sh
cd native/metal
SCREENS_OUTPUT=<그림 폴더> SCREENS=393x852 cargo test --release -p seoul-play -- --ignored pictures_of_the_screens
```

시험을 이미 `-p seoul-ui -p seoul-play`로 지었다면 위 명령은 꾸러미 묶음이 달라 `seoul-port`를 다시 짓는다. 그때는 시험 기록의 `Running unittests`에 나온 `seoul_play-…` 파일을 `src/play`에서 바로 실행한다. 창 크기마다 따로 돌 수 있어, 넷씩 나누면 여덟 크기가 11초쯤 걸린다.

### 낮은 창과 좁은 창

- 시작 화면의 "탑승하기"와 "직접 운전"은 판의 아래쪽에 고정되어, 내용이 넘쳐도 밀지 않고 누를 수 있다. 높이 800 pt 이하에서는 차량 카드를 한 줄로 줄여 시간표 단추도 보이게 한다.
- 고정된 줄(`Act::Foot`)이 가린 항목으로 키보드 초점이 가면 그 줄의 실제 높이만큼 더 올려 보인다.
- 시간표는 시작 화면의 출발 시각과 오늘의 요일(주말과 공휴일은 휴일)로 열린다. 목록이 새로 나오면 첫 열차가 선택되고, 마우스를 움직이거나 목록을 밀 때부터 가리킨 열차를 따른다.
- 맥에서는 운행 중에 마우스 포인터를 숨긴다. 첫 화면, 시간표, 설정, 일시 정지, 정차역, 결과, 무전 목록처럼 고르는 창이 열려 있거나 Option을 누르고 있거나 창이 앞에 있지 않으면 보인다. 정하는 곳은 `Session::pointer`, 창에 적용하는 곳은 `app/pointer.rs`이며 상태가 바뀔 때만 창에 알린다.
  - 마우스로 둘러보기는 처음부터 켜져 있고 Y로 끈다. 포인터를 창에 붙들고 마우스가 움직인 양만큼 바로 시점을 돌린다. 붙들지 못하면 숨긴 포인터의 자리가 바뀐 양으로 돌린다. 설정은 `mouseTurns`에 저장하며, 예전의 `mouseLook`은 읽지 않는다.
  - 손가락은 화면 가운데에서 1:1이다. 1포인트가 `2·tan(시야각/2)/화면 높이` 라디안이다(`View::per_point`). 감도(50~200 %)와 끌기 방향은 환경 설정에 있다.
  - 숨어 있는 동안 마우스 단추는 화면의 버튼을 누르지 않고, 누른 채 움직이면 시점이 돈다. 글쇠가 따로 없는 버튼은 제동 보조, 이전·다음 호차, 분기이며 Option이나 Tab과 Enter로 쓴다.
- 숫자판은 걷기에만 쓴다. 운전실, 객실, 걷기, 날기에서 8·2·4·6과 대각선으로 움직이고 0으로 서두르며 5로 운전석에 앉는다. 숫자판이 없으면 운전실에서 Ctrl+WASD, Ctrl+Shift, Ctrl+E다. 비상제동, 시점, 열차 위치, 무전 고르기는 위쪽 숫자 줄에만 있다.
  - 운전실의 바닥은 모형에서 잰다(`Plan::cab`). 무릎부터 눈 위까지 있는 물건을 피해 17 cm를 띄우고, 뒷벽 앞에서 멈춘다. 객실로 나가는 문은 지나갈 수 없다. 앞이 트인 무인 열차는 앞쪽 3.2 m까지다.
  - 운전실 시점의 자리, 고개, 화각은 다른 시점에 다녀와도, 운행을 이어 할 때도 남고(`Post`), 같은 차종의 새 운행에도 쓴다. 방향을 바꾸면 처음 자리다. 운전실에서 운전실을 다시 고르면 0.2초에 걸쳐 처음으로 돌아간다. 차례로 넘기는 V와 눌러서 되풀이되는 키는 치지 않는다.
- 가로로 든 휴대폰의 시간표는 운행 다이아와 열차 목록을 나란히 놓는다. 세로에서는 목록의 높이를 줄여 시트가 밀리지 않게 하고 목록만 민다.
- 자막은 다른 글자와 단추를 피할 자리가 없으면 가장 적게 가리는 자리에 놓는다.

### 웹과 대조하기

`desk-reference.mjs`와 `start-reference.mjs`가 Chromium에서 화면과 글자 좌표, 그때의 운행 값을 저장한다. 시험은 같은 값으로 네이티브 화면을 그려 비교한다.

```sh
node native/metal/scripts/desk-reference.mjs <주행 폴더>
node native/metal/scripts/start-reference.mjs <시작 폴더>            # --phones는 휴대폰 크기
cd native/metal
DESK_REFERENCE=<주행 폴더> DESK_OUTPUT=<그림 폴더> cargo test --release -p seoul-ui -- --ignored --nocapture desk::tests
START_REFERENCE=<시작 폴더> START_OUTPUT=<그림 폴더> cargo test --release -p seoul-ui -- --ignored --nocapture start::tests
```

글자 조각마다 위치가 0.06pt(2배율 데스크톱은 0.08pt) 안에서 같아야 하고, 48단계 넘게 다른 화소는 주행 화면에서 0.1%, 시작 화면에서 0.24%, 휴대폰에서 0.7%를 넘지 않아야 한다. 비교한 화면이 하나도 없으면 시험은 실패한다. `DESK_STATES=pause,1024x700`처럼 상태나 크기로 좁힌다.

휴대폰 크기에서만, 1화소 안에 같은 색이 있으면 같은 것으로 센다. 개발자 도구의 배율로 그린 기준이라 글줄이 이웃 화소로 반올림되는 일이 있다.

#### 기준을 만들 때 주의할 것

- 2배율 기준은 Chrome을 `--force-device-scale-factor=2`로 띄워 만든다. 개발자 도구의 배율은 글줄 높이와 층의 위치를 pt 단위로 반올림해, 실제 레티나 화면과 최대 1pt 다르다.
- 창 크기마다 새 페이지를 연다. 연 채로 크기나 배율을 바꾸면 `backdrop-filter`가 있는 층의 내용이 1화소까지 밀린 채 남는다.

#### 장면 위에서 대조하기

주행 화면은 장면 대신 같은 그림을 깔고, 앱이 실제로 쓰는 합성 단계(`pass.rs`)까지 거친 결과를 비교할 수 있다. 흐린 유리도 여기서 확인한다.

```sh
node native/metal/scripts/desk-reference.mjs <합성 폴더> hud-run pause --size 1440x810 --behind <그림 폴더>   # <그림 폴더>/1440x810.png
OVER_REFERENCE=<합성 폴더> OVER_BEHIND=<그림 폴더> cargo test --release -p seoul-ui -- --ignored --nocapture desk::over
```

웹의 투명한 배경에서는 흐린 패널 아래에 흐려지기 전 그림이 남아 앱보다 조금 어둡다. 장면이 있는 실제 화면에서는 생기지 않는 차이다.

### 글자와 배치의 규칙

- 글줄의 높이와 시트의 위치는 화면 화소에 맞춘다(`Tree::grid`). 터치 화면에서는 pt에 맞춘다.
- 글자는 가로로 1/4화소, 세로로 1화소에 맞춘다. CoreGraphics는 세로 위치가 1/256화소 안에서 정수이고 변환의 배율이 정확할 때만 힌팅하므로, `Surface::set_matrix`는 배율의 반올림 오차를 바로잡는다. 이 조건에서 한글과 라틴 글자의 화소가 Chromium과 같다.
- 지도와 운행 다이아의 글자 간격은 화면 배율만큼 커진다. Chromium이 물려받은 간격을 화면 화소 단위로 캔버스에 넘기기 때문이다.
- 위치와 크기는 1/64화소 단위로 자른다. 이 차이로 가장자리가 어느 화소에 놓일지가 갈린다.
- 휴대폰의 시작 화면과 시트는 WebKit과도 견준다. `node scripts/start-reference.mjs <폴더> --phones --webkit`이 이 Mac의 WebKit으로 배치한 좌표를 저장하고, `node scripts/webkit-distance.mjs <Chromium 폴더> <WebKit 폴더>`가 보이는 글줄의 거리를 잰다. 114개 화면에서 가로는 0.11pt, 세로는 97.6%가 1pt 안이며 가장 먼 것은 iPad mini 검색 목록 아래쪽의 2.65pt다. WebKit이 한글이 든 줄을 반올림하지 않아 목록의 줄마다 0.25pt씩 낮은 탓이다.
- 시간표 시트는 열차를 찾는 동안 먼저 열리고, 목록이 오면 커지면서 위로 옮겨진다. Chromium은 이때 처음 그린 그림을 온전한 화소만큼 옮길 뿐 다시 그리지 않아, 글자의 반올림이 처음 자리를 따른다. 앱은 처음 자리(`Style::began`)를 계산해 같은 자리에 그린다. 다이아와 목록은 다른 층이라 따르지 않는다. 웹에서 시트의 일부가 다시 그려진 뒤(단추에 포인터를 올리는 등)의 1화소 차이는 흉내 내지 않는다.
- 흐린 패널 안의 흐린 패널은 장면을 흐리지 않는다. 절연구간 조작판이 그렇다.
- 화면 전체를 흐리는 덮개(일시정지, 정차역 목록 등)는 장면과 그 아래 화면을 합친 그림을 흐린다. 앱은 장면과 화면을 따로 흐리므로, 아래 화면이 가린 만큼(`Shade`)을 빼고 장면을 흐려야 같은 결과가 된다. 그러지 않으면 도구 막대의 가장자리에 걸친 하늘 경계가 어긋난다.

- 단추의 배경, 테두리, 그림자, 글자색은 상태가 바뀌면 0.16초에 걸쳐 바뀐다(`core/motion.rs`). 휴대폰 레버의 손잡이는 0.12초다. 동작 줄이기 설정에서는 곧바로 바뀐다.

### 여러 스레드에서 그리기

macOS 27.0.1의 CoreGraphics는 여러 스레드가 반투명한 색을 동시에 칠하면, 컨텍스트가 서로 달라도 일부 화소에 다른 색을 넣는다. C로 쓴 작은 예제에서 8스레드가 32,000번 칠한 가운데 230번 나타났고, 불투명한 색이나 한 스레드에서는 나타나지 않았다. `Surface`는 반투명한 그리기만 잠금으로 하나씩 한다. `Surface`를 거치지 않고 CoreGraphics를 부르면 보호되지 않는다.

### 지도

도로와 노선은 창보다 사방으로 1/4씩 넓게 그려 두고 끌 때는 옮기기만 한다. 다시 그리는 일은 전용 스레드가 하며, 그동안은 먼저 그린 것을 옮기거나 늘려 보여 준다. 시험과 재생은 `Interface::patient(true)`로 새 그림을 기다리게 해 결과가 컴퓨터 속도에 좌우되지 않게 한다.

### 웹과 일부러 다르게 한 것

- "홈 화면에 추가" 단추와 도쿄 시뮬레이터 링크가 없다.
- 선택 목록은 시스템 대신 앱이 그린다. 터치 화면에서는 한 줄이 44pt다.
- 긴 목록은 보이는 행만 만든다.

# 웹 UI 실행기

시작 화면, 주행 HUD, 메뉴는 웹판의 HTML 문자열과 스타일시트를 앱 안에서 그대로 해석해 그린다. 좌표와 색을 Rust에 옮겨 적지 않으므로 `src/hud.ts`, `src/hud.css` 같은 웹 파일이 바뀌면 다음 빌드에 함께 반영된다.

## 구조

| 단계 | 파일(`native/metal/`) | 내용 |
|---|---|---|
| 문서 | `js/ui/dom.js`, `src/ui/dom.rs`, `src/ui/script.rs` | 노드는 Rust에 있고 JavaScript에는 번호를 감싼 객체만 있다. HTML 조각 해석, 속성, 폼 값 |
| 스타일 | `src/ui/css.rs`, `src/ui/style.rs` | 선택자(`:has`, `:is`, `:not`, `:lang`, 중첩 규칙), 미디어·컨테이너 질의, `var()`, `calc()`, `clamp()` |
| 배치 | `src/ui/layout.rs`, `src/ui/inline.rs` | flex·grid·블록은 taffy, 글줄과 인라인 요소는 직접 계산. `anchor()`와 sticky 포함 |
| 그리기 | `src/ui/paint.rs`, `src/ui/svg.rs` | 그리기 목록을 직전 목록과 비교해 바뀐 사각형만 다시 그린다 |
| 합성 | `src/ui/pass.rs`, `src/ui/glass.wgsl` | 장면을 흐린 유리 패널과 UI 비트맵을 sRGB 값으로 합성 |
| 입력 | `js/ui/input.js` | 적중 판정, 포인터·휠, 글자 입력과 조합 중 글자, 선택 목록 |

`Page::update()`는 필요한 만큼만 다시 계산한다. 글자만 바뀌면 배치부터, 클래스나 구조가 바뀌면 스타일부터 다시 한다.

## 캔버스

`src/canvas/`는 `CanvasRenderingContext2D`를 CoreGraphics와 CoreText로 구현한다.

- `js/canvas/context.js`가 호출을 숫자 배열에 모아 한 번에 넘기고 `context.rs`가 실행한다. 명령 번호는 두 파일이 공유한다.
- 장면 묶음(`.scn`)의 캔버스 명령은 `replay.rs`가 같은 실행기로 그린다. 렌더러는 `Replay::run(ops, pictures)` 뒤에 `context.surface.pixels()`(승산 알파) 또는 `context.read()`(비승산 알파)를 읽는다.
- 지도와 운행 다이아처럼 문서에 놓인 캔버스는 `Pen::screen`으로 그린다. 글자를 굵히지 않고, 둘러싼 화면의 글자 간격을 물려받는다.
- 지원하지 않는 명령과 속성은 조용히 넘기지 않고 오류로 돌려준다. `filter`, `letterSpacing`, 원뿔형 그라디언트가 여기에 해당한다.

### 장면 캔버스의 글자

문서에 붙지 않은 캔버스는 `-webkit-font-smoothing`의 영향을 받지 않아, UI와 다른 규칙으로 글자를 그린다. 이식 코드의 `Pen`, 장면 묶음의 `Replay`, 앱 안에서 웹 장면을 실행할 때 문서 밖에 만든 캔버스(`js/ui/dom.js`의 `Sheet`, 명령 42)가 이 규칙을 쓴다(`Surface::smooth_text`).

- CoreGraphics의 글자 굵힘을 켜고 검정으로 커버리지를 얻은 뒤, 글자색 휘도(`0.2126R+0.7152G+0.0722B`, 감마 없음)를 64로 나눈 네 단계의 곡선을 적용한다. 곡선은 같은 글자를 Chrome과 CoreGraphics에서 그려 얻은 대응표다. 248개 값에서 모순이 없었다.
- iOS의 CoreGraphics는 글자를 굵히지 않으므로 앱이 외곽선을 넓혀 채운다([iPhone과 iPad의 글자](#iphone과-ipad의-글자)).
- 굵은 면이 없는 글꼴은 외곽선을 넓혀 채운다. 폭은 크기의 1/24(9px 이하)에서 1/32(36px 이상) 사이를 보간한다. 이때는 글자 굵힘을 끄므로 곡선도 그만큼 되돌린 것을 쓴다.
- 테두리 글자(`strokeText`)도 글자마다 마스크를 만들어 같은 자리에 놓는다. 외곽선을 그대로 긋지 않는다.
- 글자 원점은 진행 방향으로 1/4화소, 수직 방향으로 1화소에 맞춘다. 90도 세운 글자는 축을 바꾸고, 그 밖의 회전은 두 방향 모두 1/4화소다. 256px보다 큰 글자는 맞추지 않고 외곽선으로 채운다.
- 낱말마다 따로 배열하므로 공백과의 자간 조정은 없다.
- `middle`·`top`·`bottom`은 줄 높이가 아니라 OS/2 표의 typo 높이를 1em으로 맞춘 값을 쓴다. 이 표가 없는 Courier는 15% 늘린 높이를 쓴다.
- `alpha:false` 캔버스는 검정에서 시작하고 `clearRect` 뒤에도 검정이다.

```sh
node native/metal/scripts/scene-dump.mjs cab-k3-oksu --engine chrome -o /tmp/k3.scn
cargo run --release --locked --target-dir target -p seoul-canvas --example canvas-replay -- /tmp/k3.scn --out /tmp/canvas
```

`canvas-replay`는 묶음에 함께 실린 Chrome 화소와 앱이 같은 명령으로 그린 화소를 비교한다. 이어지는 묶음을 차례로 주면 바뀐 명령만 이어 그린 결과도 본다. `--out`에는 차이가 큰 캔버스의 그림(Chrome, 앱, 차이)이 남고 `--all`은 전부 남긴다.

2026년 12월 19일 다섯 장면의 캔버스 221개를 비교했다. 64단계 넘게 다른 화소는 가장 큰 것이 0.02%, 16단계 넘게 다른 화소는 1.25%다. 남은 차이는 타원과 곡선 가장자리의 앤티에일리어싱이다.

### 그리기 함수의 화소 비교

그리기 명령이 웹과 같은지는 `scripts/port/canvas.mjs`로 본다. 여기서는 글자 폭을 추정식으로 재므로 실제 글꼴의 화소는 알 수 없다. 화소는 같은 사례(`scripts/port/canvas/<모듈>.mjs`)를 Chrome에서 실행해 비교한다.

```sh
node scripts/port/canvas-pixels.mjs /tmp/px maps --every 6      # Chrome의 명령, 화소, 글자 폭
cd native/metal
cargo run --release --locked -p seoul-canvas --example canvas-replay -- /tmp/px/maps-*.scn --out /tmp/px/maps
```

이식 코드는 `Pen`으로 그린다. `--features trace`로 빌드하면 같은 명령을 `Pen`으로도 그려 `Replay`와 화소가 같은지 본다. 2026년 12월 19일 192장이 모두 같았다.

게임의 캔버스는 GPU가 그린다. 장면 묶음을 만드는 기록기는 `willReadFrequently`를 청하므로 CPU가 그린다. 둘은 도형 가장자리가 다르다. CPU는 원을 성긴 다각형으로 채워 가장자리가 최대 52단계 옅고, GPU는 정확한 면적과 12단계 안에서 같다. 그래서 `canvas-pixels.mjs`는 GPU 캔버스를 기준으로 삼고, `--cpu`를 줄 때만 CPU 캔버스를 쓴다.

차량 인쇄물, LCD, 노선도는 한 번에 실행하면 Chrome의 메모리가 모자란다. `--every 14 --from 0`부터 `--from 13`까지처럼 나누어 실행한다. 인쇄물은 32묶음, LCD는 14묶음, 노선도는 6묶음이면 된다.

2026년 12월 19일 13개 모듈의 그림을 비교했다. 객실 LCD, 노선도, 운전실 화면, 차량 인쇄물은 사례 전부(3,460장)다.

| 모듈 | 장수 | 평균 차이(/255) | 64단계 넘게 다른 화소의 최대 |
|---|---|---|---|
| 객실 LCD(lcd) | 1,952 | 0.21 | 1.38% |
| 노선도(maps) | 380 | 0.55 | 0.08% |
| 운전실 화면(cab) | 944 | 0.16 | 0.03% |
| 차량 인쇄물(printing) | 138 | 0.19 | 0.40% |
| 다른 열차의 작은 운전실 화면(printing, 144×78) | 46 | 3.25 | 1.26% |
| 선로변 표지(waysideBoards) | 35 | 0.46 | 0.84% |
| 건물, 도로, 역의 표지(8개 모듈) | 92 | 0.01~1.03 | 0.06% |

남은 차이는 다음과 같다.

- 기기 크기 162~256px 글자: Skia의 GPU 쪽은 162px 글리프의 거리장을 늘려 그린다. 앱은 그 크기의 글리프를 바로 그려 테두리가 조금 다르다. 161px까지 검은 글자의 화소는 거의 같다(평균 0.01 이하). 곡선 반경 표지와 코레일 LED의 큰 글자가 여기에 해당한다. 글꼴 크기가 커도 가로로 눌러 쓴 글자는 Chrome 쪽 가장자리가 더 부드럽다. LCD에서 차이가 가장 큰 의정부경전철과 신림선의 긴 영문 역명이 그렇다. 162px부터 순수 외곽선으로 채워 보았으나 폐색 표지 12의 평균 차이가 0.98에서 1.78로 늘어 쓰지 않는다.
- 굵은 면이 없는 명조 글자(`AppleMyungjo`, 일부 식당 간판): 합성한 굵기가 1화소 안에서 다르다. 64단계 넘게 다른 화소는 간판 한 장의 0.2%다.
- 선(`stroke`): Chrome의 GPU 캔버스는 화소마다 네 점만 보고 칠해 검은 선의 가장자리 농도가 1/4, 1/2, 3/4뿐이다. 앱은 덮인 면적대로 칠한다. 선의 넓이는 2% 안에서 같고, 화소 하나가 수십 cm인 뚝섬한강공원 바닥 그림을 가까이서 볼 때만 자전거길 가장자리가 조금 다르다.
- 다른 열차의 작은 운전실 화면: 1/8로 줄여 그려 막대와 표의 줄이 1~2화소 두께다. 그 몇 줄의 농도가 다르다. 얇은 사각형을 GPU가 면적과 다르게 칠하는 것으로 추정하며 확인하지 않았다. 플레이어 열차는 8배 큰 화면을 쓴다.
- 출입문 위 작은 노선도: 64단계 넘는 차이는 거의 없으나, 가는 선과 글자 후광의 가장자리에서 화소의 약 6%가 16단계 넘게 다르다.

역명판의 `Seoul`과 `Korail`은 컴퓨터에 설치된 서울남산체와 코레일체를 쓴다. 이 글꼴이 없는 기기에서는 글자가 모두 대체 글꼴로 나오므로, 두 도구의 `--plain-fonts`로 그 조건을 따로 본다. `fallback` 모듈은 장면 60곳에서 모은 글 162개를 여섯 굵기와 네 글꼴 목록으로 그린다. 2026년 12월 20일 64단계 넘게 다른 화소는 최대 0.05%다.

```sh
node scripts/port/canvas-pixels.mjs /tmp/px fallback --plain-fonts
node native/metal/scripts/scene-dump.mjs cab-k3-oksu --engine chrome --plain-fonts -o /tmp/k3.scn
```

실제 장면에서 쓰는 캔버스는 `scene-dump.mjs --engine chrome`으로 뜬 묶음으로 한꺼번에 본다. 2026년 12월 20일 장면 20개의 캔버스 1,033장 가운데 64단계 넘게 다른 화소가 0.1%를 넘는 것은 위의 명조 간판 한 장이었다. 이 비교의 Chrome 쪽은 CPU 캔버스다.

### 그리는 시간

M2 Pro, 다른 작업의 새 시작을 막고 쟀다(1분 부하는 110에서 내려가는 중). `cargo test --release -p seoul-port --lib display_time -- --ignored --nocapture`.

| 항목 | 값 |
|---|---|
| 운전실 화면 갱신(2, 3, 7호선, 공항철도) | 중앙값 0.9~1.7 ms, 95% 1.1~2.0 ms, 최대 4.4 ms |
| 인쇄물 한 벌, 글꼴을 아는 스레드(5회 중 최소) | 19~23 ms |

글꼴 저장소는 스레드마다 따로다. 그래서 스레드에서 처음 만드는 인쇄물은 더 걸린다(`first_print_time`). 부하가 큰 상태의 CPU 시간으로 첫 벌 261~496 ms, 둘째 벌 57~128 ms였다. 늘어난 시간의 대부분은 한글이 없는 글꼴마다 CoreText에 대체 글꼴을 묻는 첫 질문이었다(한 번에 15~30 ms 이상, 편성마다 6~7번). Barlow, Inter, Helvetica, Arial의 한글 음절은 언제나 Apple SD Gothic Neo이므로 묻지 않게 했고, 첫 벌은 123~332 ms로 줄었다. 이 전제는 시험 `korean_syllables_are_drawn_with_gothic_neo`가 지킨다. 명조 바탕은 AppleMyungjo가 나오므로 전처럼 묻는다.

### iPhone과 iPad의 글자

기준은 컴퓨터의 Chrome이다. iOS에서는 CoreGraphics와 글꼴이 macOS와 달라 같은 코드로도 글자가 다르게 나왔다. 2026년 12월 20일 iOS 27.0 시뮬레이터에서 처음 대조해 다음을 맞췄다.

- **굵힘**: `CGContextSetShouldSmoothFonts`가 iOS에서는 아무 일도 하지 않아 장면의 모든 글자가 가늘었다(24px 글자의 잉크가 약 11% 적음). macOS가 넓히는 폭을 네모 글자로 재었더니 크기 36가지, 가로세로가 다른 확대, 90도 회전에서 모두 `min(0.6, 0.0116 × 크기 × √|행렬식|)` 화소였고, 글자는 그 절반만큼 위로 올라가 아래 변이 제자리에 남았다. iOS에서는 외곽선을 화소 기준으로 이만큼 넓혀 채운다(`surface.rs`의 `Look::Smooth`). macOS에서 같은 방법으로 그려 CoreGraphics와 비교하면 24px부터 잉크가 1.5%, 위치까지 본 차이가 3% 안에서 같다(`strokes_are_widened_like_those_of_macos`).
- **기호**: iOS는 `↔ ♥ ✈ ◀ ▶`에 컬러 그림을 먼저 권한다. 유니코드가 글자로 정한 기호는 애플 고딕, 히라기노, Menlo, Zapf Dingbats, Apple Symbols 순서로 찾는다. `♿`처럼 macOS에서도 컬러인 것은 그대로다.
- **굵은 한글**: iOS의 애플 고딕은 Bold까지만 있다. 800과 900은 Bold의 획을 크기의 1.0%, 2.8% 넓혀 macOS의 ExtraBold, Heavy와 잉크 양을 맞췄다. 글자 폭은 세 굵기가 같다. 모양까지 같지는 않다.
- **화살표**: 목록의 글꼴에 `← ↑ → ↓ ▶ ↵ ∙`가 없으면 macOS에서는 Lucida Grande가 그린다. iOS에는 이 글꼴이 없어 옥수역 안내판 등에 애플 고딕의 가는 화살표가 나왔다. 네모와 세모로 된 이 일곱 기호만 담은 작은 글꼴을 앱이 만들어 쓴다(`src/canvas/signs.rs`). 모서리, 폭, 줄 높이가 Lucida Grande와 같은지는 macOS의 시험이 본다.

같은 글을 두 기계에서 비교한다. 시뮬레이터는 Mac의 파일을 그대로 읽는다.

```sh
node scripts/port/canvas-pixels.mjs /tmp/px fallback --plain-fonts
cd native/metal
cargo build --release --locked --target aarch64-apple-ios-sim --target-dir target -p seoul-canvas --example canvas-replay
xcrun simctl spawn <기기> "$PWD/target/aarch64-apple-ios-sim/release/examples/canvas-replay" /tmp/px/fallback-*.scn --out /tmp/px/ios --all
```

64단계 넘게 다른 화소의 평균(%)은 다음과 같다. 글꼴은 양쪽 모두 따로 설치한 것이 없는 조건이고, 사례는 모듈마다 일부만 뽑았다.

| 사례 | 장수 | 고치기 전 iOS | 고친 iOS | macOS |
|---|---|---|---|---|
| 차량 인쇄물 | 6 | 1.04 | 0.49 | 0.04 |
| 객실 LCD | 114 | 1.32 | 0.49 | 0.005 |
| 선로변 표지 | 35 | 1.11 | 0.09 | 0.10 |
| 1호선·김포·공항철도 등의 역 표지 | 30 | 1.89 | 0.02 | 0.002 |
| 노선도 | 13 | 0.37 | 0.17 | 0.00 |
| 동쪽 강변과 공원의 표지(east) | 17 | 재지 않음 | 0.07 | 0.002 |
| 서쪽 역의 표지(west) | 20 | 재지 않음 | 0.02 | 0.00 |
| 운전실 화면(cab, 40장마다 한 장) | 24 | 재지 않음 | 0.08 | 0.001 |
| 버스 행선판(road-models) | 1 | 재지 않음 | 0.54 | 0.00 |
| 도로 표지(road-signs) | 8 | 재지 않음 | 0.07 | 0.01 |
| 건물, 거리, 재질(buildings, street-finish, materials) | 14 | 재지 않음 | 0.00 | 0.00 |

남은 차이는 글꼴에서 온다. 약 20px보다 작은 글자는 macOS만 화소 줄에 맞춰 다듬고, 800과 900의 한글은 획의 모양이 조금 다르다. 간체 한자는 히라기노 산스 GB 대신 PingFang SC로, 명조 간판의 한글은 iOS에 명조가 없어 고딕으로 나온다.

## 글꼴

- `Inter Variable`과 `Barlow Condensed`는 웹과 같은 woff2 파일을 실행 파일에 넣고 CoreText로 읽는다. `unicode-range` 밖의 글자는 다음 글꼴로 넘긴다.
- `Korail`과 `Seoul`은 웹의 `@font-face`처럼 설치된 글꼴만 찾는다. 없으면 목록의 다음 글꼴로 그린다.
- `Apple SD Gothic Neo`의 굵기는 Chromium과 같은 순서로 고른다. 400~500은 500까지 올림, 500 초과는 다음으로 굵은 면이다. ExtraBold와 Heavy는 시스템이 같은 굵기로 알려 주어 이름으로 구별한다.
- 목록의 글꼴에 없는 글자는 문자열에서 처음 빠진 글자에 시스템이 권하는 글꼴을 고르고, 같은 문자 체계의 다음 글자에도 그 글꼴을 먼저 쓴다. 그래서 `换站`은 둘 다 히라기노 산스 GB지만 `站换`의 `站`은 애플 고딕이다. 한글, 가나, 한자를 따로 기억하고 기호만 있는 낱말은 이어받지 않는다. 대신 쓰는 한글은 900에서도 ExtraBold이고, 히라기노의 굵기는 같은 굵기의 애플 고딕에서 물었을 때의 답이다(400은 W3, 500은 W4, 700은 W6, 800은 W7, GB는 500부터 W6). Chrome 158에서 문자열마다 브라우저를 새로 띄워 확인했다.
- Chrome은 이 기억을 문자열 사이에서도 남기므로, 같은 글꼴로 앞서 무엇을 그렸느냐에 따라 한자의 글꼴이 달라질 수 있다. 앱은 순서에 좌우되지 않도록 문자열 안에서만 기억한다.
- `sans-serif`는 Helvetica이고 한글은 시스템 대체 글꼴이다. Helvetica·Times·Courier의 줄 높이는 Blink처럼 15% 늘린다.
- 글자 폭은 Chromium의 `measureText()`와 0.05 px 안에서 같다(`canvas::font::tests`).

## 웹과 비교하기

같은 UI 코드를 Chromium과 앱에서 실행해 요소 상자와 화면을 비교한다. 3D 장면이 필요 없어 빠르다.

```sh
node native/metal/scripts/ui-reference.mjs <출력 폴더> [상태...] [--size 1440x810,1024x700] [--scale 2] [--touch]
```

상태 이름은 `native/metal/js/ui/states.js`에 있다. 상태마다 `<이름>.json`(모든 요소와 글줄의 좌표)과 `<이름>.png`가 생긴다. 그 폴더를 앱의 시험에 준다.

```sh
cd native/metal
UI_REFERENCE=<출력 폴더> UI_OUTPUT=<그림 폴더> cargo test --release --locked --target-dir target --features web-oracle -- --ignored --nocapture ui::reference
```

상태마다 좌표가 0.06 px 넘게 다른 요소, 크게(64단계 넘게) 다른 화소의 비율, 주행 화면의 장면 가시 비율을 출력한다. `UI_STATES=hud-stop,pause`로 좁힌다. 설치 단추와 도쿄 시뮬레이터 링크는 앱에 없으므로 세지 않는다.

장면 위에 얹은 앱 화면은 비교 도구의 `--live`로 캡처한다([harness.md](harness.md)).

## 작은 창과 터치

휴대폰·태블릿의 조작계([mobile-immersive-ui.md](../mobile-immersive-ui.md))는 `src/touch-hud.ts`와 `src/touch-hud.css`를 그대로 실행하므로 따로 옮기지 않는다. 터치 화면이면 `View::new`의 `coarse`와 `View::resize`의 안전 영역을 준다. 가시 비율은 `View::visible_share()`가 같은 기준으로 잰다. 흐린 상자는 전부 가린 것으로 센다.
