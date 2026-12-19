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

13개 포즈의 차량 물체 572개를 바꿔 1440×810으로 그리고, 웹 묶음을 그린 화면과 비교했다. 물체는 모두 대응했고 자리와 그림자 설정이 같았다.

| 포즈 | 편성 | 바꾼 물체 | 다른 화소 |
|---|---|---:|---:|
| `ext-k3-oksu`, `tail-k3-oksu` | 3호선 앞, 뒤 | 70, 70 | 0, 0 |
| `ext-k1-311047` | 1호선, 마주 오는 편성 | 69 | 0 |
| `ext-k2-ttukseom` | 2호선 | 35 | 0 |
| `ext-k5-banghwa` | 5호선 | 43 | 0 |
| `ext-k7-tunnel` | 7호선, 마주 오는 편성 | 55 | 0 |
| `ext-k9-night` | 9호선, 밤 | 27 | 0 |
| `ext-ke-cheongna` | 공항철도 | 22 | 0 |
| `ext-kl-ui` | 우이신설선 | 9 | 0 |
| `ext-kc-gapyeong-side` | 경춘선, 마주 오는 편성 | 54 | 2 |
| `front-kn-seowon` | 신림선, 마주 오는 편성 | 20 | 0 |
| `ext-kos-suseo` | GTX-A | 51 | 0 |
| `ext-kg-tunnel` | 신분당선, 마주 오는 편성 | 47 | 0 |

경춘선의 두 화소는 1단계(0~255) 다르다. 정점과 색인은 바이트까지 같고, 같은 묶음을 네 번씩 그려도 바로 그 두 화소가 실행마다 바뀌므로 이식의 차이가 아니다. 2호선도 한 실행에서 다른 장면에 이어 그렸을 때 다섯 화소가 1단계 달랐는데, 따로 그리면 같다. 렌더러의 출력이 실행마다 완전히 같지는 않으므로 몇 화소의 1단계 차이는 같은 묶음을 여러 번 그려 확인해야 한다.

이 비교는 정점, 자리, 그림자 설정만 확인한다. 재질 값과 텍스처, 셰이더는 웹 묶음의 것이다.

K1에서는 제동 제어기의 법선 네 값이 1만큼 다르지만 화면에는 나타나지 않는다. 반올림 경계(-16383.5)에 놓인 값이며, 같은 웹 코드가 Node의 `Math`로는 -16384, Chrome의 함수로는 -16383을 낸다. 묶음은 Node로 만들었고 이식 출력은 Chrome 쪽과 같다.

### 네이티브 경로로 그리기

`--train-port`는 웹 장면에서 열차를 빼고, 이식한 열차를 `SceneSink`로 렌더러에 넣어 그린다. 정점, 재질, 인쇄물, 차내 화면이 모두 이식한 코드에서 온다. 셰이더 원문, 나머지 장면, 달리며 쌓인 값(이동 거리, 흔들림)은 웹의 것이다.

```sh
node scripts/port/scene-base.mjs cab-k3-oksu <폴더>
cargo run --release -p seoul-render --features oracle -- --train-port <폴더>/cab-k3-oksu
```

`<포즈>.png`가 웹, `.bare.png`가 열차를 뺀 화면, `.train.png`가 이식한 열차다. 인쇄물과 화면 텍스처도 화소로 견주어 다르면 두 그림을 남긴다. 1440×810에서 다른 화소는 다음과 같다. 가장 큰 차이는 공항철도가 5단계, 나머지는 1단계다.

| 포즈 | 다른 화소 | 포즈 | 다른 화소 |
|---|---:|---|---:|
| `cab-k3-oksu` | 0 | `ext-k7-tunnel` | 1 |
| `cab-k2-gangnam` | 2 | `ext-k9-night` | 0 |
| `saloon-k3` | 18 | `ext-ke-cheongna` | 17 |
| `saloon-k9` | 7 | `ext-kl-ui` | 3 |
| `ext-k1-311047` | 0 | `ext-kc-gapyeong-side` | 3 |
| `ext-k2-ttukseom` | 0 | `ext-kos-suseo` | 2 |
| `ext-k3-oksu` | 1 | `ext-kg-tunnel` | 0 |
| `ext-k5-banghwa` | 3 | | |

같은 웹 묶음을 두 번 그려도 0~4화소, 공항철도는 14화소가 다르다. `saloon-k3`의 18화소는 이보다 많지만 모두 1단계이고 화면에 흩어져 있다.

같은 화면을 얻으려면 맞춰야 하는 것이 있다.

- 역의 주변 반사(`probe` 패스)에서 열차를 뺀다. 웹은 그동안 열차를 숨긴다. 빼지 않으면 우이신설선 화면의 113만 화소가 달라진다.
- 차내 화면의 쪽은 값이 처음 온 때부터 센다. 도구는 웹이 `Train.update`에 준 값을 처음부터 차례로 되풀이한다.
- 깊이가 같은 면은 재질이 만들어진 차례로 겹친다. 웹 재질과 섞어 그리는 비교에서는 이식한 재질이 웹 재질의 차례를 물려받는다.
- Node로 만든 묶음에는 글꼴이 없어 글자 폭을 어림한다. 그래서 종이 시각표의 `역번호`가 한 단계 작다(780화소). 이식한 쪽은 실제 글꼴로 잰다.

절연구간의 전환 상태(`ChangeoverState`)는 이 도구가 옮기지 않는다. 그 화면은 아래처럼 앱 전체로 비교했다.

### 앱 전체로 그리기

장면 전부를 이식한 코드로 만들어 그리고(`--scene native`) Chrome 화면과 비교했다.

```sh
node scripts/parity/run.mjs --run train --scene native 'ext-*' 'cab-*' 'saloon-*' 'tail-*'
```

외관·운전실·객실·승강장 65개 포즈의 평균은 SSIM 0.989, 구도 0.999, ΔE 0.77이다. 두 화면 모두 JPEG로 견주므로 이 값에는 압축 잡음이 들어 있다.

| 새 포즈 | 확인한 것 |
|---|---|
| `ext-intercity-*` 7개 | KTX, KTX-산천, KTX-청룡, KTX-이음, ITX-새마을, 무궁화호의 앞과 무궁화호의 뒤 |
| `cab-k1-changeover*`, `cab-k4-changeover*` | 1·4호선 교직 절환 구간과 그 예고의 운전실 화면 |

모두 JPEG 잡음 말고는 차이가 보이지 않는다. 이 비교에서 찾아 고친 것은 둘이다.

- 지하역에서 출발해 시점을 바꾸면 웹은 운전실 시점에서 찍은 역의 반사를 계속 쓴다. 캡처 명령은 바뀐 시점에서 처음 찍어, 우이신설선 외관이 평균 2단계 어두웠다(`host/pose.rs`).
- 글꼴에 없어 시스템 글꼴로 대신하는 글자는 Chrome이 굵기를 100 단위로 반올림해 고른다. 5호선 행선기의 굵기 640인 한글이 SemiBold가 아니라 Bold로 그려졌다(`canvas/font.rs`).

## 생성 시간

M2 Pro에서 한 스레드가 실제로 일한 시간이다(`train_build_time`, 다섯 번 중 가장 짧은 값). 아홉 편성의 범위를 적는다. 재질과 인쇄물은 들어 있지 않다.

| 만드는 것 | 시간 |
|---|---:|
| 선두·후미 차체 | 1.4~4.2 ms |
| 중간 차체 | 0.7~1.4 ms |
| 원거리 차체 | 0.2~2.4 ms |
| 상세 객실 | 3.3~10.4 ms |

`make_train`은 차체 셋과 선두 객실을 나란히 만든다. 칸을 옮길 때는 `needs_saloon`으로 객실을 미리 만들어야 프레임이 길어지지 않는다.

## 남은 일

- 시각표 운행에서 역을 먼저 지나는 추월 편성은 정점과 자리만 웹과 대조했다. 비교 포즈가 시각표 열차를 받지 않아 화면으로는 확인하지 않았다.
- `ext-kl-ui`의 역 천장판이 웹보다 1~3단계 어둡다. 열차에는 차이가 없고, 웹 장면 묶음을 그려도 같으므로 열차 이식과는 무관하다. 원인은 모른다.
