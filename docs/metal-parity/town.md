# 역과 선로 둘레의 동네

OpenStreetMap에 건물이 덜 그려진 동네를 다른 공개 자료와 추정으로 채운다. 기존 건물 파일(`seoul-buildings.bin`, `seoul-infill.bin`)은 바꾸지 않고, 따로 만든 파일을 그 위에 더한다.

## 자료

| 자료 | 쓰임 | 이용 조건 |
|---|---|---|
| Overture Maps 건물 2026-12-16.0 | 건물 외곽선. 한국은 OSM과 East Asian buildings를 합친 것 | ODbL 1.0 |
| East Asian buildings (Shi 외, Zenodo 8174931) | 위성 영상에서 읽은 외곽선. Overture 안에 들어 있음 | CC BY 4.0 |
| GlobalBuildingMap | 3 m 격자의 건물 자리. 외곽선은 없음 | CC BY 4.0 |
| OpenStreetMap | 좁은 길, 주차장, 학교, 땅의 쓰임, 비켜 갈 선로와 물 | ODbL 1.0 |

쓰지 않은 자료: Microsoft 건물 자료에는 한국이 없다. GlobalBuildingAtlas의 높이는 비영리 조건(CC BY-NC)이라 쓸 수 없다.

## 무엇이 실제이고 무엇이 추정인가

건물마다 출처를 적어 둔다(`Source`).

- `Mapped`: OSM의 외곽선. 자리와 크기가 실제다.
- `Seen`: 위성 영상에서 읽은 외곽선. 네모로 다듬었고, 여러 집이 한 덩어리로 붙은 것은 골목 너비를 두고 나눴다. 길이나 선로에 닿으면 조금 옮기거나 줄였다.
- `Guessed`: 건물이 있다는 것만 알고 외곽선을 모르는 자리. 이웃 건물과 길의 방향에 맞춰 집을 놓았다. 한 채 한 채는 실제와 다르다.

층수는 자료에 있으면 그 값을, 없으면 넓이와 쓰임, 앞길의 너비로 추정한다. 건물의 쓰임, 지붕과 담, 나무, 빈 터의 쓰임, 세워 둔 차도 추정이다.

## 파일

`native/assets/data/town/{i}_{j}.bin` 하나가 176 m 칸 16×16개(2,816 m 네모)를 담는다. `index.bin`은 어느 칸에 내용이 있는지만 적는다. 층수는 파일 맨 끝에 건물 순서대로 따로 모아 두었으므로, 실제 층수 자료가 생기면 그 부분만 바꾸면 된다. 형식은 `scene/town/data.rs`가 읽고 `scripts/seoul/town/pack.py`가 쓴다.

## 앱

- `scene/town/mod.rs`: 필요한 파일만 열고, 열여섯 개가 넘으면 오래 안 쓴 것부터 버린다.
- `scene/town/ground.rs`: 콘크리트 바닥, 골목, 주차장, 흙, 잔디, 텃밭, 운동장. 32 m 지형 삼각형을 따라 잘라 땅에 붙인다.
- `scene/town/homes.rs`: 지붕, 물탱크, 담, 나무, 세워 둔 차.
- 벽은 기존 `SeoulBlocks::building`이 그린다. `cityscape.rs`는 가까운 칸, 먼 칸, 지붕 높이에서 한 번씩 부른다.

`scene/town/tests.rs`가 38계통의 지상 선로와 승강장, 구내 선로, 도로, 물, 역 출구에 겹치는 건물이 하나도 없는지 확인한다.
