# 수도권 데이터 갱신

실행에 필요한 결과물은 저장소에 들어 있습니다. 아래 작업은 원본을 바꿀 때만 필요합니다. 저장소 루트에서 실행합니다. 새로 추출하면 기존 결과물을 덮어씁니다.

## 입력 파일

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
python scripts/seoul/yards.py .cache/korea.osm.pbf
python scripts/seoul/satellite.py dem
python scripts/seoul/satellite.py
```

`extract.py`는 `metro.py`의 분기와 급행 경로를 포함합니다. `layout.py`는 역번호와 각 역 선로 단면을 같은 파일에 추가합니다. `platforms.py`는 OSM 승강장 형상으로 방향을 비교할 때 쓰는 별도 진단 도구입니다. 결과는 `.cache/platforms.json`에만 씁니다.

`portals.py`는 역번호가 적용된 양방향 선로를 약 8 m마다 표본화하고 최근접 OSM 선로의 터널 속성을 비교합니다. 짧은 교차 잡음을 제거한 뒤 역간 거리에 대한 비율을 `src/seoul/portals.json`에 기록합니다. 런타임에서 정차역 상태와 일치하는 경계만 사용합니다.

좌표는 동쪽을 x, 남쪽을 z로 둔 지역 평면입니다. x는 (경도 − 126.978) × 88400, z는 (37.566 − 위도) × 110990입니다. 지형 타일 한 변은 4096 m이고 높이 표본 간격은 64 m입니다. 위성 영상은 RGB 가시광 합성본을 384 × 384로 재표본화하고 가장자리에 한 픽셀씩 덧붙입니다. `satellite.py cover`는 기존 타일로 수면과 녹지 추정치만 다시 계산합니다. 위성·고도 원본 일부는 `.cache`에 캐시합니다.

열차 시각은 영업일 자정 기준 초 단위입니다. 다음 날 03시 전 시각은 24시간을 더합니다. 열차가 여러 계통의 공통 구간을 다닐 때는 각 계통에 연결하므로 결과 파일 행 수의 합이 원본 운행 수보다 클 수 있습니다. 정차 시간이 46초 이상인 일반 열차의 정차 중 같은 방향 급행이 지나가거나 먼저 출발하면 대피 후보로 표시합니다. 근거 시각이 없는 대피선 사용 여부는 확정하지 않습니다.

## 브라우저 검사

`npm run dev` 실행 중 별도 셸에서 다음 명령을 사용합니다. 브라우저를 직접 지정할 때는 환경 변수 `CHROME`에 실행 파일 경로를 넣습니다. 기본 포트는 5287입니다.

```sh
node scripts/seoul/previews.mjs
node scripts/seoul/smoke.mjs
node scripts/seoul/check-service.mjs
node scripts/seoul/check-controls.mjs
npm run test:browser
```

미리보기 스크립트는 게임과 동일한 3D 차량을 렌더링해 `public/art/seoul`에 씁니다. 브라우저 검사 캡처는 `outputs/seoul`에 남습니다. `smoke.mjs K1 K2 K9`처럼 일부 계통만 지정할 수도 있습니다. 시간표나 노선이 바뀐 뒤에는 `npm test`와 `npm run build`로 검증합니다.
