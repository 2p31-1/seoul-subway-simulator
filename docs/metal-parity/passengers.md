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

`tiles`는 보이는 도로 칸의 보행자 목록이다. 칸마다 첫 보행자가 생긴 순서로 넘겨야 최대 인원을 넘을 때 웹과 같은 사람이 남는다. 다리, 자동차 전용도로, 서울 밖 노선에는 보행자가 없으며 이 검사는 도로 쪽이 한다.

## 대조 시험

`scripts/port/cases/scene/{passengers,boarding,street-walkers}.mjs`가 기준 값을 낸다. 모두 0의 부호까지 웹과 같다.

- 모델 20개의 정점, 법선, 색, 색인, 모프, 경계 구와 재질
- 24개 계통 38개 운행에서 접근, 개문, 폐문, 출발, 종점 하차 동안의 인스턴스와 모프 가중치. 구로 본선 통과 열차와 한쪽에만 긴 의자가 있는 차량을 포함한다
- 출구 보행 600가지, 하차 순서 200가지, 문 교대 40가지
- 보도 1,680곳의 보행자와 192개 시점

아직 실제 화면에는 연결되지 않았다. 월드 조립과 렌더러가 `SceneSink`로 바뀌면 화면 대조를 더한다.
