# 1호선 지상역의 지붕과 역사

경인선 개봉~동인천, 경부선 가산디지털단지~두정, 천안과 장항선 전체 역, 경원선 동두천~도봉과 방학·녹천~회기, 그리고 남영·대방·신길·서동탄의 지상역은 지붕 모양과 선로 위 역사가 서로 다르다. 예전 모델은 모든 역에 가운데 기둥 한 줄, 평평한 지붕, 같은 크기의 육교를 놓았다. 지금은 `src/scene/stations/gyeongin-halls.ts`의 역별 자료로 만든다. 구로·구일·신도림·영등포·금정·광명·보산은 각자의 모델을 쓴다. 창동의 역 위 건물은 준공 뒤 외벽 사진을 찾지 못해 범위·높이(42m)·색이 모두 추정값이다. 연천·전곡 역사는 지도에 외곽 상자만 있어 선로 방향 폭 28~30m를 추정했다.

## 자료의 구분

- **지도에서 옮긴 값**: 선로 위 역사의 앞뒤·좌우 끝. 도시 건물 자료(`native/assets/data/seoul-buildings.bin`, OpenStreetMap)의 외곽선을 정차 중심과 선로 가운데를 기준으로 바꾼 값이다. 같은 건물이 겹치지 않도록 도시 쪽의 해당 건물은 그리지 않는다. 역사 밑의 가장 바깥 측선 위치는 `native/assets/data/seoul-yards.bin`에서 옮겼고, 벽과 기둥은 그 선로에서 2.7m 이상 떨어뜨렸다.
- **사진으로 추정한 값**: 역사 높이와 색, 지붕 모양, 기둥 줄 수, 타일 기둥의 띠. 오류동 본관, 군포·의왕·명학·수원·금천구청·두정에서 외곽선이 승강장을 다 덮지 않는 쪽의 끝도 추정이다.
- **공통 모델**: 지붕의 높이와 단면, 기둥 간격 9.6m, 대합실 바닥 밑면 6.46m, 덮개 있는 계단의 길이 14.4m, 역명판 간격. 실측한 값이 아니다.

아래 표에 없는 역의 기둥 줄 수(부천·송내·간석·도화)는 같은 구간 사진에서 미루어 정했다.

## 지붕

- **꺾인 지붕**: 기둥 두 줄 위의 가로보 사이는 낮은 박공이고 바깥쪽 날개는 선로를 향해 올라간다.
- **둥근 지붕**: 같은 뼈대에 휜 골판을 얹었다. 덕정([승강장](https://m.blog.naver.com/qkrtmdwns0x/222704807379))·석계·회기·주안이 기둥 두 줄과 함께 쓴다.
- **곧은 날개·휜 날개**: 가운데 가로보 하나에서 양쪽 날개가 올라간다. 경부선 역 대부분이 이 모양이다. 경인선에서는 대방의 섬([승강장](https://commons.wikimedia.org/wiki/File:Daebang_Stn._Platform.jpg)), 온수([승강장](https://blog.hamatokotan.com/station/kr/onsu/)), 역곡([승강장](https://commons.wikimedia.org/wiki/File:Yeokgok_Station_in_2016.JPG)), 소사([승강장](https://commons.wikimedia.org/wiki/File:20260703_1%ED%98%B8%EC%84%A0_%EC%86%8C%EC%82%AC%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg)), 부개([승강장](https://m.blog.naver.com/digmon2001/221735596851))가 곧은 날개이고, 백운([승강장](https://m.blog.naver.com/qkrtmdwns0x/224382521702))과 동암([승강장](https://m.blog.naver.com/qkrtmdwns0x/224382535548)), 도화([승강장](https://m.blog.naver.com/qkrtmdwns0x/224384790903)), 제물포([승강장](https://m.blog.naver.com/qkrtmdwns0x/224384798890)), 도원([승강장](https://m.blog.naver.com/qkrtmdwns0x/224385945289)), 동인천([승강장](https://commons.wikimedia.org/wiki/File:20260708_%EB%8F%99%EC%9D%B8%EC%B2%9C%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg))은 휜 서까래의 날개다. 경부선 수원([승강장](https://commons.wikimedia.org/wiki/File:Q54306_Suwon_A10.jpg))과 세류([승강장](https://commons.wikimedia.org/wiki/File:Korail-P156-Seryu-station-platform-20191021-150330.jpg))도 휜 날개, 배방([승강장](https://commons.wikimedia.org/wiki/File:Baebang_Stn._platform.jpg))은 곧은 날개다.
- **한쪽으로 오르는 지붕**: 대방의 두 단식 승강장은 창 위의 처마보에서 문 쪽 기둥 한 줄로 골판이 올라간다([승강장](https://blog.hamatokotan.com/station/kr/daebang/), [역명판](https://commons.wikimedia.org/wiki/File:%EB%8C%80%EB%B0%A9%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.JPG)). 벽 쪽 4.62m, 선로 쪽 5.42m는 추정이다.
- **두 선로를 덮는 지붕**: 승강장 바깥벽에서 벽까지 이어지고 선로 위는 채광판이다. 가능·망월사·도봉·방학은 박공, 덕계·녹양은 둥근 모양이다. 처마 4.95m, 용마루 7.55m는 방학역 사진으로 추정했다.
- **반원 지붕**: 동두천중앙·지행·양주는 네 선로와 두 승강장을 한 지붕이 덮는다. 가운데에 채광창이 있고 어깨부터 난간까지 휜 유리다. 꼭대기 9.7m는 추정값이다. 양주는 어깨까지 회색 골판이고 바깥쪽은 환기살과 창이 난 흰 벽이다([승강장](https://m.blog.naver.com/qkrtmdwns0x/222704815788)).
- **벽에 붙은 기둥**: 덕계·가능·망월사·도봉은 승강장 가운데가 비어 있고 기둥이 바깥벽을 따라 선다. 덕계는 휜 틀과 흰 판을 댄 깊은 창턱([승강장](https://commons.wikimedia.org/wiki/File:Deokgye-pf.png)), 가능은 촘촘한 강관 트러스([승강장](https://m.blog.naver.com/qkrtmdwns0x/222884897978)), 망월사는 흰 타일 사이의 황토색 칸과 그 위의 골판([승강장](https://commons.wikimedia.org/wiki/File:Mangwolsa_Stn._platform.jpg)), 도봉은 밝은 벽과 창이다([승강장](https://commons.wikimedia.org/wiki/File:Korail-114-Dobong-station-platform-20181126-123608.jpg)).

지붕은 승강장 끝에서 8m 안쪽에서 끝나고, 선로 위 역사 밑에서는 역사의 바닥이 지붕을 대신한다. 전차선은 그 바닥에 매단다.

지붕 밑면은 골이 비탈을 따라 내려가는 접은 강판으로 그린다. 골 간격 0.2m는 추정이다.

### 대합실로 오르는 계단 위

기둥이 한 줄인 지붕(곧은 날개, 휜 날개)은 가운데 골이 가장 낮아, 선로 위 대합실로 오르는 계단이 그 밑을 지나면 머리가 골판과 보에 닿는다. 계단이 지붕 높이를 지나는 자리는 가운데 2.8 m를 비우고, 계단에 딸린 유리 덮개를 그 구멍의 시작까지 늘인다. 같은 높이에 걸리는 전차선 문형 빔은 계단에서 끊고 계단 옆 승강장에 기둥을 세운다. 구멍의 크기와 기둥 자리는 사람이 지나갈 높이로 정한 추정값이다.

독산의 계단은 남쪽(금천구청 쪽)에만 둔다. 대합실 북쪽 끝은 선로를 건너는 도로(범안로)와 맞닿아 있어([OpenStreetMap](https://www.openstreetmap.org/way/601546928)) 그쪽 계단은 도로 상판을 뚫게 된다. 남쪽 계단은 승강장 사진에서 보이고, 북쪽 계단은 있다는 자료도 없다는 자료도 찾지 못했다. 북쪽에 계단이 없는 것은 추정이다.

## 통과선 쪽의 난간

석수·관악·명학·직산·두정은 섬식 승강장의 바깥쪽에만 전철이 선다. 바깥쪽에는 안전문이, 통과선 쪽에는 살 난간이 있다([석수](https://commons.wikimedia.org/wiki/File:20230711_%EC%84%9D%EC%88%98%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [관악](https://commons.wikimedia.org/wiki/File:20230712_%EA%B4%80%EC%95%85%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [명학 2026](https://commons.wikimedia.org/wiki/File:20260707_%EB%AA%85%ED%95%99%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [직산](https://m.blog.naver.com/qkrtmdwns0x/222898480757), [두정](https://m.blog.naver.com/qkrtmdwns0x/223861903871)). 의왕은 서울 급행이 안쪽 2·3번에 서고, [2022년 사진](https://m.blog.naver.com/qkrtmdwns0x/222788416160)에서 섬의 양쪽이 모두 안전문이다. 금천구청·안양·성균관대·수원·병점·평택·성환은 사진에서 양쪽 모두 안전문이다. 난간 높이 1.1m와 한 짝 2.4m는 추정이다.

천안은 1호선이 5번과 8번, 곧 32m 떨어진 두 섬의 바깥쪽에만 서고 안쪽 6·7번은 장항선이 쓴다([승강장 2026](https://commons.wikimedia.org/wiki/File:20260725_%EC%B2%9C%EC%95%88%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg)). 섬 하나를 두 방향이 함께 쓰던 것을 고쳤다.

직산과 두정은 상대식으로 그리던 것을 섬식 두 개로 바로잡았다. 두정의 두 섬 사이에는 섬 안쪽 두 선로 말고도 본선 세 줄이 더 지나간다([선로 2008](https://commons.wikimedia.org/wiki/File:2008-11-08_-_Dujeong_Station_Tracks.JPG)). 지도대로 바깥 두 선로를 40.7m 벌리고 그 세 줄을 그린다. 지나가는 일반열차는 섬 안쪽 선로로 다닌다. 직산은 통과선 두 줄만 그린다.

## 바깥벽

대향식 승강장의 바깥쪽 끝은 역마다 다르다. 형상은 `src/scene/stations/platform-backs.ts`에 있다. 높이는 1.96m로 잡은 기둥 역명판과 2.1m 안전문을 자로 삼아 사진에서 읽은 추정값이다. 진위·평택지제·봉명은 한쪽 승강장의 사진뿐이고, 반대쪽도 같은 벽으로 추정했다.

- **월계**: 흰 골판을 녹색 틀에 끼우고 두 칸마다 작은 창을 냈다([승강장](https://commons.wikimedia.org/wiki/File:Q490241_Wolgye_A02.jpg), [벽](https://commons.wikimedia.org/wiki/File:Q490241_Wolgye_A01.jpg)). 안전문을 달기 전 사진이다. 어느 쪽 승강장인지 적혀 있지 않아 1번(의정부 방면)으로 추정했다. 2번(인천 방면)은 아이보리 판벽 위에 안쪽으로 기운 철망이 있고, 녹색 기둥 아래를 이음 줄이 있는 굵은 아이보리 원통이 감싼다([2018년 승강장](https://commons.wikimedia.org/wiki/File:Korail-118-Wolgye-station-platform-20181126-134020.jpg)). 원통 높이 1.95m와 지름 0.88m는 안전문에 견준 추정값이다.
- **방학**: 연녹색 틀에 끼운 미색 골판. 가운데로 흰 틀의 창이 끊기지 않고 이어진다([승강장](https://commons.wikimedia.org/wiki/File:Korail-115-Banghak-station-platform-20181126-132324.jpg)).
- **녹천**: 녹색 틀에 끼운 미색 골판이 지붕까지 올라가고, 네 칸마다 작은 창이 있다([승강장](https://commons.wikimedia.org/wiki/File:Korail-117-Nokcheon-station-platform-20181126-141730.jpg), [벽](https://m.blog.naver.com/qkrtmdwns0x/222931386955)).
- **당정**: 벽돌 허리벽 위에 어두운 나무 살, 그 위에 녹색 틀의 기운 유리. 사진으로 본 서울 방면에만 세운다([승강장](https://m.blog.naver.com/qkrtmdwns0x/222788397422)).
- **오산대**: 흰 타일 허리벽과 네모 창. 이 벽도 서울 방면만 확인했다([승강장](https://m.blog.naver.com/qkrtmdwns0x/222898334402)).
- **진위·평택지제**: 다듬은 돌 허리벽, 녹색 기둥, 낮은 환기창 줄과 높은 창([진위](https://m.blog.naver.com/qkrtmdwns0x/222898373672), [평택지제 2024](https://commons.wikimedia.org/wiki/File:202403_Southbound_Line_1_Platform_of_PyeongtaekJije_Station.jpg)).
- **봉명**: 강관 틀의 반투명 파란 판([승강장](https://m.blog.naver.com/qkrtmdwns0x/222898491327)).
- **세류·배방·신창**: 벽 없이 따로 선 난간([세류](https://commons.wikimedia.org/wiki/File:Korail-P156-Seryu-station-platform-20191021-150330.jpg), [배방](https://commons.wikimedia.org/wiki/File:Baebang_Stn._platform.jpg), [신창](https://blog.hamatokotan.com/station/kr/sinchang/)).
- **외대앞 1번 승강장**: 끊기지 않는 어두운 살 울타리([승강장 2018](https://commons.wikimedia.org/wiki/File:Korail-122-Hankuk-university-of-foreign-studies-station-platform-20180914-085450.jpg), [2013](https://commons.wikimedia.org/wiki/File:Autumn_in_Seoul%2C_Korea_2013_%2810325200084%29.jpg)).
- **광운대 1번 승강장**: 홍예 무늬를 낸 분홍 난간벽과 흰 기둥([승강장](https://commons.wikimedia.org/wiki/File:KwangwoonUniv-pf1.jpg)).

부천역 건물 밑 선로 바깥벽에는 흰 타일에 붉은 띠와 갈색 띠, 꽃 모양을 넣은 그림이 있다([벽](https://commons.wikimedia.org/wiki/File:148bucheon.jpg)). 사진에서 타일 칸을 세어 48칸을 한 단위로 옮겼다. 타일 한 칸 0.2m는 추정이다.

## 바닥의 점자블록과 안전문

넓은 지붕 밑이라 비를 덜 맞는 덕계·양주·녹양·가능·의정부·석계·용산·역곡·부천·제물포·병점·탕정은 판석의 광택이 남아 있다([덕계](https://commons.wikimedia.org/wiki/File:Deokgye_Stn._Platform.jpg), [양주](https://m.blog.naver.com/qkrtmdwns0x/222704815788), [녹양](https://commons.wikimedia.org/wiki/File:Nogyang-pf.jpg), [가능](https://m.blog.naver.com/qkrtmdwns0x/222884897978), [용산](https://sta.nuttari.net/overseas/korea/gyeongbu/yongsan), [역곡](https://commons.wikimedia.org/wiki/File:Yeokgok_Station_in_2016.JPG), [부천](https://commons.wikimedia.org/wiki/File:Q246638_Bucheon_A02.JPG), [병점](https://commons.wikimedia.org/wiki/File:Korail-P157-Byeongjeom-station-platform-20181127-104600.jpg)). 이 역들만 지하역과 같은 광택 재질을 쓴다. 가산디지털단지는 문 쪽 두 줄이 회색 판석이고 나머지는 무늬를 돋운 녹색 타일이다. 화서의 바닥도 같은 무늬의 회색 타일이다([승강장](https://commons.wikimedia.org/wiki/File:Q54305_Hwaseo_A02.jpg)).

제물포는 짙은 판석을 가로지르는 가늘고 옅은 띠만 보인다([승강장](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=4103)). 띠의 간격 8.4m는 추정이다. 아산은 갈회색 판석 사이에 더 짙은 판이 무더기로 섞인다([승강장](https://commons.wikimedia.org/wiki/File:20211209_%EC%95%84%EC%82%B0%EC%97%AD_1%ED%98%B8%EC%84%A0_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg)). 짙은 판의 자리는 어림했다. 금천구청은 문 앞 점자블록도 황토색이다([승강장](https://commons.wikimedia.org/wiki/File:20230711_%EA%B8%88%EC%B2%9C%EA%B5%AC%EC%B2%AD%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg)).

1호선 지상역의 점자블록은 황토빛 돌기 한 줄이고 문 앞만 분홍이다([도화](https://m.blog.naver.com/qkrtmdwns0x/224384790903)). 문 양옆 바닥에 그리던 파란 줄은 사진에 없어 뺐다. 개봉~인천의 안전문 유리에는 탁한 붉은 띠가 지나가고, 송내에는 없다.

나가는 곳 안내판의 화살표는 대합실이 승강장 아래에 있으면 아래를 가리킨다.

지상역 승강장은 때가 탄 회색 화강석이다. 그늘진 바닥은 안전문 머리판보다 어두운데 화면에서는 두 밝기가 거의 같았다. 사진에서 잰 비는 대체로 0.4~0.95이고 화면은 0.95~1.3이었다. 그래서 바닥 색을 약 5분의 4로 낮추고 색기를 줄였다. 노출이 저마다 다른 사진에서 견준 비이며 측색한 값이 아니다. 무늬가 있는 석계·신이문은 그대로 두었다. 부천은 바닥이 밝은 회색이고 검은 돌이 드문드문 박혀 있어 따로 그렸다. 검은 돌의 간격은 사진을 보고 어림한 값이다.

## 섬식으로 바로잡은 석계와 광운대, 동두천·덕정·의정부

동두천·덕정·의정부는 섬식 승강장이 두 개다. 의정부는 1·2번이 모두 인천 방면이다([표지](https://m.blog.naver.com/qkrtmdwns0x/223746625107)). 동두천은 1·2번에서 인천 방면, 3·4번에서 소요산 방면 열차를 타고, 덕정은 3·4번이 인천 방면이다([동두천 3번](https://commons.wikimedia.org/wiki/File:Dongducheon_Station_Platform.jpg), [동두천 표지](https://m.blog.naver.com/qkrtmdwns0x/223307695927), [덕정 표지](https://m.blog.naver.com/qkrtmdwns0x/222704807379)). 상대식으로 그리던 것을 섬식 두 개로 바꿨다.

### 열차가 서는 선로

섬식 승강장이 둘인 역에서 열차는 대개 두 섬 사이의 본선 두 줄에 서고, 바깥 두 줄은 대피선이다. 지도에서 상·하행 운행 선로의 간격은 동두천 4.4m, 동두천중앙 4.2m, 지행 4.8m, 덕정 4.4m, 양주 4.8m, 도봉산 4.3m, 창동 6.6m다. 예전에는 두 선로를 28m로 벌려 바깥쪽 홈에 세웠다. 이제 이 일곱 역은 안쪽 2·3번 홈에 선다. 승강장 번호의 근거는 [승강장 번호](seoul-platform-numbers.md)에 있다. 창동의 두 본선은 실제로 더 벌어지지만 모델은 4.3m로 둔다.

의정부는 다르다. 본선이 인천 방면 바깥쪽 1번과 소요산 방면 안쪽 3번이고, 두 선로는 지도에서 17m 떨어져 있다. 2번은 시종착, 4번은 대피에 쓰며 4번에는 안전문이 없다([승강장 설명](https://ko.wikipedia.org/wiki/의정부역)).

신창도 섬식 두 개다. 안전문은 안쪽 2·3번에만 있고 바깥 1·4번에는 난간이 있다([설명](https://ko.wikipedia.org/wiki/신창역_(아산))). 지도의 두 본선은 4m 떨어져 있다. 예전 모델은 단식 승강장 두 개였다.

장항선 쪽 세 역도 단식 두 개로 잘못 그리던 것을 바로잡았다.

- **아산**: 섬식 두 개의 바깥쪽 1·4번에 전철이 서고 안쪽은 장항선이 쓴다. 안전문 바로 뒤로 유리 외벽이 보인다([승강장](https://commons.wikimedia.org/wiki/File:20211209_%EC%95%84%EC%82%B0%EC%97%AD_1%ED%98%B8%EC%84%A0_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg)). 지도에서 두 전철 선로는 36.6m 떨어져 있고 모델은 33.6m다. 섬 폭은 11.4m로 잡았다. 지붕은 네 선로를 다 덮고 칸마다 채광창이 있다. 지붕 밑에는 형광등을 끊기지 않게 이은 줄이 섬마다 세 줄 걸리고 바닥은 갈색이 도는 돌이다. 등의 높이와 간격은 추정이다.
- 아산 역사는 지도 윤곽(OSM 826419232)의 북쪽과 남쪽에 흰 판벽, 비스듬한 세로 날개와 유리, 지붕 위 역명, 서북쪽의 푸른 날개를 세웠다. 1번(북쪽)과 2번(남쪽) 출구는 지도 점의 자리이고 높이는 추정이다.
- **연천 옛 역사**: 지도 윤곽(OSM 609341984)에 붉은 판벽, 초록 띠와 처마, 나무 창, 파란 역명의 박공을 세웠다. 창과 문의 자리는 사진 28288에서 쟀고 26035·36619로 맞췄다. 선로 쪽은 옛 사진 24870·25951을 줄여 그린 것이다. 급수탑(28791)은 자리를 확인하지 못해 짓지 않았다.
- **회기 덮개 계단 자리**: 1번은 사진(27013·28508)대로 간판 달린 높은 덩어리 옆에서 서쪽으로 내려간다. 지도의 1번 점은 그 덩어리 북쪽 끝이어서 출구 자료를 계단 입으로 옮겼다. 2번 계단은 지도의 2번 점에서 끝나도록 동쪽으로 50.6m 옮겼다. 계단 아래쪽으로 역사가 더 이어지는 모습은 사진 1175·1439와 맞다. 계단 길이와 북쪽 벽의 단은 추정이다.
- **독산 동쪽 정면**: 지도 윤곽(OSM 315014334)의 벚꽃로 쪽에 황갈색 판벽과 어두운 테, 청록 창, 계단을 따라 내려오는 지붕선과 창 둘, 둥근 기둥이 있는 모서리 입구(1번)를 세웠다. 근거는 사진 19115·19269·20029·26989다. 실제 계단은 승강장 뒤쪽 위에 놓이지만 앱의 승강장은 온 폭을 걷는 바닥이라 벽 두께를 1.45m로 줄이고 계단도 좁혔다. 높이는 앱의 역사 바닥에 맞췄고 남쪽 긴 벽의 창 간격은 추정이다. 범안로 상판과 겹치던 역사 상자의 북쪽 32m는 지도대로 덜었다. 서쪽 2·3번 출구는 짓지 않았다.
- **석수 양쪽 날개와 보도교**: 지도 윤곽(OSM 315014335)은 빗 모양인데 앱은 39×53m 상자 하나로 그렸다. 상자를 승강장 폭(32.5m)으로 좁히고, 동쪽에 북으로 내려가는 1번 계단과 두꺼운 차양, 서쪽에 밑에서 꺾여 흰 차양으로 나오는 2번 계단, 초록 유리 승강기 탑 둘, 흰 기둥에 매단 보도교(OSM 363247431~363247435)를 세웠다. 근거는 사진 1282·1416·19465·19476·20032·21027·31702다. 높이는 앱의 역사 바닥에 맞췄고, 흰 기둥의 높이 24m, 줄의 수, 동쪽 승강기의 자리는 추정이다. 승강장 위 계단 지붕은 아직 앱의 상자가 덮는다.
- **고척스카이돔**: 구일역 북서쪽 250m의 돔이 건물 자료에 없어 빈 땅이었다. 지도 외곽선(OSM 258637347, 높이 62m)에 은색 겉판, 북동쪽 광장 쪽 기둥 줄과 계단, 나머지 쪽의 낮은 유리 아치, 감아 도는 이음선, 주름진 흰 지붕을 세우고, 지도 점(7856043707)에 파란 조명탑을 놓았다. 근거는 사진 21167·21202·22024~22031이다. 단면, 아치 수, 조명탑 높이 46m는 사진 추정이고, 상표와 광고는 그리지 않았다. 동쪽의 아치 옹벽 광장은 짓지 않았다. 모든 노선에서 3.5km 안이면 보인다.
- **금천구청 동쪽 역사**: 광장 쪽의 두 층 붉은 벽돌 건물, 흰 기둥과 처마 벽, 초록 지붕과 옥탑, 살로 짠 역명판 둘, 비탈 지붕 아래의 1번 출구, 파란 지붕의 유리 계단, 짙은 유리 승강기 탑, 북쪽의 작은 흰 건물을 사진 18591·19471·20582대로 세웠다. 뒷벽과 북쪽 부분은 지도 외곽선(OSM 315014332)이다. 외곽선은 남쪽을 7.5m 깊이로 그리지만 항공 사진의 지붕은 깊이가 고르므로 17m로 세웠다(사진 추정). 선로 위 역사 상자는 69m에서 28m로 줄였다. 실제로는 폭 6m의 복도 다리라서 여전히 크다. 남쪽의 낮은 벽돌 건물과 광장의 둥근 화단은 어림한 자리이고, 북쪽의 보도교는 짓지 않았다.
- **당정 덮개 계단**: 지도의 계단 선(OSM 496250353·496250354·496250356)에 옅은 은색 판의 비탈 지붕, 계단을 따라 오르는 창 줄, 타일 옆벽, 에스컬레이터 둘과 계단, 매달린 파란 역명판을 세우고 3번 쪽 통로를 놓았다. 근거는 사진 18867·31889·38213이다. 폭 5.4m와 칸 나눔은 사진 추정이다. 1·2번 쪽은 사진이 없어 3번과 같은 모양으로 세웠다. 역사 상자는 지도 외곽선(OSM 478207098)의 몸체 폭인 38m로 좁혔다.
- **서정리 동쪽 정면**: 크림색 탑, 부채꼴 창을 두른 황토색 아치, 앞으로 휜 발코니, 흰 살 위의 역명, 유리 차양 밑의 1번 출구, 왼쪽의 청록 창 줄과 오른쪽의 아치 밑 긴 창 둘을 사진 26605·46926대로 세웠다. 크기는 사진 속 사람 키로 어림했고 양 날개의 끝은 추정이다. 서쪽에서는 사진에 없는 아치를 없앴다.
- **부개**: 선로를 가로지르는 큰 회색 반원 지붕과 유리 끝벽, 서쪽으로 내려오는 양쪽 계단 지붕, 돌기둥 문간과 파란 띠, 그 위의 흰 원통 지붕을 지도 윤곽(OSM 310361888·1217296404·1217296405)에 세웠다. 남쪽이 1번, 북쪽이 2번이다. 근거는 사진 18973·25331·30883·45584~45590이다. 지붕의 솟은 높이, 문간 길이 8.6m, 벽의 칸은 사진 추정이다. 지도에 없던 2번 출구 자리는 북쪽 지붕 끝으로 정했다.
- **녹천 남쪽 역사**: 지도 윤곽(OSM 624700674)에 선로를 건너는 미색 역사, 탑 두 개, 남쪽으로 내려가는 초록 원통 계단 둘(서쪽 4번, 동쪽 3번)을 세웠다. 근거는 사진 1106·18465·2523·2524·27046이다. 계단 높이는 앱의 역사 바닥에 맞췄고 동쪽 벽은 서쪽을 되풀이한 추정이다.
- **녹천 북쪽 역사**: 지도 윤곽(OSM 624700673)에 선로를 건너는 역사와 양쪽 덮개 계단(29m)을 세웠다. 서쪽 1번과 동쪽 2번은 하늘색 테의 둥근 유리 지붕이 바깥 길을 향해 열리고, 안에서 남쪽으로 꺾어 오른다. 근거는 사진 2527·2528이다. 역사 외벽은 사진이 없어 남쪽 역사를 되풀이한 추정이고, 승강장으로 내려가는 계단은 아직 없다.
- **관악 2번 출구**: 지도 윤곽(OSM 315112555)의 동쪽 팔 자리에 콘크리트 차양 밑의 아홉 단, 창이 있는 계단참, 왼쪽으로 꺾여 올라가는 유리 계단, 파란 전화·현금 부스를 세웠다. 근거는 사진 18592·28267·31697·37782다. 역사 상자가 이 팔까지 덮고 있어 동쪽을 6.9m 줄였다. 높이는 앱의 역사 바닥에 맞췄고 부스에는 상호를 적지 않았다. 서쪽 1번 출구는 짓지 않았다.
- **월계 3번 출구**: 승강장 남쪽 끝의 지도 윤곽(OSM 624711398)에 에스컬레이터를 따라 올라가는 하늘색 판벽 집, 선로 쪽의 초록 유리 원통 계단, 파란 지붕의 선로 위 육교와 역명 기둥을 세웠다. 근거는 사진 20242·27044다. 벽과 계단은 곧게 폈고 높이는 앱의 역사 바닥에 맞췄다. 육교는 남쪽 모습만 사진으로 보았고 나머지 면은 그것을 되풀이한 추정이다. 동쪽 4번 출구 계단은 짓지 않았다.
- **오류동**: 지도 윤곽(OSM 311725629)의 남쪽 팔 자리에 무늬 유리의 승강기 탑, 양쪽으로 내려가는 초록 유리 계단과 분홍 띠, 네 단의 붉은 지붕, 계단 밑 가게, 양 끝의 둥근 흰 차양을 세웠다. 근거는 사진 1410·19548·21435·27061·30901이다. 1·2번 출구는 양 끝의 차양 밑으로 옮겼다. 계단 높이는 앱의 역사 바닥에 맞춰 사진보다 1.5 m쯤 높다. 가게 판의 글자는 비웠다. 북쪽에는 3번 출구로 내려가는 같은 계단과 공원 데크로 가는 흰 복도를 항공사진 1067·1085·19535로 세웠다. 복도의 창과 받침은 추정이고 옆의 유리 승강기는 짓지 않았다.
- **화서**: 지도 윤곽(OSM 479479094)의 동쪽 팔에 덕영대로 쪽으로 양쪽이 내려가는 초록 유리 터널 계단과 크림색 벽, 1·4번 출구 문틀을 세웠다. 근거는 사진 24950·28980·46455·46456이다. 앱의 역사 벽은 계단에서 2.7 m쯤 안쪽에 있어 짧은 통로로 이었다. 벽의 구멍과 이 통로는 추정이고 서쪽 팔과 2·3·6번 출구는 짓지 않았다.
- **전곡**: 지도 윤곽(OSM 975363766)의 서쪽 몸체 자리에 꺾인 베이지 판의 정면과 파란 유리, 이름을 단 짙은 세모, 흰 기둥과 벽돌 1층, 유리 탑을 세우고, 세 출구의 지도 자리에 흰 문틀과 유리 창이 이어진 지붕 있는 계단을 놓았다. 근거는 사진 18959·26036·28290·28676·28677·28713·28755이다. 꺾인 모서리의 자리와 높이는 사진 한 장에서 읽은 어림이고, 뒷면과 1·2번 계단의 세부는 3번을 따른 추정이다. 선로 위 역사는 서쪽 끝을 14 m 줄여 몸체에 붙였다.
- **회룡 5번 출구**: 지도 윤곽(OSM 944677391)의 동쪽 팔 끝에 파란 철골과 유리의 세 층 정면, 지붕 위 글자, 차양, 왼쪽 승강기와 오른쪽 계단을 세웠다. 근거는 밤 사진 24369 한 장이라 색은 추정이다.
- **석계 5번 출구**: 지도의 지붕(OSM 1417439446) 자리에 양옆이 낮게 내려오는 활 지붕, 하늘색 철골과 유리, 화강석 문기둥, 두 노선의 출입구 판, 초록 기둥 표지를 세웠다. 근거는 사진 42050·42051이고 뒤쪽 길이와 안쪽은 추정이다. 1~4·6·7번은 방향을 확인하지 못해 추정 입구 하나를 남겼다.
- **개봉**: 지도 윤곽(OSM 249675076)의 마디를 따라 남북 양쪽에 상가 정면, 물러난 부분과 지붕 위 역명판, 모서리가 트인 황갈색 건물과 초록 원기둥, 주황 차양, 파란 줄이 있는 흰 벽의 계단을 세웠다. 근거는 사진 18970·26604·27059·30904이다. 1·2번 출구 점은 윤곽의 홈에 맞추어 10 m와 3 m 옮겼다. 앱의 역사가 상자 하나라 앞뒤 단차는 실제보다 얕고, 층 높이는 앱의 선로 높이에 맞춰 늘렸다. 가게 이름은 넣지 않았다. 역사 지붕은 2.2 m 낮췄다.
- **송탄**: 지도 윤곽(OSM 395045912)의 남쪽 면에 주황 띠를 두른 판벽, 주황 기둥의 현관, 이름을 단 활 모양 지붕의 유리 등롱을 세우고, 그 앞 선로 위에 광장(878532949)과 회차로, 양옆 지붕 있는 보행로, 검은 기둥을 놓았다. 동쪽 벽을 따라 1번 출구 계단과 탑을 세웠다. 근거는 사진 25517·28174·47152·47153·47156이다. 3번 출구는 땅이 아니라 이 광장에 있어 드나드는 출구 목록에서 뺐다. 광장과 앞 도로 다리의 이음, 2·4번 계단, 동쪽 계단의 폭과 기둥은 추정이거나 아직 짓지 않았다.
- **봉명**: 지도 윤곽(OSM 472154930)에서 차돌로를 보는 면에 높은 유리벽과 튀어나온 흰 지붕, 양 끝의 파란 유리, 흰 처마 띠 밑으로 물러난 1층, 자전거 지붕, 오른쪽으로 내려가는 지붕 있는 계단을 세웠다. 이 면이라는 근거는 1번 출구의 지도 점과 사진 속 4차로 길이다. 높이는 어림이고 계단의 길이와 지붕 밑 구조는 추정이다.
- **온양온천 정면**: 지도 윤곽(OSM 474745255)의 광장 쪽에 둥근 흰 난간, 띠창, 드러난 철관 트러스와 흰 처마, 역명 글자를 온 길이로 세우고, 그 밑에 짙은 돌 1층과 유리 2층, 초록 승강기 탑, 유리 차양 아래의 1번 출구를 두었다. 광장 바닥은 475997344의 자리에 붉은색과 옥색 띠로 깔았다. 길이는 사진 속 트러스 칸(8 m로 봄)으로 어림했다. 짙은 벽 오른쪽의 창 배열과 남쪽 면은 사진이 없어 추정이다.
- **남영**: 한강대로77길을 넘는 초록 철교를 세웠다. 높은 옆판과 역 이름판, 휜 받침이 달린 기둥 두 줄, 양쪽의 둥근 보행 통로, 다리 밑 1번 출구의 흰 정면과 은색 기둥은 사진을 따랐다. 길은 OSM 645881639, 정면은 619341332의 자리다. 높이는 통과 높이 3.8 m 표지로 어림했고, 기둥의 수와 통로의 폭은 추정이다. 승강장 바닥에는 문마다 앞에 가로 1.7 m, 길이 2.7 m의 무늬가 있다. 양옆 두 줄은 적갈색 판이고 가운데는 회색이며 양 끝 줄은 섞여 있다(사진 471, 47567, 크기는 판 수로 센 추정).
- **대방, 병점의 바닥**: 대방은 점자블록 안쪽이 0.2 m쯤 되는 짙은 압착 타일이고 가장자리만 판석이다(476). 병점은 승강장 한가운데에 문마다 판석 네 장 폭의 갈색 네모가 있고 그 안의 네 장은 회색이다(800). 타일과 판석의 크기는 점자블록과 견준 추정이다.
- **소사**: 선로 남쪽 광장에 회색 처마를 두른 낮은 유리 대합실과 앞으로 나온 1번 출구의 유리 문간, 왼쪽의 회색 판벽 건물을 세웠다. 문간은 지도의 1번 출구 점(3406758794)에 두고 크기는 사진 속 사람과 문으로 어림했다. 대합실과 회색 건물이 어디까지 뻗는지는 추정이다. 2번과 3번 출구는 아직 만들지 않았다.
- **청산**: 지도 윤곽(OSM 1082920058)의 동남쪽 긴 벽에 베이지 판과 비스듬히 만나는 짙은 회색 돌벽, 유리 승강기 탑, 버스 쉼터, 승강장 창 위로 젖혀진 회색 지붕과 길가의 파란 이름 기둥을 세웠다. 이 면이라고 본 근거는 2번 출구의 지도 점과 정면 사진의 햇빛 방향이다. 높이는 어림이다.
- **배방**: 섬식 두 개의 안쪽 두 홈에만 안전문이 있고 바깥쪽은 난간이다([승강장](https://m.blog.naver.com/qkrtmdwns0x/222898539801)). 지도의 노선은 바깥 대피선을 지나지만 사진을 따랐다. 그래서 모델의 선로는 실제보다 옆으로 약 10m 옮겨져 있다.
- **탕정**: 단식 두 개는 맞다. 두 선로를 덮던 박공을 걷고, 바깥벽 쪽 기둥에서 선로 쪽으로 뻗은 지붕과 높이 약 0.9m의 흰 처마판으로 바꿨다. 선로 위는 트여 있다([승강장](https://m.blog.naver.com/qkrtmdwns0x/222898531305)).
- **온양온천**: 승강장이 넷이다. 전철은 가운데 두 개 사이에 서고 바깥 두 개는 장항선의 낮은 승강장이다([승강장](https://commons.wikimedia.org/wiki/File:2009-09-25_-_Panorama_of_Onyang_Oncheon_Station_Platform.jpg), [대합실](https://m.blog.naver.com/qkrtmdwns0x/222898553007)). 네 승강장을 둥근 지붕 하나가 덮는다. 바깥 승강장 폭 5.6m와 대피선 위치는 추정값이다.

도봉산의 바깥쪽 홈에는 안전문 대신 난간이 있고, 난간은 문 자리마다 사슬로 끊긴다([승강장 2018](https://commons.wikimedia.org/wiki/File:Korail-113-Dobongsan-station-platform-20181122-124704.jpg)). 시각표에서 완행이 경원 급행을 먼저 보내는 평일 네 편성은 이 대피선에 세운다. 그때 사슬을 걷는 것은 추정이다.

회기의 1호선은 섬식 하나를 두 방향이 함께 쓴다. 두 번째 섬은 경의중앙선·경춘선 승강장이다([승강장](https://commons.wikimedia.org/wiki/File:Hoegista02.jpg)). 두 줄 기둥은 베이지 덮개를 씌운 지름 약 0.6m의 원기둥이다.

명학과 신이문의 기둥은 붉은 띠 사이에 노란 띠가 있다. 명학은 역사 계단을 지난 첫 기둥만 띠 없는 굵은 원기둥이다([명학](https://commons.wikimedia.org/wiki/File:20260707_%EB%AA%85%ED%95%99%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg)). 사진에서 그 기둥의 정확한 자리는 알 수 없어 추정했다.

기둥 띠는 역마다 단수와 색이 달라 `gyeongin.ts`의 `tiers`에 높이와 폭을 적었다. 녹천은 주황 위에 노랑([녹천](https://commons.wikimedia.org/wiki/File:Korail-117-Nokcheon-station-platform-20181126-142406.jpg)), 남영은 은빛 기둥의 위·가운데·밑에 파랑([남영](https://blog.hamatokotan.com/station/kr/namyeong/)), 송내는 빨강 한 줄([송내](https://commons.wikimedia.org/wiki/File:20140515_%EC%86%A1%EB%82%B4%EC%97%AD_%EC%8A%A4%ED%81%AC%EB%A6%B0%EB%8F%84%EC%96%B4.jpg)), 주안은 노랑·자주·노랑([주안](https://commons.wikimedia.org/wiki/File:Q497944_Juan_A07.jpg)), 도화는 주황과 자주([도화](https://m.blog.naver.com/qkrtmdwns0x/224384790903)), 화서는 노랑·빨강·노랑의 좁은 띠다([화서](https://commons.wikimedia.org/wiki/File:Hwaseo_Station_column.jpg)). 오산 역사 밑 기둥은 한 면에 큰 판 한 장씩이고 위쪽에 붉은 띠가 있다([오산](https://commons.wikimedia.org/wiki/File:20260905_%EC%98%A4%EC%82%B0%EC%97%AD_%EC%A0%84%EC%B2%A0_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg)). 높이와 폭은 사진에서 어림한 값이다.

## 대방과 신길의 세 승강장

두 역에는 승강장이 셋 있다. 동인천 급행만 서는 1번 단식, 용산 급행 2번과 인천·신창 방면 3번이 함께 쓰는 섬식, 서울 방면 4번 단식이다([대방](https://commons.wikimedia.org/wiki/File:Daebang_Stn._Platform.jpg), [신길](https://commons.wikimedia.org/wiki/File:20230711_%EC%8B%A0%EA%B8%B8%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [신길 1번](https://m.blog.naver.com/correctgame/224519523854), [신길 4번](https://m.blog.naver.com/correctgame/224521069548)). 예전에는 완행 두 선로의 바깥에 단식 두 개만 있었다. 배치는 `src/scene/daebang-platforms.ts`에 있다.

- 섬의 폭은 대방 8.8m, 신길 11.6m다. 지도에서 승강장 가운데의 급행·완행 선로 간격(12.3m, 15m)에서 얻었다.
- 1번 승강장의 폭은 대방 5.5m, 신길 3.6m로 사진에서 어림했다.
- 신길 역사는 지도 윤곽(OSM 315262460)을 따라 선로 위에 세웠다. 연두색 돌판과 짙은 초록 띠, 남쪽 1번 출구의 유리 지붕, 서쪽 2번 출구의 두 칸 문은 사진을 따랐고 높이는 문 크기로 어림했다. 승강장으로 내려가는 팔 셋은 만들지 않았고, 영등포로 다리와 2번 출구 앞 바닥은 이어지지 않는다. 앱의 땅은 실제 광장보다 두 층쯤 낮아, 1번 출구 앞에 같은 돌의 아랫단과 땅 높이의 문을 지어냈다.
- 지도의 급행 두 선로는 간격이 2.7m로 겹칠 만큼 가깝고 승강장 끝에서 완행 쪽으로 9m까지 다가온다. 승강장 옆에서만 4.3m 간격으로 옮기고 230m 밖에서 지도의 자리로 되돌린다.
- 대방 바닥은 회색 네모 판석이고 문 앞의 점자블록까지 황토색이다([2025년 승강장](https://commons.wikimedia.org/wiki/File:20250517_1%ED%98%B8%EC%84%A0_%EB%8C%80%EB%B0%A9%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg)). 전에는 거의 검은 작은 블록에 문 앞만 분홍 블록이었다([이전 승강장](https://commons.wikimedia.org/wiki/File:Daebang_Stn._Platform.jpg)). 2025년 사진은 섬만 보여 주므로 단식 두 승강장도 같이 깔았다고 추정했다.
- 대방은 기둥 한 줄, 신길은 섬에 두 줄이고 단식 승강장에 한 줄이다. 대방 단식 승강장의 바깥벽은 줄눈을 맞춰 쌓은 흰 블록(1.4m) 위에 짙은 창틀의 미닫이창이 있고, 6m마다 선 옅은 녹색 기둥이 창 위의 깊은 처마보를 받친다([벽](https://blog.hamatokotan.com/station/kr/daebang/)).

석계는 두 선로가 섬식 승강장 하나를 함께 쓴다([승강장](https://commons.wikimedia.org/wiki/File:1%EC%84%9D%EA%B3%84%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.JPG), OSM 425371597·624711395). 광운대는 서울 방면 열차만 2·3번 섬식 승강장에 서고, 의정부 방면은 1번 단식 승강장에 선다([승강장](https://commons.wikimedia.org/wiki/File:Korail-119-Kwangwoon-university-station-platform-20181122-123400.jpg), OSM 624711397·425545580·425545581). 광운대의 맞은편 승강장과 유치선 배치는 단순하게 그린 모델이다. 석계의 세로 줄무늬와 신이문의 격자 바닥은 사진에서 보이는 줄 수로 간격을 정했다([신이문](https://commons.wikimedia.org/wiki/File:Korail-121-Sinimun-station-platform-20180914-094326.jpg)).

외대앞은 섬식 하나에 단식 하나를 덧붙인 역이다([설명](https://ko.wikipedia.org/wiki/외대앞역)). 신이문 방면은 바깥에 덧붙인 1번에서, 회기 방면은 가운데 섬의 2번에서 탄다. 섬의 1번 선로 쪽은 난간으로 막혀 있고, 난간 너머로 건너편 안전문이 보인다([섬](https://blog.hamatokotan.com/station/kr/hankukunivofforeignstudies/), [1번](https://commons.wikimedia.org/wiki/File:Korail-122-Hankuk-university-of-foreign-studies-station-platform-20180914-085450.jpg), [1번에서 본 섬](https://commons.wikimedia.org/wiki/File:122hwigyeong.jpg)). 두 선로는 지도에서 8.5m 떨어져 있어 모델도 8.5m로 맞췄다. 섬의 폭은 5.2m다. 예전 모델은 4.3m 간격의 두 선로 바깥에 단식 두 개를 두었다.

## 수원의 네 승강장

수원 지상역은 4면 8선이다. 1호선은 바깥쪽의 높은 섬 두 개를, 일반열차는 그 사이의 낮은 섬 두 개를 쓴다. 1번 선에는 승강장이 없어 번호가 2번에서 시작한다([승강장 설명](https://ko.wikipedia.org/wiki/수원역)). 예전 모델은 1호선 섬 둘을 붙여 놓고 일반열차 승강장을 그리지 않았다. 배치는 `src/scene/wide-yards.ts`에 있다.

- 신창 방면 선로에서 잰 지도의 선로 위치는 0, 14, 19, 31, 37, 48, 52, 64m다. 모델은 1호선 두 선로를 64.2m 벌린다. 섬의 폭을 다른 역과 같게 두어 안쪽 선로는 12.2m와 52.0m에 온다. 네 번째 일반 선로는 이 선로와 4.3m가 되도록 최대 3m 옮긴다.
- 화서 쪽 540m부터 벌어지고 세류 쪽 760m에서 되돌아온다. 가운데 두 본선은 세류 쪽 650m에서 2복선의 안쪽 두 선로와 이어지며 일반열차가 이 길로 다닌다. 화서 쪽은 300m까지만 그린다.
- 낮은 승강장의 높이 0.5m와 길이 385m, 지붕의 모양과 높이는 추정이다. 흰 기둥의 청록 밑동, 두 줄 형광등은 [선로 건너편에서 찍은 사진](https://m.blog.naver.com/qkrtmdwns0x/222782572073)에서 읽었다.
- 1호선 승강장 지붕은 초록 활 모양 보에 골판을 얹은 형태다([승강장 끝](https://commons.wikimedia.org/wiki/File:Q54306_Suwon_A10.jpg)).
- 지도의 역사 외곽은 두 번째 일반 선로 부근까지만 있다. 네 섬으로 내려가는 계단이 있으므로 서쪽 섬 위까지 넓혔다. 넓힌 부분은 추정이다.
- 상행 완행은 주로 8번에 선다고 한다. 지도의 운행 노선은 9번 선로를 지나므로 9번에 세운다.

## 동인천 다리와 남쪽 건물
선로 네 가닥 위로 푸른 트러스에 유리를 끼운 다리가 지나고, 승강기 탑이 남쪽 섬의 지붕 위로 솟는다([승강장](https://commons.wikimedia.org/wiki/File:Korail_Gyeongin_Line_Dongincheon_Station_Platform_Guro_Direction.JPG), [답사](https://blog.hamatokotan.com/station/kr/dongincheon/)). 남쪽 광장에는 미색 벽과 주황 모서리, 볼록한 지붕의 유리 현관이 붙은 옛 백화점 건물이 있다([남쪽 정면](https://commons.wikimedia.org/wiki/File:Dongincheon_Station.JPG)). 두 자리는 OpenStreetMap 건물 외곽선이고, 높이는 사진 속 문과 자동차로 어림했다. 탑의 아랫부분은 사진에 보이지 않아 지붕 위까지만 만들었다. 지금 다리를 쓸 수 있는지는 확인하지 못했다.

## 오산·서정리·평택·성환의 네 승강장

네 역은 4면 6선이다. 바깥쪽 높은 섬 두 개는 1호선이, 가운데 낮은 섬 두 개는 일반열차가 쓴다([서정리](https://commons.wikimedia.org/wiki/File:202403_Tracks_at_Seojeong-ri_Station.jpg), [서정리 배선](https://m.blog.naver.com/jeon704/223699454012), [오산 2009](https://commons.wikimedia.org/wiki/File:Korail_Osan_Stn_20090621.JPG), [평택 6번](https://commons.wikimedia.org/wiki/File:202403_Nameboard_on_Platform_6_of_Pyeongtaek_Station.jpg), [성환](https://commons.wikimedia.org/wiki/File:Seonghwan_Station_Platform_20240720_%283%29.jpg)). 1호선은 섬의 안쪽인 2번과 7번에 선다([배선 설명](https://ko.wikipedia.org/wiki/서정리역)). 예전 모델은 높은 섬 두 개를 붙여 놓고 낮은 섬을 그리지 않았으며, 열차가 섬의 바깥쪽에 섰다. 배치는 `src/scene/wide-yards.ts`에 있다.

| 역 | 1호선 두 선로 | 옆 일반 선로까지 | 1번 / 8번 대피선까지 |
| --- | --- | --- | --- |
| 오산 | 21.0m | 8.35m | 11.2 / 10.0m |
| 서정리 | 19.7m | 7.7m | 11.9 / 12.5m |
| 평택 | 25.8m | 10.75m | 11.2 / 10.2m |
| 성환 | 23.6m | 9.65m | 9.5 / 9.8m |

- 값은 지도의 선로 간격을 승강장 구간에서 평균한 것이다. 실제 간격은 역 안에서 2~4m 달라지지만 모델은 일정하게 둔다. 대피선은 지도의 선로를 승강장 옆에 맞춰 옮겨 쓴다.
- 낮은 승강장의 높이 0.5m와 길이 244m, 녹색 날개 지붕의 높이는 추정이다. 지붕과 기둥의 모양은 서정리와 평택의 사진에서 읽었고 오산과 성환도 같은 모양으로 두었다.

## 화서의 쓰지 않는 승강장

화서는 3면 4선이다. 1호선은 바깥쪽 단식 두 개만 쓰고, 가운데 일반 선로 두 줄 사이에 쓰지 않는 승강장이 남아 있다([승강장](https://commons.wikimedia.org/wiki/File:Q54305_Hwaseo_A02.jpg), [가운데 화단](https://m.blog.naver.com/jeon704/222096891259)). 지금은 마른 풀과 둥글게 다듬은 나무가 서너 그루씩 뭉쳐 자란 화단이다. 지도에서 1호선 두 선로는 21.1m 떨어져 있어 모델도 그만큼 벌리고, 앞뒤 350m에서 2복선의 12.6m로 되돌린다. 화단의 높이와 나무 자리는 추정이다.

## 역별 근거

| 역 | 지붕 | 역사 | 사진 |
| --- | --- | --- | --- |
| 100-3 연천 | 두 줄 기둥, 가운데가 평평하고 양옆이 들린 지붕, 가운데 채광창 | 선로 위 | [승강장](https://commons.wikimedia.org/wiki/File:Q483790_Yeoncheon_05.jpg) · [역사](https://commons.wikimedia.org/wiki/File:Q483790_Yeoncheon_01.jpg) |
| 100-2 전곡 | 곧은 날개 | 선로 위 | [승강장](https://commons.wikimedia.org/wiki/File:Q483775_Jeongok_02.jpg) · [역사](https://commons.wikimedia.org/wiki/File:Q483775_Jeongok_01.jpg) |
| 100-1 청산 | 벽 쪽 기둥에서 선로로 올라가는 지붕, 유리벽 | 승강장 아래 대합실 | [승강장](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=4111) · [역사](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=4111) |
| 100 소요산 | 벽 쪽 기둥에서 선로로 올라가는 지붕, 유리벽 | 승강장 아래 대합실 | [승강장](https://commons.wikimedia.org/wiki/File:%EC%86%8C%EC%9A%94%EC%82%B0%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5_%EB%B6%81%ED%96%89.png) · [역사](https://commons.wikimedia.org/wiki/File:Korail_Gyeongwon_Line_Soyosan_Station.jpg) |
| 101 동두천 | 휜 날개, 섬식 두 개 | 선로 위 유리벽 역사 | [승강장](https://commons.wikimedia.org/wiki/File:Dgduchst01.jpg) · [다른 사진](https://commons.wikimedia.org/wiki/File:Dgduchst04.jpg) |
| 103 동두천중앙 | 반원 지붕, 어깨는 유리 | 승강장 아래 대합실 | [승강장](https://m.blog.naver.com/qkrtmdwns0x/222704799971) · [역사](https://commons.wikimedia.org/wiki/File:Dongducheonjungang_Station.jpg) |
| 104 지행 | 반원 지붕, 어깨는 유리 | 승강장 아래 대합실, 지붕 어깨에서 휘어 내려오는 정면 지붕 | [역사](https://commons.wikimedia.org/wiki/File:Jihaeng_Station.JPG) · [승강장](https://commons.wikimedia.org/wiki/File:Jihaeng_Station_Platforms.JPG) · [바깥](https://commons.wikimedia.org/wiki/File:Jihaeng_Station_-_Looking_North.JPG) |
| 105 덕정 | 둥근 지붕, 두 줄, 섬식 두 개 | 승강장 아래 대합실 | [승강장](https://commons.wikimedia.org/wiki/File:20210626_%EB%8D%95%EC%A0%95%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 106 덕계 | 두 선로를 덮는 둥근 지붕 | 승강장 아래 대합실 | [승강장](https://commons.wikimedia.org/wiki/File:Deokgye_Stn._Platform.jpg) |
| 107 양주 | 반원 지붕, 어깨는 골판 | 승강장 아래 대합실 | [승강장 2023](https://commons.wikimedia.org/wiki/File:20230617_%EC%96%91%EC%A3%BC%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 108 녹양 | 두 선로를 덮는 둥근 지붕 | 승강장 아래 대합실 | [승강장](https://commons.wikimedia.org/wiki/File:Nogyang-pf.jpg) |
| 109 가능 | 두 선로를 덮는 박공 | 승강장 아래 대합실 | [승강장](https://commons.wikimedia.org/wiki/File:109_Ganeung.jpg) |
| 110 의정부 | 곧은 날개 | 선로 위 역사와 백화점 건물 | [광장](https://commons.wikimedia.org/wiki/File:Uijeongbu_Station.JPG) · [승강장](https://commons.wikimedia.org/wiki/File:Q490234_Uijeongbu_A02.JPG) |
| 111 회룡 | 휜 날개 | 북쪽, 선로 위 | [승강장](https://commons.wikimedia.org/wiki/File:Q490254_Hoeryong_A02.JPG) |
| 112 망월사 | 두 선로를 덮는 박공, 타일 벽 | 승강장 아래 대합실 | [승강장](https://commons.wikimedia.org/wiki/File:Mangwolsa_Stn._platform.jpg) |
| 113 도봉산 | 휜 날개 | 승강장 아래 통로 | [승강장 2018](https://commons.wikimedia.org/wiki/File:Korail-113-Dobongsan-station-platform-20181122-124704.jpg) · [녹색 보](https://commons.wikimedia.org/wiki/File:Korail-Dobongsan-station-platform.jpg) |
| 114 도봉 | 두 선로를 덮는 박공, 타일 벽 | 승강장 아래 대합실 | [승강장](https://commons.wikimedia.org/wiki/File:%EB%8F%84%EB%B4%89%EC%97%AD_%EB%B0%A9%ED%95%99%EB%B0%A9%EB%A9%B4_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 115 방학 | 두 선로를 덮는 박공, 창 달린 벽 | 승강장 아래 대합실, 지붕 위 파란 낱글자 | [1번 출구 2018](https://commons.wikimedia.org/wiki/File:Korail-115-Banghak-station-entrance-1-20181126-131530.jpg) · [승강장](https://commons.wikimedia.org/wiki/File:Korail-115-Banghak-station-platform-20181126-132324.jpg) · [다른 사진](https://blog.hamatokotan.com/station/kr/banghak/) |
| 116 창동 | 곧은 날개, 섬식 두 개. 상업 건물 밑은 굵은 원기둥 한 줄과 드러난 철골 | 선로 위 상업 건물 | [승강장](https://commons.wikimedia.org/wiki/File:20260710_1%ED%98%B8%EC%84%A0_%EC%B0%BD%EB%8F%99%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) · [공사 중 전경](https://data.si.re.kr/photo/06J03102Dc62000) |
| 117 녹천 | 휜 날개 | 남쪽, 선로 위 | [승강장](https://commons.wikimedia.org/wiki/File:Korail-117-Nokcheon-station-platform-20181126-142406.jpg) |
| 118 월계 | 곧은 날개 | 남쪽, 선로 위 | [승강장](https://commons.wikimedia.org/wiki/File:Korail-118-Wolgye-station-platform-20181126-134020.jpg) |
| 119 광운대 | 곧은 날개, 서울 방면은 섬식 | 승강장 아래 통로 | [승강장](https://commons.wikimedia.org/wiki/File:Korail-119-Kwangwoon-university-station-platform-20181122-123400.jpg) |
| 120 석계 | 둥근 지붕, 두 줄, 섬식 | 승강장 아래 통로 | [승강장](https://commons.wikimedia.org/wiki/File:1%EC%84%9D%EA%B3%84%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.JPG) |
| 121 신이문 | 휜 날개, 벽돌 난간벽 | 선로 위. 타일 기둥은 바깥벽 쪽 | [승강장](https://commons.wikimedia.org/wiki/File:Korail-121-Sinimun-station-platform-20180914-094326.jpg) |
| 122 외대앞 | 곧은 날개, 섬식 하나와 바깥 단식 하나 | 남쪽, 선로 위 | [승강장](https://commons.wikimedia.org/wiki/File:Hankuk_Univ._of_Foreign_Studies_Stn-Platform.JPG) |
| 123 회기 | 섬식 하나, 둥근 지붕, 두 줄 | 선로 위 | [승강장](https://commons.wikimedia.org/wiki/File:20260801_1%ED%98%B8%EC%84%A0_%ED%9A%8C%EA%B8%B0%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) · [다른 사진](https://commons.wikimedia.org/wiki/File:Hoegista02.jpg) |
| 134 남영 | 휜 날개 | 승강장 아래 대합실 | [승강장](https://sta.nuttari.net/overseas/korea/gyeongbu/namyeong) |
| 138 신길 | 꺾인 지붕, 기둥 두 줄 | 승강장 아래 통로 | [승강장 2023](https://commons.wikimedia.org/wiki/File:20230711_%EC%8B%A0%EA%B8%B8%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 143 개봉 | 꺾인 지붕, 두 줄 | 선로 위 | [승강장 2024](https://commons.wikimedia.org/wiki/File:20240914_%EA%B0%9C%EB%B4%89%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) · [끝쪽](https://blog.hamatokotan.com/station/kr/gaebong/) |
| 144 오류동 | 꺾인 지붕, 두 줄 | 선로 위와 공원 데크 | [데크 아래](https://m.blog.naver.com/qkrtmdwns0x/224374262609) · [항공 2020](https://data.si.re.kr/photo/06G03203Db82000) · [선로 배치](https://data.si.re.kr/photo/06G03204Db32000) |
| 145 온수 | 곧은 날개, 한 줄 | 선로 위 | [승강장 2024](https://commons.wikimedia.org/wiki/File:20240608_1%ED%98%B8%EC%84%A0_%EC%98%A8%EC%88%98%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5_2.jpg) |
| 147 소사 | 곧은 날개, 한 줄, 양쪽 안전문 | 승강장 아래 대합실 | [승강장 2026](https://commons.wikimedia.org/wiki/File:20260703_1%ED%98%B8%EC%84%A0_%EC%86%8C%EC%82%AC%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) · [계단](https://m.blog.naver.com/qkrtmdwns0x/223330364983) |
| 149 중동 | 꺾인 지붕, 두 줄 | 선로 위, 타일 벽에 작은 네모 창 | [역사](https://commons.wikimedia.org/wiki/File:%EC%A4%91%EB%8F%99%EC%97%AD1.jpg) · [승강장](https://m.blog.naver.com/qkrtmdwns0x/224376616677) |
| 151 부개 | 곧은 날개, 한 줄 | 선로 위, 원형 타일 기둥 | [승강장](https://commons.wikimedia.org/wiki/File:Bugae_Station_%282%29.JPG) |
| 152 부평 | 꺾인 지붕, 채광판 | 선로 위 건물, 계단은 아래로 | [승강장](https://commons.wikimedia.org/wiki/File:Korail-Bupyeong_Station-Platform-2.jpg) |
| 156 주안 | 둥근 지붕, 두 줄 | 선로 위 건물, 계단은 아래로 | [승강장 2025](https://commons.wikimedia.org/wiki/File:20250703_1%ED%98%B8%EC%84%A0_%EC%A3%BC%EC%95%88%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 158 제물포 | 휜 날개, 한 줄 | 선로 위 | [승강장](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=4103) |
| 159 도원 | 휜 날개, 한 줄 | 선로 위 | [승강장](https://commons.wikimedia.org/wiki/File:%EB%8F%84%EC%9B%90%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 160 동인천 | 휜 날개, 채광판 | 승강장 아래 대합실, 선로 위 유리 트러스 다리 | [승강장](https://commons.wikimedia.org/wiki/File:Korail_Gyeongin_Line_Dongincheon_Station_Platform_Guro_Direction.JPG) |
| P142 가산디지털단지 | 꺾인 지붕, 두 줄 | 선로 위, 원형 타일 기둥 | [승강장](https://commons.wikimedia.org/wiki/File:Q54328_Gasan_Digital_Complex_A02.JPG) · [지붕 밑](https://blog.hamatokotan.com/station/kr/gasandigitalcomplex/) · [항공 2020](https://data.si.re.kr/photo/06H00205Db50000) |
| P143 독산 | 휜 날개, 네 갈래 강관 기둥 | 선로 위, 원형 타일 기둥 | [승강장 2026](https://commons.wikimedia.org/wiki/File:20261023_%EB%8F%85%EC%82%B0%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) · [대합실 밑](https://sta.nuttari.net/overseas/korea/gyeongbu/doksan) |
| P144 금천구청 | 곧은 날개 | 선로 위 | [승강장 2023](https://commons.wikimedia.org/wiki/File:20230711_%EA%B8%88%EC%B2%9C%EA%B5%AC%EC%B2%AD%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) · [항공](https://data.si.re.kr/photo/07H00301Dc52000%EC%A7%84%ED%99%94) |
| P145 석수 | 곧은 날개 | 남쪽 끝 | [항공 2020](https://data.si.re.kr/photo/06H02503Db62000) |
| P146 관악 | 곧은 날개 | 남쪽 끝 | [승강장 2023](https://commons.wikimedia.org/wiki/File:20230712_%EA%B4%80%EC%95%85%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| P147 안양 | 휜 날개, 끊기지 않는 형광등 한 줄 | 선로 위 유리벽 역사 | [승강장 2026](https://commons.wikimedia.org/wiki/File:20260707_%EC%95%88%EC%96%91%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) · [승강장 2023](https://commons.wikimedia.org/wiki/File:20230708_%EC%95%88%EC%96%91%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) · [광장](https://commons.wikimedia.org/wiki/File:Anyang_Station_%281%29.jpg) |
| P148 명학 | 휜 날개 | 북쪽 끝 | [지붕](https://commons.wikimedia.org/wiki/File:Q137202_Myeonghak_A01.jpg) |
| P150 군포 | 휜 날개, 채광판 | 선로 위 | [승강장](https://commons.wikimedia.org/wiki/File:Gunpo_Stn._Platform.jpg) |
| P151 당정 | 휜 날개 | 선로 위 | [승강장](https://www.joongboo.com/news/articleView.html?idxno=1153687) · [3번 출구](https://commons.wikimedia.org/wiki/File:Korail_Dangjeong_station_exit_3.jpg) |
| P152 의왕 | 곧은 날개, 보마다 둥근 등 | 선로 위 | [둥근 등](https://commons.wikimedia.org/wiki/File:Uiwang_Station_platform_sign.jpg) · [승강장](https://commons.wikimedia.org/wiki/File:1%ED%98%B8%EC%84%A0_uiwang_platform.JPG) · [역사](https://commons.wikimedia.org/wiki/File:Q54302_Uiwang_A01.jpg) |
| P153 성균관대 | 휜 날개 | 선로 위, 녹색 기와 | [승강장 2023](https://commons.wikimedia.org/wiki/File:20230712_%EC%84%B1%EA%B7%A0%EA%B4%80%EB%8C%80%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) · [역사](https://commons.wikimedia.org/wiki/File:Korail_Sungkyunkwan_University_Station_building.jpg) |
| P154 화서 | 곧은 날개, 벽돌 담, 가운데 화단 | 선로 위 | [승강장](https://m.blog.naver.com/sindorimstation/224406498271) · [역사](https://commons.wikimedia.org/wiki/File:Hwaseo_Station_-_Front.JPG) |
| P155 수원 | 휜 날개, 한 줄 | 선로 위 역사 | [승강장 2018](https://commons.wikimedia.org/wiki/File:Korail-P155-Suwon-station-platform-20181127-111254.jpg) · [광장](https://commons.wikimedia.org/wiki/File:SuwonStation.jpg) |
| P156 세류 | 휜 날개, 보마다 둥근 등 | 승강장 아래 통로 | [둥근 등](https://commons.wikimedia.org/wiki/File:Q54308_Seryu_A01.jpg) · [승강장 2019](https://commons.wikimedia.org/wiki/File:Korail-P156-Seryu-station-platform-20191021-150330.jpg) · [통로](https://m.blog.naver.com/jeon704/223850375752) |
| P157 병점 | 휜 날개 | 선로 위 | [승강장 2018](https://commons.wikimedia.org/wiki/File:Korail-P157-Byeongjeom-station-platform-20181127-104600.jpg) · [역사](https://commons.wikimedia.org/wiki/File:Byeongjeomsta.jpg) |
| P158 세마 | 곧은 날개 | 승강장 아래 대합실 | [올라가는 계단](https://m.blog.naver.com/qkrtmdwns0x/222898323209) |
| P159 오산대 | 곧은 날개 | 선로 위 | [승강장](https://m.blog.naver.com/qkrtmdwns0x/222898334402) · [역사](https://m.blog.naver.com/wjdrjsals25/224461636933) |
| P160 오산 | 곧은 날개, 높은 섬과 낮은 섬 두 개씩 | 선로 위 | [대합실](https://m.blog.naver.com/qkrtmdwns0x/222898361360) |
| P161 진위 | 곧은 날개 | 선로 위 | [역사](https://commons.wikimedia.org/wiki/File:Korail_Gyeongbu_Line_Jinwi_Station2.JPG) |
| P162 송탄 | 휜 날개 | 남쪽 | [승강장](https://commons.wikimedia.org/wiki/File:SongtanStationtraintoSeoul.jpg) · [역사](https://commons.wikimedia.org/wiki/File:Songtan_Station_Outside-06a.jpg) |
| P163 서정리 | 곧은 날개, 높은 섬과 낮은 섬 두 개씩 | 북쪽 | [승강장](https://commons.wikimedia.org/wiki/File:Seojeongri_station_metro.jpg) · [선로](https://commons.wikimedia.org/wiki/File:202403_Tracks_at_Seojeong-ri_Station.jpg) · [역사](https://commons.wikimedia.org/wiki/File:Korail_seojeong-ri_station.jpg) |
| P164 평택지제 | 곧은 날개 | 선로 위 | [승강장](https://commons.wikimedia.org/wiki/File:202403_Southbound_Line_1_Platform_of_PyeongtaekJije_Station.jpg) · [동쪽 역사](https://commons.wikimedia.org/wiki/File:202403_Eastern_Station_Building_of_Pyeongtaek-Jije.jpg) |
| P165 평택 | 휜 날개, 높은 섬과 낮은 섬 두 개씩 | 기존 육교 유지 | [승강장](https://commons.wikimedia.org/wiki/File:202403_Platform_1%2C2_of_Pyeongtaek_Station.jpg) |
| P166 성환 | 휜 날개, 높은 섬과 낮은 섬 두 개씩 | 선로 위, 녹색 둥근 지붕 | [승강장 2024](https://commons.wikimedia.org/wiki/File:Seonghwan_Station_Platform_20240720_%281%29.jpg) · [기둥머리](https://m.blog.naver.com/qkrtmdwns0x/222898468690) · [역사](https://commons.wikimedia.org/wiki/File:Seonghwan_Station.jpg) |
| P167 직산 | 휜 날개 | 선로 위 | [승강장](https://commons.wikimedia.org/wiki/File:Jiksan_Stn._platform.jpg) · [역사](https://commons.wikimedia.org/wiki/File:Jiksan_Station.jpg) |
| P168 두정 | 휜 날개 | 남쪽 끝, 둥근 지붕 | [승강장 2020](https://commons.wikimedia.org/wiki/File:%EB%91%90%EC%A0%95%EC%97%AD20200711_191300.jpg) · [선로 2008](https://commons.wikimedia.org/wiki/File:2008-11-08_-_Dujeong_Station_Tracks.JPG) · [역사](https://commons.wikimedia.org/wiki/File:Korail_Dujeong_station.jpg) |
| P169 천안 | 곧은 날개, 섬식 두 개 | 기존 육교 유지 | [승강장 2026](https://commons.wikimedia.org/wiki/File:20260725_%EC%B2%9C%EC%95%88%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| P170 봉명 | 곧은 날개 | 선로 위 | [승강장](https://commons.wikimedia.org/wiki/File:%EB%B4%89%EB%AA%85%EC%97%AD20200529_174640.jpg) · [역사](https://commons.wikimedia.org/wiki/File:Bongmyeong_Station2.jpg) |
| P171 쌍용 | 곧은 날개 | 승강장 아래 대합실 | [승강장](https://commons.wikimedia.org/wiki/File:%EC%8C%8D%EC%9A%A9%EC%97%AD20200529_194059.jpg) · [역사](https://commons.wikimedia.org/wiki/File:Ssangyong_korea_nazarene_univ_station.jpg) |
| P172 아산 | 섬식 둘과 네 선로를 덮는 박공, 유리벽 | 승강장 아래 대합실 | [승강장 2021](https://commons.wikimedia.org/wiki/File:20211209_%EC%95%84%EC%82%B0%EC%97%AD_1%ED%98%B8%EC%84%A0_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) · [역사](https://commons.wikimedia.org/wiki/File:AsanSta.jpg) |
| P173 탕정 | 벽 쪽 기둥에서 선로 쪽으로 뻗은 지붕, 흰 처마판 | 승강장 아래 대합실 | [승강장](https://commons.wikimedia.org/wiki/File:Tangjeong_station_platform_%282%29.jpg) |
| P174 배방 | 섬식 둘, 곧은 날개 | 선로 옆, 배가 나온 판벽 일곱 채. 왼쪽 넷이 낮고 여섯째가 가장 높다 | [승강장](https://commons.wikimedia.org/wiki/File:Baebang_Stn._platform.jpg) · [역사](https://commons.wikimedia.org/wiki/File:Baebang_Station.JPG) |
| P176 온양온천 | 승강장 넷을 덮는 둥근 지붕, 유리벽 | 승강장 아래 대합실 | [승강장 2009](https://commons.wikimedia.org/wiki/File:2009-09-25_-_Panorama_of_Onyang_Oncheon_Station_Platform.jpg) · [역사](https://commons.wikimedia.org/wiki/File:NewOnyangOncheonSta.jpg) |
| P177 신창 | 곧은 날개 | 승강장 아래 통로 | [승강장](https://commons.wikimedia.org/wiki/File:%EC%8B%A0%EC%B0%BD%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.JPG) · [다른 쪽](https://blog.hamatokotan.com/station/kr/sinchang/) |
| P157-1 서동탄 | 곧은 날개 | 기존 육교 유지 | [승강장](https://commons.wikimedia.org/wiki/File:Korail-P157-1-Seodongtan-station-platform-20191021-153142.jpg) · [역사](https://commons.wikimedia.org/wiki/File:2011-04-29_-_Seodongtan_Station.jpg) |

사진에는 안전문이 생기기 전이나 역사를 고치기 전 모습이 섞여 있다. 상점 이름과 광고는 옮기지 않았다.

연천역은 지도에서 1·2번 승강장이 한 섬으로 붙어 있고 사진에도 양쪽에 안전문이 있다. 바깥에 옛 승강장이 하나 더 있어 상대식으로 잘못 읽던 것을 섬식으로 바로잡았다.

## 방면판과 배선 받침

`src/seoul/line1-boards.ts`는 코레일 구간 승강장 천장에 가로로 걸린 방면판의 글자, 바탕색, 번호 모양을 역별로 담는다. `src/scene/stations/direction-boards.ts`가 섬식 승강장에서는 양쪽 선로에 하나씩 걸고, 화살표가 앞뒤 어느 면에서 읽어도 그 선로를 가리키게 한다.

- **읽은 글자**: 승강장 사진에 찍힌 판을 읽었다. 경인선은 "구로·서울·연천"과 "부평·주안·인천", 안쪽 선로는 역에 따라 "용산 급행"이나 "급행열차 통과선"이다([개봉](https://m.blog.naver.com/qkrtmdwns0x/224372829130), [오류동](https://m.blog.naver.com/qkrtmdwns0x/224374262609), [송내](https://m.blog.naver.com/qkrtmdwns0x/224376629061), [간석](https://m.blog.naver.com/qkrtmdwns0x/224383620188)). 경원선 양주 북쪽은 "의정부 서울 인천"이다([동두천](https://m.blog.naver.com/qkrtmdwns0x/223307695927)). 연천·전곡·청산·구일·간석처럼 남색 새 판을 쓰는 역은 바탕을 달리했다([연천](https://m.blog.naver.com/qkrtmdwns0x/223295330278), [구일](https://m.blog.naver.com/qkrtmdwns0x/224372815649)). 주안의 인천 방면 섬은 "4 제물포 인천"과 "동인천(특급·급행) 3"을 남색 판 한 장에 이어 적는다([승강장](https://commons.wikimedia.org/wiki/File:20250703_1%ED%98%B8%EC%84%A0_%EC%A3%BC%EC%95%88%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg)).
- **추정**: 한쪽 방향 판만 찍힌 역의 반대쪽은 앞에 남은 주요 역 이름으로 채웠다. 경인선 인천 방면은 개봉 사진 한 장을 기준으로 했다. 한자와 급행 시각 안내는 뺐고, 매다는 간격과 높이는 공용 모델이다.
- **배선 받침**: 지붕 보를 따라가는 상아색 받침에 구멍 세 줄을 냈다([송내](https://m.blog.naver.com/qkrtmdwns0x/224376629061), [역곡](https://m.blog.naver.com/qkrtmdwns0x/224374276892)). 구멍 크기는 사진 추정이다.

## 역 앞에서 본 정면

`stations/street_face.rs`의 `StreetFace`는 광장에 선 사람을 기준으로 잰다. 정면 가운데에서 오른쪽이 `a`, 벽에서 앞으로가 `v`, 포장에서 위로가 `y`다. 열차의 방향과 선로의 어느 쪽인지는 이 안에서 정리하므로 어느 계통, 어느 방향으로 지나가도 같은 건물이 선다. 길이는 지도(OSM) 외곽선을 따랐고 높이는 문, 층, 차의 크기로 어림한 추정값이다. 상호와 광고는 지어낸 것이다.

| 역 | 만든 것 | 근거 | 추정 |
|---|---|---|---|
| 인천 | 2층 역사, 별관, 붉은 광장, 화강석 기관차 | 2019~2023년 광장 사진 | 높이, 화단과 나무의 자리 |
| 부평 | 북쪽 유리벽과 돌 받침, 금빛 아치, 계단탑, 둥근 지붕 줄. 남쪽 시장의 열린 계단과 큰 역명판 | 북쪽 사진, 2013년 남쪽 사진 | 본채의 깊이 62 m, 층 높이, 남쪽의 지금 모습 |
| 동인천 | 북쪽 4번 출구의 탑, 차양, 부조 | 북쪽 사진 | 선로를 따라 놓인 자리 |
| 안양 | 초록 유리 살 정면, 렌즈꼴 차양과 기운 기둥, 흰 막 지붕, 북쪽의 검은 상가 건물 | 2020~2023년 사진, OSM 380073456 | 상가 건물의 높이 38 m |
| 수원 | 동쪽의 돌 벽, 파란 유리 틈, 오목한 판벽과 유리 원통. 서쪽의 주차 층과 트러스, 환승센터 쪽 통로 | 사진과 OSM 316509661 | 높이 27 m, 남쪽 건물의 높이 19 m, 서쪽 통로의 길이 |
| 평택 | 흰 판 탑과 정면, 초록 유리 띠, 고리를 두른 계단탑, 소나무 화분 | 사진과 OSM 1009489097(11층) | 높이 47 m, 북쪽 건물의 높이 21 m |
| 도봉산 | 1호선에서 보이는 선로 위 역사와 7호선 지붕. 도로 쪽 역명과 유리 탑 | 항공 사진과 도로 쪽 사진, OSM 201236014·201236015 | 7호선 선로가 1호선보다 1.2 m 높다는 값 |
| 부천 | 북쪽 상가의 아치 지붕, 유리 홈과 반원 창, 상점 줄, 나무 바닥 광장. 남쪽의 입체 트러스 차양 | 2025년 북쪽 밤 사진, 날짜 없는 남쪽 사진, OSM 191947328(8층) | 높이, 벽의 밝은 색(밤 사진뿐), 남쪽 차양의 자리 |
| 송내 | 북쪽의 버스 환승 데크와 역명 상자, 막 지붕. 남쪽의 다섯 아치 유리와 차양 | 북쪽 사진 3장, 날짜 없는 남쪽 사진, OSM 1113337742 | 데크 높이 6.6 m, 막 지붕의 칸 수, 남쪽의 지금 모습 |
| 오산대 | 동쪽 광장의 격자 틀 정면, 유리 날개, 살대를 두른 육교, 둥근 등 | 2017년 사진과 날짜 없는 사진, OSM 624401435·521771193 | 높이 13.2 m와 10.6 m, 육교 끝 계단, 선로 쪽 벽의 자리(계단 문이 들어가도록 14.4 m) |
| 평택지제 | 동쪽의 흰 틀, 분홍 돌벽과 기운 창, 낮은 흰 받침, 오른쪽 출입구, 지붕 위 역명판 | 2024년 동쪽 사진, OSM 395264021(동쪽 벽 37 m) | 높이, 틀의 깊이, 받침의 문 자리 |
| 의왕 | 동쪽 거리의 베이지 판벽과 띠창, 북쪽 모서리의 주황 띠 원통과 둥근 유리, 남쪽에서 오르는 지붕 덮인 계단 | 동쪽 사진 3장(날짜 없음), OSM 454488188(길이 34 m) | 층에 맞춘 높이, 앞마당 시계 |
| 용산 | 광장의 유리 원통, 양옆 상가 건물, 계단과 에스컬레이터, 기둥 위 긴 차양, 고리 조형물 | 2020~2025년 사진, OSM 492705276·492723094·492722395 | 두 상가 건물의 높이 46 m와 39 m, 차양과 조형물의 자리 |

승강장 지붕의 윗면은 2024~2025년 항공 사진의 색을 따른다. 도봉산은 밝은 회색(2014년 사진에서는 파란색), 도봉은 파란 판과 누런 채광판, 금천구청은 역사 둘레가 파란색이고 바깥쪽이 적갈색이다. 금천구청에서 색이 바뀌는 자리(역 가운데에서 70 m)는 추정값이다.

수원과 안양에서는 승강장의 계단이 대합실 끝벽으로 올라간다. 그래서 옆 건물이 선로를 덮는 부분을 계단 앞에서 끊었다. 실제로는 이어져 있다.

## 역사 바깥과 승강장 비품

- **지붕 위 역명판**: 역 지붕의 파란 판에 "○○역"과 영문을 적었다([개봉](https://commons.wikimedia.org/wiki/File:%EA%B0%9C%EB%B4%89%EC%97%AD.jpg), [온수](https://commons.wikimedia.org/wiki/File:%EC%98%A8%EC%88%98%EC%97%AD3.jpg), [월계](https://commons.wikimedia.org/wiki/File:Wolgye_Station_118.jpg)). 사진에서 판을 확인한 역에만 세운다. 크기는 추정이다.
- **벽과 1층**: `src/scene/stations/hall-front.ts`가 선로 위 역사의 1층을 기둥 사이 유리창, 가운데 유리문, 번호와 이름을 적은 파란 띠로 나눈다([소요산](https://commons.wikimedia.org/wiki/File:Korail_Gyeongwon_Line_Soyosan_Station.jpg), [덕계](https://commons.wikimedia.org/wiki/File:Deokgye_Station.jpg), [석계](https://commons.wikimedia.org/wiki/File:Korail-120-Seokgye-station-entrance-1-6-20180914-095506.jpg), [신길](https://commons.wikimedia.org/wiki/File:230327Singil.jpg)). 벽에는 1.2×0.8m 판 이음매를 냈다([동암](https://commons.wikimedia.org/wiki/File:%EB%8F%99%EC%95%94%EC%97%AD_2%EB%B2%88%EC%B6%9C%EA%B5%AC%EC%AA%BD.jpg), [백운](https://commons.wikimedia.org/wiki/File:%EB%B0%B1%EC%9A%B4%EC%97%AD_%EC%97%98%EB%A6%AC%EB%B2%A0%EC%9D%B4%ED%84%B0.jpg), [회기](https://commons.wikimedia.org/wiki/File:Hoegi_Station_1.JPG)). 창 간격과 문의 자리는 공용 모델이라 역마다 실제와 다르다. 출입구 번호는 적지 않았다.
- **승강장 아래 역사**: 소요산·보산·동두천중앙·지행·덕정·덕계·양주·녹양·가능·망월사·도봉·방학과 세마·쌍용·탕정·배방은 선로가 높은 곳에 있고 역사가 그 아래에 있다. `src/scene/stations/under-station.ts`가 옆벽과 광장 쪽 정면을 그린다. 지행은 흘러내리는 금속 지붕([정면](https://commons.wikimedia.org/wiki/File:Jihaeng_Station.JPG), [북쪽 전경](https://commons.wikimedia.org/wiki/File:Jihaeng_Station_-_Looking_North.JPG)), 동두천중앙은 흰 아치([정면](https://commons.wikimedia.org/wiki/File:Dongducheonjungang_Station.jpg)), 덕계·가능·도봉은 기둥 위의 긴 벽([덕계](https://commons.wikimedia.org/wiki/File:Deokgye_Station.jpg), [가능](https://commons.wikimedia.org/wiki/File:Ganeung_stn.png), [도봉](https://commons.wikimedia.org/wiki/File:Dobong_Station_Jan_2006.jpg)), 나머지는 유리 아래층 위의 넓은 판벽이다([소요산](https://commons.wikimedia.org/wiki/File:Korail_Gyeongwon_Line_Soyosan_Station.jpg), [덕정](https://commons.wikimedia.org/wiki/File:Deokjeong_Station.jpg), [양주](https://commons.wikimedia.org/wiki/File:Yangju_Station.jpg), [녹양](https://commons.wikimedia.org/wiki/File:Nogyang_stn.jpg), [망월사](https://commons.wikimedia.org/wiki/File:Mangwolsa_Station.jpg)). 앞뒤 길이와 정면이 나온 쪽은 지도의 역 건물 외곽에서 얻었다. 망월사는 주황 판벽이 한쪽으로 둥글게 올라가고, 세마는 아치 셋이 뚫린 돌 문간이며([세마](https://commons.wikimedia.org/wiki/File:Semasta.jpg)), 방학은 단층 문간이다([방학](https://commons.wikimedia.org/wiki/File:Korail-115-Banghak-station-entrance-2-20181126-131338.jpg)). 높이, 창 배열, 정면의 폭은 추정이고 뒤쪽 출입구는 그리지 않았다.
- **역명 기둥**: 역 앞 광장의 파란 세로 기둥이다([덕정](https://m.blog.naver.com/qkrtmdwns0x/222704807379), [양주](https://m.blog.naver.com/qkrtmdwns0x/222704815788)). 사진에서 본 11개 역의 정면 옆에 세웠고 자리와 높이 5.7m는 추정이다.
- **쌍용·방학 글자**: 쌍용은 가운데 창 위를 덮은 흰 살대판에 파란 글자를 붙인다([쌍용](https://commons.wikimedia.org/wiki/File:Ssangyong_korea_nazarene_univ_station.jpg)). 방학은 문간 지붕 앞쪽 받침대에 낱글자를 세운다([방학](https://commons.wikimedia.org/wiki/File:Korail-115-Banghak-station-entrance-1-20181126-131530.jpg)). 크기와 자리는 추정이다.
- **방학 세 출구**: 1번과 2번은 승강장 북쪽 끝의 낮은 문간으로 둑의 벽을 따라 북쪽을 본다. 1번 지붕에 낱글자, 길 쪽 벽에 열차 그림이 있다([1번](https://commons.wikimedia.org/wiki/File:Korail-115-Banghak-station-entrance-1-20181126-131530.jpg)). 3번은 남쪽 끝 길가의 낮은 역사로, 모퉁이 유리와 흰 난간벽, 개찰구가 보이는 열린 칸, 흰 계단탑이 이어진다. 출구 자리는 OSM 점([1번](https://www.openstreetmap.org/node/3404991204), [2번](https://www.openstreetmap.org/node/3404991205), [3번](https://www.openstreetmap.org/node/3404991206))이고, 3번 정면은 앱의 차도와 겹치지 않게 지도의 건물 선에서 2m 안쪽에 두었다. 크기는 모두 사진에서 문과 견준 추정이다. 계단탑에서 승강장까지 잇는 벽은 사진에 없는 추정이다.
- **간석·제물포**: 간석은 분홍빛 갈색 벽돌 벽이고, 선로에서 벗어난 쪽 벽 밑에 하늘색 아치 보가 벽돌 기둥 위로 이어진다([간석](https://commons.wikimedia.org/wiki/File:%EA%B0%84%EC%84%9D%EC%97%AD_2%EB%B2%88%EC%B6%9C%EA%B5%AC%EC%AA%BD.jpg)). 제물포는 1번 출구 정면 바로 뒤에 초록 유리 원통이 솟는다([제물포](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=4103)). 아치 간격 7.3m와 원통 높이 11m는 추정이다.
- **가산디지털단지 역사**: 선로 위 역사는 낮은 한 층이고 지붕 가운데가 파랗다. 동쪽 길가에는 미색 계단 덮개가 꺾이며 오르내리고, 초록 유리 승강기 탑 둘과 1번 출구의 둥근 유리 덮개 계단이 붙는다([길가 정면 2020](https://data.si.re.kr/photo/06H00201Db70000), [위에서 2020](https://data.si.re.kr/photo/06H00205Db50000), [건너편 위에서](https://data.si.re.kr/photo/05H00301Dc7000), [다른 때의 정면](https://blog.hamatokotan.com/station/kr/gasandigitalcomplex/)). 서쪽 광장 쪽은 기둥 위의 긴 유리 벽이다([서쪽](https://commons.wikimedia.org/wiki/File:Gasan_digital_complex_station.jpg)). 승강장 지붕 끝에는 주황 띠가 있다. 지도 외곽선은 역사와 계단을 합친 모양이라 역사 길이 28m, 높이와 탑의 자리는 사진 어림이다.
- **소사 계단**: 내려가는 계단통 안쪽은 분홍 타일, 바깥과 위는 옅은 화강석이다([승강장 2026](https://commons.wikimedia.org/wiki/File:20260703_1%ED%98%B8%EC%84%A0_%EC%86%8C%EC%82%AC%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg)). 실제 계단통은 모델보다 넓다.
- **부개 현관**: 역사의 인천 쪽 끝 모서리가 길과 선로 방향 두 쪽으로 트였다. 갈색 돌기둥, 파란 띠를 두른 지붕판, 그 위에 살을 댄 반원 덮개가 있고 안쪽에서 계단이 올라간다([1번 출입구](https://commons.wikimedia.org/wiki/File:%EB%B6%80%EA%B0%9C%EC%97%AD.jpg), [2번 출입구](https://commons.wikimedia.org/wiki/File:%EB%B6%80%EA%B0%9C%EC%97%AD2.jpg), [모서리](https://blog.hamatokotan.com/station/kr/bugae/)). 두 출입구 모두 사진에서 선로가 놓인 쪽으로 방향을 정했다. 깊이 8.4m와 높이는 추정이다.
- **백운 양옆**: 역사에서 동암 쪽 굴까지 승강장이 깎은 자리에 놓인다. 인천행 열차의 왼쪽은 담쟁이가 덮은 높은 벽, 오른쪽은 풀 비탈 위에 연두 관 울타리다([역 위 도로에서](https://commons.wikimedia.org/wiki/File:%EB%B0%B1%EC%9A%B4%EC%97%AD4.jpg)). 벽 높이 6m와 비탈 높이 4.3m는 추정이다.
- **주안 정면**: 북쪽 앞면은 길이 전체가 바깥으로 휘었다. 창이 거의 없는 타일 벽 위에 유리 띠와 넓은 처마가 있고, 가운데 유리 방 옆에서 원통 계단이 내려온다([정면](https://commons.wikimedia.org/wiki/File:Q497944_Juan_A06.jpg), [옆에서 본 정면](https://commons.wikimedia.org/wiki/File:Korail_Gyeongin_Line_Juan_Station.jpg)). 지도 외곽선은 곧은 네모라 앞으로 나온 6m는 사진 어림이다.
- **문간**: 중동([문간](https://commons.wikimedia.org/wiki/File:%EC%A4%91%EB%8F%99%EC%97%AD2.jpg))은 옥색 아치, 온수([1번 출입구](https://commons.wikimedia.org/wiki/File:Korail-145-Onsu-station-entrance-1-20191023-172338.jpg))는 타일 박공을 올렸고 안쪽에 청록색 칸막이가 있다. 폭은 중동 9.5m, 온수 13m, 깊이는 3.4m로 어림했다.
- **구일 위층**: 4번 승강장의 기둥과 창틀은 연한 청록, 천장은 남색이다([위층](https://commons.wikimedia.org/wiki/File:Korail_guil_station_platform_2nd_floor.jpg)). 아래층 섬 승강장도 양방향 역명판 위로 파란 골판이 보여([섬](https://commons.wikimedia.org/wiki/File:Guil_station.04.jpg)) 세 승강장 천장을 모두 파란색으로 두었다.
- **구일 1번 출구의 역사**: `scene/stations/guil_house.rs`. 지도에 외곽선이 없어 사진으로 자리를 정했다. [강 쪽](https://commons.wikimedia.org/wiki/File:%EA%B5%AC%EC%9D%BC%EC%97%AD.JPG)은 말뚝 위에 서고, [도로 쪽](https://commons.wikimedia.org/wiki/File:%EA%B5%AC%EC%9D%BC%EC%97%AD_%EC%97%AD%EC%82%AC.jpg)에는 창 두 줄이 있으며, [현관](https://commons.wikimedia.org/wiki/File:Korail_guil_station.jpg)은 남쪽의 보행교 끝을 본다. 길이 59 m와 층 높이는 말뚝 간격을 5.9 m로 보고 읽은 값이다. 도로와 역사 사이에는 지도의 산책로(682680243, 1278208808)를 따라 석축과 산울타리를 두른 둑을 놓고, 현관 앞에서 남쪽으로 내려간다. 바닥은 도로 위 4.2 m, 산책로는 그보다 2 m 아래로 어림했다. 깊이 18 m도 추정이고, 승강장과 보행교에는 아직 이어지지 않는다.
- **옥상 간판**: `scene/stations/roof_sign.rs`. 구일과 죽전의 사진에서 글자판은 약 2:1이고, 양 어깨가 낮은 상자에 붙는다. 폭 6.5 m는 구일의 말뚝 간격에서 읽었다. 지금은 구일에만 세운다.
- **쌍용 바닥**: 기둥 뒤쪽 바닥에 짙은 회색 테두리를 두른 네모가 줄지어 있다([승강장](https://commons.wikimedia.org/wiki/File:%EC%8C%8D%EC%9A%A9%EC%97%AD20200529_194059.jpg)). 간격 7.2m는 추정이다.
- **천안의 일반열차 승강장**: 1호선 섬 동쪽에 경부선 저상 섬 둘을 놓았다([건너편 승강장](https://commons.wikimedia.org/wiki/File:Cheonan_Station.jpg)). 자리는 지도 선로에서 50m마다 쟀고, 길이 260m는 추정이다.
- **병점**: 두 섬 사이로 경부선 본선 둘이 지난다. 지도에서 잰 두 1호선 선로의 간격 37m에 맞춰 섬을 벌렸다.
- **병점차량기지**: 서동탄으로 가는 선로 오른쪽 유치선은 선로마다 전주를 세우지 않고, 긴 격자 문형 전주가 여러 줄을 한 번에 넘는다. 줄 사이에는 풀이 자란다([차창 04:27](https://www.youtube.com/watch?v=t-geiZME6lo&t=267s)). 기둥은 지도 선로 사이의 빈틈에 놓았고, 50m 간격과 기둥 사이 거리는 추정이다. `src/scene/byeongjeom-yard.ts`가 지도 좌표로 담는다.
- **서동탄**: 흰 기둥이 회색 돌받침 위에 서고 섬 가운데를 따라 검은 바닥띠가 지난다([승강장](https://commons.wikimedia.org/wiki/File:Seodongtan_Station.jpg), [밤](https://m.blog.naver.com/qkrtmdwns0x/221225998657)). 받침 크기 0.86m와 띠 폭 0.76m는 추정이다.
- **제물포**: 역사 지붕 가운데의 초록 유리 원통을 올렸다([역사](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=4103), [전경](https://commons.wikimedia.org/wiki/File:Korail-Jemulpo_Station.jpg)). 지름 12.4m와 높이 4.8m는 추정이다.
- **자판기의 앞면**: 역마다 함께 쓰는 그림판(`stations/drinks_case.rs`)이다. 불 켜진 창에 세 칸 선반, 병과 캔, 값표와 단추 줄이 있고 그 아래에 둥근 광고 카드, 돈과 카드 넣는 곳, 꺼내는 덮개가 있다([산본](https://m.blog.naver.com/qkrtmdwns0x/222721858990), [새말](https://m.blog.naver.com/qkrtmdwns0x/223414841244), [서빙고](https://m.blog.naver.com/qkrtmdwns0x/222639376720), [국수](https://m.blog.naver.com/qkrtmdwns0x/222829234060), [하계](https://commons.wikimedia.org/wiki/File:Hagye02.jpg), [경찰병원](https://m.blog.naver.com/qkrtmdwns0x/222726383051)). 검은 자판기는 긴 유리 안에 병이 다섯 줄로 걸린다([노량진](https://m.blog.naver.com/qkrtmdwns0x/222693965879), [가양](https://m.blog.naver.com/qkrtmdwns0x/222692053153)). 상품과 글씨는 지어낸 것이고 실제 상표는 그리지 않는다. 치수는 높이 1.83 m에 견준 추정이다.
  같은 그림을 옥수·디지털미디어시티·의왕·당산과 2호선 고가 역 승강장, 신분당선, 경춘선, 경강선 자판기에도 쓴다.
- **자판기의 자리**: 동암·동인천·중동·부개·군포 승강장에 과자와 음료 자판기 한 쌍을 두었다([동암](https://m.blog.naver.com/qkrtmdwns0x/224382535548), [동인천](https://m.blog.naver.com/qkrtmdwns0x/224385953632), [중동](https://m.blog.naver.com/qkrtmdwns0x/224376616677), [부개](https://m.blog.naver.com/qkrtmdwns0x/224377713892), [군포](https://commons.wikimedia.org/wiki/File:Gunpo_Stn._Platform.jpg)). 상표는 그리지 않았고 자리는 추정이다.
- **난간의 주의판**: 급행 선로를 막은 난간에 "열차접촉주의"라고 적은 노란 판을 약 21m마다 단다([중동](https://m.blog.naver.com/qkrtmdwns0x/224376616677)). 다른 역의 자리와 간격, 작은 글은 공용 모델이다.
- **길가 계단**: 신이문·외대앞·월계·백운·도화·간석·주안은 역사 벽을 따라 반투명 원통 지붕을 씌운 계단이 길로 내려온다. 세 번에 나누어 내려오고 아래 입구에 파란 역명판이 걸린다([신이문](https://commons.wikimedia.org/wiki/File:Korail_sinimun_station.jpg), [외대앞](https://commons.wikimedia.org/wiki/File:Hankuk_University_of_Foreign_Studies_Station_2.JPG), [월계](https://commons.wikimedia.org/wiki/File:Korail-118-Wolgye-station-entrance-3-20181126-134330.jpg), [백운](https://commons.wikimedia.org/wiki/File:Korail_Baegun_station.JPG), [도화](https://commons.wikimedia.org/wiki/File:%EB%8F%84%ED%99%94%EC%97%AD.jpg)). 놓인 쪽과 계단의 길이는 추정이다.
- **간석 대합실**: 개찰구 앞의 파란 판은 왼쪽이 "4 주안 인천", 오른쪽이 "연천 서울역 구로 1"이고 양 끝 화살표가 좌우를 가리킨다([개찰구](https://m.blog.naver.com/qkrtmdwns0x/224383620188), 사진 30864). 천장은 잔물결을 눌러 찍은 얇은 금속판, 기둥은 모서리에 스테인리스를 댄 네모 타일과 가는 금속 기둥이다(29167, 35792). 물결의 크기와 수, 가는 기둥의 자리, 바닥색은 사진에서 어림했다. 1호선 대합실의 행선은 승강장 표지와 같은 자료를 쓴다.
- **대합실의 방향**: 계단이 건물 양 끝에 닿는 역에서는 개찰구가 어느 쪽을 보는지를 개찰구 앞 표지의 좌우로 정했다. 부천(사진 30896), 간석(30864), 당정(31890), 오산대(31593), 동두천(29397, 31230), 가산디지털단지(19205)와, 개찰구 뒤 창의 풍경(26096)이 남쪽을 찍은 28753과 같은 연천은 개찰구 밖에서 인천·신창 쪽을 보고, 오류동(30902), 군포(31893), 진위(31583), 평택지제(29649), 성환(31563), 도화(30855), 중동(30892), 봉명(31556), 안양(31692), 성균관대(31881), 병점(안내도 53844)은 서울 쪽을 본다. 승강장 아래에 대합실이 있는 보산(32210), 덕정(32199), 도봉(31351), 동암(30868), 탕정(31543), 배방(31539)도 인천·신창 쪽을 본다. 표지를 읽지 못한 역은 서울 쪽으로 둔 추정이다. 대방만은 그렇게 두면 대합실이 대방지하차도의 차도에 서므로 인천·신창 쪽을 보게 두었고, 이것도 추정이다. 전에는 열차의 방향에 따라 대합실이 반대쪽 끝에 섰는데 이제 어느 방향에서 보아도 같은 자리다.
- **망월사 정면**: 주황 판이 오른쪽으로 갈수록 둥글게 솟고, 왼쪽부터 문 두 곳, 매점, 화강석 벽이 이어진다. 사진 뒤편의 19층 아파트(OSM 531558812)와 왼쪽으로 길게 이어지는 승강장 벽을 맞추면 서쪽 호암로 앞, 서울 쪽 끝이다. 전에는 동쪽 가운데에 세워 실제로 있는 건물들에 가렸다. 폭 40m와 높이 10m는 추정이다.
- **대방 유리 대합실**: 선로 남쪽의 낮은 유리 대합실이다. 바닥부터 천장까지 유리이고 은색 판을 두른 두꺼운 처마가 둘레를 따른다. 평면(OSM 1491725843)과 6번 출입구(9776619422)는 지도의 절대 좌표다([6번 2024](https://commons.wikimedia.org/wiki/File:20240711_대방역_6번출구.jpg), [7번 2022](https://commons.wikimedia.org/wiki/File:20220220_대방역_7번출구.jpg)). 7번 출입구는 지도에 없어 사진 오른쪽의 날개와 맞는 모퉁이에 두었다(추정). 신림선에서 볼 때는 아직 전의 상자가 선다. 옛 3층 역사는 자리를 확인하지 못해 짓지 않았다.
- **광운대 역사**: 서쪽 길을 보는 베이지 타일 2층 건물이다. 1층에 납작한 아치가 이어지고 칸마다 위에 창이 있으며, 가운데 덩어리가 앞으로 나온다. 남쪽 끝벽에 역명 글자가 있고 낮은 상가 줄이 이어진다([2024~25년](https://data.si.re.kr/photo/07I00406Dc10000%EC%83%9D%ED%99%9C), [2019~20년](https://data.si.re.kr/photo/06I00608Dc40000)). 평면은 지도 외곽선(OSM 749687604)을 절대 좌표로 따른다. 높이는 사진 어림이고, 가운데 덩어리의 북쪽은 사진이 없어 되풀이했다. 상가 이름은 지어낸 것이다. 남쪽 육교와 승강기 탑은 아직 없다.
- **서동탄 역사**: 선로 북동쪽에 따로 선 휘어진 2층 건물이다. 위층 앞을 흰 가로살이 덮고, 문 위에 붉은 까치발로 받친 유리 차양이 있으며, 오른쪽 끝은 기둥 위의 열린 바닥이다([정면 2019](https://commons.wikimedia.org/wiki/File:Korail-P157-1-Seodongtan-station-entrance-1-20191021-153356.jpg)). 앞면은 지도 외곽선(OSM 476321278)을 절대 좌표로 따른다. 높이와 칸 나눔은 사진 어림이고, 문 왼쪽은 사진이 없어 나머지를 되풀이했다. 선로 위 대합실과 역사를 잇는 통로는 아직 없다.
- **세류 역사**: 동쪽 정조로를 보는 2층 건물이다. 가운데는 분홍 박공벽과 흰 가로살 이름판, 푸른 띠창, 골이 진 은색 차양이고 양쪽은 회색 판벽이다. 앞면은 지도 외곽선(OSM 475246349)의 51m 변에 절대 좌표로 맞췄다. 높이는 문을 기준으로 한 사진 어림이고, 분홍 벽이 가운데라는 것은 추정이다.
- **신창 역사**: 북쪽 광장을 보는 건물이다. 파란 벽과 하늘이 비치는 파란 보가 초록 유리면을 두르고, 회색 차양을 둥근 은색 기둥이 받치며, 양쪽은 흰 판벽이다. 앞면은 지도 외곽선(OSM 478440597)의 64m 변에 절대 좌표로 맞췄다. 파란 부분이 그 변의 어디인지, 흰 판벽의 창 배열은 추정이다. 지하차도 위의 좁은 동쪽 부분은 짓지 않았다.
- **비상전화**: 녹천([승강장](https://m.blog.naver.com/qkrtmdwns0x/222931386955)), 소사([승강장](https://commons.wikimedia.org/wiki/File:20260703_1%ED%98%B8%EC%84%A0_%EC%86%8C%EC%82%AC%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg)), 평택지제([승강장](https://commons.wikimedia.org/wiki/File:202403_Southbound_Line_1_Platform_of_PyeongtaekJije_Station.jpg)), 서동탄([승강장](https://commons.wikimedia.org/wiki/File:Seodongtan_Station.jpg)) 기둥에 전화기와 붉은 SOS 판을 달았다. 놓은 기둥은 여섯 개마다 하나로 가정했다.
- **매점**: 덕정·석계·역곡·송내 섬 가운데에 상자형 매점을 두었다([덕정](https://commons.wikimedia.org/wiki/File:20210626_%EB%8D%95%EC%A0%95%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [석계](https://blog.hamatokotan.com/station/kr/seokgye/), [역곡](https://commons.wikimedia.org/wiki/File:Yeokgok_Station_in_2016.JPG), [송내](https://commons.wikimedia.org/wiki/File:Q490524_Songnae_A02.JPG)). 덕정과 석계는 닫힌 판, 역곡과 송내는 유리벽에 진열대다. 상호는 적지 않았고 3.4×2m 크기와 자리는 추정이다.
- **휴지통**: 기둥 옆의 초록 통이다([역곡](https://m.blog.naver.com/qkrtmdwns0x/224374276892), [안양](https://m.blog.naver.com/qkrtmdwns0x/222853277423), [군포](https://m.blog.naver.com/qkrtmdwns0x/222788359620), [당정](https://m.blog.naver.com/qkrtmdwns0x/222788397422), [서정리](https://m.blog.naver.com/qkrtmdwns0x/222898403107), [금천구청](https://commons.wikimedia.org/wiki/File:20230711_%EA%B8%88%EC%B2%9C%EA%B5%AC%EC%B2%AD%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [성균관대](https://commons.wikimedia.org/wiki/File:20230712_%EC%84%B1%EA%B7%A0%EA%B4%80%EB%8C%80%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [송탄](https://m.blog.naver.com/qkrtmdwns0x/222898383913)).

## 선로변의 벽

`src/seoul/line1-lineside.ts`는 선로 옆 벽의 위치를 지도 좌표의 꺾은선으로 담는다. `src/scene/line1-lineside.ts`가 이를 양방향 모두 같은 자리에 그린다.

- **지도에서 옮긴 벽**: OpenStreetMap의 `barrier=wall`, `barrier=retaining_wall`, `wall=noise_barrier` 선. 선로에서 12m 안쪽만 쓰고 선로와 겹치는 부분은 뺐다. 높이와 마감은 추정이다.
- **신도림**: 승강장은 셋이다. 의정부 방면만 타는 1번 승강장, 1번 선로 건너편의 인천·신창 방면 섬, 급행 섬이 북쪽부터 놓인다. 배치는 지도의 선로와 승강장 외곽을 쓴다. 지붕은 청록 강관을 엮은 입체 트러스에 골판을 얹고 용마루를 따라 채광창을 냈으며, 띠를 두른 원기둥이 가장자리에서 2.4m 들어간 두 줄로 선다([승강장 2013](https://commons.wikimedia.org/wiki/File:Sindorim_station_platform_2.jpg), [2023](https://commons.wikimedia.org/wiki/File:Sindorim_Station_%28Seoul_Subway_Line_1%29_20230430_003.jpg)). 두 섬의 영등포 쪽 끝은 보와 도리만 있는 날개 지붕과 네모 기둥이다([승강장](https://sta.nuttari.net/overseas/korea/gyeongbu/sindorim)). 두 섬의 바닥은 연두색 타일이고 1번 승강장은 회색이다([승강장](https://m.blog.naver.com/qkrtmdwns0x/222659669503)). 1번 선로 쪽 난간과 노랑·파랑 판은 [2026년 사진](https://commons.wikimedia.org/wiki/File:20260815_1%ED%98%B8%EC%84%A0_%EC%8B%A0%EB%8F%84%EB%A6%BC%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg)을 따랐다. 트러스 높이와 칸 크기, 두 지붕이 바뀌는 자리, 기둥 간격 12m, 1번 승강장 뒤쪽 방의 자리는 사진 추정이다.
- **영등포**: 1~5번 승강장은 역 건물을 벗어난 신도림 쪽에서, 일반열차 승강장은 건물 밖 전체에서 강관 트러스 지붕을 쓴다. 갈색 골판과 용마루의 채광창, 주황 띠를 두른 옥색 원기둥 한 줄이다([승강장](https://commons.wikimedia.org/wiki/File:Ydpsta05.jpg), [일반열차 승강장 2024](https://commons.wikimedia.org/wiki/File:202403_Ordinary_Train_Platforms_at_Yeongdeungpo_Station.jpg)). 건물 밑에서는 가운데에만 골판 천장이 달리고 네모 기둥은 위가 미색, 아래가 녹색이다([승강장 2025](https://commons.wikimedia.org/wiki/File:20250517_%EC%98%81%EB%93%B1%ED%8F%AC%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg)). 트러스 간격과 높이는 추정이다.
- **노량진·용산·구로**: 노량진은 1번 승강장 지붕이 녹색 보와 회색 골판, 나머지는 미색 보와 파란 골판이다([1번](https://sta.nuttari.net/overseas/korea/gyeongbu/noryangjin), [급행 승강장](https://m.blog.naver.com/qkrtmdwns0x/222693965879)). 용산의 기둥은 띠가 없는 흰 네모 기둥이다([승강장](https://sta.nuttari.net/overseas/korea/gyeongbu/yongsan)). 구로 바닥은 회색 돌이다([승강장](https://commons.wikimedia.org/wiki/File:Q497916_Guro_A04.JPG)).
- **차창 영상에서 읽은 벽**: [금천구청~영등포 오른쪽 창](https://www.youtube.com/watch?v=7IZCumA9B_c). 구로~신도림의 초록 방음벽과 덤불, 신도림~영등포의 골판 벽과 낮은 담, 독산~가산디지털단지의 콘크리트 담과 초록 울타리, 금천구청~독산의 투명 방음벽이다. 시작과 끝은 80m쯤 틀릴 수 있고, 선로에서 떨어진 거리는 가장 바깥 측선에서 5.2m로 정했다.

벽은 노반 높이에 서고 밑동은 비탈 아래까지 내려간다. 구로~신도림의 방음벽은 영상에서 창 높이보다 위의 비탈에 서 있어 레일 위 3m에, 금천구청 북쪽의 투명 방음벽은 2.2m에 세우고 앞에 흙비탈과 덤불을 두었다. 두 높이는 영상을 보고 어림한 값이다. 도로와 물이 지나는 곳에서는 끊는다.

## 남은 차이

- 급행 통과선과 화물선, 역 앞 광장, 역사 내부는 단순하다.
- 천안·평택·서동탄의 역사 겉모습은 예전 공통 육교다. 앱에서는 속을 비우고 길이 35 m로 늘려 계단으로 올라갈 수 있게 했다([대합실](seoul-concourse.md)). 길이는 추정이다.
- 금천구청 남쪽의 그림 담장은 아직 없다.
- 영등포역(앱만): 정면의 자리와 길이는 전부터 있던 모델 값을 그대로 썼다. 덩어리의 나눔, 높이, 유리띠와 틈창의 간격은 사진 추정이다. 백화점 상표는 넣지 않았다.
- 광명역(앱만): 아치와 처마의 폭과 길이는 지도(OSM 371375388, 아치 축에서 46~48m, 처마 66~71m, 길이 307m)에서 쟀다. 처마 높이, 기둥과 유리 칸의 간격, 지붕 끝 격자의 간격, 벽판의 크기는 사진 추정이다. 처마 아래 건물의 안, 출입문, 버스 타는 곳의 지붕은 아직 없다.
- 역사의 창 배열과 층수는 높이에서 계산한 반복 무늬다.

## 확인

`node --test tests/line1-surface-stations.test.mjs`는 양방향의 모든 대상 역에서 기둥, 계단, 역사가 본선과 급행선의 차량 자리를 막지 않는지, 겹치는 도시 건물이 모두 자료에 있는지 검사한다. `tests/line1-lineside.test.mjs`는 벽이 본선에서 떨어져 있고 양방향에서 같은 자리에 서는지 검사한다.
