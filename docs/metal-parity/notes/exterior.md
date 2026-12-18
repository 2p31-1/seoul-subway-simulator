# 전동차 외관 (차체·도장·전면·주행장치·지붕·일반열차)

요소별 격차 표는 [inventory.md](../inventory.md)의 "차량 외관" 절에 있다.

기준: 웹 `src/train/`의 외관 파일 39개와 Metal `native/metal/src/coach.rs`. 경로는 `src/` 기준이다. 좌표는 차량 중심 원점, 레일 두부면 y=0, 진행 방향 -Z이며 단위는 m다.

먼저 알아 둘 구조:
- 웹의 차량 한 량은 `CoachMesh`가 만든 최대 4개 메쉬(body, glass, atlas, screen)이고, 모두 `coatings.ts`의 셰이더 하나의 변종으로 그린다.
- Metal은 폭 3.12 m, 길이 20 m 차체를 만든 뒤 폭·높이·길이를 배율로 맞춘다. 전면은 공용 갈래이고 측면 도장, 창, 문짝은 계통별 모듈로 나뉘어 있다.
- 웹의 38계통은 모두 전용 전면 모듈을 쓴다. `nose.ts:nose`의 범용 본문은 도쿄 노선 전용이라 서울판 이식 대상이 아니다.
- `makeTrain`은 Node에서 캔버스 대역(stub)만으로 실제 실행된다(`## 실행 환경 의존` 참고). 손으로 Rust에 옮기지 않고 메쉬를 빌드 때 뽑는 방법이 성립한다. 난이도는 손으로 옮기는 기준이다.

## 편성별 대응

`f.code`는 `getTrainSpec`이 돌려주는 계열 코드다. 지선·급행은 앞 두 글자의 계열로 접히고, K1G·K2S는 4량, K2D는 6량으로 덮어쓴다. 문 중심은 차량 중심 기준 z(m)이며 양측이 같다.

| 노선 코드 | 선두 / 후부 번호 | 량수 | 길이x폭x높이 | 전면 모듈 | 측면 도장 | 앞턱·연결기 | 문 중심 | 팬터그래프 량(1부터) |
|---|---|---|---|---|---|---|---|---|
| K1, K1S, K1D | 312025 / 312925 (선택: 312014 / 312914, 311047 / 311947, 5111 / 5011) | 10 | 20x3.12x3.75 | `korail.ts:korailNose` | `shell.ts:carDoor` 문짝 도장, `korailRibs`(312025 제외) | `korail.ts:korailApron` | ±2.36, ±7.08 | 2, 5, 8 |
| K1G | 위와 같은 4종 | 4 | 20x3.12x3.75 | 같음 | 같음 | 같음 | 같음 | 2 |
| K2 | 2017 / 2917 (외선은 반전) | 10 | 20x3.12x3.75 | `photo/K2.ts:face` 로템형 | `photo/K2.ts:stripe` | `photo/K2.ts:skirt` | ±2.36, ±7.08 | 2, 5, 8 |
| K2S | 2058 / 2358 | 4 | 같음 | 로템형 | 로템형 | 같음 | 같음 | 2 |
| K2D | 2045 / 2545 | 6 | 같음 | 다원시스형(`newer`: 6량일 때) | 흰 차체, 무도장 문 | 같음 | 같음 | 2, 5 |
| K3 | 3016 / 3916 | 10 | 같음 | `photo/K3.ts` | `photo/K3.ts` | `photo/K3.ts:runningGear` | 같음 | 2, 5, 8 |
| K4 | 4058 / 4958 | 10 | 같음 | `photo/K4.ts` | `photo/K4.ts` | `photo/K4.ts:apron` | 같음 | 2, 5, 8 |
| K5, K5M | 5101 / 5001 (방화행 5001 / 5101) | 8 | 같음 | `woojin.ts:woojinFace` | `woojin.ts:woojinSide` | `equipment.ts:endGear` 일부와 `woojin.ts:woojinGear` | 같음 | 5101 선두 2, 6 / 5001 선두 3, 7(항상 5201과 5601) |
| K6 | 6017 / 6117 | 8 | 같음 | `photo/K6.ts` | `photo/K6.ts` | `photo/K6.ts:apron` | 같음 | 2, 5 |
| K7 | 7062 / 7162 | 8 | 같음 | `photo/K7.ts` | `photo/K7.ts` | `photo/K7.ts:gear` | 같음 | 2, 5 |
| K8 | 8017 / 8117 | 6 | 같음 | `photo/K8.ts` | `photo/K8.ts` | `photo/K8.ts:apron`과 범용 연결기 | 같음 | 2, 5 |
| K9, K9X | 9017 / 9517 | 6 | 같음 | `photo/K9.ts`(표시기만 일반·급행) | `photo/K9.ts` | `photo/K9.ts:apron` | 같음 | 2, 5 |
| Ka | 1017 / 1117 | 8 | 18x2.8x3.75 | `photo/Ka.ts` | `photo/Ka.ts` | 범용 연결기 | ±2.11, ±6.33 | 2, 5 |
| Kb | 2017 / 2117 | 2 | 17.2x2.65x3.6 | `photo/Kb.ts` | `photo/Kb.ts` | 범용 연결기 | 0, ±4.65(외부 미닫이) | 없음 |
| Kc, KcS, KcN, KcD | 321017 / 321917 | 8 | 20x3.12x3.75 | `photo/Kc.ts` | `photo/Kc.ts` | `photo/Kc.ts:apron` | ±2.36, ±7.08 | 2, 5 |
| Kd | 351017 / 351917 | 6 | 같음 | `photo/Kd.ts` | `photo/Kd.ts` | `photo/Kd.ts:apron` | 같음 | 2, 5 |
| Ke 일반 | 2823 / 2123 (서울역행 2123 / 2823) | 6 | 같음 | `arex.ts:airportNose` | `arex.ts:airportSide`, `shell.ts:roofBands` | `airportNose` 안 스커트 | 같음 | 2, 5 |
| Ke 직통(내부 KeX) | 1101 / 1801 | 6 | 같음 | `photo/KeX.ts` | `photo/KeX.ts` | `photo/KeX.ts:pocket` | ±6.72 | 2, 5 |
| Kf, KfG | 361004 / 361904 | 8 | 같음 | `photo/Kf.ts:face` → `rotemFace` | `photo/Kf.ts` | `photo/Kf.ts:plough` | ±2.36, ±7.08 | 2, 5 |
| Kg | D017 / D117 | 6 | 같음 | `photo/Kg.ts` | `photo/Kg.ts` | `photo/Kg.ts:coupler` | 같음 | 2, 5 |
| Kh | 371012 / 371912 | 4 | 같음 | `photo/Kh.ts:face` → `Kf.ts:rotemFace`(무도장) | `photo/Kh.ts` | `photo/Kf.ts:plough` | 같음 | 2 |
| Ki | 391017 / 391917 | 4 | 같음 | `photo/Ki.ts` | `photo/Ki.ts` | 범용 연결기와 스커트 | 같음 | 2 |
| Kj, KjD | A10 / B10 | 2 | 13.07x2.076x3.483 | `automated.ts:automatedEnd` | `automated.ts:automatedBay`, `shell.ts:stripe` | `automatedEnd` 안 | 0, ±3.95 | 없음 |
| Kk | 105 / 105(한 량 양끝) | 1 | 16.13x3.2x3.602 | `automated.ts:automatedEnd` 2회 | `automated.ts:automatedBay`, `shell.ts:stripe` | `automatedEnd` 안 | ±4.32 | 없음 |
| Kl | UL114 / UL214 | 2 | 13.6x2.65x3.51 | `photo/Kl.ts` | `photo/Kl.ts`, `Km.ts:windowBand` | 범용 연결기 일부 | ±2.59 | 없음 |
| Km | 1117 / 1217 | 2 | 같음 | `photo/Km.ts` | `photo/Km.ts` | 범용 연결기 일부 | ±2.59 | 없음 |
| Kn | SL308 / SL108 | 3 | 9.64x2.4x3.5 | `automated.ts:automatedEnd` | `automated.ts:automatedBay`, `sillimDoor` | `automatedEnd` 안 | ±2.59 | 없음 |
| Ko, KoS | A017 / A717 | 8 | 20x3.12x3.7 | `photo/Ko.ts` | `photo/Ko.ts` | 범용 연결기와 스커트 | 0, ±6.2(한 짝 플러그문) | 2, 5 |
| Kp | 1001A / 1001B | 2 | 13.6x2.65x3.51 | `photo/Kp.ts` | `photo/Kp.ts`, `Km.ts:windowBand` | `photo/Kp.ts:face` 안 | ±2.59 | 없음 |

노선 코드는 K1 계열 4, K2 계열 3, K3, K4, K5·K5M, K6, K7, K8, K9·K9X, Ka, Kb, Kc 계열 4, Kd, Ke, Kf·KfG, Kg, Kh, Ki, Kj·KjD, Kk, Kl, Km, Kn, Ko·KoS, Kp로 모두 38개다. KeX는 별도 노선 코드가 아니다. `seoul/network.ts:departure`가 공항철도 시각표의 종별이 `직통`일 때 제원을 바꾼다.

차체 기본 재질은 `shell.ts:painted`가 정한다. 3·4·5호선, K2D, KeX, 312025, 우이, 김포, 자기부상, 무인 경전철 3종은 paint이고 나머지는 alloy다. 흰 도장을 덧칠한 인천1·서해·GTX-A·경춘도 기본면은 alloy다.

## Train 객체의 갱신 인터페이스

생성: `makeTrain(code, destination, service, stops=[], run?)`. `run`은 `{network, vehicle, calls, type, lowDetail, clock}`이다. 반환 값의 정적 필드는 `cars: Group[]`(선두부터), `length`, `width`, `height`, `floor`, `doors: number[]`, `cab`(운전자 눈), `passenger`(승객 눈)다.

| 호출 | 인자와 의미 | 실제로 바꾸는 것 |
|---|---|---|
| 량 위치 | 호출자가 `cars[i].position`과 `rotation`(YXZ)을 직접 쓴다 | 량 중심은 편성 앞끝에서 `length*(i+.5)` 뒤. `scene/world.ts:locate`가 매 프레임 기록 |
| `update(speedKmh, notch, leftDoor, rightDoor, timeSeconds, stationName, atStation?, lineSpeed?, doorSide?, remaining?, display?, changeover?, brakes?)` | 속도는 km/h, 문은 0~1(좌는 진행 방향 왼쪽, x 음수), 시간은 초, `doorSide`는 -1/0/1, `remaining`은 m | 아래 표의 유니폼, 제어기 각도, 화면 캔버스 |
| `setLamps(headlight, foglight)` | 불리언 둘 | 서울 차량만 `railHeadlamps=(0/1, 0/1)`. 조명 원뿔은 이 함수가 아니라 `world.ts`의 SpotLight가 맡는다 |
| `setInteriorCar(index)` | 0..량수-1로 자른다. 저상세·해제 후·같은 량이면 무시 | 이전 량의 상세 메쉬를 떼고 기본 메쉬를 되돌린 뒤, 새 량에 종류별(선두·중간·후미) 상세 메쉬를 붙인다. 최초 요청 때 생성해 재사용한다. 량 번호 화면도 다시 그린다 |
| `refreshLanguage()` | 없음 | 운전실 인쇄를 다시 그리고 다음 프레임에 화면을 강제로 갱신 |
| `dispose()` | 없음 | 량 제거, 지오메트리·재질·텍스처 해제 |

`update`가 쓰는 유니폼:

| 유니폼 | 값 |
|---|---|
| `railDoors.xy` | 왼문, 오른문 개도(0~1로 자름) |
| `railBays.w` | 주행 거리 누적(`속도*dt/3.6`, 240 m로 나눈 나머지). 서울 이외의 승강장 반사와 유리 반사 이동에 사용 |
| `railMotion.x` | 시각(초, 3600으로 나눈 나머지). 문 표시등 깜박임과 손잡이 흔들림 |
| `railMotion.y` | 손잡이 기울기. 가속도(-1.5~1.1 m/s²)x.084를 시정수 1/3.9초로 추종 |
| `railMotion.z` | 손잡이 횡흔들림 폭. 68 km/h에서 최대 .015 |
| `railMotion.w` | 광고 칸 회전. 서울은 항상 0 |

`dt`는 0~.25초로 자른다. 문 이동은 다음과 같다.
- 쌍문짝: 중심의 ±z로 `개도*(1.3/2-.008)=개도*.642` m를 움직인다.
- 좌우 선택: 정점의 `railSlide=(좌 성분, 우 성분)`이다. 후미차는 180도 돌려 놓으므로 생성 때 좌우를 바꿔 담는다.
- GTX-A: 개도 0~.17 구간에서 x로 .082 m 나오고, 그 뒤 smoothstep으로 1.339 m 이동한다. z>0인 문은 -z로, 나머지는 +z로 간다.

팬터그래프는 움직이지 않는다. `pantograph`가 만든 고정 메쉬를 조건에 맞는 량에 복제하며, 5001이 선두인 5호선에서는 180도 돌린다. 행선기도 매 프레임 바뀌지 않는다. 생성할 때 아틀라스에 한 번 그리고, 차량 정체성이 바뀌면 `world.ts:refreshIdentity`가 열차를 통째로 다시 만든다.

## 셰이더·렌더링 특이사항

- 차량 재질 4종(`train/coatings.ts:690`): 모두 `MeshStandardMaterial`, 정점 색, 양면, `forceSinglePass`다. 유리는 `transparent`에 `depthWrite:false`다. 캐시 키는 `rail-v3-body`, `-glass`, `-atlas`, `-screen`이다. 계통 차이는 전부 유니폼이므로 프로그램은 4개뿐이다.
- 깊이 재질(`train/coatings.ts:680`): `MeshDepthMaterial`에 같은 문 변형을 넣어 그림자가 문을 따라간다. 캐시 키는 `rail-depth`다.
- `roughnessmap_fragment` 교체(body): `textureLayer`가 색·거칠기·금속성을 절차적으로 만든다. `normal_fragment_maps` 뒤에서 측판 법선을 위쪽으로 조금 기울인다.
- `opaque_fragment` 앞 삽입:
  - body는 `shading`이다. 실내광 값이 0.13을 넘는 면은 햇빛 대신 객실 등 계산으로 밝힌다. 외판은 어두운 하부 차폐와 하늘·레일 반사를 더한다.
  - glass는 `glazing`이다. 불투명도를 시점 위치·각도·주야에 따라 정한다. uv.x가 1.5보다 크면 등 번짐, 질감 13이면 객실 판의 점무늬다.
  - atlas·screen은 `labels`다. 밝기 구간별로 합성하고, 서로 반대쪽 면의 글자는 discard한다.
- 낮 판정: `hemisphereLights[0].skyColor.g`의 .48~1 구간을 쓴다. 장면의 반구광 세기가 바뀌면 유리와 외판도 바뀐다.
- 질감 번호: 1 paint, 2 금속 결, 3 모켓, 4 비닐, 5 바닥, 6·7 무광 수지, 8 문등(선두·중간), 9 손잡이, 10 문등(후미), 11 유리 안내, 12 손잡이(후미), 13 점무늬 판, 14 선두 흰 등, 15 벽 라이닝, 16·17 문 안쪽 무늬.
- `railProfile`: 1호선 312025 7, 312014 8, 311047 9, 5111 10, K2 6, K5 11, 무인 경전철 5, 그 외 서울 차량 0. `railCloth`는 1호선 4, 그 외 서울 차량 3이다. 이 값은 좌석뿐 아니라 전면 유리 틴트와 코레일 앞턱 밝기도 고른다.
- 노이즈(`train/coatings.ts:11`): 시드 10253 고정 선형합동 난수로 만든 256x256 RGBA다. 반복, 밉맵을 쓴다. Rust에서 비트 단위로 재현할 수 있다.
- 일반열차 재질(`train/intercity.ts:101`): 캐시 키 `intercity`, `intercity-rear`. `railFinish.z`(실내광x32)가 40을 넘으면 발광이다. 후미판은 60을 넘는 값을 적색으로, 60~100 사이이거나 y가 3.35를 넘으면 소등으로 바꾼다.
- 이 영역의 파일에는 `RenderTarget`, `PointLight`, `layers`, 사용자 `blending`, `alphaTest` 설정이 없다. 전조등 SpotLight 2개와 접지 그림자(`renderOrder 1`)는 `scene/world.ts`에 있다.
- 그림자: 원거리(`lowDetail`)가 아닌 body만 그림자를 던진다. 다만 `world.ts:buildTrain`이 플레이어 열차에서는 투명하지 않은 모든 메쉬를 켠다.

## 동적 요소

| 객체 | 입력 | 방식 |
|---|---|---|
| 량 자세 | 편성 위치, 속도, 시간, 선로 기울기·캔트, 탈선 상태 | 매 프레임 `cars[i]` 변환. 속도 비례로 요동을 조금 더한다 |
| 문짝과 문짝 위 인쇄·띠 | 좌·우 개도 | 정점 셰이더. 메쉬를 다시 올리지 않는다 |
| 문 표시등 | 개도, 시간 | 프래그먼트 셰이더. 0.01~0.985 사이에서 깜박임 |
| 전조등·안개등 | 조작 상태 | 유니폼 2개. 후미등은 항상 점등 |
| 유리 투명도·틴트 | 시점 위치, 시야각, 반구광 | 프래그먼트 셰이더 |
| 손잡이 | 속도, 가속도, 시간 | 정점 셰이더(객실) |
| 주간제어기 | 노치(-9~5) | 손잡이 그룹 회전. 1단 레버는 x축, 구형 2레버는 y축 |
| 운전실·객실 화면 | 속도, 노치, 문, 역, 시간, 배전 정보 | 캔버스 재도장 후 `needsUpdate` |
| 상세 량 | 시점 량 번호 | 량을 바꿀 때만 메쉬 교환 |
| 행선·번호 인쇄 | 편성, 행선, 종별 | 생성 때만. 바뀌면 열차를 다시 만든다 |
| 마주 오는 열차·추월 열차 | 시각표, 거리 | `lowDetail` 편성을 하나씩 두고 위치만 갱신. 추월 열차는 문 개도도 갱신 |
| 일반열차 | 날짜·시각, 거리 | 앞뒤 두 점 평균 위치와 방향으로 량마다 배치. 바퀴·팬터그래프는 움직이지 않는다 |

차륜은 웹에서도 회전하지 않는다.

## 실행 환경 의존

이 영역의 파일 안의 브라우저 의존은 거의 없다.
- `train/photo/K2.ts:33~86`: `CanvasRenderingContext2D`를 인자로 받아 그린다. 글꼴은 `Noto Sans KR`, `Apple SD Gothic Neo`(47행)다. 순환 방향 문구는 정차역 번호로 정한다.
- `train/coatings.ts:26`: `DataTexture`만 쓰며 DOM이 필요 없다.
- 나머지 파일은 three의 `BufferGeometry`, `Group`, `Mesh`, `Color`, `Vector3`만 쓴다. `fetch`, `localStorage`, `Math.random`, `Date.now`는 없다.

간접 의존:
- `train/printing.ts:75,78`의 `document.createElement('canvas')`와 2D 문맥, `train/printing.ts:248`의 `Image`(도쿄 광고). `i18n.ts:25`의 `location`, `navigator`, `localStorage`.
- `placard`·`screen` uv 표는 상수라 캔버스 없이도 정확하다. 글자 픽셀만 글꼴에 의존한다.

직접 확인한 결과: Node 26에서 확장자 해석 훅, 아무 일도 하지 않는 2D 문맥, `location` 대역만 넣고 `makeTrain`을 31개 편성(1호선 4종, K2 3종, KeX 포함)에 실행했다. 일반 상세와 `lowDetail` 모두 오류 없이 만들어졌고, `setLamps`, `update`, `dispose`도 통과했다. `makeIntercity` 6종도 같다. 저장소 파일은 만들지 않았다. JavaScriptCore는 시험하지 않았지만, 타입을 지운 번들과 같은 대역이면 필요한 API는 동일하다.

삼각형 수(실측, 생성 직후 첫 량에 상세 메쉬가 붙은 상태):

| 편성 | 선두 상세 | 중간 기본 | 편성 전체 | 편성 전체 저상세 |
|---|---|---|---|---|
| K1 312025 | 116,416 | 15,420 | 267,684 | 63,648 |
| K2 2017 | 124,816 | 14,008 | 257,464 | 53,616 |
| K5 5101 | 107,612 | 13,694 | 209,682 | 48,696 |
| K9 9017 | 103,792 | 13,992 | 181,312 | 39,052 |
| Kc 321017 | 115,490 | 15,084 | 231,596 | 52,860 |
| Ko A017 | 82,962 | 13,172 | 181,576 | 32,716 |
| Kk 105 | 41,366 | 해당 없음 | 41,366 | 12,714 |
| Kn SL308 | 48,174 | 16,220 | 75,868 | 22,378 |
| KTX 20량 | 3,232 | - | 22,180 | - |
| ITX 6량 | 2,052 | - | 9,104 | - |

## 검증 포즈 제안

따로 적지 않은 항목은 12:00, 맑음, 문 닫힘, 전조등 켬이다. 화각을 맞춘다. 강일·동작·샛강·운정중앙은 지하역이라 하늘 반사 대신 등화와 문을 본다.

1. K1, 정방향, 용산, 외부 시점, 12:00, 맑음. 312025 전면, 등 안 LED 격자, 측면 번호 25, 스커트. 웹은 주소의 `vehicle=`로 312014, 311047, 5111도 같은 자리에서 비교한다.
2. K2, 정·역 양방향, 강변, 외부 시점, 12:00, 맑음. 민트 전면, 내선·외선순환 표기, 2017과 2917의 선두 교체.
3. K2D, 정방향, 신도림, 외부 시점. 흰 다원시스 차체와 무도장 문. 같은 2호선인 포즈 2와 전면이 달라야 한다.
4. K5, 역방향(방화행), 강일, 외부 시점. 선두 번호 5001과 S자 보라 띠, 량 번호.
5. K9X, 정방향, 동작, 정차 후 문 닫힘·절반·열림 세 장, 승강장 높이 측면. 금색 빗살, 문 표시등, 급행 표시기.
6. Kc, 정방향, 옥수, 드론 시점, 12:00. 문짝의 적·청 2단, 팬터그래프 2·5번째 량, 지붕 장치 위치.
7. Kf, 정방향, 가평, 외부 시점. 첫 문에 걸친 파란 곡선 3개가 문 열림과 함께 갈라지는지 확인한다.
8. Ke, 정·역 양방향, 검암, 외부 시점. 선두 2823과 2123, 파란 A필러와 측면 대각선. 시각표가 있는 직통으로 KeX 주황 편성도 찍는다.
9. Kn, 정방향, 샛강, 외부 시점. 세 량의 실제 길이 9.64 m, 문 폭 1.3 m, 고무차륜의 원형과 안내륜.
10. Kk, 정방향, 기흥, 드론 시점. 한 량의 양끝 전면과 앞뒤 등화 색.
11. Ko, 정방향, 운정중앙, 정차 중 문 개도 0, .17, .5, 1. 한 짝 문이 먼저 밖으로 나온 뒤 미끄러지는지 확인한다.
12. K1S, 정방향, 노량진~영등포 사이, 22:00, 전방·드론 시점. 후미 적색등, 전조등 끄고 켠 차이, 야간 유리, 시각표상 지나는 KTX·무궁화·ITX.

## 위험·주의

- 색 공간이 다르다. 웹 정점 색은 sRGB 16진수를 선형으로 바꾼 뒤 8비트로 양자화한 값이다. Metal은 16진수를 셰이더에서 2.2제곱한다. 추출 메쉬를 그대로 올리면 이중 변환이 된다.
- `railFinish`는 정규화하지 않은 u8이다. 실내광은 32를 곱해 반올림하므로 paint의 .045는 실제로 .031이 된다. 셰이더의 .13, .35, 1.85 경계는 이 양자화된 값을 전제로 한다.
- 문 슬라이드는 i16 정규화라 한 성분이 1 m를 넘을 수 없다. GTX-A의 1.339 m는 유니폼 `railPlug`로 따로 곱한다.
- 후미차는 별도로 만든 메쉬를 180도 돌린 것이다. 선두 메쉬를 돌려 쓰면 문 좌우, 후미등, 번호, 손잡이 방향이 모두 틀린다.
- 측면 문구는 좌우 면에서 각각 정상으로 읽히도록 폭에 부호를 준다. 전면도 모듈마다 x 부호 규칙이 다르다. K6, K7, Ka, Kb, Kl, Km, Kp는 `-x`를 쓴다.
- `stripe`는 고정 벽뿐 아니라 문짝에서도 불린다. 문짝인지는 |x|가 반폭보다 작은지로 판정하며, 이때 현재 슬라이드 벡터를 그대로 물려받는다. 선두 첫 칸은 z0가 `-길이/2+.48`인지로 판정하므로 기준 좌표를 바꾸면 도장이 사라진다.
- 차량 길이를 배율로 맞추지 않는다. 현재 방식은 경전철의 문 폭, 바퀴, 등화까지 줄인다. 계통별 실치수로 만든 메쉬가 필요하다.
- 웹 전차선은 4.6 m로 통일돼 있고(`scene/catenary.ts`), Metal 노선표는 지상에 5.5 m를 쓴다. 팬터그래프와 전차선을 같이 고쳐야 한다.
- 전면 유리는 개구부 뒤에 불투명 면이 없다는 전제다. 유리 패스를 넣기 전에 차체만 옮기면 앞이 뚫려 보인다.
- `nose.ts` 본문, `fittings.ts`, `equipment.ts:oedoGear`, 도쿄용 `bandProfile`은 서울판에서 실행되지 않는다. 이식 범위에서 빼면 작업량이 크게 준다.
- 파일 주석에 나온 실차 사진 치수는 추정값이다. 정확한 기준은 사진이 아니라 이 TypeScript 좌표다.
