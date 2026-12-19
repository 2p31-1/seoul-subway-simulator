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

## 장면 전체

`world-scene`으로 만든 장면 25곳을 `scripts/port/coverage.mjs run`으로 웹 장면과 비교했다(2026-12-19). 이 문서의 모듈이 그린 정점과 인스턴스는 나오는 곳마다 비트까지 같다. `intercity`는 25곳에 나오지 않아 위의 단위 대조로만 확인했다.

| 모듈 | 같은 장면 |
|---|---:|
| `airport-stations` | 2/2 |
| `arex-west` | 1/1 |
| `gimpo-transfer` | 3/3 |
| `gyeonggang` | 3/3 |
| `gyeongin-station` | 1/1 |
| `gyeongui` | 2/2 |
| `gyeongwon-river`, `-road`, `-station`, `-verge`, `-yard` | 3/3, 1/1, 3/3, 4/4, 2/2 |
| `incheon-terminal` | 1/1 |
| `jungang` | 2/2 |
| `namwirye` | 3/3 |
| `yeongjong` | 1/1 |

역과 선로변의 주차 차량은 차량 재질이 먼저 등록돼 있어야 놓인다. 웹은 지형을 불러올 때 등록하므로 이식도 `Grounds::new`에서 등록한다. 빠지면 왕십리 복합몰 옥상 같은 곳의 차가 조용히 없어진다.

## 화면

앱의 `--scene <포즈>.json --native`로 JavaScript 없이 그린 화면을 웹 화면과 비교했다(1440×810). 실행 파일 앞에 `--native`를 붙이는 짧은 스크립트를 `METAL_BIN`에 주면 `scripts/parity/run.mjs --scene app`을 그대로 쓸 수 있다.

| 장소 | 포즈 | SSIM | 구도 |
|---|---:|---:|---:|
| 백빈건널목과 이촌·서빙고 선로변 | 4 | 0.988~0.990 | 0.999~0.999 |
| 서빙고·응봉·왕십리 | 7 | 0.986~0.990 | 0.999~0.999 |
| 경의선 곡산, 중앙선 양원 터널 | 2 | 0.984~0.988 | 0.998~0.999 |
| 경강선 삼동·곤지암·여주 | 4 | 0.982~0.989 | 0.999~0.999 |
| 김포공항, 인천공항 두 역 | 5 | 0.982~0.986 | 0.994~0.999 |
| 수색 연결선, 영종대교 | 3 | 0.985~0.989 | 0.998~0.999 |
| 개봉, 인천 | 4 | 0.983~0.989 | 0.998~0.999 |
| 남위례 | 3 | 0.982~0.990 | 0.998~0.999 |

웹 화면은 JPEG로 저장돼 같은 그림도 SSIM이 1이 되지 않는다. 차단기는 열차가 멀 때, 다가올 때, 앞에 왔을 때 모두 웹과 같은 각도다. 경보등도 같은 시각에 켜지고 꺼진다.

남은 차이는 인천공항1터미널 계단 밑면처럼 주변이 비치는 면에서 255단계 중 3 정도다. 형상이 아니라 역 반사를 찍은 그림에서 오는 것으로 보이며 원인은 확인하지 않았다. 중앙선 고가(`jungang_viaduct`)는 화면으로 보지 않았고 형상 대조로만 확인했다.
