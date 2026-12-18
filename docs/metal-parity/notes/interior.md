# 운전실·운전대·계기 화면·객실·LCD

요소별 격차 표는 [inventory.md](../inventory.md)의 "운전실·객실·LCD" 절에 있다.

소스 파일 31개를 대상으로 한다. 연결부를 확인하려고 `train/index.ts`, `train/fleet.ts`, `seoul/stock.ts`, `train/coatings.ts`, `train/geometry.ts`의 형상 함수, `train/shell.ts`의 출입문 구간, `scene/passengers.ts`의 착석 구간, `native/metal/src/coach.rs`의 운전실 구간을 함께 확인했다. 좌표는 차량 중심 기준 m이고 -Z가 진행 방향이다. "깊이"는 차체 외판에서 안쪽으로 잰 거리다.

Metal판에는 공용 운전대(`coach.rs`)와 선두차 객실(`coach/saloon.rs`, `coach/seats.rs` 등)이 있다. 인쇄물, 승객용 화면, CCTV, 량별 객실은 없다.

## 셰이더·렌더링 특이사항

이 영역의 파일 가운데 직접 커스텀 셰이더를 넣는 것은 없다. 형상은 `train/geometry.ts:CoachMesh`가 네 묶음(body, glass, atlas, screen)으로 나누고 `train/coatings.ts:makeCoatings`가 한 번에 셰이딩한다. 그래서 객실을 옮기려면 아래 내용을 같이 옮겨야 한다.

- 정점 속성 `railFinish`는 거칠기, 금속성, 실내 조도, 마감 종류를 담고 `railSlide`는 문이 열릴 때의 z 이동량을 담는다. Metal 정점은 위치, 면 법선, 색뿐이라 둘 다 실을 자리가 없다.
- 네 재질 모두 `MeshStandardMaterial`에 `onBeforeCompile`을 적용하고 `customProgramCacheKey`는 `rail-v3-` 뒤에 묶음 이름을 붙인 값이다. 그림자용 `MeshDepthMaterial`도 `rail-depth` 키로 같은 변형을 쓴다. 그림자 쪽을 빼먹으면 열린 문과 흔들리는 손잡이의 그림자가 제자리에 남는다.
- 정점 변형은 문짝 이동, GTX 플러그도어(먼저 0.082 m 바깥으로 나온 뒤 이동), 마감 9번과 12번 손잡이의 진자 운동이다. 12번은 뒤집힌 후미차용이다.
- body 조각 셰이더는 256×256 절차 노이즈 하나로 천 좌석 무늬, 바닥 얼룩과 조명 반사, 벽 광택, 문짝 식각 무늬, 금속 결을 만든다. 실내 벽, 좌석, 봉은 장면 조명보다 천장 조명 두 줄의 해석식과 가짜 가림 항으로 밝기가 정해진다. 조도 값(`Finish`의 셋째 값)이 0.13을 넘으면 실내 식, 1.85를 넘으면 발광으로 처리한다.
- glass는 `transparent`, `depthWrite:false`, 양면 단일 패스다. `pane`은 칸막이 유리, `frit`(13번)는 유백 점무늬 칸막이다. 점 간격은 m 단위로 계산하고 멀어지면 평균 밀도로 바뀐다.
- atlas와 screen은 조도로 밝기를 나눈다. 화면(1.15 초과)은 색×1.22, 객실 인쇄물은 색×0.575, 어두운 명판은 색×0.118에 확산광을 더한다. 알파를 쓰지 않고 특정 문자색을 `discard`해 투명하게 한다. `glassNote`(11번)는 뒷면 인쇄를 버린다.
- atlas 정점 셰이더는 광고 8칸을 `railMotion.w`로 순환한다. 서울 계통은 항상 0이므로 도쿄 계통을 빼면 생략할 수 있다.
- `SaloonMonitor`만 `WebGLRenderTarget`을 쓴다. 네 칸은 뷰포트와 시저로 나눠 그리며, 자기 화면 메시는 그동안 숨기고 그림자 자동 갱신을 끈다. 화면 재질은 `toneMapped:false`다.
- `RouteMonitor`의 위치 화면은 `MeshBasicMaterial`(톤매핑 없음), 시각표는 발광 맵이 있는 `MeshLambertMaterial`이다. 한 캔버스를 두 재질이 공유하지만 밝기가 다르게 나온다.
- 문 개방 표시등은 마감 8번(선두 방향)과 10번(후미 방향)이다. 문이 1%보다 크고 98.5%보다 작으면 시간의 사인값으로 깜빡인다.
- 이 영역의 파일에는 `ShaderMaterial`, `PointLight`, `alphaTest`, `renderOrder`, `layers`, 사용자 지정 `blending`이 없다.

## 동적 요소

| 대상 | 입력 | 갱신 방식 |
|---|---|---|
| 속도, TGIS, 압력계, 표시등 | 정수 속도, 노치, 문, 제한, 시각표 초, 절환 상태, 제동 압력 | `printing().update`가 상태 키를 비교하고 달라질 때만 캔버스 일부를 다시 그린다. 업로드는 1152×628 전체다. |
| 승객 화면과 LED | 다음 역, 정차, 남은 거리 350 m, 문 방향, 쪽, 분 단위 시각 | `displayKey`가 바뀔 때만 `travel` 영역을 그린다. Ko, Kl, Kp는 속도도 키에 들어간다. |
| 매체 광고 | 열차 시간 | `time/12`의 정수 부분을 4로 나눈 나머지 |
| 열차위치, 시각표 | 현재 초, 다음 역, 열차번호, 다른 열차 수 | 선두 운전실이 보이고 `CabDisplay`가 있을 때 1200×594 캔버스 전체를 갱신한다. |
| CCTV | 실시간 ms, 운전실 시점 | 한 칸씩 245 ms 또는 850 ms 간격으로 장면을 다시 그린다. |
| 주간제어기 | 노치 | 별도 메시의 X축 또는 Y축 회전 |
| 손잡이 | 속도, 가감속, 시간 | 셰이더에서 높이에 비례해 흔든다. 관성 값은 초당 3.9의 지수 감쇠로 따라간다. |
| 문짝과 문 표지, 화재 안내, GTX 휠체어 기호 | 좌우 문 비율 | 정점의 `railSlide`와 유니폼으로 함께 이동한다. |
| 문 개방등, 공항철도 개문등 | 좌우 문 비율 | 앞의 것은 셰이더 깜빡임, 뒤의 것은 화면 텍스처 색 |
| 객실 번호와 9호선 문 번호 | 선택한 호차 | 호차가 바뀔 때만 화면 또는 인쇄 아틀라스 일부를 다시 그린다. |
| 좌석 승객 | 시각, 역, 환승 수, 호차 | 밀도 변화에 초당 0.068 상한을 두고 좌석 인스턴스를 고른다. 개별 승객 동작은 `scene/passengers.ts`가 맡는다. |
| 운전실 명판 | 언어 | `refreshLanguage`가 명판만 다시 그리고 다음 프레임에 화면을 강제로 갱신한다. |

## 실행 환경 의존

**형상 추출은 가능하다.** Node 26에서 확장자 없는 `import`만 `.ts`로 이어 주는 모듈 훅을 걸고 `CoachMesh`, `passengerSpace`, `driverCab`을 직접 불러 봤다. DOM이나 캔버스 대체물 없이 38계통 전부의 정밀 중간차 객실 형상이 만들어졌고, 운전대가 있는 모든 계통의 운전실 형상도 만들어졌다. K1의 다른 세 차호와 KeX도 확인했다. `CoachMesh.build`까지는 실행하지 않았지만 정점 배열은 그 전에 완성된다.

| 의존 | 위치 | 영향 |
|---|---|---|
| 캔버스 생성 | `train/printing.ts:75`, `train/metro-desk.ts:68` | 실제 인쇄물과 화면을 만들 때만 필요하다. `placard`, `screen`의 UV는 상수 계산이라 캔버스 없이 읽힌다. |
| `Image`와 `decode` | `train/printing.ts:248`~`250` | 도쿄 차의 `art/car-ads.png`에만 쓰인다. |
| 2D 문맥과 `roundRect`, `measureText`, 그라디언트 | `train/printing.ts:78`, `train/printing.ts:104`, `train/passenger-art.ts:8`, `train/carriage-signs.ts:19`, `train/lcd.ts:288`, `train/light-rail-lcd.ts:152`, `train/passenger-transfer.ts:48` | 텍스처를 빌드 때 구우려면 Canvas 2D 호환 구현이 필요하다. `node_modules`에는 canvas 패키지가 없다. |
| 글꼴 | `train/passenger-art.ts:12`, `train/carriage-signs.ts:13`, `train/carriage-map.ts:79`, `train/carriage-map.ts:83`, `train/airport-display.ts:14`, `train/printing.ts:96`, `train/printing.ts:103`, `train/printing.ts:542`, `train/printing.ts:803` | Korail과 Seoul은 `seoul/style.css`에서 `local()`만 찾으므로 설치 여부에 따라 글자 폭이 달라진다. 없으면 macOS에서는 Apple SD Gothic Neo로 넘어간다. |
| 문서 언어 | `i18n.ts:29`, 초기 저장값은 `i18n.ts:22`~`25` | Node에서는 `document`가 없어 일본어로 판단한다. 한국어 명판을 구우려면 `document.documentElement.lang='ko'`에 해당하는 값을 줘야 한다. |
| WebGL | `train/cctv.ts:7`, `train/cctv.ts:29`~`55` | 화면 밖 장면 렌더러가 필요하다. 형상 추출에는 필요 없다. |
| JSON 가져오기 | `train/passenger-transfer.ts:6` | Node와 묶음 도구의 JSON 속성 구문이 필요하다. |
| 확장자 없는 모듈 | `train/cab.ts:8`~`16`, `train/interior.ts:2`~`14`, `train/seoul-saloon.ts:1` 등 | Node는 별도 해석기나 묶음 단계가 필요하다. JavaScriptCore에는 미리 묶은 파일을 넣는 편이 간단하다. |

이 영역의 파일에는 `fetch`, `localStorage` 직접 접근, `Math.random`, `Date.now`가 없다. 착석 배치는 `scene/geometry.ts`의 시드 난수를 쓴다(`train/seated-load.ts:36`). 같은 시드를 쓰면 결과가 같다.

## 검증 포즈 제안

Metal에는 날씨와 KeX 편성이 없다. 비·흐림, KeX 포즈는 해당 기능을 추가한 뒤 쓰고, 그 전에는 웹 기준 이미지만 만든다.

| 번호 | 계통·방향 | 위치와 시점 | 시각·날씨 | 확인할 것 |
|---|---|---|---|---|
| 1 | K2, 내선(1) | 강남 정차, 운전실, 아래로 20° | 14:00 맑음 | 6패널 배치, CCTV, 2호선 작업대, 시각표 종이 |
| 2 | K6, 1 | 응암 정차, 운전실 | 12:00 맑음 | 높은 위치 화면, 원호 속도계, 두 번째 응암 강조 |
| 3 | K4, 1 | 남태령과 선바위 사이, 운전실 | 10:00 맑음 | 절연구간 경고와 AC·DC 창 |
| 4 | Kd, 1 | 수원 정차, 운전실, 제동 8단과 역행 5단 각각 | 12:00 맑음 | 이중 핸들 각도와 눈금 |
| 5 | Ke, 1 | 검암 정차, 운전실 | 08:30 흐림 | 공항철도 4화면과 중앙 레버 |
| 6 | K1, 1, 312025 | 용산 접근 300 m, 객실 마지막 문 앞 | 18:20 맑음 | 흰 성형 좌석, 매단 LCD의 문 안내, 유리 칸막이 |
| 7 | K7, 1 | 자양 정차, 객실 문 앞 | 21:30 비 | 금속 좌석 반사, 세로 노선 띠, 별칭 표시 |
| 8 | K3, 1 | 옥수 정차, 1호차 뒤쪽 | 14:00 맑음 | 휠체어 칸, 충전 거치대, 통로 LED |
| 9 | Ko, 1 | 운정중앙 출발 뒤 30초, 객실 중앙 | 09:00 흐림 | 개별 팔걸이 좌석, 좌석 위 화면, 전체 노선 |
| 10 | K9X, 1 | 여의도 접근, 객실 문 앞 | 08:00 맑음 | 적색 급행 화면, 폭 전체 노선도, 혼잡도 |
| 11 | Kj, 1 | 발곡 정차, 전방 휴게 공간 | 13:00 맑음 | 운전대가 없어야 함, 대각 좌석, 끝단 LED |
| 12 | KeX(직통 시각표 편), 1 | 인천공항1터미널 정차, 객실 | 11:00 맑음 | 천 좌석, 매단 양면 화면, 일반형 운전대 |

## 위험·주의

- 레버 방향을 먼저 고쳐야 한다. 웹의 서울 단일 레버는 역행을 주면 운전자 쪽으로 온다. 현재 Metal은 반대다. 도쿄 차는 웹에서도 부호가 반대라 함께 옮길 때 섞이기 쉽다.
- K1은 계통 코드만으로 차종을 정할 수 없다. 사용자가 고른 차호에 따라 312025·312014(단일 레버, 성형 좌석, LCD)와 5111·311047(이중 핸들, 천 좌석, LED)로 갈린다. `KeX`도 별도 계통이 아니라 Ke의 직통 운행이다.
- K2 계열은 본선 2017과 성수지선 2058이 로템 좌석·구형 LCD, 신정지선 2045가 성형 좌석·신형 LCD·통로 LED다. `K2` 접두사로 묶으면 K2D가 틀린다.
- 공항철도 차량번호는 중간에 5와 6이 빠진다. K8은 3과 5번 위치를 건너뛴다. 편성 순번을 그대로 번호로 쓰면 안 된다.
- 화면 좌표와 물리 좌표의 세로 방향이 다르다. `CoachMesh.card`는 캔버스 위쪽 기준 좌표를 `1-y`로 뒤집는다. Metal 텍스처 원점에 맞춰 한 번만 처리해야 한다.
- 인쇄물 폭에 음수를 넣어 반대편 벽에서 글자가 바로 보이게 한다(`side*width`). 뒤집힌 후미차는 모델 자체가 180° 회전하므로 개방 화살표와 문 방향도 한 번 더 확인해야 한다.
- 좌석의 AO는 조명 결과가 아니라 정점 색에 곱한 값이다. 면 법선으로 바꾸면 전환 좌석의 법선과 부드러운 접힘이 깨진다. 둥근 봉도 정점 법선을 공유한다.
- 화면을 sRGB로 올리되 인쇄물과 화면에 다른 배율을 곱한다. 톤매핑된 장면에 그대로 합치면 화면 색이 달라진다. 특히 CCTV와 위치 화면은 톤매핑을 끈다.
- 같은 역을 두 번 지나는 순환선과 응암순환은 이름으로 찾지 말고 `callIndex`를 써야 한다.
- 임산부석은 좌석 색, 바닥 표지, 벽 표지, 승객 배치가 같은 함수를 봐야 한다. K3 끝 좌석은 폭이 달라 승객 중심도 0.015 m 이동한다.
- 2048×4096 인쇄 아틀라스는 원본만 약 32 MiB이고 밉맵까지 약 43 MiB다. 매 프레임 올리면 안 된다. 호차 번호처럼 바뀌는 부분은 부분 업로드로 나누는 편이 안전하다.
- `train/printing.ts`의 여러 영역은 계통별로 재사용된다. 예를 들어 `ad7`은 K1의 외부 코레일 글자이기도 하고 K5 문짝 장식이기도 하다. 미리 구운 아틀라스도 계통과 차호별로 따로 만들어야 한다.

## 계통별 대응

`network.ts`의 실제 노선 키는 정확히 38개다. `KeX`는 여기에 없고 Ke의 직통 운행이 쓰는 차종이라 참고 행으로 따로 적었다. 모듈과 차호는 `getTrainSpec`, `saloonProfile`, `handleLayout`, `gangwayLed`를 실행해 확인했다. LCD 함수는 `passenger`의 분기로 확인했다.

| 계통 | 기본 차호·량수 | 운전대와 핸들 | 속도 화면·TGIS | CCTV | 객실 좌석 | 객실 화면 위치 | 승객 LCD 모듈 |
|---|---|---|---|---|---|---|---|
| K1 | 312025, 10 | K1 코레일형, 단일 | `speedDial`·`tgis` | 1면 | 코레일 성형 6석 | 천장 2면 | `korailPanel` |
| K1S | 312025, 10 | K1과 같음 | K1과 같음 | 1면 | K1과 같음 | 천장 2면 | `korailPanel` |
| K1D | 312025, 10 | K1과 같음 | K1과 같음 | 1면 | K1과 같음 | 천장 2면 | `korailPanel` |
| K1G | 312025, 4 | K1과 같음 | K1과 같음 | 1면 | K1과 같음 | 천장 2면 | `korailPanel` |
| K2 | 2017, 10 | 6패널, 2호선 작업대, 단일 | `metroSpeed`·`metroTgis` | 4면 | 로템 천 7석 | 천장 2면 | `metroTicker` |
| K2S | 2058, 4 | K2와 같음 | K2와 같음 | 4면 | 로템 천 7석 | 천장 2면 | `metroTicker` |
| K2D | 2045, 6 | K2와 같음 | K2와 같음 | 4면 | 성형 6석 | 문 위 2면, 통로 LED | `fourStopPanel`, `lineTwoMap`, `gangwayBoard` |
| K3 | 3016, 10 | 6패널, 단일 | `metroSpeed`·`metroTgis` | 4면 | 성형 6석, 휠체어·약자석 변형 | 문 위 2면, 통로 LED | `fourStopPanel`, `gangwayBoard` |
| K4 | 4058, 10 | 6패널, 절환 창, 단일 | `metroSpeed`·`metroTgis` | 4면 | 성형 6석 | 문 위 2면, 통로 LED | `sixStopPanel`, `gangwayBoard` |
| K5 | 5101(하남·마천행) 또는 5001(방화행), 8 | 6패널, 단일 | `metroSpeed`·`metroTgis` | 4면 | 우진 6석, 충전 공간 | 문 위 2면, 통로 LED | `sixStopPanel`, `gangwayBoard` |
| K5M | K5와 같음 | K5와 같음 | K5와 같음 | 4면 | K5와 같음 | K5와 같음 | K5와 같음, 마천 지선 자료 |
| K6 | 6017, 8 | 6패널의 6호선 변형, 단일 | `arcSpeed`·`metroTgis` | 4면 | 스테인리스 7석, 안쪽 팔걸이 변형 | 문 위 2면 | `verticalPanel` |
| K7 | 7062, 8 | 6패널, 단일, 눈 x +0.08 | `metroSpeed`·`metroTgis` | 4면 | 스테인리스 7석 | 문 위 2면 | `verticalPanel`의 7호선형 |
| K8 | 8017, 6 | 6패널, 단일 | `metroSpeed`·`metroTgis` | 4면 | 스테인리스 7석 | 문 위 2면 | `verticalPanel` |
| K9 | 9017, 6 | 일반형, 단일, 우측 운전 | `speedDial`·`tgis` | 없음 | 나인 천 7석 | 문 위 전폭 1면 | `lineNine`, `lineNineMap` |
| K9X | 9017, 6 | K9와 같음 | K9와 같음 | 없음 | K9와 같음 | K9와 같음 | `lineNine`의 급행형 |
| Ka | 1017, 8 | 일반형, 단일 | `speedDial`·`tgis` | 없음 | 인천1 천 6석 | 천장 2면 | `metroTicker`의 인천형 |
| Kb | 2017, 2 | 일반형, 단일 | `speedDial`·`tgis` | 없음 | 인천2 천 6석 | 문 위 2면, 가운데 문은 노선도 | `incheon` |
| Kc | 321017, 8 | 일반형, 단일 | `speedDial`·`tgis` | 없음 | 지역형 천 7석, 활모양 기둥 | 천장 2면 | `korailTicker` |
| KcS | Kc와 같음 | Kc와 같음 | Kc와 같음 | 없음 | Kc와 같음 | 천장 2면 | `korailTicker` |
| KcN | Kc와 같음 | Kc와 같음 | Kc와 같음 | 없음 | Kc와 같음 | 천장 2면 | `korailTicker` |
| KcD | Kc와 같음 | Kc와 같음 | Kc와 같음 | 없음 | Kc와 같음 | 천장 2면 | `korailTicker` |
| Kd | 351017, 6 | 일반형, **이중** | `speedDial`·`tgis` | 없음 | 코레일 천 7석 | 천장 2면 | `korailPanel`의 수인분당형 |
| Ke | 2823(공항 출발) 또는 2123(서울 출발), 6 | `airportDesk`, 단일 | `airportDisplay` | 없음 | 공항철도 천 6석 | 문 위 1면, 통로 LED | `airportPanel` |
| Kf | 361004, 8 | 일반형, 단일 | `speedDial`·`tgis` | 없음 | 지역형 천 7석 | 천장 2면 | `korailTicker` |
| KfG | Kf와 같음 | Kf와 같음 | Kf와 같음 | 없음 | Kf와 같음 | 천장 2면 | `korailTicker` |
| Kg | D017, 6 | 일반형, 단일 | `speedDial`·`tgis` | 없음 | DX 천 7석 | 1·3번째 문 LCD, 2·4번째 문 노선도, 끝단 | `dxLine` |
| Kh | 371012, 4 | 일반형, 단일 | `speedDial`·`tgis` | 없음 | 지역형 천 7석 | 천장 2면 | `korailTicker` |
| Ki | 391017, 4 | 일반형, 단일 | `speedDial`·`tgis` | 없음 | 서해형 천 6석 | 좌우 교대로 문 위 2면, 나머지 노선도 | `korailTicker`의 서해형 |
| Kj | A10, 2 | 없음(무인 전방 공간) | 없음 | 없음 | VAL 3석, 대각 | 끝단 LED, 문 위 노선도 | `led` |
| KjD | Kj와 같음 | 없음 | 없음 | 없음 | Kj와 같음 | Kj와 같음 | `led` |
| Kk | 105, 1 | 없음(무인 전방 공간) | 없음 | 없음 | 금속 15석 | 끝단 2줄 LED, 문 위 노선도 | `led`의 에버라인형 |
| Kl | UL114, 2 | 일반형, 단일, 중앙 눈 위치 | `speedDial`·`tgis` | 없음 | 경전철 천 8석 | 문 위 LCD·노선도, 끝단 | `ui` |
| Km | 1117, 2 | 일반형, 단일 | `speedDial`·`tgis` | 없음 | 경전철 천 8석 | 문 위 LCD, 끝단 | `gimpo` |
| Kn | SL308, 3 | 없음(무인 전방 공간) | 없음 | 없음 | 경전철 천 8석 | 문 위 LCD, 한쪽 노선도, 끝단 LED | `sillim` |
| Kp | 1001A, 2 | 일반형, 단일 | `speedDial`·`tgis` | 없음 | 한쪽 긴 8석, 반대쪽 가로 좌석 | 끝단 LCD, 문 위 노선도 | `maglev` |
| Ko | A017, 8 | 일반형, 단일 | `speedDial`·`tgis` | 없음 | GTX 개별 7석 | 문·좌석 위 전폭, 끝단 LED | `gtx` |
| KoS | Ko와 같음 | Ko와 같음 | Ko와 같음 | 없음 | Ko와 같음 | Ko와 같음 | `gtx`, 남부 구간 자료 |

노선 키가 아닌 차종 변형은 다음과 같다.

| 차종 | 사용 조건 | 운전대 | 객실 | 화면 |
|---|---|---|---|---|
| KeX, 1101, 6량 | Ke 직통 운행 | 일반형, 단일 | 설비 표가 없어 기본 천 좌석 | 천장 양면 2개와 문 위. `passenger`의 일반 두 화면 |
| K1 312014 | 차량 선택 | K1 코레일형, 단일, CCTV | 청색 삽입 성형 7석 | `korailPanel` |
| K1 311047 | 차량 선택 | K1 구형, 이중, CCTV 없음 | 코레일 천 7석 | `korailLed` |
| K1 5111 | 차량 선택 | K1 구형, 이중, CCTV 없음 | 코레일 천 7석, 형광등 2줄 | `korailLed` |
