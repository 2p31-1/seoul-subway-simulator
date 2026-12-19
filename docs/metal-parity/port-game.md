# 운전과 조작의 이식

웹의 `src/simulation.ts`, `src/game.ts`, `src/seoul/main.ts`의 출발 부분을 화면 요소 없이 옮긴 것이다. 파일은 `native/metal/src/port/`(크레이트 `seoul-port`)에 있다.

| Rust | 웹 | 내용 |
|---|---|---|
| `simulation.rs` | `simulation.ts` | 주행, 문, 노치, 역전기, ATO, 정차 판정, 탈선 |
| `seoul/driving_keys.rs` | `seoul/driving-keys.ts` | 한 손잡이·두 손잡이의 노치 이동, 누르고 있을 때의 반복 |
| `game.rs` | `game.ts` | 키·단추·포인터, 일시정지와 결과 화면, 시점 전환, 설정 반영 |
| `scene/world/controls.rs` | | `Game`이 부르는 장면을 `RailWorld`에 연결 |
| `session.rs` | `seoul/main.ts`의 `play` | 노선 선택에서 운행 만들기, 분기, 재시작, 회차 |

## 한 프레임

1. 창이 시각을 `Game::tick(scene, now)`으로 알리고 입력 함수(`key`, `act`, `press_notch`, `set_handle` 등)를 부른다.
2. `Game::frame(scene, now)`이 시점을 움직이고, 밀린 시간을 모두 적분하고, 장면을 그리게 한다.
3. `Game::effects()`에서 계기 갱신, 알림, 소리, 메뉴 요청을 순서대로 꺼내 처리한다.

`now`는 뒤로 가지 않는 ms 시계다. 한 프레임이 2초를 넘으면 일시정지한다. 웹의 타이머와 같이 누른 노치는 310 ms 뒤부터 135 ms마다 반복하며, 멈춘 동안 밀린 반복은 한 번만 실행한다.

사건(`EventName`)은 콜백 대신 `Simulation::events`에 발생 시각과 함께 쌓인다. `Game`이 이를 읽어 노치 반복을 끊고 탈선 시점으로 바꾼 뒤 `Effect::Event`로 내보낸다. 역은 `Course::stations`의 위치로 가리키며, 계기와 주변 열차는 `Simulation::state()`를 읽는다.

도쿄판의 실시간 열차 추적 단추와 정차 위치 복귀는 `Game`에서 뺐다. 서울판에서는 나타나지 않는다. `Simulation`에는 두 규칙이 모두 있다.

## 대조

| 사례 파일 | 방법 |
|---|---|
| `scripts/port/cases/simulation.mjs` | 43개 운행. 사람처럼 모는 조작, 무작위 조작, 과속, 완충기, 절연구간 정지와 구원, 후진, 절연구간을 넘긴 뒤의 전환. 틱마다 값 64개와 사건, 정차 기록을 비교 |
| `scripts/port/cases/game.mjs` | 웹의 `Game`을 기록만 하는 장면·계기판·소리 위에서 움직인다. 18개 운행의 키·단추·포인터·설정 변경·긴 멈춤에 대해 장면 호출과 요청의 순서와 값을 비교. 노치 이동은 모든 조합 |
| `scripts/port/cases/session.mjs` | 38개 계통의 모든 역·방향에서 고를 수 있는 분기(2,084개 질문, 분기 537개). 34개 운행에서 다음 역까지 달려 분기하고 다시 시작하거나 되돌아가며 이어지는 100구간의 값 64개와 목적지, 정차 수를 비교. 웹의 `play`는 화면에 묶여 있어 그 안의 순서를 사례 파일이 그대로 밟는다 |

모두 비트까지 같다.

```sh
cd native/metal && cargo test -p seoul-port --lib -- simulation:: game:: session::
```

## 앱

옵션 없이 열면 JavaScript 없이 도는 창이 뜬다. `--route`, `--station`, `--direction`, `--time`, `--view`, `--mute`는 시작 조건이고, 개발용 옵션은 `--native` 뒤에 쓴다. 웹 코드를 실행하는 창(`--live`)은 비교용이며 `web-oracle` 기능을 켠 빌드에만 있다.

| 파일 | 내용 |
|---|---|
| `src/sim/native.rs` | 창과 무관한 부분. 화면과 운행(`seoul-play`), 장면(`RailWorld`), 렌더러, 소리를 묶고 카메라 조작을 처리한다. iOS도 이것을 쓴다 |
| `src/app/native.rs` | macOS 창과 화면 밖 재생 |
| `src/app/still.rs` | `--capture`. 옵션을 포즈로 바꾸어 한 장 저장 |
| `src/cli.rs` | 명령줄. 창의 시작 조건 |
| `src/app/screen.rs` | 장면 위에 화면 UI를 합성하고 파일로 저장. `--live`와 함께 쓴다 |

장면은 별도 스레드에서 연다. 그동안 렌더러를 그 스레드에 빌려 주므로 창은 로딩 화면만 그린다. 첫 프레임까지 그려 셰이더와 사진을 준비한 뒤 운행을 시작한다. 여는 중에 취소하거나 다른 운행을 고르면 끝난 장면을 버리고 마지막에 고른 것을 연다.

```sh
seoul-metal --native --mute --play scripts/play/native/driving.txt [--size 1440x810] [--depart "K3 1 옥수 drive"]
```

재생은 60분의 1초씩 진행하며 명령은 `src/app/native.rs`의 `replay`에 적혀 있다. `expect`가 틀리거나 장면을 열지 못하면 실패로 끝난다.

### 웹 코드와 화면 비교

```sh
cargo build --release --features web-oracle --target-dir target   # --live는 이 기능을 켠 빌드에만 있다
python3 scripts/play/compare.py <결과 폴더> [oksu jayang yongsan gangnam]
```

`--live`(웹 코드)와 `--native`에 같은 조작을 넣고 같은 순간의 화면을 비교한다. 단계마다 위치·경과 시간·속도·노치도 견준다. 60 Hz에서는 문 3.6초와 부저 0.8초의 끝이 프레임과 정확히 겹쳐, 부동소수 합의 끝자리에 따라 한 프레임 갈린다. 그래서 간격이 이진수로 정확한 64 Hz(`--hz 64`)로 돌린다.

### 마우스와 트랙패드

`src/app/mouse.rs`가 macOS의 입력을 브라우저가 페이지에 주는 것처럼 바꾼다. 창과 재생이 같은 코드를 쓴다.

- 어느 단추로든 끌면 시점이 돌고 시작 화면의 지도가 움직인다. 누르기는 왼쪽 단추뿐이다.
- 두 손가락 확대는 Chrome처럼 `-100·ln(배율)`의 휠이 된다. 목록은 밀지 않는다.
- 칸이 있는 휠은 한 칸이 40이다. Chromium 소스의 상수이며, 브라우저에서 직접 재지는 않았다.
- 조작판 단추 위에서는 휠과 끌기가 카메라로 가지 않고, 마우스 따라보기는 가운데로 돌아온다.

```sh
node scripts/parity/pointer.mjs <결과 폴더> [--size 1440x810]
```

Chrome과 앱에 같은 입력을 넣고 다섯 시점의 70개 사례에서 회전, 화각, 시선, 비행 값을 비교한다. 포인터 밑이 조작판인지도 12pt 간격으로 본다. 1440x810, 820x560, 640x400에서 값은 모두 같다(확대 동작은 Chrome이 f32로 나누어 보내므로 3e-6까지 허용). 포인터 밑은 각각 8,040칸 중 23칸, 3,196칸 중 5칸, 1,749칸 중 6칸이 다르며, 모두 단추 가장자리 1pt 안이나 둥근 모서리다.

### 키보드

키는 `Session::press`(`src/play/lib.rs`)가 W3C 이름으로 받아 화면과 운행에 나눠 준다. macOS 창과 재생은 `src/app/keyboard.rs`, iOS는 `host/ios_play.rs`가 부른다.

- Tab과 Shift+Tab으로 단추를 옮겨 다니고 Enter로 누른다. 운전 중에도 된다. Space는 운행 화면에서는 문의 것이고, 시작 화면과 시트에서만 단추를 누른다.
- 시트를 열면 닫기 단추가, 닫으면 시트를 연 단추가 초점을 갖는다. 운행 화면의 단추는 누르고 나면 초점을 놓고, 다음 Tab은 그 자리에서 이어 간다. 초점이 있던 단추가 없어져도 그 자리에서 이어 간다.
- 시각 입력란은 오전·오후, 시, 분을 차례로 지난다. 음량은 화살표로 1%, Page Up·Down으로 10%씩 바뀐다.

```sh
node scripts/parity/keys.mjs <결과 폴더> [--steps 400] [--seed 1] [--size 1440x810] [--trip "K3 1 옥수"] [--menu]
```

Chrome에서 무작위로 고른 키를 앱의 재생에도 똑같이 넣고, 단계마다 운행·시점·설정·시트·초점의 값을 비교한다. `run`이라고 적힌 단계에서만 운행 시간이 1초 흐른다. `--menu`는 시작 화면과 시트에서 돈다.

따라 하지 않은 것: 마지막 단추 다음에 브라우저 자신으로 나가는 한 칸, 시각 입력란의 달력 단추, 정차역 목록 자체에 서는 초점(웹에서도 화살표가 듣지 않는다), 웹에만 있는 도쿄판 링크. 검색 결과는 보이는 곳 둘레만 만들므로 닫기 단추에서 Shift+Tab으로 거꾸로 가면 맨 끝 역이 아니라 만들어 둔 마지막 역으로 간다.

### 미리 만드는 셰이더

주행 중 처음 나온 셰이더는 다른 스레드에서 만들고, 그동안 그 물체만 그리지 않는다. 그런 일이 드물도록 `src/render/web/warm.json`의 셰이더를 시작 화면에서 미리 만든다. 장면이나 재질이 바뀌면 다시 모은다.

```sh
seoul-metal --native --mute --size 640x360 --collect src/render/web/warm.json --play scripts/play/native/warm.txt
```

### 메모리

역 표지와 인쇄물은 캔버스로 그린 뒤 GPU에 올린다. 올린 화소는 다시 읽을 일이 없으므로 렌더러가 놓게 한다(`Drawing::uploaded`). 광고와 신호기 렌즈처럼 여러 텍스처가 나눠 쓰는 그림(`Texture::copy`)만 남긴다. 화소를 놓은 그림은 다시 올릴 수 없어, 쓰는 곳이 잠시 없어도 원본이 사라질 때까지 GPU 텍스처를 지우지 않는다.

같은 노선을 여섯 번 오가며 잰 앱의 힙(`scripts/play/native/memory.txt`, 1280x720, 쓰는 중인 양):

| | 3호선 옥수 | 7호선 자양 |
|---|---|---|
| 화소를 쥐고 있을 때 | 456~468 MB | 477~489 MB |
| 놓은 뒤 | 328~353 MB | 323~345 MB |

macOS 27의 malloc은 놓은 큰 블록을 500 MB 넘게 쥐고 있으며 `malloc_zone_pressure_relief`로도 돌려주지 않는다. 시스템은 이것도 앱의 메모리로 센다. 그래서 512 KB 이상의 블록은 `src/pages.rs`가 시스템에서 바로 받고 바로 돌려준다. 시스템이 세는 전체 점유:

| | 첫 번째 | 여섯 번째 |
|---|---|---|
| malloc만 쓸 때 | 1.6~1.8 GB | 1.7~2.1 GB |
| 큰 블록을 직접 받을 때 | 1.2~1.4 GB | 1.4 GB |

옥수에서 44초를 달리는 동안의 실행 명령어는 1.7% 늘었다(99.1 → 100.8 G, 각 3회 평균). 프레임 시간의 차이는 다른 작업의 부하에 묻혀 판정하지 못했다. 남은 점유의 대부분은 그래픽 자원이다.
