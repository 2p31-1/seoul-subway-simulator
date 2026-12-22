# 인천공항 자기부상 여섯 역

인천공항1터미널(101)부터 용유(106)까지 역마다 지붕, 승강장, 역사를 따로 그린다. 코드는 [`src/scene/stations`](../src/scene/stations)의 `maglev*.ts`, 궤도 겉면은 [`guideway.ts`](../src/scene/guideway.ts)의 `maglevGuide`에 있다. 사진은 저장소에 두지 않고 출처만 적는다.

자료의 등급은 세 가지다.

- **실측**: OpenStreetMap의 외곽선과 선형.
- **사진 추정**: 사진에서 읽은 모양, 색, 간격, 높이. 도면이나 치수표로 확인하지 못했다.
- **공용 모델**: 다른 역과 함께 쓰는 물건. 그 역의 실물과 다를 수 있다.

| 역 | 실측 | 사진 추정 | 공용 모델 |
|---|---|---|---|
| 인천공항1터미널 | 교통센터 외곽, 두 선로 사이의 섬식 승강장과 선로 간격 13 m | 교통센터의 은색 겉면과 높이, 녹색 유리 띠, 꼭대기 유리관, 선로마다 하나씩 있는 유리 볼트, 녹색 바닥과 개표기 | 안전문 구조 |
| 장기주차장 | 역사 외곽, 둘레 주차장 네 곳의 범위와 통로 간격 17.5 m(OSM 233543912, 279346989, 279346991, 279346992) | 세워 둔 차의 수와 색, 가로등, 주차장 높이, 타원 지붕, 반투명 채광 띠, 푸른 계단 띠, 덮인 계단 | 안전문 구조, 계단 |
| 합동청사 | 역사 외곽 | 한쪽 끝이 둥근 지붕, 유리 옆벽, 덮인 계단 | 안전문 구조, 계단 |
| 파라다이스시티 | 역사 외곽, 플라자 지붕 외곽(OSM 841263123) | 선로 위 유리 천창, 붉은 유리판, 역 앞 82 m의 아치 | 안전문 구조, 계단 |
| 워터파크 | 역사 외곽 | 유리 천창, 역사를 받치는 V자 기둥 | 안전문 구조, 계단 |
| 용유 | 역사 외곽 | 모서리가 둥근 지붕, 종착 안내 | 안전문 구조, 계단 |

교통센터는 레일 위 약 31 m까지 오르는 껍질 하나로 그린다. 바닥 모양은 지도 외곽선을 따르고, 옆으로 뻗은 낮은 지붕은 넓은 곳 몇 군데만 이어 단순하게 했다. 굴 입구는 사진처럼 선로마다 하나씩 있다. 승강장에서 보이는 안쪽 유리의 뼈대는 빛을 받지 않는 얇은 띠로 그린다.

승강장에서 아래층으로 내려가는 구멍은 유리 난간으로 둘렀다. 입구에는 검은 손잡이와 유리 옆판, 흰 진입 표시 기둥 두 개를 두었다. 사진의 에스컬레이터 두 대에서 모양만 가져왔고, 발판은 다른 역과 같은 계단이다.

궤도는 밝은 옆 레일, 어두운 틈 위의 가로 받침, 가운데 흰 띠, 두 선로 사이의 난간 통로로 나눈다. 간격과 폭은 모두 사진 추정이다.

역 사이의 고가는 [`maglev-girder.ts`](../src/scene/stations/maglev-girder.ts)가 그린다. 선로마다 폭 2.1 m의 좁은 상자형 거더가 하나씩 있고, 두 거더 사이는 비어 있으며 바깥 난간벽이 없다. 둥근 기둥과 가로 머리가 두 거더를 함께 받친다. 선로가 7 m 넘게 벌어지는 인천공항1터미널 앞에서는 거더마다 기둥을 세웠다. 모양은 아래 2019년 앞면 영상에서 확인했고, 거더 깊이와 기둥 지름, 25 m 간격은 사진 추정이다.

## 역 둘레의 건물

장기주차장부터 용유까지 선로에서 보이는 건물 열일곱 동은 [`maglev-town.ts`](../src/scene/stations/maglev-town.ts)가 따로 그린다. 공용 건물 자료의 자리를 그대로 쓰고 외벽만 바꾼다. 벽과 유리를 그리는 부품은 [`town-parts.ts`](../src/scene/stations/town-parts.ts)에, 건물 자료와 잇는 표는 [`town.ts`](../src/scene/stations/town.ts)에 있다. 상호와 상표는 옮기지 않았다.

- **실측**: 외곽선(OpenStreetMap), 자료에 층수가 적힌 건물의 층수, 하얏트 서쪽 동의 높이 51 m.
- **사진 추정**: 나머지 높이, 창의 배열, 색, 지붕 모양. 네스트호텔의 지붕 39 m, 띄운 밑면 8 m, 단이 바뀌는 24 m는 영상 화면에서 두 모서리까지의 거리를 맞춰 계산했다. 플라자의 접힌 지붕은 처마 21~30 m, 마루 33 m로 보았고 오차가 크다.
- **다른 점**: 접힌 지붕의 면 수와 마루 위치는 단순하게 했다. 멀리 있을 때는 공용 원경 상자로 바뀐다.

## 알고 있는 차이

- 두 방향이 같은 건물을 쓰도록 지붕을 두 선로의 가운데에 맞춰 대칭으로 그린다.
- 게임의 지면은 레일보다 일정하게 낮아 역사 높이와 계단 길이를 여기에 맞췄다.
- 여러 해의 사진이 섞여 있다. 간판의 옛 이름은 옮기지 않았다.

## 사진

- 인천공항1터미널: [승강장](https://m.blog.naver.com/xcheto/224473459155), [유리 볼트](https://www.youtube.com/watch?v=Z7a0anGkY_A&t=639s), [승강장 2013](https://commons.wikimedia.org/wiki/File:Incheon_Airport_Maglev_Vehicle_Cropped.jpg)
- 장기주차장: [외관](https://commons.wikimedia.org/wiki/File:Long_Term_Parking_Station.jpg), [승강장과 역사](https://m.blog.naver.com/digmon2001/220626207204)
- 합동청사: [승강장](https://commons.wikimedia.org/wiki/File:Administration_Complex_Station_Platform.jpg), [승강장과 역사](https://m.blog.naver.com/digmon2001/220626426575)
- 파라다이스시티: [승강장](https://commons.wikimedia.org/wiki/File:StationParadiseCity.jpg), [승강장과 역사](https://m.blog.naver.com/digmon2001/221174864448)
- 워터파크: [승강장과 역사](https://m.blog.naver.com/digmon2001/220626442590), [승강장](https://t1.daumcdn.net/cfile/tistory/99E256395A40A8DC14)
- 용유: [승강장](https://commons.wikimedia.org/wiki/File:Yongyu_Station_Platform.jpg), [승강장과 역사](https://m.blog.naver.com/digmon2001/220626450271)
- 궤도와 역 앞뒤: [용유 방면 2019](https://www.youtube.com/watch?v=Hxhsn7hT33Q), [인천공항1터미널 방면 2019](https://www.youtube.com/watch?v=Z7a0anGkY_A)
