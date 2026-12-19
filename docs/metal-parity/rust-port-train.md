# 차량 외관 이식

`src/train/`의 차체, 전면, 대차, 집전장치, 재질과 편성 조립을 `native/metal/src/port/train/`으로 옮긴 기록이다. 공통 원칙은 [rust-port.md](rust-port.md)를 따른다.

## 구조

| 웹 | Rust | 내용 |
|---|---|---|
| `index.ts` | `index.rs` | `build_coach`(차종별 본체), `saloon`(상세 객실), `make_train`, `Train` |
| `coatings.ts` | `coatings.rs` | 재질 네 벌과 매 프레임 바뀌는 값 `Motion` |
| `shell.ts`, `nose.ts`, `equipment.ts` | 같은 이름 | 옆면·문·지붕, 전면, 대차·기기·집전장치 |
| `photo/K*.ts` | `photo/k*.rs` | 사진으로 추정한 계통별 전면과 띠 |
| `korail.ts`, `woojin.ts`, `arex.ts`, `agt.ts`, `automated.ts` | 같은 이름 | 차종별 전면·옆면·고무차륜 대차 |
| `intercity.ts`, `conventional.ts`, `emu-ktx.ts` | 같은 이름(밑줄) | 배경으로 지나는 KTX, 산천, 이음, 청룡, 무궁화, ITX |
| `fleet.ts`, `line5.ts` | 같은 이름 | 차량 제원과 차호 |

- `CoachMesh`는 점을 넣는 순간 GPU 형식(`CoachVertex`, 40바이트)으로 바꿔 저장한다. 반올림식은 웹의 `Packed.geometry()`와 같다.
- `Train`은 본체 모델 하나와 객실 모델 셋(선두, 중간, 후미)을 `SceneSink`에 넘긴다. 칸 `i`의 자리는 본체 모델의 노드 `i + 1`, 객실 모델의 노드 `1`이다. 칸을 바꾸면 본체를 숨기고 객실을 보인다.
- 다음 칸의 객실을 작업 스레드에서 미리 만들려면 `needs_saloon`으로 종류를 묻고 `saloon`을 만들어 `set_saloon`에 준다.
- 승객이 탄 편성은 `show` 대신 `show_own`으로 올리고, 승객이 칸을 고르면 `choose_car`를 부른다. 웹의 세계가 그때 붙어 있는 모든 부품의 그림자를 켜기 때문이다(`world.ts`의 `buildTrain`, `passengerChoice`). 시점만 바꿀 때는 `set_interior_car`다.
- 배경 열차의 차체는 문자열과 함수 대신 열거형 `CarModel`로 구분하며 같은 모델은 정점을 함께 쓴다.

## 렌더러가 지킬 것

- 재질의 `program`은 `rail-v3-body`, `rail-v3-glass`, `rail-v3-atlas`, `rail-v3-screen`, `intercity`, `intercity-rear`이고 매개변수 이름은 웹의 uniform과 같다.
- 문과 손잡이는 셰이더가 움직이므로 그림자도 `Draw::depth`의 재질(`rail-depth`)로 그린다. 집전장치는 이 값이 없다. three.js의 `clone()`이 `customDepthMaterial`을 옮기지 않아 웹도 기본 깊이 재질로 그리기 때문이다.
- `set_draw_shadow`는 이미 올린 객실을 승객이 고를 때만 부른다.
- `CoachVertex`의 법선과 색의 네 번째 값은 채움이다. 배경 열차의 `uv`와 `slide`는 쓰지 않는다.

## 대조 결과

웹 모듈을 Chrome의 수학 함수로 실행한 결과와 비교했다. 정점, 색인, 행렬, 재질 값이 모두 비트까지 같다.

| 사례 파일 | 대상 |
|---|---|
| `train/body.mjs` | 46개 편성 × 선두·중간·후미 × 보통·상세·원거리의 옆면, 지붕, 기기, 전면과 집전장치·차호, 배경 열차 6종. 묶음마다 정점 수·색인 수·CRC-32·경계구 |
| `train/coatings.mjs` | 46개 편성의 재질 매개변수와 무늬 텍스처 |
| `train/index.mjs` | 46개 편성의 조립, 일곱 단계의 주행·출입문·제어기 움직임, 칸 전환, 노선 화면의 평면과 재질 색 |
| `train/ride.mjs` | 승객이 탄 편성 5가지에서 칸을 옮길 때의 그림자 설정 |

`train/index.mjs`는 물체를 만든 순서(`id`)로 견준다. three.js가 같은 거리의 물체를 그 순서로 그리기 때문이다.

### 실제 장면에서 그리기

`train-swap`은 웹 장면 묶음에서 차량 물체마다 정점, 자리, 그림자 설정을 이식 출력으로 바꾼다. 재질과 텍스처, 나머지 장면은 웹의 것이다. 대응하는 물체가 없거나 값이 다르면 출력한다.

```sh
node scripts/port/scene-base.mjs ext-k3-oksu <폴더>
cargo run --release -p seoul-port --features oracle --example train-swap -- <폴더>/ext-k3-oksu
seoul-metal --headless --mute --scene <폴더>/ext-k3-oksu.train.scn --capture train.png
```

1440×810으로 그려 웹 묶음을 그린 화면과 비교했다.

| 포즈 | 바꾼 물체 | 다른 화소 | 가장 큰 차이(0~255) |
|---|---:|---:|---:|
| `ext-k3-oksu` | 70 / 70 | 0 | 0 |
| `ext-k1-311047` (마주 오는 편성 포함) | 69 / 69 | 0 | 0 |
| `ext-k2-ttukseom` | 35 / 35 | 0 | 0 |

장면은 실행마다 하나씩 그려야 한다. 한 번 실행해 다른 장면에 이어 그리면 몇 화소가 1단계 달라진다. 웹 묶음의 색인 형식만 바꿔 이어 그려도 같은 다섯 화소가 달라지므로 이식과 관계없는 렌더러의 현상이다.

K1에서는 제동 제어기의 법선 네 값이 1만큼 다르지만 화면에는 나타나지 않는다. 반올림 경계(-16383.5)에 놓인 값이며, 같은 웹 코드가 Node의 `Math`로는 -16384, Chrome의 함수로는 -16383을 낸다. 묶음은 Node로 만들었고 이식 출력은 Chrome 쪽과 같다.

## 남은 일

- 텍스처는 `Canvases`로 밖에서 받는다. 행선기·차호·안내 화면(`printing()`)과 객실 감시 화면은 아직 `Train`에 붙지 않았다.
- 2~8호선 운전실의 노선 화면과 종이 시각표(`RouteMonitor`)는 평면과 재질까지 붙었다. 운행 중에 그림을 다시 그려 올리는 호출은 없다.
- 앱은 아직 이 코드를 쓰지 않는다. 렌더러의 `SceneSink` 구현을 기다린다.
- 생성 시간은 다른 작업이 함께 도는 기계에서만 쟀다(편성 하나 15~106 ms). 조용한 상태에서 다시 재야 한다.
