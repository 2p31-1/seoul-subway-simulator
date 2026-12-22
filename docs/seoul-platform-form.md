# 지하 승강장의 방 모양

천장 단면, 바닥 무늬, 벽 하단처럼 역마다 다른 방의 모양이다. 벽·기둥·안전문의 [공용 마감](seoul-underground-platforms.md) 위에 더한다. 고르는 값은 [자료 파일](../src/seoul/platform-form.json), 코드는 [platform-form.ts](../src/scene/stations/platform-form.ts)에 있다.

**모든 높이와 폭은 사진 추정이다.** 안전문 문짝 높이(약 2.1 m)를 기준으로 어림했고 현장에서 재지 않았다.

## 자료 항목

| 항목 | 뜻 |
|---|---|
| ceiling | flat 평천장, beams 가로보 사이에 낮은 아치 판이 걸린 천장, cove 뒷벽에서 이어지는 곡면, gable 박공, raised 가운데가 솟은 천장, vault 가운데 원통, scoop 가운데가 낮은 천장, cavern 전체를 덮는 아치 |
| height | 승강장 바닥에서 낮은 천장까지의 높이. 적지 않으면 3.3 m |
| rise | 원통과 박공이 솟은 높이. 적지 않으면 원통은 최대 1.35 m, 박공은 최대 1.2 m이다. 적으면 원통은 간접등이 없고, 박공은 경사를 오르는 등 대신 경사 아래쪽에 등이 놓인다. |
| panel, inner | 천장 판과 가운데 부분의 색. 적지 않으면 [역별 자료](seoul-station-survey.md)의 천장색 |
| floor | checker 0.4 m 흑백 돌, fan 지름 0.6 m 부채꼴로 놓은 작은 돌, patch 0.3 m 점토 타일에 다른 색 조각, marble 결이 있는 석재, grid 밝은 바닥 위의 검은 돌 격자, clay 0.3 m 황갈색 점토 타일, spot 밝은 0.4 m 돌 사이에 드문드문 놓인 검은 돌, lattice 분홍 타일을 회색 돌 줄로 나눈 격자 |
| cross, crossGap, crossStep, crossWidth | 승강장을 가로지르는 어두운 돌 띠의 색. crossStep은 간격(기본 8.4 m), crossWidth는 폭(기본 0.3 m)이며 모두 사진 추정이다. crossGap을 적으면 그만큼 떨어진 띠를 하나씩 더 놓는다. |
| stripe | 승강장을 따라 놓인 돌 띠 두 줄의 색. 띠의 자리와 폭은 공용 모형이다. |
| upper | 노선색 띠 위쪽 타일의 색 |
| dado, dadoHeight, dadoStone | 벽 하단 석재의 색과 높이, marble이면 결이 있는 석재 |
| lamps | cone 매달린 원뿔등 |
| between | 두 선로 사이를 막은 벽의 색 |
| ribs | 승강장 쪽으로 휘는 벽에 세운 테의 색 |
| bars | 두 줄로 엇갈려 놓은 짧은 돌 막대의 색 |
| pad | 기둥 둘레 바닥에 깐 사각 돌의 색. 한 변 2 m는 추정이다. |
| conduit | 타일 벽 맨 위를 따라 드러난 금속 관. 굵기 0.2 m는 추정이다. |
| tray | 가운데가 솟고 양쪽 입술에 간접조명이 든 홈 천장. 홈의 폭과 높이는 추정이다. |
| tube | false이면 안전문 위의 이어진 형광등이 없다. |
| lean | 굴로 판 승강장처럼 역명판 위부터 벽이 안쪽으로 휘어 천장으로 이어진다. 값은 곡면이 차지하는 폭(m)이다. 휘는 높이와 폭은 사진 추정이다. |
| crown | 벽에서 안전문 위까지 한 번에 넘어가는 둥근 굴. 값은 안전문 위 천장보다 가운데가 솟은 높이(m)이다. |
| bay | 벽 쪽과 안전문 쪽에 낮은 띠가 있고 그 사이가 둥글게 솟은 천장. 값은 솟은 높이(m)이다. 양쪽 입술 뒤에 간접등이 있다. |
| slots | 평천장의 긴 판이 선로와 나란히 놓였을 때 그 어두운 줄눈의 간격(m). 0.6 m는 추정이다. |
| lampStep | 평천장 안쪽 등의 간격(m, 기본 2.8). 등이 거의 이어진 역에만 적는다. |
| doorLines, doorLineWidth | 문 쪽 통로와 기둥 사이를 잇는 바닥 돌 띠의 색과 폭(m, 기본 0.4). |
| dots | 통로를 따라 엇갈려 놓은 어두운 돌 한 장짜리 무늬의 색. |
| chequer | 벽 앞 두 줄로 번갈아 놓은 돌의 색. |
| spots | 안전문 쪽 천장의 둥근 등 |
| trail, trailTone, trailWidth | 승강장을 따라 이어진 유도 블록. 값은 승강장 가운데에서 떨어진 거리(m)이고, 벽 승강장에서는 벽 쪽이 양수이다. 색을 적으면 노란 블록 대신 그 색의 돌이다. trailWidth는 돌 띠의 폭(기본 0.3 m)이다. 거리와 폭은 사진에서 추정했다. |

천장은 0.6×1.2 m 판과 줄눈 무늬로 덮는다. 사진에서 판 크기는 역마다 다르지만 공용 무늬 하나를 쓴다. 등 아래 바닥에는 희미한 반사 줄을 그린다. 버티고개의 큰 아치만 줄눈을 따로 그린다.

선로 위 천장은 전차선 공간을 위해 그대로 높게 두고, 승강장 가장자리에 막음판을 세운다. 계단이 올라가는 자리는 천장을 비운다.

## 사진에서 확인한 역

| 계통 | 번호 | 역 | 판독 | 사진 |
|---|---|---|---|---|
| K5 | 534 | 종로3가 | 박공 천장. 양쪽 낮은 천장 사이로 경사면 두 장이 마루에서 만나고, 경사를 따라 형광등이 이어진다. | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-534-Jongno-3ga-station-platform-20180915-123402.jpg) [2](https://commons.wikimedia.org/wiki/File:20260717_5%ED%98%B8%EC%84%A0_%EC%A2%85%EB%A1%9C3%EA%B0%80%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| K5 | 536 | 동대문역사문화공원 | 가운데가 솟은 노란 간접조명 천장과 매달린 큰 원뿔등, 양쪽 낮은 천장의 매입등 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-536-Dongdaemun-history-and-culture-park-station-platform-20180915-115406.jpg) [2](https://commons.wikimedia.org/wiki/File:20250708_5%ED%98%B8%EC%84%A0_%EB%8F%99%EB%8C%80%EB%AC%B8%EC%97%AD%EC%82%AC%EB%AC%B8%ED%99%94%EA%B3%B5%EC%9B%90%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| K5 | 510 | 방화 | 가운데 원통형 천장과 턱 뒤의 간접조명 | [1](https://blog.hamatokotan.com/station/kr/banghwa/) |
| K5 | 533 | 광화문 | 가운데 낮은 천장이 양쪽으로 둥글게 말려 올라감, 청록색 판 | [1](https://commons.wikimedia.org/wiki/File:Seoul_subway_5_Gwanghwamun_station_platform.jpg) [2](https://commons.wikimedia.org/wiki/File:Seoul_subway_5_Gwanghwamun_Station_Platform1.jpg) |
| K5 | 518 | 까치산 | 벽에서 안전문 위까지 한 번에 넘어가는 둥근 굴 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-518-Kkachisan-station-platform-20180915-172558.jpg) [2](https://commons.wikimedia.org/wiki/File:Seoul-metro-518-Kkachisan-station-platform-20181121-105214.jpg) |
| K5 | 530 | 애오개 | 역명판 위부터 휘어 천장으로 이어지는 벽 | [1](https://commons.wikimedia.org/wiki/File:Aeogae_Station_4.jpg) [2](https://commons.wikimedia.org/wiki/File:Aeogae_Station_5.jpg) |
| K5 | 540 | 왕십리 | 뒷벽에서 이어지는 녹색 곡면 | [1](https://m.blog.naver.com/qkrtmdwns0x/222624363301) |
| K5 | 552 | 고덕 | 흰 돌과 검은 돌의 체크 바닥 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-552-Godeok-station-platform-20180914-123614.jpg) [2](https://m.blog.naver.com/qkrtmdwns0x/222657286384) |
| K5 | 538 | 신금호 | 높이 약 1.1 m의 석재 벽 하단 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-538-Singeumho-station-platform-20180914-074524.jpg) [2](https://commons.wikimedia.org/wiki/File:Seoul-metro-538-Singeumho-station-platform-20180914-074744.jpg) |
| K5 | 524 | 영등포시장 | 높이 약 1.1 m의 석재 벽 하단과 난간 | [1](https://commons.wikimedia.org/wiki/File:Yeongdeungpo_Market_Station_platform_in_2018.jpg) [2](https://commons.wikimedia.org/wiki/File:20260726_%EC%98%81%EB%93%B1%ED%8F%AC%EC%8B%9C%EC%9E%A5%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| K6 | 611 | 역촌 | 역명판 위부터 벽이 안으로 휘어 천장으로 이어지는 곡면, 벽과 천장을 잇는 세로 줄눈 | [1](https://commons.wikimedia.org/wiki/File:%EC%97%AD%EC%B4%8C%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A52.jpg) [2](https://commons.wikimedia.org/wiki/File:%EC%97%AD%EC%B4%8C%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.JPG) |
| K6 | 613 | 독바위 | 같음 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-613-Dokbawi-station-platform-20191022-110236.jpg) |
| K6 | 614 | 연신내 | 같음 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-614-Yeonsinnae-station-platform-20191021-092226.jpg) |
| K6 | 615 | 구산 | 같음 | [1](https://commons.wikimedia.org/wiki/File:Q490250_Gusan_A02.jpg) |
| K6 | 622 | 합정 | 벽에서 안전문 위까지 한 번에 넘어가는 둥근 굴 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-622-Hapjeong-station-platform-20191022-081134.jpg) [2](https://commons.wikimedia.org/wiki/File:%ED%95%A9%EC%A0%95%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| K6 | 631 | 한강진 | 벽이 휘어 낮은 띠로 이어지고 가운데가 둥글게 솟음. 띠마다 등이 한 줄, 솟은 가장자리에 간접등 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-631-Hangangjin-station-platform-20181126-162100.jpg) |
| K6 | 640 | 고려대 | 합정과 같은 둥근 굴 | [1](https://commons.wikimedia.org/wiki/File:%EA%B3%A0%EB%A0%A4%EB%8C%80%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A51.JPG) [2](https://commons.wikimedia.org/wiki/File:Goryodae03.jpg) |
| K6 | 623 | 상수 | 통로와 기둥 사이를 잇는 회색 돌 띠, 기둥 둘레의 어두운 돌 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-623-Sangsu-station-platform-20191022-080508.jpg) |
| K6 | 630 | 이태원 | 같은 배치의 가는 회색 줄 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-630-Itaewon-station-platform-20181126-155148.jpg) |
| K6 | 646 | 화랑대 | 벽 앞의 번갈아 놓은 회색 돌 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-646-Hwarangdae-station-platform-20181125-134024.jpg) |
| K6 | 647 | 봉화산 | 통로의 한 장짜리 어두운 돌 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-647-Bonghwasan-station-platform-20181125-140246.jpg) |
| K6 | 632 | 버티고개 | 역명판 위부터 휘어 선로와 양쪽 승강장을 한 번에 덮는 아치, 벽의 세로 줄눈, 선로 사이의 굽은 전차선 기둥. 안전문 설치 전 사진이다. | [1](https://commons.wikimedia.org/wiki/File:Beoti06.jpg) [2](https://commons.wikimedia.org/wiki/File:Beoti07.jpg) |
| K5 | 529 | 공덕 | 어두운 바닥 띠 | [1](https://commons.wikimedia.org/wiki/File:529gongdeok.jpg) |
| K6 | 627 | 효창공원앞 | 짙은 바닥 띠 | [1](https://m.blog.naver.com/qkrtmdwns0x/222609636490) |
| K6 | 639 | 안암 | 붉은 바닥 띠 | [1](https://commons.wikimedia.org/wiki/File:Anam-S6-S.JPG) [2](https://commons.wikimedia.org/wiki/File:Anam-pf.jpg) |
| K6 | 621 | 망원 | 노선색 띠를 경계로 아래는 노란 타일, 위는 흰 타일 | [1](https://commons.wikimedia.org/wiki/File:Q490301_Mangwon_A02.jpg) |
| K5 | 553 | 상일동 | 회분홍 작은 돌을 부채꼴로 놓은 바닥 | [1](https://commons.wikimedia.org/wiki/File:%EC%83%81%EC%9D%BC%EB%8F%99%EC%97%AD_01.jpg) |
| K5 | 543 | 장한평 | 점토색 타일 바닥. 흰 줄과 올리브·회색 조각이 섞여 있다. | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-543-Janghanpyeong-station-platform-20180915-075956.jpg) |
| K5 | 537 | 청구 | 가운데가 완만하게 솟은 원통 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-537-Cheonggu-station-platform-20180914-074246.jpg) |
| K5 | 544 | 군자 | 가운데가 완만한 박공이고 경사 아래쪽을 따라 형광등이 한 줄씩 있다. 바닥에 갈색 띠 | [1](https://data.si.re.kr/photo/06F01102Dc40000) |
| K5 | 550 | 굽은다리 | 뒷벽에서 이어지는 녹색 곡면 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-550-Gubeundari-station-platform-20180914-115822.jpg) |
| K5 | 555 | 미사 | 승강장을 가로지르는 두 줄씩의 검은 돌 띠, 간접조명이 든 홈 천장과 양쪽 네모 등, 벽 위쪽의 가는 남색 띠 | [1](https://m.blog.naver.com/qkrtmdwns0x/222295540120) [2](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=3765) |
| K5 | P549 | 둔촌동 | 기둥 둘레 바닥의 어두운 돌 | [1](https://commons.wikimedia.org/wiki/File:Dunchondong_Sta_Line5_SEOUL.JPG) |
| K6 | 611, 613, 615 | 역촌, 독바위, 구산 | 승강장을 가로지르는 회색 돌 띠 | [역촌](https://commons.wikimedia.org/wiki/File:Seoul-metro-611-Yeokchon-station-platform-20191022-105322.jpg) [독바위](https://commons.wikimedia.org/wiki/File:Seoul-metro-613-Dokbawi-station-platform-20191022-110236.jpg) [구산](https://commons.wikimedia.org/wiki/File:Seoul-metro-615-Gusan-station-platform-20191022-113030.jpg) |
| K6 | 624 | 광흥창 | 기둥 둘레 바닥의 어두운 돌 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-624-Gwangheungchang-station-platform-20191022-073750.jpg) |
| K5 | P553 | 개롱 | 분홍 타일을 회색 돌 줄로 나눈 바닥 | [1](https://m.blog.naver.com/qkrtmdwns0x/222657340711) |
| K6 | 625 | 대흥 | 같음 | [1](https://commons.wikimedia.org/wiki/File:Daeheung_Station_Platform.JPG) |
| K6 | 636 | 동묘앞 | 가운데가 완만하게 솟은 천장 | [1](https://commons.wikimedia.org/wiki/File:636_Dongmyo_Platform.JPG) |
| K6 | 637 | 창신 | 같음 | [1](https://commons.wikimedia.org/wiki/File:Changsinsta03.jpg) |

### 선로 사이 기둥과 선로 건너편 벽

상대식 역 가운데 안전문 설치 전 사진에서 두 선로 사이의 기둥 줄이 보이는 역에 `pier`를 넣었다. `skirt`는 섬식 승강장에서 보이는 건너편 벽의 색 띠다.

| 역 | 모양 |
|---|---|
| 5호선 애오개 | 살구색 둥근 기둥 |
| 5호선 여의도 | 회분홍 각기둥 |
| 5호선 아차산 | 연두색 각기둥 |
| 5호선 둔촌동 | 짙은 회녹색 각기둥 |
| 6호선 증산 | 녹색 각기둥 |
| 6호선 합정 | 금속판을 두른 둥근 기둥 |
| 6호선 공덕, 한강진 | 노란 각기둥, 아래쪽은 다른 색 |
| 6호선 안암 | 분홍색 각기둥 |
| 6호선 고려대, 태릉입구 | 밝은 회색 각기둥 |
| 6호선 삼각지 | 갈색 벽, 아래 청록 띠 |
| 6호선 녹사평 | 밝은 회색 벽, 아래 분홍 띠 |

약수는 두 선로 사이가 기둥 줄이 아니라 벽이다. [안전문 설치 전 사진](https://commons.wikimedia.org/wiki/File:Yaksu2.jpg)에서 선로 하나 건너에 회색 판과 벽기둥이 이어진 벽이 보이고, 다른 승강장은 보이지 않는다. `between`으로 벽을 넣었다. 벽 두께 0.26 m는 모형 선로 간격에 맞춘 값이고 벽기둥 간격 6 m는 사진 추정이다. 두 선로의 높이가 실제로 같은지는 확인하지 못했다.

`outer`는 섬식 승강장 건너편 벽의 이음새와 단면이다.

| 역 | 모양 |
|---|---|
| 5호선 여의나루, 광화문, 을지로4가, 동대문역사문화공원 | 위쪽이 선로로 휘어 들어오는 세로 판(`curve`) |
| 6호선 광흥창, 녹사평, 이태원, 창신 | 같은 모양 |
| 6호선 삼각지 | 같은 모양, 휘어진 부분은 청록색 |
| 6호선 응암 | 곧은 세로 판(`joints`) |
| 5호선 서대문, 충정로 | 가로 줄이 있는 벽(`lines`). 서대문은 갈색, 충정로는 연두색이다. |
| 5호선 종로3가 | 곧은 연두색 세로 판(`joints`) |

가운데가 솟은 역(종로3가, 동대문역사문화공원, 방화)의 기둥은 사진처럼 낮은 천장 밑에서 끝난다. 모형 승강장은 폭이 8.6m라 솟은 칸이 실제 비율보다 좁고, 칸의 높이도 폭에 맞춰 줄였다. 동대문역사문화공원 기둥은 아래 약 0.95m가 크림색이다(사진 추정).

종로3가 승강장 기둥에는 주황 띠 위에 파란 띠(`band`)를 하나 더 둘렀다.

판 폭 1.4 m, 휘기 시작하는 높이(레일 위 3.7 m), 위쪽이 들어온 거리(0.95 m)는 사진에서 추정한 공통 값이다.

모형의 두 선로는 중심 간격이 3.86 m로 고정되어 있어 기둥의 선로 직각 방향 두께를 0.34 m로 줄였다. 실제 기둥은 이보다 두껍다. 기둥 간격 5.6 m(둥근 기둥 6.3 m)는 사진에서 추정했다.

5·6호선의 나머지 지하역은 평천장(flat)으로 두었다. 이 역들은 승강장 사진에서 안전문 상부 바로 위에 천장이 보인다는 공통점만 확인했고, 역마다 높이를 따로 읽지 않았다.

3·4호선 지하역에도 같은 평천장을 쓴다. 모양이 다른 네 역과 근거는 [3·4호선 문서](seoul-line34-platforms.md)에 있다.

## 7·8호선에서 확인한 역

| 역 | 판독 | 사진 |
|---|---|---|
| 7호선 공릉 | 노선색 띠 위에서 천장까지 이어지는 노란 곡면과 선로 사이 둥근 기둥 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-716-Gongneung-station-platform-20181122-144542.jpg) [2](https://commons.wikimedia.org/wiki/File:Ggngsta02.jpg) |
| 7호선 가산디지털단지 | 뒷벽에서 이어지는 둥근 천장. 평평한 구간도 있으나 모형은 전체가 곡면이다. | [1](https://commons.wikimedia.org/wiki/File:20260212_7%ED%98%B8%EC%84%A0_%EA%B0%80%EC%82%B0%EB%94%94%EC%A7%80%ED%84%B8%EB%8B%A8%EC%A7%80%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 8호선 산성 | 뒷벽에서 이어지는 베이지색 곡면 판 | [1](https://commons.wikimedia.org/wiki/File:821Sanseongstation05.JPG) [2](https://commons.wikimedia.org/wiki/File:Sanseong_Stn._platform.jpg) |
| 7호선 강남구청, 고속터미널 | 비스듬한 갈색 결이 있는 석재 벽과 바닥. 고속터미널은 네모난 기둥도 같은 석재다. | [강남구청](https://commons.wikimedia.org/wiki/File:20250721_7%ED%98%B8%EC%84%A0_%EA%B0%95%EB%82%A8%EA%B5%AC%EC%B2%AD%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) [고속터미널 1](https://commons.wikimedia.org/wiki/File:20250721_7%ED%98%B8%EC%84%A0_%EA%B3%A0%EC%86%8D%ED%84%B0%EB%AF%B8%EB%84%90%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) [2](https://commons.wikimedia.org/wiki/File:20250721_7%ED%98%B8%EC%84%A0_%EA%B3%A0%EC%86%8D%ED%84%B0%EB%AF%B8%EB%84%90%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5_2.jpg) |
| 7호선 논현 | 결이 있는 석재 바닥, 벽은 흰 판 | [1](https://commons.wikimedia.org/wiki/File:Q68920_Nonhyeon_A02.jpg) |
| 7호선 대림 | 벽 하단만 결이 있는 석재 | [1](https://m.blog.naver.com/simbumgi0723/224407967978) |
| 7호선 수락산 | 황갈색 점토 타일과 흰 띠 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-711-Suraksan-station-platform-20181122-131912.jpg) [2](https://commons.wikimedia.org/wiki/File:Suraksan_Station_Platform.JPG) |
| 8호선 복정 | 밝은 돌바닥에 흩어진 검은 돌 | [1](https://commons.wikimedia.org/wiki/File:820_Bokjeong_Platform.JPG) [2](https://commons.wikimedia.org/wiki/File:20250713_8%ED%98%B8%EC%84%A0_%EB%B3%B5%EC%A0%95%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 7호선 까치울, 산곡, 석남 | 밝은 바닥을 가로지르는 검은 돌 띠. 까치울 기둥은 세로 타일을 붙인 원기둥이다. | [까치울](https://commons.wikimedia.org/wiki/File:Kkachiul_station_platform_20121030_1452.jpg) [산곡](https://m.blog.naver.com/qkrtmdwns0x/222787059768) [석남](https://commons.wikimedia.org/wiki/File:20210522_7%ED%98%B8%EC%84%A0_%EC%84%9D%EB%82%A8%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 8호선 구리 | 바닥을 가로지르는 회색 돌 띠 | [1](https://commons.wikimedia.org/wiki/File:20240810_8%ED%98%B8%EC%84%A0_%EA%B5%AC%EB%A6%AC%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 7호선 하계 | 기둥 사이가 얕게 솟은 원통 천장 | [1](https://m.blog.naver.com/qkrtmdwns0x/222750273408) |
| 8호선 잠실 | 승강장을 가로지르는 보마다 등이 붙고, 보 사이에는 낮은 아치 판이 걸린다. 보 간격 2.8 m와 아치 높이는 추정이다. | [1](https://commons.wikimedia.org/wiki/File:20250708_8%ED%98%B8%EC%84%A0_%EC%9E%A0%EC%8B%A4%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) [2](https://commons.wikimedia.org/wiki/File:Jamsil_Station_20241102_006.jpg) |
| 7호선 숭실대입구 | 푸른 타일을 붙인 원기둥 | [1](https://commons.wikimedia.org/wiki/File:20200905_%EC%88%AD%EC%8B%A4%EB%8C%80%EC%9E%85%EA%B5%AC%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 8호선 장지 | 청록 타일을 붙인 원기둥 | [1](https://commons.wikimedia.org/wiki/File:Q75348_jangji_A02.jpg) |
| 8호선 몽촌토성 | 밝은 바닥 위의 검은 돌 격자 | [1](https://m.blog.naver.com/simbumgi0723/221812490094) |
| 7호선 광명사거리 | 선로 쪽으로 휘어 들어오는 건너편 벽 | [1](https://commons.wikimedia.org/wiki/File:748gwangmyeong2.jpg) |

선로 사이 기둥은 안전문 설치 전 사진과 선로 사진에서 모양과 색을 읽었다. [먹골](https://commons.wikimedia.org/wiki/File:Mokgols03.jpg)은 회색에 아래쪽 청록, [중화](https://commons.wikimedia.org/wiki/File:Jghwst02.jpg)는 흰색, [상봉](https://commons.wikimedia.org/wiki/File:Sabost02.jpg)은 회색에 아래쪽 갈색, [중곡](https://commons.wikimedia.org/wiki/File:Junggokst02.jpg)은 회분홍, [어린이대공원](https://commons.wikimedia.org/wiki/File:Chgrpkst02.jpg)은 모래색, [학동](https://commons.wikimedia.org/wiki/File:Hak-dong_Station_731_3.jpg)은 황토색, [반포](https://commons.wikimedia.org/wiki/File:Banpost02.jpg)는 청록, [장승배기](https://commons.wikimedia.org/wiki/File:Seoul_subway_740_Jangseungbaegi_station_platform.jpg)는 콘크리트, [대림](https://commons.wikimedia.org/wiki/File:744_%EB%8C%80%EB%A6%BC_%EC%84%A0%EB%A1%9C.jpg)은 회분홍 각기둥이다. [용마산](https://commons.wikimedia.org/wiki/File:723%EC%9A%A9%EB%A7%88%EC%82%B0%EC%97%AD03.JPG)은 금속판을 두른 둥근 기둥이고 [이수](https://commons.wikimedia.org/wiki/File:736_%EC%9D%B4%EC%88%98_%EC%84%A0%EB%A1%9C.jpg)는 미색 둥근 기둥이다.

석재 한 장 0.6 m, 격자 간격 2.4 m는 사진 추정이다. 나머지 지하역은 평천장으로 두었으며 역마다 높이를 읽지는 않았다. 상봉과 면목, 동구릉, 암사역사공원은 격자나 루버 천장이라 이 평천장을 쓰지 않는다.

5·6호선 천장 색은 켜진 등 아래에서 찍은 사진의 값이다. 약수(2장), 화랑대, 석계, 고덕 사진에서 천장은 벽 밝기의 0.40~0.64배(중앙값 0.41)였고 화면은 약 0.3배여서, 색을 역별 자료에서 읽는 천장만 1.5배 밝게 했다. 95개 역의 사진과 화면을 견주면 천장 밝기의 중앙값은 120과 118로 비슷하지만, 빨강과 파랑의 차이는 사진 14, 화면 32였다. 그래서 색기를 5분의 3 뺐다. 사진마다 노출과 색온도가 달라 역 하나하나의 색을 잰 값은 아니다.

## 벽 모양이 다른 5·6호선 역

| 역 | 판독 | 사진 |
|---|---|---|
| 5호선 여의도 | 흰 벽의 위쪽이 승강장으로 휘고, 붉은 테가 벽과 곡면을 따라 이어진다. | [1](https://commons.wikimedia.org/wiki/File:Q498126_Yeouido_A04.jpg) |
| 5호선 강동 | 검은 알갱이가 많은 짙은 화강석 판 | [1](https://commons.wikimedia.org/wiki/File:548_Gangdong_Station_Sign_for_Sangil-dong.JPG) |
| 6호선 석계 | 노선색 띠 아래 분홍 타일을 엇갈려 끼운 세로줄, 분홍 기둥, 바닥의 분홍 막대 | [1](https://commons.wikimedia.org/wiki/File:Q498132_Seokgye_A01.JPG) [2](https://commons.wikimedia.org/wiki/File:Seokgye.JPG) [3](https://commons.wikimedia.org/wiki/File:Q498132_Seokgye_A02.JPG) |
| 6호선 태릉입구 | 밝은 회색 화강석 판 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-645-Taereung-station-platform-20180914-100550.jpg) [2](https://commons.wikimedia.org/wiki/File:%ED%83%9C%EB%A6%89%EC%9E%85%EA%B5%AC%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.JPG) |
| 6호선 화랑대 | 밝은 회색 화강석 판 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-646-Hwarangdae-station-platform-20181125-134024.jpg) |
| 5호선 화곡 | 선로 건너편의 청록 판 벽 | [1](https://commons.wikimedia.org/wiki/File:Hwagok_Station_3.JPG) |
| 5호선 장한평 | 연한 갈색 큰 판 | [1](https://commons.wikimedia.org/wiki/File:543_%EC%9E%A5%ED%95%9C%ED%8F%89.jpg) |
| 5호선 상일동 | 선로 건너편의 갈색 타일 | [1](https://commons.wikimedia.org/wiki/File:553_%EC%83%81%EC%9D%BC%EB%8F%99_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 6호선 공덕 | 흰 타일 벽의 아래쪽에 노란 타일 띠 | [1](https://commons.wikimedia.org/wiki/File:626_Gongdeok_Station_Sign.JPG) |
| 6호선 동묘앞 | 선로 건너편 벽이 노선색 띠 위는 노랑, 아래는 밝은 판 | [1](https://commons.wikimedia.org/wiki/File:Dongmyo.jpg) |
| 6호선 신당, 상월곡 | 선로 건너편의 밝은 큰 판 | [신당](https://commons.wikimedia.org/wiki/File:Sindg02.jpg) [상월곡](https://commons.wikimedia.org/wiki/File:Sangwolgok.jpg) |
| 5호선 개화산 | 밝은 타일 아래의 갈색 타일 띠 | [1](https://blog.hamatokotan.com/station/kr/gaehwasan/) |
| 5호선 목동, 오목교 | 타일 사이에 세운 회색 화강석 기둥 모양 | [오목교](https://commons.wikimedia.org/wiki/File:521omokgyo.jpg) |
| 5호선 명일 | 노선색 띠 아래를 가로지르는 가는 금속 띠 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-551-Myeongil-station-platform-20180914-122322.jpg) |
| 5호선 강일, 하남시청 | 흰 큰 판과 회색 하단 | [강일](https://commons.wikimedia.org/wiki/File:20210408_%EA%B0%95%EC%9D%BC%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) [하남시청](https://m.blog.naver.com/digmon2001/222314751168) |
| 5호선 강일~하남검단산 | 노선색 띠 없이 큰 판에 보라 테두리 역명판만 있다. | [하남풍산](https://commons.wikimedia.org/wiki/File:%ED%95%98%EB%82%A8%ED%92%8D%EC%82%B0%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) |
| 5호선 올림픽공원, 마천 | 큰 판. 올림픽공원은 녹색, 마천은 흰색 | [올림픽공원](https://commons.wikimedia.org/wiki/File:P550_Olympic_Park_Platform_line_5.jpg) [마천](https://commons.wikimedia.org/wiki/File:P555_Macheon_Platform_Terminal.JPG) |
| 6호선 월드컵경기장, 합정, 한강진, 청구, 보문, 고려대 | 흰 큰 판 | [월드컵경기장](https://commons.wikimedia.org/wiki/File:%EC%9B%94%EB%93%9C%EC%BB%B5%EA%B2%BD%EA%B8%B0%EC%9E%A5%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.JPG) [한강진](https://commons.wikimedia.org/wiki/File:Seoul-metro-631-Hangangjin-station-platform-20181126-162100.jpg) [청구](https://commons.wikimedia.org/wiki/File:Seoul-metro-634-Cheonggu-station-platform-20180913-185800.jpg) [합정](https://commons.wikimedia.org/wiki/File:Seoul-metro-622-Hapjeong-station-platform-20191022-081134.jpg) [고려대](https://commons.wikimedia.org/wiki/File:Goryodae03.jpg) [보문](https://commons.wikimedia.org/wiki/File:6bomun.JPG) |

여의도 테의 간격 1.2 m와 폭(벽 0.09 m, 곡면 0.17 m), 휘는 깊이 0.85 m, 목동과 오목교 화강석의 간격 9.4 m, 화강석 한 장 0.4×0.8 m, 석계 분홍 줄의 간격은 역명판과 타일 칸에 견준 사진 추정이다. 석계의 분홍 타일 자리는 역 전체를 센 것이 아니라 한 사진의 무늬를 되풀이한 것이다. 선로 건너편 벽의 색은 어두운 사진에서 읽어 밝기를 맞춘 추정값이다. 강동은 알갱이 크기를 태릉입구와 같은 재질로 대신했다.

환승역은 역명판 띠 위에 갈아타는 노선의 색 띠가 한 줄 더 있다. [5호선 까치산 초록](https://commons.wikimedia.org/wiki/File:Seoul-metro-518-Kkachisan-station-sign-20180915-172522.jpg), [5호선 신길 파랑](https://commons.wikimedia.org/wiki/File:Seoul-metro-525-Singil-station-sign-20180915-143836.jpg), [5호선 천호 분홍](https://commons.wikimedia.org/wiki/File:547_Cheonho_Station_Sign_for_Banghwa.JPG), [6호선 불광 주황](https://commons.wikimedia.org/wiki/File:Seoul-metro-612-Bulgwang-station-sign-20191022-120228.jpg), [6호선 합정 초록](https://commons.wikimedia.org/wiki/File:Safety_equipment_locker_Seoul_subway.jpg), [6호선 공덕 보라](https://commons.wikimedia.org/wiki/File:Gongdeok_Station_20210628_002.jpg), [6호선 약수 주황](https://commons.wikimedia.org/wiki/File:633_%EC%95%BD%EC%88%98.jpg), [6호선 청구 보라](https://commons.wikimedia.org/wiki/File:634_%EC%B2%AD%EA%B5%AC.jpg), [6호선 석계 남색](https://commons.wikimedia.org/wiki/File:Seoul-metro-644-Seokgye-station-sign-20180914-100302.jpg), [6호선 태릉입구 진녹색](https://commons.wikimedia.org/wiki/File:%ED%83%9C%EB%A6%89%EC%9E%85%EA%B5%AC%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.JPG). 색은 사진 추정이고 띠의 높이와 폭은 영등포구청 역명판과 같은 공용 모형이다.

## 가운데 벽이 있는 섬식 승강장

신금호 승강장은 사진마다 한쪽이 안전문, 다른 쪽이 벽이다. 벽에 붙은 역명판의 다음 역 화살표가 [행당 방면](https://blog.hamatokotan.com/station/kr/singeumho/)과 [청구 방면](https://commons.wikimedia.org/wiki/File:Q498121_Singeumho_A01.jpg)에서 모두 오른쪽을 가리킨다. 우측통행에서 벽을 보고 섰을 때 열차가 오른쪽으로 떠나려면 벽이 두 선로 사이에 있어야 한다. 상대식인 역촌, 안암, 망원의 벽 역명판은 모두 왼쪽을 가리킨다. 그래서 신금호를 가운데가 벽으로 나뉜 섬식으로 두었다(`core`, `src/scene/stations/centre-wall.ts`).

벽 아래 1.1 m는 석재, 위는 회색 금속판이고 보라색 역명판이 약 19 m마다 붙는다. 기둥은 없다. 벽 두께 1.8 m와 승강장 폭 3.4 m는 모형 섬의 폭 8.6 m에 맞춘 값이며 실측이 아니다.

광흥창은 두 굴에 승강장이 하나씩 들어 있다. [승강장 사진](https://commons.wikimedia.org/wiki/File:SMRT_Seoul_Subway_Line_6_Gwangheungchang_Station.jpg)에서 벽이 머리 위로 휘어 천장이 되고, [다른 사진](https://blog.hamatokotan.com/station/kr/gwangheungchang/)에는 벽이 끝나는 자리의 굽은 단면이 보인다. 벽 역명판 화살표도 [오른쪽](https://commons.wikimedia.org/wiki/File:Seoul-metro-624-Gwangheungchang-station-sign-20191022-073806.jpg)이다. 같은 모듈의 `coreShape: "bore"`로 만들었다.

## 응암순환 구간

역촌, 불광, 독바위, 연신내, 구산은 한 방향으로만 다니는 선로 하나에 승강장 하나가 붙어 있다. [역촌](https://commons.wikimedia.org/wiki/File:%EC%97%AD%EC%B4%8C%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.JPG)과 [독바위](https://commons.wikimedia.org/wiki/File:%EB%8F%85%EB%B0%94%EC%9C%84%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.JPG), [불광](https://commons.wikimedia.org/wiki/File:Bulgwang_Station_6.jpg) 사진에서 선로 바로 건너편이 벽이다. 모형은 이 구간을 선로 하나인 굴과 한쪽 승강장으로 만든다.

문이 열리는 쪽은 안전문 머리판에서 읽었다. 안전문을 보고 섰을 때 다음 역이 오른쪽이면 승강장이 열차 오른쪽, 왼쪽이면 열차 왼쪽에 있다. [불광](https://commons.wikimedia.org/wiki/File:Seoul-metro-612-Bulgwang-station-sign-20191022-120246.jpg)과 [독바위](https://commons.wikimedia.org/wiki/File:Seoul-metro-613-Dokbawi-station-sign-20191022-110122.jpg)는 왼쪽, [역촌](https://commons.wikimedia.org/wiki/File:Seoul-metro-611-Yeokchon-station-sign-20191022-105132.jpg), [연신내](https://commons.wikimedia.org/wiki/File:Seoul-metro-614-Yeonsinnae-station-sign-20191021-092056.jpg), [구산](https://commons.wikimedia.org/wiki/File:Seoul-metro-615-Gusan-station-sign-20191022-113012.jpg)은 오른쪽이다. 승강장 폭 5 m는 사진 추정이다.

새절은 선로가 셋인 역이다. 배치는 [지하 승강장 문서](seoul-underground-platforms.md)의 '선로가 셋인 역'에 적었다.

## 금속 격자 천장과 바닥 띠

| 역 | 사진에서 읽은 것 | 사진 |
|---|---|---|
| 5호선 목동 | 기둥 뒤쪽 천장에 네모난 금속 격자가 군데군데 있음 | [사진](https://commons.wikimedia.org/wiki/File:Mok-dong_Stn._Platform.jpg) |
| 5호선 답십리 | 벽 의자 위 천장에서 조금 내려온 파란 격자 판 | [사진](https://commons.wikimedia.org/wiki/File:Q490841_Dapsimni_A01.jpg) |
| 5호선 광나루 | 천장 전체가 승강장 방향으로 긴 갈색 살 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-546-Gwangnaru-station-platform-20180914-112002.jpg) |
| 5호선 양평, 행당 | 선로와 나란한 긴 천장 판과 어두운 줄눈, 거의 이어진 등 | [양평](https://commons.wikimedia.org/wiki/File:Seoul-metro-522-Yangpyeong-station-platform-20180915-152648.jpg) [행당](https://commons.wikimedia.org/wiki/File:Seoul-metro-539-Haengdang-station-platform-20180914-080840.jpg) |
| 5호선 우장산 | 천장 일부에 짙은 격자 판 | [사진](https://m.blog.naver.com/qkrtmdwns0x/222800051157) |
| 6호선 응암 | 기둥 줄 아래 바닥에 넓은 회색 돌 띠 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-610-Eungam-station-platform-20191022-100826.jpg) |
| 5호선 여의나루 | 기둥 옆 바닥에 승강장을 따라 이어진 짙은 돌 띠 | [사진](https://commons.wikimedia.org/wiki/File:Yeouinaru_Station_20210628_004.jpg) |
| 6호선 대흥 | 기둥 위 천장에 어두운 네모 틀, 바닥에 밝은 돌 띠 두 줄 | [사진](https://commons.wikimedia.org/wiki/File:Daeheung_Station_Platform.JPG) |

하남시청은 벽 위쪽이 둥글게 말려 천장으로 이어진다([사진](https://m.blog.naver.com/digmon2001/222314751168)). 휘는 반경 1.25 m는 추정이다. 이태원과 창신은 기둥 줄 위의 보 양쪽으로 완만한 둥근 천장이 하나씩 있다([이태원](https://commons.wikimedia.org/wiki/File:Seoul-metro-630-Itaewon-station-platform-20181126-155148.jpg), [창신](https://commons.wikimedia.org/wiki/File:Seoul-metro-637-Changsin-station-platform-20181125-154400.jpg)).

격자 한 칸 0.15 m, 살 간격 0.1 m, 격자 판의 크기 3.6 m와 놓인 간격 12.4 m, 띠의 폭은 추정이다. 격자는 뚫린 살을 하나씩 만들지 않고 무늬로 그렸다.

## 유도 블록

| 역 | 사진에서 읽은 것 |
|---|---|
| 6호선 역촌·불광·독바위·연신내·구산·망원·청구·석계 | 벽 쪽으로 한 줄 더 놓인 노란 유도 블록 |
| 6호선 동묘앞 | 두 기둥 줄 사이 한가운데의 노란 유도 블록 |
| 6호선 새절·삼각지·신당·광흥창 | 기둥이나 가운데 벽 바깥쪽의 노란 유도 블록 |
| 5호선 오금 | 기둥 옆의 노란 유도 블록 |
| 5호선 화곡·광화문·군자 | 같은 자리의 흰색 또는 갈색 유도 돌 |
| 5호선 까치산·신정·답십리·천호·굽은다리 | 벽 승강장의 회색 유도 돌 |

화곡·광화문·새절·삼각지는 사진에 승강장 한쪽만 보인다. 반대쪽 줄은 대칭이라고 보고 놓았다.

5·6호선 점자블록의 노란색은 승강장 사진 55장에서 잰 값의 가운데에 맞춰 다른 노선보다 덜 선명하다.

## 안전문 위의 역 이름 띠

`src/scene/stations/door-heads.ts`가 5·6호선 안전문 위 띠의 형식을 정한다. 띠의 높이와 색은 사진 추정이다.

| 형식 | 역 | 근거 |
| --- | --- | --- |
| 금속 덮개 아래 짙은 회색 띠, 흰 글자와 주황 화살촉 | 6호선 응암부터 봉화산까지 | [응암](https://commons.wikimedia.org/wiki/File:610_Eungam_PSD_for_Bonghwasan.JPG) [한강진](https://commons.wikimedia.org/wiki/File:Seoul-metro-631-Hangangjin-station-platform-20181126-162100.jpg) |
| 짙은 회색 띠, 보라색 역 번호와 흰 글자 | 우장산, 신금호, 왕십리부터 장한평, 아차산부터 상일동, 마천 지선 | [장한평](https://m.blog.naver.com/qkrtmdwns0x/222657267017) [아차산](https://m.blog.naver.com/qkrtmdwns0x/222888916609) [명일](https://m.blog.naver.com/qkrtmdwns0x/222657278863) [상일동](https://commons.wikimedia.org/wiki/File:20200804_%EC%83%81%EC%9D%BC%EB%8F%99%EC%97%AD_%EC%8A%A4%ED%81%AC%EB%A6%B0%EB%8F%84%EC%96%B4.jpg) [개롱](https://m.blog.naver.com/qkrtmdwns0x/222657340711) |
| 같은 띠 위에 보라색 줄 | 동대문역사문화공원 | [1](https://commons.wikimedia.org/wiki/File:20250708_5%ED%98%B8%EC%84%A0_%EB%8F%99%EB%8C%80%EB%AC%B8%EC%97%AD%EC%82%AC%EB%AC%B8%ED%99%94%EA%B3%B5%EC%9B%90%EC%97%AD_%EC%8A%A4%ED%81%AC%EB%A6%B0%EB%8F%84%EC%96%B4.jpg) |
| 흰 띠와 글자 위의 보라색 줄 | 방화부터 행당까지의 나머지 역, 군자 | [공덕](https://commons.wikimedia.org/wiki/File:529_Gongdeok_PSD.JPG) [양평](https://m.blog.naver.com/qkrtmdwns0x/222805222339) |
| 줄이 없는 흰 띠 | 강일부터 하남검단산 | [하남풍산](https://commons.wikimedia.org/wiki/File:%ED%95%98%EB%82%A8%ED%92%8D%EC%82%B0_%EC%8A%A4%ED%81%AC%EB%A6%B0%EB%8F%84%EC%96%B4.jpg) |

왕십리는 문을 새로 단 뒤의 사진을 따른다. 군자는 멀리서 찍은 사진으로만 확인했다.

## 남은 차이

- 신금호와 광흥창 가운데 벽의 두께와 두 승강장을 잇는 통로의 자리는 확인하지 못했다. 모형은 계단 둘레만 트여 있다.
- 버티고개 전차선 기둥의 간격 5.6 m와 굵기는 사진에서 추정한 값이다.
- 상일동과 장한평 바닥의 무늬 배치는 사진 속 한 부분을 보고 되풀이한 것이다.
- 영등포시장에는 벽 위쪽이 울퉁불퉁한 바위 모양인 옛 사진이 있으나 최근 사진은 평평한 판이라 넣지 않았다.
- 응암 승강장 일부에도 한쪽이 벽인 구간이 있으나 모형은 트인 섬식이다.
- 마천에는 벽 일부가 인공 바위인 사진이 있으나 자리를 확인하지 못해 넣지 않았다.
- 개롱 바닥의 칸은 분홍 타일 네 장과 회색 돌 한 줄로 그렸다. 타일 한 변 0.2 m는 추정이다.
