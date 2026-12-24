# 데이터·스크립트·시험·네이티브 공통부

크기는 디스크의 바이트 수다. 행 수와 열 구조는 파일을 직접 풀어 센 값이다. 웹 장면을 Node에서 실행한 수치는 "시험" 절에 적었다.

공통 좌표계(서울): x = (경도 − 126.978) × 88400 (동쪽 +), z = (37.566 − 위도) × 110990 (남쪽 +), 단위 m. 높이 y는 해발 m. 방위는 별도 표기가 없으면 밀리라디안(×1000). 타일 키 문자열은 `"i,j"`이고 i = floor(x/크기), j = floor(z/크기). `.bin`은 대부분 gzip 안에 JSON이며 예외는 cover, hills, city11, city13(이진)이다. 도쿄 자료는 원점(경도 139.75, 위도 35.68)이 다른 평면이라 섞어 쓸 수 없다.

## 데이터 파일

Metal 사용 열의 "사용"은 native/metal이 실행 때 읽거나 빌드 때 포함하는 것을 뜻한다. `package-metal.sh`는 seoul- 파일 10종(buildings, cover, dem, hills, han-water, infill, power, shops, streets, yards)만 앱에 복사하므로 새 자료를 읽게 되면 이 목록도 함께 늘려야 한다.

### 서울 지형·도시

| 파일 | 크기 | 형식(압축, 키, 행의 열 순서와 의미, 좌표계·단위) | 생성 스크립트 | 웹 사용처 | Metal 사용 |
|---|---|---|---|---|---|
| data/seoul.json | 966,695 | 비압축 JSON. 키는 계통 코드 37개(K9X는 없고 K9를 공유). 값 = `stops[[역번호, 한글, 영문]]`, `forward`/`back`[역간 구간][[x,z]…](0.1 m 반올림, 전 구간 합계 39,096점), `sections`[역별 선로 단면 문자열; R 일반선, P 승강장, L 완행, X 급행, S 대피, T 다른 철도], 선택 키 `fast`/`limited`/`north`/`south` = [방향별 [시작 역 인덱스, 구간들]] | extract.py(+metro.py) → layout.py(역번호, sections) | seoul/main.ts, seoul/network.ts, scene/road-signs.ts, index.html preload | 간접 사용. build.rs가 scripts/routes.mjs와 announcement.mjs를 Node로 실행해 표로 굽는다 |
| data/seoul-dem.bin | 1,578,334 | gzip JSON dict 386타일, 타일 4096 m. 값은 65×65=4,225개 정수 m, 행 우선(v*65+u), 간격 64 m, 오른쪽·아래 변은 이웃과 공유. 값 범위 −850~823(이상치가 있음) | satellite.py dem | scene/seoul-land.ts:SeoulLand.load, far-land.ts | 사용(scenery.rs). 웹의 shapeTerrain, roadGrade 절토는 별도 이식 대상 |
| data/seoul-cover.bin | 2,378,286 | gzip 이진. u32 LE 이름 JSON 길이(2,736) + 타일 키 배열 + 타일당 65,536바이트(256×256, 16 m 셀, 행=z). 값 0 기타, 1 수면, 2 수목, 3 농지, 4 풀·관목. 셀 수 7,386,176 / 1,558,279 / 11,697,504 / 2,849,089 / 1,805,848 | satellite.py cover | seoul/cover.ts:decodeCover, seoul-land.ts | 사용. 웹은 로드 뒤 riverCover로 하천·공원·농지를 다시 칠한다 |
| data/satellite/*.webp (386장) | 합 14,198,862 | 386×386 RGB WebP. 파일명 `i_j`, 4096 m 타일, 본 영상 384×384 + 사방 1텍셀 여유(UV offset 1/386, repeat 384/386). 약 10.7 m/텍셀. 키 집합이 dem·cover와 완전히 같다 | satellite.py(인자 없음) | seoul-land.ts 지형 material.map. 로드 뒤 material.color 0.61배, sRGB, 이방성 8 | 미사용. 지형 색 차이의 주원인 |
| data/seoul-hills.bin | 763,270 | gzip 이진, 603레코드. 각 i16 i, i16 j(4096 m 타일) + 33×33 u16 LE. 하위 13비트 = 표고+1024 m, 상위 3비트 = cover 분류. 간격 128 m. 실측 범위 −579~1,424 m. dem 타일과 겹치지 않는다 | hills.py | far-land.ts:decodeHills | 사용 |
| data/seoul-han-water.bin | 36,482 | gzip JSON. `han`, `jangam`, `tidal` 각각 `{banks, surface}`. 폴리곤[고리[[x,z]]] 구조로 첫 고리 외곽, 나머지 섬. banks 52 / 1 / 3폴리곤(3,028 / 117 / 111점), surface 34 / 1 / 0. surface는 둑 밑으로 14 m(한강)·13 m(장암) 넓힌 수면 | han-water.py | scene/riverside.ts:setHanWater, rivers.ts | 부분. `River::load`가 `han.banks`만 읽는다. `surface`, `jangam`(중랑천 상류), `tidal`(영종대교 바다)은 버린다 |
| data/seoul-buildings.bin | 3,364,376 | gzip JSON 277,736행. `[x, z, 폭, 길이, 방위 mrad, 높이 m, 용도, 층수, 동번호, 외곽]`. 길이 6(177,799), 8(57,881), 9(14,609), 10(27,447). 용도 0 미상, 1 아파트, 2 업무, 3 공장. 높이 0은 미상(204,808행)이며 실행 때 시드 난수로 추정. 외곽은 중심 상대 정수 m를 x,z 교대로 편 배열(월드 축) | buildings.py | scene/infill.ts, cityscape.ts, seoul-facades.ts:SeoulBlock | 부분. `Row<8>`로 읽어 동번호와 외곽 27,447개를 버린다. 성수와 한양대만 외곽을 쓴다 |
| data/seoul-infill.bin | 241,889 | gzip JSON 28,318행, 모두 8열로 buildings와 같은 순서. 용도 0 28,005 / 1 125 / 2 161 / 3 27. 높이 0은 14,067행 | audit-voids.py --write | scene/infill.ts에서 buildings 뒤에 이어 붙임 | 사용 |
| data/seoul-streets.bin | 7,396,604 | gzip JSON `[도로, 원경건물]`. 250 m 타일 dict. 도로 30,168타일 418,657행, 원경 6,174타일 34,311행. 열은 아래 별도 표 | roads.py | seoul-land.ts(roads, towers), distant-city.ts, street-*.ts, road-*.ts, far-corridor.ts | 부분. `Row<16>`까지 읽고 원경 건물은 배경 탑으로 쓴다. 열 16~24(모퉁이 절단, 횡단보도, 제한속도, 회전 차로, 버스, 도로명, 분리 여부)는 버린다 |
| data/seoul-yards.bin | 1,033,431 | gzip JSON dict 2,329타일(250 m) 119,107행. `[x1, z1, x2, z2]` 0.1 m, 최대 18 m로 나눈 지상 철로(터널·교량 제외) | yards.py | seoul-land.ts:sidetrack | 사용. 전주·옹벽·분기 높이 해석(sidetrack-support.ts)은 없다 |
| data/seoul-power.bin | 1,460,573 | gzip JSON `[지지물, 경간]`. 지지물 117,439행 `[x, z, 방위 mrad, 종류, 높이 0.1 m, 회선]`, 종류 0 추정 전주 114,186 / 1 배전 217 / 2 154 kV급 2,219 / 3 345 kV급 787 / 4 765 kV급 30. 높이 11.7~88 m. 경간 92,283행 `[지지물 a, b]` 인덱스 | powerlines.py | scene/powerlines.ts | 부분. 도로변 전주만 읽는다(`street_furniture.rs`). 전선과 송전탑은 없다 |
| data/seoul-road-features.bin | 212,470 | gzip JSON 12,949행 `[[x1,z1,x2,z2]×10 정수, 종류, 시작점에서 거리 0.1 m, OSM 노드]`. 첫 열은 streets 행의 좌표 조회 키. signal 4,895, junction 3,686, zebra 2,127, uncontrolled 1,598, hump 467, bump 79, rumble_strip 44, cushion 31, table 22 | road-features.py | scene/road-features.ts | 미사용 |
| data/seoul-shops.bin | 275,326 | gzip JSON 18,961행 `[건물 x, z, 면 0~3, 벽 방향 옵셋 m, 층(0=미상), 상호, 업종, 밀도 0~2]`. 옵셋은 −16~16의 4 m 단위. 업종 15종(restaurant 5,195 등). 건물 좌표가 buildings 행의 조인 키 | shopfronts.py | scene/shop-map.ts, shopfronts.ts, korean-cafes.ts | 사용(`shopfronts.rs`) |
| data/seoul-woodland.bin | 2,118 | gzip JSON dict 202타일(250 m) 224행 `[x, z]`, 16 m 셀 중심의 보충 수목 위치 | woodland.py(입력은 audit-woodland.mjs --before) | seoul-land.ts, woodland.ts | 미사용 |
| data/seoul-campus.json | 287,929 | 비압축 JSON 3,969행 `[OSM way, 종류, 폭 m, x1, z1, x2, z2, …]` 정수 좌표. service 1,670, footway 1,424, steps 510, path 187, residential 102, pedestrian 60, living_street 10, unclassified 6 | campus.py | scene/campus.ts:campusRoads(도로망에 합성) | 부분. 한양대 주변만 빌드 때 굽는다 |
| data/seoul-map.json | 1,419,381 | 비압축 JSON 4층 폴리라인 `[[x,z]…]`(정수 m, 22 m 단순화). 간선 19,901선 / 고속·자동차전용 12,117 / 강 665 / 한강·남한강·북한강 24 | map.py | seoul/map.ts(노선 선택 지도 캔버스) | 사용(도식 노선도) |
| data/service/K*-{0,1}.bin (36개) | 합 2,098,255 | gzip JSON. 파일명 = 노선 18종(1~9, a~i) − 요일(0 평일, 1 휴일). 총 13,792행 `[열차번호, 종별, 계통, 방향 1/−1, [[역 인덱스, 도착 초, 출발 초, 통과 초?, 추월 열차?, 추월 열차 출발 초?]…]]`. 영업일 자정 기준 초, 03시 전은 +86,400. 도착 0은 통과(첫 행 제외). 6열 행은 대피 추정. 계통별 행 수는 분기 때문에 원 운행 수보다 크다 | timetable.py, Kg만 timetable-shinbundang.py(종별 "일반·추정") | seoul/service.ts:readRuns, dispatch.ts, traffic.ts | 미사용. 시각표 운행과 주변 열차의 선행 자료 |

streets 도로 행의 열(뒤 열은 필요한 행에만 있고 길이는 9/14/16/22/24/25 중 하나, 행 수 67,827 / 148,539 / 20,232 / 47,980 / 23,318 / 110,761):

| 열 | 의미 |
|---|---|
| 0~3 | x1, z1, x2, z2 (m, 한 조각 최대 약 48 m. 분리도로는 0.1 m 값으로 옆으로 민 좌표) |
| 4 | 폭 m. 6 미만은 항상 길이 9 |
| 5 | 교량 여부(25,000행) |
| 6, 7 | 정방향, 역방향 차로 수 |
| 8 | 고속도로·자동차전용(65,108행) |
| 9 | 사슬 시드(0~8190). 교통·도색 위상에 사용 |
| 10 | 사슬 안 누적 거리 0.1 m |
| 11 | 횡단보도 0 없음 / 1 추정(6,310) / 2 OSM(12,622) |
| 12, 13 | 시작, 끝의 꺾임 각 ×100 rad |
| 14, 15 | 시작, 끝의 상판 들림 0.1 m(교량 38 = 3.8 m, 진입로에서 감소) |
| 16, 17 | 시작, 끝의 교차로 절단 길이 0.1 m |
| 18 | 횡단보도 중심 거리 0.1 m |
| 19 | 제한속도 km/h(0 미상) |
| 20 | 차로별 회전 표시 비트(차로마다 3비트, 좌1 직2 우4) |
| 21 | 버스 차로. road-survey.ts가 실행 때 2(중앙차로)로도 고친다 |
| 22, 23 | 도로명 한글, 영문(문자열, 이름 있는 행 31,817) |
| 24 | 1이면 분리도로로 옵셋한 행 |

원경 건물 행은 `[x, z, 폭, 길이, 방위 mrad, 높이 m]` 6열이다. Rust에서 streets를 끝까지 읽으려면 열 22~23이 문자열이므로 숫자 전용 `Row<N>`이 아닌 혼합 형식 역직렬화가 필요하다.

### 도쿄와 공용

| 파일 | 크기 | 형식(압축, 키, 행의 열 순서와 의미, 좌표계·단위) | 생성 스크립트 | 웹 사용처 | Metal 사용 |
|---|---|---|---|---|---|
| data/rail.json | 150,422 | JSON 14노선. `stops[{name,en,code,d,x,y}]`, `path[[x,y,d]]` | 저장소에 생성 스크립트 없음 | lines.ts(도쿄), scripts/prepare-feed.mjs | 미사용, 서울판 범위 밖 |
| data/courses.json | 417,579 | JSON 14노선 × 2방향. `path[[x,z,d]]`, `stops`, `zones[[d, 터널 0/1, km/h]]`, `profile[[d, 표고, 반길이]]`, `water` | 생성 스크립트 없음 | course.ts:loadTracks | 미사용. 서울의 같은 구조는 seoul/network.ts:departure가 실행 때 만든다 |
| data/city11.bin, city13.bin | 2,024,369 / 8,027,221 | gzip i16·u16 LE 스트림. 타일 머리 `z, X, Y, 층 수`, 층 `종류, 경로 수`, 경로 `점 수, (x,y)…` 4096단위. 45 / 80타일, 종류 1~11 | basemap.py | city.ts(도쿄 지도) | 미사용 |
| data/buildings.bin, sky.bin | 207,097 / 214,770 | gzip JSON 22,373행 `[x,z,폭,길이,방위,높이]` / 20,112행 `[x,z,폭,길이,방위,높이,지반고]` | 없음 | cityscape.ts(서울이 아닌 노선만) | 미사용 |
| data/riverside.bin | 20,035 | gzip JSON `banks`(폴리라인 2), `roads[이름,종류,차로,선]`(39), `buildings` 6열(1,688) | 없음 | riverside.ts:riverData(도쿄 T선 아라카와) | 미사용 |
| data/README.md | 2,837 | 도쿄 자료 설명 | 수기 | 없음 | 없음 |

### materials

JPG는 모두 1024×1024, Poly Haven CC0. 색은 sRGB, 노멀·거칠기는 선형이며 반복 래핑. `materials.ts`의 `names`와 `dim`(한 번 반복하는 m)이 재질 키와 파일을 잇는다. Metal은 다섯 종과 HDR 세 장을 줄여서 쓴다. 생성 스크립트는 없다(내려받은 원본).

| 파일 | 크기 | 형식(압축, 키, 행의 열 순서와 의미, 좌표계·단위) | 생성 스크립트 | 웹 사용처 | Metal 사용 |
|---|---|---|---|---|---|
| materials/concrete_wall_009_{Diffuse,nor_gl,Rough}.jpg | 626,688 / 518,536 / 766,943 | 재질 `cement`, 1.82 m | 없음 | scene/materials.ts | 사용(빌드 때 512px로 줄여 포함) |
| materials/concrete_slab_wall_02_* | 595,743 / 600,256 / 490,002 | `liner`, 2.1 m | 없음 | 같음 | 미사용 |
| materials/concrete_floor_03_* | 1,184,196 / 1,105,067 / 914,332 | `bed`, 2.5 m. Diffuse는 `patina`로 base·steel·rubber·paint·chrome·column·sleeper 셰이더에도 들어가므로 우선순위가 높다 | 없음 | 같음 | 사용(같음) |
| materials/gravel_floor_* | 1,327,302 / 1,538,430 / 697,340 | `stone`, 1.7 m, 노멀 1.25 | 없음 | 같음 | 사용(같음) |
| materials/granite_tile_03_* | 1,056,664 / 778,769 / 375,664 | `granite`, 1.8 m | 없음 | 같음 | 사용(같음) |
| materials/long_white_tiles_* | 619,644 / 651,009 / 491,268 | `tile`, 1.27 m | 없음 | 같음 | 사용(같음) |
| materials/interior_tiles_* | 694,562 / 414,639 / 521,038 | `porcelain`, 1.9 m | 없음 | 같음 | 미사용 |
| materials/metal_plate_02_* | 625,917 / 183,264 / 911,772 | `grime`, 2 m. `rail-web`도 색·노멀을 공유 | 없음 | 같음 | 미사용 |
| materials/gravel_floor_02_{Diffuse,nor_gl}.jpg | 1,240,441 / 1,545,680 | `track-ballast`. Rough 없음(0.94 상수) | 없음 | scene/ballast.ts:trackStone | 미사용 |
| materials/sparse_grass_diff_1k.jpg | 955,945 | 지형 잔디. 5.8 / 15.7(회전) / 74.2 m 세 축척을 셰이더에서 혼합 | 없음 | seoul-land.ts, gaehwa.ts | 미사용 |
| materials/dresden_station_night.hdr | 1,744,020 | Radiance RGBE 1024×512 정거환경. 역·터널 반사 환경 | 없음 | materials.ts `stationEnv` → world.ts PMREM | 사용(반사용으로 줄여 포함) |
| materials/kloofendal_38d_partly_cloudy_puresky.hdr | 5,294,817 | 2048×1024. 낮 하늘 배경과 낮 환경광 | 없음 | `sky` | 사용(같음) |
| materials/qwantani_dusk_1_puresky.hdr | 3,858,804 | 2048×1024. 해질녘과 밤 배경 | 없음 | `darkSky` | 사용(같음) |

### art, audio, wasm, 기타

| 파일 | 크기 | 형식(압축, 키, 행의 열 순서와 의미, 좌표계·단위) | 생성 스크립트 | 웹 사용처 | Metal 사용 |
|---|---|---|---|---|---|
| art/riverside-trees.png | 2,346,614 | 1254×1254 알파 수목 아틀라스 2×2. alphaTest 0.31 | 없음 | seoul-facades.ts:loadSeoulTrees, rivers.ts | 사용(실행 파일에 포함) |
| art/posters.png | 2,510,661 | 1254×1254, 2×2 광고. 칸마다 offset +0.002, repeat 0.496 | 없음 | materials.ts `ad0`~`ad3` → openStation.ts, nine-station.ts | 미사용 |
| art/facades.png | 2,703,459 | 1254×1254 2×2 외벽. 서울도 항상 내려받지만 사용은 도쿄 cityscape.ts:facade. 서울 건물은 캔버스 아틀라스 | 없음 | materials.ts, cityscape.ts | 미사용(서울판에 불필요) |
| art/car-ads.png | 4,355,758 | 2048×2048 차내 광고 시트 2×4 | 없음 | train/printing.ts:carriageAds. 도쿄 차량에만 쓰이고 서울 차량 광고는 캔버스로 그린다 | 미사용, 범위 밖 |
| art/boulevard.png | 2,692,364 | 2172×724 벽화 | 없음 | 도쿄 G09 전용(`street-print`) | 미사용, 범위 밖 |
| art/photo/*.webp (14장) | 210,628~272,832 | 1500×850 도쿄 차량 표지 | 없음 | main.ts | 미사용, 범위 밖 |
| art/seoul/*.webp (36장) | 19,344~43,058 | 1100×430 알파, 게임 차량 모형 렌더. 이름은 계통 글자(`1`, `2S`, `9X`, `eX`, `311047`, `1G-5111` 등) | seoul/previews.mjs | seoul/main.ts 차량 선택 그림 | 미사용 |
| audio/field.wav | 9,361,992 | PCM16 스테레오 24 kHz, 2,340,487프레임(97.5초) | 없음 | audio.ts | 미사용. Metal은 절차 합성만 |
| audio/regions.json | 1,162 | `{rate:24000, regions:{이름:[시작 프레임, 프레임 수]}}` 23개 구간(vent, platform, roll, rail, roar, draft, pass, flange, friction, valve, breathe, release, chime, slide, shut, open, latch, switch, relay, thump, seam1~3) | 없음 | audio.ts, scripts/audio/render.mjs | 미사용 |
| audio/rail.js | 49,014 | `RailMixer` 클래스와 AudioWorklet. DOM 없이 Node에서 그대로 실행된다 | 수기 소스 | audio.ts | 미사용. 음향 기준값 생성기로 쓸 수 있음 |
| wasm/rail_core.wasm | 653 | export: traction, resistance, rolling, acceleration, slew, velocity, travel(+ memory) | seoul/build-wasm.mjs | seoul/dynamics.ts | 같은 Rust crate(native/core)를 직접 링크 |
| icons/* , mark.svg, seoul.webmanifest, robots.txt | 14,738(192) / 43,011(512) 등 | PNG 180, 192, 512, maskable 512, SVG, PWA 선언 | 없음 | index.html, install.ts, 서비스 워커 | 512 PNG를 패키징 아이콘으로 사용 |
| licenses/* | 69,023(seoul.md) 등 | 출처와 이용 조건 | 수기 | 앱의 자료 출처 링크 | seoul.md와 data.md를 앱에 복사. 음원을 쓰게 되면 audio.md도 넣어야 한다 |

public 밖에 있지만 장면 자료로 쓰는 JSON: `native/metal/src/port/data/height.json`(18,167, heights.py), `portals.json`(9,573, portals.py), `bus-stops.json`(208,730, bus-routes.py), `intercity-data.json`(111,142, intercity.py), `native/metal/src/port/data/transfer-doors.json`(11,532). 앞의 둘은 routes.mjs를 거쳐 Metal에 반영되고, 나머지 셋은 반영되지 않는다.

## 스크립트

### 웹을 브라우저에서 강제로 맞추는 공통 방법

배포본에는 디버그 전역이 없다. 개발 서버(`npm run dev`, 127.0.0.1:5287)에서 Vite가 주는 `/src/game.ts` 응답을 그 탭에서만 고쳐 게임 객체를 꺼낸다. 배포본(`npm start`)은 번들이라 이 방법이 통하지 않는다.

```js
await page.routeWebSocket(/.*/,()=>{})            // Vite HMR이 도중에 모형을 바꾸지 못하게
await page.addInitScript(p=>localStorage.setItem('ts:prefs:v1',JSON.stringify(p)),
  {quality:'high',weather:'clear',light:'day',muted:true,time:'12:00'})
await page.route(/\/src\/game\.ts/,async route=>{
  const response=await route.fetch()
  const body=(await response.text()).replace('begin() {','begin() {window.__g=this;window.__prefs=prefs;')
  await route.fulfill({response,body})
})
await page.goto(base+'/?'+new URLSearchParams({route:'K7',station:'자양',dir:'1'}))
await page.click('#drive')                         // #ride는 승객 모드
await page.waitForFunction(()=>['on','pause'].includes(window.__g?.stage))
await page.keyboard.press('h')                     // HUD 숨김
await page.evaluate(async ()=>{
  const g=window.__g,s=g.sim,w=g.world
  g.stage='pause'                                  // 시뮬레이션 정지, 렌더는 직접 호출
  window.__prefs.light='night'
  s.position=s.current.d+630                       // 음수 옵셋은 s.target.d 기준
  w.switchTo('drone'); w.updateSettings()
  for(let i=0;i<5;i++){w.render();await new Promise(r=>setTimeout(r,180))}
})
await page.screenshot({path:'out.jpg'})
```

- URL: `route`(K 코드), `station`(한글 역명 완전 일치), `dir`(1 또는 −1), `vehicle`(1호선 편성 312025, 311047, 312014, 5111). `lang`은 i18n.ts가 읽는다. 구간 옵셋, 시점, 날씨용 URL 인자는 없다.
- 환경: `ts:prefs:v1`의 `light`(real, day, dusk, night), `time`("HH:MM"), `weather`(clear, cloudy, rain, snow, fog), `quality`(auto, high, low), `terrain`, `roads`, `cars`, `passengers`, `shake`, `muted`, `assist`, `fps`, `mouseLook`. `time`이 비어 있지 않으면 `light`보다 우선하므로 주야를 `light`로 강제할 때는 `time`을 비운다.
- 시각: `sim.environmentStart`(UTC ms)를 바꾸면 주변 열차, 승객, 안내판 시계가 함께 바뀐다. check-intercity.mjs는 `Date.UTC(2026,0,4,15)+(time-s.elapsed)*1000`으로 월요일 자정 기준 초를 맞춘다.
- 카메라: `world.switchTo('cab' 'passenger' 'window' 'exterior' 'front' 'drone' 'free' 'glide')`, 시선 `world.rot.x/y`(rad), 시야각 가산 `world.fov`, 운전실 전후 `world.offset`. 절대 좌표는 free 시점에서 `world.flight.position.set(x,y,z)`, `flight.yaw=atan2(-dx,-dz)`, `flight.pitch=atan2(dy,hypot(dx,dz))`(check-icons.mjs).
- 읽기: `world.camera`, `world.scene.getObjectByName`, `world.renderer.info.render`, `world.film.render(scene,camera)`. 객체를 숨긴 화면과 차분해 실제로 보이는지 센다(check-icons, check-intercity).
- three 전역만 필요하면 `window.__THREE_DEVTOOLS__=new EventTarget()`의 `observe` 이벤트로 렌더러를 잡는다(check-performance). 이 방법은 배포본에서도 동작한다.
- 문은 `sim.doors=0..1`, 좌석은 `world.passengerChoice(량,착석)`(saloon-camera.browser.mjs). 자동 프레임을 끊으려면 begin 뒤에 `cancelAnimationFrame(this.raf)`를 한다(changeover-hud, incident-hud).
- 필름 그레인은 화면 좌표 해시라 시간과 무관하고, 품질 auto는 해상도가 변한다. 비교 촬영은 high 또는 low로 고정하고 `shake:false`를 준다.
- 환경 변수: `PORT`, `CHROME`, `CAPTURE_DIR`, `QUALITY`, `WEATHER`(스크립트마다 일부만 지원).

### 목록

| 스크립트 | 하는 일 | Metal 작업에서 재사용 |
|---|---|---|
| scripts/dev.mjs | Vite 개발 서버와 /api/live, /api/health | 기준 화면 촬영의 전제. 위 game.ts 주입은 이 서버에서만 가능 |
| scripts/build.mjs | 클라이언트·워커 빌드, 오프라인 목록, BASE_PATH | 없음. 데스크톱 앱 입력 생성 |
| scripts/preview.mjs | dist를 127.0.0.1에서 제공 | 배포본 확인용 |
| scripts/smoke.mjs | 도쿄판 조작 흐름(tokyo.html?photo=0) | 없음 |
| scripts/test-cab.mjs | 도쿄 운전대 캔버스 글자를 fillText 가로채기로 검사. `--trace` | 캔버스 호출을 좌표로 기록하는 기법을 글자 배치 기준값에 재사용 |
| scripts/prepare-feed.mjs | 도쿄 시각표 JSON 준비 | 없음 |
| scripts/basemap.py | 도쿄 벡터 지도 city11/13.bin | 없음 |
| scripts/audio/render.mjs | Node에서 `RailMixer`와 Simulation을 돌려 WAV 저장. `ride({code,station,dir,camera,seconds})`, 인자 `코드 역 시점 배속 경로` | 높음. 도쿄 network를 서울 `departure`로 바꾸면 audio.rs 대조용 기준 음원을 만들 수 있다 |
| scripts/live/check.mjs | 실시간 도쿄 공급원 점검(네트워크) | 없음 |
| scripts/live/toei.mjs | 도영 시각표와 휴일 갱신(네트워크) | 없음 |
| scripts/train/cushion.py | Blender 5.3으로 좌석 쿠션 메쉬를 만들어 정수 배열 TS로 저장(정점당 x,y,z,노멀 3,AO, 하나당 7개) | 정점 AO와 양자화 형식 참고 |
| seoul/README.md | 자료 갱신 순서, 검사 실행법, 좌표 정의 | 좌표·단위의 기준 문서 |
| seoul/extract.py | OSM 노선 관계에서 역간 선형을 뽑아 seoul.json 생성 | 자료 갱신만 |
| seoul/metro.py | extract.py가 쓰는 광역·급행 계통 병합표 | 자료 갱신만 |
| seoul/layout.py | 역번호와 선로 단면 문자열 추가 | 자료 갱신만 |
| seoul/portals.py | OSM 터널 속성으로 갱구 비율 portals.json | 자료 갱신만 |
| seoul/heights.py | 역 지반고·레일고 height.json | 자료 갱신만 |
| seoul/platforms.py | 승강장 방향 진단(.cache/platforms.json) | 없음 |
| seoul/timetable.py | 변환된 시각표를 service/*.bin으로, 대피 추정 포함 | 시각표 형식의 정의 |
| seoul/timetable-shinbundang.py | 신분당선 PDF에서 Kg 생성(도착·초는 추정) | 자료 갱신만 |
| seoul/intercity.py | 코레일 엑셀에서 intercity-data.json | 일반·고속열차 자료 형식의 정의 |
| seoul/bus-routes.py | 버스 정류소와 노선 bus-stops.json | 버스 표기 자료 |
| seoul/map.py | 노선 선택 지도 seoul-map.json | 메뉴 지도 이식 때 |
| seoul/buildings.py | 건물 footprint와 외곽 | 행 형식의 정의 |
| seoul/roads.py | 도로 사슬, 차로, 횡단보도, 분리도로, 원경 건물 | streets 25열의 정의. `clearance()` 상수는 seoul-roads.ts와 맞춰져 있다 |
| seoul/road-features.py | 신호·방지턱·횡단보도를 도로 행에 결합 | 행 형식의 정의 |
| seoul/campus.py | 대학 보행로와 계단 | 행 형식의 정의 |
| seoul/shopfronts.py | 상가를 건물 면에 배정. Node로 터널 구간을 얻음 | 행 형식의 정의 |
| seoul/powerlines.py | 송전선·전주 | 행 형식의 정의 |
| seoul/yards.py | 지상 측선 | 행 형식의 정의 |
| seoul/satellite.py | dem, cover, 위성 영상(인자 dem / cover / 없음) | 타일 규격의 정의 |
| seoul/hills.py | 12 km 원경 지형 | u16 비트 배치의 정의 |
| seoul/han-water.py | 한강·중랑천·영종 수역 | 폴리곤 구조의 정의 |
| seoul/woodland.py | 빈 수목지 보충 | 자료 갱신만 |
| seoul/audit-voids.py | 빈 터 분류, `--write`로 infill 생성 | 자료 갱신만 |
| seoul/build-wasm.mjs | native/core를 wasm32로 빌드해 public/wasm에 복사 | 공식 변경 때 웹과 동기화 |
| seoul/audit-curves.mjs | Node. 완화곡선 전후의 좌표, 방향 변화, 횡이동 비교. `--services` | 선형 기준값. routes.mjs의 4 m 보간 오차 점검에 활용 |
| seoul/audit-gradients.mjs | Node. 계통·방향별 최대 구배(한계 35‰), `--profile` | 구배·표고 기준값 |
| seoul/audit-ocs.mjs | Node. `wireGeometry`, `cuts`, `auditCourse`를 export. 접촉선 정점과 집전판 위치(mm) | 높음. 가선 정점 기준값을 바로 JSON으로 낼 수 있다 |
| seoul/audit-structures.mjs | Node. Batch를 상속한 Probe로 sweep 단면·상자를 기록해 상판, 방음벽, 받침 이음매 검사 | 높음. 고가·교량 단면 목록을 기준값으로 |
| seoul/audit-rail-ground.mjs | Node. 노반·교각 발이 지면에 닿는지 4 m 간격 검사. `--express --osm` | 높음. 지지 종류(bank, deck, han, river, platform, yard)와 교각 위치 기준값 |
| seoul/audit-sidetracks.mjs | Node. `scenery(key,dir)`(자료를 채운 SeoulLand)와 `audit`을 export | 매우 높음. 지형 높이 `land.ground(x,z)` 표본을 바로 뽑는 진입점 |
| seoul/audit-road-grade.mjs | Node. roadGrade 전후의 도로 경사, 마디 단차, 매몰 | 도로 높이 기준값 |
| seoul/audit-far-corridor.mjs | Node. three Scene에 FarCorridor를 만들어 원경 정점·이음 검사 | 원경 메쉬 기준값 |
| seoul/audit-woodland.mjs | Node. `SeoulLand.grove`가 놓는 나무 행렬을 가로채 빈 곳을 센다 | 수목 위치 기준값 |
| seoul/audit-operations.mjs | Node. 전 시각표를 Simulation으로 1초 간격 재생. `--ato`, `--wasm` | 정차·ATO·지연 기준값 |
| seoul/check-day-night.mjs | 브라우저. 98개 지점 × 낮/밤 짝 촬영, 카메라 좌표·draw call·삼각형 수 출력. 인자 계통, `WEATHER`, `QUALITY`, `CAPTURE_DIR` | 매우 높음. `samples`가 이미 검증된 포즈 목록 |
| seoul/check-intercity.mjs | 브라우저. 6종 일반·고속열차를 시각과 시선까지 고정해 촬영, 차분으로 가림 검사 | 주변 열차 이식 때 |
| seoul/check-icons.mjs | 브라우저. free 시점 절대 좌표 3곳에서 낮, 밤, 안개 촬영과 원경 층별 픽셀 기여 | 높음. 절대 좌표 카메라 주입의 예 |
| seoul/check-performance.mjs | 브라우저. rAF 간격, draw call, 삼각형, 메모리 | 성능 기준 |
| seoul/check-cab.mjs | 브라우저. 312025·311047 노치, 역전기, 등화, 시점, 시야각, 문, 부저 | 조작 동작 명세 |
| seoul/check-controls.mjs | 브라우저. 차량 선택, 분기 변경, BVE 키, 안내 방송 가로채기(`speechSynthesis.speak`) | 조작·방송 명세 |
| seoul/check-launch.mjs | 브라우저. 출발 시각, 마우스 시선, 숫자키 9개 시점 | 시점 명세 |
| seoul/check-flight.mjs | 브라우저. 드론, 자유, 비행 시점과 모바일 조작 | 비행 시점 이식 때 |
| seoul/check-environment.mjs | 브라우저. 시각·날씨 5종·표시 항목 UI와 촬영 | 날씨 이식 때 |
| seoul/check-service.mjs | 브라우저. 9호선 대피, 1호선 급행 시각표 탑승 | 시각표 운행 이식 때 |
| seoul/check-derailment.mjs | 브라우저. 과속, 차막이, ATS/ATC 종점 방호 6건 | 탈선·방호 이식 때 |
| seoul/check-pwa.mjs | 브라우저. 설치 안내, 오프라인 | 없음 |
| seoul/smoke.mjs | 브라우저. 전 계통 탑승과 전방·운전실 촬영 | 계통별 대표 화면 |
| seoul/previews.mjs | 브라우저. `makeTrain`만 렌더해 WebP 저장. `--inspect`는 편성마다 전면, 후면, 좌우, 문 열림 6장(760×620, 1400×480, FOV 27°) | 매우 높음. 차량만 따로 대조하는 고정 카메라와 조명 값이 코드에 있다 |

## 시험

### 실행 방식

- `npm test` = `node --test tests/*.test.mjs`. 209개 파일에서 Node 26.9에서 1,221건이 모두 통과했고 28초 걸렸다. `.browser.mjs` 4개는 여기에 포함되지 않고 개발 서버를 켠 뒤 각각 실행한다.
- TypeScript는 번들러 없이 Node의 형식 제거로 직접 import한다. 그래서 src는 생성자 매개변수 속성이나 enum 같은 변환이 필요한 문법을 쓰지 않고 `.ts` 확장자를 붙여 import한다. 예외는 `src/train/` 일부(shell, nose, index, printing 등)의 확장자 없는 import다. 시험 5개(automated-photo, handle-layout, line-one-photo, saloon-displays, train-exterior)는 `node:module`의 `registerHooks`로 `.ts`를 붙여 푼다. CSS import가 있는 game.ts, seoul/main.ts, install.ts는 그대로 실행할 수 없다.
- three는 실물을 쓴다(85개 파일이 직접 import). BufferGeometry, InstancedMesh, Matrix4, Raycaster는 WebGL 없이 동작하므로 정점·행렬·광선 검사를 실제 값으로 한다. 렌더러만 만들지 않는다.
- 데이터는 `gunzipSync(readFileSync(...))`로 직접 풀어 private 필드에 `Object.assign(land,{roads,raster,cover,yards})`로 넣거나, `t.mock.method(globalThis,'fetch',…)`로 파일을 돌려준다.

대역은 네 수준이다.

1. 재질 대역: `kit={has:()=>true,material:name=>Object.assign(new MeshStandardMaterial(),{name})}`. Batch가 요구하는 것은 사실상 이 두 함수(와 표지용 ownSign, dropSign, set, sign)뿐이다. 재질 이름이 메쉬에 남으므로 Metal 재질 번호로 옮길 수 있다.
2. Batch 대역: box, pole, rod, sweep, face, coord를 기록하는 객체를 넘기거나 `Batch`를 상속해 일부만 덮어쓴다(audit-structures의 Probe, airport-stations, open-station). 좌표 변환 전의 설계 치수(d, x, y, 폭, 높이, 길이)를 그대로 얻는다. 차량은 `CoachMesh`의 box, round, sheet, card, sticker, tube, rod를 같은 방식으로 가로챈다.
3. 캔버스 대역: 모든 메서드를 빈 함수로 돌려주는 Proxy에 `fillText`, `fillRect`, `measureText`, `createLinearGradient`만 정의하고, `globalThis.document={documentElement:{lang:'ko'},createElement:()=>({getContext:()=>ctx})}`와 `Path2D` 빈 클래스를 둔다. 글자와 위치만 기록하며 픽셀은 만들지 않는다. document를 설정하는 시험은 carriage-map, cab-reality, korean-cafes, shopfronts, train-identity, river-station-signs, nine-signs, station-wayfinding이다.
4. document 없음: 장면 코드 여러 곳이 `typeof document==='undefined'`이면 캔버스 무늬를 생략하거나 단색 재질로 바꾼다(gyeongwon-station, gyeongwon-verge, gyeongwon-river, korean-cafes, korean-stalls, yeongdeungpo, gwangmyeong, oksu-park, seoul-landmarks). 이 분기에서는 표지 면이 빠지므로 메쉬 추출 때는 document 대역을 넣어야 웹과 같은 형상이 나온다.

텍스처 픽셀을 실제로 만드는 시험은 없다. node_modules에 canvas나 skia 계열 패키지도 없다.

### 웹 장면을 Node에서 실행해 메쉬를 뽑을 수 있는가: 가능함(실제로 확인)

저장소 소스를 고치지 않고 실험용 스크립트로 실행했다. 첫 시도는 Surfaces, trackSection, Station, makeTrain, Skyline(SeoulLand 포함), Rivers를 따로 만드는 방식이고, 세 지점을 모두 처리하는 데 5.0초, 최대 메모리 1.3 GB가 들었다. 모든 정점이 유한한 값이었다.

| 지점 | 선로 600 m | 역 | 열차 | 도시·지형 | 하천 |
|---|---|---|---|---|---|
| K1 용산 | 631메쉬, 인스턴스 295,604, 8,944,517삼각형 | 56, 21,636, 426,964 | 35, 없음, 267,684 | 954, 69,067, 1,531,600 | 15, 24,752, 299,214 |
| K7 자양 | 249, 58,286, 2,031,386 | 60, 7,941, 148,790 | 37, 없음, 202,818 | 665, 42,629, 1,157,292 | 44, 3,945, 110,260 |
| K2 강남 | 170, 10,212, 237,840 | 56, 7,270, 156,232 | 37, 없음, 257,464 | 지하라 비활성 | 2, 없음, 2,190 |

둘째로 `RailWorld` 전체를 WebGLRenderer와 PMREMGenerator 대역으로 열었다. `open()`과 `render()`가 끝까지 실행되고 카메라, 조명, 안개까지 웹과 같은 코드로 계산된다.

| 포즈 | 준비+렌더 호출 | 보이는 메쉬 | 삼각형(인스턴스 전개) | 카메라 위치 | FOV |
|---|---|---|---|---|---|
| K1 용산 정차, cab, 낮 12시 | 2.6~3.4초 | 2,068 | 16,056,445 | (−1246.288, 25.040, 4092.680) | 68 |
| K7 자양 +630 m, drone, 낮 12시 | 1.9초 | 1,081 | 5,501,964 | (7589.567, 81.275, 4347.836) | 57 |

필요한 대역:

- `registerHooks`로 확장자 없는 import에 `.ts`를 붙이고, src가 import하는 `three`를 중계 모듈로 돌린다. 중계 모듈은 `export * from 실제 three`에 `WebGLRenderer`와 `PMREMGenerator`만 빈 동작으로 덮어쓴다(setSize, render, compileAsync, forceContextLoss, getRenderTarget, shadowMap, info, capabilities 등).
- `document`(createElement, createElementNS, fonts.load, documentElement.lang), `Path2D`, `location`, `localStorage`(ui.ts가 import 시점에 prefs를 읽으므로 가장 먼저), `matchMedia`, `devicePixelRatio`, `requestAnimationFrame`, `Request`(상대 경로를 받도록), `fetch`(public/ 파일을 돌려줌). 이미지 요소는 src를 받으면 load 리스너를 부르면 된다.
- `window`는 정의하지 않는다. `scene/intercity.ts:231`이 `typeof window`로 JSON import 방식을 고르므로 정의하면 Node에서 실패한다. 대신 canvas에 clientWidth, clientHeight를 준다.
- `prepare(true)`를 `station.pending`이 끝날 때까지 호출한다(RailWorld.open은 스스로 처리한다).

추출할 때 남는 일:

- 텍스처는 캔버스 대역이라 빈 그림이다. 표지판, 운전대 화면, 외벽 아틀라스의 픽셀은 브라우저에서 한 번 PNG로 뽑거나 Skia 계열 패키지를 개발 의존성으로 추가해야 한다. 웹 폰트(Noto Sans JP, Inter, Barlow, 서울·코레일 로컬 글꼴)가 결과를 좌우한다.
- `onBeforeCompile`로 넣은 셰이더는 메쉬에 없다. 재질 이름, 정점 속성(uv, color, finish, sectionData, tunnelFrame, sheet, afterDark, pane, railFinish, railSlide)을 함께 내보내고 WGSL을 손으로 옮겨야 한다.
- 도상 전체가 인스턴스(자갈, 침목)라 전개하면 지점당 550만~1,600만 삼각형이다. 인스턴스 행렬과 색을 그대로 내보내고 Metal에 인스턴싱을 넣는 것이 전제다. 전 노선을 미리 구우면 용량이 크므로 60 m 선로 구간, 역, 176 m·250 m·4096 m 타일 단위와 공유 형상 사전으로 나눈다. 높이와 절토가 계통·방향마다 다른 곳이 있어 지형과 도로는 계통별 캐시가 필요하다.
- 무작위는 `geometry.ts:random(seed)`(LCG: n = n×1664525 + 1013904223, u32/2^32)로 결정적이다. `Math.random`은 scene과 train에 없다. `Date.now`는 world.ts의 도쿄 분기, traffic.ts, materials.ts 기본 인자, simulation.ts:environmentStart에 있으므로 시각을 고정한다.
- 대역 캔버스의 `measureText`에 따라 글자 크기로 판 폭을 정하는 형상은 달라질 수 있다. 표지 치수는 실제 글꼴로 한 번 대조해야 한다.
- 문, 안전문, 손잡이, 등화, 주변 열차, 승객은 매 프레임 바뀐다. 정적 메쉬와 분리해 동작 식(Batch.slide의 이동량, railSlide 속성, setLamps)을 옮긴다.

판단: 정적 장면 형상은 손으로 다시 짜는 대신 이 방식으로 추출하는 편이 정확하고 빠르다. 적어도 격차 검증용 기준값은 브라우저 없이 지금 바로 만들 수 있다.

### 기준값(golden) 생성에 바로 쓸 수 있는 시험과 검사

| 영역 | 시험·검사 | 뽑을 값 |
|---|---|---|
| 선형, 구배, 캔트 | rail-curves, curve-spacing, seoul-spacing, circular-scenery, audit-curves, audit-gradients | Course.frame(d)의 x,y,z,yaw,pitch,roll, 선로 간격, 2호선 순환 경계 |
| 종방향 동역학 | wasm-dynamics, brake-blend, operations | 같은 입력열에 대한 속도·위치 배열 |
| 운전 조작 | driving-keys, reverser, handle-layout, ato-transition, changeover, derailment | 노치 전이표, 역전기 조건, 절연구간, 종점 방호 한계 |
| 운행 | seoul-service, dispatch, dispatch-boundary, drive-guide, audit-operations | 도착 순서, 목표 속도, 주변 열차 위치 |
| 선로·자갈 | ballast-detail, ballast, jungang-track, guro-yard, oryu-yard, yongsan-tracks | 궤간 1435 mm 내측, 침목 간격, 체결구 수, 자갈 범위 |
| 가선 | catenary, catenary-fit, catenary-types, rigid-ocs, shinbundang-ocs, cheongdam-ocs, audit-ocs | 접촉선 정점, 전주·브래킷 위치 |
| 구조물 | structure-joins, han-connection, cheongdam, magok, yeongjong, yongsan-flyover, guro-junction, audit-structures, audit-rail-ground | sweep 단면, 거더·교각 좌표 |
| 터널 | seoul-tunnel, mountain-tunnel, mountain-cut, nine-approach | 단면 종류와 구간, 갱구 |
| 역 | open-station, nine-station, gayang, jayang, oksu-station, gwangmyeong, sindorim, guro-station, gyeongin-station, yongsan-platform, namwirye, hanyang-platform, station-wayfinding | 승강장 면, 기둥·안전문 위치, 문 열림량 |
| 표지 글자 | river-station-signs, nine-signs, korean-signs, carriage-map, platform-screens, passenger-displays, metro-lcd, lcd, tgis-display, metro-display | fillText의 문자열, 좌표, 글꼴, 색 |
| 지형·하천 | terrain-surface, far-land, seoul-water, ttukseom, river-light, woodland, farms, audit-sidetracks(scenery) | ground(x,z), 물가 거리, 절토 높이, 수목 위치 |
| 도로·도시 | road-grade, road-junction, road-fleet, road-traffic, street-signals, street-trees, shopfronts, storefronts, facades-real, seoul-landmarks, seoul-icons, far-bridges, far-corridor, distant-city, audit-road-grade | 도로 마디 높이, 차량 위치, 신호 위상, 간판 배치, 원경 정점 |
| 차량 | train-K2~K9, train-Ka, Kc, Kd, KeX, Kf, Kg, Km, Ko, train-exterior, train-surface, line-one-photo, automated-photo, arex-stock, line5-train, agt, emu-ktx, ktx-model, conventional-model | 창·문 위치, 도장 띠, 등화 위치, 정점 수 |
| 객실 | saloon-displays, saloon-profile, saloon-priority, korail-saloon, airport-interior, seating-load, boarding, passengers | 좌석 간격, 손잡이 수, 승객 배치와 승하차 상태 |
| 시점 | flight, scenery, train-contact, derailment-motion | 카메라 위치, 차체 자세 |
| 음향 | traction-audio, audio, seoul-audio, derailment-audio, audio/render.mjs | 주파수, 대역 에너지, PCM |
| 날씨 | sky-weather, weather-rendering, bridge-weather | 강수 차폐, 안개·조명 계수 |

### 시험 파일 전체

대상은 src/ 기준으로 시험이 import하는 모듈이고, 검사 열은 `test()` 제목이다(제목이 많으면 처음 세 개와 전체 개수).

| 시험 | 대상 모듈 | 검사 |
|---|---|---|
| adaptive.test.mjs | scene/adaptive.ts | one hitch or hidden-tab gap does not lower resolution; quality recovers gradually to native after sustained overload; a slow scene interleaved with a short light interval does not oscillate |
| agt.test.mjs | train/fleet.ts, train/geometry.ts, train/agt.ts, scene/guideway.ts | driverless consists retain door pockets inside the body envelope; <code> tyre and guide roller meshes meet both running paths and vertical faces |
| airport-desk.test.mjs | train/geometry.ts, train/airport-desk.ts, train/airport-display.ts, train/fleet.ts, seoul/brake-blend.ts | AREX cab has three separately mapped displays with a swept right TCMS; AREX door side, speed, notch and per-car pressures follow the simulation |
| airport-interior.test.mjs | train/airport-interior.ts, train/geometry.ts, train/fleet.ts, train/lcd.ts, scene/passengers.ts | AREX LCD preserves airport-left orientation on both trips, clips to the service and switches languages; Arrival text follows the platform. The two lamp swatches follow the actual door states; AREX has eight door LCD panels, clear gangways, 480 mm seat pans and a lighter distant interior (외, 모두 4개 정의) |
| airport-stations.test.mjs | seoul/network.ts, course.ts, scene/airport-stations.ts, scene/openStation.ts, scene/way.ts | AREX underground terminal islands and overhead brackets, direction <dir> |
| announcement-scripts.test.mjs | seoul/network.ts, seoul/service.ts, course.ts, simulation.ts, seoul/announcement.ts | <key> selects the operator of each real through service at <from>; local and express Line 9 use opposite service grades only at express stops; named branches and station-specific transfer positions (외, 모두 9개 정의) |
| arex-stock.test.mjs | train/fleet.ts, train/geometry.ts, train/arex.ts | AREX 223, express 101 and Line 2 use separate six- and ten-car identities; AREX Seoul and airport ends reverse for partial services to Geomam; AREX cab retains a clear sloped windscreen, correct end plate and directional lights at either detail level (외, 모두 4개 정의) |
| arex-west.test.mjs | seoul/network.ts, course.ts, scene/arex-west.ts, seoul/track-spacing.ts, scene/catenary.ts | AREX retains the short underpass and both Susaek connector mouths, direction <dir>; AREX supports clear all four tracks and retain the contact wires, direction <dir> |
| ato-transition.test.mjs | seoul/network.ts, simulation.ts, course.ts | Changing from ATO standby to passenger mode still respects departure across midnight; Reopening the doors cancels the dispatch request, including after relocking; Taking control during ATO braking clears the automatic brake indication immediately (외, 모두 4개 정의) |
| audio.test.mjs | audio.ts, lines.ts, scripts/audio/render.mjs | all loops and cues fit inside the distributed PCM16 stereo bank; finite, bounded, non-mono audio for all lines and the branch; traction frequency rises with speed, and coasting reduces the powered order (외, 모두 7개 정의) |
| automated-photo.test.mjs | train/fleet.ts, train/geometry.ts, train/shell.ts, train/automated.ts, train/printing.ts | VAL 208, EverLine 105 and Sillim have independent sliding leaves and fixed glazing; light rail photographs match the printed ends and mirrored EverLine rear face |
| ballast-detail.test.mjs | course.ts, seoul/network.ts, scene/way.ts, scene/ballast.ts, scene/geometry.ts | Line 1 rail meshes measure 1435 mm inside at 14 mm depth in either direction; loose ballast stays clear of sleepers and rail feet across streamed section boundaries; opposite Line 1 road has four clips per tie with the cast shoulders and insulators in one near mesh (외, 모두 6개 정의) |
| ballast.test.mjs | scene/ballast.ts, scene/geometry.ts | scattered ballast follows the bank, hides at distance and frees its instance buffer |
| board-arrivals.test.mjs | scene/board.ts, seoul/service.ts | Line 2 fixes the strip at the platform and advances the train before arrival; rotated outer loop uses the raw timetable, rolls past midnight and skips self, reverse and through trains; Line 5 shared platform does not present a clipped branch as terminating at Gangdong (외, 모두 4개 정의) |
| boarding.test.mjs | scene/boarding.ts, scene/passengers.ts, scene/platform-access.ts | Exchange requires a full opening at the current stop, and alighters clear the doorway first; Early closure clears walkers, holds the queue and does not repeat a trip on reopening; At the final stop all standing riders leave and no one boards (외, 모두 12개 정의) |
| brake-blend.test.mjs | seoul/network.ts, seoul/brake-blend.ts, seoul/changeover.ts, train/fleet.ts, simulation.ts, course.ts | Motor car and trailer pressures account for the full requested service brake; Cutting regeneration out shifts effort to air and persists until explicitly restored; A neutral section temporarily suppresses regeneration independently of cut-out (외, 모두 4개 정의) |
| branch-display.test.mjs | seoul/network.ts, seoul/branches.ts, seoul/diagram.ts | northbound Line 1 continuations show the same Yeoncheon path only once; Line 2 diagram crosses City Hall without disconnecting or drawing a diagonal across the loop; shared Line 5 services use a dashed stroke only for the other branch (외, 모두 4개 정의) |
| bridge-weather.test.mjs | seoul/network.ts, course.ts, scene/bridges.ts, scene/yeongjong.ts, scene/weather.ts | Cheongdam shelters both tracks but leaves the south curve open, direction <dir>; Yeongjong upper deck and island ramp independently shelter the railway, direction <dir> |
| buffer-stop.test.mjs | seoul/network.ts, course.ts, scene/buffer-stop.ts, scene/geometry.ts, scene/way.ts | Only inbound trains at mapped track ends have a reachable contact position; Track chunks draw the pads once and terminate at the back of the frame |
| building-clearance.test.mjs | scene/building-clearance.ts, scene/cityscape.ts, scene/seoul-facades.ts | Mangu-ro at Hoegi retains the two rail-side homes without obstructing buses; a street extension, pedestrian lane or bridge does not clip a separate building; roof follows road setbacks, crosses tile edges and uses the facade height estimate |
| bus-routes.test.mjs | scene/bus-routes.ts, seoul/bus-stops.json | Seoul bus stops retain ARS IDs, published lane types and TOPIS assignments; Neighbouring bus stops remain separate across tile boundaries and river crossings; Bus numbers come from the closest matching stop and are stable for a lane |
| bus-shelter.test.mjs | scene/bus-shelter.ts, scene/seoul-roads.ts, scene/bus-routes.ts | bus shelters stay on the closest usable curb and shrink at junctions; median stops, bridges, freeways and the wrong side of a one-way road are omitted; streaming an adjacent cell first does not duplicate or steal a surveyed stop (외, 모두 4개 정의) |
| cab-detail.test.mjs | train/fleet.ts, train/metro-display.ts | Line 2 simulated panel lights track doors, actual speed and controller; three digital speed digits are zero padded and repeat the rounded LCD speed; Line 2 branches show one status per actual vehicle and match the selected service |
| cab-reality.test.mjs | train/geometry.ts, train/metro-desk.ts, train/printing.ts | each full-size and compact switch has its own live lens and legend, clear of the panel; rotated timetable geometry faces the driver and its normals follow the paper; paper responds to lighting while LCD remains backlit and both release their shared texture |
| carriage-map.test.mjs | seoul/network.ts, train/fleet.ts, train/carriage-map.ts, train/carriage-diagram.ts, train/printing.ts | the physical strip includes the complete service in either direction, independent of the booked stops; transfers reconcile the two Isu labels without connecting unrelated Yangpyeong or Sinchon stations; the long KORAIL diagram locates every network station and keeps distinct stations apart (외, 모두 10개 정의) |
| catenary-fit.test.mjs | seoul/network.ts, course.ts, scene/han.ts, scene/guro-yard.ts, scene/catenary.ts | Yongsan turnout wires stay in their clips and mast bases reach the fill, direction <dir>; Han bridge shoes follow outer girders and all six suspensions fit their beams, direction <dir>; Gyeongwon single-line auxiliary wires straddle each pole, direction <dir> (외, 모두 4개 정의) |
| catenary-types.test.mjs | seoul/network.ts, course.ts, scene/han.ts, scene/catenary.ts, scene/catenary-types.ts, scene/way.ts | separate portal pairs and steel feeder frames south of the Han, direction <dir>; open-line support families follow the physical corridor, direction <dir> |
| catenary.test.mjs | seoul/network.ts, course.ts, scene/catenary.ts, scene/han.ts | the inclined contact strip meets the wire throughout a span; all six catenaries meet at streamed seams and droppers hit both span wires; single-line poles keep their geographic side and terminate both overhead auxiliaries |
| changeover.test.mjs | seoul/network.ts, seoul/changeover.ts, simulation.ts, course.ts, scene/waysidePlan.ts | The two Line 1 sections follow the physical route in each direction; The cab passes each trackside board at the corresponding changeover event; Power can be selected at the warning but traction drops only inside the gap (외, 모두 7개 정의) |
| cheongdam-land.test.mjs | course.ts, scene/seoul-land.ts, seoul/cover.ts, seoul/network.ts, scene/riverside.ts | Cheongdam preserves Ttukseom park and a continuous Han channel in direction <dir> |
| cheongdam-ocs.test.mjs | scripts/seoul/audit-ocs.mjs, scene/bridges.ts, scene/catenary.ts, scene/way.ts | Both Jayang catenaries continue under the road to the Cheongdam tunnel, direction <dir>; Cheongdam bridge supports carry the wires below the highway and on the open curve, direction <dir> |
| cheongdam.test.mjs | seoul/network.ts, course.ts, scene/bridges.ts, scene/cheongdam.ts, scene/seoul-bridges.ts, scene/geometry.ts, scene/seoul-land.ts | Cheongdam lower level opens before the south tunnel, direction <dir>; Cheongdam piers reach the lower girder and share the same V spans, direction <dir>; mapped upper roads and traffic stay above the rail soffit in both directions |
| circular-scenery.test.mjs | course.ts, seoul/network.ts, scene/way.ts | The Wangsimni tunnel wraps around a Hanyang departure <dir> |
| concrete-weathering.test.mjs | scene/geometry.ts, scene/concrete-weathering.ts, scene/verge.ts | only wide Seoul bridge supports get a separate batch, including rotated shafts; cast and acoustic finishes reuse one lazy, repeatable mipmapped noise map per kit; <key> weathering follows the same wall through streaming seams and direction changes |
| conventional-model.test.mjs | train/intercity.ts, train/fleet.ts | <kind> has a bounded, reusable mesh per car with cab lamps and lit saloons |
| curve-spacing.test.mjs | seoul/network.ts, course.ts, scene/way.ts, seoul/track-spacing.ts | Line 1 raises the outer rail through successive bends <dir>; Gwanghwamun approaches the published R140 and raises the outside rail <dir>; Gyeongin local roads include the two express offsets just once <dir> (외, 모두 4개 정의) |
| derailment-audio.test.mjs | public/audio/rail.js, public/audio/regions.json, audio.ts | three impact patterns replace all queued cues, pan to the affected side and decay to silence; pause, mute, disposal and a missing foreground heartbeat cannot restart an impact; the immediate 1x frame stops PA, clears pending events and snapshots elapsed time |
| derailment-motion.test.mjs | scene/derailment.ts | the leading end drops first and the disturbance travels down the train; coupling points coincide through the slide in both travel directions on a graded straight; all ten cars settle with couplers aligned around a bend (외, 모두 5개 정의) |
| derailment.test.mjs | seoul/network.ts, course.ts, simulation.ts, scene/buffer-stop.ts | <key> sustained excessive speed ends a manual run without marking an arrival; <key> braking as the warning builds can avert derailment; contact with the physical terminal stops a train at the actual buffer, even on a long frame (외, 모두 8개 정의) |
| dispatch-boundary.test.mjs | seoul/network.ts, seoul/service.ts, seoul/dispatch.ts, seoul/calendar.ts, simulation.ts, course.ts | weekday and holiday markers meet each call and cross every segment in order; Seoul holidays switch at 03:00 KST including election and substitute dates; free driving keeps Friday trains past midnight and changes days at 03:00 KST (외, 모두 6개 정의) |
| dispatch.test.mjs | seoul/network.ts, seoul/service.ts, seoul/dispatch.ts, simulation.ts, course.ts | ATO runs for one stop after door lock, hands back at arrival and disengages on intervention; Timetable estimates respect dwell, terminal endpoints and both directions through City Hall; Scheduled dispatch holds for departure and displays canonical stations on a rotated loop (외, 모두 5개 정의) |
| distant-city.test.mjs | scene/distant-city.ts, scene/clearance.ts, scene/seoul-land.ts | the clear-weather skyline retains towers on low quality and yields to close geometry; footprint scans reject unbounded grid coordinates; DEM edge nodes use the previous tile when no adjacent tile exists |
| dobong.test.mjs | seoul/network.ts, course.ts, seoul/track-spacing.ts, scene/way.ts, scene/geometry.ts, scene/openStation.ts, scene/turnout.ts | Jangam uses the same platform face and the mapped single road through the depot turnout; Line 7 depot workshops stay fixed and Dobongsan has one roof over two side platforms |
| drive-guide.test.mjs | seoul/network.ts, course.ts, simulation.ts, seoul/drive-guide.ts, seoul/service.ts | 9호선 time targets use the actual pass rows on both tracks and keep the K9X offset; missing pass times use the fraction of the booked leg, including midnight; free express shows an ETA and advances the pass point independently of the next stop (외, 모두 5개 정의) |
| driving-keys.test.mjs | seoul/driving-keys.ts | center advances one detent from either side without crossing coast; separate master and brake handles interlock and full service never becomes EB; quick taps, OS repeats, competing holds, blur and end stops |
| emu-ktx.test.mjs | train/intercity.ts, train/emu-ktx.ts, train/fleet.ts | <kind> preserves KORAIL length, opposite end cabs and three shared car meshes; Eum carries upper gold piping and Cheongryong lower gold bands, with different nose profiles |
| facades-real.test.mjs | scene/seoul-facades.ts, scene/seoul-landmarks.ts | Seoul Dragon City has an open sky bridge 110–130 m above grade in both tile ranges; Ichon Daelim stair bays retain the same painted head and base in the distance; Noryangjin market stays within its OSM block north of the railway by day and night (외, 모두 5개 정의) |
| far-bridges.test.mjs | course.ts, seoul/network.ts, scene/bridges.ts, scene/riverside.ts, scene/far-bridges.ts, scene/han-crossings.ts, scene/road-grade.ts, scene/dongho-truss.ts, scene/seoul-bridges.ts, scene/magok.ts, scene/seoul-landmarks.ts, scene/geometry.ts | each crossing reaches both banks, also at the two divided bridges; the local road mesh occupies the bridge surface but crossing ramps keep their own supports; shore supports clear the transverse road strips in seoul-streets (외, 모두 11개 정의) |
| far-corridor.test.mjs | scene/far-corridor.ts, scene/seoul-land.ts, scene/bridges.ts, scene/far-bridges.ts, scene/guro-junction.ts, course.ts, seoul/network.ts | distant rails split at the exact tunnel limits even within one 60 m tile; distant siding and close mast use the actual horizontal length with no frame windows; both directions retain the six tracks across the Han and the shared northern single track (외, 모두 10개 정의) |
| far-land.test.mjs | course.ts, seoul/network.ts, scene/seoul-land.ts, scene/far-land.ts, scene/riverside.ts, seoul/cover.ts | the 128 m mountain grid covers every 12 km margin outside the active 64 m route DEM; far terrain shares every dry edge, remains below the Han and yields whole tiles to the detailed terrain; Yeongjong tidal channel remains below sea level in the distant airport terrain |
| farms.test.mjs | seoul/cover.ts, scene/fields.ts, scene/farmland.ts | snow retention samples the same shoreline on either side of a distant tile seam; embankments stay clear of both wheel tracks, including at negative parcel indices; no earth bund bridges a sharp fold in the rendered terrain (외, 모두 5개 정의) |
| flight.test.mjs | scene/flight.ts | drone orbits the moving consist and hands off to a stationary free camera; free flight moves by elapsed time, follows terrain and returns to the train on reset; tunnel drone stays ahead of the cab even without a surface map (외, 모두 10개 정의) |
| frequency.test.mjs | server/data/metro-service.json, server/timetable.mjs, server/rail.mjs | frequency model stores pooled statistics without individual train timings |
| gaehwa-yard.test.mjs | seoul/network.ts, course.ts, scene/geometry.ts, scene/way.ts, scene/gaehwa.ts | The depot lead connects the depot-side road to OSM 420058750 in both directions; All eight stabling tracks and the inspection hall are connected to the headshunt; Gaehwa depot slab clears both running roads and the lead joins in elevation <dir> |
| gayang.test.mjs | seoul/network.ts, seoul/service.ts, course.ts, scene/station.ts, scene/way.ts | Gayang <key> <dir> keeps four roads clear of the stairs and screen doors; Gayang overtake <dir> moves only the adjacent express doors on its own clock |
| geometry-quad.test.mjs | scene/geometry.ts | world quads share a swept mesh, with independent indices, winding and metre UVs |
| gimpo-transfer.test.mjs | seoul/network.ts, course.ts, scene/geometry.ts, scene/gimpo-transfer.ts | AREX non-stop services pass the same two closed banks of 32 doorways; <key> has opposite door sides across the two Gimpo transfer levels; <key> direction <dir> animates only the occupied Gimpo doors |
| grid-lines.test.mjs | scene/powerlines.ts | reversing a pole heading keeps all three wires on their insulators; street wires stop at the running line and adjacent yard tracks; all four tower foundations extend into sloping ground (외, 모두 4개 정의) |
| guil.test.mjs | course.ts, seoul/network.ts, seoul/service.ts, scene/geometry.ts, scene/guil.ts, scene/guro-junction.ts, scene/way.ts, scene/turnout.ts | Guil, four roads on two levels, <type> <dir> |
| guro-junction.test.mjs | seoul/network.ts, course.ts, scene/geometry.ts, scene/guro-junction.ts | Gyeongbu crosses over both Gyeongin pairs and every route clears the structures <dir>; Guro approaches join Guil at separate levels, with the correct opposing road <dir> |
| guro-passengers.test.mjs | seoul/network.ts, course.ts, scene/passengers.ts | Guro approach keeps a mid-exchange crowd off the tracks <dir>; Seoul express through tracks at Guro have no boarding queue |
| guro-profile.test.mjs | seoul/network.ts, course.ts | Guil puts only the westbound through local on the upper deck; Gyeongbu flyovers clear both lower Gyeongin tracks and the Gwangmyeong roads rejoin; the Yongsan short working keeps the same Guro faces across all route aliases (외, 모두 4개 정의) |
| guro-station.test.mjs | seoul/network.ts, course.ts, scene/geometry.ts, scene/guro-yard.ts, scene/guro-station.ts, scene/openStation.ts | Guro <line> <type> <dir>: five platforms, mid-platform crossing and separate south hall |
| guro-yard.test.mjs | scene/guro-yard.ts | stock scenery rails are excluded along the bend without clearing nearby streets or other lines; Guro uses the nine platform faces and two through roads from both directions; Sindorim keeps two island gaps across the six physical roads including the shuttle stop (외, 모두 4개 정의) |
| gwangmyeong.test.mjs | seoul/network.ts, course.ts, scene/geometry.ts, scene/gwangmyeong.ts, scene/openStation.ts, scene/way.ts, scene/waysidePlan.ts | Gwangmyeong platform tracks keep the same east–west order for both shuttle stop positions; Gwangmyeong hall has four unobstructed platforms, six bridges and overhead wire on all eight tracks |
| gyeongin-platforms.test.mjs | seoul/gyeongin-platforms.ts, seoul/network.ts | All 18 twin-island stations have local faces outside and express tracks inside; Incheon uses the terminal island, excluding the third face from regular service; Booked Gyeongin roads follow stops, including Guro locals and Gyeongwon rapids |
| gyeongin-profile.test.mjs | course.ts, seoul/network.ts, seoul/guro-profile.ts | Gyeongin <kind> preserves both Guil levels and checks each directional ramp |
| gyeongin-signals.test.mjs | seoul/network.ts, course.ts, simulation.ts, scene/geometry.ts, scene/wayside.ts, scene/waysidePlan.ts | Local and express heads both use Y/R/G, keeping their own proceed tint in either running direction; A booked leading train occupies its own road, clearing to caution in the next block and then proceed; An ordinary stop does not demand caution on the metro, another KORAIL branch or an ATP line |
| gyeongin-station.test.mjs | seoul/network.ts, course.ts, scene/station.ts, scene/gyeongin-station.ts, scene/way.ts | Gyeongin twin platforms and Gaebong crossovers (<kind>, <dir>) |
| gyeongui.test.mjs | course.ts, seoul/network.ts, scene/gyeongui.ts, scene/verge.ts | the Munsan and Susaek fans remain on the mapped side in both Gyeongui services; Wollong stack has one owner at a stream boundary and stable coordinates across directions; Pungsan cutting replaces both slopes and carries one footbridge above the wires (외, 모두 5개 정의) |
| gyeongwon-river.test.mjs | course.ts, seoul/network.ts, scene/geometry.ts, scene/way.ts, scene/gyeongwon-river.ts, scene/gyeongwon-road.ts, scene/gyeongwon-yard.ts, scene/gyeongwon-station.ts, scene/gyeongwon-verge.ts, scene/seoul-land.ts, scene/clearance.ts, scene/openStation.ts | The lower road stays continuous at Hannam’s east end, direction <c.dir>; Ichon to Hannam both running lines remain on the ground, direction <c.dir>; Church and pitch appear once across the adjoining track tiles, direction <c.dir> (외, 모두 10개 정의) |
| han-connection.test.mjs | seoul/network.ts, course.ts, scene/geometry.ts, scene/han.ts, scene/seoul-bridges.ts, scene/seoul-roads.ts | Han approaches agree with all six independently routed tracks; both Han travel directions close all four trusses over supported end beams; mapped overpasses keep their girders above the portal masts on all six routes (외, 모두 4개 정의) |
| han.test.mjs | seoul/network.ts, course.ts, scene/han.ts, scene/way.ts, scene/bridges.ts | Cheongnyangni express shares the local D road, Seoul express passes on C <dir>; Yongsan–Guro uses the same B/A alignment in all three timetables <dir>; <line> <type> <dir> uses its mapped Han bridge and continuous approaches (외, 모두 5개 정의) |
| handle-layout.test.mjs | train/fleet.ts, train/geometry.ts, train/handle-layout.ts, train/coatings.ts, seoul/stock.ts, train/cab.ts, train/nose.ts, train/automated.ts, train/shell.ts | the selected formation controls both cabs on each branch; positive power brings the grip toward the driver and twin brakes return power to neutral; separate rotary meshes clear the desk and never meet, including emergency (외, 모두 5개 정의) |
| hanyang-platform.test.mjs | seoul/network.ts, course.ts, scene/geometry.ts, scene/openStation.ts, scene/way.ts, scene/verge.ts | <key> HanDaeAp <dir> connects both islands overhead on a continuous bank |
| hanyang-yard.test.mjs | scripts/seoul/audit-ocs.mjs, scene/way.ts, scene/hanyang-yard.ts | Hanyang loops rejoin the running roads and the short spur ends on its bank <key> <dir> |
| hud-fps.test.mjs | hud.ts, ui.ts | FPS counts completed render intervals and excludes paused time |
| identity.test.mjs | lines.ts, identity.ts, ui.ts, dialogs.ts | the hosted build has no real-name switch or URL override; fictional presentation preserves station names, track order and feed keys; alerts, transfers and services use aliases, untouched credits stay available |
| incheon-terminal.test.mjs | course.ts, seoul/network.ts, scene/geometry.ts, scene/incheon-terminal.ts, scene/way.ts | Incheon streamed track has three staggered buffers and no rails through the exit, dir <dir>; Incheon animates only the booked face of the shared island, dir <dir> |
| intercity-data.test.mjs | seoul/intercity-data.json | KORAIL 2026-11-03 keeps one service calendar per passenger train number; Conventional services retain exact stops and roll past midnight; KTX stop patterns distinguish Gwangmyeong, Suwon and nonstop sections |
| intercity-photo.test.mjs | train/intercity.ts | 8224 has paired hose loops below the coupler and one lit inner bulb on each side; <kind> has distinct running lights and marker elements on both sides of the cab; ITX grille slots flank the centre seam, both EMUs have a low offset opening |
| intercity.test.mjs | seoul/intercity-data.json, seoul/network.ts, course.ts, scene/gwangmyeong.ts, scene/han.ts, scene/way.ts, scene/intercity.ts, train/intercity.ts | game clock honours KST, simulated time, timetable day and midnight; KTX and conventional services use only common corridors; Han crossing follows both main roads and clears the subway pair, direction <dir> (외, 모두 7개 정의) |
| jayang.test.mjs | course.ts, seoul/network.ts, scene/geometry.ts, scene/openStation.ts, scene/way.ts, scene/verge.ts, scene/ttukseom.ts | Jayang <dir> serves two separate exit groups and faces both platforms; Jayang <dir> has white PSD trim with a platform-side station header; Jayang north turnaround stays above the trains and matches the elevated loop endpoint |
| jungang-track.test.mjs | course.ts, seoul/network.ts, scene/way.ts, scene/catenary.ts, scene/jungang.ts, scene/turnout.ts | Jungnang uses the same deck, points and platform on both routes <dir>; Track mesh and overhead end together at both Jungnang switches <dir>; Only non-stop express runs use the inner Jungang main <dir> |
| jungang.test.mjs | seoul/network.ts, course.ts, scene/geometry.ts, scene/bridges.ts, scene/jungang.ts | the three surviving Yangsu trusses stay south of both running directions; western concrete viaduct stops at the tunnel mouth without a duplicate cycleway; mapped elevated sections clear the rails on each side of Yangpyeong and Guri |
| korail-front.test.mjs | train/fleet.ts, train/coatings.ts | Line 1 keeps distinct cab numbers with the same set ID on both ends; Line 1 and Woojin exterior finishes reuse the car texture across passes |
| korail-saloon.test.mjs | train/fleet.ts, train/geometry.ts, train/korail-seats.ts, train/seoul-saloon.ts | <number> bench envelope clears the doors and matches the passenger pitch; KORAIL passenger fittings and displays follow the selected vehicle generation |
| korean-cafes.test.mjs | scene/geometry.ts, scene/korean-cafes.ts | cafés align glass, serving windows and double-sided signs within the projected shop depth; reject low lintels, steep sites and protected corridors without a partial shop; one atlas per batch preserves Korean names, reuses brands and releases all private GPU resources |
| korean-signs.test.mjs | seoul/network.ts, scene/koreanSigns.ts, scene/signReadings.ts | station boards use the operator of the section, even on through routes; station labels use local readings and omit missing aliases; a screen door strip only identifies its station, the way out belongs on the stairs |
| korean-stalls.test.mjs | scene/geometry.ts, scene/seoul-land.ts, scene/korean-stalls.ts | <site> kiosks stay on the mapped frontage and off the carriageway; unmapped tiles and blocked frontages receive no substitute stalls |
| korean-verge.test.mjs | course.ts, seoul/network.ts, scene/clearance.ts, scene/seoul-land.ts, scene/seoul-roads.ts, scene/verge.ts | Gaehwa cutting excludes roadside crowns and shrubs crossing the wall in either direction; street planting uses terrain height over tunnels and checks the full crown against sidings; planting checks the full crown against water and adjacent road and siding tiles before streaming (외, 모두 7개 정의) |
| ktx-model.test.mjs | train/intercity.ts, train/fleet.ts, scene/catenary.ts | <kind> has two oppositely facing power cars, one bogie at every articulated joint; Contact strips clear the stagger and touch the model wire on canted corridors; Simultaneous departures share resources without sharing transforms or releasing a neighbour |
| language.test.mjs | i18n.ts, lines.ts, identity.ts, dialogs.ts, ui.ts, server/rail.mjs, server/timetable.mjs | URL, preference, browser and non-browser defaults in order; both locales use the same fictional line IDs and all stop names; through destinations, timetable trips and train categories use passenger-facing English (외, 모두 4개 정의) |
| lcd.test.mjs | train/lcd.ts, scene/board.ts | onboard LCD follows the doors, service calls and interchange table; platform board uploads on state change only and never invents a countdown; Line 5 door LCD alternates station, transfers, opening side and only the selected branch (외, 모두 4개 정의) |
| line-one-photo.test.mjs | train/fleet.ts, train/geometry.ts, train/korail.ts, train/printing.ts, train/shell.ts, train/equipment.ts | Line 1 crew access post divides only the two older windscreens; Only the Cube has set numbers on its two solid cab corners; Line 1 fully open doors leave the crew windows clear on both sides of both cabs (외, 모두 6개 정의) |
| line5-train.test.mjs | train/fleet.ts, train/line5.ts | set 501 keeps the same car identities when a Line 5 service reverses; Woojin six-seat bays stay clear of the door pockets and preserve wider end inserts |
| live-worker.test.mjs | server/live.mjs, server/feeds.mjs, server/rail.mjs, server/data/toei.json | generated Worker inputs match the map and the bundled Toei timetable; stream decoder preserves split UTF-8 characters and cancels oversized bodies; the hosted Worker rejects redirects without a second request (외, 모두 4개 정의) |
| live.test.mjs | server/live.mjs, server/rail.mjs, server/timetable.mjs | JST service day handles the last train, observed holidays and New Year; both day types have monotone times and positions on all 13 routes and the branch; published 2026 trunk and peak frequencies are reflected in simulated departures (외, 모두 12개 정의) |
| magok.test.mjs | course.ts, seoul/network.ts, scene/bridges.ts, scene/riverside.ts, scene/magok.ts, scene/geometry.ts | AREX Magok approaches, deck and surface clearance in direction <dir>; Banghwa arch follows the motorway rather than unrelated riverbank streets |
| metro-display.test.mjs | train/metro-display.ts, train/fleet.ts | location panel follows a continuous closed main loop or open route including branches; display clocks, directional stops and operating data derive from the selected service; only one occurrence is highlighted in a schedule with a repeated station (외, 모두 4개 정의) |
| metro-lcd.test.mjs | train/lcd.ts | Line 1 keeps destination, calls and transfers on the right, independent of ads; Line 2 alternates station, door and transfer pages beside a continuous ad; Line 2 uses the actual visit and direction at the 243 / 201 wrap and treats branches separately (외, 모두 6개 정의) |
| mountain-cut.test.mjs | course.ts, seoul/network.ts, scene/geometry.ts, scene/mountain-tunnel.ts, scene/verge.ts, scene/way.ts | Maseok east portal buries both flanks without filling the mouth or the village road; Sinnae road crossing has cover above the vault but below the roadway; Surisan double track and Cheongsan single bore merge back into the hillside |
| mountain-tunnel.test.mjs | course.ts, seoul/network.ts, scene/mountain-tunnel.ts, scene/geometry.ts, scene/way.ts | Rural double track has a continuous arch with both roads clear of columns; Metro tunnel in the centre of Seoul keeps its own structure |
| namwirye.test.mjs | seoul/network.ts, course.ts, scene/geometry.ts, scene/openStation.ts, scene/namwirye.ts, scene/way.ts, scene/catenary.ts | Namwirye has separate entrances, a covered crossing and window signs in both directions; Namwirye approach walls and masts are continuous over streamed sections, facing the same neighbourhood both ways |
| nine-approach.test.mjs | course.ts, seoul/network.ts, scene/way.ts, scene/openStation.ts, scene/seoul-tunnel.ts | Gimpo has single rectangular approaches, with no second road running into the end wall; Magongnaru and Dongjak identify all four platform faces for either train |
| nine-signs.test.mjs | course.ts, seoul/network.ts, scene/signs.ts | Gayang <key> <dir> identifies both local and express neighbours on each island; Both types of service are signed separately at station <code>; Shared station <code> retains adjacent wall names and adds an express door strip (외, 모두 6개 정의) |
| nine-station.test.mjs | seoul/network.ts, course.ts, scene/station.ts, scene/way.ts | <key> <dir> – door markings and suspended ceilings follow both express and local platforms; line 9 distinguishes recessed door pairs, linear lights and square ceiling panels |
| noryangjin-market.test.mjs | course.ts, seoul/network.ts, scene/geometry.ts, scene/noryangjin-market.ts, scene/seoul-landmarks.ts, scene/han.ts | the Noryangjin boundary stays north of the whole yard on <code> <type> <dir>; the city layer supplies one market with lit glazing after dark even outside the station batches |
| noryangjin-real.test.mjs | seoul/network.ts, course.ts, scene/station.ts, scene/han.ts | Noryangjin keeps low platforms 6 and 7 bare and signs on the street frontage (<type> <dir>) |
| ocs-continuity.test.mjs | scripts/seoul/audit-ocs.mjs, scene/way.ts | Contact profiles meet at portals, station roofs, Cheongdam and Gwangmyeong <dir>; Line 9 tunnel clamps and both collector strips follow the canted running road <dir>; An unelectrified roof is excluded from overhead contact counts |
| oksu-park.test.mjs | scripts/seoul/audit-sidetracks.mjs, scene/oksu-bank.ts, scene/oksu-park.ts, scene/riverside.ts | The Oksu underpass, ferry landing and Yongbi trail stay on the Han north cycleway; Dumo piers stand in the river, retaining the dry spit, gangway and north bank paths; Cycleway centre stripe has no duplicate or missing segments at 250 m tile edges (외, 모두 10개 정의) |
| oksu-station.test.mjs | seoul/network.ts, course.ts, scene/geometry.ts, scene/openStation.ts, scene/oksu-station.ts, scene/verge.ts, scene/way.ts, scene/bridges.ts, scene/catenary.ts | Oksu mainline barrel fits below the Line 3 deck in both directions; Oksu platforms have distinct roof trusses, wall and column signs, stairs and recessed wire mounts; The shared walkway follows the OSM bend and keeps its landing above the catenary (외, 모두 8개 정의) |
| open-station.test.mjs | seoul/network.ts, course.ts, scene/openStation.ts, scene/geometry.ts, scene/han.ts, scene/way.ts, scene/turnout.ts, scene/waysidePlan.ts, scene/catenary.ts | Fixed glass carries its operator mark on the passenger side of either platform edge; Yongsan and Noryangjin approach posts and platform extensions clear both running directions; Line 2 elevated sheds run across the track centre with a glazed ridge (외, 모두 7개 정의) |
| operations.test.mjs | lines.ts, course.ts, simulation.ts | 13 lines, Honancho branch, double Oedo visit and Y/F overlap; <code> <dir> end-to-end physical track and automatic stops; manual door interlock, traction and emergency brake, auto recovery (외, 모두 8개 정의) |
| oryu-yard.test.mjs | seoul/network.ts, course.ts, scene/geometry.ts, scene/way.ts, scene/gyeongin-station.ts, scene/oryu-yard.ts | Oryu <type> <dir> joins the running tracks, yard ladders and equipment stubs; <id> keeps Oryu leads outside the four tracks through the Gaebong crossover; the Oryu yard does not replace the generic railway on another line |
| pa-playback.test.mjs | public/audio/rail.js, public/audio/regions.json, seoul/announcement.ts, seoul/transfer-music.ts | missing Korean voice uses a caption plus the installed English voice, including door close; a silent or missing engine preserves the station and exit in both languages; a permanently empty voice list never invokes the platform default (외, 모두 13개 정의) |
| passenger-displays.test.mjs | train/transfer-doors.json, seoul/stock.ts, train/lcd.ts, train/passenger-transfer.ts, train/seated-load.ts | older Line 1 LED uses independent station and door rows, including a dark unknown side; Seohae and Incheon 1 repeat both screens with distinct clocks and station captions; Shinbundang has an independent door diagram, last stop animation and overhead caption (외, 모두 15개 정의) |
| passengers.test.mjs | scene/passengers.ts | Passengers keep their seats through body roll, car changes, camera moves and visibility toggles |
| platform-access.test.mjs | seoul/network.ts, course.ts, scene/station.ts, scene/platform-access.ts | Jayang has both lower concourses, direction <dir>; Oksu upper and lower platforms have opposite access slopes, direction <dir>; Gangnam uses the first tread of the modelled staircase, direction <dir> |
| platform-screens.test.mjs | scene/board.ts, scene/platform-screens.ts | equipment follows the station operator and the photographed Bokjeong exception; single-panel sites keep the information screen without an advertising half; Korail LED labels local trains on express tracks correctly and uses the next real call (외, 모두 14개 정의) |
| rail-curves.test.mjs | seoul/network.ts, course.ts, scene/way.ts, seoul/rail-curves.ts | short changes of heading ease off on both metro and light rail <dir>; station faces, sidings, surveyed structures and bridge alignments stay fixed <dir>; constant-radius control polygons and straight tangents remain unchanged (외, 모두 4개 정의) |
| rail-ground.test.mjs | course.ts, seoul/network.ts, scene/geometry.ts, scene/verge.ts, scene/way.ts, scene/rail-ground.ts, scene/jungang.ts, scene/oksu-bank.ts, scene/arex-west.ts, scene/turnout.ts | Ansan embankment and Banwol viaduct stay on opposite sides of their abutments <dir>; The outer toe follows its own terrain triangle on both sides <dir>; Suburban gravel joins the lower grassy slope before it meets the valley floor <dir> (외, 모두 16개 정의) |
| reverser.test.mjs | native/assets/data/rail.json, native/assets/data/courses.json, lines.ts, course.ts, seoul/network.ts, seoul/changeover.ts, simulation.ts | 서울 운전실 방향기는 한 칸씩 전환하며 전진에서만 출발과 ATO를 허용한다; 후진은 해당 운행 구간 안에서 실제 선형을 따라 5km/h로 제한된다 <dir>; 초과 후 직접 후진해 제동한 위치를 기록하고 역전기와 제동을 유지한다 (외, 모두 9개 정의) |
| rigid-ocs.test.mjs | course.ts, seoul/network.ts, scene/geometry.ts, scene/catenary.ts, scene/way.ts, scene/rigid-ocs.ts | Sari uses side posts between portals and shared tees on the platform, direction <dir>; AREX roof hangers match both terminal beams, direction <dir> |
| river-light.test.mjs | scene/rivers.ts, scene/bridges.ts, scene/seoul-land.ts, scene/riverside.ts, course.ts, seoul/network.ts | Dongjak keeps its side decks without rendering the same mapped roads underneath; the Gapyeong crossing spans the mapped water on both tracks before the tunnel; Seoul bridge reflections clip the submerged pier without clipping its deck in either direction (외, 모두 5개 정의) |
| river-station-signs.test.mjs | course.ts, seoul/network.ts, scene/signs.ts, scene/koreanSigns.ts | Jayang has a station number, two park names and different exits at each end <dir>; Oksu upper and lower platforms use separate KRIC signs <dir>; photographed wall signs preserve mounting proportions and station order <dir> (외, 모두 14개 정의) |
| riverbus.test.mjs | scene/riverbus-route.ts, scene/riverside.ts, scene/riverbus.ts | winter service has 32 sailings, a five-minute stop and both transfer directions at Yeouido; each floating terminal has an onshore gangway and replaces its old city footprint only; all four hull corners stay in the Han channel on fourteen directional legs (외, 모두 4개 정의) |
| road-commercial.test.mjs | scene/road-commercial.ts | <name> keeps the same bumper extent, roof, tail lamps and atlas plate at both ranges; the Porter Super Cab has an open load bed, 355 mm sides and a separate cab roof |
| road-features.test.mjs | scene/road-features.ts, scene/road-crossing.ts, scene/road-flow.ts | Road overlays use directed street edges and retain their OSM node provenance; The two stripe meshes tile the entire 3.6 m round-top hump without projecting beyond the kerbs; Only a marked pedestrian site gets walkers, with a countdown on wide signalled roads |
| road-fleet.test.mjs | scene/road-models.ts, scene/bus-routes.ts | each vehicle uses one indexed geometry with a valid shared atlas at both ranges; the outer face of every wheel is visible from its side of the street; local bus signs preserve leading zeroes on all four faces and show the TOPIS termini on the front (외, 모두 4개 정의) |
| road-flow.test.mjs | scene/road-flow.ts, scene/road-crossing.ts, scene/road-traffic.ts, scene/street-finish.ts | perpendicular traffic clears before the shared pedestrian phase; two-way queue stays behind the stop bar across OSM edges and restarts on green; opposing carriageways share a continuous walk over the median (외, 모두 6개 정의) |
| road-grade.test.mjs | course.ts, seoul/network.ts, scene/clearance.ts, scene/road-grade.ts, scene/seoul-land.ts, seoul/cover.ts, scene/cheongdam.ts, scene/magok.ts, scene/seoul-bridges.ts, scene/geometry.ts, scene/verge.ts, scene/mountain-tunnel.ts, scene/way.ts | a junction across two streamed cells has one level regardless of tile order or width; an underpass bounds both endpoints and a plan crossing without a shared node stays separate; a mapped bridge clears the railway and spreads the lift outside its footprint (외, 모두 11개 정의) |
| road-junction.test.mjs | scene/gyeongwon-road.ts, scene/campus.ts, scene/road-junction.ts, native/assets/data/seoul-campus.json | a branch across streamed cells trims the kerbs, through paint and arrows; campus paths add no traffic lanes and avoid existing parallel public roads; an oblique campus path breaks at a terrain ridge without an elevated slab (외, 모두 7개 정의) |
| road-signs.test.mjs | scene/geometry.ts, scene/road-signs.ts, scene/street-finish.ts | destination signs use the nearest station ahead on the same corridor; street plates face approaching drivers and clear traffic below; lamps share geometry across a tile and only light the pavement after daylight |
| road-survey.test.mjs | scene/road-survey.ts | Achasan-ro keeps three lanes per carriageway and identical end points across tiles; Noryangjin-ro bus lanes are on the median, separate from Nodeul-ro; a reused chain salt cannot redirect a bridge, side road or opposite direction (외, 모두 4개 정의) |
| road-traffic-fleet.test.mjs | scene/road-traffic.ts, scene/road-flow.ts, scene/street-finish.ts, scene/bus-routes.ts | the moving fleet keeps stable identities and right-lane buses and deliveries; a longer van clears the stop line and adjacent lanes without clipping a second vehicle; new body types roll, stop, and cast paired headlamps only after dark (외, 모두 4개 정의) |
| road-traffic.test.mjs | scene/road-traffic.ts, scene/road-models.ts | Seoul drivers keep right and buses use the outermost lane; a mapped corner has no lateral gap or height jump in either direction; splitting a road at a tile edge preserves vehicle identifiers and positions (외, 모두 4개 정의) |
| rural-scenery.test.mjs | scene/farmland.ts, scene/seoul-facades.ts, seoul/cover.ts | both intersecting crowns share the actual root in every tree atlas cell; grove contact shadows follow both slopes near a terrain tile seam; hoop houses have one streaming owner and avoid steep or occupied plots (외, 모두 5개 정의) |
| saloon-displays.test.mjs | train/fleet.ts, train/geometry.ts, train/printing.ts, train/saloon-profile.ts, train/seoul-saloon.ts, train/shell.ts, train/interior.ts | GTX-A has ten wide displays and a separate LED strip at each gangway; GTX-A end bays complement 28 regular seats per coach for 296 places in total; Only cars 1, 4, 7 and 10 of line 3 have a charging bank by the wheelchair position (외, 모두 7개 정의) |
| saloon-priority.test.mjs | train/fleet.ts, train/saloon-profile.ts, train/line5.ts | Seoul Metro reserves two places on one central bank, clear of the short end banks; Woojin seat width, colours and occupancy agree on both sides; KORAIL bucket inserts, cloth seats and pressed steel display distinct maternity tints |
| saloon-profile.test.mjs | train/fleet.ts, train/geometry.ts, train/lcd.ts, train/printing.ts, train/saloon-profile.ts, train/seoul-saloon.ts | Seat pitch, dividers and two designated places stay clear of the four doorways; Door and gangway displays are selected by the actual cab numbers on line two; Line 3 reserves two wider 510 mm shells without shifting the middle four seats (외, 모두 5개 정의) |
| scene-infill.test.mjs | scene/infill.ts, seoul/cover.ts | the Seoul tile loader appends the audited footprints exactly once; mapped and estimated footprints stay off fields, water and woodland; rounded additions do not overlap, including estimates from different sources (외, 모두 4개 정의) |
| scenery.test.mjs | lines.ts, course.ts, simulation.ts, scene/exterior.ts, scene/clearance.ts, scene/bridges.ts | exterior lens clearance changes continuously across the Tozai portal and both stations; the surface building above Minami-sunamachi stops above both train clearances; two directions cross the same mapped Arakawa and Nakagawa banks (외, 모두 4개 정의) |
| seating-load.test.mjs | train/seated-load.ts, train/saloon-profile.ts | ordinary riders start at the ends and then maximise the gap on each bank; end preference is distributed across both sides before middle places fill; seat capacity, sequence and LCD agree for six- and seven-seat rows and three-door cars (외, 모두 5개 정의) |
| seoul-audio.test.mjs | public/audio/rail.js, public/audio/regions.json, seoul/announcement.ts, seoul/transfer-music.ts | the PA names the other corridor only where the train is about to diverge; a late voice list, missing voice or cancelled retry cannot suppress a new Korean message; the warning has the measured carrier bands, distinct from the mechanical opening (외, 모두 4개 정의) |
| seoul-icons.test.mjs | scene/seoul-icons.ts | the dedicated model replaces one footprint without erasing the mall or adjacent towers; a 10 km sightline still includes the split Jamsil crown and the 480 m Namsan antenna; the riverside model switch shares the 3200 m cutoff with the detailed 63 Building (외, 모두 4개 정의) |
| seoul-land.test.mjs | seoul/cover.ts | Seoul terrain coverage, elevation continuity and image tile borders; Yongsan has station tracks, roads and the Han river beyond the platform |
| seoul-landmarks.test.mjs | scene/far-bridges.ts, scene/geometry.ts, scene/seoul-landmarks.ts | apartment contact shadows lie on the rendered 32 m triangles even across the prime tile boundary; all Ichon labels and Yeouido crowns still have a matching footprint in the shipped OSM bank; Wonhyo crosses the river and continues onto both banks in one draw |
| seoul-operation.test.mjs | seoul/network.ts, seoul/branches.ts, course.ts, simulation.ts, audio.ts, seoul/announcement.ts, public/audio/rail.js | junction options are symmetric, stop after divergence and include the return to either loop direction; free 1호선 car number, spoken station name and side follow the selected service; intermediate mountain bores, surface and underground platforms are distinct in both directions (외, 모두 5개 정의) |
| seoul-service.test.mjs | seoul/network.ts, seoul/service.ts, simulation.ts, course.ts | Every service day has ordered calls, boarding points and monotone times across midnight; Gyeongin fast road, weekend pass points and inner platform face; Gayang refuge and a timed overtake (외, 모두 8개 정의) |
| seoul-spacing.test.mjs | seoul/network.ts, course.ts, scene/way.ts, scene/turnout.ts, seoul/track-spacing.ts, scene/verge.ts, scene/exterior.ts | Rail gauge is measured inside the head, independent of the running line spacing; Northern single track, crossing and field heights agree in either direction; Exterior lens clears central tunnel columns and stays steerable on single track |
| seoul-tunnel.test.mjs | course.ts, seoul/network.ts, scene/geometry.ts, scene/way.ts, scene/seoul-tunnel.ts | Line 9 shares the Yeouido box, Saetgang vault and Seokchon shield across both services and directions; Rectangular tunnels use unbanded concrete piers elongated in the direction of travel; Urban arch and shield have separate crowns above the rectangular tunnel roof (외, 모두 5개 정의) |
| seoul-verge-pa.test.mjs | course.ts, simulation.ts, seoul/network.ts, seoul/announcement.ts, scene/verge.ts | Noryangjin PA uses the door side and transfer of the actual target on all through services; interchanges include renamed stations, avoid homonyms and deduplicate branches; walls stay on their geographic side, end outside platforms and span both tracks at Banghak (외, 모두 5개 정의) |
| seoul-water.test.mjs | course.ts, seoul/network.ts, seoul/cover.ts, scene/seoul-land.ts, scene/rivers.ts, scene/riverside.ts | the Han follows the lower reach past parallel lines, with holes for the islands; Cheongdam and Jangam share the same ground and water on both approaches; the real water mesh has a dry shader background and a separate planting mask (외, 모두 6개 정의) |
| seoul.test.mjs | seoul/network.ts, course.ts, simulation.ts | Seoul main lines, branches, extensions and rolling stock; <key> <dir> full automated run |
| shinbundang-ocs.test.mjs | course.ts, seoul/network.ts, scene/catenary.ts, scene/rigid-ocs.ts | Shinbundang changes from a centred R-bar to wire at the Gwanggyo portal, direction <dir>; Shinbundang 10 m cantilevers and 12 m joints stay on banked bars across mesh cells, direction <dir> |
| shop-map.test.mjs | scene/shop-map.ts, scene/storefronts.ts | shop data retries after a failed download and shares the relative request between routes; every mapped shop has a single eligible host, enough frontage and a free floor; the small external file covers regional lines, local shops and multilevel station retail |
| shopfronts.test.mjs | scene/geometry.ts, scene/shopfronts.ts, scene/street-finish.ts | mapped businesses retain known levels and divide the available street frontage; no upper overflow, invented tenants, apartments, warehouses or off-footprint signs; veto road encroachment, rail clearance, water and steep ground before creating any meshes (외, 모두 4개 정의) |
| side-support.test.mjs | scene/sidetrack-support.ts, scene/seoul-land.ts, scripts/seoul/audit-sidetracks.mjs | a yard turnout crossing a tile edge has one grade regardless of load order; ballast reaches a low terrain vertex inside the footprint and its edges on a ramp; the Sareung siding keeps both rails over a 13 m change in terrain clearance (외, 모두 6개 정의) |
| signal-model.test.mjs | seoul/network.ts, course.ts, scene/geometry.ts, scene/turnout.ts, scene/waysidePlan.ts, scene/waysideBoards.ts, scene/wayside.ts | paired radius boards face the two approaches and report modelled cant in millimetres; urban surface and tunnel heads use their own lamp arrangements and terminal aspects; Yongin tags and stop beacons clear the reaction rail and tilt with the track (외, 모두 4개 정의) |
| sindorim.test.mjs | seoul/network.ts, course.ts, scene/station.ts, scene/guro-yard.ts | Sindorim <key> <type> <dir> keeps three platforms and two open through tracks |
| sky-weather.test.mjs | scene/weather.ts, scene/powerlines.ts | weather field stops at the next portal, in either travel direction; weather updates mask roofs and cars, then disappear inside tunnels and when cleared; all streamed wire spans have distinct valid endpoints |
| station-wayfinding.test.mjs | seoul/network.ts, course.ts, scene/koreanSigns.ts, scene/signReadings.ts, scene/signs.ts, scene/station.ts, scene/way.ts | surface Seoul Station and underground Line 1 use different sign families; Guro board follows the chosen branch, including the P142 station code; both screen-door faces order neighbouring stations for passengers (외, 모두 4개 정의) |
| stop-guide.test.mjs | seoul/network.ts, course.ts, train/crew-window.ts, scene/signs.ts, scene/stop-guide.ts | signed offset changes units and colour, then returns to green after door closure; Korail and city plates display the booked formation and distinct backgrounds; <route> <dir> places the plate on the ray through the leading side window (외, 모두 5개 정의) |
| storefronts.test.mjs | scene/storefronts.ts, scene/seoul-facades.ts, scene/street-finish.ts, scene/geometry.ts | mapped convenience stores have one eligible footprint and one ground-level frontage each; a grade change, road, water or yard vetoes the whole shop before geometry is emitted; four brands share one UV mesh per tile and its projection signs read outwards on both sides (외, 모두 4개 정의) |
| street-layout.test.mjs | seoul/network.ts, course.ts, scene/seoul-facades.ts, scene/street-finish.ts, scene/road-traffic.ts | roadside clearance spans cells and respects released street tiles; conflicting crossing movements are culled, adjacent lanes and flyovers are kept; <code> <dir> protects both Yongsan approaches from generated buildings |
| street-signals.test.mjs | scene/road-crossing.ts, scene/road-flow.ts, scene/street-signals.ts | Seobinggo-ro has one paired set of four-lens signals for repeated references to the same crossing; A two-way approach mirrors red and green and only the marked direction gets a left arrow; Kerb LEDs follow the pedestrian clock and leave the divided median clear |
| street-trees.test.mjs | scene/geometry.ts, scene/street-trees.ts, scene/street-finish.ts | tree pits follow both sidewalk grades between the kerb and tactile strip; street planting leaves rail, traffic, crossings, shelters and lamp posts clear; campus rows use taller crowns, shared meshes and deterministic spacing |
| street-walkers.test.mjs | scene/campus.ts, scene/street-walkers.ts | Sidewalk commuters follow the Korean clock across midnight; Walkers use one bounded batch, animate, pause and hide on demand; No walkers on flooded or buried sidewalks, blocked tracks, bridges or motorways (외, 모두 4개 정의) |
| structure-joins.test.mjs | course.ts, seoul/network.ts, scene/bridges.ts, scene/seoul-land.ts, scene/seoul-bridges.ts, scripts/seoul/audit-structures.mjs | <key> <dir> has continuous deck edges, bearings and four matching road approaches; missing bearings or outer parapets cause the bridge audit to fail |
| terminal-markers.test.mjs | seoul/network.ts, course.ts, scene/geometry.ts, scene/terminal-markers.ts, scene/waysidePlan.ts, scene/way.ts, scene/turnout.ts | Incheon approaches use ATS cases and a car-count plate at the nose, Jangam retains its ATO coils and adds a loop; No special markers at the opposite terminals or on other Line 1 branches |
| terrain-surface.test.mjs | scene/seoul-land.ts | road cut matches both triangles of the terrain mesh across negative tile edges |
| tgis-display.test.mjs | train/fleet.ts, train/metro-display.ts, seoul/changeover.ts, seoul/brake-blend.ts | location tablet orders same-direction trains across the City Hall seam in either direction; loop marker direction overrides inbound direction and distinguishes timetable stops from running trains; TGIS and the paper schedule stay on the delayed visit including after midnight (외, 모두 8개 정의) |
| timetable-extra.test.mjs | seoul/service.ts | Shinbundang station departures and short turns, day <day>; Line 2 holiday intervals follow the published source |
| traction-audio.test.mjs | public/audio/rail.js, public/audio/regions.json, audio.ts, seoul/brake-blend.ts, train/fleet.ts, seoul/stock.ts | four Line 1 formations have distinct measured bands and 312025 changes band during regeneration; selected car, electric braking, cylinder pressure and coasting reach the audio frame; regen cut-out mutes the inverter but keeps air, wheels and forward traction (외, 모두 14개 정의) |
| train-K2.test.mjs | train/fleet.ts, train/geometry.ts, train/photo/K2.ts | Line 2 separates mainline circulation, branch destinations, service numbers and cab numbers; Line 2 front preserves driver sightlines and switches marker lamps at the rear; 217, 258 and 245 carry the waist stripe onto the leaves and keep the upper stripe fixed (외, 모두 4개 정의) |
| train-K3.test.mjs | train/fleet.ts, train/geometry.ts, train/printing.ts, train/photo/K3.ts | K3 curved windscreen clears the driver’s sight lines; K3 front and rear number decals preserve the same digit proportions; K3 uses upper white headlamps and lower red markers on both sides at each detail level (외, 모두 4개 정의) |
| train-K4.test.mjs | train/fleet.ts, train/geometry.ts, train/photo/K4.ts | Line 4 curved windscreen leaves the forward sight lines clear of opaque panels; Line 4 stripes stop at stainless leaves and keep the quarter window clear |
| train-K5.test.mjs | train/fleet.ts, train/geometry.ts, train/printing.ts, train/woojin.ts | Line 5 side numbers stay on the fixed panel beside each inner door on both branches; 5101 and 5001 have a continuous broad windscreen between solid upper and lower masks |
| train-K6.test.mjs | train/fleet.ts, train/geometry.ts, train/photo/K6.ts | Line 6 windscreen stays transparent across the driving sight line on both levels of detail; Line 6 lights the inner pair on approach and the red outer pair at the rear; Line 6 waist stripe follows each sliding leaf and stays below the glass |
| train-K7.test.mjs | train/fleet.ts, train/geometry.ts, train/photo/K7.ts, train/printing.ts | Line 7 curved windscreen and head/tail lamp positions, detailed=<detailed>; Line 7 waist stripes stay under the glazing and move with each door |
| train-K8.test.mjs | train/fleet.ts, train/geometry.ts, train/printing.ts, train/photo/K8.ts | K8 <tail 또는 head> keeps the horizon clear and lights the correct lamp pair; K8 sliding leaves carry the same pinstripe as the bodyshell, below all glazing |
| train-K9.test.mjs | train/fleet.ts, train/geometry.ts, train/photo/K9.ts, train/printing.ts | Line 9 has a wide driving pane to the right and a separate left cab escape window; gold livery on both sliding leaves stays below the door windows |
| train-Ka.test.mjs | train/fleet.ts, train/geometry.ts, train/photo/Ka.ts, train/photo/Kb.ts | <code> driver sight line passes through glazing and clears the wipers and door posts; <code> front projectors and red rear markers illuminate on opposite ends; <code> painted belts stay below the saloon and sliding door windows |
| train-Kc.test.mjs | train/fleet.ts, train/geometry.ts, train/photo/Kc.ts | <rear?'321917':'321017'> curved shield, emergency-door mullion and lamp pair; 321000 door panels move with the leaves, clear the glass and end at each doorway |
| train-Kd.test.mjs | train/fleet.ts, train/geometry.ts, train/photo/Kd.ts | 351017 and 351917 have a clear cab view and correctly paired lamps, rear=<rear>; 351017 door colours move with the leaves and leave the glass clear on either side |
| train-KeX.test.mjs | train/fleet.ts, train/geometry.ts, train/printing.ts, train/photo/KeX.ts | AREX 1000 unobstructed cab glass, open skirt and end lighting, far=<far> rear=<rear>; AREX express pinstripes follow the sliding leaves without covering the windows; AREX coaches have a side service mark and an unobstructed window band |
| train-Kf.test.mjs | train/fleet.ts, train/geometry.ts, train/photo/Kf.ts, train/photo/Kh.ts | <code> curved windscreen, clear sightlines, coupler and <markers 또는 headlamps>; <code> side paint and pressed ribs leave the glazing clear on both sides |
| train-Kg.test.mjs | train/fleet.ts, train/geometry.ts, train/photo/Kg.ts | D000 driver sight lines pass through the three windscreen panes at both detail levels; D000 white headlamps and inboard red tail lamps alternate at the two ends; D000 door bands stay below the glazing and travel with the sliding leaf |
| train-Km.test.mjs | train/fleet.ts, train/geometry.ts, train/printing.ts, train/photo/Km.ts, train/photo/Kl.ts, train/photo/Kp.ts | <code> curved glass leaves a clear view and the two ends show distinct plates; <code> both side bands clear the cab, passenger and sliding door windows |
| train-Ko.test.mjs | train/fleet.ts, train/geometry.ts, train/photo/Ko.ts, train/photo/Ki.ts | <code> cab glazing, destination and <red markers 또는 headlights>; <code> livery clears the passenger, crew and sliding door windows |
| train-contact.test.mjs | course.ts, seoul/network.ts, train/intercity.ts, scene/intercity.ts, scene/train-contact.ts, scene/way.ts | contact uses the current pose, local side and the struck coach in either traffic set; separate levels, adjacent roads and gaps at couplers do not count as body overlap; a hidden or transparent shell and its remaining fittings cannot cause a contact (외, 모두 6개 정의) |
| train-exterior.test.mjs | train/fleet.ts, train/geometry.ts, train/shell.ts, train/photo/index.ts | both door channels on each new model clear the crew and saloon windows when fully open; painted Seoul bodies have bare metal door leaves and single glazing where specified; GTX-A has three plug doors, four central lights and two smaller end windows per side (외, 모두 4개 정의) |
| train-identity.test.mjs | train/fleet.ts, train/printing.ts | cab identities match the chosen sets, including both branch lengths and both AREX services; rear plate survives the advertising, cab and side label passes; distant trains retain both cab labels and the correct LED colour and service (외, 모두 5개 정의) |
| train-surface.test.mjs | seoul/stock.ts, train/fleet.ts, train/coatings.ts | Seoul body and glass finishes cover all fleets without per-line shader variants |
| train.test.mjs | train/fleet.ts | 13 line-specific subway consists plus the Honancho branch; reversed trailing cab still aligns with the platform screen doors; the mutable door offsets and selected model cannot leak into a second journey |
| ttukseom.test.mjs | course.ts, seoul/network.ts, seoul/cover.ts, scene/clearance.ts, scene/seoul-land.ts, scene/road-grade.ts, scene/riverside.ts, scene/ttukseom.ts | Only the dry terrace in Ttukseom Park is reshaped; The outer wall opens for a merging lane and stays closed on the opposite edge; Ttukseom pools, pedestrian paths and Cheongdam ramps fit the live terrain <dir> |
| wasm-dynamics.test.mjs | seoul/dynamics.ts, seoul/dynamics.ts?missing | shipped Rust module reproduces service, coast, emergency and slope integration; unavailable WebAssembly has an equivalent local fallback |
| wayside.test.mjs | seoul/network.ts, course.ts, simulation.ts, scene/way.ts, scene/wayside.ts, scene/waysidePlan.ts | control changes are symmetric at operator and signalling boundaries; Seohae through services use ATP balises on both sides of Sosa; metre boards, grade breaks and speed boards use the actual directional course (외, 모두 7개 정의) |
| weather-rendering.test.mjs | scene/weather.ts | clear daylight builds up outside the portal without lifting night or tunnel illumination; overcast skies reduce direct sunlight and keep the track clearer in rain than snow |
| woodland.test.mjs | seoul/cover.ts, scene/woodland.ts | wooded slopes are distinct from paddy edges and the Jangam and Cheongdam riverbanks; woodland additions have one near-tile owner and stay inside a tree-cover cell; a later cover update can suppress an old planting on either side of a tile seam |
| yard-supplies.test.mjs | seoul/network.ts, course.ts, scene/geometry.ts, scene/ballast.ts, scene/catenary.ts, scene/han.ts, scene/yard-supplies.ts | <type> <dir> has one owner per stack and clear space around rails and portals; no replacement stock on other lines or across the Han truss |
| yeongdeungpo.test.mjs | seoul/network.ts, course.ts, scene/geometry.ts, scene/seoul-land.ts, scene/seoul-roads.ts, scene/openStation.ts, scene/intercity.ts, scene/yeongdeungpo.ts | Yeongdeungpo has a shared ground formation below the overhead road <dir>; Local, express, shuttle and through services use their own roads at Yeongdeungpo <dir>; Five unobstructed platform decks and nine rail pairs under Yeongdeungpo hall <dir> |
| yeongjong.test.mjs | seoul/network.ts, course.ts, scene/geometry.ts, scene/bridges.ts, scene/way.ts, scene/yeongjong.ts | Yeongjong matches the sea crossing and has 49 pier and abutment positions; Lower roads flank the tracks, then the north ramp crosses above the railway on the island |
| yongsan-flyover.test.mjs | course.ts, scene/geometry.ts, scene/han.ts, scene/yongsan-flyover.ts, scene/yongsan-tracks.ts, seoul/network.ts | Line 1 <type> <dir> clears the skew piers and the upper tracks reach the station fan; Kc <dir> has two green girders per upper track and no pier or mast inside a running road |
| yongsan-north-yard.test.mjs | course.ts, seoul/network.ts, scene/catenary.ts, scene/geometry.ts, scene/han.ts, scene/yongsan-flyover.ts, scene/yongsan-north-yard.ts, scene/yongsan-tracks.ts | Yongsan <type> <dir> joins the ten ground roads through the north ladder |
| yongsan-platform.test.mjs | seoul/network.ts, course.ts, scene/geometry.ts, scene/han.ts, scene/station.ts, scene/openStation.ts | Yongsan <platform> opens the left-hand train and platform doors only; Yongsan platform extensions follow both rails through the fan at their projected ends; Yongsan south tracks pass under the mall parking floors up to the mapped facade (외, 모두 5개 정의) |
| yongsan-tracks.test.mjs | course.ts, seoul/network.ts, scene/yongsan-tracks.ts | the playable tracks and their scenery use the same rail coordinates <dir>; the four overhead roads cross both Line 1 tracks on their own spans; the connector has one continuous path and a separate shunting track |
| yongsan-traffic.test.mjs | seoul/intercity-data.json, seoul/network.ts, course.ts, scene/intercity.ts, scene/yongsan-traffic.ts, train/intercity.ts, scene/train-contact.ts, scene/way.ts | only Seoul–Cheongnyangni through calls use the Yongsan link, with shared numbers counted once; the single track is clear between passages and never clips the six-car formation; <key> <dir> separates the crossover from both local and mainline tracks (외, 모두 4개 정의) |
| changeover-hud.browser.mjs | game.ts 주입 | 개발 서버와 브라우저. 절연구간·신호 전환·회생 개방 HUD, 화면 크기별 겹침, 터치 조작 |
| incident-hud.browser.mjs | game.ts 주입 | 개발 서버와 브라우저. 과속·충돌·차막이 탈선 경고와 종료 화면 |
| pa-playback.browser.mjs | audio.ts | 개발 서버와 브라우저. 실제 음성 엔진으로 한국어 다음 영어 방송 순서 |
| saloon-camera.browser.mjs | game.ts 주입 | 개발 서버와 브라우저. 6계통 착석 시점과 문 열림 4단계(CAPTURE_DIR로 저장) |

## native/core·desktop·패키징

- **native/core**(rail-core 0.1.0, 59줄, 외부 crate 없음, cdylib+rlib): 웹과 Metal이 공유하는 종방향 계산. `traction(v, 등급) = 등급/3.6 × min(1, 11/max(v,1))`, `resistance = 0.014 + 0.000086v²`, `rolling = −저항 − 구배×9.806`, `acceleration`(노치 −9 → −1.31 m/s², 1~5 → 견인×n/5, 0~−8 → n×제동/3.6/8), `slew`(저크 제한), `velocity`(0~한계 제한), `travel`(사다리꼴 적분). 등급은 km/h/s, 나머지는 SI. 단위 시험 2건. 웹은 653바이트 wasm을 쓰고 실패하면 TS 구현으로 대체한다. native/metal은 path 의존성으로 같은 crate를 링크한다. 공식은 이미 같으므로 회생 제동 배분과 절연구간처럼 TS에만 있는 상위 논리가 이식 대상이다.
- **native/desktop**(seoul-subway-desktop 1.1.0, 외부 crate 없음): Metal 렌더러가 아니라 웹 배포본을 WKWebView로 여는 앱이다. `src/server.rs`는 127.0.0.1 임의 포트에서 정적 파일을 주며 6스레드, GET/HEAD, 단일 Range, Host 검사, 경로 탈출 차단, MIME, CSP를 처리하고 시험 4건이 있다. `src/window.m`은 AppKit 창(최대 1320×800), 메뉴, 비영구 WebKit 저장소, `ts:prefs:v1`만 NSUserDefaults에 보존, 화면 중앙 명암 검사를 맡는다. `src/main.rs`의 `--smoke PNG`와 `--client 폴더`는 디버그 빌드에서만 된다. `src/smoke.js`는 Kc 서빙고에서 실제 키 입력으로 8 km/h까지 가속하는 검사다. `build.rs`는 clang으로 window.m을 컴파일하고 `build-app.sh`는 dist/client를 앱에 복사해 임시 서명한다. `smoke.sh`는 디버그 앱을 만들고 실행한다. `Info.plist`는 macOS 13.0 이상이고 로컬 네트워킹을 허용한다. `README.md`는 사용법이다.
- 활용: 웹 기준 화면을 Safari 계열 엔진으로 찍는 별도 경로가 되지만, 배포본이라 game.ts 주입은 할 수 없고 화면에 창이 떠야 한다. 색 관리와 HDR 처리가 Chromium과 다를 수 있으므로 픽셀 기준은 Chromium 하나로 고정하는 편이 낫다.
- **native/package-metal.sh**: `cargo build --release --locked` 후 SeoulMetal.app을 만든다. 자료 10종과 seoul.md, data.md, LICENSE를 Resources에 넣고, desktop의 Info.plist를 복사해 이름, 실행 파일, 식별자(org.seoulsubwaysimulator.metal)를 바꾸고 로컬 네트워킹 허용을 지운다. 아이콘은 seoul-512.png에서 만들며 임시 서명과 검증 뒤 기존 앱을 교체한다. tracks.bin과 routes.json, 수목 아틀라스는 실행 파일에 포함돼 있다.
- **자료 탐색 순서**(native/metal/src/main.rs): 앱의 `../Resources/data` → 실행 파일 상위의 `native/assets/data` → 현재 폴더 상위의 `native/assets/data`. materials, art, audio용 경로 규칙은 아직 없다. 위성 14.2 MB, 재질 JPG 약 21 MB와 HDR 10.9 MB를 추가하면 앱 크기와 읽기 시간이 늘어난다.
- **빌드 때 Node 사용의 선례**: native/metal/build.rs가 이미 Node 22.18 이상으로 routes.mjs를 실행해 웹 Course를 표로 굽는다. "시험" 절의 메쉬 추출도 같은 구조에 붙일 수 있다. 단, rerun-if-changed가 현재 src/course.ts, src/seoul, src/scene/way.ts, handle-layout.ts만 보므로 장면을 추출하면 src/scene과 src/train 전체를 넣어야 한다.

## 위험·주의

- 건물과 도로 행은 길이가 일정하지 않다. 없는 뒤 열을 0으로 채우는 현재 방식은 안전하지만 열 22~24는 형식이 섞여 있다.
- 도로의 폭, 높이, 차로는 파일 값 그대로 그리지 않는다. 웹은 campusRoads, bridgeRoads, road-survey의 `corrected`, roadGrade를 거쳐 고친다. 파일만 옮겨서는 같은 도로가 나오지 않는다.
- cover도 riverCover와 landMask를 거친 뒤 쓴다. 원본 그대로 쓰면 강변 공원과 섬이 다르게 나온다.
- 건물 높이 0(buildings 204,808행, infill 14,067행)은 `seoulBuildingHeight`의 시드 난수로 정한다. 시드식과 난수 호출 순서가 같아야 스카이라인이 같다.
- 건물 격자는 176 m, 도로·측선·전력은 250 m, 지형은 4096 m로 서로 다르다.
- 시각표 계통 파일은 노선 단위라 `corridorRuns`로 걸러야 하고, K9X는 K9 파일에서 역 인덱스를 1 빼서 쓴다. j~p 계통(Kj, Kk, Kl, Km, Kn, Ko, Kp)과 KcD에는 시각표가 없다.
- dem의 최솟값 −850 같은 이상치는 웹이 별도로 거르지 않는다면 같은 위치에서 똑같이 나타나므로 임의로 보정하지 말고 먼저 대조한다.
