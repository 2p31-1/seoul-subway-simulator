# 승객과 보행자

웹의 `src/scene/passengers.ts`, `boarding.ts`, `street-walkers.ts`를 옮긴 `native/metal/src/port/scene/`의 같은 이름 파일을 설명한다. 좌석 배정 규칙은 `train/seated_load.rs`와 `train/saloon_profile.rs`에 있다. 승객 수와 동작은 게임용 추정이며 실측 혼잡도가 아니다.

## 나누어 놓은 것

| 파일 | 내용 |
|---|---|
| `passengers/figure.rs` | 공, 상자, 봉, 천 단면을 정점 배열에 바로 쓰는 생성기. 변환마다 f32로 저장한다 |
| `passengers/commuter.rs` | 옷차림 10가지의 선 자세와 앉은 자세. 선 자세에는 보폭, 왼발, 오른발, 앉기 모프가 있다 |
| `passengers.rs` | 누가 어디에 앉고 서고 걷는지 정해 옷차림·자리별 인스턴스 배열을 채운다 |
| `boarding.rs` | 문마다의 승하차 순서, 종점 하차 순서, 출구까지 걷는 자세 |
| `street_walkers.rs` | 보도의 보행자. 몸 조각 하나가 공 인스턴스 하나다 |

- 승객 모델은 처음 쓸 때 한 번 만들어 공유한다. `Passengers::prepare()`를 작업 스레드에서 부르면 첫 역에서 멈칫하지 않는다.
- 앉거나 선 승객의 행렬은 차량 좌표계다. 차량이 움직여도 인스턴스를 다시 쓰지 않고 노드 변환만 바꾼다.
- `Passengers::sync`와 `Parade::update`가 바뀐 묶음만 `SceneSink`로 보낸다.

## 부르는 순서

```rust
Passengers::set_material(&kit);                              // 한 번
people.update(&coaches, &motion, car, eye, enabled, unloading);
people.sync(&coaches, car, sink);
parade.update(tiles, eye, elapsed, clock, enabled, low, sink);
```

`tiles`는 보이는 도로 칸의 보행자 목록이다. 최대 인원을 넘으면 가까운 사람부터 남으므로, 칸의 순서는 거리가 같은 사람이 있을 때만 결과를 바꾼다. 다리, 자동차 전용도로, 서울 밖 노선에는 보행자가 없으며 이 검사는 도로 쪽이 한다.

## 대조 시험

`scripts/port/cases/scene/{passengers,boarding,street-walkers}.mjs`가 기준 값을 낸다. 모두 0의 부호까지 웹과 같다.

- 모델 20개의 정점, 법선, 색, 색인, 모프, 경계 구와 재질
- 24개 계통 38개 운행에서 접근, 개문, 폐문, 출발, 종점 하차 동안의 인스턴스와 모프 가중치. 구로 본선 통과 열차와 한쪽에만 긴 의자가 있는 차량을 포함한다
- 출구 보행 600가지, 하차 순서 200가지, 문 교대 40가지
- 보도 1,680곳의 보행자와 192개 시점

## 역 반사에서 빼기

웹은 역의 반사를 찍을 때 열차를 숨긴다. 앉거나 선 승객은 차량의 자식이라 함께 빠지고, 걷는 승객과 보행자는 반사에 남는다. 이식에서는 승객이 따로 된 모델이므로 열차를 숨기는 쪽이 `Passengers::aboard()`의 모델도 숨겨야 한다. 빠뜨리면 빈 선로 위에 앉은 사람이 반사에 찍힌다. 강남역에서 이 차이는 1440×810 화면의 76~97화소, 최대 1단계였다.

## 화면 대조

`world.rs`와 `world/player.rs`가 두 모듈을 부르지만, 네이티브 렌더러의 `SceneSink` 구현은 아직 없다. 그래서 웹 장면에서 사람만 바꿔 끼워 확인한다.

```sh
node scripts/port/crowd-base.mjs saloon-k2-tunnel <폴더>
cargo run --release -p seoul-port --features oracle --example crowd-swap -- <폴더>/saloon-k2-tunnel
seoul-metal --headless --mute --scene <폴더>/saloon-k2-tunnel.native.scn --capture native.png
```

1. `crowd-base.mjs`가 웹 장면을 실행하면서 `Passengers.update`에 들어간 값을 모두 적는다. `seconds`로 문이 열린 뒤의 시간을, `end`로 종점 하차를, `aim`으로 사람이 모인 곳을 보는 카메라를 정한다.
2. `crowd-swap`이 같은 값을 이식 코드에 넣고, `SceneSink` 호출만으로 만들어진 그리기를 웹과 비트로 비교한다. 다르면 실패로 끝난다.
3. 사람만 바꾼 장면(`.native.scn`)과 아무도 없는 장면(`.bare.scn`)을 쓴다. 아무도 없는 그림이 웹과 같으면 그 시점에는 사람이 보이지 않는 것이므로 증거가 되지 않는다.

1440×810, 같은 렌더러로 그린 결과(2026-12-19):

| 장면 | 그리기 | 웹과 다른 화소 | 사람을 뺐을 때 크게(8단계 초과) 다른 화소 |
|---|---|---|---|
| 2호선 객실, 문 열림 | 18개 비트 동일 | 0 | 279,180 |
| 강남역 하차 2.5초 | 19개 비트 동일 | 1 (1단계) | 95,426 |
| 강남역 계단으로 나가는 승객 | 20개 비트 동일 | 0 | 20,253 |
| 하남검단산 종점 하차 9초 | 9개 비트 동일 | 1 (1단계) | 80,974 |
| 성수역 부근 저녁 거리의 보행자 | 23개 비트 동일 | 0 | 16,599 |

1화소 차이의 원인은 확인하지 않았다. 보행자의 자리는 웹이 만든 목록을 읽었고, 도로에서 자리를 고르는 부분은 위의 대조 시험이 따로 확인한다.
