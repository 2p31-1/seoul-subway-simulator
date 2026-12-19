# 광역·공항 노선 역사 이식

경원선, 경강선, 경인선, 경의선, 중앙선, 공항철도, 위례선 구간의 역사와 선로변 시설을 Rust로 옮긴 범위와 대조 방법이다. 공통 원칙은 [rust-port.md](rust-port.md)에 있다.

| 웹 모듈 | Rust(`port/scene/`) | 내용 | 부르는 곳 |
|---|---|---|---|
| `gyeongwon-river` | `gyeongwon_river` | 건널목 4곳, 움직이는 차단기와 경보등 | way |
| `gyeongwon-road` | `gyeongwon_road` | 동작대교 하부, 서빙고 지하차도, 도로망 수정 | way, 지형, 도로 |
| `gyeongwon-station` | `gyeongwon_station` | 서빙고·응봉·왕십리 역사 | open_station |
| `gyeongwon-verge` | `gyeongwon_verge` | 방음벽 담쟁이, 한강교회, 이촌 공사장, 역 앞 광장 | gyeongwon_river |
| `gyeongwon-yard` | `gyeongwon_yard` | 유치선, 지형 깎기, 어깨 | way, 지형 |
| `gyeonggang` | `gyeonggang` | 경강선 지붕과 역사 | open_station |
| `gyeongin-station` | `gyeongin_station` | 급행 울타리, 개봉 배선 | way, station |
| `gyeongui`, `jungang` | 같은 이름 | 비탈과 논, 중앙선 고가 | way |
| `airport-stations`, `incheon-terminal`, `gimpo-transfer` | 같은 이름 | 인천공항 두 역, 인천역, 김포공항 환승 | station, open_station |
| `arex-west`, `yeongjong` | 같은 이름 | 수색 연결선, 영종대교 | way |
| `namwirye` | `namwirye` | 남위례역과 접속 고가 | way, open_station |
| `intercity` | `intercity` | 일반열차의 선로 선택과 차량 자세 | `scene/world` |

## 대조

- 모듈마다 `scripts/port/cases/scene/<모듈>.mjs`가 있고 상·하행을 모두 60~240 m 칸으로 그려 비교한다. `gyeongwon-verge`는 이를 부르는 `gyeongwon-river`의 전 구간 사례로 확인한다.
- 역이 직접 그리는 그림(건널목 이름, 역사 간판, 담쟁이, 한강교회 글자, 인천역 번호판, 김포공항 안내 8종)은 `scripts/port/canvas/station-lines.mjs`의 명령과 하나씩 맞댄다. 형상 사례에서는 그림의 크기만 본다.
- `intercity`는 시각표에서 고른 시각과 위치로 달리며 보이는 열차, 차량, 자세를 비교한다.
- 표지는 이름만 있는 대역 재질을 쓴다. 대역 목록이 웹 쪽과 다르면 승강장 문의 분기가 달라지므로 `west.mjs`의 목록과 `Signs::stand_in`을 함께 고친다.
- 시험 노선은 수면 구간(`track.water`)까지 읽어야 한다. 빠지면 교량 구간과 가공선 지지 형식이 달라진다.

```sh
cd native/metal
CARGO_TARGET_DIR=<작업 폴더마다 다른 폴더> cargo test --release -p seoul-port --lib -- \
  gyeon arex_west yeongjong jungang namwirye airport_stations incheon gimpo intercity
```

## 움직이는 부분

건널목 차단기는 `CrossingMotion::new(course, a, z, &mut model)`을 칸의 `finish()` 직후, 렌더러에 넘기기 전에 부른다. 차단봉과 경보등의 인스턴스 위치를 찾아 두고, 매 프레임 `update(position, elapsed, id, sink)`가 각도나 점멸이 바뀐 때만 인스턴스를 다시 쓴다. 건널목이 없는 칸은 `None`이다. 앱에서는 `scene/world`가 칸을 만들 때 부른다.

## 생성 시간

`cargo test --release -p seoul-port --lib -- --ignored --nocapture cost_of_a_section`이 60 m 구간마다 여섯 번 만들어 가장 짧은 값을 낸다. 아래는 M2 Pro에서 다른 빌드가 도는 동안, 이 크레이트를 최적화 1단계로 빌드해 잰 값이다. 한 칸 전체가 아니라 각 모듈의 몫만이다.

| 모듈 | 구간 | 평균 | 가장 느린 구간 |
|---|---:|---:|---:|
| `gyeongwon_river`(유치선, 선로변, 건널목) | 2,031 | 0.013 ms | 1.31 ms(서빙고 남쪽) |
| `yeongjong_bridge` | 74 | 0.083 ms | 0.09 ms |
| `arex_west` | 1,067 | 0.004 ms | 0.23 ms |
| `jungang_viaduct` | 2,031 | 0.004 ms | 0.13 ms |

평균에는 아무것도 그리지 않는 구간이 들어 있다. 표지와 담쟁이 그림은 노선을 열 때 한 번만 그리며 위 값에 거의 들어 있지 않다.

## 화면

`scripts/port/scene-base.mjs`와 렌더러의 개발용 `--scene-port`로 웹 선로를 빼고 이식한 칸을 그려 비교했다(1440×810).

| 포즈 | 웹과 다른 화소 | 남은 차이 |
|---|---:|---|
| `front-ke-susaek` | 0 | 없음 |
| `front-portal-namwirye` | 3 | 먼 선로의 점 |
| `front-ke-yeongjong` | 260 | 소실점 근처. 원인 미확인(거리별 표시 범위로 추정) |
| `front-kc-baekbin` | 22,834 | 나무와 먼 시설. 도구가 나무 재질과 지형을 넣지 않는다 |
| `front-kc-hangang-church` | 234,213 | 같은 이유로 `gyeongwon_verge` 전체가 빠진다 |

뒤의 두 장면에서 빠진 부분은 화면으로 확인하지 못했고 형상 대조로만 확인했다. 역사(승강장, 지붕, 대합실)도 이 도구가 바꾸지 않으므로 화면 비교는 앱 연결 뒤에 한다.
