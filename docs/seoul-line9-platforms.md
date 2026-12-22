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
- 902 김포공항은 9호선과 공항철도가 지하 3층과 4층에서 섬식 승강장을 함께 쓴다. 도면 A-102와 A-103에서 두 회사의 안전문은 모두 기둥 X00부터 X22까지 7.5 m 간격 22칸, 165 m이며 정거장 중심은 X11이다. 9호선 902와 공항철도 A05를 이 길이로 맞췄다(이전 모델은 200 m). 가운데 에스컬레이터 세 곳과 승강기의 중심도 같은 기둥 번호에서 읽어 −34, +26, +55.5 m와 −56.25 m에 두었다. 도면은 축소판이라 이 위치의 오차는 1 m쯤이다. 안전문 바깥의 대합실과 X10–X12의 지하 3층 에스컬레이터는 만들지 않았다.
- 정차 안내 표시기는 안 쓰는 첫 두 문 사이의 고정 유리에 있다.

## 구조가 다른 역

| 역 | 모델 | 구분 |
| --- | --- | --- |
| 신논현(925), 중앙보훈병원(938) | 2면 3선. 중앙보훈병원 방면은 벽 쪽 승강장, 개화 방면은 양쪽에 열차가 서는 섬식([`nine-loop.ts`](../src/scene/nine-loop.ts)) | 형식은 노선 자료의 단면과 OSM 선로, 사진으로 확인. 섬의 폭 9 m는 사진 추정. 세 번째 선로의 분기기는 만들지 않아 승강장 밖 46 m에서 어둠 속에 끝난다 |
| 당산(913) | 가운데 계단 사이가 높게 트인 홀, 기둥마다 긴 조명을 단 깊은 보([`nine-hall.ts`](../src/scene/nine-hall.ts)) | 있다는 것은 사진 확인, 길이 22.6 m와 높이는 추정 |
| 샛강(916) | 벽 타일이 위까지 이어지는 높은 홀, 벽에서 떨어진 네모 기둥과 그 위의 세로 보, 끝벽 위쪽의 창 | 있다는 것은 사진 확인, 길이와 높이(7.35 m)는 추정 |
| 등촌(909), 노량진(917), 선정릉(927) | 벽에서 떨어져 선 굵은 원기둥과 그 뒤의 통로. 지름 1.36, 1.4, 1.6 m, 승강장 폭 6.6, 6.8, 7.2 m | 기둥이 떨어져 선 것은 사진 확인([등촌](https://m.blog.naver.com/qkrtmdwns0x/222692091851), [노량진](https://commons.wikimedia.org/wiki/File:20260905_9%ED%98%B8%EC%84%A0_%EB%85%B8%EB%9F%89%EC%A7%84%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [선정릉](https://commons.wikimedia.org/wiki/File:Seonjeongneung_Station_20150328_143401398.JPG)). 지름은 안전문 높이에 견준 사진 추정, 폭과 간격은 추정 |
| 언주(926), 봉은사(929) | 에스컬레이터 앞 벽의 노란 세로 띠. 봉은사는 에스컬레이터 두 대와 ㄷ자 유도 띠 | 있다는 것은 사진 확인([봉은사](https://commons.wikimedia.org/wiki/File:Bongeunsa_Station_Platform_201604.JPG), [언주](https://commons.wikimedia.org/wiki/File:Eonju_Station_20150328_141133947.JPG)), 자리와 크기, 대수는 추정 |
| 지하역의 계단과 에스컬레이터 | 옆이 트인 비탈 옆판 위에 난간이나 유리 옆판을 두고, 밝은 천장 구멍으로 올라간다. 뒤쪽은 벽과 같은 판으로 막는다 | 모양은 사진 확인([신반포](https://m.blog.naver.com/qkrtmdwns0x/222694028682), [삼성중앙](https://commons.wikimedia.org/wiki/File:Seoul-metro-line-9-928-Samseong-jungang-station-platform-20181124-105824.jpg), [송파나루](https://commons.wikimedia.org/wiki/File:934_Songpanaru_platform.jpg)), 자리·수·기울기는 추정 |
| 석촌고분(932) | 가운데 기둥 둘레에 타원형으로 파인 천장([`nine-oval.ts`](../src/scene/nine-oval.ts)) | 사진 추정 |

- 사진: 신논현 [2026-08](https://commons.wikimedia.org/wiki/File:20260814_9%ED%98%B8%EC%84%A0_%EC%8B%A0%EB%85%BC%ED%98%84%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5_3.jpg), [2022-06](https://commons.wikimedia.org/wiki/File:20220606_9%ED%98%B8%EC%84%A0_%EC%8B%A0%EB%85%BC%ED%98%84%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [중앙보훈병원](https://m.blog.naver.com/qkrtmdwns0x/222694353273), 당산 [2026-07](https://commons.wikimedia.org/wiki/File:20260730_9%ED%98%B8%EC%84%A0_%EB%8B%B9%EC%82%B0%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [홀](https://m.blog.naver.com/qkrtmdwns0x/222692191976), [샛강 2026-11](https://m.blog.naver.com/gtree5115/224477670879), [석촌고분](https://commons.wikimedia.org/wiki/File:Seokchon_Gobun_Station_2.JPG)

## 추정한 것

- 체인의 생김새(기둥, 노란색과 흰색 두 줄)와 위치(열차 끝에서 1.3 m). 사진을 찾지 못했다.
- 도면이 없는 1단계 역과 2단계 역의 165 m. 8량 규격이라는 자료와 같은 표준을 적용했다.
- 개화의 8량분 안전문. 2018년에 설치됐으며 몇 량분인지는 확인하지 못했다.
- 가양에는 체인을 두지 않았다. 도면에서 계단이 승강장 양 끝에 있어 승객이 지나간다. 다른 역의 실제 계단 위치는 반영하지 않았고, 공용 모델은 중앙 계단이다.
- 안 쓰는 구간의 조명과 안내판은 나머지 구간과 같게 두었다. 꺼져 있다는 자료는 없다.
- 3단계 역은 6량 길이에서 벽으로 끝난다. 벽 뒤에 남은 승강장 구조물은 만들지 않았다.

검사: `node --test tests/eight-car-platforms.test.mjs`, `node scripts/seoul/audit-envelope.mjs --stations K9 K9X`. 비교 포즈는 태그 `@k9-eight`이다.

## 마감

지하역의 벽, 기둥 명판, 의자는 [`nine-station.ts`](../src/scene/nine-station.ts)에 개통 단계별로 나누어 두었다. 치수는 모두 **사진 추정**이다.

| 구분 | 1단계(902~925) | 2·3단계(926~938) |
| --- | --- | --- |
| 벽 | 검은 굽 위에 회색 석재 띠(0.13~0.54 m), 그 위로 0.8 m 높이의 밝은 판 | 석재 띠 없이 밝은 판. 줄눈 높이는 같다 |
| 역명판 | 벽판과 같은 도기판. 이웃한 줄눈 사이에 꼭 맞는다 | 얇은 틀에 끼운 짙은 유리판, 점선 노선과 화살표 |
| 둥근 기둥 | 도기 명판이 기둥 면을 따라 휜다 | 짙은 유리 명판이 휜다 |
| 의자 | 회색 철제 상자에 밝은 나무 뚜껑. 증미·선유도·사평은 짙은 나무 | 회색 철제 틀에 짙은 나무 살. 선정릉·삼성중앙은 밝은 살과 가운데 팔걸이 |

- 사진: [염창 승강장](https://commons.wikimedia.org/wiki/File:Yeomchang_Station_Platform.jpg), [등촌 승강장 2025-07](https://commons.wikimedia.org/wiki/File:20250702_%EB%93%B1%EC%B4%8C%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [공항시장 의자](https://m.blog.naver.com/qkrtmdwns0x/222691997732), [마곡나루 기둥 명판](https://m.blog.naver.com/jeon704/222910552260), [봉은사 의자](https://m.blog.naver.com/qkrtmdwns0x/222694183664), [석촌고분 기둥 명판](https://m.blog.naver.com/qkrtmdwns0x/222694234448)
- 기둥 반지름은 섬식에서 0.58 m로 그렸다. 실제 기둥은 더 굵어 보인다.

바닥은 902~938 모두 윤나는 밝은 화강석이며 공용 바닥 재질을 쓴다. 색은 역마다 [승강장 조사](seoul-station-survey.md)의 값을 쓴다. 여의도, 동작, 고속터미널에는 안전문과 나란한 노란 유도 띠가 이어진다(사진 확인). 한성백제와 둔촌오륜의 기둥 둘레에는 짙은 돌이 깔려 있다(사진 확인, 크기는 추정).

안전문의 고정 유리에는 허리 높이에 붉은 띠가 있고, 여닫는 문에는 띠 없이 둥근 안내 표시 세 개만 있다. 염창, 노량진, 노들, 신반포, 고속터미널, 선정릉, 종합운동장, 삼전의 사진에서 읽었다. 역 이름이 없는 다른 지하역에도 같은 문을 쓴다(공용 모델). 계단 뒷벽의 포스터는 사진에 없어 뺐다. 문틀 아래의 금색 줄과 벽 앞 바닥의 흰 줄도 사진에 없어 지웠다. 종합운동장에는 벽을 따라 굵은 검은 띠를 두었고(사진 확인, 폭 0.5 m는 추정), 가양의 긴 의자는 회색 철제 상자 두 개로 바꿨다.

## 개화

지상역 개화의 모습은 [`gaehwa.ts`](../src/scene/gaehwa.ts)에 따로 있다.

대합실 모퉁이의 유리 상자와 파란 차양, 낱글자 역명은 1번 출구다. 자리와 크기, 높이는 [2018년 출구 사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-line-9-901-Gaehwa-station-entrance-1-20180914-164216.jpg)과 [역사 외관](https://commons.wikimedia.org/wiki/File:SeoulMetro9-Gaehwa_Station.jpg)에서 추정했다. 길가의 유리벽은 실물에서 완만하게 휘지만 여기서는 곧은 벽이다.

| 항목 | 모델 | 구분 |
| --- | --- | --- |
| 지붕 | 하늘이 비치는 투명 판, 가는 살 사이 1.5 × 0.8 m 칸, 철제 트러스 | 구조는 사진 확인, 칸 크기는 사진 추정 |
| 기둥 | 짙은 각기둥 한 개와 양옆의 굽은 은색 관 | 사진 확인, 치수는 추정 |
| 기둥 받침 | 모서리가 둥근 크림색 큰 타일 3단, 높이 1.7 m | 사진 추정 |
| 바닥 | 밝은 화강석, 점자블록은 문 앞에만 | 사진 확인 |
| 차량기지 반대쪽 | 농로를 따라 촘촘한 소나무 줄 | 영상 확인. 간격 2.9~5.2 m와 높이 5.4~10.1 m는 추정이고, 수형은 공용 나무 모델 |
| 비닐하우스 | 소나무 줄 뒤 흰 비닐하우스 6동 | 있다는 것은 영상 확인, 자리·크기·수는 추정 |
| 검수고 | 흰 벽에 띄엄띄엄한 창, 앞쪽의 둥근 관목 | 사진 확인, 창 치수는 추정 |

- 사진: [승강장 2026-06](https://commons.wikimedia.org/wiki/File:20260618_%EA%B0%9C%ED%99%94%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [승강장 2018](https://commons.wikimedia.org/wiki/File:Seoul-metro-line-9-901-Gaehwa-station-platform-20180914-163906.jpg), [지붕](https://m.blog.naver.com/jihwan090428/223934484759), [검수고와 관목](https://m.blog.naver.com/qkrtmdwns0x/222690995640), [소나무 줄 영상](https://www.youtube.com/watch?v=NRUz2h4sTOs&t=6s)
- 유도 띠: [동작](https://commons.wikimedia.org/wiki/File:Seoul_Subway_Line_9_Dongjak_Station_Platform.jpg), [고속터미널](https://commons.wikimedia.org/wiki/File:923_Express_Bus_Terminal3.jpg)
- 대합실 아래 승강장은 흰 줄무늬 천장과 밝은 네모 기둥으로 이어진다([사진](https://m.blog.naver.com/qkrtmdwns0x/222690995640)). 기둥 간격 9 m는 추정이다.
