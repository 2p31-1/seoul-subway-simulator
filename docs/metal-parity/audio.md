# Metal판 음향

Metal판은 웹판의 `public/audio/rail.js`(`RailMixer`)를 Rust로 옮긴 믹서를 쓴다. 음색과 측정 근거는 [수도권 전철 구동음](../seoul-audio.md)과 [편성별 구동음](../traction.md)에 있고, 이 문서는 네이티브 쪽 구조와 검증 방법만 다룬다.

## 구조

| 파일(`native/metal/src/`) | 하는 일 |
|---|---|
| `audio/rail.rs`, `audio/rail/` | `RailMixer` 이식. 현장음 23구간, 문 경고음, 구동음, 이음매, 잔향, 교행, 탈선음 |
| `audio/engine.rs` | 믹서, 환승곡, 방송 음성, 사용자가 지정한 모터 샘플을 섞는 출력 단계 |
| `audio/web.rs` | `Sound`. 웹 운행 코드가 보낸 소리·방송 메시지 전체를 재생하거나 파일용 표본으로 만든다 |
| `audio/device.rs` | AudioToolbox 큐. 음향 스레드는 잠금을 기다리지 않고, 다 쓴 믹서는 앱 스레드가 해제한다 |
| `audio/drive.rs` | (웹 운행 코드가 없을 때) 네이티브 운행 상태를 웹의 `acousticFrame`과 사건으로 바꾼다 |
| `announcement.rs`, `announcement/speech.rs` | 방송 음성 합성. 문안 선택은 웹 운행 코드가 없을 때만 쓴다 |

`field.wav`와 `regions.json`은 실행 파일에 넣는다. 원본 녹음은 모두 CC0이다([출처](../../public/licenses/audio.md)). 방송 문안, 차량 번호, 환승곡 두 편은 `scripts/announcement.mjs`가 빌드 때 웹 모듈을 실행해 만든다.

믹서는 웹과 같은 배정밀도와 계산 순서를 지킨다. 한 줄을 고치면 웹과 파형이 달라지므로 음색은 `rail.js`에서 먼저 고치고 같은 식을 옮긴다. 도쿄 편성은 옮기지 않았다.

## 웹 운행 코드와 연결

macOS 창은 웹의 `RailAudio`와 `StationPA`를 앱 안에서 그대로 실행하고, 그것이 보내는 메시지를 `Sound`에 넘긴다. 배속, 일시정지, 시점, 객차, 교행, 탈선, 문 동작 시간, 방송 순서는 모두 웹 코드가 정한다.

1. `Page::sounds()`: 지난 호출 뒤의 메시지와 환승곡 표본
2. `Sound::play()`: 믹서, 환승곡, 음성에 전달
3. `Sound::replies()`: 페이지에 돌려줄 호출. 음성 목록(`game.setVoices`)과 발화 진행(`game.spoken`)
4. `Sound::hold()`: 페이지가 멈춘 동안(기존 메뉴 화면, 가려진 창) 소리도 제자리에 멈춤

방송은 `writeUtterance:toBufferCallback:`으로 메모리에 합성해 믹서가 재생한다. 시작과 끝은 실제로 재생한 표본을 기준으로 알린다. 합성 결과는 주 스레드의 실행 루프로만 오므로 `Sound`는 주 스레드에서 만든다. 프로세스의 첫 합성은 1초쯤 걸려(측정값) 시작할 때 한국어·영어 음성을 미리 불러 둔다. 이후에는 문장마다 0.05~0.3초다.

iOS 앱의 기본 화면은 WKWebView에서 웹 페이지를 실행하므로 소리와 방송도 웹 코드가 직접 낸다. 앱 전용 주소(`seoul://`)에서 AudioWorklet, `field.wav`, 음성 목록을 쓸 수 있는 것을 macOS의 WebKit으로 확인했다.

웹 운행 코드 없이 시작한 macOS 창(`--speed`, `--ato`, `--offset`)과 iOS의 이전 네이티브 화면(`-SceneWeb 0`)은 `audio/drive.rs`가 네이티브 운행을 해석한다. 네이티브 운행은 문을 한 번에 닫으므로 웹의 문 동작 3.6초를 음향 시계로 진행한다. 닫힘 명령 0.92초 뒤 경고음, 3.6초 뒤 출발 부저가 난다. 그 전에 출발하면 부저를 취소한다.

## 검증

```sh
cd native/metal
cargo test --release --locked --target-dir target audio -- --nocapture
```

`scripts/audio-parity.mjs`가 웹의 `Simulation`과 `RailMixer`를 실행해 명령과 출력 표본을 저장하고, 시험이 같은 명령을 Rust 믹서에 넣어 표본과 대역별 크기를 비교한다. 장치는 열지 않는다. `AUDIO_WAV_DIR=폴더`를 주면 양쪽 결과를 WAV로 남긴다.

`audio::web` 시험은 앱의 운행 코드로 옥수에서 문 닫힘, 출발, 시점 전환, 2배속, 일시정지, 제동을 진행하고, 그때 나온 메시지를 웹 믹서에도 넣어 비교한다(`audio-parity.mjs --replay`).

창 없는 재생에 `--sound`를 주면 들리는 소리 전체를 WAV로 저장한다. 장치는 열지 않는다.

```sh
target/release/seoul-metal --live --play 운행.txt --sound 소리.wav
node scripts/check-announcement.mjs 소리.wav   # 실제 음성의 순서, 간격, 크기
```

방송 속도는 웹의 `rate`를 실제 속도 배율로 보고 환산한다. `AVSpeechUtterance.rate`는 배율에 비례하지 않아 유나와 Samantha를 파일로 합성해 잰 길이로 맞췄다.

| AVSpeechUtterance.rate | 0.5 | 0.505 | 0.515 | 0.54 | 0.61 | 0.75 |
|---|---|---|---|---|---|---|
| 측정한 속도 배율 | 1 | 1.04 | 1.08 | 1.23 | 1.59 | 2.49 |

음성이 없거나 합성이 실패하면 웹과 같은 자막을 앱 화면 위쪽에 보여 준다.

믹서가 쓰는 시간은 3호선 주행 60초에서 한 코어의 0.49%였다(Apple Silicon, `mixer_cost` 시험). 1/60초 분량을 만드는 데 가장 오래 걸린 경우가 0.83 ms다.

## 남은 차이

- `audio/drive.rs`를 쓰는 화면은 네이티브 운행의 상태로 소리를 정하므로 배속, 교행, 탈선음이 없고 문 동작 시간이 다르다.
- 실제 장치로 나가는 소리와 장시간 재생은 macOS와 iOS 모두 확인하지 않았다. 검증은 파일과 메모리에서 했다.
- 방송 목소리는 기기에 설치된 음성을 쓴다. 브라우저가 고르는 음성과 다를 수 있다.
