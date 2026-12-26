# 선로 둘레의 동네 만들기

`native/assets/data/town/`의 파일을 만드는 도구다. 자료의 출처와 조건, 무엇이 추정인지는 `docs/metal-parity/town.md`에 있다.

필요한 것: Python 3.12 이상, numpy, scipy, shapely, rasterio, osmium, duckdb, pyarrow. 원본은 `.cache/`에 둔다(`SEOUL_CACHE`, `TOWN_WORK`로 바꿀 수 있다).

| 순서 | 파일 | 하는 일 |
|---|---|---|
| 1 | `courses.json` | 38계통 두 방향의 선형 `lines["K1/1"]=[[x,z,높이,터널],…]`(10 m 간격)과 역 `stations["K1"]=[[이름,번호,x,z,터널],…]`. `TOWN_COURSES=<파일> cargo test -p seoul-port write_courses -- --ignored`가 쓴다. 노선의 선형이 바뀌면 다시 뽑는다 |
| 2 | `overture.py` | 선로 1,000 m 안의 건물 외곽선 → `ov.npz` |
| 3 | `osm.py` | 땅의 쓰임, 좁은 길, 선로, 물 → `osm.pkl` |
| 4 | `measure.py 0/1` | 100 m 칸마다 앱의 건물과 위성 자료를 견줌 |
| 5 | `quarters.py i,j …` | 2,816 m 칸 하나의 건물과 바닥(`floor.py`) → `gen/i_j.pkl` |
| 6 | `pack.py` | `gen/`의 모든 칸을 앱 파일로 |
| 7 | `check.py` | 선로, 길, 구내, 출구, 물, 다른 건물과 겹치는 것을 센다. 모두 0이어야 한다 |

`shapes.py`는 붙은 덩어리를 나누고 네모로 다듬는다. `gbm.py`는 GlobalBuildingMap의 한 네모를, `sat.py`는 앱에 든 위성 색(Sentinel-2)을 읽는다. `fore.py`는 역 정면 모델이 스스로 바닥을 까는 앞마당 열한 곳을 비운다. `stations/*_front.rs`의 `pave` 범위를 옮겨 적었으므로 그쪽이 바뀌면 함께 고친다. 역 앞마당의 윤곽은 `floor.py`의 `trim`이 보도와 벽, 골목을 따라 자른다. `squares.py`는 `seoul-infill`의 어림한 집 가운데 보행 광장 위에 선 것을 뺀다. `osm.py` 다음에 한 번 돌린다.
