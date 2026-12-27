# 9호선 8량 승강장

9호선 열차는 6량이지만 1·2단계(개화~종합운동장) 승강장은 8량 길이로 지었다. 도면, 영상, 지도로 확인한 것과 추정한 것을 나눠 적는다.

## 확인한 것

| 항목 | 내용 | 근거 |
| --- | --- | --- |
| 승강장 길이 | 165 m. 정거장 중심에서 양쪽으로 82.5 m | 승강장이 그려진 도면: A-501 가양(평면 165,000), A-411 마곡나루(종단면 165,000), A-711 염창(종단면 165,573), A-803 당산(종단면, 중심에서 끝까지 82.5 m). 윗층 평면의 같은 치수: A-601 증미, A-1202 신논현(165,000) |
| 6량 정차 위치 | 승강장 한가운데. 앞뒤로 1량씩 남는다 | A-501의 승강장 층에 6량 열차의 윤곽이 중심에 맞춰 그려져 있다 |
| 안전문 | 8량분이 모두 있다(량마다 4개) | A-501 가양의 네 면, A-102 김포공항. 2014년 전면 영상의 여의도·노량진·고속터미널, 2017년 전면 영상의 봉은사·종합운동장에서 정차한 열차 앞으로 안전문이 계속된다(당시 4량) |
| 개화 | 168.8 m. 정차 위치에서 김포공항 쪽으로 107.6 m, 대합실 쪽으로 61.2 m여서 남는 2량이 모두 김포공항 쪽에 있다 | OSM way 226245427을 모델의 정차 위치에 투영 |
| 3단계(삼전~중앙보훈병원) | 구조물은 8량, 마감과 안전문은 6량까지 | [서울시 2024-07-23](https://mediahub.seoul.go.kr/archives/2011776), 나무위키 |

- 도면: 서울시메트로9호선 「9호선(1단계) 용역원 대기실 환경개선 공사」 [설계도면](https://www.g2b.go.kr/pn/pnp/pnpe/UntyAtchFile/downloadFile.do?bidPbancNo=20240909598&bidPbancOrd=000&fileSeq=15&fileType=&prcmBsneSeCd=07)(나라장터 20240909598, 52쪽)
- 영상: [급행 전 구간 2014년](https://www.youtube.com/watch?v=DvhYSfwWIuI), [2단계 2017년](https://www.youtube.com/watch?v=WzyIQzoJ_NM)
- 배경: [이데일리 2019-12-26](https://v.daum.net/v/20191226012108981?f=p)(승강장은 8량 기준), 나무위키 「서울 지하철 9호선」 2026-12-20 판(1~2단계의 안 쓰는 부분은 체인, 3단계는 대부분 가벽)

급행 정차역과 일반역의 길이 차이는 찾지 못했다. 도면이 있는 역 가운데 증미만 일반역이고 나머지는 급행 정차역이다.

## 모델

- 902~930은 `platformLength` 165 m다. 간격, 측선, 터널, 전차선, 승강장 구간의 기울기와 곡선이 이 길이를 따른다. 열차의 정차 위치는 바뀌지 않았으므로 시각표와 자동 운전, 정위치 판정도 그대로다.
- 901은 `platformReach`가 김포공항 쪽만 107.6 m로 늘린다. 두 선로는 승강장 끝을 지나 64 m 안에 좁아져 174 m의 분기기 앞에서 만난다.
- 남는 칸의 안전문은 고정된 문짝이고 열리지 않는다. 문 앞 점자블록과 조명도 8량분이다(`spare-cars.ts`).
- 902 김포공항은 9호선과 공항철도가 지하 3층과 4층에서 섬식 승강장을 함께 쓴다. 도면 A-102와 A-103에서 두 회사의 안전문은 모두 기둥 X00부터 X22까지 7.5 m 간격 22칸, 165 m이며 정거장 중심은 X11이다. 9호선 902와 공항철도 A05를 이 길이로 맞췄다(이전 모델은 200 m). 승강기의 중심(−56.25 m)도 같은 기둥 번호에서 읽었다. 도면은 축소판이라 자리의 오차는 1 m쯤이다.
  - 두 층을 함께 그리고 에스컬레이터를 네 대씩 두었다. 지하 3층과 4층 사이가 세 무리(정거장 중심에서 동쪽으로 −43.9~−24.8, 15.7~34.6, 45.7~64.6 m), 지하 3층에서 지하 2층으로 오르는 것이 세 무리(발치 −23.4, 5.9, 36.2 m)이고 모두 서쪽으로 오른다. 자리와 대수는 도면, 모습은 사진 227·24832·41320·41327에서 읽었다. 두 층의 높이 차 6.9 m는 레일 깊이의 차이고, 지하 3층에서 2층까지도 같다고 둔 것은 추정이다.
  - 지하 3층 서쪽 끝은 개찰구와 5호선 환승통로로 이어지고, 그 끝에 에스컬레이터 두 대와 9호선 쪽 계단이 있다(도면 A-102, 사진 31365·24831). 통로의 천장 높이와 계단 위는 추정이다.
  - 지하 2층은 도면을 찾지 못해 에스컬레이터가 닿는 만큼만 추정으로 두었다. 5호선, 김포골드라인, 서해선은 안내판이 가리키기만 하고 걸어서 닿지는 않는다. 양 끝은 셔터로 막았다.
  - 맞은편 노선의 열차는 그 노선의 시각표(`data/service`)대로 와서 서고 떠난다(`scene/gimpo_trains.rs`). 승강장에 내려 선 사람에게는 다른 층의 두 노선도 보인다. 직통열차는 서지 않으므로 시각표에 통과 시각이 있을 때만 지나간다. 역으로 드나드는 빠르기는 추정이다.
- 정차 안내 표시기는 안 쓰는 첫 두 문 사이의 고정 유리에 있다.

## 구조가 다른 역

| 역 | 모델 | 구분 |
| --- | --- | --- |
| 신논현(925), 중앙보훈병원(938) | 2면 3선. 중앙보훈병원 방면은 벽 쪽 승강장, 개화 방면은 양쪽에 열차가 서는 섬식([`nine-loop.ts`](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/nine-loop.ts)) | 형식은 노선 자료의 단면과 OSM 선로, 사진으로 확인. 섬의 폭 9 m는 사진 추정. 세 번째 선로는 신논현 양쪽과 중앙보훈병원 서쪽에서 개화 방면 본선에 붙는다. 자리는 아래 「김포공항~종합운동장의 굴 모양」에 적었다 |
| 당산(913) | 가운데 계단 사이가 높게 트인 홀, 기둥마다 긴 조명을 단 깊은 보([`nine-hall.ts`](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/nine-hall.ts)) | 있다는 것은 사진 확인, 길이 22.6 m와 높이는 추정 |
| 샛강(916) | 벽 타일이 위까지 이어지는 높은 홀, 벽에서 떨어진 네모 기둥과 그 위의 세로 보, 끝벽 위쪽의 창 | 있다는 것은 사진 확인, 길이와 높이(7.35 m)는 추정 |
| 등촌(909), 노량진(917), 선정릉(927) | 벽에서 떨어져 선 굵은 원기둥과 그 뒤의 통로. 지름 1.36, 1.4, 1.6 m, 승강장 폭 6.6, 6.8, 7.2 m | 기둥이 떨어져 선 것은 사진 확인([등촌](https://m.blog.naver.com/qkrtmdwns0x/222692091851), [노량진](https://commons.wikimedia.org/wiki/File:20260905_9%ED%98%B8%EC%84%A0_%EB%85%B8%EB%9F%89%EC%A7%84%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [선정릉](https://commons.wikimedia.org/wiki/File:Seonjeongneung_Station_20150328_143401398.JPG)). 지름은 안전문 높이에 견준 사진 추정, 폭과 간격은 추정 |
| 공항시장(903), 신방화(904), 선유도(912), 여의도(915) | 벽에서 떨어져 선 기둥과 그 뒤의 통로. 903과 904는 네모 판 기둥, 912와 915는 굵은 원기둥(지름 1.24, 1.4 m). 승강장 폭 6.4 m, 여의도 6.8 m. 여의도의 기둥은 가운데 84 m에만 있다 | 기둥은 사진 확인([공항시장](https://commons.wikimedia.org/wiki/File:20260721_%EA%B3%B5%ED%95%AD%EC%8B%9C%EC%9E%A5%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [신방화](https://commons.wikimedia.org/wiki/File:20260721_%EC%8B%A0%EB%B0%A9%ED%99%94%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [선유도](https://commons.wikimedia.org/wiki/File:Seoul-metro-line-9-912-Seonyudo-station-platform-20180914-155830.jpg), [여의도](https://m.blog.naver.com/correctgame/224510600636)). 치수는 추정 |
| 봉은사(929), 종합운동장(930) | 벽에서 떨어져 선 굵은 원기둥과 그 뒤의 넓은 자리. 지름 1.2, 1.7 m, 승강장 폭 7.2 m. 종합운동장의 기둥은 가운데 84 m에만 있고, 그 바깥 벽은 위로 갈수록 안으로 휘어 간접등 아래에서 끝난다 | 기둥과 휜 벽은 사진 확인([봉은사](https://commons.wikimedia.org/wiki/File:Seoul-metro-line-9-929-Bongeunsa-station-platform-20181124-111950.jpg), [종합운동장](https://m.blog.naver.com/digmon2001/220340410765)). 치수와 기둥이 끝나는 자리는 추정 |
| 증미(908), 염창(910), 흑석(919), 구반포(921), 신반포(922), 사평(924), 언주(926), 삼성중앙(928), 삼전(931) | 벽을 따라 선 기둥이 없다 | 사진 확인([증미](https://commons.wikimedia.org/wiki/File:Q59989_Jeungmi_A02.JPG), [염창](https://commons.wikimedia.org/wiki/File:Yeomchang_Station_Platform.jpg), [사평](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=4039), [흑석](https://m.blog.naver.com/qkrtmdwns0x/222693977515), [구반포](https://m.blog.naver.com/digmon2001/50187275788), [신반포](https://m.blog.naver.com/qkrtmdwns0x/222694028682), [언주](https://m.blog.naver.com/qkrtmdwns0x/223344938147), [삼성중앙](https://commons.wikimedia.org/wiki/File:Seoul-metro-line-9-928-Samseong-jungang-station-platform-20181124-105824.jpg), [삼전](https://m.blog.naver.com/qkrtmdwns0x/222694221314)) |
| 동작(920), 신논현(925), 중앙보훈병원(938) | 섬 기둥의 앞뒤에 급행과 일반이 어느 쪽에서 떠나는지 알리는 띠. 1단계 두 역은 역명판 위의 가는 띠, 중앙보훈병원은 높은 띠 | 띠의 모양은 사진 확인, 모든 기둥에 붙인 것은 추정. 신논현과 중앙보훈병원에서는 세 번째 선로 쪽을 일반으로 적었는데 이 배정도 추정이다 |
| 석촌(933), 송파나루(934) | 둥근 기둥 둘레 바닥에 짙은 돌 고리 | 사진 확인([석촌](https://m.blog.naver.com/digmon2001/221461839796), [송파나루](https://m.blog.naver.com/qkrtmdwns0x/222694326983)), 크기는 추정 |
| 석촌(933) | 승강기를 품은 긴 벽체. 양 끝이 둥글고 기둥 줄 위에 선다([`nine-machines.ts`](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/nine-machines.ts)) | 사진 44580, 6736, 6738. 길이, 판의 순서, 놓인 끝은 추정 |
| 언주(926), 선정릉(927), 삼전(931)~중앙보훈병원(938)의 바닥 | 다른 역에 있는 가로 검은 띠가 없다 | 사진 확인([삼전](https://commons.wikimedia.org/wiki/File:931_Samjeon_Platform.jpg), [송파나루](https://commons.wikimedia.org/wiki/File:934_Songpanaru_platform.jpg), [한성백제](https://commons.wikimedia.org/wiki/File:935_Hansung_Baekje_platform.jpg), [둔촌오륜](https://commons.wikimedia.org/wiki/File:937_Dunchon_Oryun_Platform.jpg), [중앙보훈병원](https://commons.wikimedia.org/wiki/File:VHS_Medical_Center_Station_platform_in_2018.jpg)) |
| 언주(926)~봉은사(929)의 등 | 언주와 선정릉은 선로 방향 두 가닥 등이 사이를 띄고 두 줄로, 삼성중앙과 봉은사는 문을 따라 끊기지 않는 한 줄로 놓인다. 1단계 역의 벽 쪽 넓은 등 상자는 없다 | 사진 확인([언주](https://commons.wikimedia.org/wiki/File:Eonju_Station_20150328_141133947.JPG), [선정릉](https://commons.wikimedia.org/wiki/File:Q46111_Seonjeongneung_A04.JPG)). 등 사이 거리는 추정 |
| 중앙보훈병원(938)의 등 | 안전문에서 약 2.3 m 안쪽에 세로로 이어진 긴 등이 있고 문 앞에는 네모 등이 있다. 섬 승강장의 에스컬레이터 둘레는 가로 등이다 | 사진 확인(원장 496, 2955, 3344, 28740, 30174). 2.3 m와 등이 바뀌는 자리(가운데에서 20.5 m)는 추정 |
| 삼전(931)~중앙보훈병원(938)의 문 앞 등 | 네모난 판 등이 문마다 놓인다. 삼전·석촌고분·송파나루·둔촌오륜·중앙보훈병원은 문 가운데를 두고 둘씩이고, 송파나루는 둘이 거의 붙어 있다. 석촌·한성백제는 하나씩이다. 올림픽공원은 고르게 놓았다 | 둘씩인 것은 사진 확인([삼전](https://m.blog.naver.com/qkrtmdwns0x/222694221314), [송파나루](https://m.blog.naver.com/qkrtmdwns0x/222694326983)). 둘 사이 거리는 사진에서 어림 |
| 송파나루(934)의 계단 앞 천장 | 가로로 얕게 휜 천장이 판 천장 위로 물러나 있고 테두리 뒤에서 빛이 나온다. 그 아래에는 기둥이 없다 | 있다는 것은 사진 확인([송파나루](https://m.blog.naver.com/qkrtmdwns0x/222694326983)). 길이 9 m, 폭 3.9 m, 깊이는 추정 |
| 송파나루(934)의 계단 어귀 | 계단과 에스컬레이터 양옆에 연회색 판을 댄 네모 기둥이 서고 그 뒤로 벽이 이어진다. 기둥 사이 유리 띠 아래에 나가는 곳 판이 걸린다 | 모양은 사진 확인([송파나루](https://commons.wikimedia.org/wiki/File:934_Songpanaru_platform.jpg)). 기둥 폭 0.6 m와 벽 길이는 추정 |
| 언주(926), 삼성중앙(928), 봉은사(929) | 에스컬레이터 앞 벽의 노란 세로 띠. 봉은사는 에스컬레이터 두 대와 ㄷ자 유도 띠 | 있다는 것은 사진 확인([봉은사](https://commons.wikimedia.org/wiki/File:Bongeunsa_Station_Platform_201604.JPG), [언주](https://commons.wikimedia.org/wiki/File:Eonju_Station_20150328_141133947.JPG)), 자리와 크기, 대수는 추정 |
| 올림픽공원(936) | 에스컬레이터 어귀 양옆의 은색 난간과 검은 머리의 흰 기둥 | 사진 확인([승강장 에스컬레이터](https://commons.wikimedia.org/wiki/File:936_Olympic_Park_Platform_line9.jpg)), 길이는 추정 |
| 지하역의 계단과 에스컬레이터 | 옆이 트인 비탈 옆판 위에 난간이나 유리 옆판을 두고, 밝은 천장 구멍으로 올라간다. 뒤쪽은 벽과 같은 판으로 막는다 | 모양은 사진 확인([신반포](https://m.blog.naver.com/qkrtmdwns0x/222694028682), [삼성중앙](https://commons.wikimedia.org/wiki/File:Seoul-metro-line-9-928-Samseong-jungang-station-platform-20181124-105824.jpg), [송파나루](https://commons.wikimedia.org/wiki/File:934_Songpanaru_platform.jpg)), 자리·수·기울기는 추정 |
| 석촌고분(932) | 가운데 기둥 둘레에 타원형으로 파인 천장([`nine-oval.ts`](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/nine-oval.ts)) | 사진 추정 |

- 사진: 신논현 [2026-08](https://commons.wikimedia.org/wiki/File:20260814_9%ED%98%B8%EC%84%A0_%EC%8B%A0%EB%85%BC%ED%98%84%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5_3.jpg), [2022-06](https://commons.wikimedia.org/wiki/File:20220606_9%ED%98%B8%EC%84%A0_%EC%8B%A0%EB%85%BC%ED%98%84%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [중앙보훈병원](https://m.blog.naver.com/qkrtmdwns0x/222694353273), 당산 [2026-07](https://commons.wikimedia.org/wiki/File:20260730_9%ED%98%B8%EC%84%A0_%EB%8B%B9%EC%82%B0%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [홀](https://m.blog.naver.com/qkrtmdwns0x/222692191976), [샛강 2026-11](https://m.blog.naver.com/gtree5115/224477670879), [석촌고분](https://commons.wikimedia.org/wiki/File:Seokchon_Gobun_Station_2.JPG)

## 추정한 것

- 체인의 생김새(기둥, 노란색과 흰색 두 줄)와 위치(열차 끝에서 1.3 m). 사진을 찾지 못했다.
- 도면이 없는 1단계 역과 2단계 역의 165 m. 8량 규격이라는 자료와 같은 표준을 적용했다.
- 개화 끝 난간의 치수와 자리. 2022년 사진(32440, 7938, 47646~47648)에서 안전문은 6량까지이고, 기둥 줄의 세로살 난간이 승강장을 막는다. 그 앞 양쪽에 주황 기둥의 거울이 있고, 난간 너머 가장자리에는 문 자리마다 트인 낮은 난간이 이어진다. 앱만 이렇게 고쳤다(`ends_gaehwa.rs`). 난간의 높이, 칸의 폭, 거울의 크기는 사진에서 어림했다.
- 가양에는 체인을 두지 않았다. 도면에서 계단이 승강장 양 끝에 있어 승객이 지나간다. 다른 역의 실제 계단 위치는 반영하지 않았고, 공용 모델은 중앙 계단이다.
- 안 쓰는 구간의 조명과 안내판은 나머지 구간과 같게 두었다. 꺼져 있다는 자료는 없다.
- 3단계 역은 6량 길이에서 벽으로 끝난다. 벽 뒤에 남은 승강장 구조물은 만들지 않았다.

검사: `node --test tests/eight-car-platforms.test.mjs`, `node scripts/seoul/audit-envelope.mjs --stations K9 K9X`. 비교 포즈는 태그 `@k9-eight`이다.

## 마감

지하역의 벽, 기둥 명판, 의자는 [`nine-station.ts`](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/nine-station.ts)에 개통 단계별로 나누어 두었다. 치수는 모두 **사진 추정**이다.

| 구분 | 1단계(902~925) | 2·3단계(926~938) |
| --- | --- | --- |
| 벽 | 검은 굽 위에 회색 석재 띠(0.13~0.54 m), 그 위로 0.8 m 높이의 밝은 판 | 석재 띠 없이 밝은 판. 줄눈 높이는 같다 |
| 역명판 | 벽판과 같은 도기판. 이웃한 줄눈 사이에 꼭 맞는다 | 얇은 틀에 끼운 짙은 유리판, 점선 노선과 화살표 |
| 둥근 기둥 | 도기 명판이 기둥 면을 따라 휜다 | 짙은 유리 명판이 휜다 |
| 의자 | 회색 철제 상자에 밝은 나무 뚜껑. 증미·선유도·사평은 짙은 나무 | 회색 철제 틀에 짙은 나무 살. 선정릉·삼성중앙은 밝은 살과 가운데 팔걸이 |

- 사진: [염창 승강장](https://commons.wikimedia.org/wiki/File:Yeomchang_Station_Platform.jpg), [등촌 승강장 2025-07](https://commons.wikimedia.org/wiki/File:20250702_%EB%93%B1%EC%B4%8C%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [공항시장 의자](https://m.blog.naver.com/qkrtmdwns0x/222691997732), [마곡나루 기둥 명판](https://m.blog.naver.com/jeon704/222910552260), [봉은사 의자](https://m.blog.naver.com/qkrtmdwns0x/222694183664), [석촌고분 기둥 명판](https://m.blog.naver.com/qkrtmdwns0x/222694234448)
- 섬식의 둥근 기둥 반지름은 마곡나루·국회의사당·동작 0.7 m, 석촌고분·둔촌오륜·중앙보훈병원 0.8 m로 천장 높이에 견주어 읽었다(사진 추정). 나머지 역은 0.58 m다(공용 모델).

마곡나루와 석촌고분의 오르내리는 길은 에스컬레이터이고, 중앙보훈병원 에스컬레이터의 옆면은 은색 판이다. 흑석과 석촌고분은 점자 줄이 승강장을 끝까지 가로지른다. 국회의사당은 의자가 두 줄로 붙어 있고, 여의도는 벽을 따라 의자가 이어진다(모두 사진 확인, 자리와 크기는 추정).

바닥은 902~938 모두 윤나는 밝은 화강석이며 공용 바닥 재질을 쓴다. 색은 역마다 [승강장 조사](seoul-station-survey.md)의 값을 쓴다. 여의도, 동작, 고속터미널에는 안전문과 나란한 노란 유도 띠가 이어진다(사진 확인). 한성백제와 둔촌오륜의 기둥 둘레에는 짙은 돌이 깔려 있다(사진 확인, 크기는 추정).

문 둘레는 역 안 사진 40여 장을 견줘 맞췄다.

| 부분 | 모습 | 근거 |
| --- | --- | --- |
| 문 앞 점자판 | 노란 판 여섯 장에 검은 세모 셋. 양 끝은 문을 향하고 가운데는 문 반대쪽을 향한다 | 사진 확인(당산, 신반포, 언주, 삼성중앙, 봉은사, 삼전, 석촌고분, 송파나루, 한성백제, 올림픽공원, 둔촌오륜, 중앙보훈병원). 가운데 세모의 문 번호는 그리지 않았다 |
| 계단 앞 점자 줄 | 가장 가까운 문의 점자판까지 이어진다 | 신반포, 한성백제, 올림픽공원, 둔촌오륜은 사진 확인. 다른 역은 같은 꼴로 추정 |
| 문 위 띠 | 매끈한 회색 판에 역 이름을 바로 인쇄. 지난 역은 흐리고 다음 역 앞에 노란 세모(급행은 빨간 세모), 급행역은 위에 빨간 줄 | 사진 확인. 글자 크기는 추정 |
| 문 위 화면 | 2·3단계 역은 띠 안에 화면 두 개(다음 열차, 영상)가 나란히 박혀 있다. 문 넷마다 하나는 추정이며 영상 쪽은 실제 광고가 아닌 무늬다 | 사진 확인(926~938) |
| 문 유리 | 짙은 바탕에 노란 "발빠짐 주의!" | 사진 확인(선유도, 사평, 언주, 봉은사, 종합운동장, 삼전, 송파나루, 올림픽공원). 다른 역은 추정 |
| 문 사이 유리 | 흰 바탕의 노선도. 넷마다 하나는 추정이고 노선은 실제 지도를 옮기지 않은 무늬다 | 사진 확인(봉은사, 종합운동장, 삼전, 석촌, 올림픽공원, 중앙보훈병원) |
| 자판기와 휴지통 | 등촌·신목동·국회의사당·샛강·노량진·노들·흑석·동작에 역마다 다른 묶음. 늘어선 차례는 사진을 따르고 승강장 안의 자리는 추정이며 상표는 그리지 않는다 | 사진 확인([노량진](https://m.blog.naver.com/qkrtmdwns0x/222693965879) 등 여덟 역) |
| 신목동 기둥 | 벽에서 튀어나와 앞면이 반원으로 둥근 판 기둥. 벽과 같은 높이의 가로 줄눈과 회색 밑단. 앞뒤 길이는 추정 | 사진 확인([승강장](https://commons.wikimedia.org/wiki/File:20260728_신목동역_승강장.jpg)) |
| 안전구역 | 언주·종합운동장은 역무실 창, 붉은 비상전화 표시, 붉은 등이 달린 기둥. 선정릉은 창 두 개와 비상전화 표시. 자리는 추정이다 | 사진 확인([언주](https://m.blog.naver.com/qkrtmdwns0x/223344938147), [선정릉](https://m.blog.naver.com/qkrtmdwns0x/223344961033), 종합운동장) |
| 의자 | 흑석·신반포·사평·선정릉은 둘씩 나란하고 사평은 한쪽 판이 옅다. 신방화는 의자 끝에 소화기가 있다. 공항시장은 의자 하나가 돌 받침 셋에 손잡이 둘이다 | 사진 확인([흑석](https://m.blog.naver.com/qkrtmdwns0x/222693977515) 등 다섯 역) |
| 문 사이 전면 광고 | 신방화·증미·노들은 문 높이의 금색 판과 그 위의 밝은 등 상자. 문 여섯마다 하나는 추정이고 그림과 글은 새로 지었다 | 사진 확인([증미](https://m.blog.naver.com/qkrtmdwns0x/222692084898), [노들](https://m.blog.naver.com/qkrtmdwns0x/222693972069), [신방화](https://m.blog.naver.com/qkrtmdwns0x/222692003572)) |
| 문 사이 시 | 신방화·삼성중앙은 유리에 흰 글씨로 시가 적혀 있다. 시는 새로 지었고 자리는 추정이다 | 사진 확인([신방화](https://m.blog.naver.com/qkrtmdwns0x/222692003572), [삼성중앙](https://m.blog.naver.com/qkrtmdwns0x/222694173667)) |
| 의자(2·3단계) | 양 끝이 네모 고리인 회색 철제 틀에 통나무판. 선정릉~종합운동장은 좌판 위에 낮은 고리 팔걸이 둘 | 사진 확인(927~929, 930~934, 936~938). 언주, 한성백제는 추정 |

안전문의 고정 유리에는 허리 높이에 붉은 띠가 있고, 여닫는 문에는 띠 없이 둥근 안내 표시 세 개만 있다. 염창, 노량진, 노들, 신반포, 고속터미널, 선정릉, 종합운동장, 삼전의 사진에서 읽었다. 역 이름이 없는 다른 지하역에도 같은 문을 쓴다(공용 모델). 계단 뒷벽의 포스터는 사진에 없어 뺐다. 문틀 아래의 금색 줄과 벽 앞 바닥의 흰 줄도 사진에 없어 지웠다. 종합운동장에는 벽을 따라 굵은 검은 띠를 두었고(사진 확인, 폭 0.5 m는 추정), 가양의 긴 의자는 회색 철제 상자 두 개로 바꿨다.

## 김포공항의 층과 환승 통로
9호선과 공항철도가 함께 쓰는 지하 3층(B3)과 4층(B4), 그 위의 대합실(B2)과 지하 1층(B1)의 가장자리, 5호선으로 가는 두 길을 앱에서 걸어 다닐 수 있다. 코드는 `gimpo_banks.rs`(에스컬레이터), `gimpo_hall.rs`(B3 개찰구와 안내판), `gimpo_concourse.rs`(B2 대합실과 동쪽 경사로), `gimpo_ways.rs`(5호선으로 가는 서쪽 길), `gimpo_walls.rs`(벽에 걸린 것과 5호선 선로), `gimpo_mall.rs`(지하 1층의 상가 통로), `gimpo_trains.rs`(맞은편과 다른 층의 열차)다. 웹판에는 없다.

| 자리 | 앱의 모습 | 근거 |
|---|---|---|
| B3~B4, B3~B2의 에스컬레이터 | 세 무리씩, 한 무리에 네 대. 모두 서쪽으로 오른다 | 자리와 수는 도면 A-102·A-103, 모양은 사진([1](https://commons.wikimedia.org/wiki/File:202403_AREX_and_L9_Eastbound_Platform_of_Gimpo_International_Airport_Station.jpg), [2](https://commons.wikimedia.org/wiki/File:902_%EA%B9%80%ED%8F%AC%EA%B3%B5%ED%95%AD_%ED%99%98%EC%8A%B9%ED%86%B5%EB%A1%9C.JPG)). B3~B4는 6.9 m, B3~B2는 7.67 m(도면 A-111) |
| B2 대합실 | 폭 33.5 m의 홀. 가운데가 B1까지 트여 천장이 11.7 m 위에 있다. 은빛 기둥 세 줄이 두 층을 지나고, 북쪽에 B1의 회랑이 내민다. 서쪽 에스컬레이터 위로 B1에 오르는 에스컬레이터 네 대와 계단 둘이 있다 | 벽, 기둥, 트인 곳, 계단, 개찰구의 자리는 도면 A-101, 높이는 A-111. 모습은 사진([1](https://commons.wikimedia.org/wiki/File:202403_Main_Concourse_of_Gimpo_International_Airport_Station.jpg), [2](https://m.blog.naver.com/digmon2001/221761026422)) |
| B2에서 5호선으로 가는 동쪽 길 | 참이 셋인 경사로로 3 m 오른다 | 도면 A-101. 이 자리의 사진은 찾지 못해 마감은 추정 |
| B3 서쪽의 개찰구 둘 | 역 가운데에서 86 m와 120 m. 앞의 것은 여섯 칸, 뒤의 것은 다섯 칸 | 자리는 도면 A-102, 앞의 칸 수는 [사진](https://brunch.co.kr/@bigstar102/177), 뒤의 칸 수는 도면. 뒤의 넓은 문은 없다 |
| 5호선으로 오르는 길 | 에스컬레이터 두 대와 참이 셋인 계단. 10.7 m 오른 뒤 디딤판에서 뒤로 돌아 5호선 벽의 입으로 나간다. 입은 가운데 기둥이 둘로 나눈다 | 평면은 도면 A-101·A-102. 오르는 높이는 치수로 적힌 값이 아니라 계단의 단 수와 에스컬레이터의 길이, 건너편 경사로에서 셈했다. 에스컬레이터와 계단은 [사진 확인](https://commons.wikimedia.org/wiki/File:902_%EA%B9%80%ED%8F%AC%EA%B3%B5%ED%95%AD_%ED%99%98%EC%8A%B9%ED%86%B5%EB%A1%9C_02.JPG) |
| 5호선 승강장 | 두 승강장 모두 입의 앞뒤 37 m만 있다. 굽은 가장자리, 흰 원기둥, 안전문, 보라 띠를 두른 하늘색 벽. 문 너머에 두 선로와 그 사이의 기둥 줄이 보인다 | 자리와 선로 사이의 기둥은 도면 A-101, 벽과 입의 기둥은 [사진](https://m.blog.naver.com/qkrtmdwns0x/223145775520), 나머지 모습은 [사진](https://commons.wikimedia.org/wiki/File:20260617_5%ED%98%B8%EC%84%A0_%EA%B9%80%ED%8F%AC%EA%B3%B5%ED%95%AD%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |

5호선의 방면: B3 서쪽 길로는 하남검단산·마천 방면 승강장에, B2 경사로로는 방화 방면 승강장에 닿는다. 앞의 것은 환승 기록의 [안내판 사진](https://brunch.co.kr/@bigstar102/177)에서, 뒤의 것은 [같은 이의 다음 기록](https://brunch.co.kr/@bigstar102/243)에서 읽었다. 경사로 위의 실제 안내판 사진은 찾지 못했다.

벽에 걸린 것: 빛나는 세로 광고판, 안내 게시판, 기둥 모서리의 노랑과 검정 띠, 초록 비상등, 둘째 개찰구 옆의 배너는 이 역의 사진에서 보고 만들었다. 놓인 자리는 추정이고 광고의 글은 지어낸 것이다. 작은 안내문은 9호선 다른 역의 모형을 함께 쓴다. 벽 판의 나눔, 소화전, 문, 승강기의 문틀과 층 안내는 사진의 비례로 만든 `gimpo_fittings`의 모형이다. 승강기의 긴 창은 비치기만 하고 안이 보이지 않는다. 발매기 위의 노선도 판은 자리가 불확실하다. 5호선 선로의 깊이와 그 위의 천장은 잰 값이 아니라 흔한 값이다.

천장 판의 이음매와 환기구, 5호선의 두 줄 등과 베이지 바닥은 5호선 승강장 사진을 따랐다(`gimpo_ceiling.rs`). 판의 크기는 기둥과 견준 어림이고 환기구의 자리는 추정이다. 9호선 쪽 통로와 대합실도 같은 판으로 두었다.

추정한 것: 디딤판과 통로의 천장 높이(2.8 m), 등, 안내판의 자리, 승강기 문의 모양, 에스컬레이터 위 비탈 천장. B2에서는 B1 아래의 천장 높이(4.2 m), 어두운 바닥 띠의 간격, 등과 광고판과 발매기의 자리, 승강기의 모양, B1 개찰구의 자리, 5호선 동쪽 승강장에서 입의 앞뒤로 이어지는 벽.

실물과 다르거나 없는 것
- B1의 개찰구 바깥은 너비 22 m, 길이 30 m의 상가 통로 하나와 거리로 오르는 계단 하나다(`gimpo_mall.rs`). 기운 흰 기둥, 베이지 보, 양옆의 띠등, 가게와 셔터는 이 역의 사진([1](https://history.seoul.go.kr/archive/bbsctt/view.do?bbscttSn=2409260010&key=2211220005), [2](https://blog.hamatokotan.com/station/kr/gimpointlairport/))에서 보고 만들었다. 치수, 가게의 자리와 이름, 계단의 모양과 자리, 안내판의 글은 추정이다. 거리의 네 출구로 들어오면 모두 이 계단 앞에 서고, 계단으로 걸어가면 들어온 출구 앞으로 나간다. 실제로는 통로가 더 길고 출구마다 갈라진다. 골드라인과 서해선으로 가는 길은 없다.
- 열차가 서지 않는 B3 북쪽 승강장으로 내려가는 에스컬레이터와 계단은 덮개로 막았다.
- 5호선 열차는 오지 않고 안전문도 열리지 않는다. 승강장은 도면이 끝나는 곳에서 셔터로 막았다.
- 승강기는 문만 있다.

## 개화

지상역 개화의 모습은 [`gaehwa.ts`](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/gaehwa.ts)에 따로 있다.

대합실 모퉁이의 유리 상자와 파란 차양, 낱글자 역명은 1번 출구다. 자리와 크기, 높이는 [2018년 출구 사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-line-9-901-Gaehwa-station-entrance-1-20180914-164216.jpg)과 [역사 외관](https://commons.wikimedia.org/wiki/File:SeoulMetro9-Gaehwa_Station.jpg)에서 추정했다. 길가의 유리벽은 실물에서 완만하게 휘지만 여기서는 곧은 벽이다.

| 항목 | 모델 | 구분 |
| --- | --- | --- |
| 지붕 | 하늘이 비치는 투명 판, 가는 살 사이 1.5 × 0.8 m 칸. 6 m마다 굵은 강관 트러스가 받친다. 위 관은 처마에서 처마까지 한 번 휘고, 아래 관은 기둥 양쪽에서 한 번씩 얕게 휜다 | 구조와 트러스 모양은 사진 확인, 칸 크기와 관 굵기(지름 24 cm)는 사진 추정 |
| 기둥 | 짙은 각기둥 한 개와 양옆의 굽은 은색 관 | 사진 확인, 치수는 추정 |
| 기둥 받침 | 모서리가 둥근 크림색 큰 타일 3단, 높이 1.7 m | 사진 추정 |
| 바닥 | 밝은 화강석, 점자블록은 문 앞에만 | 사진 확인 |
| 차량기지 반대쪽 | 역 곁의 높고 촘촘한 소나무 두 줄, 그 뒤로 선로 바로 옆의 낮고 성긴 소나무 한 줄과 풀밭 | 영상 확인. 역 곁은 간격 2.9~5.2 m와 높이 5.4~9.5 m, 그 뒤는 선로에서 약 9 m 떨어져 간격 4.2~6.5 m와 높이 3.9~6.8 m이며 모두 추정이다. 소나무는 [`pine.ts`](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/pine.ts)가 위로 갈수록 좁아지는 수관 세 층으로 만든다 |
| 비닐하우스 | 소나무 줄 뒤 흰 비닐하우스 6동 | 있다는 것은 영상 확인, 자리·크기·수는 추정 |
| 검수고 | 흰 벽에 띄엄띄엄한 창, 앞쪽의 둥근 관목 | 사진 확인, 창 치수는 추정 |

- 사진: [승강장 2026-06](https://commons.wikimedia.org/wiki/File:20260618_%EA%B0%9C%ED%99%94%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [승강장 2018](https://commons.wikimedia.org/wiki/File:Seoul-metro-line-9-901-Gaehwa-station-platform-20180914-163906.jpg), [지붕](https://m.blog.naver.com/jihwan090428/223934484759), [검수고와 관목](https://m.blog.naver.com/qkrtmdwns0x/222690995640), [소나무 줄 영상](https://www.youtube.com/watch?v=NRUz2h4sTOs&t=6s)
- 유도 띠: [동작](https://commons.wikimedia.org/wiki/File:Seoul_Subway_Line_9_Dongjak_Station_Platform.jpg), [고속터미널](https://commons.wikimedia.org/wiki/File:923_Express_Bus_Terminal3.jpg)
- 대합실 아래 승강장은 흰 줄무늬 천장과 밝은 네모 기둥으로 이어진다([사진](https://m.blog.naver.com/qkrtmdwns0x/222690995640)). 기둥 간격 9 m는 추정이다.

## 김포공항~종합운동장의 굴 모양

달리는 영상 네 편을 3초마다 끊어, 두 역 승강장을 드나든 시각에 맞추어 굴 모양이 바뀌는 자리를 읽었다. 자리는 [`seoul-tunnel.ts`](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/seoul-tunnel.ts)의 `lineNineVaults`에 역 가운데에서 잰 거리로 적었다. 시각으로 어림한 값이라 끝마다 40 m쯤 어긋날 수 있다. 표에 없는 구간은 가운데 기둥이 선 상자 굴이다.

| 구간 | 아치 굴이 놓이는 자리 | 근거 |
| --- | --- | --- |
| 김포공항~공항시장 | 공항시장 쪽 230 m | [앞면](https://www.youtube.com/watch?v=E-UYelvslIA) 0:26 |
| 공항시장~신방화 | 역을 나오자마자 열린 아치, 이어서 가운데 벽이 선 아치 | 같은 영상 0:51 |
| 증미~등촌, 등촌~염창 | 증미~등촌 거의 전부, 등촌을 나와 약 190 m | 같은 영상 6:03, 7:10 |
| 당산~국회의사당~여의도 | 선로마다 따로 뚫은 둥근 굴 | [설계 자료](https://www.apub.kr/ebook/jkta/tunnel_3-4/tunnel_3-4.pdf), [앞면](https://www.youtube.com/watch?v=0FrT1wnaKPY) 17:58 |
| 샛강~노량진 | 샛강에서 약 300 m 지나 두 토막, 사이에 환기구 | 길이는 설계 자료, 자리는 [앞면](https://www.youtube.com/watch?v=rgWF_vBONXU) 2:52와 0FrT1wnaKPY 12:20 |
| 노량진~노들~흑석~동작 | 노들 쪽 절반, 그 뒤로는 역 앞을 뺀 전부 | 0FrT1wnaKPY 5:42~10:16 |
| 동작~구반포 | 가운데를 벽으로 막은 아치 | 0FrT1wnaKPY 3:31~4:22 |
| 구반포~신반포 | 구반포 쪽 220 m | 0FrT1wnaKPY 2:20 |
| 신반포~고속터미널 | 고속터미널 쪽 400 m | 0FrT1wnaKPY 0:13 |
| 고속터미널~사평~신논현 | 아치라는 것만 확인, 양 끝 자리는 추정 | [빨리 돌린 뒷면](https://www.youtube.com/watch?v=DvhYSfwWIuI) 2:24~2:42 |
| 신논현~종합운동장 | 역 둘레를 뺀 거의 전부. 삼성중앙과 봉은사 옆은 상자 굴 | [뒷면](https://www.youtube.com/watch?v=WzyIQzoJ_NM) 0:26~6:38 |

건넘선은 네 곳에 놓았다. 언주 동쪽은 개화 방면 선로에서 갈라지는 한 줄이고(WzyIQzoJ_NM 5:42), 종합운동장 서쪽은 두 줄이 엇갈린다(0:33~0:36, 두 선로 양 끝에 선로전환기 불빛이 보인다). 자리는 승강장을 지난 시각으로 어림했고 길이 50 m는 추정이다. 그리기는 [`tunnel-links.ts`](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/tunnel-links.ts)가 맡으며 골드라인도 함께 쓴다.

신논현과 중앙보훈병원의 세 번째 선로는 [`nine-loop.ts`](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/nine-loop.ts)가 굴 안까지 그린다. OSM에서 신논현의 선로([way 379091106](https://www.openstreetmap.org/way/379091106))는 정차 자리에서 동쪽 159 m, 서쪽 169 m에 개화 방면 본선과 만난다. 뒷면 영상 WzyIQzoJ_NM 6:24~6:36에서는 세 선로가 든 넓은 아치 굴이 역 끝까지 이어지고, 약 200 m 밖에서 줄무늬 막음대를 지나자마자 두 선로 굴로 좁아진다. 동쪽은 이 시각에 맞춰 212 m, 서쪽은 영상이 없어 205 m로 어림했다. 막음대까지 뻗은 짧은 선로의 갈라지는 자리와 막음대 모양의 세부는 추정이다. 중앙보훈병원 서쪽은 [way 650568203](https://www.openstreetmap.org/way/650568203)의 271 m를 그대로 썼다. 두 역 서쪽의 건넘선([way 379091161](https://www.openstreetmap.org/way/379091161), [way 650568201](https://www.openstreetmap.org/way/650568201))도 OSM에서 옮겼고, 신논현 것은 분기기와의 앞뒤 순서에 맞춰 자리를 조금 옮겼다. 중앙보훈병원 동쪽 종점 뒤의 선로는 아직 없다.

대피선이 있는 동작·사평·삼성중앙 옆은 선로가 모일 때까지 250 m를 상자 굴로 둔다. 종합운동장 뒤는 공개 영상이 없어 설계 자료의 대표 단면을 그대로 쓴다.

## 대합실의 화단

식물은 `scene/stations/hall_plants.rs`가 심는다. 잎의 그림 여덟 칸(종려죽, 고무나무, 아라우카리아, 드라세나, 하트잎, 안스리움, 크로톤, 낮은 풀)을 코드로 그려 휘어지는 판에 달고, 낮은 풀이 흙을 덮는다. 역마다의 종류는 사진에서 골랐다: 932(19275), 938(39116), 931(39176), 919(47165), 933(44595), 930(43161), 926(25031), 937(39126). 포기의 수와 잎의 크기, 놓인 차례는 어림이다.
