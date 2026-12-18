# 수목·농지 이식

`woodland.ts`, `farmland.ts`, `fields.ts`를 `native/metal/src/port/scene/`의 같은 이름 파일로 옮겼다. 공통 규칙은 [rust-port.md](rust-port.md)에 있다.

| 함수 | 만드는 것 |
|---|---|
| `woodland::woodland` | 실제 피복도의 빈 숲에 심을 나무의 자리·크기·난수 |
| `farmland::farm_structures` | 250 m 칸의 채소 이랑과 비닐하우스 인스턴스 |
| `farmland::soil_shade` | 나무·건물 밑의 접지 그림자 인스턴스와 재질 |
| `farmland::jeongok_lots` | 전곡 주택 터. `SeoulBlock`의 앞 일곱 값 |
| `fields::land_mask` | 지면 셰이더가 읽는 258×258 토지 이용 마스크 |
| `fields::embankments` | 필지 경계의 두렁 위치 |
| `fields::crop_index`, `FIELD_COS`, `FIELD_SIN` | 셰이더와 심는 형상이 공유하는 필지 계산 |

- 높이와 설치 가능 여부는 클로저로 받는다. `height`는 `pavement`이고, `clear(x, z, r)`은 도로(`on_street`), 측선(`on_track`), 건축한계(`Clearance::floor`)를 함께 판정한다. 부르는 쪽이 조합한다.
- 지면 셰이더 문자열 `fields`는 옮기지 않았다. 앱을 빌드할 때 웹 원문에서 번역한다.
- 비닐하우스와 작물 종류는 웹과 같이 위성 영상을 참고한 추정 배치이며 실측이 아니다.

## 대조 시험

```sh
cd native/metal
cargo test -p seoul-port --release --locked --lib -- scene::woodland scene::farmland scene::fields
PORT_FLORA=0,40 cargo test …      # 피복도의 4096 m 타일을 순서대로 40장
```

실제 피복도·수목·도로 자료에 식으로 만든 땅 세 가지와 막힌 칸을 넣는다. 실제 지형(`SeoulLand`)과 이어서 비교하는 시험은 `seoul_land` 이식 뒤에 추가한다.
