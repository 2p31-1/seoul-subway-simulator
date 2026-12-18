# Metal판 음향

Metal판은 웹판의 `public/audio/rail.js`(`RailMixer`)를 Rust로 옮긴 믹서를 쓴다. 음색과 측정 근거는 [수도권 전철 구동음](../seoul-audio.md)과 [편성별 구동음](../traction.md)에 있고, 이 문서는 네이티브 쪽 구조와 검증 방법만 다룬다.

## 구조

| 파일(`native/metal/src/`) | 하는 일 |
|---|---|
| `audio/rail.rs`, `audio/rail/` | `RailMixer` 이식. 현장음 23구간, 문 경고음, 구동음, 이음매, 잔향, 교행, 탈선음 |
| `audio/engine.rs` | 믹서, 환승곡, 사용자가 지정한 모터 샘플을 섞는 출력 단계 |
| `audio/device.rs` | AudioToolbox 큐. 음향 스레드는 잠금을 기다리지 않고, 다 쓴 믹서는 앱 스레드가 해제한다 |
| `audio/drive.rs` | 네이티브 운행 상태를 웹의 `acousticFrame`과 사건으로 바꾼다 |
| `announcement.rs`, `announcement/speech.rs` | 방송 문안 선택과 AVSpeechSynthesizer 재생 |

`field.wav`와 `regions.json`은 실행 파일에 넣는다. 원본 녹음은 모두 CC0이다([출처](../../public/licenses/audio.md)). 방송 문안, 차량 번호, 환승곡 두 편은 `scripts/announcement.mjs`가 빌드 때 웹 모듈을 실행해 만든다.

믹서는 웹과 같은 배정밀도와 계산 순서를 지킨다. 한 줄을 고치면 웹과 파형이 달라지므로 음색은 `rail.js`에서 먼저 고치고 같은 식을 옮긴다. 도쿄 편성은 옮기지 않았다.

## 웹 운행 코드와 연결

웹의 `RailAudio`와 `StationPA`가 보내는 메시지를 그대로 받는다.

- `Audio::message`: `open`, `frame`, `event`, `dispose`, `music-volume`, `music-stop`
- `Audio::music`: 환승곡 버퍼
- `Speech::message`: `speak`, `silence`. `Speech::voices`는 음성 목록, `Speech::poll`은 `start`·`end`·`error`를 돌려준다.

연결 전까지는 `audio/drive.rs`가 네이티브 운행을 해석한다. 네이티브 운행은 문을 한 번에 닫으므로 웹의 문 동작 3.6초를 음향 시계로 진행한다. 닫힘 명령 0.92초 뒤 경고음, 3.6초 뒤 출발 부저가 난다. 그 전에 출발하면 부저를 취소한다.

## 검증

```sh
cd native/metal
cargo test --release --locked --target-dir target audio -- --nocapture
```

`scripts/audio-parity.mjs`가 웹의 `Simulation`과 `RailMixer`를 실행해 명령과 출력 표본을 저장하고, 시험이 같은 명령을 Rust 믹서에 넣어 표본과 대역별 크기를 비교한다. 장치는 열지 않는다. `AUDIO_WAV_DIR=폴더`를 주면 양쪽 결과를 WAV로 남긴다.

방송 속도는 웹의 `rate`를 실제 속도 배율로 보고 환산한다. `AVSpeechUtterance.rate`는 배율에 비례하지 않아 유나와 Samantha를 파일로 합성해 잰 길이로 맞췄다.

| AVSpeechUtterance.rate | 0.5 | 0.505 | 0.515 | 0.54 | 0.61 | 0.75 |
|---|---|---|---|---|---|---|
| 측정한 속도 배율 | 1 | 1.04 | 1.08 | 1.23 | 1.59 | 2.49 |
