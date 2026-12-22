# 지하 승강장의 방 모양

천장 단면, 바닥 무늬, 벽 하단처럼 역마다 다른 방의 모양이다. 벽·기둥·안전문의 [공용 마감](seoul-underground-platforms.md) 위에 더한다. 고르는 값은 [자료 파일](../src/seoul/platform-form.json), 코드는 [platform-form.ts](../src/scene/stations/platform-form.ts)에 있다.

**모든 높이와 폭은 사진 추정이다.** 안전문 문짝 높이(약 2.1 m)를 기준으로 어림했고 현장에서 재지 않았다.

## 자료 항목

| 항목 | 뜻 |
|---|---|
| ceiling | flat 평천장, beams 가로보 사이에 낮은 아치 판이 걸린 천장, cove 뒷벽에서 이어지는 곡면, gable 박공, raised 가운데가 솟은 천장, vault 가운데 원통, scoop 가운데가 낮은 천장, cavern 전체를 덮는 아치 |
| height | 승강장 바닥에서 낮은 천장까지의 높이. 적지 않으면 3.3 m |
| rise | 원통 천장이 솟은 높이. 적지 않으면 최대 1.35 m이고 가장자리에 간접등이 있다. 적으면 간접등이 없다. |
| width, row | 상대식 승강장 끝에서 뒷벽까지의 폭과 기둥 줄까지의 거리. 적지 않으면 공용 모형의 5.8 m와 2.35 m |
| panel, inner | 천장 판과 가운데 부분의 색. 적지 않으면 [역별 자료](seoul-station-survey.md)의 천장색 |
| floor | checker 0.4 m 흑백 돌, fan 지름 0.6 m 부채꼴로 놓은 작은 돌, patch 0.3 m 점토 타일에 다른 색 조각, marble 결이 있는 석재, grid 밝은 바닥 위의 검은 돌 격자, clay 0.3 m 황갈색 점토 타일, spot 밝은 0.4 m 돌 사이에 드문드문 놓인 검은 돌, slate 45° 돌려 놓은 0.3×0.6 m 짙은 석판 |
| cross, crossWidth, crossPitch | 승강장을 가로지르는 어두운 돌 띠의 색과 너비, 간격. 적지 않으면 0.3 m와 8.4 m이고, 모두 추정이다. |
| girder, girderPitch | 평천장 아래 격자로 걸린 보의 색과 가로보의 간격. 적지 않으면 5.6 m |
| stud, studRows | 바닥에 놓인 어두운 돌판의 색. studRows면 승강장을 따라 두 줄로 엇갈려 놓는다(삼산체육관, 굴포천). 간격은 추정이다. |
| lane | 승강장을 따라 놓인 흰 점자길의 색. 하계, 태릉입구, 군자, 건대입구에서 확인했다. |
| bars | 기둥 줄 밑에 가로로 놓인 검은 돌의 색. 기둥 사이마다 세 장이고 너비는 추정이다. |
| stripe | 승강장을 따라 놓인 돌 띠 두 줄의 색. 띠의 자리와 폭은 공용 모형이다. |
| upper | 노선색 띠 위쪽 타일의 색 |
| dado, dadoHeight, dadoStone | 벽 하단 석재의 색과 높이, marble이면 결이 있는 석재, speckle이면 점박이 화강석, panel이면 큰 판 |
| lamps | cone 매달린 원뿔등 |

선로 위 천장은 전차선 공간을 위해 그대로 높게 두고, 승강장 가장자리에 막음판을 세운다. 계단이 올라가는 자리는 천장을 비운다.

## 사진에서 확인한 역

| 계통 | 번호 | 역 | 판독 | 사진 |
|---|---|---|---|---|
| K5 | 534 | 종로3가 | 박공 천장. 양쪽 낮은 천장 사이로 경사면 두 장이 마루에서 만나고, 경사를 따라 형광등이 이어진다. | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-534-Jongno-3ga-station-platform-20180915-123402.jpg) [2](https://commons.wikimedia.org/wiki/File:20260717_5%ED%98%B8%EC%84%A0_%EC%A2%85%EB%A1%9C3%EA%B0%80%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| K5 | 536 | 동대문역사문화공원 | 가운데가 솟은 노란 간접조명 천장과 매달린 큰 원뿔등, 양쪽 낮은 천장의 매입등 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-536-Dongdaemun-history-and-culture-park-station-platform-20180915-115406.jpg) [2](https://commons.wikimedia.org/wiki/File:20250708_5%ED%98%B8%EC%84%A0_%EB%8F%99%EB%8C%80%EB%AC%B8%EC%97%AD%EC%82%AC%EB%AC%B8%ED%99%94%EA%B3%B5%EC%9B%90%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| K5 | 510 | 방화 | 가운데 원통형 천장과 턱 뒤의 간접조명 | [1](https://blog.hamatokotan.com/station/kr/banghwa/) |
| K5 | 533 | 광화문 | 가운데 낮은 천장이 양쪽으로 둥글게 말려 올라감, 청록색 판 | [1](https://commons.wikimedia.org/wiki/File:Seoul_subway_5_Gwanghwamun_station_platform.jpg) [2](https://commons.wikimedia.org/wiki/File:Seoul_subway_5_Gwanghwamun_Station_Platform1.jpg) |
| K5 | 518 | 까치산 | 뒷벽에서 천장으로 둥글게 이어짐 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-518-Kkachisan-station-platform-20180915-172558.jpg) [2](https://commons.wikimedia.org/wiki/File:Seoul-metro-518-Kkachisan-station-platform-20181121-105214.jpg) |
| K5 | 530 | 애오개 | 벽 모서리가 둥근 천장 | [1](https://commons.wikimedia.org/wiki/File:Aeogae_Station_4.jpg) [2](https://commons.wikimedia.org/wiki/File:Aeogae_Station_5.jpg) |
| K5 | 540 | 왕십리 | 뒷벽에서 이어지는 녹색 곡면 | [1](https://m.blog.naver.com/qkrtmdwns0x/222624363301) |
| K5 | 552 | 고덕 | 흰 돌과 검은 돌의 체크 바닥 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-552-Godeok-station-platform-20180914-123614.jpg) [2](https://m.blog.naver.com/qkrtmdwns0x/222657286384) |
| K5 | 538 | 신금호 | 높이 약 1.1 m의 석재 벽 하단 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-538-Singeumho-station-platform-20180914-074524.jpg) [2](https://commons.wikimedia.org/wiki/File:Seoul-metro-538-Singeumho-station-platform-20180914-074744.jpg) |
| K5 | 524 | 영등포시장 | 높이 약 1.1 m의 석재 벽 하단과 난간 | [1](https://commons.wikimedia.org/wiki/File:Yeongdeungpo_Market_Station_platform_in_2018.jpg) [2](https://commons.wikimedia.org/wiki/File:20260726_%EC%98%81%EB%93%B1%ED%8F%AC%EC%8B%9C%EC%9E%A5%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| K6 | 611 | 역촌 | 뒷벽에서 천장으로 이어지는 곡면 | [1](https://commons.wikimedia.org/wiki/File:%EC%97%AD%EC%B4%8C%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A52.jpg) [2](https://commons.wikimedia.org/wiki/File:%EC%97%AD%EC%B4%8C%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.JPG) |
| K6 | 613 | 독바위 | 같음 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-613-Dokbawi-station-platform-20191022-110236.jpg) |
| K6 | 614 | 연신내 | 같음 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-614-Yeonsinnae-station-platform-20191021-092226.jpg) |
| K6 | 615 | 구산 | 같음 | [1](https://commons.wikimedia.org/wiki/File:Q490250_Gusan_A02.jpg) |
| K6 | 622 | 합정 | 같음 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-622-Hapjeong-station-platform-20191022-081134.jpg) [2](https://commons.wikimedia.org/wiki/File:%ED%95%A9%EC%A0%95%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| K6 | 631 | 한강진 | 같음 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-631-Hangangjin-station-platform-20181126-162100.jpg) |
| K6 | 640 | 고려대 | 같음 | [1](https://commons.wikimedia.org/wiki/File:%EA%B3%A0%EB%A0%A4%EB%8C%80%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A51.JPG) [2](https://commons.wikimedia.org/wiki/File:Goryodae03.jpg) |
| K6 | 632 | 버티고개 | 선로와 양쪽 승강장을 한 번에 덮는 아치와 선로 사이의 굽은 전차선 기둥. 안전문 설치 전 사진이다. | [1](https://commons.wikimedia.org/wiki/File:Beoti06.jpg) [2](https://commons.wikimedia.org/wiki/File:Beoti07.jpg) |
| K5 | 529 | 공덕 | 어두운 바닥 띠 | [1](https://commons.wikimedia.org/wiki/File:529gongdeok.jpg) |
| K6 | 627 | 효창공원앞 | 짙은 바닥 띠 | [1](https://m.blog.naver.com/qkrtmdwns0x/222609636490) |
| K6 | 639 | 안암 | 붉은 바닥 띠 | [1](https://commons.wikimedia.org/wiki/File:Anam-S6-S.JPG) [2](https://commons.wikimedia.org/wiki/File:Anam-pf.jpg) |
| K6 | 621 | 망원 | 노선색 띠를 경계로 아래는 노란 타일, 위는 흰 타일 | [1](https://commons.wikimedia.org/wiki/File:Q490301_Mangwon_A02.jpg) |
| K5 | 553 | 상일동 | 회분홍 작은 돌을 부채꼴로 놓은 바닥 | [1](https://commons.wikimedia.org/wiki/File:%EC%83%81%EC%9D%BC%EB%8F%99%EC%97%AD_01.jpg) |
| K5 | 543 | 장한평 | 점토색 타일 바닥. 흰 줄과 올리브·회색 조각이 섞여 있다. | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-543-Janghanpyeong-station-platform-20180915-075956.jpg) |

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
| 7호선 중계 | 분홍 돌바닥에 한 줄로 이어지고 8.4 m마다 가로지르는 흰 돌 띠 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-714-Junggye-station-platform-20181122-141446.jpg) |
| 7호선 철산 | 승강장을 가로지르는 회갈색 돌 띠 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-747-Cheolsan-station-platform-20191023-161824.jpg) |
| 8호선 강동구청 | 두 줄씩 만나는 갈색 돌 띠와 만나는 자리의 검은 돌, 천장 아래 상자 모양 보 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-812-Gangdong-gu-office-station-platform-20181125-124856.jpg) [2](https://m.blog.naver.com/simbumgi0723/221812490942) |
| 8호선 장지 | 계단 앞 9 m에 깔린 회색 판과 검은 가로 띠 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-819-Jangji-station-platform-20181124-155732.jpg) |
| 7호선 면목 | 회색 가로 돌 띠와 선로 사이의 옅은 녹색 기둥 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-721-Myeonmok-station-platform-20181123-091204.jpg) |
| 7호선 숭실대입구 | 회색 가로 돌 띠 | [1](https://commons.wikimedia.org/wiki/File:20200905_%EC%88%AD%EC%8B%A4%EB%8C%80%EC%9E%85%EA%B5%AC%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 7호선 보라매 | 길이 방향 한 줄과 가로 방향의 푸른 회색 돌 띠 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-742-Boramae-station-platform-20191023-150948.jpg) |
| 7호선 가산디지털단지 | 네 장씩 놓인 검은 돌 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-746-Gasan-digital-complex-station-platform-20191023-180722.jpg) |
| 7호선 온수 | 갈색 가로 돌 띠 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-750-Onsu-station-platform-3-4-20191023-171838.jpg) |
| 8호선 다산 | 짙은 회색 가로 돌 띠 | [1](https://commons.wikimedia.org/wiki/File:Dasan_station_platform.jpg) |
| 8호선 암사 | 갈색 가로 돌 띠 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-810-Amsa-station-platform-20180914-133624.jpg) |
| 8호선 몽촌토성 | 밝은 바닥 위의 검은 돌 격자 | [1](https://m.blog.naver.com/simbumgi0723/221812490094) |

선로 사이 기둥은 안전문 설치 전 사진과 선로 사진에서 모양과 색을 읽었다. [먹골](https://commons.wikimedia.org/wiki/File:Mokgols03.jpg)은 회색에 아래쪽 청록, [중화](https://commons.wikimedia.org/wiki/File:Jghwst02.jpg)는 흰색, [상봉](https://commons.wikimedia.org/wiki/File:Sabost02.jpg)은 회색에 아래쪽 갈색, [중곡](https://commons.wikimedia.org/wiki/File:Junggokst02.jpg)은 회분홍, [어린이대공원](https://commons.wikimedia.org/wiki/File:Chgrpkst02.jpg)은 모래색, [학동](https://commons.wikimedia.org/wiki/File:Hak-dong_Station_731_3.jpg)은 황토색, [반포](https://commons.wikimedia.org/wiki/File:Banpost02.jpg)는 청록, [장승배기](https://commons.wikimedia.org/wiki/File:Seoul_subway_740_Jangseungbaegi_station_platform.jpg)는 콘크리트, [대림](https://commons.wikimedia.org/wiki/File:744_%EB%8C%80%EB%A6%BC_%EC%84%A0%EB%A1%9C.jpg)은 회분홍 각기둥이다. [용마산](https://commons.wikimedia.org/wiki/File:723%EC%9A%A9%EB%A7%88%EC%82%B0%EC%97%AD03.JPG)은 금속판을 두른 둥근 기둥이고 [이수](https://commons.wikimedia.org/wiki/File:736_%EC%9D%B4%EC%88%98_%EC%84%A0%EB%A1%9C.jpg)는 미색 둥근 기둥이다.

강남구청·논현·고속터미널의 석재는 0.6×0.3 m 판마다 결의 방향이 다르게 그린다. 판 크기와 결은 사진 추정이다.

7·8호선 천장의 색은 조명이 켜진 사진에서 읽었다. 장면의 조명은 아래를 비추므로 같은 색을 넣어도 화면에서는 약 1/5 밝기가 된다. 그래서 이 두 노선의 천장은 자료 색에 2.4를 곱해 그린다.

석재 한 장 0.6 m, 격자 간격 2.4 m는 사진 추정이다. 띠의 간격 8.4 m와 강동구청 보의 간격 5.6 m도 추정이며 실제 시작 자리는 맞추지 못했다. 나머지 지하역은 평천장으로 두었으며 역마다 높이를 읽지는 않았다. 상봉과 면목, 동구릉, 암사역사공원은 격자나 루버 천장이라 이 평천장을 쓰지 않는다.

## 7·8호선 승강장 폭과 기둥 줄

사진 한 장에서 안전문 밑선과 벽 밑선, 기둥 밑동의 기울기를 읽고 눈높이를 1.55 m로 두어 셈했다. 도면이나 실측이 아니며 0.5 m 넘게 틀릴 수 있다. 계단 옆에서만 넓어지는 역도 전체를 한 폭으로 그린다.

- 기둥 줄이 승강장을 따라 이어지는 역: 태릉입구, 고속터미널, 부평구청, 천호, 잠실, 석촌, 송파, 가락시장
- 넓게 고친 역(약 6 m 이상): 공릉, 태릉입구, 먹골, 중화, 사가정, 군자, 강남구청, 고속터미널, 삼산체육관, 굴포천, 다산, 동구릉, 장자호수공원, 암사역사공원, 천호, 잠실, 석촌, 가락시장, 남한산성입구, 수진, 모란
- 좁게 고친 역(약 4.6 m 이하): 상봉, 면목, 용마산, 어린이대공원, 반포, 강동구청

광명사거리는 석남 방면이 벽을 낀 한쪽 승강장이고 장암 방면은 뒤에 선로가 하나 더 있는 섬이다([1](https://commons.wikimedia.org/wiki/File:748gwangmyeong2.jpg)). 지금은 두 방향 모두 상대식으로 그리며 세 번째 선로와 그 너머 휘어진 벽은 없다. 수락산, 청담, 온수도 가운데 선로를 둔 섬 두 개이지만 모형은 섬 하나다.

## 남은 차이

- 강동과 상일동은 실제로 승강장이 여러 개지만 모형은 섬식 하나다.
- 신금호 승강장 사진은 모두 한쪽이 안전문, 다른 쪽이 벽이다. 모형은 가운데가 트인 섬식이라 이 벽이 없다.
- 버티고개 전차선 기둥의 간격 5.6 m와 굵기는 사진에서 추정한 값이다.
- 상일동과 장한평 바닥의 무늬 배치는 사진 속 한 부분을 보고 되풀이한 것이다.
- 연신내와 약수는 선로 바로 건너편에 벽이 있는 사진이 있으나 모형은 두 선로를 사이에 둔 상대식이다.
- 새절은 선로 사이의 노란 기둥 너머로 다른 승강장이 보이는 사진과 선로 바로 건너편이 벽인 사진이 함께 있다. 배치를 확정하지 못해 모형은 섬식 하나로 두었다.

## 7·8호선 기둥 마감

`src/seoul/platform-finish.json`의 `clad`로 고른다. 기둥 지름은 사람과 안전문에 견준 추정이다.

| 역 | 모양 | 사진 |
|---|---|---|
| 노원 | 파란 띠를 두른 팔각 회색 화강석(`stone`) | [1](https://m.blog.naver.com/gtree5115/224364645939) [2](https://commons.wikimedia.org/wiki/File:Seoul-metro-713-Nowon-station-platform-20181122-135330.jpg) [3](https://m.blog.naver.com/gtree5115/224364645939) |
| 태릉입구(7호선) | 가로 줄눈이 있는 크림색 둥근 판(`panel`) | [1](https://commons.wikimedia.org/wiki/File:20260504_7%ED%98%B8%EC%84%A0_%ED%83%9C%EB%A6%89%EC%9E%85%EA%B5%AC%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) [2](https://commons.wikimedia.org/wiki/File:20210528_7%ED%98%B8%EC%84%A0_%ED%83%9C%EB%A6%89%EC%9E%85%EA%B5%AC%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 논현 | 흰 둥근 판 | [1](https://commons.wikimedia.org/wiki/File:20250721_7%ED%98%B8%EC%84%A0_%EB%85%BC%ED%98%84%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 몽촌토성 | 흰 띠가 있는 초록 둥근 판 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-813-Mongchontoseong-station-platform-20181125-123038.jpg) |
| 복정 | 노란 띠가 있는 붉은 둥근 판 | [1](https://commons.wikimedia.org/wiki/File:820_Bokjeong_Platform.JPG) |
| 문정 | 계단 옆 초록 타일 원기둥 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-818-Munjeong-station-platform-20181124-161232.jpg) |
| 가락시장 | 노란 둥근 판과 기둥 줄 밑의 검은 돌 | [1](https://m.blog.naver.com/jeon704/223202297055) [2](https://m.blog.naver.com/gtree5115/223511112473) [3](https://m.blog.naver.com/gtree5115/223511112473) |

## 7·8호선 스크린도어와 천장

- 수락산~학동(731)은 노선색 줄이 있는 흰 머리판, 논현(732)부터 석남까지와 암사(810)~모란은 줄이 없는 회색 머리판에 흰 글씨다. 유리 둘레는 두 노선 모두 청록빛이고, 문짝마다 회색 알약 모양 주의 표시가 붙는다. 남위례는 크림색이다.
- 까치울~석남과 별내~암사역사공원은 연속 점자 띠 대신 문 앞에만 노란 점자 패드를 둔다.
- 평천장은 1.4 m 정사각 판의 줄눈을 두 방향으로 긋는다. 판 크기는 추정이다. 베이지 천장은 사진에서 거의 흰색으로 보여 채도를 낮춘다.

## 7·8호선 벽과 바닥, 긴의자

색은 사진 두 장 이상과 비교해 정한 추정값이고, 치수는 스크린도어 높이와 견준 추정값이다.

| 역 | 확인한 모습 | 사진 |
|---|---|---|
| 상봉 | 흰 타일 벽, 갈회색 판 위에 흰 보가 격자로 걸린 천장, 기둥 없음 | [1](https://commons.wikimedia.org/wiki/File:20260729_7%ED%98%B8%EC%84%A0_%EC%83%81%EB%B4%89%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) [2](https://commons.wikimedia.org/wiki/File:20260729_7%ED%98%B8%EC%84%A0_%EC%83%81%EB%B4%89%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 사가정 | 옅은 연두 타일 벽, 기둥 없음 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-722-Sagajeong-station-sign-20181123-093510.jpg) |
| 용마산 | 옅은 하늘색 타일 벽, 약 0.6 m 너비의 어두운 바닥 띠, 기둥 없음 | [1](https://commons.wikimedia.org/wiki/File:Yongmasan_Platform_Review.jpg) |
| 강남구청 | 결이 뚜렷한 석판 벽과 밝은 베이지 천장 | [1](https://commons.wikimedia.org/wiki/File:20250721_7%ED%98%B8%EC%84%A0_%EA%B0%95%EB%82%A8%EA%B5%AC%EC%B2%AD%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) [2](https://commons.wikimedia.org/wiki/File:Seoul-metro-730-Gangnam-gu-office-station-platform-20181123-111528.jpg) |
| 남성 | 연두 벽과 옅은 황록 천장, 기둥 없음 | [1](https://commons.wikimedia.org/wiki/File:20230322_%EB%82%A8%EC%84%B1%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 까치울 | 갈색 세로 타일 벽 | [1](https://m.blog.naver.com/pigpig8235/224178713757) |
| 춘의 | 옅은 하늘색 원기둥 | [1](https://commons.wikimedia.org/wiki/File:Line_7_Chunui_Station.jpg) |
| 부천시청, 상동 | 점박이 화강석 벽 | [1](https://commons.wikimedia.org/wiki/File:Bucheonsicheong-20121030-1.JPG) [2](https://commons.wikimedia.org/wiki/File:Sangdong-Seoul7-20121030-2.JPG) |
| 다산~암사역사공원 | 나무 판과 고리 모양 금속 틀로 된 긴의자. 별내도 같은 것으로 추정 | [1](https://m.blog.naver.com/qkrtmdwns0x/223549812739) [2](https://mediahub.seoul.go.kr/archives/2011952) |
| 동구릉 | 흰 평천장, 어두운 바닥 띠 | [1](https://m.blog.naver.com/qkrtmdwns0x/223545492586) |
| 암사역사공원 | 주황빛 갈색 벽, 사선으로 놓은 짙은 석판 바닥 | [1](https://mediahub.seoul.go.kr/archives/2011952) [2](https://commons.wikimedia.org/wiki/File:20240810_%EC%95%94%EC%82%AC%EC%97%AD%EC%82%AC%EA%B3%B5%EC%9B%90%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 먹골 | 옅은 하늘색 타일 벽, 흰빛 도는 연두 천장 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-718-Meokgol-station-platform-20181122-150028.jpg) |
| 중곡 | 흰 타일 벽과 분홍빛 천장 | [1](https://commons.wikimedia.org/wiki/File:Junggokst01.jpg) [2](https://commons.wikimedia.org/wiki/File:Seoul-metro-724-Junggok-station-platform-20181123-100846.jpg) |
| 논현, 천호 | 큰 흰 판 벽 | [1](https://commons.wikimedia.org/wiki/File:Q68920_Nonhyeon_A01.jpg) [2](https://commons.wikimedia.org/wiki/File:20240810_8%ED%98%B8%EC%84%A0_%EC%B2%9C%ED%98%B8%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) |
| 반포 | 옅은 청록 천장과 벽 | [1](https://commons.wikimedia.org/wiki/File:Q68927_Banpo_A02.jpg) |
| 이수, 가락시장 | 점박이 화강석 벽 | [1](https://commons.wikimedia.org/wiki/File:Isusta.jpg) [2](https://commons.wikimedia.org/wiki/File:817_%EA%B0%80%EB%9D%BD%EC%8B%9C%EC%9E%A5.jpg) |
| 대림 | 큰 분홍빛 판 아래에 결이 있는 석재 | [1](https://commons.wikimedia.org/wiki/File:Q69008_Daerim_A01.jpg) [2](https://commons.wikimedia.org/wiki/File:744daerim.jpg) |
| 철산, 문정 | 옅은 풀색 타일 벽 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-747-Cheolsan-station-platform-20191023-161824.jpg) [2](https://commons.wikimedia.org/wiki/File:Q75346_Munjeong_A01.jpg) |
| 강동구청 | 크림색 타일 벽 | [1](https://m.blog.naver.com/simbumgi0723/223930955277) |
| 잠실, 석촌 | 너비 약 0.45 m의 세로 판 벽 | [1](https://m.blog.naver.com/pigpig8235/224266017103) [2](https://commons.wikimedia.org/wiki/File:Q75339_Seokchon_A01.jpg) |
| 신흥 | 옅은 하늘색 타일 벽 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-824-Sinheung-station-platform-20181124-142334.jpg) |
| 수진 | 흰빛 분홍 타일 벽과 갈색 타일 기둥 | [1](https://commons.wikimedia.org/wiki/File:Sujin_Station_3.JPG) [2](https://commons.wikimedia.org/wiki/File:Seoul-metro-825-Sujin-station-platform-20181124-143344.jpg) |
| 몽촌토성 | 옅은 연두 벽, 가는 검은 돌 격자, 계단 옆 초록 원기둥 | [1](https://commons.wikimedia.org/wiki/File:813_Mongchontoseong_Platform_for_Amsa.JPG) [2](https://commons.wikimedia.org/wiki/File:Seoul-metro-813-Mongchontoseong-station-platform-20181125-123038.jpg) |

- 매달린 안내판은 노선 번호 옆에 앞쪽 주요 역을 적는다. 흰 판에 노선색 칸이 붙은 것([1](https://m.blog.naver.com/gtree5115/224380904636) [2](https://m.blog.naver.com/gtree5115/224201035051) [3](https://m.blog.naver.com/digmon2001/221087838014))이 기본이고, 짙은 판은 장암, 노원, 태릉입구, 천호, 석촌, 가락시장, 남위례에서 확인했다([1](https://m.blog.naver.com/gtree5115/224459922924) [2](https://m.blog.naver.com/gtree5115/224364645939) [3](https://m.blog.naver.com/gtree5115/224523539701)). 까치울~석남과 별내~암사역사공원은 다음 역과 종점, "타는 곳"을 적는다. 역마다 적힌 역 이름은 사진으로 모두 확인하지 않았다.
- 구호용품함은 파란 옆판 하나에 유리문이 달린 회색 진열장이 붙은 모양이다. 크기와 자리는 추정이다.
- 상대식 승강장 벽의 광고와 노선도는 사진에 드물어 수를 줄였다. 놓인 자리는 공용 모형이다.
- 별내~암사역사공원의 스크린도어는 회갈색 틀에 어두운 유리다.
- 까치울~석남과 별내~암사역사공원은 0.6 m 돌판, 나머지 역은 0.4 m 돌판을 깐다. 두 크기 모두 문 너비와 견준 추정이다.
- 가산디지털단지와 굴포천은 벽 아래쪽이 점박이 화강석이고, 산곡과 석남은 회색 판이다. 높이 1.1 m는 추정이다.
