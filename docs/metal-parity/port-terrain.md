# 지형·수면 이식

`src/scene`의 강변, 강, 원경 지형, 서울 지형을 `native/metal/src/port/scene`으로 옮긴 방법과 남은 일이다. 공통 원칙은 [rust-port.md](rust-port.md)를 따른다.

## 구성

| 파일 | 내용 | 웹 대조 |
|---|---|---|
| `seoul/cover.rs`, `seoul/city.rs` | 토지 피복 타일, 자료 파일 읽기 | 강변·원경 시험에서 함께 확인 |
| `scene/land.rs` | 다른 모듈이 받는 `Surface`·`Land` 트레이트, 터널 주변 꼭짓점 형 | 형 정의만 있음 |
| `scene/riverside.rs` | 한강·중랑천·영종 갯골의 물가, 강바닥, 피복 수정, 수면 메시 | 비트 동일 |
| `scene/far_land.rs` | 4096 m 원경 지형 타일 | 비트 동일 |
| `scene/rivers.rs` | 하천 구간 수면, 표시 구간, 반사 시점 | 비트 동일 |
| `scene/seoul_land.rs` | 지형 깎기, 지면 높이, 질감 지형 메시, 측선·식재 여유 | 비트 동일(아래 제외 항목 참고) |
| `scene/far_corridor.rs` | 원경 도로·측선·본선 띠 | 아직 없음 |

## 웹과 다른 구조

- **단계별 읽기 전용 자료.** 지형은 `Heights`(고도 격자를 강과 철도에 맞춰 깎은 것), 도로 경사, `Ground`(그려지는 면)의 순서로 만든다. 앞 단계는 만들어진 뒤 바뀌지 않아 칸을 여러 스레드에서 만들 수 있다.
- **지면 꼭짓점 캐시.** 32 m 꼭짓점은 1024 m 구획별 `OnceLock` 배열에 한 번만 계산한다.
- **물가 교차점.** 웹은 z가 8의 배수인 줄을 처음 읽을 때 계산해 두지만, 여기서는 읽어 들일 때 모두 계산한다.
- **다른 모듈의 판정은 인자다.** 산악 터널 구간, 안양천 중심선, 용산 선로 유무, 경원선 절토는 `Rails`로, 도로 깎기는 함수 하나로 받는다.

## 대조 시험

```sh
cd native/metal/src/port
cargo test --release --lib -- scene::riverside scene::rivers scene::far_land scene::seoul_land
```

사례는 `scripts/port/cases/scene/`의 `riverside`, `rivers`, `far-land`, `seoul-land`에 있다. 지형은 1·2·3·4·7·9호선, 경의중앙, 공항철도, 경춘선(1호선과 경의중앙은 반대 방향 포함)에서 노선 주변 12,000~15,000점과 타일 다섯 장씩을 비교한다.

시험에 들어 있지 않은 것은 다음과 같다.

- 도로 깎기는 실제 도로 경사 대신 같은 식을 양쪽에 넣었다.
- 식재 여유는 측선과 물만 비교했다. 도로가 있는 경우는 비교하지 않았다.
- 측선 겹침에서 경원선 건물 예외는 뺐다.

## 옮기지 않은 것

- `riverside.ts`의 `Riverside`·`flyovers`·`riverData`와 `rivers.ts`의 트러스·제방 분기는 도쿄 노선용이라 제외했다.

## 남은 일

1. `far_corridor`: 도로 경사(`RoadGrade`)가 올라오면 넣고 대조한다. 웹은 띠 세 개를 통째로 다시 채우지만, 이식판은 조각마다 열쇠 하나로 만드는 함수로 바꾸었다.
2. `seoul_land`: 측선 그리기, 원경 교량 상판, 건물 스카이라인, 질감 지형 재질, 칸의 추가·제거, `Land` 구현.
3. `rivers`: 교량 모델(`seoul_bridges`, `magok`) 연결.
4. 앱 연결과 화면 비교. 이 모듈들로 그린 화면은 아직 없다.
