# 지하 승강장의 방 모양

천장 단면, 바닥 무늬, 벽 하단처럼 역마다 다른 방의 모양이다. 벽·기둥·안전문의 [공용 마감](seoul-underground-platforms.md) 위에 더한다. 고르는 값은 [자료 파일](../native/metal/src/port/data/platform-form.json), 코드는 [platform-form.ts](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/platform-form.ts)에 있다.

**모든 높이와 폭은 사진 추정이다.** 안전문 문짝 높이(약 2.1 m)를 기준으로 어림했고 현장에서 재지 않았다.

## 자료 항목

| 항목 | 뜻 |
|---|---|
| ceiling | flat 평천장, beams 가로보 사이에 낮은 아치 판이 걸린 천장, cove 뒷벽에서 이어지는 곡면, gable 박공, raised 가운데가 솟은 천장, vault 가운데 원통, scoop 가운데가 낮은 천장, cavern 전체를 덮는 아치 |
| height | 승강장 바닥에서 낮은 천장까지의 높이. 적지 않으면 3.3 m |
| reach, spring | cove에서 뒷벽이 천장으로 휘는 반지름과, 휘기 시작하는 높이. 적지 않으면 높이는 2.75 m |
| bay | 기둥 줄과 벽 사이 평천장 판의 색. 판 사이에 밝은 띠를 두고 그 자리에 등을 단다. 너비는 추정이다. |
| rise | 원통과 박공이 솟은 높이. 적지 않으면 원통은 최대 1.35 m, 박공은 최대 1.2 m이다. 적으면 원통은 간접등이 없고, 박공은 경사를 오르는 등 대신 경사 아래쪽에 등이 놓인다. |

| rise | 원통 천장이 솟은 높이. 적지 않으면 최대 1.35 m이고 가장자리에 간접등이 있다. 적으면 간접등이 없다. |
| width, row | 상대식 승강장 끝에서 뒷벽까지의 폭과 기둥 줄까지의 거리. 적지 않으면 공용 모형의 5.8 m와 2.35 m |
| panel, inner | 천장 판과 가운데 부분의 색. 적지 않으면 [역별 자료](seoul-station-survey.md)의 천장색 |
| floor | checker 0.4 m 흑백 돌, fan 지름 0.6 m 부채꼴로 놓은 작은 돌, patch 0.3 m 점토 타일에 다른 색 조각, marble 결이 있는 석재, grid 밝은 바닥 위의 검은 돌 격자, clay 0.3 m 황갈색 점토 타일, spot 밝은 0.4 m 돌 사이에 드문드문 놓인 검은 돌, slate 45° 돌려 놓은 0.3×0.6 m 짙은 석판, lattice 분홍 타일을 회색 돌 줄로 나눈 격자 |
| cross, crossWidth, crossPitch, crossGap | 승강장을 가로지르는 어두운 돌 띠의 색과 너비, 간격. 적지 않으면 0.3 m와 8.4 m이고, 모두 추정이다. crossGap을 적으면 그만큼 떨어진 띠를 하나씩 더 놓는다. crossPitch를 6.2로 적으면 띠가 기둥 자리를 지난다. |
| girder, girderPitch | 평천장 아래 격자로 걸린 보의 색과 가로보의 간격. 적지 않으면 5.6 m |
| stud, studRows | 바닥에 놓인 어두운 돌판의 색. studRows면 승강장을 따라 두 줄로 엇갈려 놓는다(삼산체육관, 굴포천). 간격은 추정이다. |
| lane | 승강장을 따라 놓인 점자길의 색. 막대 네 줄로 그린다. 하계, 태릉입구, 군자, 건대입구, 복정, 산성, 모란은 희고 이수는 누렇다. |
| sleeve | 네모 기둥 모서리에 쇠를 대고 아랫부분을 벽 밑단과 같은 석재로 두른다. 대림. |
| laneBeside | 섬 가운데 한 줄로 선 기둥에서 점자길을 한쪽으로 비킨 거리. 계단 발치에서 끝난다. 복정 1.65 m는 사진 추정이다. |
| laneFoot | 점자길이 승강장을 다 따라가지 않고 계단 발치에서 이 거리만큼 나온 뒤 문 쪽으로 꺾인다. 먹골 4.2 m, 중화 4.6 m, 어린이대공원 4 m, 신풍과 천왕 5 m, 산곡 3 m는 추정이다. |
| down | 섬 가운데에서 다른 노선으로 내려가는 계단. 역 가운데에서 노선 끝 쪽으로 잰 첫 단의 거리다. 복정 38 m는 추정이다. |
| tilt | 벽이 위로 갈수록 뒤로 기울었다가 천장 쪽으로 휘어 돌아오고 그 틈에 조명 줄이 있다. |
| barrel | 계단 앞 넓은 구역의 얕은 둥근 천장. 값은 계단 발치에서 잰 길이(m)이고 폭은 계단과 같다. 매입등이 두 줄로 박히고 통로 쪽 끝에 보가 지난다. |
| after | 계단 발치의 각기둥과 같은 줄에서 계단 뒤로 이어지는 원기둥의 수. 색이 각기둥과 다르면 afterColor에 적는다. |
| drum | 계단 발치에 각기둥 대신 원기둥이 있고 계단 앞으로 이만큼(m) 나와 선다. |
| flight | 섬 가운데 계단의 폭과, 계단 앞 양옆에 선 네모 기둥까지의 거리. 거리를 적지 않으면 네모 기둥이 없다. |
| lift | 계단 옆 에스컬레이터. true면 섬에서는 양쪽, 상대식에서는 벽 쪽 하나, pair는 상대식의 통로 쪽 둘, one은 섬에서 한쪽에만 하나, only는 상대식에서 계단 없이 둘만 있다. |
| beside | 상대식 승강장의 계단 옆에 선 네모 기둥의 색. 계단 앞뒤의 기둥은 원기둥 그대로다. |
| pit | 상대식 승강장의 벽 쪽에서 아래로 내려가는 계단. 승강장의 방향, 첫 단의 거리, 내려가는 쪽의 순서로 적고 거리는 노선 끝 쪽이 양수다. |
| hall | 벽이 뒤로 물러나 승강장이 넓은 홀로 트이는 구간. 승강장의 방향, 노선의 어느 끝인지, 역 가운데에서 잰 시작과 끝, 승강장 끝에서 잰 깊이의 순서로 적는다. |
| coveFrom | cove 천장이 뒷벽에서 휘기 시작하는 높이. 적지 않으면 2.75 m이고 산성은 2.3 m로 추정했다. |
| squares | 얕은 원통 천장이나 cove에 승강장 방향 줄눈을 더해 네모난 판으로 보이게 한다. 하계와 산성. |
| stone | speckle 바닥의 색. speckle은 줄눈이 옅은 점박이 화강석이고 상도와 산성에 쓴다. |
| lines | grid 바닥의 줄 색. 먹골은 푸른 회색 돌에 옅은 베이지색 줄이고 간격 1.5 m는 추정이다. |
| slabs | 기둥 줄 밑에 가로로 놓인 검은 돌의 색. 기둥 사이마다 세 장이고 너비는 추정이다. |
| stripe | 승강장을 따라 놓인 돌 띠 두 줄의 색. 띠의 자리와 폭은 공용 모형이다. |
| upper | 노선색 띠 위쪽 타일의 색 |
| dado, dadoHeight, dadoStone | 벽 하단 석재의 색과 높이, marble이면 결이 있는 석재, speckle이면 점박이 화강석, panel이면 큰 판 |
| lamps | cone 매달린 원뿔등 |
| doorSpots | 문 위에 이어진 형광등 대신 작은 매입등을 두 개씩 놓는다. single이면 한 줄로 촘촘히 놓는다. |
| doorLamps | 문 위에 이어진 형광등 대신 문마다 떨어진 등을 하나씩 놓는다. |
| afterSquare | 계단 뒤로 이어지는 기둥(`after`)도 네모이다. |
| stepPost | 벽이 앞으로 나오는 모서리 앞의 마지막 기둥이 네모이다. 숭실대입구. |
| lampSpan, narrowLamps | 가로등의 길이, 좁은 구간의 등만 승강장과 나란함(along) |
| broadAt, narrowAt | 넓은 구간과 벽이 나온 구간의 등 줄. 앞은 승강장 끝에서, 뒤는 벽에서 잰 거리이다. |
| mouth | 기둥이 한 줄인 섬에서 계단 앞 양옆에 서는 기둥 한 쌍의 색, 계단까지의 거리, 모양(round가 아니면 네모) |
| lampPitch, lampRows | 등의 간격(적지 않으면 2.8 m)과 나란한 줄 수 |
| between | 두 선로 사이를 막은 벽의 색 |
| ribs | 승강장 쪽으로 휘는 벽에 세운 테의 색 |
| bars | 두 줄로 엇갈려 놓은 짧은 돌 막대의 색 |
| pad | 기둥 둘레 바닥에 깐 사각 돌의 색. 한 변 2 m는 추정이다. |
| bright | 밝은 바닥이 되비춘 빛만큼 평천장의 색을 밝히는 배율 |
| patches | 평천장 판 가운데 색이 다른 두 가지 판 |
| boards | 승강장을 가로지르는 널판 천장 |
| bosses | 둥근 돋을 무늬가 하나씩 찍힌 천장판 |
| trough | 벽 쪽 천장에 길게 매단 등 홈의 색 |
| slats | 벽 쪽 천장에 나란히 붙인 살의 색 |
| coping | 안전문 머리 위 경사면의 색 |
| conduit | 타일 벽 맨 위를 따라 드러난 금속 관. 굵기 0.2 m는 추정이다. |
| tray | 가운데가 솟고 벽 쪽 입술에만 간접조명이 든 홈 천장(미사). 홈의 폭과 높이는 추정이다. |
| tube | false이면 안전문 위의 이어진 형광등이 없다. |
| lean | 굴로 판 승강장처럼 역명판 위부터 벽이 안쪽으로 휘어 천장으로 이어진다. 값은 곡면이 차지하는 폭(m)이다. 휘는 높이와 폭은 사진 추정이다. |
| crown | 벽에서 안전문 위까지 한 번에 넘어가는 둥근 굴. 값은 안전문 위 천장보다 가운데가 솟은 높이(m)이다. |
| tiled | true이면 솟은 굴 천장 아래의 벽을 큰 판 대신 타일 벽으로 둔다. |
| lampAt | 상대식 승강장의 안쪽 등 한 줄을 벽에서 띄운 거리(m) |
| bay | 벽 쪽과 안전문 쪽에 낮은 띠가 있고 그 사이가 둥글게 솟은 천장. 값은 솟은 높이(m)이다. 양쪽 입술 뒤에 간접등이 있고, 짧은 등이 꼭대기와 두 띠에 한 줄씩 있다. |
| slots | 평천장의 긴 판이 선로와 나란히 놓였을 때 그 어두운 줄눈의 간격(m). 0.6 m는 추정이다. |
| doorLines, doorLineWidth | 문 쪽 통로와 기둥 사이를 잇는 바닥 돌 띠의 색과 폭(m, 기본 0.4). |
| dots | 통로를 따라 엇갈려 놓은 어두운 돌 한 장짜리 무늬의 색. |
| chequer | 벽 앞 두 줄로 번갈아 놓은 돌의 색. |
| spots | 안전문 쪽 천장의 둥근 등 |
| trail, trailTone, trailWidth | 승강장을 따라 이어진 유도 블록. 값은 승강장 가운데에서 떨어진 거리(m)이고, 벽 승강장에서는 벽 쪽이 양수이다. 색을 적으면 노란 블록 대신 그 색의 돌이다. trailWidth는 돌 띠의 폭(기본 0.3 m)이다. 거리와 폭은 사진에서 추정했다. |
| bow | 굴 모양 승강장의 벽이 안쪽으로 휘기 시작하는 높이(m). 합정·한강진·고려대는 1.2이며 사진 추정이다. 역명 띠와 명판도 벽과 함께 휜다. 값이 없으면 2.1 m까지 곧다. |
| domes | 솟은 천장 가운데를 따라 놓인 작은 둥근 등([동묘앞](https://commons.wikimedia.org/wiki/File:636_Dongmyo_Platform.JPG)). 간격 5.6 m는 추정이다. |
| vents | 등 줄 사이의 둥근 환기구([강일](https://commons.wikimedia.org/wiki/File:20210408_%EA%B0%95%EC%9D%BC%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg)). 간격 8.4 m는 추정이다. |
| heart | 가운데 기둥 둘레를 따라 놓은 다른 색 돌의 폭(m)과 색. 화곡의 갈색 돌 구역이며 폭은 사진에서 추정했다. |
| kerb | 안전문과 경고 띠 사이 가장자리 돌의 색. 상일동은 부채꼴 돌 바깥이 밝은 회색 돌이다. |

5·6호선 천장은 0.6×1.2 m 판과 줄눈 무늬로 덮고, 다른 노선은 줄눈을 따로 그린다. 사진에서 판 크기는 역마다 다르지만 공용 무늬 하나를 쓴다. 등 아래 바닥에는 희미한 반사 줄을 그린다. 5·6호선에서는 버티고개의 큰 아치만 줄눈을 따로 그린다.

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
| K5 | 529 | 공덕 | 어두운 바닥 띠. 가로 띠가 기둥마다 하나씩 지남. 폭 0.22 m는 추정. 기둥 간격이 앱에서 6.2 m라 띠 간격도 실제(문 간격과 거의 같음)보다 넓음 | [1](https://commons.wikimedia.org/wiki/File:529gongdeok.jpg), 원장 3759, 28019, 25683, 4198 |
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

`pierShape`는 `round`(둥근 기둥)와 `wall`(기둥 대신 이어진 벽)을 받는다. `roundel`을 켜면 기둥 두 개마다 둥근 역명판을 단다. 두 값은 2호선에서 쓰며 근거는 [2호선 지하 승강장 문서](seoul-line2-underground.md)에 있다.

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

## 가운데 벽이 있는 섬식 승강장

신금호 승강장은 사진마다 한쪽이 안전문, 다른 쪽이 벽이다. 벽에 붙은 역명판의 다음 역 화살표가 [행당 방면](https://blog.hamatokotan.com/station/kr/singeumho/)과 [청구 방면](https://commons.wikimedia.org/wiki/File:Q498121_Singeumho_A01.jpg)에서 모두 오른쪽을 가리킨다. 우측통행에서 벽을 보고 섰을 때 열차가 오른쪽으로 떠나려면 벽이 두 선로 사이에 있어야 한다. 상대식인 역촌, 안암, 망원의 벽 역명판은 모두 왼쪽을 가리킨다. 그래서 신금호를 가운데가 벽으로 나뉜 섬식으로 두었다(`core`, `src/scene/stations/centre-wall.ts`).

벽 아래 1.1 m는 석재, 위는 회색 금속판이고 보라색 역명판이 약 19 m마다 붙는다. 기둥은 없다. 벽 두께 1.8 m와 승강장 폭 3.4 m는 모형 섬의 폭 8.6 m에 맞춘 값이며 실측이 아니다.

광흥창은 두 굴에 승강장이 하나씩 들어 있다. [승강장 사진](https://commons.wikimedia.org/wiki/File:SMRT_Seoul_Subway_Line_6_Gwangheungchang_Station.jpg)에서 벽이 머리 위로 휘어 천장이 되고, [다른 사진](https://blog.hamatokotan.com/station/kr/gwangheungchang/)에는 벽이 끝나는 자리의 굽은 단면이 보인다. 벽 역명판 화살표도 [오른쪽](https://commons.wikimedia.org/wiki/File:Seoul-metro-624-Gwangheungchang-station-sign-20191022-073806.jpg)이다. 같은 모듈의 `coreShape: "bore"`로 만들었다.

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
| 8호선 복정 | 0.6 m 회색 돌 사이로 갈색 줄이 폭 방향 여섯 장, 길이 방향 네 장마다 지나고 만나는 칸은 검다. 돌 크기는 기둥 지름에 견준 추정이다. 붉은 기둥에는 밝은 이음 줄이 있고 노란 띠는 하나 걸러 있다. | [1](https://commons.wikimedia.org/wiki/File:820_Bokjeong_Platform.JPG) [2](https://commons.wikimedia.org/wiki/File:20250713_8%ED%98%B8%EC%84%A0_%EB%B3%B5%EC%A0%95%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 7호선 까치울, 산곡, 석남 | 밝은 바닥을 가로지르는 검은 돌 띠. 까치울 기둥은 세로 타일을 붙인 원기둥이다. | [까치울](https://commons.wikimedia.org/wiki/File:Kkachiul_station_platform_20121030_1452.jpg) [산곡](https://m.blog.naver.com/qkrtmdwns0x/222787059768) [석남](https://commons.wikimedia.org/wiki/File:20210522_7%ED%98%B8%EC%84%A0_%EC%84%9D%EB%82%A8%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 8호선 구리 | 바닥을 가로지르는 회색 돌 띠 | [1](https://commons.wikimedia.org/wiki/File:20240810_8%ED%98%B8%EC%84%A0_%EA%B5%AC%EB%A6%AC%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 7호선 하계 | 기둥 사이가 얕게 솟은 원통 천장 | [1](https://m.blog.naver.com/qkrtmdwns0x/222750273408) |
| 8호선 잠실 | 승강장을 가로지르는 보마다 등이 붙고, 보 사이에는 낮은 아치 판이 걸린다. 보 간격 2.8 m와 아치 높이는 추정이다. | [1](https://commons.wikimedia.org/wiki/File:20250708_8%ED%98%B8%EC%84%A0_%EC%9E%A0%EC%8B%A4%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) [2](https://commons.wikimedia.org/wiki/File:Jamsil_Station_20241102_006.jpg) |
| 7호선 숭실대입구 | 푸른 타일을 붙인 원기둥 | [1](https://commons.wikimedia.org/wiki/File:20200905_%EC%88%AD%EC%8B%A4%EB%8C%80%EC%9E%85%EA%B5%AC%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 8호선 장지 | 청록 타일을 붙인 원기둥 | [1](https://commons.wikimedia.org/wiki/File:Q75348_jangji_A02.jpg) |
| 7호선 중계 | 분홍 돌바닥에 한 줄로 이어지고 8.4 m마다 가로지르는 흰 돌 띠 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-714-Junggye-station-platform-20181122-141446.jpg) |
| 7호선 철산 | 승강장을 가로지르는 회갈색 돌 띠 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-747-Cheolsan-station-platform-20191023-161824.jpg) |
| 8호선 강동구청 | 두 줄씩 만나는 갈색 돌 띠와 만나는 자리의 검은 돌, 천장 아래 상자 모양 보 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-812-Gangdong-gu-office-station-platform-20181125-124856.jpg) [2](https://m.blog.naver.com/simbumgi0723/221812490942) |
| 8호선 장지 | 계단 앞 9 m에 통로 쪽으로 깔린 회색 판과 검은 가로 띠. 폭 1.6 m와 띠 간격 1.5 m는 추정 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-819-Jangji-station-platform-20181124-155732.jpg) |
| 7호선 면목 | 회색 가로 돌 띠와 선로 사이의 옅은 녹색 기둥 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-721-Myeonmok-station-platform-20181123-091204.jpg) |
| 7호선 숭실대입구 | 회색 가로 돌 띠 | [1](https://commons.wikimedia.org/wiki/File:20200905_%EC%88%AD%EC%8B%A4%EB%8C%80%EC%9E%85%EA%B5%AC%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 7호선 보라매 | 길이 방향 한 줄과 가로 방향의 푸른 회색 돌 띠 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-742-Boramae-station-platform-20191023-150948.jpg) |
| 7호선 가산디지털단지 | 네 장씩 놓인 검은 돌. 벽 쪽 네모 기둥은 한 면에 한 장씩 쌓은 밝은 석재 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-746-Gasan-digital-complex-station-platform-20191023-180722.jpg) |
| 7호선 온수 | 갈색 가로 돌 띠 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-750-Onsu-station-platform-3-4-20191023-171838.jpg) |
| 8호선 다산 | 짙은 회색 가로 돌 띠 | [1](https://commons.wikimedia.org/wiki/File:Dasan_station_platform.jpg) |
| 8호선 암사 | 갈색 가로 돌 띠 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-810-Amsa-station-platform-20180914-133624.jpg) |
| 8호선 몽촌토성 | 밝은 바닥 위의 검은 돌 격자 | [1](https://m.blog.naver.com/simbumgi0723/221812490094) |

선로 사이 기둥은 안전문 설치 전 사진과 선로 사진에서 모양과 색을 읽었다. [먹골](https://commons.wikimedia.org/wiki/File:Mokgols03.jpg)은 회색에 아래쪽 청록, [중화](https://commons.wikimedia.org/wiki/File:Jghwst02.jpg)는 흰색, [상봉](https://commons.wikimedia.org/wiki/File:Sabost02.jpg)은 회색에 아래쪽 갈색, [중곡](https://commons.wikimedia.org/wiki/File:Junggokst02.jpg)은 회분홍, [어린이대공원](https://commons.wikimedia.org/wiki/File:Chgrpkst02.jpg)은 모래색, [학동](https://commons.wikimedia.org/wiki/File:Hak-dong_Station_731_3.jpg)은 황토색, [반포](https://commons.wikimedia.org/wiki/File:Banpost02.jpg)는 청록, [장승배기](https://commons.wikimedia.org/wiki/File:Seoul_subway_740_Jangseungbaegi_station_platform.jpg)는 콘크리트, [대림](https://commons.wikimedia.org/wiki/File:744_%EB%8C%80%EB%A6%BC_%EC%84%A0%EB%A1%9C.jpg)은 회분홍 각기둥이다. [용마산](https://commons.wikimedia.org/wiki/File:723%EC%9A%A9%EB%A7%88%EC%82%B0%EC%97%AD03.JPG)은 금속판을 두른 둥근 기둥이고 [이수](https://commons.wikimedia.org/wiki/File:736_%EC%9D%B4%EC%88%98_%EC%84%A0%EB%A1%9C.jpg)는 미색 둥근 기둥이다.

강남구청·논현·고속터미널의 석재는 0.6×0.3 m 판마다 결의 방향이 다르게 그린다. 판 크기와 결은 사진 추정이다.

7·8호선 천장의 색은 조명이 켜진 사진에서 읽었다. 장면의 조명은 아래를 비추므로 같은 색을 넣어도 화면에서는 약 1/5 밝기가 된다. 그래서 이 두 노선의 천장은 자료 색에 2.4를 곱해 그린다.

석재 한 장 0.6 m, 격자 간격 2.4 m는 사진 추정이다. 띠의 간격 8.4 m와 강동구청 보의 간격 5.6 m도 추정이며 실제 시작 자리는 맞추지 못했다. 공덕(529)의 띠만 기둥 자리에 맞춘다. 잠실(814)의 두 줄씩 놓인 띠는 사진 세 장(26292, 27550, 28646)에서 문 간격을 자로 쟀고, 문 앞 자리에는 맞추지 못했다. 나머지 지하역은 평천장으로 두었으며 역마다 높이를 읽지는 않았다. 동구릉은 격자나 루버 천장이라 이 평천장을 쓰지 않는다.

## 7·8호선 승강장 폭과 기둥 줄

사진 한 장에서 안전문 밑선과 벽 밑선, 기둥 밑동의 기울기를 읽고 눈높이를 1.55 m로 두어 셈했다. 도면이나 실측이 아니며 0.5 m 넘게 틀릴 수 있다. 계단 옆에서만 넓어지는 역도 전체를 한 폭으로 그린다.

- 기둥 줄이 승강장을 따라 이어지는 역: 태릉입구, 고속터미널, 부평구청, 천호, 잠실, 석촌, 송파, 가락시장
- 넓게 고친 역(약 6 m 이상): 공릉, 태릉입구, 먹골, 중화, 사가정, 군자, 강남구청, 고속터미널, 삼산체육관, 굴포천, 다산, 동구릉, 장자호수공원, 암사역사공원, 천호, 잠실, 석촌, 가락시장, 남한산성입구, 수진, 모란
- 좁게 고친 역(약 4.6 m 이하): 상봉, 면목, 용마산, 어린이대공원, 반포, 강동구청

광명사거리는 석남 방면이 벽을 낀 한쪽 승강장이고 장암 방면은 뒤에 선로가 하나 더 있는 섬이다([1](https://commons.wikimedia.org/wiki/File:748gwangmyeong2.jpg)). 수락산, 청담, 온수는 가운데 선로를 둔 섬 두 개다. 네 역 모두 선로 셋으로 그린다. 광명사거리의 바깥 선로 벽은 위쪽이 선로로 휘어 들어오는 하늘색 세로 판이다([1](https://commons.wikimedia.org/wiki/File:748gwangmyeong2.jpg)).

넓은 역은 계단도 넓다. 사진에서 약 3 m인 역이 많아 기둥 줄과 벽 사이에 들어가는 만큼 최대 2.9 m로 그린다.

5·6호선 천장 색은 켜진 등 아래에서 찍은 사진의 값이다. 약수(2장), 화랑대, 석계, 고덕 사진에서 천장은 벽 밝기의 0.40~0.64배(중앙값 0.41)였고 화면은 약 0.3배여서, 색을 역별 자료에서 읽는 천장만 1.5배 밝게 했다. 95개 역의 사진과 화면을 견주면 천장 밝기의 중앙값은 120과 118로 비슷하지만, 빨강과 파랑의 차이는 사진 14, 화면 32였다. 그래서 색기를 5분의 3 뺐다. 사진마다 노출과 색온도가 달라 역 하나하나의 색을 잰 값은 아니다. 여의나루의 옅은 녹색, 충정로의 연두색, 하남검단산과 상일동의 흰 회색은 따로 고쳤다. 상일동은 사진 한 장, 나머지는 여러 장에서 보았다.

까치산은 연두빛이 도는 흰 타일 벽에 폭 0.55 m쯤의 갈색 돌기둥이 끼어 있고 그 위에서 천장이 솟는다. 사진 넉 장에서 보았고 돌기둥 간격 4.7 m는 추정이다.

영등포시장과 아차산은 승강장 안쪽 등이 끊어지지 않고 이어진다(`lampLine`). 아차산의 등은 벽 바로 위로 지나간다(`lampAt`, 벽에서 0.6 m로 추정). 양평과 행당은 짧은 등의 간격이 좁고(`lampPitch`), 거여의 짧은 등은 선로에 직각이다.

- 계단은 사진처럼 승강장 쪽이 트이고 난간만 있다. 상대식에서는 벽에 붙는다. 섬식의 계단도 같은 모양으로 그렸으나 옆이 트인 사진은 [부천종합운동장](https://commons.wikimedia.org/wiki/Category:Bucheon_Stadium_station)에서만 보았다.
- 고속터미널, 부천종합운동장, 신중동, 부천시청, 삼산체육관, 굴포천, 산곡은 계단 옆에 에스컬레이터가 있다(`lift`). 폭 1.3 m와 대수는 추정이다.
- 다산은 천장 가운데에 끝까지 이어진 조명 골이 있고 벽 위에도 빛 줄이 있다(`lamps: strip`). 삼산체육관([1](https://commons.wikimedia.org/wiki/File:20241003_%EC%82%BC%EC%82%B0%EC%B2%B4%EC%9C%A1%EA%B4%80%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [2](https://m.blog.naver.com/gtree5115/224436008200))과 굴포천([1](https://m.blog.naver.com/gtree5115/224030537808))은 넓은 구간의 천장에 옆면이 비스듬한 우물 모양 골이 길게 있고(`well`: 승강장 끝에서 잰 앞뒤 거리) 계단에서 끊긴다. 등은 그 양쪽 낮은 천장에 있다. 벽 아래는 점박이 석재다. 골의 깊이 0.42 m와 너비 2.7 m, 삼산체육관의 벽이 나오는 자리는 추정이다. 다산 사진은 한 구간뿐이라 조명 골의 길이도 추정이다.
- 다산([1](https://commons.wikimedia.org/wiki/File:Dasan_station_platform.jpg), [2](https://m.blog.naver.com/qkrtmdwns0x/223549812739))은 천장 가운데가 한 단 높고 그 턱이 밝으며 조명 골이 그 안에 있다(`well`). 다산, 동구릉([1](https://mediahub.seoul.go.kr/archives/2011952), [2](https://m.blog.naver.com/qkrtmdwns0x/223545492586)), 구리([1](https://commons.wikimedia.org/wiki/File:20240810_8%ED%98%B8%EC%84%A0_%EA%B5%AC%EB%A6%AC%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [2](https://m.blog.naver.com/qkrtmdwns0x/223543828478))는 역명 띠 위에 둥근 매입등이 한 줄로 있고, 장자호수공원([1](https://commons.wikimedia.org/wiki/File:Jangja_Lake_Park_station_platform.jpg), [2](https://m.blog.naver.com/qkrtmdwns0x/223543796251))은 그 줄도 없이 네모등만 있다. 네 역 모두 천장에 둥근 환기구가 있다. 별내([1](https://m.blog.naver.com/digmon2001/223615555863))는 문 쪽 줄등 말고도 긴 등이 두 줄이다. 매입등 간격 1.4 m와 다산의 단 높이 0.42 m는 추정이다.
- 상도([1](https://commons.wikimedia.org/wiki/File:Seoul-metro-739-Sangdo-station-platform-20191023-142210.jpg), [2](https://commons.wikimedia.org/wiki/File:20260811_%EC%83%81%EB%8F%84%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg))도 계단 구역만 넓고 벽이 앞으로 나온다. 넓은 곳은 7.2 m, 좁은 곳은 4.2 m로 쟀고 넓은 곳의 등은 두 줄이다. 신대방삼거리([1](https://commons.wikimedia.org/wiki/File:Seoul-metro-741-Sindaebangsamgeori-station-platform-20191023-144654.jpg))는 폭이 6.6 m쯤이고 등이 두 줄이며, 계단 자리에 에스컬레이터 두 대만 있고 그 모서리에 노란 타일을 붙인 네모 기둥이 있다. 천왕([1](https://commons.wikimedia.org/wiki/File:Seoul-metro-749-Cheonwang-station-platform-20191023-165832.jpg))은 계단 옆을 따라 네모 타일 기둥이 이어진다. 기둥 수는 추정이다. 이수([1](https://commons.wikimedia.org/wiki/File:20250721_7%ED%98%B8%EC%84%A0_%EC%9D%B4%EC%88%98%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg))의 기둥은 흰 판을 두른 지름 1.5 m쯤의 원기둥이다. 사진 한 장의 소실점으로 잰 폭이라 0.4 m쯤 틀릴 수 있다.
- 7호선 좁은 구간의 등도 사진에서 쟀다. 벽에서 떨어진 거리는 용마산([1](https://commons.wikimedia.org/wiki/File:Yongmasan_Platform_Review.jpg)) 0.35 m, 남성([1](https://commons.wikimedia.org/wiki/File:20230322_%EB%82%A8%EC%84%B1%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg)) 0.4 m, 숭실대입구([1](https://commons.wikimedia.org/wiki/File:Seoul-metro-738-Soongsil-university-station-platform-20191023-133238.jpg)) 0.55 m, 내방([1](https://commons.wikimedia.org/wiki/File:Seoul-metro-735-Naebang-station-platform-20191022-163224.jpg)) 1.15 m, 남구로([1](https://commons.wikimedia.org/wiki/File:Seoul-metro-745-Namguro-station-platform-20191023-161118.jpg)) 1.2 m, 철산([1](https://commons.wikimedia.org/wiki/File:Seoul-metro-747-Cheolsan-station-platform-20191023-161824.jpg)) 1.5 m, 어린이대공원([1](https://commons.wikimedia.org/wiki/File:Seoul-metro-726-Childrens-grand-park-station-platform-20181123-101942.jpg)) 1.8 m, 굴포천([1](https://commons.wikimedia.org/wiki/File:Gulpocheon-20121030-1.jpg)) 1.9 m이다. 8호선 문정([1](https://commons.wikimedia.org/wiki/File:20250713_%EB%AC%B8%EC%A0%95%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg))은 1 m이다. 용마산은 넓은 곳의 등만 승강장을 가로지르고([1](https://commons.wikimedia.org/wiki/File:Seoul-metro-723-Yongmasan-station-platform-20181123-094014.jpg)) 좁은 곳은 나란하다. 용마산·어린이대공원·이수의 가로등은 두 개를 이은 2.5 m쯤이다.
- 벽 쪽에 선 유리 승강기 통(`platform-lift.json`)은 논현([1](https://commons.wikimedia.org/wiki/File:Nnhnst03.jpg)), 신풍([1](https://m.blog.naver.com/digmon2001/220938739731)), 석남([1](https://mediahub.seoul.go.kr/archives/2001969)), 동구릉([1](https://mediahub.seoul.go.kr/archives/2011952))에 있다. 유리 색, 논현의 흰 옆판, 앞쪽 두 짝 문은 사진을 따랐다. 승강장에서 선 자리, 통의 크기, 문이 계단을 향하는 것은 추정이다. 나머지 지하 상대식 승강장에는 대합실과 같은 승강기를 벽에 하나씩 둔다(`station.rs`의 `wall_lifts`). 석남(21113), 동구릉(18678), 신풍(7249), 초지(6753)처럼 초록 유리 통이 벽에 붙은 모양이다. 승강장이 넓으면 1.5 m까지 내밀고, 좁으면 넣지 않는다. 자리는 의자, 이름판, 계단이 없는 벽을 가운데에서 18~50 m 사이에서 찾은 추정이다. 기운 벽에는 없다. 지하 섬식 승강장에는 가운데에 유리 통을 하나 둔다. 문이 승강장 길이 쪽을 보는 모양은 동작 4호선(#26232)에서 보았고, 크기 2.2 × 2.1 m, 역마다의 자리와 유리 색은 추정이다. 양옆에 2 m가 남지 않는 좁은 섬과 두 방향이 층으로 겹친 역에는 두지 않는다.
- 8호선에서 벽이 나온 좁은 구간의 등 줄은 벽에 가깝다. 송파([1](https://commons.wikimedia.org/wiki/File:Seoul-metro-816-Songpa-station-platform-20181125-113554.jpg))와 암사([1](https://commons.wikimedia.org/wiki/File:Seoul-metro-810-Amsa-station-platform-20180914-133624.jpg))는 0.9 m, 단대오거리([1](https://commons.wikimedia.org/wiki/File:Seoul-metro-823-Dandaeogeori-station-platform-20181124-134354.jpg))와 신흥([1](https://commons.wikimedia.org/wiki/File:Seoul-metro-824-Sinheung-station-platform-20181124-142334.jpg))은 0.3 m쯤 떨어져 있다. 사진의 소실점으로 잰 값이다. 모란([1](https://commons.wikimedia.org/wiki/File:Moran_Station_4.JPG))은 계단 옆 기둥만 네모이고 작은 타일을 붙였다. 천호([1](https://commons.wikimedia.org/wiki/File:811_Cheonho_Platform_for_Amsa.JPG))의 원기둥은 지름을 1.2 m로 했다.
- 중곡 바닥에는 회청색 돌이 띄엄띄엄 놓인다(`bars`). 간격은 추정이다.
- 신중동과 부천시청은 섬식이고 두 방향 모두 왼쪽 문이다. 문을 보고 서면 띠의 화살표가 왼쪽(부천시청의 상동 방면)이고, 문 맞은편 벽의 역명판은 오른쪽을 가리킨다([1](https://commons.wikimedia.org/wiki/File:Sin-jungdong_Station3.JPG), [2](https://commons.wikimedia.org/wiki/File:Line_7_Bucheon_City_Hall_Station.jpg), [3](https://m.blog.naver.com/qkrtmdwns0x/222971672330)). 두 굴이 멀리 떨어진 역이라([터널](seoul-line7-tunnels.md)) 섬 가운데를 방이 막고, 그 양쪽 벽에 역명판과 의자가 있다. 계단 자리에서만 두 쪽이 트이고 판을 두른 원기둥이 선다(`apart`: 문에서 벽까지). 신중동 벽에는 갈색 석재 세로 띠가 있다. 실제 섬은 훨씬 넓으며, 벽까지의 4 m와 4.4 m, 트인 자리의 길이 35 m, 띠 간격은 추정이다.
- 승강장 사진에 기둥이 보이지 않는 역은 기둥을 세우지 않는다(`posts: none`): 내방, 장승배기, 신대방삼거리, 남구로, 상동, 산곡, 산성. 장승배기와 신대방삼거리는 한쪽 끝 사진만 있어 추정이다.
- 1996~2000년에 연 구간의 평천장 역은 안전문 위에서 천장이 둥글게 휘어 내려오고 그 안쪽 끝을 형광등 줄이 따라간다(`eave`). 강남구청, 논현, 숭실대입구, 상도, 신풍, 남구로, 철산, 광명사거리, 문정, 장지 사진에서 보았고 나머지는 같은 모양으로 추정했다. 휜 부분의 폭 약 0.8 m도 추정이다.
- 그 휜 부분은 역에 따라 천장색 판이거나 광택 있는 금속이다. 금속은 사진으로 확인한 역에만 넣었다(`eaveSteel`): 태릉입구, 먹골, 면목, 용마산, 어린이대공원, 이수, 신대방삼거리, 대림, 남구로, 광명사거리, 천왕, 온수, 암사, 천호, 몽촌토성, 석촌, 송파, 가락시장, 문정, 복정, 남한산성입구, 신흥, 수진, 모란. 금속의 이음 간격 2.8 m는 추정이다.
- 회색 안전문 머리판(7호선 논현~온수, 8호선 암사~모란)에는 노선색 줄이 없고 아래쪽에 골이 진 알루미늄 띠가 이어진다. 역 이름은 흰 글자로 바로 적고 번호를 이름 옆에, 한자와 일본어를 어두운 판 위에 둔다. 신대방삼거리, 이수, 문정 사진을 따랐고 나머지 역은 같은 모양으로 추정했다. 띠의 높이 13 cm와 골 일곱 줄은 추정이다.
- 학동, 신풍, 남구로, 문정, 복정의 천장은 폭 0.6 m, 길이 2.8 m쯤 되는 판이 승강장 방향으로 놓인다(`plank`). 치수는 추정이다.
- 복정은 섬 가운데에서 모란 쪽으로 [수인분당선 환승 계단](https://commons.wikimedia.org/wiki/File:20211113_8%ED%98%B8%EC%84%A0-%EC%88%98%EC%9D%B8%EB%B6%84%EB%8B%B9%EC%84%A0_%ED%99%98%EC%8A%B9%EA%B3%84%EB%8B%A8.jpg)이 내려간다. 흰 타일 벽, 천장까지 닿는 끝벽, 난간, 둘레의 흰 네모 기둥, 네 칸짜리 갈아타는 곳 안내판은 사진을 따랐다. 계단의 자리, 26단, 폭 2.2 m는 추정이다. 아래 환승 통로와 수인분당선 승강장은 이어 만들지 않았다(`stations/transfer-stairs.ts`).
- 천호의 암사 방면 승강장은 암사 쪽 끝에서 넓은 홀로 트인다. 흰 판을 두른 굵은 네모 기둥이 두 줄로 서고 안쪽 벽 앞에서 5호선으로 계단이 내려간다([모란 쪽을 본 사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-811-Cheonho-station-platform-20180914-133038.jpg), [2026년 답사](https://m.blog.naver.com/vividgreen3/224438220650)). 어느 쪽 끝인지는 5호선이 역 가운데에서 암사 쪽으로 58 m 떨어진 곳을 가로지르는 것으로 정했다. 홀의 길이 28 m와 깊이 15 m, 기둥 폭 1.9 m와 간격 9.5 m, 계단의 자리와 방향은 추정이다(`stations/wide-hall.ts`).
- 석남은 벽이 뒤로 기울었고([1](https://m.blog.naver.com/digmon2001/222383744710) [2](https://mediahub.seoul.go.kr/archives/2001969)) 계단은 벽 쪽, 에스컬레이터 두 대는 승강장 쪽에 있다(`"lift":"pair"`). 벽이 기운 깊이 0.7 m, 승강장 폭 7.6 m, 점자길 자리는 사진 한두 장으로 어림했다. 종착역 안내판과 벽에 세운 짙은 광고판은 없다.
- 부평구청은 벽과 계단 사이에 초록 유리 에스컬레이터가 있다([1](https://m.blog.naver.com/gtree5115/224486756249) [2](https://m.blog.naver.com/digmon2001/222381841330)). 폭은 5.8 m로 적었던 것을 기둥 뒤 벽까지 다시 어림해 6.6 m로 고쳤다.
- 건대입구의 석남 방면 승강장에는 벽 쪽에 [유리 난간을 두른 내려가는 계단](https://commons.wikimedia.org/wiki/File:727_KonUniv_Platform_for_Onsu.JPG)이 있다. 사진에서 난간으로 막힌 끝이 앞쪽이어서 석남 쪽으로 내려간다고 보았다. 역 가운데에서 45 m라는 자리와 폭 2.4 m는 추정이다.
- 7·8호선 지하역의 계단 아래는 벽과 같은 마감으로 막는다. 옆면은 [석촌](https://commons.wikimedia.org/wiki/File:Songpasta03.jpg), 문이 달린 뒷벽은 태릉입구([1](https://commons.wikimedia.org/wiki/File:Taerungsta03.jpg), [2](https://m.blog.naver.com/gtree5115/224523539701))를 보고 다른 역에도 같은 모양을 썼다. 문의 자리와 크기는 추정이다(`stations/stair-walls.ts`).
- 강남구청, 논현, 상도, 신풍, 대림, 철산, 장지, 단대오거리는 계단 발치에 기둥 하나를 둔다(`posts: foot`).
- 신풍([1](https://m.blog.naver.com/digmon2001/220938739731))과 논현([1](https://commons.wikimedia.org/wiki/File:20250721_7%ED%98%B8%EC%84%A0_%EB%85%BC%ED%98%84%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg))은 각기둥과 같은 줄에 원기둥이 네 개 넘게 이어진다. 여섯 개와 넓은 구간의 끝 36 m는 사진 추정이다. 논현은 소실점으로 다시 재어 폭을 9.4 m, 벽이 나온 곳의 폭을 5.3 m, 기둥 지름을 1.24 m로 고쳤다. 가로 등은 통로에 나란히 놓이고([1](https://commons.wikimedia.org/wiki/File:Seoul-metro-732-Nonhyeon-station-platform-20181123-123518.jpg)) 간격 4.5 m는 추정이다. 단대오거리([1](https://m.blog.naver.com/gtree5115/224275187240))는 초록 타일 원기둥 하나가 계단 앞에 서 있고 거리 3.4 m는 추정이다.
- 산성은 굴로 판 승강장이라 역명판 위부터 벽이 안쪽으로 휘어 천장으로 이어진다(`lean` 1.75, [1](https://commons.wikimedia.org/wiki/File:Sanseong_Stn._platform.jpg), [2](https://commons.wikimedia.org/wiki/File:Seoul-metro-821-Sanseong-station-platform-20181124-125726.jpg)). 천장 등 줄이 곡면이 끝나는 자리에 있고 벽에서 1.7 m쯤 떨어져 보여 폭을 1.75 m로 잡았다. 사진 추정이다.
- 장지는 계단이 벽에서 각기둥까지 꽉 차고, 계단 앞 벽 쪽 천장만 둥글게 솟아 매입등이 두 줄로 박혀 있다. 계단을 지나면 각기둥과 같은 줄에 벽과 같은 청록 타일 원기둥이 이어진다([1](https://commons.wikimedia.org/wiki/File:Seoul-metro-819-Jangji-station-platform-20181124-155732.jpg)). 둥근 천장의 길이 12 m와 솟음 0.62 m, 원기둥 세 개, 폭 5.8 m와 4.4 m는 사진 추정이다.
- 가락시장의 모란 방면 벽에는 역명판 오른쪽에 [주황색 3호선 갈아타는 곳 판](https://m.blog.naver.com/gtree5115/223511112473)이 붙는다. 분홍 띠 바로 위이며 역명판 그림에 함께 넣었다.
- 광명사거리는 장암 방면 섬에만 흰 타일 원기둥과 초록 곡면 역명판이 있고 석남 방면에는 기둥이 없다(`facing`).
- 송파, 학동, 숭실대입구, 신풍, 암사, 몽촌토성, 문정은 계단 옆에서 기둥 줄 뒤까지 넓고 계단을 지나면 벽이 앞으로 나와 승강장이 좁아진다(`jut`). 나온 벽의 자리와 길이는 추정이다.
- 중곡, 내방, 남성, 장승배기, 남구로, 가산디지털단지, 철산, 광명사거리, 굴포천, 구리, 단대오거리, 신흥도 계단을 지나면 좁아진다. 좁은 곳의 폭은 사진에서 소실점과 바닥선의 기울기로 쟀다. 카메라 높이는 벽 띠의 가운데가 1.93 m라고 두고 역으로 구했다. 구리 3.2 m, 신흥 3.7 m, 중곡·남구로 3.9 m, 장승배기·굴포천 4.1 m, 가산디지털단지·단대오거리 4.2 m, 내방·남성·철산 4.6 m, 광명사거리 5.1 m이며 0.4 m쯤 틀릴 수 있다. 계단 둘레의 폭 7 m는 학동과 같게 둔 추정이다.
- 같은 방법으로 대림은 폭 7.6 m, 천왕은 6.4 m에 계단 폭 2.9 m, 남한산성입구는 폭 7.4 m에 기둥 거리 3.5 m, 암사의 좁은 곳은 3.8 m로 고쳤다. 부평구청의 붉은 원기둥은 지름이 1.2 m쯤이고 문에서 3.7 m 떨어져 있으며 머리와 밑이 은색이다.
- 석촌([1](https://commons.wikimedia.org/wiki/File:Seoul-metro-815-Seokchon-station-platform-20181125-115304.jpg)), 가락시장([1](https://commons.wikimedia.org/wiki/File:SMRT-Line_8-Garak_Market_Stn-Platform.JPG) [2](https://m.blog.naver.com/gtree5115/223511112473)), 몽촌토성([1](https://commons.wikimedia.org/wiki/File:813_Mongchontoseong_Platform_for_Amsa.JPG) [2](https://commons.wikimedia.org/wiki/File:Seoul-metro-813-Mongchontoseong-station-platform-20181125-123038.jpg))은 평천장 아래로 가로보가 내려오고 보 밑에 형광등이 가로로 붙는다(`girderWide`, `girderDrop`, `girderAt`). 석촌과 가락시장은 기둥 줄 위에 세로보가 지나간다. 몽촌토성은 통로 위 세로보에 짧은 등이 달리고 가로보는 거기서 벽까지만 있다(`spineLamps`). 보의 높이 0.20~0.26 m와 간격(석촌 2.8 m, 나머지 4.2 m)은 사진 추정이다.
- 광명사거리 석남 방면([1](https://commons.wikimedia.org/wiki/File:Seoul-metro-748-Gwangmyeongsageori-station-platform-20191023-163306.jpg) [2](https://blog.hamatokotan.com/station/kr/gwangmyeongsageori/))은 천장 가운데에 등이 없고 벽 바로 위에 끊기지 않는 등 줄이 있다. 벽이 앞으로 나온 곳에서는 등 줄도 벽을 따라간다. 수진([1](https://commons.wikimedia.org/wiki/File:Seoul-metro-825-Sujin-station-platform-20181124-143344.jpg))과 남한산성입구([1](https://commons.wikimedia.org/wiki/File:Seoul-metro-822-Namhansanseong-station-platform-20181124-132444.jpg))는 기둥 줄에서 약 0.7 m 안쪽에만 등 줄이 있고 통로 위에는 없다(`lampAt`). 모란([1](https://commons.wikimedia.org/wiki/File:Seoul-metro-826-Moran-station-platform-20181124-145308.jpg))의 등은 선로에 직각이다.
- 장승배기([1](https://commons.wikimedia.org/wiki/File:20210604_%EC%9E%A5%EC%8A%B9%EB%B0%B0%EA%B8%B0%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg))는 흰 판 벽의 위쪽이 둥글게 천장으로 이어지고(`cuff`, 반지름 0.7 m 추정) 계단을 지난 좁은 곳의 등 줄이 벽 쪽에 있다. 신풍([1](https://commons.wikimedia.org/wiki/File:Seoul-metro-743-Sinpung-station-platform-20191023-151652.jpg))은 좁은 곳에서도 등이 두 줄이다(`narrowAt`, 벽에서 잰 거리).
- 가산디지털단지는 평천장([1](https://commons.wikimedia.org/wiki/File:Seoul-metro-746-Gasan-digital-complex-station-platform-20191023-180722.jpg))과 둥근 천장([1](https://commons.wikimedia.org/wiki/File:20260212_7%ED%98%B8%EC%84%A0_%EA%B0%80%EC%82%B0%EB%94%94%EC%A7%80%ED%84%B8%EB%8B%A8%EC%A7%80%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg))이 이어진다. 둥근 천장은 문 위의 평평한 단과 벽 사이만 덮고, 평천장과 만나는 끝은 반달 모양 판으로 막힌다(`crest`). 등 줄은 꼭대기를 따라 끊기지 않고 문 위에는 둥근 등이 있다. 둥근 천장을 벽이 앞으로 나온 쪽 끝에 둔 것과 높이 1.25 m는 추정이다.
- 암사역사공원([1](https://mediahub.seoul.go.kr/archives/2011952))의 천장은 검은 날개가 승강장을 가로질러 촘촘히 서고 그 사이에 긴 등이 가로로 놓인다(`fins`). 문 위에는 밝은 홈이 끝까지 이어진다. 날개 간격 0.35 m, 등 간격 2.8 m, 날개 높이 0.26 m는 사진 추정이다.
- 상봉의 천장은 2.8 m마다 넓은 가로보가 지나고 보 밑에 2.5 m짜리 형광등이 가로로 붙는다. 보 사이는 가는 살 하나로 나뉜 짙은 철망이다(`girderWide`, `grille`). 보의 폭 0.8 m는 추정이다. 면목([1](https://commons.wikimedia.org/wiki/File:Seoul-metro-721-Myeonmok-station-platform-20181123-091204.jpg))도 같은 짜임이며 보는 누런 크림색, 철망은 갈색이다.
- 노원의 팔각 돌기둥은 승강장 양 끝 쪽만 파란 띠를 둘렀고 계단 앞 기둥에는 띠가 없다(`bandFrom`). 가운데 구간 바닥에는 4호선으로 이끄는 파란 선이 문에서 2.1 m 떨어져 양쪽으로 지나간다(`trailTo`). 띠가 시작되는 40 m와 선이 끝나는 42 m는 추정이다. 천장판 이음은 두 줄씩 짙다.
- 이수는 문에서 5.6 m 안쪽에 흰 네모 기둥이 한 줄로 이어지고 그 뒤에도 바닥이 있다. 남성의 벽에는 회색 돌로 된 세로 띠가 4.7 m마다 있다. 두 간격은 사진의 비율로 잡았다.
- 남구로와 가산디지털단지의 유도길은 벽이 나온 곳에서도 이어진다(`laneOn`).
- 먹골([넓은 곳](https://commons.wikimedia.org/wiki/File:Mokgols03.jpg), [좁은 곳](https://commons.wikimedia.org/wiki/File:Mokgols02.jpg)), 중화([모서리](https://commons.wikimedia.org/wiki/File:Jghwst04.jpg), [좁은 곳](https://commons.wikimedia.org/wiki/File:Jghwst02.jpg)), 용마산([넓은 곳](https://commons.wikimedia.org/wiki/File:Seoul-metro-723-Yongmasan-station-platform-20181123-094014.jpg), [좁은 곳](https://commons.wikimedia.org/wiki/File:Yongmasan_Platform_Review.jpg)), 어린이대공원([모서리](https://commons.wikimedia.org/wiki/File:Chgrpkst02.jpg)), 반포([1](https://commons.wikimedia.org/wiki/File:Banpost02.jpg), [2](https://commons.wikimedia.org/wiki/File:Banpost04.jpg))도 계단 구역만 넓다. 폭은 사진 추정이다. 반포의 모서리는 실제로 비스듬하지만 직각으로 그린다.
- 마들([1](https://m.blog.naver.com/gtree5115/224380904636)), 노원([1](https://m.blog.naver.com/gtree5115/224364645939)), 보라매([1](https://m.blog.naver.com/gtree5115/224477776296))는 기둥이 섬 한가운데 한 줄로 서고 계단이 그 줄에 있다. 마들과 보라매는 계단 앞 양옆에 흰 타일 네모 기둥이 있고, 보라매는 계단 오른쪽에 에스컬레이터가 하나 있다([1](https://commons.wikimedia.org/wiki/File:20230322_%EB%B3%B4%EB%9D%BC%EB%A7%A4%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg)). 기둥 간격 6.2 m는 공용 모형의 값이고 계단 폭 3.5 m, 3.4 m, 2.4 m는 사진 추정이다.
- 수락산([1](https://commons.wikimedia.org/wiki/File:Seoul-metro-711-Suraksan-station-platform-20181122-131912.jpg)), 청담([1](https://commons.wikimedia.org/wiki/File:Seoul-metro-729-Cheongdam-station-platform-20181123-105504.jpg)), 온수([1](https://commons.wikimedia.org/wiki/File:20260622_7%ED%98%B8%EC%84%A0_%EC%98%A8%EC%88%98%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5_%EC%9E%A5%EC%95%94%EB%B0%A9%EB%A9%B4.jpg)), 까치울([1](https://commons.wikimedia.org/wiki/File:Kkachiul_station_platform_20121030_1452.jpg)), 부천종합운동장([1](https://commons.wikimedia.org/wiki/File:20230629_%EB%B6%80%EC%B2%9C%EC%A2%85%ED%95%A9%EC%9A%B4%EB%8F%99%EC%9E%A5_7%ED%98%B8%EC%84%A0_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg)), 춘의([1](https://m.blog.naver.com/digmon2001/220027742815)), 복정([1](https://commons.wikimedia.org/wiki/File:820_Bokjeong_Platform.JPG))도 기둥이 섬마다 가운데 한 줄이다. 까치울, 부천종합운동장, 청담은 문에서 기둥 중심까지를 사진의 소실점으로 재었고, 나머지는 기둥 바로 너머에 건너편 안전문이 보이는 것으로 판단했다. 기둥 지름은 1.24~1.5 m이다. 중계와 하계는 두 줄이 맞다.
- 7·8호선 원기둥의 굵기는 사진에서 잰 너비와 바닥~천장 높이의 비율에 모형 천장 높이 3.3 m를 곱했다. 태릉입구와 까치울은 1.5 m로 가장 굵고 남한산성입구는 0.8 m, 수진은 0.9 m로 가늘다. 실측 치수가 아니다.
- 공릉의 둥근 천장에는 통로 위와 벽 쪽에 등이 한 줄씩 있다([1](https://commons.wikimedia.org/wiki/File:Seoul-metro-716-Gongneung-station-platform-20181122-144542.jpg)).
- 부천종합운동장과 춘의는 계단 앞 양옆에 흰 네모 기둥이, 복정은 붉은 원기둥이 한 쌍 선다(`mouth`). 계단까지의 거리는 추정이다. 복정의 환승 계단 둘레에서도 기둥이 양옆으로 갈라진다.
- 까치울, 부천종합운동장, 춘의의 문 위에는 형광등 줄이 없고 매입등이 있다. 산곡([1](https://commons.wikimedia.org/wiki/File:20210522_%EC%82%B0%EA%B3%A1%EC%97%AD.jpg))과 석남([1](https://commons.wikimedia.org/wiki/File:20210522_7%ED%98%B8%EC%84%A0_%EC%84%9D%EB%82%A8%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg))은 문마다 등이 하나씩 떨어져 있다. 춘의에는 계단 양옆에 에스컬레이터가 있다.
- 몽촌토성([1](https://commons.wikimedia.org/wiki/File:Seoul-metro-813-Mongchontoseong-station-platform-20181125-123038.jpg)), 문정([1](https://commons.wikimedia.org/wiki/File:Seoul-metro-818-Munjeong-station-platform-20181124-161232.jpg)), 남한산성입구([1](https://commons.wikimedia.org/wiki/File:Seoul-metro-822-Namhansanseong-station-platform-20181124-132444.jpg)), 수진([1](https://commons.wikimedia.org/wiki/File:Seoul-metro-825-Sujin-station-platform-20181124-143344.jpg))은 계단 옆 기둥만 네모나다(`beside`). 몽촌토성은 초록, 나머지는 흰색이다. 개수는 공용 모형의 간격을 따른다.
- 5·6호선의 마장, 마곡, 행당, 방이, 거여, 월곡, 화랑대도 같은 모양으로 그린다(`jut`). 마장([사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-541-Majang-station-platform-20180915-073230.jpg))과 월곡은 벽이 물러나는 모서리가 사진에 보이고, 나머지는 벽 앞을 지난 뒤 기둥 줄이 시작되는 사진에서 추정했다. 거여 사진에서는 기둥이 적어도 열한 개 이어진다.
- 영등포구청, 천호, 오금, 목동, 광나루는 기둥 줄이 계단 옆에서 끝나지 않고 계속 이어지고 그 뒤가 넓다. 폭 6.6~7 m와 문에서 기둥까지의 거리(`row`)는 0.2 m 타일의 칸 수로 카메라 높이를 잡아 사진에서 어림했다. 좁아지는 구간이 있는지는 사진으로 알 수 없어 넓은 채로 둔다.
- 신중동, 부천시청, 상동은 문 위에 매입등이 두 줄로 있고 가로 등이 촘촘하다. 상동은 가로 등이 두 줄이다. 굴포천도 가로 등이 촘촘하다. 간격 1.4 m는 사진에서 어림했다.
- 신중동과 부천시청의 원기둥은 천장 높이의 거의 절반 폭으로 굵어 지름 1.28 m로 그린다. 신중동 기둥은 분홍 띠가 발치 가까이에 있고 천장 밑에 고리가 겹쳐 있으며 둘레 바닥이 어둡다([사진](https://commons.wikimedia.org/wiki/File:Sin-jungdong_Station3.JPG)). 노란 점자길은 벽 앞이 아니라 문과 기둥 사이에 있고(`laneSides`), 벽이 다가선 좁은 구간에는 없다. 띠 높이 0.74 m, 기둥에서 점자길까지의 거리, 끊기는 자리는 추정이다.
- 잠실 8호선 기둥은 검은 줄눈이 있는 청록 원기둥이다. 계단 옆에만 네모난 벽기둥이 있고, 거기 붙은 초록 안내 띠는 원기둥에 없다. 그래서 띠 없는 원기둥만 세운다.
- 고속터미널 7호선 기둥은 모서리를 깎은 대리석이고 둘레에 검은 돌이 깔려 있다. 남한산성입구와 수진의 타일 기둥 둘레에는 회색 돌이 있다(`pad`). 넓이 2 m는 추정이다.
- 태릉입구(분홍빛), 천호, 잠실, 석촌은 문과 기둥 사이에 옅은 점자길이 있다(`lane`, `laneGap`). 태릉입구에는 누런 점자길이 놓인 구간도 있으나 자리를 알 수 없어 그리지 않았다. 천호에는 네모난 굵은 기둥이 선 구간도 있으나 어느 쪽인지 정하지 못해 원기둥만 둔다.
- 7·8호선 기둥 밑단은 기둥이 보이는 사진 아홉 장 모두에서 0.1 m쯤으로 낮다. 따로 적지 않은 역도 0.1 m로 그린다.
- 상봉 천장은 흰 보 사이가 짙은 철망이라 판 색을 어둡게 했다. 그물눈은 그리지 않았다.
- 강남구청은 계단 발치에 네모난 대리석 기둥 하나만 있고, 통로 위에 끊기지 않는 형광등 줄이 있다(`lampLine`). 강남구청과 가산디지털단지는 문과 벽 사이, 대림은 벽 가까이에 노란 점자길이 있다. 줄의 자리는 추정이다.
- 가산디지털단지에는 벽 위가 암벽인 [옛 사진](https://commons.wikimedia.org/wiki/File:746garibong.jpg)이 있으나 2019년과 2026년 사진에는 판벽이라 지금 모습대로 판벽을 둔다.
- 공릉은 가운데에 옅은 점자길이, 남구로는 가운데에 노란 점자길이 있다. 신풍, 천왕, 산곡의 노란 점자길과 먹골, 중화([1](https://commons.wikimedia.org/wiki/File:Jghwst04.jpg)), 어린이대공원의 흰 점자길은 계단 발치에서 나와 문 앞으로 꺾인다(`laneFoot`). 청담과 보라매, 온수는 섬 양쪽 문 앞에 노란 점자길이 한 줄씩 있다(`laneSides`: 승강장 끝에서 잰 거리). 거리는 추정이다. 학동([1](https://commons.wikimedia.org/wiki/File:Hkdgst04.jpg))은 기둥 옆에, 광명사거리([1](https://blog.hamatokotan.com/station/kr/gwangmyeongsageori/))는 안전선 안쪽에 노란 점자길이 있다. 복정의 흰 점자길은 계단을 보고 기둥 줄 왼쪽에만 있다([1](https://commons.wikimedia.org/wiki/File:820_beokjeong_01.jpg)). 오른쪽 통로 사진([1](https://commons.wikimedia.org/wiki/File:820_Bokjeong_Platform.JPG))에는 보이지 않는다.
- 천왕 바닥에는 가는 갈색 띠가 4.2 m쯤마다([1](https://commons.wikimedia.org/wiki/File:Seoul-metro-749-Cheonwang-station-platform-20191023-165832.jpg)), 암사 바닥에는 갈색 띠가 0.7 m쯤 떨어진 두 줄씩([1](https://commons.wikimedia.org/wiki/File:20240810_%EC%95%94%EC%82%AC%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg)) 가로지른다. 간격은 사진 추정이다.
- 석남과 별내 승강장에 매달린 나가는 곳 판에는 갈아타는 곳과 노선 표시(인천2, 경춘), 출구 번호, 화살표를 함께 적는다(`src/scene/koreanSigns.ts`). 석남은 1·2·3·4·7·8번, 별내는 6·7번 출구다. 실제 판은 화면의 것보다 길고 계단·승강기 그림도 있지만 넣지 않았다. 구리와 부평구청은 같은 판을 찍은 사진이 없어 그대로 두었다.
- 상봉 7호선 승강장의 판은 희고 출구 1…8, KTX(서울역·강릉), 경의중앙선(문산·용문), 경춘선(망우·춘천)이 색 칸으로 이어진다([1](https://commons.wikimedia.org/wiki/File:20260729_7%ED%98%B8%EC%84%A0_%EC%83%81%EB%B4%89%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg)). 실제 판의 승강기·화장실 그림은 넣지 않았다.
- 산성은 승강장 뒷벽이 사람 키 위에서 휘어 천장으로 이어지고 네모난 판으로 덮여 있다. 사진의 벽은 화면보다 더 아래에서 휘기 시작하지만 벽에 단 판들과 겹쳐 2.3 m부터 휘게 했다. 또 승강장마다 굴이 따로라 선로 건너편이 노선색 띠를 두른 벽이다(`between`, `betweenBand`). 실제 벽은 위가 안으로 휘지만 두 선로 사이가 좁아 곧게 세웠다.
- 산성 승강장 벽에는 붉은 음료 자판기와 유리문 달린 빈 병 수거함이 있다(`platform-finish.json`의 `vending`). 놓인 자리는 추정이다.
- 벽 역명판에 괄호로 적는 병기역명은 사진에서 읽은 역에만 넣었다: [공릉(서울과학기술대)](https://commons.wikimedia.org/wiki/File:Q68708_Gongneung_A01.JPG), [상봉(한국열린사이버대)](https://m.blog.naver.com/digmon2001/224428738484), [면목(서일대입구)](https://commons.wikimedia.org/wiki/File:Seoul-metro-721-Myeonmok-station-sign-20181123-091150.jpg), [숭실대입구(살피재)](https://commons.wikimedia.org/wiki/File:738_Soongsil_Univ.jpg), [대림(구로구청)](https://m.blog.naver.com/digmon2001/221213469494), [몽촌토성(평화의문)](https://m.blog.naver.com/simbumgi0723/223931753299), [잠실(송파구청)](https://commons.wikimedia.org/wiki/File:Jamsil_Station_20241102_004.jpg), [석촌(한솔병원)](https://commons.wikimedia.org/wiki/File:Seoul-metro-815-Seokchon-station-sign-20181125-115234.jpg), [남한산성입구(성남법원·검찰청)](https://m.blog.naver.com/jeon704/222499370209), [단대오거리(신구대학교)](https://m.blog.naver.com/gtree5115/224275187240). 사진을 찍은 뒤 이름이 바뀌었을 수 있다. 상도는 병기역명이 있는 사진과 없는 사진이 모두 있어 넣지 않았다.
- 타일은 역마다 모양이 다르다. 용마산과 단대오거리는 세로로 긴 타일(약 0.1 × 0.2 m), 광명사거리 석남 방면은 가로로 긴 타일(약 0.3 × 0.2 m)이다. 역명판 높이 2.07 m에 견줘 어림했다. 근거는 [용마산](https://commons.wikimedia.org/wiki/File:723_Yongmasan_Nameplate.jpg), [단대오거리](https://m.blog.naver.com/gtree5115/224275187240), [광명사거리](https://blog.hamatokotan.com/station/kr/gwangmyeongsageori/) 역명판 사진이다. [광명사거리](https://commons.wikimedia.org/wiki/File:748gwangmyeong2.jpg) 장암 방면의 선로 건너편은 줄눈이 넓은 판이다.
- 중계와 하계, 온수의 흰 타일 원기둥에는 강철 띠가 두 줄 있다(`hoops`). 부평구청 바닥에는 폭 1.2 m쯤 되는 짙은 띠가 가로지른다. 높이와 간격은 추정이다. 온수 기둥의 남색 띠와 문 위의 남색 갈아타는 곳 띠는 [2019년 사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-750-Onsu-station-platform-3-4-20191023-171906.jpg)에 있으나 [2026년 6월 사진](https://commons.wikimedia.org/wiki/File:20260622_7%ED%98%B8%EC%84%A0_%EC%98%A8%EC%88%98%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5_%EC%9E%A5%EC%95%94%EB%B0%A9%EB%A9%B4.jpg)에는 없어 두지 않았다. 기둥 역명판도 2026년의 흰 판이다.
- 남위례 승강장의 유리 대기실은 사진에서 보았으나 놓인 자리는 추정이다. 수락산 바닥의 흰 줄 간격도 추정이다.
- 수진의 모란 방면 벽은 갈색 타일이다. 다른 쪽 벽은 옅은 색으로 남겼다.

## 벽 모양이 다른 5·6호선 역

| 역 | 판독 | 사진 |
|---|---|---|
| 5호선 여의도 | 흰 벽의 위쪽이 승강장으로 휘고, 붉은 테가 벽과 곡면을 따라 이어진다. 테 여섯마다 하나는 옅은 줄눈이 두 줄 있는 넓은 붉은 판이다. | [1](https://commons.wikimedia.org/wiki/File:Q498126_Yeouido_A04.jpg) |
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

여의도 테의 간격 1.2 m와 폭(벽 0.09 m, 곡면 0.17 m, 넓은 판 0.84 m), 휘는 깊이 0.85 m, 목동과 오목교 화강석의 간격 9.4 m, 화강석 한 장 0.4×0.8 m, 석계 분홍 줄의 간격은 역명판과 타일 칸에 견준 사진 추정이다. 석계의 분홍 타일 자리는 역 전체를 센 것이 아니라 한 사진의 무늬를 되풀이한 것이다. 선로 건너편 벽의 색은 어두운 사진에서 읽어 밝기를 맞춘 추정값이다. 강동은 알갱이 크기를 태릉입구와 같은 재질로 대신했다.

환승역은 역명판 띠 위에 갈아타는 노선의 색 띠가 한 줄 더 있다. [5호선 까치산 초록](https://commons.wikimedia.org/wiki/File:Seoul-metro-518-Kkachisan-station-sign-20180915-172522.jpg), [5호선 신길 파랑](https://commons.wikimedia.org/wiki/File:Seoul-metro-525-Singil-station-sign-20180915-143836.jpg), [5호선 천호 분홍](https://commons.wikimedia.org/wiki/File:547_Cheonho_Station_Sign_for_Banghwa.JPG), [6호선 불광 주황](https://commons.wikimedia.org/wiki/File:Seoul-metro-612-Bulgwang-station-sign-20191022-120228.jpg), [6호선 합정 초록](https://commons.wikimedia.org/wiki/File:Safety_equipment_locker_Seoul_subway.jpg), [6호선 공덕 보라](https://commons.wikimedia.org/wiki/File:Gongdeok_Station_20210628_002.jpg), [6호선 약수 주황](https://commons.wikimedia.org/wiki/File:633_%EC%95%BD%EC%88%98.jpg), [6호선 청구 보라](https://commons.wikimedia.org/wiki/File:634_%EC%B2%AD%EA%B5%AC.jpg), [6호선 석계 남색](https://commons.wikimedia.org/wiki/File:Seoul-metro-644-Seokgye-station-sign-20180914-100302.jpg), [6호선 태릉입구 진녹색](https://commons.wikimedia.org/wiki/File:%ED%83%9C%EB%A6%89%EC%9E%85%EA%B5%AC%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.JPG). 색은 사진 추정이고 띠의 높이와 폭은 영등포구청 역명판과 같은 공용 모형이다.

## 5·6호선 승강장에서 앱에만 있는 부품

코드는 `stations/line56_rooms.rs`와 `stations/platform_form.rs`의 앱 전용 값에 있다. 웹판에는 없다.

| 역 | 부품 | 사진 |
|---|---|---|
| 5·6호선에서 천장 모양을 적은 역. 신내 제외 | 안전문 머리와 등 사이를 잇는 금속 곡면 | [김포공항](https://m.blog.naver.com/jihwan090428/223933824403), [합정](https://m.blog.naver.com/qkrtmdwns0x/223288074093), [공덕](https://commons.wikimedia.org/wiki/File:20260807_6%ED%98%B8%EC%84%A0_%EA%B3%B5%EB%8D%95%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 6호선 삼각지 | 평천장 판 사이의 구멍 아홉 개짜리 판 | [사진](https://m.blog.naver.com/qkrtmdwns0x/223885169678) |
| 5호선 김포공항, 신길, 공덕 등 환승역 | 둥근 기둥을 감싼 짙은 갈아타는 곳 안내 | [공덕](https://commons.wikimedia.org/wiki/File:20260807_6%ED%98%B8%EC%84%A0_%EA%B3%B5%EB%8D%95%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 5호선 군자 | 기둥 띠를 7호선 색으로, 천장 가운데를 지나는 둥근 관과 7호선 방면을 적은 어두운 구간. 글이 놓인 자리는 추정 | [사진](https://commons.wikimedia.org/wiki/File:20250708_5%ED%98%B8%EC%84%A0_%EA%B5%B0%EC%9E%90%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 5호선 발산, 명일 | 흰 바탕에 노란 출구 번호와 그림표를 넣은 넓은 매단 표지 | [발산](https://commons.wikimedia.org/wiki/File:Seoul-metro-515-Balsan-station-platform-20180915-164124.jpg), [명일](https://commons.wikimedia.org/wiki/File:Seoul-metro-551-Myeongil-station-platform-20180914-122322.jpg) |
| 5호선 아차산, 길동, 고덕 | 반은 희고 반은 노란 넓은 매단 표지. 화살표는 벽 쪽 끝 | [아차산](https://commons.wikimedia.org/wiki/File:Seoul-metro-545-Achasan-station-platform-20180914-110404.jpg), [길동](https://commons.wikimedia.org/wiki/File:Seoul-metro-549-Gil-dong-station-platform-20180914-114506.jpg), [고덕](https://commons.wikimedia.org/wiki/File:Seoul-metro-552-Godeok-station-platform-20180914-123614.jpg) |

금속 곡면은 사진이 있는 역의 모양을 두 노선의 나머지 역에도 쓴 공용 모델이다. 곡면의 깊이, 표지를 거는 자리와 크기는 사진 추정이다. 표지의 출구 번호는 지도에 있는 번호 가운데 가장 작은 것과 큰 것이다.

## 7·8호선 승강장 폭과 기둥 줄

사진 한 장에서 안전문 밑선과 벽 밑선, 기둥 밑동의 기울기를 읽고 눈높이를 1.55 m로 두어 셈했다. 도면이나 실측이 아니며 0.5 m 넘게 틀릴 수 있다. 계단 옆에서만 넓어지는 역도 전체를 한 폭으로 그린다.

- 기둥 줄이 승강장을 따라 이어지는 역: 태릉입구, 고속터미널, 부평구청, 천호, 잠실, 석촌, 송파, 가락시장
- 넓게 고친 역(약 6 m 이상): 공릉, 태릉입구, 먹골, 중화, 사가정, 군자, 강남구청, 고속터미널, 삼산체육관, 굴포천, 다산, 동구릉, 장자호수공원, 암사역사공원, 천호, 잠실, 석촌, 가락시장, 남한산성입구, 수진, 모란
- 좁게 고친 역(약 4.6 m 이하): 상봉, 면목, 용마산, 어린이대공원, 반포, 강동구청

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
| 5호선 화곡·마포·광화문·군자 | 같은 자리의 흰색 또는 갈색 유도 돌 |
| 5호선 까치산·신정·답십리·천호·굽은다리·신길 | 벽 승강장의 회색이나 흰 유도 돌 |

화곡·광화문·새절·삼각지는 사진에 승강장 한쪽만 보인다. 반대쪽 줄은 대칭이라고 보고 놓았다.

5·6호선 점자블록의 노란색은 승강장 사진 55장에서 잰 값의 가운데에 맞춰 다른 노선보다 덜 선명하다.

## 안전문 위의 역 이름 띠

`src/scene/stations/door-heads.ts`가 5·6호선 안전문 위 띠의 형식을 정한다. 띠의 높이와 색은 사진 추정이다. 짙은 띠는 강동과 마천 지선이 가장 어둡고, 나머지 역은 푸른 회색이다.

| 형식 | 역 | 근거 |
| --- | --- | --- |
| 금속 덮개 아래 짙은 회색 띠, 흰 글자와 주황 화살촉 | 6호선 응암부터 봉화산까지 | [응암](https://commons.wikimedia.org/wiki/File:610_Eungam_PSD_for_Bonghwasan.JPG) [한강진](https://commons.wikimedia.org/wiki/File:Seoul-metro-631-Hangangjin-station-platform-20181126-162100.jpg) |
| 짙은 회색 띠, 보라색 역 번호와 흰 글자 | 우장산, 왕십리부터 장한평, 아차산부터 상일동, 마천 지선 | [장한평](https://m.blog.naver.com/qkrtmdwns0x/222657267017) [아차산](https://m.blog.naver.com/qkrtmdwns0x/222888916609) [명일](https://m.blog.naver.com/qkrtmdwns0x/222657278863) [상일동](https://commons.wikimedia.org/wiki/File:20200804_%EC%83%81%EC%9D%BC%EB%8F%99%EC%97%AD_%EC%8A%A4%ED%81%AC%EB%A6%B0%EB%8F%84%EC%96%B4.jpg) [개롱](https://m.blog.naver.com/qkrtmdwns0x/222657340711) |
| 같은 띠 위에 보라색 줄 | 동대문역사문화공원 | [1](https://commons.wikimedia.org/wiki/File:20250708_5%ED%98%B8%EC%84%A0_%EB%8F%99%EB%8C%80%EB%AC%B8%EC%97%AD%EC%82%AC%EB%AC%B8%ED%99%94%EA%B3%B5%EC%9B%90%EC%97%AD_%EC%8A%A4%ED%81%AC%EB%A6%B0%EB%8F%84%EC%96%B4.jpg) |
| 흰 띠와 글자 위의 보라색 줄 | 방화부터 행당까지의 나머지 역, 군자 | [신금호](https://commons.wikimedia.org/wiki/File:Seoul-metro-538-Singeumho-station-platform-20180914-074524.jpg) [공덕](https://commons.wikimedia.org/wiki/File:529_Gongdeok_PSD.JPG) [양평](https://m.blog.naver.com/qkrtmdwns0x/222805222339) |
| 줄이 없는 흰 띠 | 강일부터 하남검단산 | [하남풍산](https://commons.wikimedia.org/wiki/File:%ED%95%98%EB%82%A8%ED%92%8D%EC%82%B0_%EC%8A%A4%ED%81%AC%EB%A6%B0%EB%8F%84%EC%96%B4.jpg) |

왕십리는 문을 새로 단 뒤의 사진을 따른다. 군자는 멀리서 찍은 사진으로만 확인했다.

## 5·6호선 안전문의 유리와 광고 틀

같은 파일의 `doorPanes`가 정한다. 색과 크기는 사진 추정이다.

- 여닫는 문짝에는 가로대가 없고 주의 문구가 눈높이와 발치에 한 번씩 붙는다. 유리 둘레는 가는 청록 테다.
- 가로대는 문 사이 비상문에만 있다. 6호선과 짙은 띠를 단 5호선 역은 비상문마다 황록색이고, 흰 띠를 단 5호선 역은 문 옆 한 짝에만 옅은 녹색으로 있다.
- 강일부터 하남검단산까지는 은색 틀 안쪽 테가 검고 유리가 어둡다. 가로대는 주황색이다.
- 신내는 2019년에 연 역이라 이 모양을 쓰지 않는다.
- 불을 켠 광고 틀이 비상문 앞을 덮은 역: 5호선 11역(520, 521, 523, 524, 528, 534, 537, 539, 545, 546, 547)과 6호선 13역(617, 619, 622, 623, 625, 626, 630, 631, 634, 639, 641, 642, 645). 틀은 한 칸 걸러 두고 네 개에 하나는 비워 둔다. 사진에는 일부만 나오므로 놓인 자리와 빈 틀의 수는 추정이다. 그림은 게임에서 만든 광고다.
- 문 앞 바닥의 노선색 짧은 선은 사진에 없어 뺐다.
- 벽의 큰 광고판도 사진에 드물어 7·8호선처럼 수를 줄였다.

## 5·6호선 승강장의 안내도와 매달린 화면

`src/scene/stations/platform-charts.ts`가 그린다. 2단계 구간(신내와 하남 연장 구간을 뺀 역)에만 둔다.

- **유리에 붙은 노선도**: 흰 종이에 짙은 회색 머리가 있는 가로형 그림이다. [송정](https://commons.wikimedia.org/wiki/File:Seoul-metro-513-Songjeong-station-platform-20180915-170418.jpg), [목동](https://commons.wikimedia.org/wiki/File:Mok-dong_Stn._Platform.jpg), [상일동](https://commons.wikimedia.org/wiki/File:Seoul-metro-553-Sangil-dong-station-platform-20180914-125838.jpg) 사진에서 문 옆 고정창에 있다. 한 량에 한 장으로 둔 간격은 추정이며 하남 연장 구간에도 같은 간격으로 붙인다.
- **벽 안내도**: 5호선은 스테인리스 틀에 든 한 장짜리([송정](https://commons.wikimedia.org/wiki/File:Seoul-metro-513-Songjeong-station-platform-20180915-170418.jpg), [신정](https://commons.wikimedia.org/wiki/File:Seoul-metro-519-Sinjeong-station-platform-20180915-155622.jpg)), 6호선은 남색 머리의 넓은 종합안내도([증산](https://commons.wikimedia.org/wiki/File:Seoul-metro-617-Jeungsan-station-platform-20191022-092906.jpg))이다. 벽이 있는 승강장에 약 28 m마다 두었고 자리는 실제와 다르다.
- **매달린 화면**: 안전문 위 천장에서 검은 화면 둘이 앞뒤로 비스듬히 내려다본다([우장산](https://commons.wikimedia.org/wiki/File:Seoul-metro-516-Ujangsan-station-platform-20180915-162646.jpg), [역촌](https://commons.wikimedia.org/wiki/File:Seoul-metro-611-Yeokchon-station-platform-20191022-105322.jpg)). 약 10 m 간격은 사진에서 사이의 문 수를 센 값이고 크기와 각도는 추정이다. 방면 표지와 부딪히는 자리에서는 1.1 m 비켜 단다. 화면에는 직접 그린 안전 안내만 있고 실제의 열차 시각은 나오지 않는다.
- **비상전화**: 벽에서 튀어나온 빨간 SOS 표지와 그 아래 노란 전화기([고덕](https://commons.wikimedia.org/wiki/File:Seoul-metro-552-Godeok-station-platform-20180914-123614.jpg)). 자리는 추정이다. 기둥에 붙은 역은 아직 그리지 않는다.
- **벽 의자**: 나무 의자가 둘씩 나란히 있다([역촌](https://commons.wikimedia.org/wiki/File:Seoul-metro-611-Yeokchon-station-platform-20191022-105322.jpg)). 사이 간격 2.4 m는 추정이다.

상대식 승강장 벽에는 붉은 소화전함과 바닥 소화기도 56 m마다 둔다. 생김새는 [방이](https://commons.wikimedia.org/wiki/File:Seoul-metro-P551-Bangi-station-platform-20180915-100048.jpg) 등의 사진을 따랐고 자리와 간격은 추정이다.

검은 망 휴지통은 [신정](https://commons.wikimedia.org/wiki/File:Seoul-metro-519-Sinjeong-station-platform-20180915-155622.jpg)과 [서대문](https://commons.wikimedia.org/wiki/File:Seoul-metro-532-Seodaemun-station-platform-20180915-131904.jpg)의 사진을 따랐다. 벽 의자 옆과 섬식 기둥 옆에 두며 자리는 추정이다.

노선도와 안내도의 그림은 직접 그린 약도이며 실제 인쇄물의 내용과 다르다.

## 남은 차이

- 신금호와 광흥창 가운데 벽의 두께와 두 승강장을 잇는 통로의 자리는 확인하지 못했다. 모형은 계단 둘레만 트여 있다.
- 버티고개 전차선 기둥의 간격 5.6 m와 굵기는 사진에서 추정한 값이다.
- 상일동과 장한평 바닥의 무늬 배치는 사진 속 한 부분을 보고 되풀이한 것이다.
- 영등포시장에는 벽 위쪽이 울퉁불퉁한 바위 모양인 옛 사진이 있으나 최근 사진은 평평한 판이라 넣지 않았다.
- 응암 승강장 일부에도 한쪽이 벽인 구간이 있으나 모형은 트인 섬식이다.
- 마천에는 벽 일부가 인공 바위인 사진이 있으나 자리를 확인하지 못해 넣지 않았다.
- 개롱 바닥의 칸은 분홍 타일 네 장과 회색 돌 한 줄로 그렸다. 타일 한 변 0.2 m는 추정이다.

## 7·8호선 기둥 마감

`native/metal/src/port/data/platform-finish.json`의 `clad`로 고른다. 기둥 지름은 사람과 안전문에 견준 추정이다.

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

- 매달린 안내판은 노선 번호 옆에 앞쪽 주요 역을 적는다. 흰 판에 노선색 칸이 붙은 것([1](https://m.blog.naver.com/gtree5115/224380904636) [2](https://m.blog.naver.com/gtree5115/224201035051) [3](https://m.blog.naver.com/digmon2001/221087838014))이 기본이고, 짙은 판은 장암, 노원, 태릉입구, 천호, 석촌, 가락시장, 남위례에서 확인했다([1](https://m.blog.naver.com/gtree5115/224459922924) [2](https://m.blog.naver.com/gtree5115/224364645939) [3](https://m.blog.naver.com/gtree5115/224523539701)). 까치울~석남과 별내~암사역사공원은 다음 역과 종점, "타는 곳"을 적는다. 역마다 적힌 역 이름은 사진으로 모두 확인하지 않았다. 석남의 도착 승강장에는 "종착역" 판이 걸린다([1](https://mediahub.seoul.go.kr/archives/2001969)).
- 구호용품함은 파란 옆판 하나에 유리문이 달린 회색 진열장이 붙은 모양이다. 크기와 자리는 추정이다.
- 상대식 승강장 벽의 광고와 노선도는 사진에 드물어 수를 줄였다. 놓인 자리는 공용 모형이다.
- 별내~암사역사공원의 스크린도어는 회갈색 틀에 어두운 유리다.
- 까치울~석남과 별내~암사역사공원은 0.6 m 돌판, 나머지 역은 0.4 m 돌판을 깐다. 두 크기 모두 문 너비와 견준 추정이다.
- 가산디지털단지와 굴포천은 벽 아래쪽이 점박이 화강석이고, 산곡과 석남은 회색 판이다. 높이 1.1 m는 추정이다.
- 영등포시장에는 벽 위쪽이 울퉁불퉁한 바위 모양인 옛 사진이 있으나 최근 사진은 평평한 판이라 넣지 않았다.
- 응암 승강장 일부에도 한쪽이 벽인 구간이 있으나 모형은 트인 섬식이다.
- 마천에는 벽 일부가 인공 바위인 사진이 있으나 자리를 확인하지 못해 넣지 않았다.
- 개롱 바닥의 칸은 분홍 타일 네 장과 회색 돌 한 줄로 그렸다. 타일 한 변 0.2 m는 추정이다.

## 1호선 종로 구간의 낮은 천장

개량한 신설동·동대문·종로5가의 승강장 천장은 안전문 머리 바로 위에 있다. 문 위와 벽 위로 등 두 줄이 끊기지 않고 이어지며, 그 사이가 트인 금속 천장이다. 동대문과 종로5가는 승강장을 따라 놓은 긴 살([1](https://commons.wikimedia.org/wiki/File:20230717_%EC%A2%85%EB%A1%9C5%EA%B0%80%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) [2](https://mediahub.seoul.go.kr/archives/2001527)), 신설동은 네모 격자([3](https://mediahub.seoul.go.kr/archives/2002776))다. 시청은 옅은 판 천장이 이보다 조금 높다([4](https://commons.wikimedia.org/wiki/File:132_City_Hall_Station_Platform_20240702_105608.jpg)). 승강장 바닥에서 3.25 m와 3.6 m는 문 머리 높이와 견준 추정이다.

## 상대식 지하 승강장의 계단 폭

형식 자료가 없는 상대식 지하 승강장은 벽 쪽 계단의 폭을 승강장 폭과 기둥에 맞춰 정한다. 기둥이 없으면 승강장 끝에서 약 2 m, 계단 앞에만 기둥이 서면 2.5 m쯤을 비우고, 기둥이 줄지어 서면 그 줄 안쪽까지만 넓힌다. 폭은 1.64–2.9 m이고, 7·8호선의 열린 계단은 벽 쪽으로 0.44 m 더 넓다. 폭 5.8 m인 승강장에서는 2.9 m 또는 2.39 m가 된다.

충무로, 마두, 잠원, 수유 사진에서 계단이 승강장의 절반쯤을 차지하는 것을 보고 어림한 공용 값이며, 역마다 잰 값이 아니다. 사진으로 폭을 읽은 역은 `flightWidth`에 따로 적는다.

## 공용 바닥 돌의 알갱이와 줄눈

여러 노선이 함께 쓰는 돌바닥 그림이다(9호선, 김포골드라인, 2호선과 따로 만든 무늬 바닥은 제외). 승강장 사진 앞쪽 바닥에서 알갱이가 바탕 밝기에서 벗어나는 정도를 재니 3~6호선이 0.05~0.07이고 고치기 전 앱은 0.024였다(#20126, #20106, #18752). 그래서 알갱이를 진하게, 줄눈을 짙게 하고 줄눈 둘레 일부에 옅은 때를 넣었다(#28531, #18758). 바닥 전체의 평균 밝기는 2 % 안에서 그대로다. 때의 자리와 세기는 추정이다.

지붕만 있는 지상 승강장의 돌판도 알갱이를 4~8 mm로 키우고 진하게 했다(안양 #281, 회기 #20181). 평균 밝기는 그대로다.

## 다른 노선 지하 승강장의 천장 밝기

천장 한가운데의 밝기를 그 아래 바닥으로 나눈 값이다. 같은 역의 앱 그림과 사진에서 재어 노선마다 중간값을 썼다. 사진마다 노출이 달라 어림값이다.

| 노선 | 사진 | 고치기 전 앱 |
|---|---|---|
| 9호선 | 0.74 | 1.06 |
| 인천1호선 | 0.77 | 1.09 |
| 인천2호선 | 0.78 | 1.01 |
| 서해선 | 0.89 | 1.12 |
| 수인·분당선 지하 | 0.78 | 1.2 |
| 신분당선 | 0.88 | 1.33 |
| 경강선 | 0.84 | 1.6 |
| 김포골드라인 | 0.77 | 1.04 |
| GTX-A | 0.88 | 1.14 |
| 공항철도 서울역~디지털미디어시티 | 0.87 | 1.35 |

9호선, 인천 두 노선, 서해선은 천장 빛을 한 배율(`OWN_GLOW`)로 줄이고, 나머지는 노선마다 천장색을 어둡게 한다(`fitout.rs`의 `reread`). 마곡나루, 검암, 인천공항 두 역은 사진과 이미 비슷해 그대로 둔다.
