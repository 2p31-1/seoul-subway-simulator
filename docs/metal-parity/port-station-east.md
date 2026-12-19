# 동부·2호선 역사와 한강공원 이식

3호선·경의중앙선 옥수역과 한강공원, 7호선 자양역·청담대교·뚝섬한강공원, 2호선 성수 합류부·한양대·건대입구, 한대앞, 도봉산·장암역을 Rust로 옮긴 범위와 대조 방법이다. 공통 원칙은 [rust-port.md](rust-port.md)에 있다. 치수 가운데 사진과 영상에서 추정한 값은 웹 소스의 주석을 그대로 옮겨 두었다.

| 웹 모듈 | Rust(`port/scene/`) | 내용 | 부르는 곳 |
|---|---|---|---|
| `oksu-station` | `oksu_station` | 옥수역 두 승강장, 지상 건물, 지형 깎기 | open_station, 지형 |
| `oksu-bank` | `oksu_bank` | 강변 축과 폭, 지형, 강변북로 높이 | 지형, 도로 |
| `oksu-park` | `oksu_park` | 산책로, 화단, 램프, 강변북로 교각, 표지 | 도로, 강변 |
| `jayang` | `jayang` | 자양역 승강장·대합실·출입구·자벌레 연결 통로 | open_station |
| `cheongdam` | `cheongdam` | 청담대교 거더와 교각, 자벌레, 투광 | seoul_bridges, 도로 |
| `ttukseom` | `ttukseom` | 공원 지형과 그림, 수영장, 주차장, 진입 램프 | cheongdam, 도로, 지형 |
| `seongsu` | `seongsu` | 합류부와 유치선의 선로 | way |
| `hanyang-seoul` | `hanyang_seoul` | 한양대역과 언덕, 왕십리로 차로 | open_station, 도로, 지형 |
| `hanyang-platform`, `hanyang-yard` | 같은 이름 | 한대앞 역사와 양쪽 유치선 | open_station, 지형 |
| `konkuk`, `dobong` | 같은 이름 | 건대입구 대합실, 도봉산역과 장암역 | open_station |
| `seoul/seongsu` | `seoul/seongsu` | 합류부와 유치선의 선로 자리 | 노선, way |

## 대조

| 사례 | Rust 시험 | 범위 |
|---|---|---|
| `scene/east` | `oksu_bank` | 강변·언덕·공원의 지형 함수를 점 격자에서 |
| `scene/east-stations` | `oksu_station` | 역 9곳을 양방향으로, 지형이 있을 때와 없을 때. 합류부 전 구간, 한대앞 배선 자료 |
| `scene/east-park` | `oksu_park` | 공원 250 m 칸 196개, 교각, 청담대교와 자벌레, 램프와 난간, 왕십리로. 이 모듈이 만드는 재질의 값 |
| `seoul/seongsu` | `seoul/seongsu` | 합류부의 자리와 종단 |
| 그림 `canvas/east.mjs` | `oksu_park` | 표지, 출입구 탑, 포장, 자벌레 벽, 공원 그림, 투광의 그리기 명령 16장 |

정점, 색인, 인스턴스, 색, 그림자 설정을 비트까지 비교한다. 지면 높이는 시험용 식이고, 역의 안내 표지는 이름만 같은 대역 재질이다. 포장에만 쓰는 좌표 셰이더(`Oksu paving`)는 이름만 정했고 화면으로는 확인하지 않았다.

```sh
cd native/metal
CARGO_TARGET_DIR=<작업 폴더마다 다른 폴더> cargo test --release -p seoul-port --lib -- oksu_ seongsu
PORT_COST=1 cargo test --release -p seoul-port --lib -- --nocapture oksu_     # 생성 시간도 출력
```

## 조명

웹의 자벌레 벽과 청담대교 투광은 `Street LEDs` 재질의 색을 매 프레임 따라간다. Rust에서는 가로등 색을 바꾼 쪽이 `cheongdam::cheongdam_lighting(kit)`을 한 번 부른다. 값이 바뀔 때만 부르면 된다.
