# 특수 역사·장소 B: 개화·구로·구일·경인선·광명·경강선·경원선·경의중앙선·도봉·공항철도

요소별 격차 표는 [inventory.md](../inventory.md)의 "특수 역사·장소 B" 절에 있다.

소스 파일 19개(5,403줄)를 대상으로 한다. 경로는 `src/` 기준, Rust 경로는 `native/metal/src/` 기준이다. 표의 d(역중심 거리)는 `Course`를 Node에서 실행해 얻은 값이며, `+`는 해당 운행 방향의 진행 쪽이다.

## 활성화 조건과 호출 경로

장소 코드는 세 경로로만 불린다.

- **선로 조각**: `world.ts`가 60 m 칸마다 `way.ts:trackSection`을 부른다. 지상에서는 편성 앞 620 m, 뒤 105 m(드론은 570 m)까지 만든다. 격차 표의 "선로"가 이 경로다.
- **역**: `world.ts`가 역중심이 전방 680 m, 후방 290 m(드론 680 m) 안에 들면 `Station`을 만들고 `openStation.ts:openStation`이 분기한다. 전방 740 m, 후방 340 m(드론 740 m)를 벗어나면 해제한다. K9 개화(901)만 생성 1,200 m, 해제 1,260 m다.
- **도시·지형**: `seoul-land.ts`, `road-grade.ts`, `far-corridor.ts`, `traffic.ts`, `weather.ts`가 같은 배치 함수를 조회해 중복을 지우거나 높이를 맞춘다.

| 장소 | 계통·역·거리 조건 | 만드는 호출 | 같이 조회하는 모듈 |
|---|---|---|---|
| 개화 차량기지 | K9, 역번호 901. K9X는 901에 서지 않아 해당 없음 | `openStation` → `gaehwa` | `way.ts`(`gimpoLead`, `depotTurnout`, 역 앞뒤 390 m 벽 생략), `openStation.ts:catenary`(역 뒤 70 m부터 지지물 생략) |
| 구로역 | K1·K1S·K1D·K1G, 역번호 141 | `station.ts`(`guroAprons`), `openStation` → `buildGuro` | `sindorim.ts`(같은 `guroLayout` 사용) |
| 구로 구내 | 같은 계통, 구로 기준 -1740 ~ +145 m | 선로 → `guroYard` | `gapAt`, `traffic.ts`, `far-corridor.ts`, `seoul-land.ts`(`guroRightOfWay`로 원경 유치선 제거) |
| 구로 분기 | 같은 계통, 구로 +145 ~ +1100 m | 선로 → `guroJunction` | `traffic.ts:guroTraffic`, `far-corridor.ts`(`guroJunctionLayout`) |
| 구일 | K1만, 구로 +1100 m ~ 구일(142) +855 m | 선로 → `guilTrack`, 역 → `guilStation` | `traffic.ts`(`guilAxis`), `seoul-land.ts`(`anyangX`로 하천 절토) |
| 경인선 쌍섬식 | K1, `layout==='twin'`인 143~160 | `station.ts`(`gyeonginAprons`, `expressFence`, `gyeonginBed`) | `way.ts`(`gyeonginSiding`, `gyeonginBed`) |
| 개봉 교차 | K1, 개봉(143) +540 ~ +990 m, 다음 역이 144일 때 | 선로 → `gaebongJunction` | `gapAt`, `sidingAt`, `oryu-yard.ts` |
| 오류동 구내 | K1, 오류동(144) -560 ~ +366 m | 선로 → `oryuYard` | `seoul-land.ts`(`oryuMappedYard`) |
| 광명 | K1G, 역번호 P144-1. 홀은 역중심에서 하행 -65 m, 상행 -56.6 m를 중심으로 길이 445 m | 역 → `gwangmyeongStation` | `gapAt`(앞뒤 360 m 확폭), `intercity.ts`(KTX), `waysidePlan.ts`, `world.ts:lights` |
| 장암 | K7, 709 | 역 → `jangamStation` | 없음 |
| 도봉산 | K7, 710 | 역 → `dobongsanStation` | 없음. K1 도봉산역은 해당 없음 |
| 경강선 | Kh 지상역(412, 413, 415~420) | 역 → `gyeonggangStation` | `openStation.ts:catenary`(`hallHeight`) |
| 경의선 토공 | Kc·KcS, 문산~수색 구간별 비율 | 선로 → `viaduct` → `rail-ground.ts:suburbanBank` → `verge.ts:verge` → `gyeonguiBank` | `verge.ts`의 방음벽 위치(`outerRail`) |
| 경원선 건널목·구내·녹지 | Kc만. K110·K111·K112·K113·K115·K116 기준 | 선로 → `gyeongwonRiver` | `viaduct`(`gyeongwonShoulder`, `gyeongwonExtra`), `world.ts`(차단기 갱신) |
| 경원선 도로 | Kc. `oksuApproachRoads`만 K3도 사용 | `seoul-land.ts` 도로표 치환 | `road-grade.ts:gyeongwonOverpass` |
| 서빙고·응봉·왕십리역 | Kc, K112·K115·K116 | 역 → `gyeongwonHall` | `gyeongwonAccess`, `gyeongwonExtra` |
| 양수철교·운길산 고가 | Kc, 운길산(K129) 기준 하천 구간 | `rivers.ts` → `seoul-bridges.ts:seoulBridge` → `jungangBridge` | `waterLevel` |
| 경의중앙·경춘 고가 | Kc·Kf, `railDecks`에 `span`이 있는 지상 구간 | 선로 → `viaduct` → `jungangViaduct` | 없음 |
| 수색 연결선·마곡 접근 | Ke, A04 기준 1600~7600 m(A04~A05 환산 8546 m), 터널·하천 제외 | 선로 → `viaduct` → `arexWest` | `clearance.ts`(`susaekRails`) |
| 영종대교 | Ke, 청라국제도시(A071)에서 영종 쪽 1670 ~ 6090 m | 선로 → `yeongjongBridge` | `weather.ts`(상부 차도가 비를 막는 범위) |

**Metal 공통**: 구로·구일, 경인선 쌍섬, 도봉산, 장암, 부발, 이천, 여주, 양수, 영종대교 하부 도로에는 전용 모듈이 있다. 나머지 장소는 공용 `station`, `base`, `pier`, `sidetrack`의 결과만 보인다. `scripts/routes.mjs`는 경인선과 성수, 구로 일부를 빼면 `gapAt`만 내보내며 `layout`, 역 폭, `platformEnd`는 내보내지 않는다.

## 셰이더·렌더링 특이사항

- `gaehwa.ts:36-47` `onBeforeCompile`과 `customProgramCacheKey`: `depot grass`(0.16/m)와 `depot ballast`(0.58/m)의 UV를 인스턴스 월드 좌표 `xz + y*(.92,.61)`로 바꾼다. 법선맵도 같은 UV를 쓴다. 잔디는 `TextureLoader` 텍스처이고 이방성 8이다.
- `gyeongwon-verge.ts:70` 담쟁이 `alphaTest` 0.39, `:205` 한강교회 글자 `alphaTest` 0.41이다. 반투명이 아니라 컷아웃이므로 깊이를 쓴다.
- `gyeongwon-verge.ts:90-91` 반투명 방음판과 망: 투명도 0.32와 0.69, `depthWrite:false`다. 정렬된 반투명 패스가 필요하다.
- 공용 재질 중 `glass`(투명도 0.185, 깊이 미기록), `reflection`(가산 혼합, 투명도 0.1, 광명 승강장), `bumps`(범프맵), `lamp`·`strip`·`light`·`red`·`gloom`(조명을 받지 않는 기본 재질, `lamp`는 1보다 큰 HDR 색)을 이 장소들이 쓴다.
- `gwangmyeong-glazing`: `gwangmyeong.ts:219`가 `light`를 복제하고 `world.ts:554-557`이 주야에 맞춰 색을 바꾼다. 광명 홀 안 카메라의 노출 값도 같은 함수에서 보간한다.
- 건널목 경보등은 `light` 재질의 인스턴스 색을 (4.2, .024, .008)과 어두운 적색 사이에서 바꾼다. 블룸 없이 옮기면 더 어둡게 보인다.
- `lum` 정점 밝기: `gyeongui.ts:118` 옹벽 물때와 여러 스윕의 세 번째 값(0.28~0.9)이 구운 음영 역할을 한다. Metal은 AO 값이 없으므로 정점색에 곱해 구워야 한다.
- `Batch.add`는 K계열에서 폭 0.8 m 이상인 `column`을 `seoul-pier` 재질로 바꾼다. 이 영역의 파일의 교각 대부분이 여기에 해당한다.
- 이 영역의 파일에 직접 만든 `ShaderMaterial`, 렌더 타깃, `renderOrder`, `layers`, 점광원은 없다.

## 동적 요소

- **건널목**: `world.advance`가 매 선로 조각에 `updateGyeongwonCrossings(b, sim)`를 부른다. 입력은 열차 위치, 편성 반길이, `sim.elapsed`다. 차단봉 인스턴스 행렬을 회전축 기준으로 다시 쓰고 경보등 색만 바꾼다. 각도나 점멸값이 같으면 갱신하지 않는다.
- **광명 유리 지붕**: 시간대(주간·석양·야간)에 따라 재질색을 갱신한다. 형상은 고정이다.
- **마주 오는 열차**: `traffic.ts`가 `guilAxis`, `guroTraffic`, `guroLayout`으로 상대 열차의 위치와 높이를 정한다. 급행이면 다른 축을 쓴다. Metal에는 상대 열차가 없다.
- **광명 KTX**: `intercity.ts`가 `gwangmyeongLayout`의 축에 고속열차를 놓는다. 이 파일은 도로·교통 영역에서 다룬다.
- **스크린도어**: 구일 외측 면은 `stationDoors`, 다른 역은 공용 문 처리에 의존한다. 개화 유치 편성, 왕십리 주차 차량, 램프 차도는 움직이지 않는다.
- **비 가림**: `weather.ts`가 영종대교의 상부 도로와 램프 범위를 카메라 위치 기준으로 계산해(`bridgeCover`) 강수를 막는다.

## 실행 환경 의존

- `document` 조건문이 있는 곳: `gwangmyeong.ts:89, 219`, `gyeongwon-river.ts:225`, `gyeongwon-station.ts:32, 334`, `gyeongwon-verge.ts:118, 191`. Node에서는 표지와 담쟁이만 빠진다.
- 조건 없이 캔버스를 쓰는 곳: `guil.ts:234-241`의 `placard`. `kit.has(key)`가 거짓이면 `document.createElement`에서 실패한다.
- 이미지 로더: `gaehwa.ts:32`. `kit.has('depot ballast')`가 참이면 건너뛴다. 간접 의존은 `ballast.ts:174`와 `seoul-facades.ts:76`이다.
- 글꼴: `sans-serif` 굵은체와 `gwangmyeong.ts:96`의 `"Apple SD Gothic Neo"`. 시스템 글꼴에 따라 자폭이 달라진다.
- `Math.random`, `Date.now`, `fetch`, `localStorage`는 이 영역의 파일에서 쓰지 않는다. 난수는 모두 `geometry.ts:random(seed)`(32비트 선형 합동)이며 시드가 고정이다. `gyeongwon-verge.ts:139`는 거리와 역번호로 시드를 만든다.
- 지형 의존: `gyeongwon-verge.ts`의 수목과 포장은 `vergeLand`(실행 중 `SeoulLand`가 등록)를 조회한다. 없으면 고정 높이를 쓰고 식재 간격을 검사하지 않는다.
- `WeakMap` 캐시는 `Course` 또는 `Batch`를 키로 쓴다. 구로, 오류, 경원 모듈을 별도 프로세스로 나눠도 문제가 없다.

**브라우저 밖 실행을 확인했다.** Node 26에서 `has`가 수목을 뺀 모든 키에 참을 돌려주는 대체 `kit`으로 `trackSection`과 `openStation`을 실행했고 아래 대상 전부가 오류 없이 나왔다(하행, 60 m 한 조각 또는 역 하나). 표지, 수목, 실제 재질과 벤치는 빠진 수치다. 인스턴스의 행렬·색과 스윕 버퍼를 그대로 내보낼 수 있다.

| 선로 조각 | 인스턴스 | 삼각형 | 역 | 인스턴스 | 삼각형 |
|---|---|---|---|---|---|
| 수색 연결선 | 6,650 | 215,636 | 개화 | 17,891 | 353,579 |
| 영종 현수부 | 5,863 | 203,304 | 장암 | 1,025 | 17,692 |
| 구로 구내 | 8,117 | 252,284 | 도봉산 | 2,908 | 67,424 |
| 구로 분기 | 6,346 | 178,844 | 구일 | 4,292 | 65,212 |
| 구일 | 4,465 | 155,206 | 구로 | 4,088 | 57,282 |
| 개봉 교차 | 10,908 | 341,586 | 광명 | 15,826 | 349,916 |
| 오류동 | 10,872 | 344,956 | 서빙고 | 4,188 | 97,712 |
| 서빙고 구내 | 10,248 | 330,898 | 응봉 | 2,791 | 56,668 |
| 왕십리 구내 | 6,653 | 224,774 | 왕십리 | 6,382 | 141,124 |
| 양수 | 5,600 | 200,978 | 삼동 / 경기광주 | 2,771 / 3,224 | 64,328 / 84,014 |

양수 조각에는 `rivers.ts`가 따로 만드는 상자형교가 들어 있지 않다. 재질 변형(잔디 UV, 월드 좌표 타일)은 메시만으로 옮겨지지 않는다.

## 검증 포즈 제안

| 번호 | 계통·방향 | 위치 | 시점 | 시각·날씨 | 확인할 것 |
|---|---|---|---|---|---|
| 1 | K9 하행 | 개화(d 0 m) +200 m | 드론 추적 | 14:00 맑음 | 검수고, 유치 편성 2개, 부채꼴 선로, 부지 절개 |
| 2 | K9 상행 | 개화(d 40,656 m) -250 m | 운전실 | 18:30 | X자 건넘선, 역사 하부 개방감, 막 지붕 |
| 3 | K1 하행 | 구로(d 80,298 m) -300 m | 전방 | 12:00 | 구내 11선 벌어짐과 문형 전주 |
| 4 | K1 하행 | 구로 +600 m | 드론 추적 | 12:00 | 경부 고가, 삼각선, 교각 회피 |
| 5 | K1 하행 | 구일(d 81,694 m) -150 m | 운전실 | 10:00 | 상층 완행선, 급행 섬, 유리 보도교, 안양천 |
| 6 | K1 상행 | 오류동(d 23,258 m) +50 m | 드론 추적 | 12:00 | 급행선이 승강장에 묻히는지, 남북 구내 연결 |
| 7 | K1G 하행 | 광명(d 12,922 m) -80 m | 전방 | 12:00과 22:00 | 34.8 m 유리 지붕, 8선, 횡단교, 주야 밝기 |
| 8 | Ke 하행 | 청라국제도시 +3,925 m(d 41,275 m) | 외부 | 17:30 | 현수교 중앙, 다이아몬드 주탑, 상하부 도로 |
| 9 | Ke 하행 | 디지털미디어시티(d 9,586 m) +2,950 m | 운전실 | 13:00 | 양측 연결선 갱구와 회색 방음판 |
| 10 | Kc 하행 | 용산(d 47,098 m) +480 m | 전방 | 08:00 | 백빈건널목 차단봉 하강과 점멸(건널목은 +649.1 m) |
| 11 | Kc 하행 | 왕십리(d 57,445 m) -350 m | 드론 추적 | 14:00 | 분당선 절개부, 민자역사, 곡면 지붕 |
| 12 | Kc 하행 | 운길산(d 89,051 m) +700 m | 외부 | 15:00 | 변단면 상자형교와 옛 철교 트러스 |

보조 포즈: Kh 하행 이천(d 37,819 m) 드론은 도자기 조형물, K7 하행 장암(d 0 m) 외부는 역사와 검수고, Kc 하행 풍산(d 22,904 m) +700 m 전방은 절토 옹벽을 보기에 좋다.

## 위험·주의

1. **쌍섬 배선은 축을 먼저 맞춘다.** 경인선 급행 2선은 `sidingAt`으로 내보내 그려진다. 같은 `outer` 배선인 운길산(K129)과 Ke 검암(축 간격 28.76 m, 부본선 12.23 m)은 아직 공용 처리다.
2. **Kc의 모든 하천 교량에 트러스가 붙는다.** `railway_bridge`가 계통 코드만 보고 형식을 고른다. 양수철교를 추가하기 전에 이 분기를 하천별로 나눠야 한다.
3. **상하행 거리와 구배가 다르다.** 개화(`gimpoLead`의 끝 374.24 m와 376.32 m), 광명 중심(-65 m와 -56.6 m), 건널목(`forward`, `back`), 수색(길이 환산)은 방향별 값을 쓴다. 한 방향을 뒤집어 재사용하면 최대 수 미터 어긋난다.
4. **좌우 부호는 세 가지가 섞인다.** `course.dir`, `layoutSign`, 고정 측량축이다. K7과 K9 위 장소는 `layoutSign`이 -1이고 `Batch`가 이를 자동 적용하지만 `b.block`과 세계 좌표 사각형에는 적용하지 않는다.
5. **선로를 추가할 때 원경 선로를 함께 지워야 한다.** `guroRightOfWay`, `oryuMappedYard`, `gyeongwonMapped`를 빼면 높이가 다른 선로가 겹친다.
6. **구로 분기의 `t`는 물리 거리가 아니다.** `atlas`의 각 선은 같은 거리 표본이지만 삼각선은 `960-300·sin+140f`로 되돌아오는 값이다. 조각 소유 판정에만 쓰고 길이 계산에 쓰면 안 된다.
7. **Metal의 5 m 칸은 구조 경계와 맞지 않는다.** 웹은 건널목, 교대, 구내, 갱구에서 구간을 자른다. 영종대교 패널(12, 12.5 m)도 칸과 나눠떨어지지 않아 시작점 소유 규칙을 유지해야 중복이 없다.
8. **지형 구멍이 먼저다.** 분당선 절개부와 서빙고 지하차도는 32 m 격자 높이만 낮추면 주변 철도까지 파인다. 웹은 부호 있는 폭을 절점에 기록하고 지면을 잘라 낸다.
9. **난수 호출 순서도 데이터다.** 차량, 컨테이너, 수목은 건너뛰기 전에 난수를 소비한다. Rust에서 조건 순서를 바꾸면 이후 배치가 전부 달라진다. 정수 연산은 `wrapping_mul`과 부호 있는 32비트로 맞춘다.
10. **메시 양이 크다.** 개화와 광명 역은 각각 약 35만 삼각형이다. Metal처럼 2.2 km 창을 통째로 다시 만들면 순간 부하가 커지므로 장소별 캐시나 사전 생성 메시가 필요하다.
