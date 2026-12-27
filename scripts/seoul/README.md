# 수도권 데이터 갱신

실행에 필요한 결과물은 저장소에 들어 있습니다. 아래 작업은 원본을 바꿀 때만 필요합니다. 저장소 루트에서 실행합니다. 새로 추출하면 기존 결과물을 덮어씁니다.

웹판의 코드를 읽는 도구는 이 가지에 없습니다. 아래에서 `웹 코드가 필요한 도구`라고 적은 것은 커밋 `eefe6a58a`에 마지막 판이 있으며, 그 커밋을 별도 작업 폴더에 꺼내 `npm ci`를 한 뒤 실행합니다. 웹판은 `feature/web` 가지에서 관리합니다.

## 입력 파일

- [소상공인시장진흥공단 상가(상권)정보](https://www.data.go.kr/data/15083033/fileData.do) 2026년 9월 말 전국 CSV 압축 파일을 `.cache/sbiz-20260930.zip`으로 준비합니다. 건물과 도로 추출을 마친 뒤 같은 OSM 자료로 상가(`shopfronts.py`, 웹 코드가 필요한 도구)와 도로 시설을 생성합니다. Python 3.11 이상, osmium 4, Shapely 2를 사용합니다.

- [Geofabrik 대한민국 추출본](https://download.geofabrik.de/asia/south-korea.html)을 `.cache/korea.osm.pbf`로 준비합니다. 2026년 12월의 OSM 관계 ID와 정차점에 맞췄습니다. 이후 추출본에서는 관계와 역 순서를 확인합니다.
- [서울교통공사 역사심도정보](https://data.seoul.go.kr/dataList/OA-13305/F/1/datasetView.do)의 277행 CSV를 CP949로 저장합니다. 지반고와 레일면고에서 100.3 m를 빼 해발고도로 바꿉니다.
- `RAIL_TOOLS`에는 RailNetwork-Tools 루트를 지정합니다. 역번호와 배선도는 읽기 전용으로 불러옵니다. 시간표는 별도 작업 사본에서 해당 프로젝트의 변환기로 `timetable/timetables/latest`의 엑셀을 변환합니다. `timetable/convert_all.sh`의 노선별 변환과 서울 급행 상하행 병합 절차를 참고합니다. 배포 작업은 필요 없습니다.
- `CONVERTED`는 변환된 JSON의 상위 폴더입니다. 그 아래에 1~9, I1, I2, K, SU, A, G, KK, S 폴더가 있어야 합니다. 변환 도구는 사용자 제공 자료로 이 저장소에 포함하지 않습니다.

```sh
python3 -m venv .venv
. .venv/bin/activate
python -m pip install osmium requests pillow numpy rasterio tifffile openpyxl shapely
python scripts/seoul/extract.py .cache/korea.osm.pbf
python scripts/seoul/layout.py "$RAIL_TOOLS"
python scripts/seoul/portals.py .cache/korea.osm.pbf
python scripts/seoul/heights.py .cache/height.csv
python scripts/seoul/timetable.py "$CONVERTED"
python scripts/seoul/map.py .cache/korea.osm.pbf
python scripts/seoul/buildings.py .cache/korea.osm.pbf
python scripts/seoul/roads.py .cache/korea.osm.pbf
python scripts/seoul/campus.py .cache/korea.osm.pbf
python scripts/seoul/road-features.py .cache/korea.osm.pbf
python scripts/seoul/road-lanes.py .cache/links.pickle .cache/osm-roads.json
python scripts/seoul/powerlines.py .cache/korea.osm.pbf
python scripts/seoul/yards.py .cache/korea.osm.pbf
python scripts/seoul/satellite.py dem
python scripts/seoul/towers.py
python scripts/seoul/satellite.py
```

`extract.py`는 `metro.py`의 분기와 급행 경로를 포함합니다. `layout.py`는 역번호와 각 역 선로 단면을 같은 파일에 추가합니다. `platforms.py`는 OSM 승강장 형상으로 방향을 비교할 때 쓰는 별도 진단 도구입니다. 결과는 `.cache/platforms.json`에만 씁니다.

`portals.py`는 역번호가 적용된 양방향 선로를 약 8 m마다 표본화하고 최근접 OSM 선로의 터널 속성을 비교합니다. 짧은 교차 잡음을 제거한 뒤 역간 거리에 대한 비율을 `native/metal/src/port/data/portals.json`에 기록합니다. 런타임에서 정차역 상태와 일치하는 경계만 사용합니다.

`tunnel-dips.mjs`(웹 코드가 필요한 도구)는 역 사이 골짜기에서 터널이 지면 위로 나오는 구간을 64 m 고도 격자로 찾아, 구배 한도 안에서 지나갈 낮은 점을 `native/metal/src/port/data/tunnel-dips.json`에 기록합니다. 역 높이, 갱구 비율, 평면선형을 바꾼 뒤 다시 실행합니다.

옹벽으로 받친 구간의 표도 같은 때에 `surface-levels.mjs`, `cut-roads.mjs`(웹 코드가 필요한 도구)의 순서로 다시 만듭니다. 두 번째 도구가 첫 번째 결과를 읽습니다.

`surface-levels.mjs`는 역 사이에서 옹벽 위 땅의 높이를 64 m 고도 격자로 잡아 `native/metal/src/port/data/surface-levels.json`에 씁니다. `cut-roads.mjs`는 옹벽 안쪽까지 들어온 나란한 도로를 찾아 줄인 폭과 옮긴 중심선을 `native/metal/src/port/data/cut-roads.json`에 씁니다. 인천 2호선(`Kb`)의 줄은 앱의 땅과 선로에서 같은 규칙으로 잰 값이라, 이 스크립트를 다시 돌리면 사라집니다.

좌표는 동쪽을 x, 남쪽을 z로 둔 지역 평면입니다. x는 (경도 − 126.978) × 88400, z는 (37.566 − 위도) × 110990입니다. 지형 타일 한 변은 4096 m이고 높이 표본 간격은 64 m입니다. 위성 영상은 RGB 가시광 합성본을 384 × 384로 재표본화하고 가장자리에 한 픽셀씩 덧붙입니다. `satellite.py`는 영상 처리 후 ESA WorldCover 2021의 10 m 분류도를 읽습니다. 각 16 m 셀에서 아홉 지점을 표본화해 수면, 수목, 농지, 풀과 관목, 기타 중 가장 많은 분류를 저장합니다. 이 단계만 반복할 때는 `python scripts/seoul/satellite.py cover`를 실행합니다. 위성·고도 원본 일부는 `.cache`에 캐시합니다.

열차 시각은 영업일 자정 기준 초 단위입니다. 다음 날 03시 전 시각은 24시간을 더합니다. 열차가 여러 계통의 공통 구간을 다닐 때는 각 계통에 연결하므로 결과 파일 행 수의 합이 원본 운행 수보다 클 수 있습니다. 정차 시간이 46초 이상인 일반 열차의 정차 중 같은 방향 급행이 지나가거나 먼저 출발하면 대피 후보로 표시합니다. 근거 시각이 없는 대피선 사용 여부는 확정하지 않습니다.

`road-lanes.py`는 갈라진 도로의 차로 수를 국토교통부 표준노드링크로, 자리를 OSM으로 바로잡아 `native/metal/src/port/data/road-lanes.bin`에 씁니다. `seoul-streets.bin`은 바꾸지 않고 앱이 도로를 풀 때 덧씌웁니다. 두 입력의 모양은 스크립트 첫머리에 있습니다.

`roads.py`로 도로명과 횡단보도, 도로 선형을 생성한 뒤 `powerlines.py`로 OSM 송전선과 가로변 전주 추정 위치를 계산합니다. 두 파일을 갱신할 때는 같은 지역 추출본을 사용합니다.

## 시각 오차 해석

제공된 2022년 4월 1일자 2호선 휴일 엑셀의 `휴일_내선` 시트에는 물리적으로 소화하기 어려운 30초짜리 역간 운행이 있습니다. 예를 들어 S2118의 서초 출발과 방배 도착(BG32~BG33), S2052의 뚝섬 출발과 성수 도착(AA90~AA91)입니다. [서울교통공사 2026년 9월 역별 열차시각표](https://www.data.go.kr/data/15098251/fileData.do)의 토·일요일 자료에도 두 구간 모두 30초로 기록되어 있습니다. 원본 시각을 유지하므로 자동 운전 중에도 지연이 생깁니다.

5호선 평일의 두 편은 원본 시각을 고칩니다. S5694는 강동에서, S5153은 강일과 미사에서 도착과 출발이 같은 시각이라 문을 열 시간이 없습니다. `timetable.py`의 `ESTIMATED`가 S5694의 강동 출발을 20초 늦추고, S5153은 강일 출발부터 하남검단산 도착까지를 30초에서 1분 늦춥니다. **이 시각은 공개된 값이 아니라 앞뒤 열차의 역간 시간과 정차 시간으로 어림한 시각입니다.** 원본의 시각이 표에 적은 것과 다르면 고치지 않고 알립니다.

### 신분당선

[운영사 공지](https://www.shinbundang.co.kr/notice/notice1_view.jsp?viewNo=1358)의 2026년 11월 6일 역별 시각표 ZIP을 사용합니다. Poppler의 `pdftotext`가 필요합니다. 저장소 루트에서 다음 명령으로 신분당선만 다시 생성할 수 있습니다.

```sh
python3 scripts/seoul/timetable-shinbundang.py '역별 열차시각표1.zip'
```

평일 332편과 휴일 267편의 역별 출발 분, 정자행 여부를 맞췄습니다. DX 번호, 역과 역 사이의 운행 연결, 도착 및 초 단위 시각은 게임용 추정입니다.

## 선로의 중심선

선로마다 지나는 way의 번호는 `centreline-ways.txt`에 있습니다. 지도를 새로 받으면 번호가 바뀌었는지 확인하고 다시 만듭니다. `--extract`에는 pyosmium이 필요하고, 맞추는 데에는 약 1분 걸립니다.

```sh
python3 scripts/seoul/centrelines.py --extract korea.osm.pbf rail-ways.json
python3 scripts/seoul/centrelines.py rail-ways.json scripts/seoul/centreline-ways.txt native/metal/src/port/data/centrelines.txt
```

선로마다 지도의 점까지의 거리(가운데값, 가장 먼 곳, 0.3 m를 넘는 점의 수)를 출력합니다. 목록의 이웃한 way가 만나지 않으면 멈춥니다. 쓰는 방법은 [docs/rail-map.md](../../docs/rail-map.md)의 "선로마다 자기 중심선"에 있습니다.

## 일반열차와 고속열차

2026년 11월 3일 적용 KTX·일반열차 시각표 엑셀 파일 두 개가 있는 디렉터리를 지정합니다. 변환에는 Python과 openpyxl이 필요합니다.

```sh
python3 scripts/seoul/intercity.py "$RAIL_TOOLS/timetable/timetables/latest"
```

출발 화면의 열차 그림(`native/assets/art/seoul`)은 `native/metal/src/render/web/examples/portraits.rs`로 만듭니다. 방법은 그 파일의 첫머리에 있습니다.

일반열차와 고속열차의 정차 시각은 노선도에서 탑승하는 수도권 전철 시각표와 별도입니다. 분기역을 벗어나 다른 노선으로 계속 운행하는 모습은 표시하지 않습니다.

## 구조물과 지형 검사

선로, 구조물, 지형, 도로와 역의 규칙은 앱의 시험이 검사합니다. `native/metal`에서 실행합니다.

```sh
cargo test --release -p seoul-port --features oracle --test ground
cargo test --release -p seoul-port --features oracle --test every_place
cargo test --release -p seoul-port --features oracle --test cross_check
```

평면선형의 방법과 결과는 [평면선형 문서](../../docs/seoul-alignment.md)에 있습니다.

## 서울 버스

서울시 공개자료 두 파일을 준비합니다. Python의 openpyxl, requests, shapely가 필요합니다. 노선 유형과 기종점은 실행 시 TOPIS에서 읽으므로 자료 시점에 따라 바뀔 수 있습니다.

```sh
python3 scripts/seoul/bus-routes.py '서울시버스정류소위치정보(20261102).xlsx' '서울시버스노선별정류소정보(20261102).xlsx'
```

## 선로 하부와 도심 공백

인접 건물은 40m 격자, 수목은 16m 격자를 사용합니다. 건물·상가·지형·위성 입력 자료에 더해 `scipy`와 [GlobalBuildingMap](https://doi.org/10.14459/2024MP1764505.002)의 ASIAEAST 타일 `.cache/geo/GBM_v1_e125_n40_e130_n35.tif`가 필요합니다. `--check-map`은 표본의 실제 건물 도형 여부를 온라인으로 확인하므로 생성과 분리해 실행합니다. 건물 보강 후 수목 후보를 계산합니다.

`audit-voids.py`, `roof-lots.py`, `audit-woodland.mjs`는 웹 코드가 필요한 도구입니다. `audit-woodland.mjs --before`가 낸 빈자리 목록으로 수목을 만듭니다.

```sh
python scripts/seoul/woodland.py .cache/korea.osm.pbf .cache/gaps.jsonl native/assets/data/seoul-woodland.bin
```

지붕이 다닥다닥 붙은 주택가는 3 m 해상도의 건물 지도에서 한 덩어리로 보여 `audit-voids.py`가 건물 자리를 정하지 못합니다. `roof-lots.py`는 이런 곳에 OSM 길을 따라 필지를 늘어놓고, 바닥의 72% 이상이 건물로 표시된 자리만 남깁니다. 농지, 물, 공원, 주차장, 공사장, 선로와 도로를 피하는 검사는 `audit-voids.py`와 같습니다. 집의 크기와 배치는 추정이며 실제 필지가 아닙니다. `audit-voids.py --write`가 자료를 새로 쓰므로 그 뒤에 실행합니다.

지하역 둘레의 시가지도 건물 자료가 거의 비어 있습니다. `--stations`를 붙이면 선로 대신 지하역 승강장에서 260 m 안쪽을 채웁니다. 지상 선로에서는 `audit-voids.py`와 같은 거리를 비웁니다. 놓는 순서는 다음과 같습니다.

1. OSM에 윤곽이 있으나 장면 자료에 없는 건물. 출구에서 4 m를 비웁니다.
2. 큰길가 앞줄의 상가. 나란한 차도를 더한 폭이 14 m 이상인 길에 폭 13~20 m, 3~9층으로 놓습니다.
3. 나머지 필지의 집. 2~5층입니다. 추정 건물은 모두 출구와 길가 승강기에서 12 m를 비웁니다.

층수는 높이 자료가 있는 비아파트 건물의 분포(큰길가 앞줄의 가운데 값 18 m, 뒷줄과 안쪽 11~12 m)에 맞춘 추정이고, 한 채 한 채의 실제 높이가 아닙니다. 출구에서 4 m 안에 걸린 예전의 채운 집은 지웁니다. 지하 구간이 있는 노선 전부에 적용했습니다. 출구 자료를 늘린 뒤에는 새 출구와 겹치는 집이 없는지 다시 봅니다. 이미 채운 필지 위에는 다시 놓지 않으므로 값을 바꿔 다시 만들 때는 앞서 채운 줄을 먼저 빼야 합니다.

## 강과 원경, 드론과 걷기

`satellite.py`의 DEM과 토지피복을 준비한 뒤 아래 순서로 한강 본류·중랑천·영종대교 수역과 주위 산지를 만듭니다. 중랑천은 장암에서 서울숲까지 이어지며, 수위는 물길 안 DEM의 낮은 값을 따라 추정하고 합류부에서 한강과 맞춥니다. 원경의 건물은 지상 구간에 쓰는 건물과 도로 데이터에서 꺼내 쓰며, 주요 건물과 다리는 전용 모형을 사용합니다.

```sh
python scripts/seoul/han-water.py .cache/korea.osm.pbf
python scripts/seoul/hills.py
```

출입구 자료가 없는 역의 입구 자리는 `place-entrances.mjs`(웹 코드가 필요한 도구)로 찾았습니다.

## 역 앞

`plazas.py`는 역 앞의 버스 차로, 주차장, 보도를 뽑아 `native/metal/src/port/data/plazas.json`에 176 m 타일로 나누어 적습니다. 입력은 OSM 추출본에서 도로, 철도, 주차장을 뽑아 `(종류, 번호, 태그, WKB)`로 담은 pickle이고, 도형은 지도 좌표(m)입니다. 둘째 인수로 폴더를 주면 역마다 확인용 그림을 그립니다. 역마다 포장 무늬와 바깥 테두리, 차양 자리는 파일 위쪽 `SITES`에 있으며 사진을 보고 정한 추정입니다.
