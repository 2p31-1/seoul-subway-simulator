# Metal판 음향

Metal판은 웹판의 `public/audio/rail.js`(`RailMixer`), `src/audio.ts`(`RailAudio`), `src/seoul/announcement*.ts`(방송), `src/seoul/transfer-music.ts`(환승곡)를 Rust로 옮겨 쓴다. 음색과 측정 근거는 [수도권 전철 구동음](../seoul-audio.md)과 [편성별 구동음](../traction.md)에 있고, 이 문서는 네이티브 쪽 구조와 검증 방법만 다룬다.

## 구조

| 파일(`native/metal/src/`) | 하는 일 |
|---|---|
| `audio/rail.rs`, `audio/rail/` | `RailMixer` 이식. 현장음 23구간, 문 경고음, 구동음, 이음매, 분기기, 공기압축기(`pump.rs`), 잔향, 교행, 탈선음 |
| `audio/rail/body.rs` | 차체의 저음 공진과 60 Hz 험([근거](../seoul-audio.md#차체의-저음과-보조-전원의-험)). 웹판에는 없어 웹과 견주는 시험에서는 끈다 |
| `port/around.rs`, `audio/rail/around.rs` | 열차 밖의 소리: 큰 다리, 비, 발소리, 거리, 바람, 대합실([근거](../seoul-audio.md#큰-다리-비-걸어-다니는-곳)). 웹판에 없어 `Frame`이 아닌 별도 명령 `Around`로 보내고, 웹과 견주는 기록에는 남기지 않는다 |
| `port/around/passers.rs`, `audio/rail/passer.rs` | 옆을 지나는 다른 열차: 추월하는 급행, 간선 열차, 걸을 때의 마주 오는 전동차([근거](../seoul-audio.md#옆을-지나는-열차)). `Around`에 실어 보낸다 |
| `port/around/screens.rs`, `audio/rail/screen.rs` | 걸을 때 승강장 안전문이 열차 소리를 막는다([근거](../seoul-audio.md#승강장-안전문)). 안전문의 자리는 역이 그릴 때 `Station::screens`에 남긴 것을 쓴다 |
| `audio/rail/doors.rs` | 문 소리. 차종별 방식과 경고음, 스피커와 객실의 울림([근거](../seoul-audio.md#출입문)). 48 kHz로 한 번 만들어 둔다. 웹의 문 소리는 견줌 시험용으로 `web_doors.rs`에 남겼다 |
| `port/audio.rs`의 `announce_doors` | 문이 저절로 닫히기 전에 방송과 알림음을 시작한다. 웹과 견주는 시험에서는 꺼진다 |
| `port/seoul/turnouts.rs` | 장면의 선로에서 분기기 위치를 찾는다. 500 m씩 처음 지날 때 계산해 둔다 |
| `audio/engine.rs` | 믹서, 환승곡, 방송 음성, 사용자가 지정한 모터 샘플을 섞는 출력 단계 |
| `audio/sound.rs` | `Sound`. 이식한 운행을 따라가며(`depart`, `event`, `mix`) 소리와 방송 전체를 재생하거나 파일용 표본으로 만든다 |
| `port/audio.rs` | `acoustic_frame`과 `RailAudio`. 운행 상태에서 믹서와 방송에 보낼 명령을 만든다 |
| `port/seoul/announcement_scripts.rs` | 노선·역·종별·배속별 방송 문안 |
| `port/seoul/announcement.rs` | `StationPa`. 환승곡, 한국어, 영어, 자막의 순서와 음성 실패 처리 |
| `port/seoul/transfer_music.rs` | 환승곡 두 편의 합성 |
| `audio/device.rs` | AudioToolbox 큐. 음향 스레드는 잠금을 기다리지 않고, 다 쓴 믹서는 앱 스레드가 해제한다. 장치를 다시 열어도 믹서와 재생 중이던 소리는 그대로 이어진다 |
| `audio/speech.rs`, `audio/speech/synthesizer.rs` | 방송 문장을 기기의 음성으로 메모리에 합성한다 |
| `audio/page.rs` | 비교용(시험과 기능 `web-oracle`). 웹 운행 코드가 보낸 메시지를 같은 믹서에 넣는다 |

`field.wav`와 `regions.json`은 실행 파일에 넣는다. 원본 녹음은 모두 CC0이다([출처](../../native/assets/licenses/audio.md)). 방송 문안과 환승곡은 실행 중에 Rust로 만들며, 음향을 위해 빌드 때 실행하는 웹 코드는 없다.

믹서는 웹과 같은 배정밀도와 계산 순서를 지킨다. 한 줄을 고치면 웹과 파형이 달라지므로 음색은 `rail.js`에서 먼저 고치고 같은 식을 옮긴다. 도쿄 편성은 옮기지 않았다.

## 이식한 운행과 연결

`port/game.rs`의 운행은 JavaScript 없이 소리를 낸다. 옵션 없이 여는 macOS 창, 창 없는 재생(`--native`), iOS 네이티브 화면이 이 경로를 쓴다(`sim/native.rs`).

1. `Sound::depart(&line, now)`: 출발할 때 한 번. 편성에 맞는 믹서를 만든다
2. `Sound::event(event, &sim, now)`: `Effect::Event`마다, 나온 순서대로
3. `Sound::mix(&sim, &hearing, now)`: `Effect::Mix`마다. 듣는 위치, 배속, 음량을 넘긴다. 게임은 웹처럼 1초에 20번, 그리고 일시정지·음량·시점이 바뀔 때 이것을 낸다. 믹서가 받은 값 사이를 이어 가므로 더 자주 부르면 웹과 소리가 달라진다
4. `Sound::wait(now)`: 프레임마다, 서 있을 때도. 방송의 기다림과 음성의 진행을 처리한다
5. `Sound::caption_text()`: 음성이 없을 때 화면 위쪽에 보일 글. 언어마다 한 줄. 운행 화면의 `Scene::caption`으로 보낸다
6. `Sound::leave()`: 운행이 끝날 때

`now`는 화면 시계(초)다. 방송의 기다림과 사이 간격은 웹의 타이머 대신 이 시각으로 계산하므로 창이 멈추면 함께 멈춘다. 탈선처럼 운행 계산 밖에서 일어난 사건은 다음 계산 전에 넘겨야 웹과 같은 프레임에 들린다. 환승곡은 배속이 바뀔 때 다른 스레드에서 미리 합성한다.

방송은 `writeUtterance:toBufferCallback:`으로 메모리에 합성해 믹서가 재생한다. 시작과 끝은 실제로 재생한 표본을 기준으로 알린다. 합성 결과는 주 스레드의 실행 루프로만 오므로 요청을 주 스레드로 넘겨 실행한다. `Sound`는 어느 스레드에서 만들어도 된다(iOS는 그리기 스레드에서 만든다).

음성이 늦거나 실패할 때는 이렇게 한다.

- 다음 역의 방송은 0.5초마다 목록을 확인해 한 줄씩 미리 합성한다(`StationPa::upcoming`). 문안이나 배속이 바뀌면 다시 만든다.
- 미리 만들지 못한 줄은 소리가 0.35초어치 모이면 바로 재생하고 나머지를 이어 붙인다. 나머지가 늦으면 그 자리에서 조용히 기다린다.
- 합성 중인 줄은 5초(배속으로 나눔, 문 닫힘은 2.5초)까지 기다린다. 웹은 진행 상황을 알 수 없어 시작 응답이 1.8초 없으면 자막으로 넘어간다. 앱도 합성 요청 자체가 거절되면 바로 자막을 보인다.
- 1.5초가 지나도록 소리가 하나도 없거나 결과가 비었으면 `speakUtterance:`로 시스템이 그 줄을 직접 재생한다. 두 줄 연속 그러면 다음 줄부터 바로 직접 재생하고, 메모리 합성이 한 번이라도 되면 되돌아간다. 창 없는 실행과 녹음에서는 이 경로를 쓰지 않는다.
- 끝을 알리는 빈 버퍼가 오지 않는 음성이 있다. 소리가 온 뒤 2.5초 동안 더 오지 않으면 끝난 것으로 본다. 아무것도 오지 않는 합성기는 12초 뒤 버리고 새로 만든다.

기기의 음성 목록은 다른 스레드에서 읽고, 비었거나 한국어·영어가 빠졌으면 0, 2, 5, 10, 20, 40, 60, 120초 간격으로 다시 읽는다. 처음 찾은 두 음성은 한 번 써서 미리 불러 둔다. 프로세스의 첫 합성은 1초쯤, 이후는 문장마다 0.05~0.3초였다(Mac에서 측정, iPhone에서는 재지 않음). 목록을 읽는 시간은 macOS에서 0.1초 남짓이지만, iOS 시뮬레이터는 켠 직후의 첫 조회가 세 번에 6분 이상, 4분 35초, 5.8초였고 그 뒤에는 0.11~0.14초였다. 그래서 출발은 목록을 기다리지 않는다. 목록이 없는 동안에는 문장마다 잠깐 기다린 뒤 자막을 보이고, 목록이 오면 그때부터 말한다. 파일로 녹음할 때만 목록을 기다린다.

장치가 살아 있는지는 `IsRunning`이 아니라 표본을 가져가는 콜백이 오는지로 판단한다(`audio/device/watch.rs`). 콜백이 끊기면 먼저 다시 시작하고, 그래도 없으면 큐를 새로 연다. iOS에서는 앱이 화면을 떠나거나 통화가 오면 큐를 반납하고 돌아올 때 새로 연다. 믹서는 큐가 아니라 `Queue`의 상태에 있으므로 운행과 방송은 이어진다. 장치가 없는 동안의 명령은 보낸 순서대로 적용한다. `AudioQueueStop`과 `AudioQueueDispose`는 즉시 멈추게 해도 실행 중인 콜백을 기다리지 않는다(내보내기 모드에서 확인). 그래서 큐를 닫을 때는 콜백이 엔진과 버퍼를 다 쓸 때까지 먼저 기다린다.

iOS의 오디오 세션은 `AudioSession.swift`가 켜고 끈다. 시스템은 앱을 정지시킨 뒤의 중단을 통화처럼 알리면서 끝났다는 알림은 보내지 않을 수 있다. 그래서 화면으로 돌아온 지 3초 안에 온 중단이나 통화가 아닌 이유의 중단은 세션을 한 번 요청해 보고, 거절될 때만 통화로 본다. 세션을 켜지 못하면 0.5초부터 8초까지 간격을 늘리며 다시 요청한다. 사용자가 '계속 운행'을 누를 때도 다시 요청한다.

## 웹 코드와 비교

기능 `web-oracle`로 빌드하면 웹의 `RailAudio`와 `StationPA`를 앱 안에서 그대로 실행하고(`--live`), 그것이 보내는 메시지를 같은 믹서에 넣는다. 배포본에는 없다.

1. `Page::sounds()`: 지난 호출 뒤의 메시지와 환승곡 표본
2. `Sound::play()`: 믹서, 환승곡, 음성에 전달
3. `Sound::replies()`: 페이지에 돌려줄 호출. 음성 목록(`game.setVoices`)과 발화 진행(`game.spoken`)

iOS 앱의 이전 화면(`-SceneWeb 1`)은 WKWebView에서 웹 페이지를 실행하므로 소리와 방송도 웹 코드가 직접 낸다. 기본 화면은 위의 Rust 경로를 쓴다. 앱 전용 주소(`seoul://`)에서 AudioWorklet, `field.wav`, 음성 목록을 쓸 수 있는 것을 macOS의 WebKit으로 확인했다.

이전에 따로 만든 Metal 장면과 그 소리 추정 코드는 지웠다.

## 검증

```sh
cd native/metal
cargo test --release --locked --target-dir target audio -- --nocapture
cargo test --release --locked --target-dir target --features web-oracle audio   # 앱 안의 웹 운행까지
```

이식한 모듈은 [Rust 이식](rust-port.md)의 대조 시험을 쓴다. 허용오차 없이 모든 값과 글자가 같아야 한다.

| 사례 파일(`scripts/port/cases/`) | 비교하는 것 |
|---|---|
| `seoul/announcement_scripts.mjs` | 38개 계통 양방향의 모든 역. 종별, 열차 번호, 건너뛰는 정차역, 도중 종착, 1·2·4배속 |
| `seoul/transfer_music.mjs` | 두 편의 좌우 표본 전체, 배속 4가지 |
| `seoul/turnouts.mjs` | 34개 계통 양방향의 분기기 위치, 방향, 번수. 지도에서 온 측선까지 든 목록은 `scene/seoul-land-line.mjs`에서 비교한다 |
| `audio.mjs` | 운행 14개에서 믹서로 가는 프레임과 사건, 환승곡, 발화, 자막의 순서와 시각. 음성 없음·늦은 음성·실패한 음성·일시정지·음량·탈선 3가지 포함 |

iOS 시뮬레이터에서 녹음한 3호선 잠원 출발 150초는 음성이 나오는 구간을 빼면 macOS에서 녹음한 것과 16비트 표본까지 같았고, 운행 사건의 시각도 모두 같았다. 음성은 iOS의 것이어서 길이가 최대 0.4초 다르다.

`audio::sound::ride_tests`는 이식한 운행, 음향 입력, 믹서를 모두 이은 출력을 웹의 운행과 믹서가 낸 파형과 비교한다.

`audio::device::tests`는 앱이 쓰는 AudioQueue를 AudioToolbox의 내보내기 모드(`AudioQueueSetOfflineRenderFormat`)로 돌린다. 큐의 형식과 콜백은 실제 재생과 같고 결과는 메모리로만 나온다. 10초 동안 표본이 빠지거나 겹치지 않는지, 콜백이 도는 중에 큐를 없애고 새로 열어도 소리가 이어지는지 확인한다. 콜백이 늦으면 큐가 무음을 채우는데 이것은 기계의 부하에 달렸으므로 무음은 빼고 비교하고, 엔진의 잠금에 막혀 낸 무음은 0이어야 한다. 하드웨어의 시각에 맞춰 도는 실제 재생을 대신하지는 않는다.

`scripts/audio-parity.mjs`가 웹의 `Simulation`과 `RailMixer`를 실행해 명령과 출력 표본을 저장하고, 시험이 같은 명령을 Rust 믹서에 넣어 표본과 대역별 크기를 비교한다. 장치는 열지 않는다. `AUDIO_WAV_DIR=폴더`를 주면 양쪽 결과를 WAV로 남긴다.

`web-oracle` 기능의 `audio::sound::tests`는 앱 안 웹 게임의 운행 코드로 옥수에서 문 닫힘, 출발, 시점 전환, 2배속, 일시정지, 제동을 진행하고, 그때 나온 메시지를 웹 믹서에도 넣어 비교한다(`audio-parity.mjs --replay`).

`scripts/sound-parity.mjs`는 같은 조작 파일(`scripts/play/sound/`)을 웹 게임(`--live`)과 이식한 앱(`--native`)에서 재생하고, 믹서와 음성에 보낸 명령을 프레임마다 비교한다. 게임의 입력 처리부터 방송 문장, 환승곡 표본, 합성된 음성 표본까지 포함한다. `--sound 파일.txt`가 그 명령을 글로 남긴다. 1/60초로 재생하면 시계의 절댓값에 따라 반올림이 달라 부저가 한 단계 먼저 끝나기도 하므로, 이진수로 정확한 1/64초(`--hz 64`)를 쓴다. 조작 파일은 9개다: 직접 운전과 시점 전환, 과속 탈선, 승객 모드, 4배속, 급행 7분, 종착역, 운행 중 재출발, 노선을 바꿔 다시 타기, 분기기와 압축기.

앱은 실제 승무원처럼 문이 닫히기 전에 방송하고 일부 노선에서는 알림음을 먼저 낸다. 웹은 문이 닫히는 동안 빠르게 말한다. 의도한 차이이므로 이 도구는 문 닫힘 방송(문장으로 고른다)과 그 음성 표본, `chime`만 비교에서 뺀다. 빠진 방송의 문장과 순서는 웹과 같아야 하고, 다른 음성은 전처럼 시각까지 비교한다. 방송이 문보다 얼마나 앞서는지는 `port/audio.rs`의 `doors_are_announced_before_they_close`, 경고음과 문짝의 시각은 `audio/rail/doors.rs`의 `warnings_keep_the_measured_time`과 `air_blows_for_as_long_as_the_leaves_move`가 확인한다. `--kept`는 결과 폴더의 녹음만 다시 비교하므로 앱과 wasm이 필요 없다.

녹음은 128표본 묶음 단위로 진행되고 1/64초는 묶음의 정수배가 아니다. 그래서 한국어 문장의 끝이 프레임 경계에 걸리면 녹음을 시작한 시점에 따라 다음 영어 문장이 한 프레임(1/64초) 어긋날 수 있다. 같은 문장이 한 프레임 안에서 어긋난 것은 다른 프레임으로 세지 않고 따로 출력한다.

`--live`의 웹 코드는 JavaScriptCore에서 돌고, 앱의 수학 함수는 Chrome과 같다. 두 엔진의 삼각 함수와 `Math.hypot`이 끝자리에서 달라 완화곡선의 곡률이 마지막 한 비트 다르고, 자동 제동에서 이 차이가 수백만분의 1까지 커진다. 그래서 비교할 때는 웹 쪽의 `Math`를 Chrome과 같은 `seoul_math.wasm`과 V8의 `hypot` 식으로 바꾼다.

```sh
cargo build --release --locked --target-dir target --features web-oracle
codesign -f -s - --entitlements jit.entitlements target/release/seoul-metal   # 웹 쪽이 빨라짐
cargo build -p seoul-math --release --target wasm32-unknown-unknown --target-dir target
node scripts/sound-parity.mjs <결과 폴더>
```

`--ride-sound`는 이식한 운행만으로 자동 운전하며 실제 음성까지 든 WAV를 만든다. 장치도 JavaScript도 쓰지 않는다.

```sh
target/release/seoul-metal --ride-sound K3 1 잠원 150 소리.wav   # 노선 방향 역 초 파일
```

끝나면 방송할 줄, 소리가 시작된 줄, 끝난 줄, 실패한 줄의 수를 적는다. `--live`는 실제 시계로 달리며 음성을 기다리지 않아 앱과 조건이 같다. `--slow 3`은 모든 합성이 3초 늦게 나오는 것처럼 한다. 큰 값을 주면 응답이 없는 경우가 된다. `--old-chime`은 이전 환승곡을 쓴다.

같은 명령을 iOS 시뮬레이터 안에서도 실행할 수 있다. 앱 없이 iOS의 음성 합성과 믹서를 확인하며 장치는 열지 않는다. 음향 단위 시험도 같은 방법으로 돌린다(`cargo test --lib --no-run`이 알려 주는 파일).

```sh
cargo build --release --locked --target-dir target --target aarch64-apple-ios-sim --bin seoul-metal
export SIMCTL_CHILD_SEOUL_MUTE=1 SIMCTL_CHILD_SEOUL_DATA=$PWD/../../native/assets/data
xcrun simctl spawn <기기> $PWD/target/aarch64-apple-ios-sim/release/seoul-metal --ride-sound K3 1 잠원 150 /절대/경로/소리.wav
```

창 없는 재생에 `--sound`를 주면 들리는 소리 전체를 WAV로 저장한다. 장치는 열지 않는다.

```sh
target/release/seoul-metal --native --mute --play 운행.txt --sound 소리.wav
node scripts/check-announcement.mjs 소리.wav   # 앱 안의 웹 게임에서 실제 음성의 순서, 간격, 크기(web-oracle 빌드)
```

방송 속도는 웹의 `rate`를 실제 속도 배율로 보고 환산한다. `AVSpeechUtterance.rate`는 배율에 비례하지 않아 유나와 Samantha를 파일로 합성해 잰 길이로 맞췄다.

| AVSpeechUtterance.rate | 0.5 | 0.505 | 0.515 | 0.54 | 0.61 | 0.75 |
|---|---|---|---|---|---|---|
| 측정한 속도 배율 | 1 | 1.04 | 1.08 | 1.23 | 1.59 | 2.49 |

음성이 없거나 합성이 실패하면 웹과 같은 자막을 앱 화면 위쪽에 보여 준다. `desk-reference.mjs`의 `hud-caption`, `hud-caption-ride`가 Chromium에서 같은 글을 띄운 화면을 만들고, `desk::tests`가 글자 위치를 비교한다.

믹서가 쓰는 시간은 3호선 주행 60초에서 한 코어의 0.49%였다(Apple Silicon, `mixer_cost` 시험). 1/60초 분량을 만드는 데 가장 오래 걸린 경우가 0.83 ms다.

## 남은 차이

- 실제 장치로 나가는 소리와 장시간 재생은 macOS와 iOS 모두 확인하지 않았다. 검증은 파일과 메모리에서 했다.
- 방송 목소리는 기기에 설치된 음성을 쓴다. 브라우저가 고르는 음성과 다를 수 있다.
