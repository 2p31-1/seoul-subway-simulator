# 지형·입면·랜드마크·원경·한강·날씨·비행 시점·공용 조명/재질/후처리

요소별 격차 표는 [inventory.md](../inventory.md)의 "지형·건물·강·하늘·조명" 절에 있다.

웹 파일 22개를 Metal의 `scene.wgsl`, `scenery.rs`, `render.rs`와 대조했다. 난이도는 웹 TS를 Rust로 손으로 옮기는 기준이다. 길이 단위는 m, 색은 sRGB hex다.

공통 조건: 서울 계통 코드는 모두 `K`로 시작한다. `K`가 아닌 계통(도쿄 잔존 경로)은 Metal 노선 목록에 없으므로 해당 행에 "도쿄 전용"이라고 적었다. 격차이기는 하지만 우선순위는 가장 낮다.

## 공통 사항

공용 재질에 파일별로 추가되는 키는 다음과 같다. 이 영역에서 등록하는 키는 `Seoul foliage`, `Seoul bark`, `Seoul buildings <mode>`, `Seoul contact`, `Tower cladding`, `Tower luminaires`, `noryangjin-market`, `Seoul distant deck`, `facade0~3<mode>`(도쿄)다. 다른 영역에서는 `track-ballast`·`ballast`(ballast.ts), `absorber`·`acrylic`·`blade`(verge.ts), `Grove shade`(farmland.ts), `oksu-polycarbonate`(oksu-station.ts), `Street grate`(street-trees.ts), 보도·빛 웅덩이·LED(street-finish.ts), `gwangmyeong-glazing`(gwangmyeong.ts), 점포(storefronts.ts), 청담·뚝섬·마곡·개화 전용 재질이 등록된다.

## 셰이더·렌더링 특이사항

공통 사항
- `Surfaces.set`이 모든 공용 재질을 DoubleSide와 forceSinglePass로 만든다. Metal도 컬링을 끄고 법선을 뒤집지만 투명 재질의 앞뒤 순서는 아직 없다.
- `castShadow`는 불투명 Standard 재질 인스턴스에만 켜진다. `Batch.finish`의 띠(sweep) 메시는 그림자를 받기만 한다.
- mirrorLayer 값은 6이다. `SeoulBlocks`, `SeoulIcons`, `FarBridges`, `DistantCity`, 교량, 한강버스, 날씨 하늘이 이 레이어를 켠다. 지형, 수목(건물 묶음에 딸린 것은 제외), 열차, 도로는 반사에 나오지 않는다.

파일별 커스텀 렌더링

| 위치 | 종류 | 하는 일 |
|---|---|---|
| post.ts:Film | ShaderMaterial 5개, WebGLRenderTarget 4개, 큐브 타깃 1개 | main(HalfFloat, MSAA 4, 깊이 텍스처) → 밝은 부분 추출 → 가우시안 → SSAO(RG, 최근접) → 합성. `dissolve`는 BackSide·NoBlending으로 PMREM 밉마다 두 환경을 섞음 |
| world.ts:RailWorld | PMREMGenerator, 256 큐브 타깃, PointLight 5, SpotLight 2, DirectionalLight, HemisphereLight | 환경 필터링, 역 프로브. 조명 개수는 셰이더 재컴파일을 막으려고 항상 일정하며 끌 때 세기만 0 |
| world.ts:open | renderOrder 1 | 접지 그림자 판 |
| materials.ts:sleeperMaterial | onBeforeCompile, 키 `weathered-sleeper` | 인스턴스 위치 기반 녹·먼지·기름때와 거칠기 |
| materials.ts:load | onBeforeCompile, 키 `oxidised-rail`, `built-surface-v1` | 레일 복부 산화색, 부재 먼지·모서리·하단 차폐 |
| materials.ts:Surfaces | AdditiveBlending `reflection`, depthWrite 끔 `shadow`·`glass` | 바닥 반사, 접지 그늘, 유리 |
| cityscape.ts:facade | onBeforeCompile, 키 `city-uv3` | 도쿄 입면. instanceMatrix 배율로 반복 횟수를 정하고 textureGrad로 4분할 아틀라스를 샘플링 |
| seoul-facades.ts:seoulFacade | onBeforeCompile, 키 `seoul-blocks-day-v4`·`seoul-blocks-lit-v4` | `sheet` 속성으로 시트 선택, 칸 치환, 금색·청색 유리(8, 9), 유리와 상점 시트 거칠기 .39, 발광맵, 원경 안개 |
| seoul-facades.ts:loadSeoulTrees | onBeforeCompile, 키 `seoul-canopy`, alphaTest .31 | 뒷면 법선을 되돌려 잎 양면을 같은 광량으로 처리, 원경 안개 |
| seoul-facades.ts:SeoulBlocks | 투명 Basic, polygonOffset -1 | 건물 접지 그늘(정점 RGBA) |
| seoul-icons.ts:SeoulIcons | onBeforeCompile, 키 `seoul-icons` | `afterDark`·`pane` 속성으로 낮밤 색 혼합, 창 → 묶음 → 평균의 3단계 해상 |
| distant-city.ts:DistantCity | onBeforeCompile, 키 `distant-seoul` | 인스턴스 배율로 층 줄무늬와 점등, fwidth로 묶음 발광 전환 |
| far-bridges.ts:FarBridges | onBeforeCompile, 키 `far-han-bridges` | 면별 명암을 정점색에 굽고 원경 안개만 교체 |
| far-corridor.ts:FarCorridor | onBeforeCompile, 키 `seoul-distant-corridor` | `sectionData` 4성분으로 차선, 레일, 어깨, 가로등 웅덩이를 해석적으로 그림. 선로만 1600 m까지 근거리 안개를 이어 씀 |
| far-land.ts:FarLand | onBeforeCompile, 키 `seoul-distant-terrain`, MeshLambert | 밤 시가지 발광, 원거리 15% 감광 |
| seoul-land.ts:excludeTunnel | onBeforeCompile, discard | 터널 단면과 겹치는 지표 프래그먼트 제거 |
| seoul-land.ts:mesh | onBeforeCompile(타일마다 재질 하나) | 위성 사진, 풀 사진, 피복 마스크 합성 |
| seoul-land.ts:bridgeSpans, seoul-landmarks.ts:finish | 키 `seoul-distant-deck`, `river-skyline` | 원경 안개만 교체 |
| rivers.ts:Rivers | ShaderMaterial, 480×256 WebGLRenderTarget, SEOUL 정의 | 파도, 평면 반사. 경사 근평면으로 수면 아래를 자름 |
| riverside.ts:Riverside | alphaTest .415 | 도쿄 수목 카드 |
| riverbus.ts:RiverBus | alphaTest .4 간판, Points 가산 합성(9 px, 거리 감쇠 없음), 투명 항적 | 간판 글자, 잠실 부표, 포말 |
| weather.ts:WeatherEffects | ShaderMaterial 3개, renderOrder -100·14·15 | 구름 구(깊이 원평면), 강수, 창 물방울. 모두 depthWrite 끔 |
| weather.ts:surface | 기존 onBeforeCompile에 이어 붙임, 키에 `-weather-<가중치>` 추가 | 젖음·적설. 비·눈을 처음 켜는 순간 재질이 다시 컴파일됨 |

adaptive.ts, exterior.ts, flight.ts, glide.ts, han.ts, han-crossings.ts에는 커스텀 렌더링이 없다.

## 동적 요소

| 대상 | 갱신 시점 | 입력 | 방식 |
|---|---|---|---|
| 태양·주변광·안개·노출·배경 | 매 프레임 | 카메라 선로 좌표, 낮/황혼/밤, 역 거리, 날씨 | 유니폼 |
| 전조등·안개등 | 매 프레임 | 선두 위치, 스위치, 역·외기 비율 | 조명 위치·세기 |
| 천장 점광원 4개 | 매 프레임 | 카메라 선로 좌표 | 양 끝에서 세기가 0일 때 7.5 m 격자로 이동 |
| 역 반사 프로브 | 역이 바뀔 때, 설정 변경 때 | 가장 가까운 지하 역 | 큐브 재촬영, 혼합은 경계에서 매 프레임 |
| 열차·접지 그림자 | 매 프레임 | 위치, 속도, 경과 시간, 탈선 | 변환 행렬 |
| 카메라(비행·활공) | 매 프레임 | 키 입력, 실제 시간 간격, 지형·지붕 높이 | 활공은 120 Hz 부분 적분, 실제 시간 기준 |
| 선로 띠 | 60 m마다 | 위치, 비행 여부 | 청크 생성·폐기 |
| 상세 건물 | 176 m 타일 또는 시각 모드 변경 | 카메라 위치 | 7×7칸 생성. 모드가 바뀌면 전부 다시 만듦 |
| 중거리 건물·주차·교량 상판 | 176 m(서울) 또는 250 m 타일 변경 | 카메라 위치 | 통째 재생성 |
| 지형·도로·수목 | 250 m 칸, 4096 m 타일 | 카메라 위치, 화질, 날씨 | 추가분만 생성, 위성 사진 비동기 로드 |
| 원거리 고층 | 중거리 중심이 바뀔 때 | 중심 좌표, 저화질 | 인스턴스 행렬·색 재작성, 밤은 유니폼 |
| 랜드마크 | 12.5 km·3.2 km 경계 통과 | 거리 | 인덱스 범위만 다시 채움 |
| 원경 교량 | 1840/2080 m, 주행 교량 ±2160 m | 카메라·선로 좌표 | 상세/단순 교체, 시각에 따라 인스턴스 색 |
| 원거리 도로·선로 띠 | 250 m 칸, 60 m 구간, 교량 교대 | 위치, 화질 | 동적 정점 버퍼 |
| 강물 | 매 프레임 | 운행 경과 시간(mod 2056) | 유니폼 |
| 평면 반사 | 450 ms, 3 m, .075 rad 중 하나 | 카메라, 안개, 시각 | 480×256 재렌더 |
| 한강버스 | 매 프레임 | 서비스 시각(초) | 곡선 위치, 속도 비례 항적 길이, 접안 도교 배율 |
| 잠실 부표 | 매 프레임(황혼·밤, 1750 m 안) | 서비스 시각 | 정점색 맥동 |
| 강수·구름·물방울 | 매 프레임 | 경과 시간, 속도, 차량 행렬 12개, 승강장·교량 차폐, 문 | 유니폼 |
| 젖음·적설 | 매 프레임 | 날씨, 외기, 차폐 | 공유 유니폼 |
| 해상도 배율 | 약 1.35초 창 | 프레임 시간 | 타깃 크기 변경 |

## 실행 환경 의존

판단: **형상 추출은 브라우저 밖에서도 가능하다.** Node 26.9의 타입 제거 실행으로 실제 import해 본 결과 cityscape, seoul-land, rivers, weather, seoul-icons, seoul-facades, riverbus, materials, post, far-corridor, flight, han, exterior, adaptive가 로드됐다. `world.ts`만 `src/train/geometry` 확장자 없는 import 때문에 실패했다. 저장소 테스트도 `SeoulBlocks` 등을 가짜 `kit`과 `document`로 실행하고 있다. 다만 전체 장면 생성은 실행해 보지 않았다.

| 의존 | 위치 | 추출 시 대처 |
|---|---|---|
| document.createElement('canvas') | src/scene/materials.ts:9, src/scene/seoul-facades.ts:93 | 2D 캔버스 구현 또는 호출 기록 스텁. 형상만 필요하면 빈 컨텍스트로 충분 |
| canvasMap 호출 | src/scene/cityscape.ts:53, src/scene/seoul-facades.ts:112·114, src/scene/riverbus.ts:65·476·507, src/scene/seoul-landmarks.ts:127, src/scene/materials.ts:103·108·160·206 | 브라우저에서 한 번 PNG로 저장해 자산화 |
| 글꼴 | src/scene/world.ts:182~185(document.fonts), src/scene/seoul-facades.ts:232·239·250(Seoul), src/scene/riverbus.ts:69(Apple SD Gothic Neo), src/scene/seoul-landmarks.ts:132·134(Noto Sans KR) | PNG 추출 환경에 같은 글꼴이 있어야 글자 폭이 같음 |
| TextureLoader·HDRLoader | src/scene/materials.ts:183~232, src/scene/seoul-facades.ts:76, src/scene/seoul-land.ts:590·615, src/scene/rivers.ts:268 | 형상 추출 때는 빈 텍스처로 대체 |
| unzip(fetch, DecompressionStream) | src/city.ts:2~6. 호출은 src/scene/cityscape.ts:28·185, src/scene/seoul-land.ts:88·142, src/scene/far-land.ts:156, src/scene/riverside.ts:143·238 | 상대 경로 fetch를 파일 읽기로 바꿈. 경로가 `./data`와 `/data` 두 형태로 섞여 있음 |
| prefs(localStorage) | src/ui.ts:48. 사용은 src/scene/cityscape.ts:276~291, src/scene/seoul-land.ts:683·706·712·726·727, src/scene/world.ts 여러 곳 | 읽기는 try로 감싸 있어 Node에서도 기본값으로 동작 |
| Date.now | src/scene/materials.ts:20, src/scene/world.ts:386 | 시각 인자를 명시하면 결정적 |
| performance.now | src/scene/rivers.ts:312, src/scene/world.ts:686 | 반사 갱신과 해상도 판단에만 사용 |
| Math.random | 이 영역의 파일에는 없음 | 모든 배치가 `random(seed)` 또는 좌표 해시로 결정적 |
| window, devicePixelRatio, 포인터 이벤트 | src/scene/world.ts:258~293, 366~375 | 입력·크기 처리뿐이라 추출 대상 아님 |
| WebGLRenderer | src/scene/world.ts:140, src/scene/post.ts:157, src/scene/rivers.ts:297 | 형상 생성과 분리되어 있음. `Station` 생성자는 renderer를 받음 |

추출 시 `Batch`(InstancedMesh 모음)와 직접 만든 BufferGeometry를 구분해 내보내야 한다. `onBeforeCompile`로 합성되는 표면은 메시만 뽑아서는 재현되지 않으므로 셰이더는 따로 옮겨야 한다.

## 검증 포즈 제안

방향은 모두 노선 자료 순서(`--direction 1`)이고 +m는 역 중심부터의 거리다. 교량 구간 거리는 `bridges.ts:spans`를 실행해 구했다.

| 번호 | 계통·역·거리 | 시점 | 시각·날씨 | 보는 것 |
|---|---|---|---|---|
| 1 | K2 당산 +900(당산철교 321~1445) | 운전실, 전방 | 12:00 맑음 | 강물 셰이더, 성산·양화·서강대교 원경, 여의도 고층 |
| 2 | K2 당산 +900 | 전방 | 22:00 맑음 | 교량 조명색, 강 위 도시 반사, 원거리 점등, 블룸 |
| 3 | K2 강변 +850(잠실철교 321~1422) | 전방 | 18:00 맑음 | 롯데월드타워, 올림픽대교 주탑, 황혼 하늘 |
| 4 | K7 자양 +300(청담대교 88~1096) | 외부, 드론 | 12:00 맑음과 비 | 뚝섬 선착장, 상부도로 아래 강수 차폐, 트리마제 |
| 5 | K7 자양 +1096 전후 50 m | 운전실 | 12:00 맑음 | 갱구 노출 적응과 지형 구멍 |
| 6 | K3 옥수 +700(동호대교 140~1303) | 드론 | 13:30 맑음 | 옥수 선착장과 한강버스 운항, 남산타워, 한남·성수대교 |
| 7 | K4 이촌 +1700(동작대교 1059~2483) | 전방 | 12:00 흐림 | 구름 구, 흐린 날 광량, 원경이 꺼지는 규칙 |
| 8 | K1 용산 +1600(한강철교 995~2107) | 운전실, 드론 | 12:00·22:00 맑음 | 6선 간격, 63빌딩·파크원·IFC, 이촌 아파트, 노량진수산시장 |
| 9 | Ke 청라국제도시 +4000(영종대교 1670~6090) | 외부 | 12:00 맑음 | 갯벌 수로와 섬, 수위 0, 상부도로 |
| 10 | K1 전곡 +1200 | 드론 | 12:00 맑음, 눈 | 논 필지 셰이더, 위성색 전환, 논둑, 적설 |
| 11 | K1 용산 +500 | 활공(선로 +115 m) | 12:00 맑음 | 건물 단계 경계, 도로·선로 띠, 지형 이음매, 12 km 안개 |
| 12 | K7 장암 +600 | 전방 | 12:00 맑음 | 중랑천 기운 수면과 산 지형 |

## 위험·주의

- **빛 순서부터 맞춘다.** 노출·톤매핑·사진 하늘·환경맵 없이 개별 색을 맞추면 나중에 모두 다시 조정해야 한다. 웹 색은 HDR 선형값을 전제로 하며 발광은 1을 넘는다.
- 해의 움직임을 남기면 웹과 같아지지 않는다. 검증에서는 고정 방향과 3단계 시각을 써야 한다. 웹의 직사광 방향은 배경 사진 속 해의 위치와 맞춰져 있지 않으므로 사진에서 추정하지 않는다.
- Metal의 색 변환은 거듭제곱 2.2이고 three.js는 구간별 sRGB 식이다. 어두운 색에서 차이가 나므로 정확한 식으로 바꾼다. `new Color(.48,.48,.48)`처럼 숫자로 만든 색은 이미 선형이다.
- 밀도 .00104는 우연한 값이 아니다. `skylineFog`의 날씨 판정이 .00105에서 시작하므로 조금만 커져도 원경 대비가 사라진다.
- 건물 단계와 지형 스트리밍은 **카메라 기준**, 선로와 역은 선로 좌표 기준이다. Metal은 비행 때만 시점 기준으로 바꾸고 주행 중에는 선로 거리 기준이다.
- 타일 크기가 176 m(건물), 250 m(도로·수목), 4096 m(지형), 1408 m(원거리 고층)로 다르다. 원거리 도로와 교량이 250 m 경계에서 함께 바뀌는 규칙을 합치면 이중 상판이나 틈이 생긴다.
- 배치 난수는 좌표 시드와 32비트 정수 곱(Math.imul)에 의존한다. Rust에서는 i32 wrapping 곱과 부호 없는 변환을 같은 순서로 써야 한다. 난수 호출을 하나라도 생략하면 그 뒤의 창·나무·색이 전부 바뀐다. Metal의 `hash`는 다른 함수다.
- 건물 자료 행은 길이가 6개에서 10개까지 다르다. 10번째가 상대 외곽선이고 7번째 용도는 1 아파트, 2 업무, 3 창고다. yaw는 밀리라디안이고 화면 회전은 부호가 반대다.
- 지면 접지는 DEM 이중선형이 아니라 렌더 삼각형 위 보간이어야 한다. PlaneGeometry의 대각선 방향까지 같아야 나무와 그늘이 뜨지 않는다.
- 전용 모델(랜드마크, 선착장, 역, 시장)은 원 건물 제외 목록과 함께 옮긴다. 모델만 먼저 넣으면 같은 자리에 상자가 겹친다.
- 낮·황혼·밤은 일부 형상 묶음의 재질 선택(`light`와 `base`)에 구워진다. 시각이 바뀌면 유니폼만으로는 부족하고 상세 타일을 다시 만들거나 두 재질을 모두 준비해야 한다.
- 전역 좌표가 최대 수십 km이므로 32비트 정점에서 원점 이동이 필요하다. 원경 메시도 타일 원점 기준 상대 좌표로 올려야 한다. 강물·논밭 셰이더는 원래 월드 좌표 위상을 유지해야 한다.
- `weather.ts`의 비행 판정은 drone과 free만 포함하고 **glide를 뺀다**. 활공 중 아래 선로가 터널이면 날씨 효과가 꺼지고, 지상에서는 멀리 있는 열차 창에 물방울 판이 붙는다. 웹의 결함으로 보이므로 그대로 재현할지 웹을 먼저 고칠지 결정해야 한다.
- 원경 교량과 주행 교량은 `hanBridgeModels`의 같은 목록을 봐야 한다. 조건을 따로 쓰면 ±2160 m 경계에서 두 교량이 겹치거나 사라진다.
- 투명 순서: 하늘 구(-100) → 불투명 → 접지 그림자(1) → 강수(14) → 물방울(15). 물과 유리의 깊이 기록 여부가 서로 다르다(물은 불투명, 유리는 기록 안 함).
- 셰이더의 `textureGrad`, `fwidth`는 분기 전에 구해야 한다. 칸 치환 뒤에 미분하면 창마다 밝은 이음선이 생긴다. WGSL의 균일성 규칙 때문에 물과 간판의 조건 분기도 정리해야 한다.
