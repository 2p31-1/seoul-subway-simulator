# 수도권 데이터 갱신

실행에 필요한 결과물은 저장소에 들어 있습니다. 아래 작업은 원본을 바꿀 때만 필요합니다. 저장소 루트에서 실행합니다. 새로 추출하면 기존 결과물을 덮어씁니다.

## 입력 파일

- [소상공인시장진흥공단 상가(상권)정보](https://www.data.go.kr/data/15083033/fileData.do) 2026년 9월 말 전국 CSV 압축 파일을 `.cache/sbiz-20260930.zip`으로 준비합니다. 건물과 도로 추출을 마친 뒤 같은 OSM 자료로 상가와 도로 시설을 생성합니다. Python 3.11 이상, osmium 4, Shapely 2를 사용합니다.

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
python scripts/seoul/shopfronts.py .cache/korea.osm.pbf .cache/sbiz-20260930.zip
python scripts/seoul/powerlines.py .cache/korea.osm.pbf
python scripts/seoul/yards.py .cache/korea.osm.pbf
python scripts/seoul/satellite.py dem
python scripts/seoul/towers.py
python scripts/seoul/satellite.py
```

`extract.py`는 `metro.py`의 분기와 급행 경로를 포함합니다. `layout.py`는 역번호와 각 역 선로 단면을 같은 파일에 추가합니다. `platforms.py`는 OSM 승강장 형상으로 방향을 비교할 때 쓰는 별도 진단 도구입니다. 결과는 `.cache/platforms.json`에만 씁니다.

`portals.py`는 역번호가 적용된 양방향 선로를 약 8 m마다 표본화하고 최근접 OSM 선로의 터널 속성을 비교합니다. 짧은 교차 잡음을 제거한 뒤 역간 거리에 대한 비율을 `native/metal/src/port/data/portals.json`에 기록합니다. 런타임에서 정차역 상태와 일치하는 경계만 사용합니다.

`node scripts/seoul/tunnel-dips.mjs`는 역 사이 골짜기에서 터널이 지면 위로 나오는 구간을 64 m 고도 격자로 찾아, 구배 한도 안에서 지나갈 낮은 점을 `native/metal/src/port/data/tunnel-dips.json`에 기록합니다. 역 높이, 갱구 비율, 평면선형을 바꾼 뒤 다시 실행합니다.

옹벽으로 받친 구간의 표도 같은 때에 다시 만듭니다. 두 번째 명령이 첫 번째 결과를 읽으므로 순서를 지킵니다.

```sh
node scripts/seoul/surface-levels.mjs
node scripts/seoul/cut-roads.mjs
```

`surface-levels.mjs`는 역 사이에서 옹벽 위 땅의 높이를 64 m 고도 격자로 잡아 `native/metal/src/port/data/surface-levels.json`에 씁니다. `cut-roads.mjs`는 옹벽 안쪽까지 들어온 나란한 도로를 찾아 줄인 폭과 옮긴 중심선을 `native/metal/src/port/data/cut-roads.json`에 씁니다. 인천 2호선(`Kb`)의 줄은 앱의 땅과 선로에서 같은 규칙으로 잰 값이라, 이 스크립트를 다시 돌리면 사라집니다.

좌표는 동쪽을 x, 남쪽을 z로 둔 지역 평면입니다. x는 (경도 − 126.978) × 88400, z는 (37.566 − 위도) × 110990입니다. 지형 타일 한 변은 4096 m이고 높이 표본 간격은 64 m입니다. 위성 영상은 RGB 가시광 합성본을 384 × 384로 재표본화하고 가장자리에 한 픽셀씩 덧붙입니다. `satellite.py`는 영상 처리 후 ESA WorldCover 2021의 10 m 분류도를 읽습니다. 각 16 m 셀에서 아홉 지점을 표본화해 수면, 수목, 농지, 풀과 관목, 기타 중 가장 많은 분류를 저장합니다. 이 단계만 반복할 때는 `python scripts/seoul/satellite.py cover`를 실행합니다. 위성·고도 원본 일부는 `.cache`에 캐시합니다.

열차 시각은 영업일 자정 기준 초 단위입니다. 다음 날 03시 전 시각은 24시간을 더합니다. 열차가 여러 계통의 공통 구간을 다닐 때는 각 계통에 연결하므로 결과 파일 행 수의 합이 원본 운행 수보다 클 수 있습니다. 정차 시간이 46초 이상인 일반 열차의 정차 중 같은 방향 급행이 지나가거나 먼저 출발하면 대피 후보로 표시합니다. 근거 시각이 없는 대피선 사용 여부는 확정하지 않습니다.

`road-lanes.py`는 갈라진 도로의 차로 수를 국토교통부 표준노드링크로, 자리를 OSM으로 바로잡아 `native/metal/src/port/data/road-lanes.bin`에 씁니다. `seoul-streets.bin`은 바꾸지 않고 앱이 도로를 풀 때 덧씌웁니다. 두 입력의 모양은 스크립트 첫머리에 있습니다.

`roads.py`로 도로명과 횡단보도, 도로 선형을 생성한 뒤 `powerlines.py`로 OSM 송전선과 가로변 전주 추정 위치를 계산합니다. 두 파일을 갱신할 때는 같은 지역 추출본을 사용합니다.

## 정차와 시각표 검사

```sh
mkdir -p outputs
node scripts/seoul/audit-operations.mjs > outputs/operations.jsonl
node scripts/seoul/audit-operations.mjs --ato > outputs/ato.jsonl
```

기본 명령은 승객 모드를 검사합니다. `--ato`는 자동운전을 지원하는 열차만 골라 직접 운전 모드에서 역마다 출입문을 닫고 출발 명령을 내립니다. 출발 시각과 문 닫힘, 도착 시 ATO 해제 여부도 확인합니다. 전체 검사에는 시간이 걸립니다. 특정 계통만 검사하려면 명령 끝에 `K1 K2`처럼 접두사를 붙입니다. 각 운행을 시뮬레이션하고 정차 순서와 종착 여부, 정차 위치 강제 보정 여부를 검사합니다. 결과의 `peak`는 절댓값이 가장 큰 도착 시각 차이, `drift`는 종착 시각 차이입니다. 둘 다 초 단위이며 양수는 지연입니다. `over`는 1초 간격 표본 중 속도 제한을 1 km/h 넘게 초과한 횟수입니다. 이 값들은 원인 분석에 사용하며 검사 실패 조건에 포함하지 않습니다.

## 브라우저 검사

`npm run dev` 실행 중 별도 셸에서 다음 명령을 사용합니다. 브라우저를 직접 지정할 때는 환경 변수 `CHROME`에 실행 파일 경로를 넣습니다. 기본 포트는 5287입니다.

```sh
node scripts/seoul/smoke.mjs
node scripts/seoul/check-service.mjs
node scripts/seoul/check-controls.mjs
node scripts/seoul/check-environment.mjs
npm run test:browser
```

출발 화면의 열차 그림(`native/assets/art/seoul`)은 `native/metal/src/render/web/examples/portraits.rs`로 만듭니다. 방법은 그 파일의 첫머리에 있습니다. 브라우저 검사 캡처는 `outputs/seoul`에 남습니다. `smoke.mjs K1 K2 K9`처럼 일부 계통만 지정할 수도 있습니다. 시간표나 노선이 바뀐 뒤에는 `npm test`와 `npm run build`로 검증합니다.

## 시각 오차 해석

2~8호선 운전실은 정차 시마다 열차 위치 화면의 역, 종이 시각표에 표시되는 행의 역명과 도착 시각을 대조합니다. `positions`는 그때 읽은 주변 열차 마커 수의 합계입니다. 동일한 열차를 여러 시점에 확인할 수 있으며 외부 실시간 운행 정보와 대조한 값은 아닙니다.

제공된 2022년 4월 1일자 2호선 휴일 엑셀의 `휴일_내선` 시트에는 물리적으로 소화하기 어려운 30초짜리 역간 운행이 있습니다. 예를 들어 S2118의 서초 출발과 방배 도착(BG32~BG33), S2052의 뚝섬 출발과 성수 도착(AA90~AA91)입니다. [서울교통공사 2026년 9월 역별 열차시각표](https://www.data.go.kr/data/15098251/fileData.do)의 토·일요일 자료에도 두 구간 모두 30초로 기록되어 있습니다. 원본 시각을 유지하므로 자동 운전 중에도 지연이 생깁니다.

5호선 평일의 두 편은 원본 시각을 고칩니다. S5694는 강동에서, S5153은 강일과 미사에서 도착과 출발이 같은 시각이라 문을 열 시간이 없습니다. `timetable.py`의 `ESTIMATED`가 S5694의 강동 출발을 20초 늦추고, S5153은 강일 출발부터 하남검단산 도착까지를 30초에서 1분 늦춥니다. **이 시각은 공개된 값이 아니라 앞뒤 열차의 역간 시간과 정차 시간으로 어림한 시각입니다.** 원본의 시각이 표에 적은 것과 다르면 고치지 않고 알립니다.

### 신분당선

[운영사 공지](https://www.shinbundang.co.kr/notice/notice1_view.jsp?viewNo=1358)의 2026년 11월 6일 역별 시각표 ZIP을 사용합니다. Poppler의 `pdftotext`가 필요합니다. 저장소 루트에서 다음 명령으로 신분당선만 다시 생성할 수 있습니다.

```sh
python3 scripts/seoul/timetable-shinbundang.py '역별 열차시각표1.zip'
node --test tests/timetable-extra.test.mjs tests/seoul-service.test.mjs
node scripts/seoul/audit-operations.mjs Kg
node scripts/seoul/audit-operations.mjs --ato Kg
```

평일 332편과 휴일 267편의 역별 출발 분, 정자행 여부를 맞췄습니다. DX 번호, 역과 역 사이의 운행 연결, 도착 및 초 단위 시각은 게임용 추정입니다.

## 모바일과 설치 검사

두 터미널에서 각각 배포본과 검사를 실행합니다. 기존 개발 서버와 다른 포트를 사용합니다.

```sh
npm run build && PORT=5297 npm start
```

```sh
PORT=5297 node scripts/seoul/check-pwa.mjs
```

검사에는 Playwright의 Chromium을 사용합니다. 설치 안내, 닫은 뒤 재방문, 수동 열기, 설치된 화면, 앱 아이콘과 오프라인 홈 재시작을 검사합니다. iOS와 Android의 브라우저 환경과 설치 이벤트는 모의합니다. 설치 후 실제 기기에서 아이콘과 독립 실행을 별도로 확인하세요.

개발 서버에서 주행 중 조작계가 3D 화면을 가리는 비율을 기기별로 잽니다. 방법과 목표는 [모바일 화면 설계](../../docs/mobile-immersive-ui.md)에 있습니다.

```sh
MIN=90 node scripts/seoul/check-immersion.mjs
node tests/changeover-hud.browser.mjs
```

## 일반열차와 고속열차

2026년 11월 3일 적용 KTX·일반열차 시각표 엑셀 파일 두 개가 있는 디렉터리를 지정합니다. 변환에는 Python과 openpyxl이 필요합니다.

```sh
python3 scripts/seoul/intercity.py "$RAIL_TOOLS/timetable/timetables/latest"
node --test tests/intercity-data.test.mjs tests/conventional-model.test.mjs tests/emu-ktx.test.mjs tests/ktx-model.test.mjs
```

일반열차와 고속열차의 정차 시각은 노선도에서 탑승하는 수도권 전철 시각표와 별도입니다. 분기역을 벗어나 다른 노선으로 계속 운행하는 모습은 표시하지 않습니다.

## 구조물과 지형 검사

```sh
node scripts/seoul/audit-curves.mjs --services
node scripts/seoul/audit-gradients.mjs
node scripts/seoul/audit-structures.mjs
node scripts/seoul/audit-envelope.mjs --services --jobs 4
node scripts/seoul/audit-envelope.mjs --stations --jobs 4
node scripts/seoul/audit-envelope.mjs --yards --jobs 4
node scripts/seoul/audit-envelope.mjs --stations --between K210 K211 Kd
node scripts/seoul/audit-loose-ends.mjs
node scripts/seoul/audit-cuts.mjs --runs K4 Kd
node scripts/seoul/audit-tunnel-cover.mjs --runs
node scripts/seoul/audit-turnouts.mjs K1 K9
node scripts/seoul/audit-ocs.mjs
node scripts/seoul/audit-road-grade.mjs
```

각 명령은 계통과 방향별로 JSON 행을 출력합니다. `audit-cuts`는 옹벽 뒷면이 땅에서 3 m 넘게 드러난 길이(`bare`), 거꾸로 땅이 옆 구조물보다 1 m 넘게 높은 길이(`open`), 옹벽 안쪽 면 앞에 땅이 남은 길이(`ledge`), 선로 옆 5 m 밖까지 땅이 뚫린 길이(`hole`), 옹벽 안에서 땅이 선로에 걸린 길이(`buried`), 도로나 보도가 열차가 지나는 공간에 들어온 길이(`roads`)를 냅니다. `audit-tunnel-cover`는 땅 위로 나온 터널 지붕을 4 m마다 찾고, 흙이나 콘크리트로 덮인 길이(`covered`), 산악 갱구의 둑이 덮는 길이(`mountain`), 그대로 드러난 길이(`exposed`)를 표준 오류로 냅니다. 곡선 검사는 곡률 변화량, 급하게 꺾이는 길이, 짧은 S자 수와 최소 반경을 맞춤 전후로 비교합니다. `--base <다른 작업 폴더>`는 이전 판과 견주고 `--spots`는 손볼 곳을 나열합니다. 방법과 결과는 [평면선형 문서](../../docs/seoul-alignment.md)에 있습니다. 구조 검사는 지정한 고가와 교량의 상판, 받침, 방음벽 등 연결점을, 가선 검사는 접촉선과 집전판 위치를 비교합니다. `audit-envelope`는 장면이 실제로 내보내는 도형을 재서, 열차가 지나는 공간에 들어온 구조물(`hit`), 레일의 틈(`gap`)과 어긋남(`step`), 90 m 넘게 3.5 m보다 가까운 두 선로(`close`), 분기기 없이 나타나거나 사라지는 선로(`jump`), 노반 없는 레일(`bare`)을 구간별로 한 줄씩 냅니다. `--services`는 급행과 분기 계통까지, `--stations`는 승강장 구조물, `--yards`는 본선에 붙는 측선을 더합니다. `--between <역> <역>`은 두 역(번호 또는 이름) 사이만, 전체를 검사할 때와 같은 60 m 칸으로 잽니다. 두 역을 지나는 운행이 없으면 오류로 끝납니다. `audit-loose-ends`는 다른 선로에 닿지 않고 끝나는 측선을 찾습니다. `audit-turnouts`는 그려진 레일에서 찾은 분기기와 음향이 쓰는 분기기 목록을 비교합니다. 성수 동쪽 구내의 건넘선은 레일을 다른 방법으로 그려 `not drawn`으로 나옵니다. 도로는 지상 선로 근처의 경사율(%), 동일한 노드의 높이 차와 도로 중심의 지표면 침범을 셉니다. 철로의 구배 단위는 ‰입니다. 서로 다른 운행 조건에서 같은 구간을 여러 번 검사할 수 있습니다.

## 주야간 비교

개발 서버를 실행하고 다음 명령을 사용합니다. 동일한 카메라와 열차 위치에서 조명만 바꿔 촬영하고, 화면이 비어 있거나 브라우저 오류가 있으면 실패합니다. 준비된 모든 지점을 검사하려면 첫 명령에서 노선 인자를 생략합니다. 지원하는 검사 지점은 스크립트의 samples 목록입니다.

```sh
node scripts/seoul/check-day-night.mjs K7 Ke
WEATHER=rain QUALITY=low node scripts/seoul/check-day-night.mjs
node scripts/seoul/check-intercity.mjs
node tests/changeover-hud.browser.mjs
```

일반열차는 월요일 특정 시각을 지정해 6종을 촬영합니다. 시각표 시각과 조명은 서로 독립적으로 설정합니다. 출력 경로는 각각 `outputs/seoul/lighting`과 `outputs/seoul/intercity`이며 `CAPTURE_DIR`로 바꿀 수 있습니다.

## 서울 버스

서울시 공개자료 두 파일을 준비합니다. Python의 openpyxl, requests, shapely가 필요합니다. 노선 유형과 기종점은 실행 시 TOPIS에서 읽으므로 자료 시점에 따라 바뀔 수 있습니다.

```sh
python3 scripts/seoul/bus-routes.py '서울시버스정류소위치정보(20261102).xlsx' '서울시버스노선별정류소정보(20261102).xlsx'
node --test tests/bus-*.test.mjs tests/road*.test.mjs tests/storefronts.test.mjs
```

## 종점과 탈선 검사

개발 서버를 실행하고 다음 두 명령을 별도 셸에서 실행합니다. Chrome 경로는 환경변수 `CHROME`으로 지정할 수 있습니다.

```sh
node scripts/seoul/check-derailment.mjs
node tests/incident-hud.browser.mjs
```

첫 검사는 키보드 입력만으로 장암 출발 과속, 탑석 출발 차막이 충돌, 청산 출발 비상제동 회피, 도봉산·신포·동인천 출발 종점 방호를 검사합니다. 화면은 `outputs/seoul/derailment`에 저장합니다. 두 번째는 브라우저에서 경고·충돌·차막이 직전의 상태를 설정하고 운행 종료, 재시작과 노선도 복귀를 확인합니다. 열차 접촉은 마주 오는 차체를 의도적으로 겹쳐 검사합니다.

## 차량 외형과 양쪽 출입문

개발 서버를 켜고 다음 명령을 실행합니다. 첫 명령은 36개 선택지의 전후면과 좌우 문 개폐 상태를 `outputs/seoul/fleet`에 저장합니다. 양쪽에서 문을 열기 전과 후의 렌더 결과가 같거나 브라우저 오류가 있으면 실패합니다. 두 번째 명령은 지정한 차량만 검사하는 예입니다. 마지막 명령은 선택 화면의 WebP를 새로 만듭니다.

```sh
node scripts/seoul/previews.mjs --inspect
node scripts/seoul/previews.mjs --inspect 2 2S 2D c d
node scripts/seoul/previews.mjs
```

## 선로 하부와 도심 공백

측선은 지상 배경선 노반 양 끝과 모서리, 본선은 승강장과 전용 교량 등을 구분한 뒤 4m 간격으로 조사합니다. 지도에 있는 교량과 계산상 높이를 구분해 보려면 한국 OSM 추출본을 두고 `--osm`을 지정합니다. 수치에 계통과 방향별 중복이 있습니다. 선로가 실제 지면에 놓인 높이를 측량한 값은 아닙니다.

```sh
node scripts/seoul/audit-sidetracks.mjs > .cache/sidetracks.jsonl
PYTHON=.venv/bin/python node scripts/seoul/audit-rail-ground.mjs --express --osm > .cache/rail-ground.jsonl
```

인접 건물은 40m 격자, 수목은 16m 격자를 사용합니다. 건물·상가·지형·위성 입력 자료에 더해 `scipy`와 [GlobalBuildingMap](https://doi.org/10.14459/2024MP1764505.002)의 ASIAEAST 타일 `.cache/geo/GBM_v1_e125_n40_e130_n35.tif`가 필요합니다. `--check-map`은 표본의 실제 건물 도형 여부를 온라인으로 확인하므로 생성과 분리해 실행합니다. 건물 보강 후 수목 후보를 계산합니다.

```sh
python scripts/seoul/audit-voids.py --report .cache/voids.json --write
python scripts/seoul/audit-voids.py --check-map .cache/voids.json --samples 20
node scripts/seoul/audit-woodland.mjs --before > .cache/gaps.jsonl
python scripts/seoul/woodland.py .cache/korea.osm.pbf .cache/gaps.jsonl native/assets/data/seoul-woodland.bin
node scripts/seoul/audit-woodland.mjs > .cache/remaining.jsonl
```

지붕이 다닥다닥 붙은 주택가는 3 m 해상도의 건물 지도에서 한 덩어리로 보여 `audit-voids.py`가 건물 자리를 정하지 못합니다. `roof-lots.py`는 이런 곳에 OSM 길을 따라 필지를 늘어놓고, 바닥의 72% 이상이 건물로 표시된 자리만 남깁니다. 농지, 물, 공원, 주차장, 공사장, 선로와 도로를 피하는 검사는 `audit-voids.py`와 같습니다. 집의 크기와 배치는 추정이며 실제 필지가 아닙니다. `audit-voids.py --write`가 자료를 새로 쓰므로 그 뒤에 실행합니다.

```sh
python scripts/seoul/roof-lots.py Kc KcS Kf KfG Kj --write
```

지하역 둘레의 시가지도 건물 자료가 거의 비어 있습니다. `--stations`를 붙이면 선로 대신 지하역 승강장에서 260 m 안쪽을 채웁니다. 지상 선로에서는 `audit-voids.py`와 같은 거리를 비웁니다. 놓는 순서는 다음과 같습니다.

1. OSM에 윤곽이 있으나 장면 자료에 없는 건물. 출구에서 4 m를 비웁니다.
2. 큰길가 앞줄의 상가. 나란한 차도를 더한 폭이 14 m 이상인 길에 폭 13~20 m, 3~9층으로 놓습니다.
3. 나머지 필지의 집. 2~5층입니다. 추정 건물은 모두 출구와 길가 승강기에서 12 m를 비웁니다.

층수는 높이 자료가 있는 비아파트 건물의 분포(큰길가 앞줄의 가운데 값 18 m, 뒷줄과 안쪽 11~12 m)에 맞춘 추정이고, 한 채 한 채의 실제 높이가 아닙니다. 출구에서 4 m 안에 걸린 예전의 채운 집은 지웁니다. 지하 구간이 있는 노선 전부에 적용했습니다. 출구 자료를 늘린 뒤에는 새 출구와 겹치는 집이 없는지 다시 봅니다. 이미 채운 필지 위에는 다시 놓지 않으므로 값을 바꿔 다시 만들 때는 앞서 채운 줄을 먼저 빼야 합니다.

```sh
python scripts/seoul/roof-lots.py K1 K1S K1D K2 K2S K2D K3 K4 K5 K5M K6 K7 K8 K9 Ka Kb Kc Kd Kf Kg Kh Ki Kj Kl Kn Kk Km --stations --write
```

## 강과 원경, 드론과 걷기

`satellite.py`의 DEM과 토지피복을 준비한 뒤 아래 순서로 한강 본류·중랑천·영종대교 수역과 주위 산지를 만듭니다. 중랑천은 장암에서 서울숲까지 이어지며, 수위는 물길 안 DEM의 낮은 값을 따라 추정하고 합류부에서 한강과 맞춥니다. 원경의 건물은 지상 구간에 쓰는 건물과 도로 데이터에서 꺼내 쓰며, 주요 건물과 다리는 전용 모형을 사용합니다.

```sh
python scripts/seoul/han-water.py .cache/korea.osm.pbf
python scripts/seoul/hills.py
```

개발 서버를 켠 상태에서 다음 명령으로 지상·지하, PC·모바일 크기에서 8번 드론, 9번 걷기, 0번 날기 시점 진입, 이동, 초기화, 복귀와 노치 유지를 확인합니다. 2호선에서는 한양대역 승강장에서 거리로 나갔다가 다시 걸어 들어갑니다. 뒤에 `K1 K7`처럼 계통을 지정하면 해당 조건만 실행합니다.

```sh
node scripts/seoul/check-launch.mjs
node scripts/seoul/check-flight.mjs
```

`audit-walk.mjs`는 브라우저 없이 실제 역 형상 위에서 모든 역을 확인합니다. 승강장에 설 수 있는지, 계단 끝까지 걸어갈 수 있는지, 출입구로 들어가 승강장에 닿고 다시 나올 수 있는지 봅니다. 출입구 자료가 없는 역의 입구 자리는 `place-entrances.mjs`로 찾습니다.

```sh
node scripts/seoul/audit-walk.mjs K2 --only 한양대,뚝섬 --show
node scripts/seoul/place-entrances.mjs --part 0/6 > rows.json
node scripts/seoul/place-entrances.mjs --merge rows.json
```

개발 서버에서 원경의 지형과 주행 시점이 맞물리는 구간을 다음과 같이 검사합니다. 첫 명령은 38계통의 대표 위치에서 저·고화질별 근경 인계점을 확인합니다. 두 번째와 세 번째는 이촌·옥수·자양에서 맑은 낮·밤과 안개를 비교하고 건물, 랜드마크, 교량을 숨긴 화면과의 차이를 픽셀 단위로 계산합니다.

```sh
node scripts/seoul/audit-far-corridor.mjs
QUALITY=low node scripts/seoul/check-icons.mjs
QUALITY=high node scripts/seoul/check-icons.mjs
```

## Rust 주행 계산과 운전실 조작 검사

기본 웹 빌드는 저장소의 `public/wasm/rail_core.wasm`을 사용합니다. Rust 소스가 바뀌면 루트에서 다음 명령으로 모듈을 갱신하고 주행을 비교합니다. Pages 빌드도 모듈을 새로 만듭니다. `--wasm`은 모듈을 불러오지 못하면 검사를 중단합니다.

```sh
rustup target add wasm32-unknown-unknown
cargo test --locked --manifest-path native/core/Cargo.toml
node scripts/seoul/build-wasm.mjs
node --test tests/wasm-dynamics.test.mjs tests/driving-keys.test.mjs tests/reverser.test.mjs
node scripts/seoul/audit-operations.mjs --wasm K1
node scripts/seoul/audit-operations.mjs --wasm --ato K2
```

개발 서버에서 다음 명령은 312025와 311047의 노치, 방향, 등화, 시점, FPS, WASM을 검사합니다. `CHROME`으로 실행 파일 경로, `PORT`로 개발 서버 포트, `CAPTURE_DIR`로 캡처 폴더를 지정할 수 있습니다.

```sh
node scripts/seoul/check-cab.mjs
```

`plazas.py`는 역 앞의 버스 차로, 주차장, 보도를 뽑아 `native/metal/src/port/data/plazas.json`에 176 m 타일로 나누어 적습니다. 입력은 OSM 추출본에서 도로, 철도, 주차장을 뽑아 `(종류, 번호, 태그, WKB)`로 담은 pickle이고, 도형은 지도 좌표(m)입니다. 둘째 인수로 폴더를 주면 역마다 확인용 그림을 그립니다. 역마다 포장 무늬와 바깥 테두리, 차양 자리는 파일 위쪽 `SITES`에 있으며 사진을 보고 정한 추정입니다.
