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
- 배경 열차의 차체는 문자열과 함수 대신 열거형 `CarModel`로 구분하며 같은 모델은 정점을 함께 쓴다.

## 렌더러가 지킬 것

- 재질의 `program`은 `rail-v3-body`, `rail-v3-glass`, `rail-v3-atlas`, `rail-v3-screen`, `intercity`, `intercity-rear`이고 매개변수 이름은 웹의 uniform과 같다.
- 웹은 그림자에 `customDepthMaterial`(`rail-depth`)을 쓴다. `Draw`에는 이 자리가 없으므로 `rail-v3-*` 재질의 그리기는 그림자에서 `rail-depth`를 쓰고 `railPlug`, `railDoors`, `railSize`, `railMotion`을 본체 재질에서 읽어야 한다.
- `CoachVertex`의 법선과 색의 네 번째 값은 채움이다. 배경 열차의 `uv`와 `slide`는 쓰지 않는다.

## 대조 결과

웹 모듈을 Chrome의 수학 함수로 실행한 결과와 비교했다. 정점, 색인, 행렬, 재질 값이 모두 비트까지 같다.

| 사례 파일 | 대상 |
|---|---|
| `train/body.mjs` | 46개 편성 × 선두·중간·후미 × 보통·상세·원거리의 옆면, 지붕, 기기, 전면과 집전장치·차호, 배경 열차 6종. 묶음마다 정점 수·색인 수·CRC-32·경계구 |
| `train/coatings.mjs` | 46개 편성의 재질 매개변수와 무늬 텍스처 |
| `train/index.mjs` | 46개 편성의 조립, 일곱 단계의 주행·출입문·제어기 움직임, 칸 전환, 노선 화면의 평면과 재질 색 |

`train/index.mjs`는 물체를 만든 순서(`id`)로 견준다. three.js가 같은 거리의 물체를 그 순서로 그리기 때문이다.

오라클은 `seoul-math`를 WebAssembly로 빌드한다. Homebrew의 cargo가 PATH에서 rustup보다 앞서면 `can't find crate for std`로 실패한다. 그때는 `PATH=$HOME/.cargo/bin:$PATH RUSTUP_TOOLCHAIN=stable`로 따로 빌드하고 `PORT_MATH_WASM`에 그 파일을 준다.

## 남은 일

- 텍스처는 `Canvases`로 밖에서 받는다. 행선기·차호·안내 화면(`printing()`)과 객실 감시 화면은 아직 `Train`에 붙지 않았다.
- 2~8호선 운전실의 노선 화면과 종이 시각표(`RouteMonitor`)는 평면과 재질까지 붙었다. 운행 중에 그림을 다시 그려 올리는 호출은 없다.
- 렌더러가 `Shape::Coach`를 아직 그리지 않아 이 코드로 그린 화면은 없다.
- 생성 시간은 다른 작업이 함께 도는 기계에서만 쟀다(편성 하나 15~106 ms). 조용한 상태에서 다시 재야 한다.
