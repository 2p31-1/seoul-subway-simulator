# 수도권 역 외부 출입구

지하철 출입구의 위치는 [OpenStreetMap 기여자](https://www.openstreetmap.org/copyright)의 2026년 12월 자료에서 역명·역번호와 출구 번호를 대조했다. 이름이 없는 노드는 같은 번호의 출구를 해당 역과 가까운 곳에서 다른 역과 구별할 수 있는 경우만 사용했다. 좌표의 이용 조건은 [ODbL](https://opendatacommons.org/licenses/odbl/)을 따른다.

사진은 차양과 측벽의 형식, 색을 판단하는 참고 자료로 썼다. 역을 이용하는 두 방향에서 공유하는 지상의 같은 시설이다. 치수·기둥 간격·색상·입구 위치는 추정이다. 지도상 입구에서 진행하는 방향은 지도에 계단이 있는 경우 그 축을 쓰고, 나머지는 현장 사진 속 도로의 좌우, 도로축과 역사 위치, 인접한 건물 외벽에서 추정했다. 차도와 건물을 피하도록 보도 위에서 위치를 조정했다. 보도와 점자블록의 폭과 길이는 차도·건물·다른 출입구 사이 여유 공간에 맞춰 추정했다.

지상에 보이는 출입구를 구현했다. 지하로 내려가는 계단은 눈에 보이는 모양만 그리며(아래 "출입구 안의 계단"), 대합실까지 걸어서 이어지는 통로는 없다. 걷기 시점으로 입구를 내려가면 그 역의 가장 가까운 승강장 계단으로 바로 옮겨 가고, 승강장 계단 끝까지 올라가면 들어온 입구 앞으로 나온다. 사진이 모호한 측벽은 화강석 공용 형상을 썼다. 기존 전용 역사가 있거나 빈 공간이 부족한 출구는 공용 시설 배치에서 제외했다.

지도에서 쓸 만한 출구를 찾지 못했거나 하나뿐인 출구가 다른 건물에 묻힌 122개 역에는 걸어 들어갈 입구를 하나씩 추정해 놓았다. 자료에서 `node`가 `+역이름`인 줄이고, 이름이 같은 다른 역(경의중앙선 신촌, 양평)은 뒤에 계통을 적었다. `scripts/seoul/place-entrances.mjs`가 도로, 건물, 선로, 물과 비탈을 피한 빈터 중 승강장 계단에 가장 가까운 곳을 고른다. 실제 출구의 위치나 모양이 아니며 출구 번호를 붙이지 않는다. 아래 표에는 없다.

3호선 원당과 4호선 불암산, 상계, 창동, 대야미, 상록수, 한대앞, 중앙, 고잔, 안산, 신길온천, 정왕은 추정 입구를 지도의 번호 출구로 바꾸었다. 지축 1·2번과 옥수 1·2번은 지도 점에서 선로와 나란한 자리만 받고, 고가 바깥의 빈 보도로 옮겨 놓았다. 옥수 3~7번은 아직 없다. 역사 정면을 따로 만든 곳은 그 번호의 출구가 있는 면의 문 앞에 붙였다. 안산 1번, 신길온천 1·2번, 수리산 1~3번은 정면의 계단이 곧 입구라 따로 그리지 않는다. 한대앞 3번과 안산 2번은 길 건너 육교 끝에 있고 육교를 만들지 않아 놓지 않았다. 불암산과 상계는 역 아래층 벽의 문을 출구 자리로 옮겼고, 창동은 고가 양 끝 아래의 문틀과 계단이다. 원당 1·6번은 1번 사진의 벽 옆 계단이고, 원당 2~5번과 대야미는 출구 사진이 부족해 고가 밑에 공용 모양의 작은 입구 집을 놓았다. 대야미의 두 집은 지도 자리에 두면 대야1로에 걸려 승강장 가운데 쪽으로 7 m 당겼다(추정). 상계 4번은 길 건너라 놓지 않았다.

1호선 신길 1번, 신창 1번, 광운대 1·2번, 안양 1·2번, 온양온천 1·2번, 봉명 1·2번도 추정 입구를 지도의 번호 출구로 바꾸었다. 사진에서 번호까지 읽은 것은 신길, 신창, 광운대의 1번이다. 신길 1번은 앱의 땅이 실제 광장보다 낮아 새 역사 아랫단의 문에 두었다. 남영은 추정 입구를 철교 밑 1번 출구의 자리로 옮겼다. 소사 1번은 문간이 남쪽 광장을 보도록 방향을 고쳤다. 신길 2번은 다리 높이의 문이라 아직 드나들 수 없다. 시청 5번은 사진에서 들어가는 사람의 왼쪽에 세종대로가 있어 남쪽으로 열리게 돌렸다.

1호선 지상역 52곳의 추정 입구는 지도의 번호 출구 126개로 바꾸었다. 지도의 출구 점은 대부분 역사 외곽선 위에 있다. 외곽선에서 6.5 m 안의 점은 가까운 벽의 바깥 방향으로 문틀을 세우고, 계단 길이 이어진 점은 계단 축을 따라 공용 유리 지붕을 놓았다. 방향은 이 계산에서 나온 것이고 사진으로 하나하나 확인하지는 않았다. 앱의 역사가 지도 외곽선과 다른 곳에서는 문틀이 벽에서 떨어져 보일 수 있다. 벽도 계단도 없는 점(석계, 신도림 1~3번, 금정 3~6번, 수원 4~13번, 의정부 1~3·6~8번 따위)과 선로에 너무 가까운 군포 1·2번, 도원 2번은 놓지 않았다. 계양 1번은 지도의 점에서 광장을 본다(사진 41304, 42746). 연천은 지도에 출구가 없고, 군포, 송내, 용산, 구일, 석계는 추정 입구를 그대로 둔다. 아산 1번은 역 이름 왼쪽이라는 것을 사진(25144)으로 확인해 새 정면의 문을 지도 자리로 옮겼다.

1호선 지하역에는 공용 배치에서 빠졌던 출구 여덟 곳을 더했다. 종각 2번과 3-1번은 지도의 계단 축을 따랐다. 시청 1·8번, 동묘앞 7·9번, 신설동 4·10번은 번호가 찍힌 사진에서 들어가는 사람의 어느 쪽에 차도가 있는지 읽어 방향을 정했다([시청 8](https://commons.wikimedia.org/wiki/File:Seoul-metro-City-hall-station-entrance-08-20181126-073432.jpg), [동묘앞 7](https://commons.wikimedia.org/wiki/File:Seoul-metro-Dongmyo-station-entrance-07-20181125-165634.jpg), [신설동 10](https://commons.wikimedia.org/wiki/File:Seoul-metro-Sinseol-dong-station-entrance-10-20181122-112138.jpg)). 신설동 4번은 건물과 겹쳐 차도 쪽으로 3.25m 옮겼다. 신설동 5·6번은 건물에, 종각 11·12번은 차도에 들어가 놓지 않았다.

홍대입구 9번 옆의 승강기는 공개 자료의 자리에서 출구 뒤로 8 m쯤 옮겼다. 지도의 차도가 넓어 출구와 겹쳤기 때문이다. 합정 9번과 영등포구청 2번은 사진에 길이 보이지 않아 여는 쪽을 추정했고, 잠실새내 8번은 표지 기둥의 사진뿐이라 지붕도 추정이다.

2호선과 신림선의 역에서 지도에는 있는데 앱에 없던 번호를 세어 120곳을 더했다(시청, 합정, 홍대입구는 다른 노선 쪽 출구까지). 자리는 지도의 점에서 가장 가까운 빈 보도이고, 차도와 건물, 다른 출구와 승강기를 피해 옮긴 거리를 표에 적었다. 여는 쪽은 계단 길이나 사진으로 안 곳 말고는 추정이다. 가까운 길을 따라 역에서 먼 쪽으로 열었는데, 사진으로 방향을 아는 431곳에 같은 방법을 대면 278곳만 맞는다. 사진이 없는 곳의 지붕은 같은 역의 다른 출구를 따랐다. 시청, 신당, 상왕십리의 번호 없는 추정 입구는 지웠다. 자리를 찾지 못해 넣지 않은 것은 낙성대 1번, 이대 1번, 시청 4번, 상왕십리 1·3번, 서울지방병무청 1·2번이고, 상왕십리 4번은 지도의 점이 역에서 850 m 떨어져 있어 뺐다. 사진과 다시 견주어 왕십리 7번, 합정 4번, 신림 7번, 시청 2번, 잠실새내 7번, 서울대입구 2번은 여는 쪽을 반대로 돌렸고, 왕십리 6번과 6-1번은 직각으로 돌렸다. 왕십리 두 곳은 사진 속 역사의 자리로 짐작한 방향이다.

신도림 1번은 광장에서 화단 밑으로 걸어 들어가는 넓은 입구라 `stations/line2_sindorim.rs`가 통째로 그린다. 매단 은색 판, 노란 기둥과 흰 기둥, 위의 화단, 앞의 녹슨 철판 화단, 왼쪽의 계단 좌석은 [사진](https://commons.wikimedia.org/wiki/File:Q43298_Sindorim_B01.JPG)에서 읽었고 치수는 사진 속 사람의 키에 견준 추정이다. 실제 광장은 길보다 낮지만 앱의 땅은 거의 평평해, 광장을 파지 않고 화단을 그만큼 올렸다. 광고판은 빈 판이다. 신도림 2·3번은 출구가 나온 사진이 없어 자리만 지도이고 모양과 방향은 추정이다. 한양대 3번은 지도의 점이 차도 안에 있고 옆의 보도가 고가 선로에 붙어 넣지 못했다.

수인분당선과 경강선 지상역 가운데 역사를 따로 만든 곳은 입구를 모형의 문 앞에 붙인다. 모형의 역사는 승강장 폭이 지도와 달라 실제 자리에서 벗어나므로, 지도의 출구 좌표 대신 그 번호의 출구가 있는 면과 문을 썼다. 죽전, 어천, 야목, 사리, 달월, 월곶, 소래포구, 인천논현, 호구포, 남동인더스파크, 연수, 송도, 삼동, 경기광주, 곤지암, 신둔도예촌, 이천, 부발, 세종대왕릉, 여주가 이렇다. 어느 면이 몇 번인지는 지도의 출구 번호와 사진으로 정했다. 경기광주만 지도의 번호가 사진과 반대다. [1번 판](https://commons.wikimedia.org/wiki/File:Gyeonggi_Gwangju_Station_Exit_1.jpg)은 남쪽의 큰 처마 아래에 있어 지도의 1번(북쪽)을 2번으로 고쳐 적었다. 사리는 실제로는 에스컬레이터로 올라가지만 모형에서는 역사 아래층의 문을 입구로 쓴다. 삼동 뒤쪽 문은 추정이어서 번호가 없다.

| 역 | 출구 | 차양 | 방향 근거 | 입구 위치 조정 | 지도 | 사진 |
|---|---|---|---|---:|---|---|
| 종각 | 6 | 판형 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/1553878333) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-131-Jonggak-station-entrance-06-20181125-172258.jpg) |
| 종각 | 5 | 판형 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/1555198917) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-131-Jonggak-station-entrance-05-20181125-172406.jpg) |
| 도곡 | 1 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/1925380572) | [사진](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K217-Dogok-station-entrance-1-20181123-144724.jpg) |
| 도곡 | 4 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/1925380581) | [사진](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K217-Dogok-station-entrance-4-20181123-144830.jpg) |
| 양재 | 11 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/1925380667) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-342-Yangjae-station-entrance-11-20181125-105934.jpg) |
| 양재 | 12 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/1925380669) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-342-Yangjae-station-entrance-12-20181125-105834.jpg) |
| 양재 | 5 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/1925380687) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222786843485) |
| 한티 | 3 | 유리 | 사진과 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/1925419741) | [사진](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K216-Hanti-station-entrance-3-20181121-153826.jpg) |
| 한티 | 4 | 개방 | 사진과 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/1925419742) | [사진](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K216-Hanti-station-entrance-4-20181121-153930.jpg) |
| 한티 | 7 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/1925419745) | [사진](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=4045) |
| 한티 | 8 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/1925419746) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222624397726) |
| 녹사평 | 4 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/2384911745) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-629-Noksapyeong-station-entrance-4-20181126-160944.jpg) |
| 이태원 | 3 | 유리 | 사진과 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/2384914025) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222663537364) |
| 이태원 | 1 | 개방 | 사진과 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/2384914026) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-630-Itaewon-station-entrance-1-20181126-155826.jpg) |
| 이태원 | 2 | 유리 | 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/2384914027) | [사진](https://commons.wikimedia.org/wiki/File:Itaewon_Station_%28Line_6%29_Exit_2.jpg) |
| 삼각지 | 2 | 아치 | 사진과 도로 | 1.76m | [위치](https://www.openstreetmap.org/node/2385324666) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223885169678) |
| 삼각지 | 7 | 개방 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/2385324678) | [사진](https://commons.wikimedia.org/wiki/File:628_Samgakji_Exit_7.JPG) |
| 문학경기장 | 2 | 아치 | 역 중심 | 0.00m | [위치](https://www.openstreetmap.org/node/2444013770) | [사진](https://m.blog.naver.com/qkrtmdwns0x/224478113162) |
| 까치산 | 3 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/2598277384) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222659644944) |
| 망포 | 2 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/2642115410) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222698210959) |
| 상동 | 1 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/2697271775) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223466753296) |
| 부천시청 | 1 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/2735909674) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222971672330) |
| 합정 | 5 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3073421918) | [사진](https://history.seoul.go.kr/archive/bbsctt/view.do?bbscttSn=2512220212&key=2211220005) |
| 합정 | 6 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3073421919) | [사진](https://history.seoul.go.kr/archive/bbsctt/view.do?bbscttSn=2512220198&key=2211220005) |
| 봉천 | 4 | 판형 | 사진과 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3090581870) | [사진](https://commons.wikimedia.org/wiki/File:20200906_%EB%B4%89%EC%B2%9C%EC%97%AD_4%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 강남 | 7 | 유리 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3106206002) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222786790945) |
| 강남 | 1 | 아치 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/1925407864) | [사진](https://commons.wikimedia.org/wiki/File:Gangnam-station-entrance-01-20181121-144624.jpg) |
| 강남 | 8 | 유리 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3106206003) | [사진](https://commons.wikimedia.org/wiki/File:Gangnam_Station_Exit_8.jpg) |
| 강남 | 9 | 유리 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/1925407866) | 사진 없음 |
| 강남 | 12 | 유리 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3103183129) | [사진](https://m.blog.naver.com/tokeruna26/224497529314) |
| 계산 | 4 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3152004136) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222781095488) |
| 임학 | 4 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3152004140) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222971695174) |
| 가산디지털단지 | 2 | 유리 | 계단 | 4.00m | [위치](https://www.openstreetmap.org/node/3192369184) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-746-Gasan-digital-complex-station-entrance-2-20191023-180146.jpg) |
| 센트럴파크 | 4 | 아치 | 계단 | 3.00m | [위치](https://www.openstreetmap.org/node/3203882718) | [사진](https://commons.wikimedia.org/wiki/File:Central_Park_Stn._Exit_4.jpg) |
| 캠퍼스타운 | 3 | 아치 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3208074695) | [사진](https://m.blog.naver.com/qkrtmdwns0x/224441716762) |
| 수원시청 | 6 | 판형 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3210056110) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222787448578) |
| 테크노파크 | 1 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3210318495) | [사진](https://m.blog.naver.com/qkrtmdwns0x/224440584450) |
| 회현 | 7 | 판형 | 사진과 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/3217915178) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-425-Hoehyeon-station-entrance-7-20181125-080818.jpg) |
| 신방화 | 8 | 유리 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3235365152) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222692003572) |
| 방배 | 3 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3287116561) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-225-Bangbae-station-entrance-3-20181121-135856.jpg) |
| 방배 | 4 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3287116961) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-225-Bangbae-station-entrance-4-20181121-135742.jpg) |
| 방배 | 1 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3287116861) | 사진 없음 |
| 방배 | 2 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3287116661) | 사진 없음 |
| 마포 | 3 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3331238993) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-528-Mapo-station-entrance-3-20180915-140440.jpg) |
| 마포 | 4 | 아치 | 사진과 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/3331258896) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-528-Mapo-station-entrance-4-20180915-140644.jpg) |
| 국회의사당 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3380540293) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222692200122) |
| 양천구청 | 1 | 유리 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3380999909) | [사진](https://history.seoul.go.kr/archive/bbsctt/view.do?bbscttSn=2507280054&key=2211220005) |
| 김포공항 | 1 | 개방 | 역 중심 | 0.00m | [위치](https://www.openstreetmap.org/node/3396415905) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223145775520) |
| 공항시장 | 1 | 유리 | 사진과 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3396415907) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222691997732) |
| 마곡나루 | 1 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3396415921) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222692015138) |
| 양천향교 | 3 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3396415923) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222692035444) |
| 가양 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3396415931) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222692053153) |
| 증미 | 4 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3396415940) | [사진](https://history.seoul.go.kr/archive/bbsctt/view.do?bbscttSn=2507080026&key=2211220005) |
| 증미 | 3 | 유리 | 사진과 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3396415941) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222692084898) |
| 등촌 | 4 | 유리 | 사진과 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3396415949) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222692091851) |
| 염창 | 4 | 유리 | 사진과 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3396415953) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222692101836) |
| 신목동 | 1 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3396415955) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222692113579) |
| 선유도 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3396415959) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-line-9-912-Seonyudo-station-entrance-2-20180914-160302.jpg) |
| 선유도 | 7 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3396415960) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222692131828) |
| 국회의사당 | 1 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3396415978) | [사진](https://commons.wikimedia.org/wiki/File:National_Assembly_Station_exit_1_in_2018.jpg) |
| 여의도 | 5 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3396415983) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-line-9-915-Yeouido-station-entrance-5-20180913-174448.jpg) |
| 여의도 | 2 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3396415980) | 사진 없음 |
| 여의도 | 3 | 판형 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3396415981) | 사진 없음 |
| 노들 | 5 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3396422898) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222693972069) |
| 사평 | 1 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3396445137) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222694039100) |
| 사평 | 2 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3396445138) | [사진](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=4039) |
| 암사 | 4 | 아치 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3396455840) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-810-Amsa-station-entrance-4-20180914-134226.jpg) |
| 강동구청 | 5 | 개방 | 사진과 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3396455854) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-812-Gangdong-gu-office-station-entrance-5-20181125-125502.jpg) |
| 신반포 | 1 | 판형 | 사진과 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/3396456905) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222694028682) |
| 신반포 | 4 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3396456906) | [사진](https://commons.wikimedia.org/wiki/File:20240611_%EC%8B%A0%EB%B0%98%ED%8F%AC%EC%97%AD_4%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 흑석 | 2 | 유리 | 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/3401120488) | [사진](https://commons.wikimedia.org/wiki/File:Heukseok_Station_Exit_2.jpg) |
| 흑석 | 4 | 아치 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401120490) | [사진](https://commons.wikimedia.org/wiki/File:Heukseok_Station_Exit_4.jpg) |
| 동작 | 5 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401123573) | [사진](https://commons.wikimedia.org/wiki/File:Seoul_920_Dongjak_Exit_5.jpg) |
| 부평구청 | 8 | 아치 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401135019) | [사진](https://m.blog.naver.com/qkrtmdwns0x/224520628519) |
| 삼산체육관 | 3 | 아치 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401145761) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223322026460) |
| 몽촌토성 | 4 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171487) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-813-Mongchontoseong-station-entrance-4-20181125-123526.jpg) |
| 몽촌토성 | 5 | 아치 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171488) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-813-Mongchontoseong-station-entrance-5-20181125-123700.jpg) |
| 석촌 | 1 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171599) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-815-Seokchon-station-entrance-1-20181125-115826.jpg) |
| 석촌 | 7 | 유리 | 사진과 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3401171605) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-815-Seokchon-station-entrance-7-20181125-121528.jpg) |
| 송파 | 1 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171607) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-816-Songpa-station-entrance-1-20181125-113952.jpg) |
| 송파 | 2 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171608) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-816-Songpa-station-entrance-2-20181125-114118.jpg) |
| 문정 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171620) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-818-Munjeong-station-entrance-2-20181124-161546.jpg) |
| 문정 | 1 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171621) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-818-Munjeong-station-entrance-1-20181124-161714.jpg) |
| 장지 | 2 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171624) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-819-Jangji-station-entrance-2-20181124-160116.jpg) |
| 복정 | 1 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171627) | [사진](https://commons.wikimedia.org/wiki/File:820_Bokjeong_exit_1.JPG) |
| 복정 | 4 | 개방 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171628) | [사진](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K222-Bokjeong-station-entrance-4-20181124-124904.jpg) |
| 산성 | 1 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171632) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-821-Sanseong-station-entrance-1-20181124-131612.jpg) |
| 산성 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171633) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-821-Sanseong-station-entrance-2-20181124-130556.jpg) |
| 남한산성입구 | 2 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171636) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-822-Namhansanseong-station-entrance-2-20181124-133700.jpg) |
| 남한산성입구 | 3 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171637) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-822-Namhansanseong-station-entrance-3-20181124-132856.jpg) |
| 단대오거리 | 1 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171638) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-823-Dandaeogeori-station-entrance-1-20181124-134750.jpg) |
| 단대오거리 | 2 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171639) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-823-Dandaeogeori-station-entrance-2-20181124-135220.jpg) |
| 단대오거리 | 3 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171640) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-823-Dandaeogeori-station-entrance-3-20181124-141230.jpg) |
| 단대오거리 | 7 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171644) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222813205640) |
| 신흥 | 4 | 아치 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171647) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-824-Sinheung-station-entrance-4-20181124-142740.jpg) |
| 신흥 | 3 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171648) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-824-Sinheung-station-entrance-3-20181124-142852.jpg) |
| 수진 | 4 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171649) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-825-Sujin-station-entrance-4-20181124-144022.jpg) |
| 수진 | 3 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171650) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-825-Sujin-station-entrance-3-20181124-143822.jpg) |
| 모란 | 1 | 개방 | 도로 | 4.27m | [위치](https://www.openstreetmap.org/node/3401171653) | [사진](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K225-Moran-station-entrance-01-20181124-150200.jpg) |
| 모란 | 2 | 판형 | 사진과 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3401171654) | [사진](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K225-Moran-station-entrance-02-20181124-145904.jpg) |
| 춘의 | 3 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401207441) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223466738904) |
| 부천종합운동장 | 2 | 판형 | 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3401246432) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223659081221) |
| 온수 | 2 | 아치 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401272853) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-750-Onsu-station-entrance-2-20191023-172152.jpg) |
| 온수 | 1 | 건물 | 도로 | 3.16m | [위치](https://www.openstreetmap.org/node/3401272854) | [사진](https://commons.wikimedia.org/wiki/File:Korail-145-Onsu-station-entrance-1-20191023-172338.jpg) |
| 온수 | 3 | 건물 | 건물 외벽 | 1.60m | [위치](https://www.openstreetmap.org/node/3401272855) | [사진](https://commons.wikimedia.org/wiki/File:Korail-145-Onsu-station-entrance-3-20191023-172416.jpg) |
| 철산 | 3 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401275589) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-747-Cheolsan-station-entrance-3-20191023-162414.jpg) |
| 철산 | 4 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401275591) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-747-Cheolsan-station-entrance-4-20191023-162220.jpg) |
| 천왕 | 1 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401277105) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-749-Cheonwang-station-entrance-1-20191023-170900.jpg) |
| 천왕 | 4 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401277106) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-749-Cheonwang-station-entrance-4-20191023-170724.jpg) |
| 천왕 | 3 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401277107) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-749-Cheonwang-station-entrance-3-20191023-170218.jpg) |
| 광명사거리 | 8 | 개방 | 사진과 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3401278358) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-748-Gwangmyeongsageori-station-entrance-08-20191023-163830.jpg) |
| 남구로 | 2 | 아치 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401280357) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-745-Namguro-station-entrance-2-20191023-160716.jpg) |
| 남구로 | 1 | 아치 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401280359) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-745-Namguro-station-entrance-1-20191023-160204.jpg) |
| 신풍 | 5 | 개방 | 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3401287155) | [사진](https://commons.wikimedia.org/wiki/File:20201004_%EC%8B%A0%ED%92%8D%EC%97%AD_5%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 신풍 | 2 | 유리 | 사진과 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3401287156) | [사진](https://commons.wikimedia.org/wiki/File:20260606_%EC%8B%A0%ED%92%8D%EC%97%AD_2%EB%B2%88_%EC%B6%9C%EA%B5%AC.jpg) |
| 신풍 | 4 | 유리 | 사진과 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3401287157) | [사진](https://commons.wikimedia.org/wiki/File:20201004_%EC%8B%A0%ED%92%8D%EC%97%AD_4%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 신풍 | 3 | 아치 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401287158) | [사진](https://commons.wikimedia.org/wiki/File:20201004_%EC%8B%A0%ED%92%8D%EC%97%AD_3%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 보라매 | 8 | 아치 | 사진과 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3401289396) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-742-Boramae-station-entrance-8-20191023-150142.jpg) |
| 보라매 | 5 | 개방 | 사진과 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3401289402) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-742-Boramae-station-entrance-5-20191023-150722.jpg) |
| 신대방삼거리 | 3 | 유리 | 사진과 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/3401292054) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-741-Sindaebangsamgeori-station-entrance-3-20191023-145228.jpg) |
| 신대방삼거리 | 4 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401292055) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-741-Sindaebangsamgeori-station-entrance-4-20191023-145500.jpg) |
| 장승배기 | 6 | 아치 | 사진과 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3401292650) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-740-Jangseungbaegi-station-entrance-6-20191023-143110.jpg) |
| 장승배기 | 5 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401292651) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-740-Jangseungbaegi-station-entrance-5-20191023-143420.jpg) |
| 상도 | 3 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401294931) | [사진](https://commons.wikimedia.org/wiki/File:20211115_%EC%83%81%EB%8F%84%EC%97%AD_3%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 상도 | 4 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401294932) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-739-Sangdo-station-entrance-4-20191023-140102.jpg) |
| 상도 | 5 | 아치 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401294933) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-739-Sangdo-station-entrance-5-20191023-135822.jpg) |
| 숭실대입구 | 3 | 유리 | 사진과 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3401294935) | [사진](https://commons.wikimedia.org/wiki/File:20200905_%EC%88%AD%EC%8B%A4%EB%8C%80%EC%9E%85%EA%B5%AC%EC%97%AD_3%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 남성 | 1 | 아치 | 사진과 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3401294939) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-737-Namseong-station-entrance-1-20191023-131236.jpg) |
| 남성 | 3 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401294940) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-737-Namseong-station-entrance-3-20191023-131712.jpg) |
| 남성 | 2 | 유리 | 사진과 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3401294941) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-737-Namseong-station-entrance-2-20191023-131620.jpg) |
| 총신대입구 | 3 | 아치 | 사진과 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3401296510) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-736-Isu-station-entrance-03-20191022-162030.jpg) |
| 총신대입구 | 2 | 판형 | 사진과 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3401296513) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-432-Chongshin-university-station-entrance-02-20191022-161758.jpg) |
| 봉화산 | 4 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401296519) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-647-Bonghwasan-station-entrance-4-20181125-135838.jpg) |
| 봉화산 | 5 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401296520) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-647-Bonghwasan-station-entrance-5-20181125-135642.jpg) |
| 봉화산 | 3 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401296522) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223587721570) |
| 화랑대 | 6 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401296527) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-646-Hwarangdae-station-entrance-6-20181125-134904.jpg) |
| 화랑대 | 7 | 아치 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401296528) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-646-Hwarangdae-station-entrance-7-20181125-134532.jpg) |
| 돌곶이 | 5 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401296547) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-643-Dolgoji-station-entrance-5-20181125-143348.jpg) |
| 돌곶이 | 1 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401296550) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-643-Dolgoji-station-entrance-1-20181125-142920.jpg) |
| 돌곶이 | 2 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401296552) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-643-Dolgoji-station-entrance-2-20181125-143056.jpg) |
| 월곡 | 5 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401296561) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-641-Wolgok-station-entrance-5-20181125-145306.jpg) |
| 고려대 | 1 | 건물 | 건물 외벽 | 3.00m | [위치](https://www.openstreetmap.org/node/3401296562) | [사진](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=4061) |
| 고려대 | 4 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401296565) | [사진](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=4061) |
| 안암 | 1 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401296569) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-639-Anam-station-entrance-1-20181125-151542.jpg) |
| 보문 | 3 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401296579) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-638-Bomun-station-entrance-3-20181125-164240.jpg) |
| 버티고개 | 3 | 유리 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3401297221) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-632-Beotigogae-station-entrance-3-20181125-161416.jpg) |
| 버티고개 | 2 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401297222) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-632-Beotigogae-station-entrance-2-20181125-161614.jpg) |
| 한강진 | 3 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401297225) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-631-Hangangjin-station-entrance-3-20181126-163040.jpg) |
| 한강진 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401297226) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-631-Hangangjin-station-entrance-2-20181126-162918.jpg) |
| 내방 | 5 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401300626) | [사진](https://history.seoul.go.kr/archive/bbsctt/view.do?bbscttSn=2507230197&key=2211220005) |
| 내방 | 4 | 아치 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401300627) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-735-Naebang-station-entrance-4-20191022-163838.jpg) |
| 내방 | 3 | 개방 | 사진과 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3401300629) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-735-Naebang-station-entrance-3-20191022-164240.jpg) |
| 반포 | 5 | 개방 | 사진과 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3401312749) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-733-Banpo-station-entrance-5-20181123-125726.jpg) |
| 반포 | 6 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401312750) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-733-Banpo-station-entrance-6-20181123-125546.jpg) |
| 학동 | 5 | 개방 | 역 중심 | 0.00m | [위치](https://www.openstreetmap.org/node/3401314264) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222928177050) |
| 학동 | 2 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401314269) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-731-Hak-dong-station-entrance-02-20181123-123006.jpg) |
| 학동 | 1 | 판형 | 사진과 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3401314272) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-731-Hak-dong-station-entrance-01-20181123-122742.jpg) |
| 청담 | 9 | 아치 | 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/3401315387) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-729-Cheongdam-station-entrance-09-20181123-110634.jpg) |
| 논현 | 10 | 유리 | 도로 | 5.00m | [위치](https://www.openstreetmap.org/node/3401317014) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222853360651) |
| 논현 | 6 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401317017) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-732-Nonhyeon-station-entrance-6-20181123-124102.jpg) |
| 논현 | 5 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401317018) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-732-Nonhyeon-station-entrance-5-20181123-124254.jpg) |
| 강남구청 | 2 | 개방 | 사진과 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3401319740) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-730-Gangnam-gu-office-station-entrance-2-20181123-112200.jpg) |
| 청담 | 10 | 유리 | 사진과 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/3401324793) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-729-Cheongdam-station-entrance-10-20181123-110100.jpg) |
| 어린이대공원 | 3 | 유리 | 사진과 도로 | 3.16m | [위치](https://www.openstreetmap.org/node/3401334025) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-726-Childrens-grand-park-station-entrance-3-20181123-102814.jpg) |
| 어린이대공원 | 2 | 개방 | 사진과 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3401334028) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-726-Childrens-grand-park-station-entrance-2-20181123-102538.jpg) |
| 중곡 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401335737) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-724-Junggok-station-entrance-2-20181123-100500.jpg) |
| 중곡 | 3 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401335739) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-724-Junggok-station-entrance-3-20181123-100346.jpg) |
| 용마산 | 3 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401335740) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-723-Yongmasan-station-entrance-3-20181123-095314.jpg) |
| 용마산 | 1 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401335741) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-723-Yongmasan-station-entrance-1-20181123-094814.jpg) |
| 사가정 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401340638) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-722-Sagajeong-station-entrance-2-20181123-093122.jpg) |
| 사가정 | 1 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401340639) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-722-Sagajeong-station-entrance-1-20181123-092938.jpg) |
| 면목 | 1 | 개방 | 사진과 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3401343717) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222659461437) |
| 면목 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401343718) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-721-Myeonmok-station-entrance-2-20181123-091706.jpg) |
| 중화 | 3 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401367561) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-719-Junghwa-station-entrance-3-20181122-154902.jpg) |
| 먹골 | 5 | 개방 | 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3401382924) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-718-Meokgol-station-entrance-5-20181122-150514.jpg) |
| 먹골 | 6 | 개방 | 사진과 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3401382925) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-718-Meokgol-station-entrance-6-20181122-150352.jpg) |
| 중계 | 6 | 판형 | 사진과 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3401391017) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-714-Junggye-station-entrance-6-20181122-142250.jpg) |
| 중계 | 1 | 유리 | 사진과 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3401391018) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222750266683) |
| 중계 | 4 | 유리 | 사진과 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/3401391022) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-714-Junggye-station-entrance-4-20181122-141824.jpg) |
| 수락산 | 3 | 아치 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3401408358) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-711-Suraksan-station-entrance-3-20181122-132432.jpg) |
| 마천 | 1 | 아치 | 사진과 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3401426630) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-P555-Macheon-station-entrance-1-20180915-110058.jpg) |
| 오금 | 5 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401436590) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222657333009) |
| 개롱 | 4 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401436942) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-P553-Gaerong-station-entrance-4-20180915-103020.jpg) |
| 개롱 | 3 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401436943) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-P553-Gaerong-station-entrance-3-20180915-103206.jpg) |
| 효창공원앞 | 1 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401440047) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-627-Hyochang-park-station-entrance-1-20191021-075840.jpg) |
| 효창공원앞 | 6 | 아치 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401440048) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-627-Hyochang-park-station-entrance-6-20191023-072724.jpg) |
| 효창공원앞 | 3 | 개방 | 사진과 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/3401440049) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-627-Hyochang-park-station-entrance-3-20190121-080330.jpg) |
| 공덕 | 3 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401440051) | [사진](https://history.seoul.go.kr/archive/bbsctt/view.do?bbscttSn=2512220067&key=2211220005) |
| 대흥 | 1 | 유리 | 사진과 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/3401440060) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-625-Daeheung-station-entrance-1-20191022-072540.jpg) |
| 광흥창 | 1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401440063) | [사진](https://history.seoul.go.kr/archive/bbsctt/view.do?bbscttSn=2512220178&key=2211220005) |
| 광흥창 | 4 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401440066) | [사진](https://history.seoul.go.kr/archive/bbsctt/view.do?bbscttSn=2512220156&key=2211220005) |
| 광흥창 | 5 | 개방 | 사진과 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3401440067) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-624-Gwangheungchang-station-entrance-5-20191022-074504.jpg) |
| 광흥창 | 6 | 개방 | 사진과 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3401440068) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-624-Gwangheungchang-station-entrance-6-20191022-074558.jpg) |
| 상수 | 2 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401440070) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-623-Sangsu-station-entrance-2-20191022-075832.jpg) |
| 상수 | 3 | 아치 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401440071) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-623-Sangsu-station-entrance-3-20191022-075652.jpg) |
| 마포구청 | 4 | 유리 | 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/3401440084) | [사진](https://history.seoul.go.kr/archive/bbsctt/view.do?bbscttSn=2512220271&key=2211220005) |
| 마포구청 | 2 | 아치 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401440088) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-620-Mapo-gu-office-station-entrance-2-20191022-085034.jpg) |
| 마포구청 | 1 | 아치 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401440090) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-620-Mapo-gu-office-station-entrance-1-20191022-085310.jpg) |
| 월드컵경기장 | 1 | 개방 | 역 중심 | 0.00m | [위치](https://www.openstreetmap.org/node/3401440091) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-619-Worldcup-stadium-station-entrance-1-20191021-085320.jpg) |
| 월드컵경기장 | 2 | 개방 | 역 중심 | 0.00m | [위치](https://www.openstreetmap.org/node/3401440092) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-619-Worldcup-stadium-station-entrance-2-20191021-083944.jpg) |
| 월드컵경기장 | 3 | 개방 | 역 중심 | 0.00m | [위치](https://www.openstreetmap.org/node/3401440793) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-619-Worldcup-stadium-station-entrance-3-20191021-084650.jpg) |
| 디지털미디어시티 | 3 | 건물 | 건물 외벽 | 1.60m | [위치](https://www.openstreetmap.org/node/3401440794) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-618-Digital-media-city-station-entrance-3-20191022-091832.jpg) |
| 디지털미디어시티 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401440795) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-618-Digital-media-city-station-entrance-2-20191022-092106.jpg) |
| 디지털미디어시티 | 5 | 유리 | 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3401440798) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-618-Digital-media-city-station-entrance-5-20191023-085902.jpg) |
| 증산 | 4 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401440803) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-617-Jeungsan-station-entrance-4-20191022-093634.jpg) |
| 증산 | 3 | 유리 | 사진과 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3401440805) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-617-Jeungsan-station-entrance-3-20191022-093746.jpg) |
| 새절 | 3 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401440807) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-616-Saejeol-station-entrance-3-20191022-095518.jpg) |
| 새절 | 4 | 유리 | 사진과 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3401440809) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-616-Saejeol-station-entrance-4-20191022-095412.jpg) |
| 응암 | 3 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401440813) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-610-Eungam-station-entrance-3-20191022-102126.jpg) |
| 응암 | 4 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401440814) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-610-Eungam-station-entrance-4-20191022-101948.jpg) |
| 역촌 | 1 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401440815) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-611-Yeokchon-station-entrance-1-20191022-103912.jpg) |
| 역촌 | 4 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401440816) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-611-Yeokchon-station-entrance-4-20191022-104708.jpg) |
| 역촌 | 2 | 유리 | 사진과 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/3401440818) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-611-Yeokchon-station-entrance-2-20191022-115052.jpg) |
| 구산 | 1 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401440836) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-615-Gusan-station-entrance-1-20191022-114100.jpg) |
| 구산 | 3 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401440838) | [사진](https://commons.wikimedia.org/wiki/File:Gusan_Station_Exit_3.JPG) |
| 구산 | 2 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401440839) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-615-Gusan-station-entrance-2-20191022-113934.jpg) |
| 방이 | 1 | 판형 | 사진과 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3401442202) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-P551-Bangi-station-entrance-1-20180915-095508.jpg) |
| 올림픽공원 | 1 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401446008) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-P550-Olympic-park-station-entrance-1-20180915-093908.jpg) |
| 올림픽공원 | 2 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401446010) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-P550-Olympic-park-station-entrance-2-20180915-094106.jpg) |
| 상일동 | 4 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401453803) | [사진](https://commons.wikimedia.org/wiki/File:553_%EC%83%81%EC%9D%BC_4%EB%B2%88_%EC%B6%9C%EA%B5%AC.jpg) |
| 상일동 | 1 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401453805) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-553-Sangil-dong-station-entrance-1-20180914-125506.jpg) |
| 상일동 | 8 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401453806) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222657289792) |
| 쌍문 | 4 | 유리 | 사진과 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3401474879) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-413-Ssangmun-station-entrance-4-20181126-110834.jpg) |
| 수유 | 8 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401474883) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-414-Suyu-station-entrance-8-20181126-105614.jpg) |
| 수유 | 7 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401474884) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-414-Suyu-station-entrance-7-20181126-105722.jpg) |
| 수유 | 3 | 유리 | 사진과 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/3401474887) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222718027426) |
| 미아 | 1 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401474892) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-415-Mia-station-entrance-1-20181126-103904.jpg) |
| 고덕 | 3 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401477821) | [사진](https://commons.wikimedia.org/wiki/File:%EA%B3%A0%EB%8D%95%EC%97%AD_3%EB%B2%88%EC%B6%9C%EA%B5%AC_03.jpg) |
| 명일 | 1 | 유리 | 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/3401477826) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-551-Myeongil-station-entrance-1-20180914-123136.jpg) |
| 명일 | 3 | 개방 | 도로 | 2.50m | [위치](https://www.openstreetmap.org/node/3401477827) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-551-Myeongil-station-entrance-3-20180914-122746.jpg) |
| 굽은다리 | 2 | 개방 | 사진과 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3401477828) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-550-Gubeundari-station-entrance-2-20180914-120520.jpg) |
| 굽은다리 | 3 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401477829) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-550-Gubeundari-station-entrance-3-20180914-120234.jpg) |
| 굽은다리 | 1 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401477830) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-550-Gubeundari-station-entrance-1-20180914-120624.jpg) |
| 길동 | 1 | 개방 | 도로 | 4.27m | [위치](https://www.openstreetmap.org/node/3401488917) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-549-Gil-dong-station-entrance-1-20180914-114910.jpg) |
| 길동 | 2 | 유리 | 사진과 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/3401488918) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-549-Gil-dong-station-entrance-2-20180914-115104.jpg) |
| 길동 | 3 | 유리 | 사진과 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3401488919) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-549-Gil-dong-station-entrance-3-20180914-115226.jpg) |
| 미아 | 7 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401490094) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-415-Mia-station-entrance-7-20181126-104132.jpg) |
| 미아 | 3 | 유리 | 사진과 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3401490095) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222719304012) |
| 미아사거리 | 1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401490099) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-416-Miasageori-station-entrance-1-20181126-102424.jpg) |
| 미아사거리 | 2 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401490104) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222719311731) |
| 길음 | 3 | 유리 | 역 중심 | 0.00m | [위치](https://www.openstreetmap.org/node/3401490107) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222659567011) |
| 길음 | 5 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401490109) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-417-Gireum-station-entrance-05-20181126-101022.jpg) |
| 성신여대입구 | 1 | 아치 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401490117) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-418-Sungshin-womens-university-station-entrance-1-20181126-095608.jpg) |
| 성신여대입구 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401490118) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-418-Sungshin-womens-university-station-entrance-2-20181126-095732.jpg) |
| 성신여대입구 | 4 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401490120) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222719326440) |
| 한성대입구 | 5 | 판형 | 사진과 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3401490122) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-419-Hansung-university-station-entrance-5-20191021-124120.jpg) |
| 한성대입구 | 4 | 개방 | 사진과 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/3401490123) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-419-Hansung-university-station-entrance-4-20181126-092346.jpg) |
| 한성대입구 | 3 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401490124) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-419-Hansung-university-station-entrance-3-20181126-092234.jpg) |
| 혜화 | 1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401490129) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-420-Hyehwa-station-entrance-1-20181126-093500.jpg) |
| 혜화 | 3 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401490131) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222659572201) |
| 혜화 | 2 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401490132) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-420-Hyehwa-station-entrance-2-20181126-093746.jpg) |
| 강동 | 1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401499299) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223281423925) |
| 광나루 | 2 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3402953808) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-546-Gwangnaru-station-entrance-2-20180914-112532.jpg) |
| 광나루 | 1 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3402953809) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-546-Gwangnaru-station-entrance-1-20180914-112648.jpg) |
| 광나루 | 4 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3402953811) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-546-Gwangnaru-station-entrance-4-20180914-112816.jpg) |
| 아차산 | 4 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3402958229) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-545-Achasan-station-entrance-4-20180914-111112.jpg) |
| 아차산 | 5 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3402958230) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-545-Achasan-station-entrance-5-20180914-111208.jpg) |
| 아차산 | 3 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3402958231) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-545-Achasan-station-entrance-3-20180914-110946.jpg) |
| 장한평 | 6 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3402966110) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-543-Janghanpyeong-station-entrance-6-20180915-080410.jpg) |
| 장한평 | 5 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3402966111) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-543-Janghanpyeong-station-entrance-5-20180915-080522.jpg) |
| 답십리 | 5 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3402983943) | [사진](https://commons.wikimedia.org/wiki/File:%EB%8B%B5%EC%8B%AD%EB%A6%AC%EC%97%AD_5%EB%B2%88_%EC%B6%9C%EA%B5%AC.jpg) |
| 답십리 | 8 | 개방 | 사진과 도로 | 4.50m | [위치](https://www.openstreetmap.org/node/3402983947) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-542-Dapsimni-station-entrance-8-20180915-075050.jpg) |
| 답십리 | 7 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3402983948) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-542-Dapsimni-station-entrance-7-20180915-075210.jpg) |
| 마장 | 1 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3402984149) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222657261571) |
| 마장 | 4 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3402984151) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-541-Majang-station-entrance-4-20180915-073644.jpg) |
| 마장 | 3 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3402984152) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-541-Majang-station-entrance-3-20180915-073814.jpg) |
| 왕십리 | 3 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403004999) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222624363301) |
| 왕십리 | 1 | 유리 | 도로(추정) | 6.50m | [위치](https://www.openstreetmap.org/node/3403005003) | [사진](https://m.blog.naver.com/tokeruna26/224497529314) |
| 왕십리 | 2 | 유리 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3403005004) | 사진 없음 |
| 왕십리 | 4 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403004994) | [사진](https://commons.wikimedia.org/wiki/File:Wangsimni-station-entrance-04-20180915-071652.jpg) |
| 왕십리 | 5 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403004993) | [사진](https://commons.wikimedia.org/wiki/File:Wangsimni-station-entrance-05-20180915-071816.jpg) |
| 왕십리 | 6 | 판형 | 사진과 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3403004997) | [사진](https://commons.wikimedia.org/wiki/File:Wangsimni-station-entrance-06-20181123-074144.jpg) |
| 왕십리 | 6-1 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403004995) | [사진](https://commons.wikimedia.org/wiki/File:Wangsimni-station-entrance-06-1-20180915-072000.jpg) |
| 왕십리 | 7 | 개방 | 사진과 도로 | 1.50m | [위치](https://www.openstreetmap.org/node/3403005000) | [사진](https://www.youtube.com/watch?v=7gqoIwr8HWs&t=666s) |
| 왕십리 | 11 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403005005) | [사진](https://commons.wikimedia.org/wiki/File:Wangsimni-station-entrance-11-20180914-082620.jpg) |
| 왕십리 | 12 | 유리 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3403004996) | 사진 없음 |
| 행당 | 1 | 유리 | 사진과 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3403034378) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-539-Haengdang-station-entrance-1-20180914-081426.jpg) |
| 행당 | 2 | 개방 | 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3403034379) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-539-Haengdang-station-entrance-2-20180914-081532.jpg) |
| 신금호 | 3 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403052710) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-538-Singeumho-station-entrance-3-20180914-075834.jpg) |
| 동대문 | 4 | 판형 | 역 중심 | 0.00m | [위치](https://www.openstreetmap.org/node/3403067500) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222616606081) |
| 명동 | 1 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403067526) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-424-Myeongdong-station-entrance-01-20181124-082338.jpg) |
| 명동 | 2 | 아치 | 사진과 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3403067529) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-424-Myeongdong-station-entrance-02-20181124-082650.jpg) |
| 명동 | 3 | 유리 | 사진과 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/3403067530) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-424-Myeongdong-station-entrance-03-20181124-082756.jpg) |
| 명동 | 4 | 유리 | 사진과 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/3403067533) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223075984446) |
| 회현 | 2 | 개방 | 사진과 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3403067546) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-425-Hoehyeon-station-entrance-2-20181124-080908.jpg) |
| 숙대입구 | 1 | 유리 | 사진과 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/3403175953) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-427-Sookmyung-womens-university-station-entrance-01-20181126-170824.jpg) |
| 숙대입구 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403175954) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-427-Sookmyung-womens-university-station-entrance-02-20181126-170718.jpg) |
| 숙대입구 | 5 | 개방 | 역 중심 | 4.00m | [위치](https://www.openstreetmap.org/node/3403175961) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222647597081) |
| 신용산 | 5 | 유리 | 사진과 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3403175965) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222786911736) |
| 신용산 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403175968) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-429-Sinyongsan-station-entrance-2-20191022-153402.jpg) |
| 이촌 | 1 | 아치 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403175973) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-430-Ichon-station-entrance-1-20191022-152014.jpg) |
| 이촌 | 5 | 판형 | 사진과 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3403175974) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-430-Ichon-station-entrance-5-20191022-151744.jpg) |
| 이촌 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403175975) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222786939414) |
| 사당 | 14 | 유리 | 사진과 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3403175984) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223309720662) |
| 남태령 | 1 | 판형 | 역 중심 | 0.00m | [위치](https://www.openstreetmap.org/node/3403176393) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222721719273) |
| 남태령 | 2 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403176394) | [사진](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=4059) |
| 남태령 | 3 | 판형 | 사진과 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3403176395) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-434-Namtaeryeong-station-entrance-3-20181121-133912.jpg) |
| 남태령 | 4 | 판형 | 사진과 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3403176396) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-434-Namtaeryeong-station-entrance-4-20181121-134016.jpg) |
| 선바위 | 1 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403176399) | [사진](https://commons.wikimedia.org/wiki/File:SMS_435_Seonbawi_Exit_1.jpg) |
| 과천 | 5 | 유리 | 역 중심 | 0.00m | [위치](https://www.openstreetmap.org/node/3403176418) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222721760644) |
| 과천 | 7 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403176419) | [사진](https://commons.wikimedia.org/wiki/File:438_Gwacheon_Exit_7.JPG) |
| 정부과천청사 | 9 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403176421) | [사진](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=4084) |
| 정부과천청사 | 8 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403176427) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222721787854) |
| 인덕원 | 1 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403176432) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222721792904) |
| 을지로4가 | 5 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403193487) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222616515273) |
| 을지로4가 | 1 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3403193490) | 사진 없음 |
| 을지로4가 | 6 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3403193488) | 사진 없음 |
| 을지로4가 | 7 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403193491) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-Euljiro-4ga-station-entrance-7-20181122-082942.jpg) |
| 을지로4가 | 9 | 판형 | 도로(추정) | 3.00m | [위치](https://www.openstreetmap.org/node/3403193693) | 사진 없음 |
| 을지로4가 | 10 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3403193694) | 사진 없음 |
| 광화문 | 5 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403193751) | [사진](https://commons.wikimedia.org/wiki/File:20260509_%EA%B4%91%ED%99%94%EB%AC%B8%EC%97%AD_5%EB%B2%88_%EC%B6%9C%EA%B5%AC.jpg) |
| 광화문 | 1 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403193754) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-533-Gwanghwamun-station-entrance-1-20180915-125414.jpg) |
| 광화문 | 8 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403193755) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-533-Gwanghwamun-station-entrance-8-20180915-125516.jpg) |
| 종로3가 | 13 | 개방 | 계단 | 3.00m | [위치](https://www.openstreetmap.org/node/3403195785) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223268783509) |
| 서대문 | 3 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403203398) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-532-Seodaemun-station-entrance-3-20180915-131416.jpg) |
| 서대문 | 4 | 개방 | 사진과 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3403203399) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-532-Seodaemun-station-entrance-4-20180915-131258.jpg) |
| 충정로 | 2 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403209014) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222866266867) |
| 충정로 | 4 | 판형 | 사진과 도로 | 4.40m | [위치](https://www.openstreetmap.org/node/3390468393) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-Chungjeongno-station-entrance-04-20181121-073926.jpg) |
| 충정로 | 1 | 판형 | 도로(추정) | 4.50m | [위치](https://www.openstreetmap.org/node/4732406040) | 사진 없음 |
| 충정로 | 3 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3390463694) | 사진 없음 |
| 충정로 | 5 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3403209016) | 사진 없음 |
| 충정로 | 6 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3403209015) | [사진](https://m.blog.naver.com/tokeruna26/224497529314) |
| 애오개 | 1 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403210159) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-530-Aeogae-station-entrance-1-20180915-134656.jpg) |
| 애오개 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403210160) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-530-Aeogae-station-entrance-2-20180915-134548.jpg) |
| 여의나루 | 2 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403232529) | [사진](https://commons.wikimedia.org/wiki/File:20260424_%EC%97%AC%EC%9D%98%EB%82%98%EB%A3%A8%EC%97%AD_2%EB%B2%88_%EC%B6%9C%EA%B5%AC.jpg) |
| 여의나루 | 1 | 판형 | 사진과 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3403232530) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222717695603) |
| 여의나루 | 4 | 유리 | 사진과 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3403232531) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-527-Yeouinaru-station-entrance-4-20180915-141950.jpg) |
| 영등포시장 | 1 | 아치 | 사진과 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3403311593) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-524-Yeongdeungpo-market-station-entrance-1-20180915-150126.jpg) |
| 영등포시장 | 4 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403311596) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-524-Yeongdeungpo-market-station-entrance-4-20180915-150302.jpg) |
| 영등포구청 | 3 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403318815) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222805229493) |
| 양평 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403327408) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-522-Yangpyeong-station-entrance-2-20180915-153254.jpg) |
| 양평 | 1 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403327409) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-522-Yangpyeong-station-entrance-1-20180915-153342.jpg) |
| 오목교 | 4 | 개방 | 사진과 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3403358373) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222672593819) |
| 목동 | 4 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403371158) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-520-Mok-dong-station-entrance-4-20180915-154712.jpg) |
| 목동 | 3 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403371159) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-520-Mok-dong-station-entrance-3-20180915-154820.jpg) |
| 목동 | 7 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403371163) | [사진](https://history.seoul.go.kr/archive/bbsctt/view.do?bbscttSn=2507250345&key=2211220005) |
| 목동 | 1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403371164) | [사진](https://commons.wikimedia.org/wiki/File:Mokdong_Station_exit_1_in_2018.jpg) |
| 신정 | 3 | 개방 | 사진과 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3403399096) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222672579947) |
| 신정 | 1 | 유리 | 사진과 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3403399097) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-519-Sinjeong-station-entrance-1-20180915-160058.jpg) |
| 화곡 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403463646) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222800069424) |
| 화곡 | 3 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403463648) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-517-Hwagok-station-entrance-3-20180915-161604.jpg) |
| 화곡 | 4 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403463649) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-517-Hwagok-station-entrance-4-20180915-161708.jpg) |
| 우장산 | 4 | 개방 | 사진과 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3403498033) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222800051157) |
| 우장산 | 3 | 유리 | 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3403498034) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-516-Ujangsan-station-entrance-3-20180915-163042.jpg) |
| 발산 | 3 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403526280) | [사진](https://history.seoul.go.kr/archive/bbsctt/view.do?bbscttSn=2507250082&key=2211220005) |
| 발산 | 8 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403526284) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-515-Balsan-station-entrance-8-20180915-164420.jpg) |
| 대화 | 4 | 아치 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538129) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222669274581) |
| 주엽 | 6 | 유리 | 역 중심 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538132) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223437680876) |
| 주엽 | 2 | 아치 | 역 중심 | 2.00m | [위치](https://www.openstreetmap.org/node/3403538138) | [사진](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=4018) |
| 주엽 | 1 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538139) | [사진](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=4018) |
| 정발산 | 1 | 아치 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538140) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223437692557) |
| 마두 | 4 | 아치 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538147) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223437717300) |
| 대곡 | 4 | 아치 | 역 중심 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538161) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223145722692) |
| 화정 | 4 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538165) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223444468659) |
| 원흥 | 1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538180) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223528002526) |
| 삼송 | 1 | 유리 | 역 중심 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538183) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223535894011) |
| 구파발 | 2 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538893) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-320-Gupabal-station-entrance-2-20191022-124400.jpg) |
| 구파발 | 3 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538894) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-320-Gupabal-station-entrance-3-20191022-124040.jpg) |
| 녹번 | 5 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538898) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-323-Nokbeon-station-entrance-5-20191022-130700.jpg) |
| 녹번 | 2 | 판형 | 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3403538901) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222665223892) |
| 경복궁 | 3 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538914) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-327-Gyeongbokgung-station-entrance-3-20181126-084122.jpg) |
| 안국 | 2 | 개방 | 사진과 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3403538920) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-328-Anguk-station-entrance-2-20181126-081342.jpg) |
| 안국 | 3 | 개방 | 사진과 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3403538921) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-328-Anguk-station-entrance-3-20181126-081446.jpg) |
| 을지로3가 | 12 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538935) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222866324926) |
| 송정 | 1 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538936) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-513-Songjeong-station-entrance-1-20180915-170942.jpg) |
| 송정 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538937) | [사진](https://history.seoul.go.kr/archive/bbsctt/view.do?bbscttSn=2507250182&key=2211220005) |
| 송정 | 3 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538939) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222800015621) |
| 개화산 | 2 | 건물 | 건물 외벽 | 6.00m | [위치](https://www.openstreetmap.org/node/3403547103) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-511-Gaehwasan-station-entrance-2-20180914-171612.jpg) |
| 동대입구 | 3 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403548292) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222866335807) |
| 동대입구 | 5 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403549594) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-332-Dongguk-university-station-entrance-5-20181124-090452.jpg) |
| 동대입구 | 6 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403549595) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-332-Dongguk-university-station-entrance-6-20181124-091128.jpg) |
| 방화 | 3 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403554786) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-510-Banghwa-station-entrance-3-20180914-172916.jpg) |
| 방화 | 4 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403554787) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-510-Banghwa-station-entrance-4-20180914-173018.jpg) |
| 압구정 | 5 | 판형 | 역 중심 | 0.00m | [위치](https://www.openstreetmap.org/node/3403605132) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-336-Apgujeong-station-entrance-5-20181125-094010.jpg) |
| 신정네거리 | 1 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403611853) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-234-3-Sinjeongnegeori-station-entrance-1-20181121-103140.jpg) |
| 신정네거리 | 2 | 아치 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403611854) | [사진](https://commons.wikimedia.org/wiki/File:Sinjeongnegeori_Stn._Exit_2.jpg) |
| 신정네거리 | 3 | 판형 | 사진과 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/3403611855) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-234-3-Sinjeongnegeori-station-entrance-3-20181121-103606.jpg) |
| 신정네거리 | 4 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3403611852) | 사진 없음 |
| 압구정 | 3 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403630026) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222664008232) |
| 압구정 | 4 | 판형 | 사진과 도로 | 1.50m | [위치](https://www.openstreetmap.org/node/3403630027) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-336-Apgujeong-station-entrance-4-20181125-094348.jpg) |
| 신사 | 2 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403630032) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-337-Sinsa-station-entrance-2-20181125-100252.jpg) |
| 신사 | 8 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403630034) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222786669480) |
| 잠원 | 4 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403630037) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-338-Jamwon-station-entrance-4-20181125-101444.jpg) |
| 잠원 | 3 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403630038) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-338-Jamwon-station-entrance-3-20181125-101326.jpg) |
| 교대 | 12 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403630044) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222786859692) |
| 교대 | 5 | 판형 | 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3403630045) | [사진](https://history.seoul.go.kr/archive/bbsctt/view.do?bbscttSn=2507210153&key=2211220005) |
| 교대 | 2 | 판형 | 사진과 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/3403630050) | [사진](https://commons.wikimedia.org/wiki/File:223_Seoul_Nat%27l_Univ._of_Edu_Station_Exit_2.JPG) |
| 남부터미널 | 6 | 판형 | 사진과 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3403630060) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-341-Nambu-bus-terminal-station-entrance-6-20181125-103246.jpg) |
| 양재 | 10 | 유리 | 역 중심 | 5.00m | [위치](https://www.openstreetmap.org/node/3403630062) | [사진](https://commons.wikimedia.org/wiki/File:Shinbundang-line-D08-Yangjae-station-entrance-10-20181125-110110.jpg) |
| 양재 | 9 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403630064) | [사진](https://history.seoul.go.kr/archive/bbsctt/view.do?bbscttSn=2507220324&key=2211220005) |
| 양천구청 | 2 | 판형 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3403631196) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222659648562) |
| 도림천 | 2 | 건물 | 역 중심 | 6.71m | [위치](https://www.openstreetmap.org/node/3404807927) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-234-1-Dorimcheon-station-entrance-2-20181121-095854.jpg) |
| 도림천 | 1 | 건물 | 건물 외벽 | 0.00m | [위치](https://www.openstreetmap.org/node/3404807928) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-234-1-Dorimcheon-station-entrance-1-20181121-095726.jpg) |
| 신대방 | 4 | 판형 | 역 중심 | 3.00m | [위치](https://www.openstreetmap.org/node/3404818453) | [사진](https://commons.wikimedia.org/wiki/File:20240915_%EC%8B%A0%EB%8C%80%EB%B0%A9%EC%97%AD_4%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 신대방 | 1 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404818454) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-231-Sindaebang-station-entrance-1-20181121-115502.jpg) |
| 구로디지털단지 | 1 | 유리 | 역 중심 | 0.00m | [위치](https://www.openstreetmap.org/node/3404819663) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-232-Guro-digital-complex-station-entrance-1-20181121-114058.jpg) |
| 신림 | 8 | 판형 | 사진과 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/3404820994) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-230-Sillim-station-entrance-8-20181121-122608.jpg) |
| 신림 | 4 | 판형 | 사진과 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3404820998) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222763633461) |
| 봉천 | 6 | 유리 | 사진과 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3404827601) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-229-Bongcheon-station-entrance-6-20181121-123924.jpg) |
| 봉천 | 5 | 판형 | 사진과 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3404827602) | [사진](https://commons.wikimedia.org/wiki/File:20200906_%EB%B4%89%EC%B2%9C%EC%97%AD_5%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 봉천 | 1 | 판형 | 사진과 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3404827604) | [사진](https://m.blog.naver.com/tokeruna26/224497529314) |
| 봉천 | 2 | 판형 | 도로(추정) | 5.00m | [위치](https://www.openstreetmap.org/node/3404827603) | 사진 없음 |
| 봉천 | 3 | 판형 | 도로(추정) | 5.00m | [위치](https://www.openstreetmap.org/node/3404827605) | 사진 없음 |
| 서울대입구 | 6 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404830008) | [사진](https://commons.wikimedia.org/wiki/File:20200906_%EC%84%9C%EC%9A%B8%EB%8C%80%EC%9E%85%EA%B5%AC%EC%97%AD_6%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 서울대입구 | 4 | 개방 | 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3404830012) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-228-Seoul-national-university-station-entrance-4-20181121-124856.jpg) |
| 서울대입구 | 3 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404830013) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-228-Seoul-national-university-station-entrance-3-20181121-125050.jpg) |
| 서울대입구 | 1 | 판형 | 사진과 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3404830015) | [사진](https://commons.wikimedia.org/wiki/File:Seoul_National_University_Station_exit_1_in_2018.jpg) |
| 낙성대 | 8 | 판형 | 사진과 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3404830252) | [사진](https://commons.wikimedia.org/wiki/File:Nakseongdae_Stn._Exit_8.jpg) |
| 낙성대 | 2 | 판형 | 사진과 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3404830253) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-227-Nakseongdae-station-entrance-2-20181121-130408.jpg) |
| 낙성대 | 3 | 판형 | 도로(추정) | 1.00m | [위치](https://www.openstreetmap.org/node/3404830258) | 사진 없음 |
| 낙성대 | 4 | 판형 | 도로(추정) | 1.50m | [위치](https://www.openstreetmap.org/node/3404830257) | 사진 없음 |
| 낙성대 | 5 | 판형 | 도로(추정) | 3.00m | [위치](https://www.openstreetmap.org/node/3404830256) | 사진 없음 |
| 낙성대 | 6 | 판형 | 도로(추정) | 4.50m | [위치](https://www.openstreetmap.org/node/3404830255) | 사진 없음 |
| 낙성대 | 7 | 판형 | 도로(추정) | 3.00m | [위치](https://www.openstreetmap.org/node/3404830251) | 사진 없음 |
| 서초 | 4 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404836697) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-224-Seocho-station-entrance-4-20181121-141346.jpg) |
| 서초 | 3 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404836698) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-224-Seocho-station-entrance-3-20181121-141646.jpg) |
| 서초 | 1 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404836700) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222717661327) |
| 서초 | 2 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3404836699) | 사진 없음 |
| 서초 | 5 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3404836696) | 사진 없음 |
| 서초 | 6 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3404836695) | 사진 없음 |
| 서초 | 7 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3404836694) | 사진 없음 |
| 서초 | 8 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404836693) | [사진](https://m.blog.naver.com/tokeruna26/224497529314) |
| 매봉 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404836882) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-343-Maebong-station-entrance-2-20181124-172506.jpg) |
| 매봉 | 1 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404836883) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-343-Maebong-station-entrance-1-20181124-172342.jpg) |
| 역삼 | 8 | 판형 | 계단 | 3.00m | [위치](https://www.openstreetmap.org/node/3404837655) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-221-Yeoksam-station-entrance-8-20181121-150716.jpg) |
| 역삼 | 7 | 판형 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3404837656) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-221-Yeoksam-station-entrance-7-20181121-150618.jpg) |
| 역삼 | 5 | 판형 | 계단 | 1.00m | [위치](https://www.openstreetmap.org/node/3404837658) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-221-Yeoksam-station-entrance-5-20181121-150456.jpg) |
| 역삼 | 4 | 유리 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3404837661) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-221-Yeoksam-station-entrance-4-20181121-150236.jpg) |
| 역삼 | 3 | 유리 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3404837662) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222717653832) |
| 역삼 | 1 | 판형 | 역(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3404837659) | 사진 없음 |
| 역삼 | 2 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3404837660) | 사진 없음 |
| 역삼 | 6 | 판형 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3404837657) | 사진 없음 |
| 대치 | 6 | 개방 | 사진과 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/3404838193) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-345-Daechi-station-entrance-6-20181123-153032.jpg) |
| 대청 | 2 | 건물 | 건물 외벽 | 0.00m | [위치](https://www.openstreetmap.org/node/3404838200) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223312679691) |
| 일원 | 1 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404838207) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-348-Irwon-station-entrance-1-20181123-150448.jpg) |
| 일원 | 2 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404838208) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222726390247) |
| 일원 | 7 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404838210) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-348-Irwon-station-entrance-7-20181123-150548.jpg) |
| 일원 | 6 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404838211) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-348-Irwon-station-entrance-6-20181123-150644.jpg) |
| 수서 | 5 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404838216) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-349-Suseo-station-entrance-5-20181123-160600.jpg) |
| 수서 | 4 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404838217) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-349-Suseo-station-entrance-4-20181123-160506.jpg) |
| 경찰병원 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404838222) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-351-National-police-hospital-station-entrance-2-20181124-164122.jpg) |
| 경찰병원 | 1 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404838223) | [사진](https://commons.wikimedia.org/wiki/File:Seoul_subway_national_police_hospital_station_exit_1.JPG) |
| 강변 | 2 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404864812) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-214-Gangbyeon-station-entrance-2-20181121-164256.jpg) |
| 선릉 | 4 | 유리 | 사진과 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3404870720) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222928076696) |
| 선릉 | 1 | 판형 | 도로(추정) | 3.50m | [위치](https://www.openstreetmap.org/node/3404870728) | 사진 없음 |
| 선릉 | 5 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3404870719) | 사진 없음 |
| 선릉 | 6 | 판형 | 도로(추정) | 2.00m | [위치](https://www.openstreetmap.org/node/3404870721) | 사진 없음 |
| 선릉 | 9 | 판형 | 도로(추정) | 0.50m | [위치](https://www.openstreetmap.org/node/3404870724) | [사진](https://m.blog.naver.com/tokeruna26/224497529314) |
| 삼성 | 6 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404873903) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-219-Samseong-station-entrance-6-20180916-091716.jpg) |
| 삼성 | 5 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404873904) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-219-Samseong-station-entrance-5-20180916-091626.jpg) |
| 삼성 | 3 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404873908) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222717646526) |
| 삼성 | 1 | 판형 | 도로(추정) | 5.50m | [위치](https://www.openstreetmap.org/node/3404873909) | 사진 없음 |
| 삼성 | 2 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3404873910) | 사진 없음 |
| 삼성 | 4 | 판형 | 도로(추정) | 4.50m | [위치](https://www.openstreetmap.org/node/3404873907) | 사진 없음 |
| 삼성 | 7 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3404873905) | 사진 없음 |
| 삼성 | 8 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3404873906) | 사진 없음 |
| 종합운동장 | 8 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404875703) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222694201138) |
| 잠실새내 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404877577) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-217-Jamsilsaenae-station-entrance-2-20181121-160926.jpg) |
| 잠실새내 | 1 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404877581) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-217-Jamsilsaenae-station-entrance-1-20181121-160530.jpg) |
| 구의 | 1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404885212) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-213-Guui-station-entrance-1-20181122-095634.jpg) |
| 구의 | 4 | 판형 | 사진과 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3404885213) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-213-Guui-station-entrance-4-20181122-095312.jpg) |
| 성수 | 2 | 아치 | 도로 | 1.50m | [위치](https://www.openstreetmap.org/node/3404887385) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222659507637) |
| 을지로입구 | 1 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404901184) | [사진](https://commons.wikimedia.org/wiki/File:Euljiro_1-ga_Station_-_Entrance_1.jpg) |
| 을지로입구 | 2 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404901185) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222866271573) |
| 을지로입구 | 8 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404901190) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-202-Euljiro-1ga-station-entrance-8-20181122-075932.jpg) |
| 을지로입구 | 7 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404901191) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-202-Euljiro-1ga-station-entrance-7-20181122-080052.jpg) |
| 아현 | 1 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404904761) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-242-Ahyeon-station-entrance-1-20181121-075504.jpg) |
| 아현 | 2 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404904762) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-242-Ahyeon-station-entrance-2-20181121-075610.jpg) |
| 아현 | 3 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3404904764) | 사진 없음 |
| 아현 | 4 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3404904763) | 사진 없음 |
| 이대 | 2 | 아치 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404904819) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-241-Ewha-womans-university-station-entrance-2-20181121-080732.jpg) |
| 이대 | 3 | 아치 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404904820) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-241-Ewha-womans-university-station-entrance-3-20181121-080932.jpg) |
| 이대 | 5 | 유리 | 사진과 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3404904823) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222786949786) |
| 이대 | 4 | 아치 | 사진과 도로 | 11.10m | [위치](https://www.openstreetmap.org/node/3404904821) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-241-Ewha-womans-university-station-entrance-4-20181121-081014.jpg) |
| 이대 | 6 | 아치 | 도로(추정) | 7.50m | [위치](https://www.openstreetmap.org/node/3404904822) | 사진 없음 |
| 신촌 | 1 | 판형 | 계단 | 2.00m | [위치](https://www.openstreetmap.org/node/3404915393) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-240-Sinchon-station-entrance-1-20181121-082044.jpg) |
| 신촌 | 2 | 판형 | 계단 | 4.27m | [위치](https://www.openstreetmap.org/node/3404915394) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-240-Sinchon-station-entrance-2-20181121-082132.jpg) |
| 신촌 | 3 | 판형 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3404915395) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-240-Sinchon-station-entrance-3-20181121-082156.jpg) |
| 신촌 | 4 | 판형 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3404915396) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-240-Sinchon-station-entrance-4-20181121-082234.jpg) |
| 신촌 | 6 | 유리 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3404915397) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222669268167) |
| 신촌 | 5 | 판형 | 계단 | 3.00m | [위치](https://www.openstreetmap.org/node/3404915398) | 사진 없음 |
| 신촌 | 7 | 판형 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3617116348) | [사진](https://commons.wikimedia.org/wiki/File:Sinchon_Station_Exit_7.jpg) |
| 신촌 | 8 | 판형 | 계단 | 3.50m | [위치](https://www.openstreetmap.org/node/3404915400) | 사진 없음 |
| 홍대입구 | 6 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404932008) | [사진](https://commons.wikimedia.org/wiki/File:Korail-K314-Hongik-university-station-entrance-6-20191023-081240.jpg) |
| 홍대입구 | 2 | 판형 | 사진과 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3404932009) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223330340635) |
| 용두 | 1 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404936951) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-211-3-Yongdu-station-entrance-1-20181122-110244.jpg) |
| 용두 | 2 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404936952) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-211-3-Yongdu-station-entrance-2-20181122-110108.jpg) |
| 용두 | 3 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404936953) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222659538053) |
| 용두 | 5 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404936955) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-211-3-Yongdu-station-entrance-5-20181122-110624.jpg) |
| 용두 | 4 | 유리 | 역(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3404936954) | 사진 없음 |
| 일산 | 1 | 건물 | 건물 외벽 | 15.54m | [위치](https://www.openstreetmap.org/node/3404973348) | [사진](https://commons.wikimedia.org/wiki/File:K326_Ilsan_Station_Exit_1.JPG) |
| 동두천 | 2 | 건물 | 건물 외벽 | 3.00m | [위치](https://www.openstreetmap.org/node/3404990966) | [사진](https://commons.wikimedia.org/wiki/File:%EB%8F%99%EB%91%90%EC%B2%9C%EC%97%AD_2%EB%B2%88_%EC%B6%9C%EA%B5%AC.jpg) |
| 녹천 | 1 | 아치 | 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3404991207) | [사진](https://commons.wikimedia.org/wiki/File:Korail_nokcheon_station_exit1.jpg) |
| 녹천 | 2 | 아치 | 도로 | 5.41m | [위치](https://www.openstreetmap.org/node/3404991208) | [사진](https://commons.wikimedia.org/wiki/File:Korail_nokcheon_station_exit2.jpg) |
| 녹천 | 4 | 아치 | 도로 | 4.50m | [위치](https://www.openstreetmap.org/node/3404991210) | [사진](https://commons.wikimedia.org/wiki/File:Korail-117-Nokcheon-station-entrance-4-20181126-142150.jpg) |
| 신이문 | 4 | 건물 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404991222) | [사진](https://commons.wikimedia.org/wiki/File:Korail-121-Sinimun-station-entrance-4-20180914-094030.jpg) |
| 청량리 | 4 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404991234) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-124-Cheongnyangni-station-entrance-4-20191023-105426.jpg) |
| 청량리 | 5 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404991235) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-124-Cheongnyangni-station-entrance-5-20191023-105756.jpg) |
| 제기동 | 2 | 개방 | 사진과 도로 | 1.50m | [위치](https://www.openstreetmap.org/node/3404991240) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222616673795) |
| 제기동 | 4 | 판형 | 사진과 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/3404991241) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-125-Jegidong-station-entrance-4-20181122-121100.jpg) |
| 제기동 | 3 | 판형 | 사진과 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3404991242) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-125-Jegidong-station-entrance-3-20181122-121146.jpg) |
| 신설동 | 1 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404991245) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222616671183) |
| 신설동 | 7 | 판형 | 도로(추정) | 1.00m | [위치](https://www.openstreetmap.org/node/3404991253) | 사진 없음 |
| 신설동 | 8 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3404991252) | 사진 없음 |
| 신설동 | 9 | 판형 | 도로(추정) | 1.00m | [위치](https://www.openstreetmap.org/node/3404991254) | 사진 없음 |
| 종로5가 | 2 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404991256) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-129-Jongno-5ga-station-entrance-02-20181122-115022.jpg) |
| 종로5가 | 5 | 판형 | 사진과 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3404991259) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223268773568) |
| 종각 | 1 | 유리 | 계단 | 1.00m | [위치](https://www.openstreetmap.org/node/3404991263) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222702155530) |
| 가좌 | 2 | 유리 | 사진과 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3405024658) | [사진](https://commons.wikimedia.org/wiki/File:Korail-K315-Gajwa-station-entrance-2-20191021-105010.jpg) |
| 가좌 | 1 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3405024659) | [사진](https://commons.wikimedia.org/wiki/File:Gajwa_Station_Exit1.JPG) |
| 의왕 | 2 | 건물 | 역 중심 | 3.16m | [위치](https://www.openstreetmap.org/node/3405090813) | [사진](https://commons.wikimedia.org/wiki/File:%EC%9D%98%EC%99%95%EC%97%AD_2%EB%B2%88_%EC%B6%9C%EA%B5%AC.jpg) |
| 서강대 | 1 | 유리 | 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/3406378781) | [사진](https://commons.wikimedia.org/wiki/File:Korail-K313-Sogang-university-station-entrance-1-20191023-083048.jpg) |
| 서빙고 | 1 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3406517417) | [사진](https://commons.wikimedia.org/wiki/File:Korail-K112-Seobinggo-station-entrance-1-20191023-093848.jpg) |
| 서동탄 | 1 | 건물 | 건물 외벽 | 0.00m | [위치](https://www.openstreetmap.org/node/3406666669) | [사진](https://commons.wikimedia.org/wiki/File:Korail-P157-1-Seodongtan-station-entrance-1-20191021-153356.jpg) |
| 매교 | 5 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3406668523) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222788349705) |
| 영통 | 1 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3406709314) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222698209125) |
| 청명 | 3 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3406709323) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222698207340) |
| 상갈 | 4 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3406752242) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222698205883) |
| 상갈 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3406752243) | [사진](https://commons.wikimedia.org/wiki/File:Sanggal_Station_Exit2.JPG) |
| 기흥 | 3 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3406752247) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223182325313) |
| 소사 | 1 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3406758794) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223330364983) |
| 소사 | 6 | 유리 | 사진과 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/5921531710) | [사진](https://m.blog.naver.com/digmon2001/221314065133) |
| 소사 | 7 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5921531711) | [사진](https://m.blog.naver.com/digmon2001/221314065133) |
| 동암 | 2 | 건물 | 건물 외벽 | 3.00m | [위치](https://www.openstreetmap.org/node/3406758820) | [사진](https://commons.wikimedia.org/wiki/File:%EB%8F%99%EC%95%94%EC%97%AD_2%EB%B2%88%EC%B6%9C%EA%B5%AC%EC%AA%BD.jpg) |
| 오리 | 6 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3406772076) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222624465049) |
| 오리 | 1 | 유리 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3406772079) | [사진](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=4069) |
| 신갈 | 3 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3406775033) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222698204219) |
| 구성 | 1 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3406775034) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222698202576) |
| 보정 | 2 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3406775038) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222698200869) |
| 국제업무지구 | 2 | 판형 | 역 중심 | 4.27m | [위치](https://www.openstreetmap.org/node/3406776592) | [사진](https://m.blog.naver.com/qkrtmdwns0x/224434422115) |
| 미금 | 1 | 아치 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3406781697) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223225447820) |
| 인천대입구 | 1 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3406783899) | [사진](https://m.blog.naver.com/qkrtmdwns0x/224436296355) |
| 지식정보단지 | 2 | 판형 | 사진과 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/3406783904) | [사진](https://commons.wikimedia.org/wiki/File:ITC-BIT_Zone_Stn-Exit_2.jpg) |
| 정자 | 1 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3406785261) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222698198837) |
| 이매 | 9 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3406819217) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222698195042) |
| 야탑 | 1 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3406819221) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222624449304) |
| 태평 | 6 | 건물 | 건물 외벽 | 3.00m | [위치](https://www.openstreetmap.org/node/3408111888) | [사진](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K224-Taepyeong-station-entrance-6-20181124-151800.jpg) |
| 태평 | 1 | 유리 | 역 중심 | 1.00m | [위치](https://www.openstreetmap.org/node/3408111889) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222624442836) |
| 가천대 | 4 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408112494) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222624437481) |
| 가천대 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408112497) | [사진](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K223-Gachon-university-station-entrance-2-20181124-153340.jpg) |
| 가천대 | 3 | 유리 | 사진과 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3408112498) | [사진](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K223-Gachon-university-station-entrance-3-20181124-153536.jpg) |
| 동막 | 2 | 아치 | 사진과 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3408130066) | [사진](https://m.blog.naver.com/qkrtmdwns0x/224442900771) |
| 원인재 | 6 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130075) | [사진](https://m.blog.naver.com/qkrtmdwns0x/224445725180) |
| 신연수 | 1 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130080) | [사진](https://m.blog.naver.com/qkrtmdwns0x/224446871742) |
| 선학 | 2 | 판형 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130086) | [사진](https://m.blog.naver.com/qkrtmdwns0x/224474706156) |
| 인천터미널 | 6 | 아치 | 역 중심 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130087) | [사진](https://m.blog.naver.com/qkrtmdwns0x/224479542347) |
| 예술회관 | 8 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130697) | [사진](https://m.blog.naver.com/qkrtmdwns0x/224480964606) |
| 인천시청 | 4 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130709) | [사진](https://m.blog.naver.com/qkrtmdwns0x/224482429175) |
| 간석오거리 | 1 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130717) | [사진](https://m.blog.naver.com/qkrtmdwns0x/224483816593) |
| 부평삼거리 | 3 | 개방 | 사진과 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3408130735) | [사진](https://m.blog.naver.com/qkrtmdwns0x/224488831857) |
| 동수 | 1 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130742) | [사진](https://m.blog.naver.com/qkrtmdwns0x/224508899654) |
| 부평 | 7 | 아치 | 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3408130744) | [사진](https://m.blog.naver.com/qkrtmdwns0x/224377756702) |
| 부평 | 5 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3408130745) | 사진 없음 |
| 부평 | 6 | 판형 | 도로(추정) | 2.50m | [위치](https://www.openstreetmap.org/node/3408130743) | 사진 없음 |
| 부평 | 8 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3408130746) | 사진 없음 |
| 부평시장 | 2 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130750) | [사진](https://m.blog.naver.com/qkrtmdwns0x/224517476023) |
| 갈산 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130753) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222971712459) |
| 작전 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130756) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222971703525) |
| 대모산입구 | 3 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408209825) | [사진](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K220-Daemosan-station-entrance-3-20181124-122250.jpg) |
| 대모산입구 | 2 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408209826) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222624431902) |
| 대모산입구 | 6 | 판형 | 사진과 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3408209831) | [사진](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K220-Daemosan-station-entrance-6-20181124-122558.jpg) |
| 개포동 | 2 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408209832) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222624426067) |
| 개포동 | 8 | 아치 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408209834) | [사진](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K219-Gaepo-dong-station-entrance-8-20181124-115430.jpg) |
| 개포동 | 7 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408209835) | [사진](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K219-Gaepo-dong-station-entrance-7-20181124-115330.jpg) |
| 개포동 | 4 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408209836) | [사진](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K219-Gaepo-dong-station-entrance-4-20181124-114536.jpg) |
| 개포동 | 3 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408209837) | [사진](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K219-Gaepo-dong-station-entrance-3-20181124-114708.jpg) |
| 개포동 | 5 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408209838) | [사진](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K219-Gaepo-dong-station-entrance-5-20181124-115004.jpg) |
| 개포동 | 6 | 판형 | 사진과 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3408209839) | [사진](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K219-Gaepo-dong-station-entrance-6-20181124-115056.jpg) |
| 구룡 | 4 | 아치 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408217525) | [사진](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K218-Guryong-station-entrance-4-20181124-120330.jpg) |
| 구룡 | 5 | 아치 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408217527) | [사진](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K218-Guryong-station-entrance-5-20181124-120630.jpg) |
| 선정릉 | 2 | 판형 | 사진과 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/3408222531) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-line-9-927-Seonjeongneung-station-entrance-2-20181124-104744.jpg) |
| 선정릉 | 1 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408222532) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-line-9-927-Seonjeongneung-station-entrance-1-20181124-104400.jpg) |
| 선정릉 | 4 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408222534) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223344961033) |
| 압구정로데오 | 6 | 판형 | 사진과 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3408226163) | [사진](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K212-Apgujeongrodeo-station-entrance-6-20181123-120618.jpg) |
| 서울숲 | 1 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408229358) | [사진](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K211-Seoul-forest-station-entrance-1-20181123-075756.jpg) |
| 서울숲 | 2 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408229359) | [사진](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K211-Seoul-forest-station-entrance-2-20181123-080022.jpg) |
| 공항화물청사 | 1 | 아치 | 역 중심 | 4.50m | [위치](https://www.openstreetmap.org/node/3408263975) | [사진](https://commons.wikimedia.org/wiki/File:AREX-Incheon_Intl_Airport_Cargo_Terminal_Station-Exit_1.JPG) |
| 판교 | 2 | 유리 | 역 중심 | 5.41m | [위치](https://www.openstreetmap.org/node/3408315041) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223511917010) |
| 청계산입구 | 1 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408315043) | [사진](https://history.seoul.go.kr/archive/bbsctt/view.do?bbscttSn=2507230104&key=2211220005) |
| 강남대 | 1 | 판형 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3408370963) | [사진](https://commons.wikimedia.org/wiki/File:%EA%B0%95%EB%82%A8%EB%8C%80%EC%97%AD_1%EB%B2%88%EC%B6%9C%EA%B5%AC_001.jpg) |
| 문래 | 1 | 아치 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408458089) | [사진](https://commons.wikimedia.org/wiki/File:Mullae_Station_Exit_1_at_Night.JPG) |
| 문래 | 3 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408458092) | [사진](https://commons.wikimedia.org/wiki/File:Mullae_Station_Exit_3.JPG) |
| 문래 | 2 | 판형 | 사진과 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/3408462993) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-235-Mullae-station-entrance-2-20181121-092634.jpg) |
| 문래 | 4 | 아치 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3408462994) | [사진](https://commons.wikimedia.org/wiki/File:Mullae_Station_Exit_4.JPG) |
| 문래 | 5 | 아치 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3408458088) | 사진 없음 |
| 문래 | 6 | 아치 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3408458091) | 사진 없음 |
| 문래 | 7 | 아치 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3408458090) | 사진 없음 |
| 목동 | 8 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3413826089) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222672586213) |
| 구반포 | 1 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3413867728) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222694019253) |
| 금호 | 4 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3413945326) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-334-Geumho-station-entrance-4-20181125-092446.jpg) |
| 금호 | 3 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3413945327) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-334-Geumho-station-entrance-3-20181125-092304.jpg) |
| 금호 | 2 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3413945329) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222663995357) |
| 일산 | 2 | 건물 | 건물 외벽 | 6.00m | [위치](https://www.openstreetmap.org/node/4494519086) | [사진](https://commons.wikimedia.org/wiki/File:K326_Ilsan_Station_Exit_2.JPG) |
| 구산 | 4 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/4574268928) | [사진](https://commons.wikimedia.org/wiki/File:Gusan_Station_Exit_4.JPG) |
| 사우 | 1 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/4637318110) | [사진](https://m.blog.naver.com/qkrtmdwns0x/221682762136) |
| 발산 | 9 | 개방 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/4640021570) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-515-Balsan-station-entrance-9-20180915-164706.jpg) |
| 효창공원앞 | 5 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/4670321856) | [사진](https://commons.wikimedia.org/wiki/File:Korail-K311-Hyochang-park-station-entrance-5-20191023-073250.jpg) |
| 둔촌동 | 1 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/4679974925) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-P549-Dunchon-dong-station-entrance-1-20180915-092112.jpg) |
| 명일 | 2 | 유리 | 사진과 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/4681903082) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-551-Myeongil-station-entrance-2-20180914-123022.jpg) |
| 인하대 | 7 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/4741793213) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222700250020) |
| 동천 | 1 | 유리 | 사진과 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/4820118360) | [사진](https://commons.wikimedia.org/wiki/File:%EB%8F%99%EC%B2%9C%EC%97%AD_1%EB%B2%88_%EC%B6%9C%EA%B5%AC.jpg) |
| 동천 | 2 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/4820118361) | [사진](https://commons.wikimedia.org/wiki/File:%EB%8F%99%EC%B2%9C%EC%97%AD_2%EB%B2%88_%EC%B6%9C%EA%B5%AC.jpg) |
| 신포 | 6 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/4897168276) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222700255317) |
| 만수 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021519190) | [사진](https://commons.wikimedia.org/wiki/File:%EB%A7%8C%EC%88%98%EC%97%AD_2%EB%B2%88%EC%B6%9C%EA%B5%AC_2024.jpg) |
| 서해구청 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021594245) | [사진](https://commons.wikimedia.org/wiki/File:Q20823464_Seo-gu_Office_I210_Exit2.jpg) |
| 서해구청 | 3 | 유리 | 사진과 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/5021594246) | [사진](https://commons.wikimedia.org/wiki/File:Q20823464_Seo-gu_Office_I210_Exit3.jpg) |
| 금천구청 | 1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021627752) | [사진](https://commons.wikimedia.org/wiki/File:%EA%B8%88%EC%B2%9C%EA%B5%AC%EC%B2%AD%EC%97%AD_1%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 마전 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021640456) | [사진](https://commons.wikimedia.org/wiki/File:Q20823458_Majeon_Station_Exit_2.jpg) |
| 마전 | 1 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021640457) | [사진](https://commons.wikimedia.org/wiki/File:Q20823458_Majeon_Station_Exit_1.jpg) |
| 마전 | 3 | 유리 | 사진과 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/5021640458) | [사진](https://commons.wikimedia.org/wiki/File:Q20823458_Majeon_Station_Exit_3.jpg) |
| 완정 | 3 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021652788) | [사진](https://commons.wikimedia.org/wiki/File:Q20823459_Wanjeong_Station_Exit_3.jpg) |
| 완정 | 4 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021652789) | [사진](https://commons.wikimedia.org/wiki/File:Q20823459_Wanjeong_Station_Exit_4.jpg) |
| 독정 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021665336) | [사진](https://commons.wikimedia.org/wiki/File:Q20823460_Dokjeong_Station_Exit_2.jpg) |
| 독정 | 3 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021665337) | [사진](https://commons.wikimedia.org/wiki/File:Q20823460_Dokjeong_Station_Exit_3.jpg) |
| 굽은다리 | 4 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021673892) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-550-Gubeundari-station-entrance-4-20180914-120132.jpg) |
| 언주 | 4 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021735071) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223344938147) |
| 언주 | 5 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021735072) | [사진](https://commons.wikimedia.org/wiki/File:Eonju_Station_exit_5.jpg) |
| 석바위시장 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021750539) | [사진](https://commons.wikimedia.org/wiki/File:Q20823474_Seokbawi_Market_Station_Exit_2.jpg) |
| 봉은사 | 1 | 판형 | 사진과 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/5021760171) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-line-9-929-Bongeunsa-station-entrance-1-20181124-111252.jpg) |
| 봉은사 | 2 | 판형 | 사진과 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/5021760172) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-line-9-929-Bongeunsa-station-entrance-2-20181124-111454.jpg) |
| 신둔도예촌 | 1 | 건물 | 건물 외벽 | 4.80m | [위치](https://www.openstreetmap.org/node/5021767517) | [사진](https://commons.wikimedia.org/wiki/File:Shindun-Doyechon_Station_Exit_1.jpg) |
| 신둔도예촌 | 2 | 건물 | 건물 외벽 | 1.60m | [위치](https://www.openstreetmap.org/node/5021767518) | [사진](https://commons.wikimedia.org/wiki/File:Shindun-Doyechon_Station_Exit_2.jpg) |
| 광교중앙 | 1 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021801269) | [사진](https://commons.wikimedia.org/wiki/File:Gwanggyo_Jungang_Station_Exit_1.jpg) |
| 주안국가산단 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021826302) | [사진](https://commons.wikimedia.org/wiki/File:Q20823472_Juan_National_Industrial_Complex_Exit_2.jpg) |
| 주안 | 5 | 유리 | 사진과 선로 | 3.75m | [위치](https://www.openstreetmap.org/node/5692204922) | [사진](https://commons.wikimedia.org/wiki/File:Q497944_Juan_A05.jpg) |
| 주안 | 6 | 유리 | 선로(추정) | 3.75m | [위치](https://www.openstreetmap.org/node/5692204217) | 5번 모양 |
| 검바위 | 4 | 판형 | 계단 | 1.00m | [위치](https://www.openstreetmap.org/node/5021872853) | [사진](https://commons.wikimedia.org/wiki/File:Q20823461_Geombawi_I208_Exit4.jpg) |
| 가재울 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021881854) | [사진](https://commons.wikimedia.org/wiki/File:ITC-Gajaeul_Stn-Exit_2.jpg) |
| 가재울 | 3 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021881855) | [사진](https://commons.wikimedia.org/wiki/File:ITC-Gajaeul_Stn-Exit_3.jpg) |
| 가재울 | 4 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021881856) | [사진](https://commons.wikimedia.org/wiki/File:ITC-Gajaeul_Stn-Exit_4.jpg) |
| 왕길 | 1 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021887699) | [사진](https://commons.wikimedia.org/wiki/File:Q20823455_Wanggil_Station_Exit_1.jpg) |
| 삼성중앙 | 3 | 판형 | 사진과 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/5021945749) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-line-9-928-Samseong-jungang-station-entrance-3-20181124-110320.jpg) |
| 삼성중앙 | 4 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021945750) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-line-9-928-Samseong-jungang-station-entrance-4-20181124-110512.jpg) |
| 아시아드경기장 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5213532059) | [사진](https://commons.wikimedia.org/wiki/File:Q20823463_Asiad_Stadium_Station_Exit_2.jpg) |
| 아시아드경기장 | 3 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5213532060) | [사진](https://commons.wikimedia.org/wiki/File:Q20823463_Asiad_Stadium_Station_Exit_3.jpg) |
| 아시아드경기장 | 4 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5213532061) | [사진](https://commons.wikimedia.org/wiki/File:Q20823463_Asiad_Stadium_Station_Exit_4.jpg) |
| 소새울 | 3 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5695856135) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223201130697) |
| 시흥능곡 | 2 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5715318303) | [사진](https://commons.wikimedia.org/wiki/File:SIheung_Neunggok_Stn._Entrance_2.jpg) |
| 시흥능곡 | 4 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5715318304) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223207183875) |
| 시흥시청 | 1 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5715318308) | [사진](https://commons.wikimedia.org/wiki/File:Siheung_City_Hall_Stn._Entrance_1.jpg) |
| 시흥시청 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5715318309) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223203168460) |
| 달미 | 1 | 아치 | 역 중심 | 0.00m | [위치](https://www.openstreetmap.org/node/5715506127) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223207185345) |
| 신현 | 1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5715577994) | [사진](https://commons.wikimedia.org/wiki/File:Sinhyeon_Stn._Entrance_1.jpg) |
| 신현 | 2 | 유리 | 역 중심 | 0.00m | [위치](https://www.openstreetmap.org/node/5715577995) | [사진](https://commons.wikimedia.org/wiki/File:Sinhyeon_Stn._Entrance_2.jpg) |
| 경복궁 | 4 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5779812095) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-327-Gyeongbokgung-station-entrance-4-20181126-083958.jpg) |
| 도봉산 | 1 | 건물 | 건물 외벽 | 3.00m | [위치](https://www.openstreetmap.org/node/5899116582) | [사진](https://commons.wikimedia.org/wiki/File:Korail-113-Dobongsan-station-entrance-1-20181122-125140.jpg) |
| 원시 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5921531563) | [사진](https://commons.wikimedia.org/wiki/File:Wonsi_Stn._Entrance_2.jpg) |
| 원시 | 1 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5921531564) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223207190070) |
| 시우 | 4 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5921531571) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223207188466) |
| 시우 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5921531573) | [사진](https://commons.wikimedia.org/wiki/File:20211123_%EC%8B%9C%EC%9A%B0%EC%97%AD_2%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 시우 | 1 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5921531574) | [사진](https://commons.wikimedia.org/wiki/File:20211123_%EC%8B%9C%EC%9A%B0%EC%97%AD_1%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 초지 | 5 | 판형 | 역 중심 | 0.00m | [위치](https://www.openstreetmap.org/node/5921531578) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222104132292) |
| 선부 | 5 | 유리 | 역 중심 | 0.00m | [위치](https://www.openstreetmap.org/node/5921531581) | [사진](https://commons.wikimedia.org/wiki/File:Seonbu_Stn._Entrance_5.jpg) |
| 선부 | 4 | 개방 | 역 중심 | 0.00m | [위치](https://www.openstreetmap.org/node/5921531582) | [사진](https://commons.wikimedia.org/wiki/File:Seonbu_Stn._Entrance_4.jpg) |
| 선부 | 3 | 유리 | 역 중심 | 0.00m | [위치](https://www.openstreetmap.org/node/5921531583) | [사진](https://commons.wikimedia.org/wiki/File:Seonbu_Stn._Entrance_3.jpg) |
| 선부 | 2 | 개방 | 역 중심 | 0.00m | [위치](https://www.openstreetmap.org/node/5921531584) | [사진](https://commons.wikimedia.org/wiki/File:Seonbu_Stn._Entrance_2.jpg) |
| 신천 | 4 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5921531697) | [사진](https://commons.wikimedia.org/wiki/File:Sincheon_Stn._Entrance_4.jpg) |
| 신천 | 3 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5921531698) | [사진](https://commons.wikimedia.org/wiki/File:Sincheon_Stn._Entrance_3.jpg) |
| 신천 | 2 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5921531699) | [사진](https://commons.wikimedia.org/wiki/File:Sincheon_Stn._Entrance_2.jpg) |
| 신천 | 1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5921531700) | [사진](https://commons.wikimedia.org/wiki/File:Sincheon_Stn._Entrance_1.jpg) |
| 마곡나루 | 2 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5968926276) | [사진](https://mediahub.seoul.go.kr/archives/2015694) |
| 효창공원앞 | 4 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/6041674893) | [사진](https://commons.wikimedia.org/wiki/File:Korail-K311-Hyochang-park-station-entrance-4-20191023-073106.jpg) |
| 중앙보훈병원 | 3 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/6102706363) | [사진](https://commons.wikimedia.org/wiki/File:938_VHS_Medical_Center_Exit.3.jpg) |
| 중앙보훈병원 | 1 | 판형 | 사진과 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/6102706365) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222694353273) |
| 한성백제 | 4 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/6102706376) | [사진](https://commons.wikimedia.org/wiki/File:935_Hansung_Baekje_Exit.4.jpg) |
| 한성백제 | 3 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/6102706377) | [사진](https://commons.wikimedia.org/wiki/File:935_Hansung_Baekje_Exit.3.jpg) |
| 한성백제 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/6102706378) | [사진](https://commons.wikimedia.org/wiki/File:935_Hansung_Baekje_Exit.2.jpg) |
| 한성백제 | 1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/6102706379) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222694333551) |
| 송파나루 | 4 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/6102706382) | [사진](https://commons.wikimedia.org/wiki/File:Songpanaru_Station_Exit_4_Pole_Sign_1.jpg) |
| 송파나루 | 3 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/6102706383) | [사진](https://commons.wikimedia.org/wiki/File:934_Songpanaru_Exit.3.jpg) |
| 송파나루 | 2 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/6102706384) | [사진](https://commons.wikimedia.org/wiki/File:934_Songpanaru_Exit.2.jpg) |
| 석촌고분 | 4 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/6102706790) | [사진](https://commons.wikimedia.org/wiki/File:932_Seokchon_Gobun_Exit.4.jpg) |
| 석촌고분 | 3 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/6102706791) | [사진](https://commons.wikimedia.org/wiki/File:932_Seokchon_Gobun_Exit.3.jpg) |
| 석촌고분 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/6102706792) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222694234448) |
| 석촌고분 | 1 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/6102706793) | [사진](https://commons.wikimedia.org/wiki/File:Seokchon_Gobun_Station_Exit_1_Pole_Sign_1.jpg) |
| 삼전 | 4 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/6102706796) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222694221314) |
| 장기 | 1 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/6152833903) | [사진](https://m.blog.naver.com/qkrtmdwns0x/221682779655) |
| 장기 | 2 | 판형 | 도로(추정) | 11.00m | [위치](https://www.openstreetmap.org/node/8236570259) | 사진 없음 |
| 장기 | 3 | 판형 | 도로(추정) | 9.50m | [위치](https://www.openstreetmap.org/node/6152833901) | 사진 없음 |
| 장기 | 4 | 판형 | 도로(추정) | 0.50m | [위치](https://www.openstreetmap.org/node/8236570260) | 사진 없음 |
| 장기 | 5 | 판형 | 도로(추정) | 5.50m | [위치](https://www.openstreetmap.org/node/6152833900) | 사진 없음 |
| 장기 | 6 | 판형 | 도로(추정) | 9.50m | [위치](https://www.openstreetmap.org/node/6152833902) | 사진 없음 |
| 범계 | 7 | 유리 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/6542203016) | [사진](https://commons.wikimedia.org/wiki/File:Beomgye_Station_Exit_7.jpg) |
| 하남풍산 | 1 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/7087302915) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222295547157) |
| 풍무 | 1 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/7218642724) | [사진](https://m.blog.naver.com/qkrtmdwns0x/221682757164) |
| 미사 | 1 | 판형 | 도로 | 1.50m | [위치](https://www.openstreetmap.org/node/7797852232) | [사진](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=3765) |
| 미사 | 9 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/7797852248) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222295540120) |
| 마곡 | 3 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8074882725) | [사진](https://history.seoul.go.kr/archive/bbsctt/view.do?bbscttSn=2507250048&key=2211220005) |
| 경복궁 | 3-1 | 판형 | 사진과 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/8218148406) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-327-Gyeongbokgung-station-entrance-3-1-20181126-084036.jpg) |
| 남부터미널 | 5 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8218511706) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-341-Nambu-bus-terminal-station-entrance-5-20181125-103512.jpg) |
| 대공원 | 5 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8226112185) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222721735668) |
| 올림픽공원 | 4 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8227072104) | [사진](https://commons.wikimedia.org/wiki/File:936_Olympic_Park_Exit.4.jpg) |
| 양촌 | 2 | 판형 | 역 중심 | 0.00m | [위치](https://www.openstreetmap.org/node/8236527545) | [사진](https://m.blog.naver.com/qkrtmdwns0x/221682838721) |
| 마산 | 1 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8236576379) | [사진](https://m.blog.naver.com/qkrtmdwns0x/221682821581) |
| 마산 | 2 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/8236576380) | 사진 없음 |
| 마산 | 3 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/8236576382) | 사진 없음 |
| 마산 | 4 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/8236576381) | 사진 없음 |
| 운양 | 1 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8236600726) | [사진](https://m.blog.naver.com/qkrtmdwns0x/221682774921) |
| 운양 | 2 | 판형 | 도로(추정) | 4.50m | [위치](https://www.openstreetmap.org/node/8236600727) | 사진 없음 |
| 운양 | 3 | 판형 | 도로(추정) | 3.50m | [위치](https://www.openstreetmap.org/node/8236600729) | 사진 없음 |
| 운양 | 4 | 판형 | 도로(추정) | 1.50m | [위치](https://www.openstreetmap.org/node/8236600728) | 사진 없음 |
| 걸포북변 | 1 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8236609290) | [사진](https://m.blog.naver.com/qkrtmdwns0x/221682766392) |
| 고촌 | 1 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8236652806) | [사진](https://m.blog.naver.com/qkrtmdwns0x/221682752976) |
| 송도달빛축제공원 | 2 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8239031461) | [사진](https://commons.wikimedia.org/wiki/File:Songdo_Moonlight_Festival_Park_Station_exit_2.jpg) |
| 송도달빛축제공원 | 3 | 판형 | 역 중심 | 0.00m | [위치](https://www.openstreetmap.org/node/8239031462) | [사진](https://commons.wikimedia.org/wiki/File:Songdo_Moonlight_Festival_Park_Station_exit_3.jpg) |
| 송도달빛축제공원 | 4 | 판형 | 역 중심 | 0.00m | [위치](https://www.openstreetmap.org/node/8239031463) | [사진](https://commons.wikimedia.org/wiki/File:Songdo_Moonlight_Festival_Park_Station_exit_4.jpg) |
| 센트럴파크 | 2 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8239046994) | [사진](https://m.blog.naver.com/qkrtmdwns0x/224435551426) |
| 박촌 | 4 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8239162842) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222971681852) |
| 오목천 | 1 | 판형 | 역 중심 | 0.00m | [위치](https://www.openstreetmap.org/node/8292600237) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222104116404) |
| 진접 | 3 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8539885742) | [사진](https://commons.wikimedia.org/wiki/File:20220319_%EC%A7%84%EC%A0%91%EC%97%AD_3%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 하남시청 | 2 | 판형 | 사진과 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/8566458084) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222295554024) |
| 하남검단산 | 3 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8568931830) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222295561659) |
| 산곡 | 7 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8754538355) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222787059768) |
| 오남 | 1 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8787897977) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222677708556) |
| 오남 | 3 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8787897979) | [사진](https://commons.wikimedia.org/wiki/File:20220322_%EC%98%A4%EB%82%A8%EC%97%AD_3%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 별내별가람 | 2 | 유리 | 역 중심 | 0.00m | [위치](https://www.openstreetmap.org/node/8787897982) | [사진](https://commons.wikimedia.org/wiki/File:20240910_%EB%B3%84%EB%82%B4%EB%B3%84%EA%B0%80%EB%9E%8C%EC%97%AD_2%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 별내별가람 | 3 | 건물 | 건물 외벽 | 1.60m | [위치](https://www.openstreetmap.org/node/8787897983) | [사진](https://commons.wikimedia.org/wiki/File:20240910_%EB%B3%84%EB%82%B4%EB%B3%84%EA%B0%80%EB%9E%8C%EC%97%AD_3%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 별내별가람 | 4 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8787897984) | [사진](https://commons.wikimedia.org/wiki/File:20240910_%EB%B3%84%EB%82%B4%EB%B3%84%EA%B0%80%EB%9E%8C%EC%97%AD_4%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 별내별가람 | 1 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8787897985) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222680069678) |
| 논현 | 4 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/9776544717) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-732-Nonhyeon-station-entrance-4-20181123-124316.jpg) |
| 서원 | 2 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/9787649487) | [사진](https://commons.wikimedia.org/wiki/File:20230620_%EC%84%9C%EC%9B%90%EC%97%AD_2%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 당곡 | 2 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/9787649490) | [사진](https://commons.wikimedia.org/wiki/File:20230205_%EB%8B%B9%EA%B3%A1%EC%97%AD2%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 보라매병원 | 2 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/9787649492) | [사진](https://commons.wikimedia.org/wiki/File:20230521_%EB%B3%B4%EB%9D%BC%EB%A7%A4%EB%B3%91%EC%9B%90%EC%97%AD_2%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 보라매공원 | 2 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/9787649494) | [사진](https://commons.wikimedia.org/wiki/File:20230404_%EB%B3%B4%EB%9D%BC%EB%A7%A4%EA%B3%B5%EC%9B%90%EC%97%AD_2%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 보라매공원 | 1 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/9787649495) | [사진](https://commons.wikimedia.org/wiki/File:20230404_%EB%B3%B4%EB%9D%BC%EB%A7%A4%EA%B3%B5%EC%9B%90%EC%97%AD_1%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 구성 | 4 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/12018216119) | [사진](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=4128) |
| 암사역사공원 | 3 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/12121814691) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223543791230) |
| 장자호수공원 | 1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/12121815002) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223543796251) |
| 동구릉 | 5 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/12121815015) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223545492586) |
| 동구릉 | 1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/12121815016) | [사진](https://mediahub.seoul.go.kr/archives/2011979) |
| 다산 | 4 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/12121815039) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223549812739) |
| 별내 | 4 | 판형 | 역 중심 | 0.00m | [위치](https://www.openstreetmap.org/node/12121815056) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223559869677) |
| 아라 | 1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/13009232000) | [사진](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=4094) |
| 아라 | 5 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/13009309004) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223920225933) |
| 신검단중앙 | 2 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/13009309025) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223920264804) |
| 검단호수공원 | 4 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/13009309032) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223920277872) |
| 가산디지털단지 | 3 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/13011535790) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-746-Gasan-digital-complex-station-entrance-3-20191023-180232.jpg) |
| 청산 | 2 | 건물 | 건물 외벽 | 1.60m | [위치](https://www.openstreetmap.org/node/13065763302) | [사진](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=4111) |
| 무악재 | 1 | 판형 | 사진과 도로 | 7.00m | [위치](https://www.openstreetmap.org/node/1831648734) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222665215720) |
| 무악재 | 2 | 판형 | 사진과 도로 | 6.70m | [위치](https://www.openstreetmap.org/node/1831648735) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-325-Muakjae-station-entrance-2-20191022-141910.jpg) |
| 김포공항 | 3 | 유리 | 역 중심 | 0.00m | [위치](https://www.openstreetmap.org/node/3396415904) | [사진](https://www.airportrailroad.com/train/normal/info/050/0) |
| 굴포천 | 1 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401129417) | [사진](https://commons.wikimedia.org/wiki/File:Gulpocheon-20121030-3.JPG) |
| 신중동 | 1 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401205511) | [사진](https://commons.wikimedia.org/wiki/File:Sinjungdong-20121030-3.JPG) |
| 까치울 | 1 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401252352) | [사진](https://commons.wikimedia.org/wiki/File:Kkachiul_Station_1.JPG) |
| 노원 | 3 | 아치 | 역 중심 | 7.76m | [위치](https://www.openstreetmap.org/node/3401392477) | [사진](https://data.si.re.kr/photo/07I00506Dc60000%EC%83%9D%ED%99%9C) |
| 거여 | 4 | 개방 | 사진과 도로 | 3.50m | [위치](https://www.openstreetmap.org/node/3401426670) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-P554-Geoyeo-station-entrance-4-20180915-104914.jpg) |
| 거여 | 2 | 유리 | 역 중심 | 6.00m | [위치](https://www.openstreetmap.org/node/3401426671) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222657347635) |
| 거여 | 1 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401426672) | [사진](https://commons.wikimedia.org/wiki/File:20230401_%EA%B1%B0%EC%97%AC%EC%97%AD_1%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 디지털미디어시티 | 6 | 건물 | 건물 외벽 | 8.00m | [위치](https://www.openstreetmap.org/node/3401440799) | [사진](https://commons.wikimedia.org/wiki/File:Korail-K316-Digital-media-city-station-entrance-6-20191023-090732.jpg) |
| 충무로 | 8 | 개방 | 사진과 도로 | 6.02m | [위치](https://www.openstreetmap.org/node/3403067521) | [사진](https://m.blog.naver.com/qkrtmdwns0x/224333143399) |
| 평촌 | 2 | 개방 | 역 중심 | 7.57m | [위치](https://www.openstreetmap.org/node/3403188125) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222721807739) |
| 반월 | 1 | 건물 | 건물 외벽 | 1.60m | [위치](https://www.openstreetmap.org/node/3403270360) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222722017254) |
| 오이도 | 2 | 건물 | 건물 외벽 | 3.00m | [위치](https://www.openstreetmap.org/node/3403277123) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222700229097) |
| 백석 | 5 | 아치 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538156) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223437724221) |
| 운정 | 2 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404969052) | [사진](https://m.blog.naver.com/qkrtmdwns0x/221176097313) |
| 진위 | 1 | 건물 | 건물 외벽 | 4.80m | [위치](https://www.openstreetmap.org/node/3406450086) | [사진](https://commons.wikimedia.org/wiki/File:Korail_Gyeongbu_Line_Jinwi_Station1.jpg) |
| 월곶 | 1 | 건물 | 건물 외벽 | 4.80m | [위치](https://www.openstreetmap.org/node/3408217106) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222700232084) |
| 운서 | 1 | 건물 | 건물 외벽 | 6.00m | [위치](https://www.openstreetmap.org/node/3408263978) | [사진](https://commons.wikimedia.org/wiki/File:Unseo_Station_in_2022.jpg) |
| 발곡 | 2 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408392966) | [사진](https://m.blog.naver.com/qkrtmdwns0x/220933420443) |
| 운정 | 1 | 유리 | 역 중심 | 0.00m | [위치](https://www.openstreetmap.org/node/4700469412) | [사진](https://commons.wikimedia.org/wiki/File:Unjeong_Station_20151105_121259.jpg) |
| 가정중앙시장 | 1 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021642576) | [사진](https://m.blog.naver.com/qkrtmdwns0x/220804329895) |
| 가정중앙시장 | 2 | 아치 | 사진과 도로 | 5.30m | [위치](https://www.openstreetmap.org/node/5021642577) | [사진](https://commons.wikimedia.org/wiki/File:Q20823466_Gajeong_Jungang_Market_Exit_2.jpg) |
| 시민공원 | 1 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021647014) | [사진](https://m.blog.naver.com/qkrtmdwns0x/220804350483) |
| 시민공원 | 2 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021647015) | [사진](https://commons.wikimedia.org/wiki/File:%EA%B2%BD%EC%9D%B8%EB%A1%9C_%EC%9D%B8%EC%B2%9C%EC%A7%80%ED%95%98%EC%B2%A0_%EC%8B%9C%EB%AF%BC%EA%B3%B5%EC%9B%90%EC%97%AD_2%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 서부여성회관 | 1 | 아치 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021677754) | [사진](https://commons.wikimedia.org/wiki/File:Q20823468_Seobu_Woman%27s_Community_Center_Station_Exit_1.jpg) |
| 이천 | 1 | 건물 | 건물 외벽 | 8.00m | [위치](https://www.openstreetmap.org/node/5021681208) | [사진](https://commons.wikimedia.org/wiki/File:Icheon_Station_Exit_1.jpg) |
| 세종대왕릉 | 1 | 건물 | 건물 외벽 | 7.80m | [위치](https://www.openstreetmap.org/node/5021685294) | [사진](https://commons.wikimedia.org/wiki/File:SejongDaewangneung_Station_Exit_1.jpg) |
| 여주 | 2 | 건물 | 건물 외벽 | 7.40m | [위치](https://www.openstreetmap.org/node/5021884664) | [사진](https://commons.wikimedia.org/wiki/File:Yeoju_Station_Entrance_Number_2.jpg) |
| 초월 | 2 | 건물 | 건물 외벽 | 7.00m | [위치](https://www.openstreetmap.org/node/5021892242) | [사진](https://commons.wikimedia.org/wiki/File:Chowol_Station_Exit_2.jpg) |
| 검단오류 | 1 | 판형 | 사진과 도로 | 8.00m | [위치](https://www.openstreetmap.org/node/5021904959) | [사진](https://commons.wikimedia.org/wiki/File:Q20823454_GeomdanOryu_Station_Exit_1.jpg) |
| 남동구청 | 1 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021960423) | [사진](https://m.blog.naver.com/qkrtmdwns0x/220804369635) |
| 남동구청 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021960424) | [사진](https://commons.wikimedia.org/wiki/File:%EB%82%A8%EB%8F%99%EA%B5%AC%EC%B2%AD%EC%97%AD_2%EB%B2%88_%EC%B6%9C%EC%9E%85%EA%B5%AC_2.jpg) |
| 정릉 | 1 | 판형 | 사진과 도로 | 3.50m | [위치](https://www.openstreetmap.org/node/5072347849) | [사진](https://m.blog.naver.com/qkrtmdwns0x/221108650933) |
| 삼양사거리 | 1 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5087059946) | [사진](https://m.blog.naver.com/qkrtmdwns0x/221108660085) |
| 북한산보국문 | 1 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5087059950) | [사진](https://m.blog.naver.com/qkrtmdwns0x/221108655252) |
| 인천가좌 | 1 | 아치 | 사진과 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/5213531120) | [사진](https://m.blog.naver.com/qkrtmdwns0x/220804339728) |
| 석천사거리 | 1 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5219283303) | [사진](https://m.blog.naver.com/qkrtmdwns0x/220804361421) |
| 석천사거리 | 3 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5219283305) | [사진](https://commons.wikimedia.org/wiki/File:%EC%84%9D%EC%B2%9C%EC%82%AC%EA%B1%B0%EB%A6%AC_3%EB%B2%88_%EC%B6%9C%EC%9E%85%EA%B5%AC.jpg) |
| 곤지암 | 1 | 건물 | 건물 외벽 | 0.00m | [위치](https://www.openstreetmap.org/node/5219306850) | [사진](https://m.blog.naver.com/qkrtmdwns0x/220820290102) |
| 곤지암 | 2 | 건물 | 건물 외벽 | 4.80m | [위치](https://www.openstreetmap.org/node/5219306851) | [사진](https://commons.wikimedia.org/wiki/File:Gonjiam_Station_Exit_2.jpg) |
| 산본 | 3 | 유리 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/5263844385) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222721858990) |
| 북한산우이 | 2 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5917225401) | [사진](https://m.blog.naver.com/qkrtmdwns0x/221108676706) |
| 북한산우이 | 1 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5917225402) | [사진](https://commons.wikimedia.org/wiki/File:Ui_Line_Bukhansan_Ui_Exit_1.jpg) |
| 초지 | 4 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5921531575) | [사진](https://commons.wikimedia.org/wiki/File:20241026_%EC%B4%88%EC%A7%80%EC%97%AD_4%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 시흥대야 | 1 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5921531708) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223201135867) |
| 둔촌오륜 | 1 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/6102706372) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222694341407) |
| 광교 | 1 | 유리 | 역 중심 | 0.00m | [위치](https://www.openstreetmap.org/node/6264118803) | [사진](https://m.blog.naver.com/qkrtmdwns0x/220617044323) |
| 한대앞 | 1 | 건물 | 건물 외벽 | 7.00m | [위치](https://www.openstreetmap.org/node/8226121794) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222104124600) |
| 영종 | 1 | 유리 | 역 중심 | 3.00m | [위치](https://www.openstreetmap.org/node/8236400450) | [사진](https://m.blog.naver.com/qkrtmdwns0x/221192492471) |
| 관악산 | 1 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/9776585978) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222763658269) |
| 대방 | 6 | 건물 | 건물 외벽 | 7.40m | [위치](https://www.openstreetmap.org/node/9776619422) | [사진](https://mediahub.seoul.go.kr/archives/2004788) |
| 서울대벤처타운 | 2 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/9776619423) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222763649569) |
| 서울대벤처타운 | 1 | 판형 | 도로(추정) | 7.00m | [위치](https://www.openstreetmap.org/node/9776619424) | 사진 없음 |
| 경전철의정부 | 2 | 유리 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/11578668226) | [사진](https://m.blog.naver.com/qkrtmdwns0x/224326006151) |
| 한티 | 5 | 건물 | 건물 외벽 | 6.50m | [위치](https://www.openstreetmap.org/node/1925419743) | [사진](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K216-Hanti-station-entrance-5-20181121-154126.jpg) |
| 한양대 | 1 | 판형 | 계단 | 6.40m | [위치](https://www.openstreetmap.org/node/1981058749) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-209-Hanyang-university-station-entrance-1-20180916-095928.jpg) |
| 녹사평 | 1 | 개방 | 역 중심 | 0.00m | [위치](https://www.openstreetmap.org/node/2384911746) | [사진](https://commons.wikimedia.org/wiki/File:Noksapyeong_Station_20140228_162101.JPG) |
| 삼각지 | 6 | 아치 | 사진과 도로 | 5.70m | [위치](https://www.openstreetmap.org/node/2385324676) | [사진](https://commons.wikimedia.org/wiki/File:428_Samgakji_Exit_6.JPG) |
| 망원 | 2 | 건물 | 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3071551633) | [사진](https://history.seoul.go.kr/archive/bbsctt/view.do?bbscttSn=2512220247&key=2211220005) |
| 망원 | 1 | 건물 | 건물 외벽 | 6.00m | [위치](https://www.openstreetmap.org/node/3071551733) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-621-Mangwon-station-entrance-1-20191022-083148.jpg) |
| 대흥 | 4 | 유리 | 도로 | 8.00m | [위치](https://www.openstreetmap.org/node/3081306733) | [사진](https://history.seoul.go.kr/archive/bbsctt/view.do?bbscttSn=2512220136&key=2211220005) |
| 합정 | 2 | 유리 | 계단 | 5.58m | [위치](https://www.openstreetmap.org/node/3121496729) | [사진](https://www.youtube.com/watch?v=zHWKMK8WFUw&t=681s) |
| 합정 | 9 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3072637855) | [사진](https://m.blog.naver.com/digmon2001/220529256544) |
| 합정 | 1 | 판형 | 사진과 도로 | 0.50m | [위치](https://www.openstreetmap.org/node/3121497029) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-Hapjeong-station-entrance-1-20181121-084716.jpg) |
| 합정 | 3 | 유리 | 계단 | 2.00m | [위치](https://www.openstreetmap.org/node/3121496829) | 사진 없음 |
| 합정 | 4 | 판형 | 사진과 도로 | 1.50m | [위치](https://www.openstreetmap.org/node/3121496929) | [사진](https://m.blog.naver.com/digmon2001/220529256544) |
| 합정 | 7 | 유리 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3072637856) | 사진 없음 |
| 합정 | 8 | 판형 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3073421920) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-Hapjeong-station-entrance-8-20191022-081720.jpg) |
| 합정 | 10 | 유리 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3073421917) | 사진 없음 |
| 계산 | 6 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3152004134) | [사진](https://commons.wikimedia.org/wiki/File:IRTC-Gyesan_Station-Exit_no.6.JPG) |
| 캠퍼스타운 | 1 | 아치 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3208011916) | [사진](https://commons.wikimedia.org/wiki/File:Campus_Town_Station_20150304_140303.jpg) |
| 양천향교 | 4 | 개방 | 사진과 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3396415929) | [사진](https://commons.wikimedia.org/wiki/File:906_Yangcheon_Hyanggyo_Exit_No.4.JPG) |
| 가양 | 1 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3396415938) | [사진](https://commons.wikimedia.org/wiki/File:Gayang_Station_Line9_Exit_No.1.JPG) |
| 증미 | 1 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3396415939) | [사진](https://commons.wikimedia.org/wiki/File:Q59989_Jeungmi_A04.JPG) |
| 샛강 | 1 | 판형 | 사진과 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3396415986) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222763556760) |
| 흑석 | 3 | 유리 | 사진과 도로 | 4.61m | [위치](https://www.openstreetmap.org/node/3401120489) | [사진](https://commons.wikimedia.org/wiki/File:Heukseok_Station_Exit_3.jpg) |
| 흑석 | 1 | 유리 | 사진과 도로 | 7.50m | [위치](https://www.openstreetmap.org/node/3401120491) | [사진](https://commons.wikimedia.org/wiki/File:Heukseok_Station_Exit_1.jpg) |
| 석촌 | 6 | 판형 | 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3401171604) | [사진](https://commons.wikimedia.org/wiki/File:20230325_%EC%84%9D%EC%B4%8C%EC%97%AD_6%EB%B2%88_%EC%B6%9C%EA%B5%AC.jpg) |
| 장지 | 3 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171626) | [사진](https://commons.wikimedia.org/wiki/File:Q75348_jangji_A03.jpg) |
| 산성 | 3 | 개방 | 사진과 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3401171631) | [사진](https://commons.wikimedia.org/wiki/File:Seoul_subway_821_Sanseong_station_entrance_3.jpg) |
| 대림 | 4 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401285406) | [사진](https://www.youtube.com/watch?v=M0ivT-JxHRg&t=1191s) |
| 대림 | 8 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401285413) | [사진](https://www.youtube.com/watch?v=2ZzKtJMVzBI&t=30s) |
| 신풍 | 1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401287160) | [사진](https://commons.wikimedia.org/wiki/File:20201004_%EC%8B%A0%ED%92%8D%EC%97%AD_1%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 보라매 | 6 | 개방 | 도로 | 6.40m | [위치](https://www.openstreetmap.org/node/3401289398) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223188269587) |
| 상도 | 1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401294930) | [사진](https://commons.wikimedia.org/wiki/File:20211115_%EC%83%81%EB%8F%84%EC%97%AD_1%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 숭실대입구 | 4 | 유리 | 사진과 도로 | 5.30m | [위치](https://www.openstreetmap.org/node/3401294936) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-738-Soongsil-university-station-entrance-4-20191023-133924.jpg) |
| 총신대입구 | 11 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401296504) | [사진](https://commons.wikimedia.org/wiki/File:20220209_%EC%9D%B4%EC%88%98%EC%97%AD11%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 봉화산 | 1 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401296518) | [사진](https://commons.wikimedia.org/wiki/File:Bonghwasan_Seouruiryowon_Station_20140228_171922.JPG) |
| 상월곡 | 2 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401296556) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-642-Sangwolgok-station-entrance-2-20181125-142130.jpg) |
| 안암 | 2 | 개방 | 사진과 도로 | 5.70m | [위치](https://www.openstreetmap.org/node/3401296570) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-639-Anam-station-entrance-2-20181125-151826.jpg) |
| 안암 | 3 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401296571) | [사진](https://commons.wikimedia.org/wiki/File:An-am_Subway_Station_-_panoramio.jpg) |
| 창신 | 3 | 개방 | 사진과 도로 | 6.40m | [위치](https://www.openstreetmap.org/node/3401296581) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-637-Changsin-station-entrance-3-20181125-155054.jpg) |
| 창신 | 4 | 개방 | 사진과 도로 | 7.50m | [위치](https://www.openstreetmap.org/node/3401296583) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-637-Changsin-station-entrance-4-20181125-154930.jpg) |
| 동묘앞 | 2 | 건물 | 건물 외벽 | 0.00m | [위치](https://www.openstreetmap.org/node/3401296592) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222616615809) |
| 동묘앞 | 3 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401297193) | [사진](https://commons.wikimedia.org/wiki/File:127_Dongmyo_Exit_3.JPG) |
| 청담 | 11 | 개방 | 사진과 도로 | 5.30m | [위치](https://www.openstreetmap.org/node/3401324794) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-729-Cheongdam-station-entrance-11-20181123-110216.jpg) |
| 청담 | 12 | 개방 | 사진과 도로 | 7.21m | [위치](https://www.openstreetmap.org/node/3401324798) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222928107790) |
| 어린이대공원 | 4 | 개방 | 사진과 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3401334026) | [사진](https://commons.wikimedia.org/wiki/File:Q68853_Children%27s_Grand_Park_A04.jpg) |
| 공릉 | 3 | 유리 | 도로 | 6.00m | [위치](https://www.openstreetmap.org/node/3401383830) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-716-Gongneung-station-entrance-2-20181122-145122.jpg) |
| 하계 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401386236) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-715-Hagye-station-entrance-2-20181122-143526.jpg) |
| 하계 | 3 | 유리 | 역 중심 | 1.00m | [위치](https://www.openstreetmap.org/node/3401386237) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222750273408) |
| 장암 | 1 | 유리 | 역 중심 | 3.00m | [위치](https://www.openstreetmap.org/node/3401411195) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-709-Jangam-station-entrance-1-20181122-130848.jpg) |
| 효창공원앞 | 2 | 유리 | 사진과 도로 | 7.00m | [위치](https://www.openstreetmap.org/node/3401440050) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-627-Hyochang-park-station-entrance-2-20191021-080242.jpg) |
| 대흥 | 2 | 유리 | 사진과 도로 | 4.60m | [위치](https://www.openstreetmap.org/node/3401440061) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-625-Daeheung-station-entrance-2-20191022-072420.jpg) |
| 광흥창 | 2 | 개방 | 사진과 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3401440064) | [사진](https://commons.wikimedia.org/wiki/File:SMRT_Seoul_Subway_Line_6_Gwangheungchang_Station_Entrancde_No.2.jpg) |
| 상수 | 1 | 개방 | 사진과 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3401440069) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-623-Sangsu-station-entrance-1-20191022-080026.jpg) |
| 디지털미디어시티 | 4 | 건물 | 건물 외벽 | 6.00m | [위치](https://www.openstreetmap.org/node/3401440796) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-618-Digital-media-city-station-entrance-4-20191023-090140.jpg) |
| 디지털미디어시티 | 1 | 유리 | 사진과 도로 | 4.70m | [위치](https://www.openstreetmap.org/node/3401440797) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-618-Digital-media-city-station-entrance-1-20191023-090018.jpg) |
| 디지털미디어시티 | 7 | 유리 | 도로(추정) | 2.50m | [위치](https://www.openstreetmap.org/node/3401440800) | 사진 없음 |
| 디지털미디어시티 | 8 | 유리 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3401440801) | 사진 없음 |
| 디지털미디어시티 | 9 | 유리 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3401440802) | 사진 없음 |
| 독바위 | 1 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401440828) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-613-Dokbawi-station-entrance-1-20191022-111418.jpg) |
| 쌍문 | 1 | 판형 | 사진과 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3401474880) | [사진](https://commons.wikimedia.org/wiki/File:20220108_%EC%8C%8D%EB%AC%B8%EC%97%AD_1%EB%B2%88_%EC%B6%9C%EA%B5%AC.jpg) |
| 쌍문 | 2 | 판형 | 사진과 도로 | 5.00m | [위치](https://www.openstreetmap.org/node/3401474881) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222718022559) |
| 수유 | 1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401474885) | [사진](https://commons.wikimedia.org/wiki/File:Suyu_Station_20140228_150101.JPG) |
| 고덕 | 4 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401477822) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-552-Godeok-station-entrance-4-20180914-124006.jpg) |
| 명일 | 4 | 유리 | 사진과 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3401477825) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-551-Myeongil-station-entrance-4-20180914-122700.jpg) |
| 길음 | 6 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401490110) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-417-Gireum-station-entrance-06-20181126-101110.jpg) |
| 행당 | 4 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403034380) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222866258017) |
| 동대문 | 1 | 유리 | 사진과 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3403067497) | [사진](https://mediahub.seoul.go.kr/archives/2001512) |
| 회현 | 6 | 개방 | 사진과 도로 | 5.70m | [위치](https://www.openstreetmap.org/node/3403067544) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-425-Hoehyeon-station-entrance-6-20181125-080746.jpg) |
| 신용산 | 3 | 판형 | 사진과 도로 | 5.70m | [위치](https://www.openstreetmap.org/node/3403175969) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-429-Sinyongsan-station-entrance-3-20191022-153642.jpg) |
| 인덕원 | 8 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403176439) | [사진](https://commons.wikimedia.org/wiki/File:20200903_%EC%9D%B8%EB%8D%95%EC%9B%90%EC%97%AD_8%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 광화문 | 7 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403193753) | [사진](https://commons.wikimedia.org/wiki/File:20240413_%EA%B4%91%ED%99%94%EB%AC%B8_7%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 서대문 | 1 | 개방 | 도로 | 5.30m | [위치](https://www.openstreetmap.org/node/3403203397) | [사진](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=4055) |
| 영등포구청 | 1 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403318812) | [사진](https://www.youtube.com/watch?v=kHfei3AYJTU&t=42s) |
| 영등포구청 | 5 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403318813) | [사진](https://www.youtube.com/watch?v=4tiRcXNcqDk&t=177s) |
| 영등포구청 | 2 | 판형 | 추정 | 0.00m | [위치](https://www.openstreetmap.org/node/3403318814) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-Yeongdeungpo-gu-office-station-entrance-2-20181121-091420.jpg) |
| 영등포구청 | 6 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/5423183415) | [사진](https://m.blog.naver.com/tokeruna26/224497529314) |
| 영등포구청 | 7 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3403318811) | 사진 없음 |
| 오목교 | 1 | 건물 | 건물 외벽 | 4.80m | [위치](https://www.openstreetmap.org/node/3403358377) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-521-Omokgyo-station-entrance-1-20180915-174910.jpg) |
| 발산 | 1 | 개방 | 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3403526286) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-515-Balsan-station-entrance-1-20180915-164746.jpg) |
| 대화 | 1 | 유리 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3403538128) | [사진](https://commons.wikimedia.org/wiki/File:20241020_%EB%8C%80%ED%99%94%EC%97%AD_1%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 원흥 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538179) | [사진](https://commons.wikimedia.org/wiki/File:Wonheung_Station_20150304_160453.jpg) |
| 녹번 | 4 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538899) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-323-Nokbeon-station-entrance-4-20191022-130814.jpg) |
| 독립문 | 2 | 판형 | 사진과 도로 | 6.00m | [위치](https://www.openstreetmap.org/node/3403538907) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-326-Dongnimmun-station-entrance-2-20181123-170906.jpg) |
| 독립문 | 3 | 판형 | 도로 | 5.70m | [위치](https://www.openstreetmap.org/node/3403538909) | [사진](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=4042) |
| 안국 | 1 | 건물 | 건물 외벽 | 6.00m | [위치](https://www.openstreetmap.org/node/3403538918) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-328-Anguk-station-entrance-1-20181126-081934.jpg) |
| 안국 | 6 | 개방 | 사진과 도로 | 4.35m | [위치](https://www.openstreetmap.org/node/3403538919) | [사진](https://commons.wikimedia.org/wiki/File:Seoul_Metro_Anguk_Station.jpg) |
| 개화산 | 1 | 건물 | 건물 외벽 | 6.50m | [위치](https://www.openstreetmap.org/node/3403547102) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-511-Gaehwasan-station-entrance-1-20180914-171430.jpg) |
| 방화 | 1 | 유리 | 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3403554784) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-510-Banghwa-station-entrance-1-20180914-173302.jpg) |
| 방화 | 2 | 유리 | 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3403554785) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-510-Banghwa-station-entrance-2-20180914-173134.jpg) |
| 신사 | 3 | 유리 | 사진과 도로 | 6.40m | [위치](https://www.openstreetmap.org/node/3403630033) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-337-Sinsa-station-entrance-3-20181125-100156.jpg) |
| 신림 | 1 | 유리 | 도로 | 7.00m | [위치](https://www.openstreetmap.org/node/3404821000) | [사진](https://commons.wikimedia.org/wiki/File:20230620_%EC%8B%A0%EB%A6%BC%EC%97%AD_1%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 신림 | 2 | 판형 | 도로(추정) | 0.50m | [위치](https://www.openstreetmap.org/node/3404821001) | [사진](https://m.blog.naver.com/tokeruna26/224497529314) |
| 신림 | 3 | 판형 | 도로(추정) | 0.50m | [위치](https://www.openstreetmap.org/node/3404820999) | [사진](https://commons.wikimedia.org/wiki/File:20211115_%EC%8B%A0%EB%A6%BC%EC%97%AD_3%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 신림 | 5 | 유리 | 사진과 도로 | 3.50m | [위치](https://www.openstreetmap.org/node/3404820997) | [사진](https://commons.wikimedia.org/wiki/File:20250705_%EC%8B%A0%EB%A6%BC%EC%97%AD_5%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 신림 | 6 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3404820996) | 사진 없음 |
| 신림 | 7 | 아치 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404820995) | [사진](https://commons.wikimedia.org/wiki/File:Q487848_Sillim_A05.jpg) |
| 서울대입구 | 5 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404830009) | [사진](https://commons.wikimedia.org/wiki/File:20200906_%EC%84%9C%EC%9A%B8%EB%8C%80%EC%9E%85%EA%B5%AC%EC%97%AD_5%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 서울대입구 | 2 | 유리 | 사진과 도로 | 6.40m | [위치](https://www.openstreetmap.org/node/3404830014) | [사진](https://commons.wikimedia.org/wiki/File:Seoul_National_University_Stn._Exit_2.jpg) |
| 서울대입구 | 7 | 판형 | 도로(추정) | 7.50m | [위치](https://www.openstreetmap.org/node/3404830010) | 사진 없음 |
| 서울대입구 | 8 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3404830011) | 사진 없음 |
| 대치 | 5 | 판형 | 사진과 도로 | 4.70m | [위치](https://www.openstreetmap.org/node/3404836892) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-345-Daechi-station-entrance-5-20181123-152902.jpg) |
| 대청 | 3 | 판형 | 사진과 도로 | 6.40m | [위치](https://www.openstreetmap.org/node/3404838203) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-347-Daecheong-station-entrance-3-20181123-155036.jpg) |
| 잠실새내 | 7 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404877576) | [사진](https://commons.wikimedia.org/wiki/File:20250723_%EC%9E%A0%EC%8B%A4%EC%83%88%EB%82%B4%EC%97%AD_7%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 잠실새내 | 8 | 유리 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3404877580) | [사진](https://m.blog.naver.com/tokeruna26/224497529314) |
| 잠실새내 | 3 | 유리 | 도로(추정) | 3.00m | [위치](https://www.openstreetmap.org/node/3404877578) | 사진 없음 |
| 잠실새내 | 4 | 유리 | 도로(추정) | 3.50m | [위치](https://www.openstreetmap.org/node/3404877579) | 사진 없음 |
| 잠실새내 | 5 | 유리 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/4650887402) | 사진 없음 |
| 잠실새내 | 6 | 유리 | 도로(추정) | 7.50m | [위치](https://www.openstreetmap.org/node/3404877574) | 사진 없음 |
| 신도림 | 1 | 전용 모형 | 사진과 건물 윤곽 | 8.17m | [위치](https://www.openstreetmap.org/node/3404817226) | [사진](https://commons.wikimedia.org/wiki/File:Q43298_Sindorim_B04.JPG) |
| 신도림 | 2 | 판형(추정) | 역(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3404817228) | 사진 없음 |
| 신도림 | 3 | 판형(추정) | 역(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3404817227) | 사진 없음 |
| 성수 | 1 | 아치 | 사진과 도로 | 0.50m | [위치](https://www.openstreetmap.org/node/3404887383) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-211-Seongsu-station-entrance-1-20181123-082900.jpg) |
| 성수 | 4 | 아치(추정) | 1번과 대칭(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3404887384) | 사진 없음 |
| 성수 | 3 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404887386) | [사진](https://www.youtube.com/watch?v=B_aemPKmk_0&t=6s) |
| 뚝섬 | 7 | 아치 | 도로 | 3.50m | [위치](https://www.openstreetmap.org/node/3404892520) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-210-Ttukseom-station-entrance-7-20181122-093412.jpg) |
| 을지로입구 | 6 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404901189) | [사진](https://commons.wikimedia.org/wiki/File:Q487872_Euljiro_1%28il%29-ga_A04.JPG) |
| 을지로입구 | 1-1 | 판형 | 도로(추정) | 3.00m | [위치](https://www.openstreetmap.org/node/8212227135) | 사진 없음 |
| 을지로입구 | 3 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3404901186) | 사진 없음 |
| 을지로입구 | 4 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3404901187) | 사진 없음 |
| 을지로입구 | 5 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3404901188) | 사진 없음 |
| 시청 | 5 | 개방 | 도로 | 6.40m | [위치](https://www.openstreetmap.org/node/3404904655) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222616577209) |
| 시청 | 2 | 판형 | 사진과 도로 | 2.50m | [위치](https://www.openstreetmap.org/node/3404904658) | [사진](https://commons.wikimedia.org/wiki/File:Q246660_City_Hall_A04.JPG) |
| 시청 | 3 | 개방 | 도로(추정) | 3.00m | [위치](https://www.openstreetmap.org/node/3404904657) | 사진 없음 |
| 시청 | 6 | 개방 | 도로(추정) | 0.50m | [위치](https://www.openstreetmap.org/node/3404904659) | 사진 없음 |
| 시청 | 7 | 개방 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3404904660) | 사진 없음 |
| 시청 | 9 | 개방 | 사진과 도로 | 2.50m | [위치](https://www.openstreetmap.org/node/3404904666) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-City-hall-station-entrance-09-20181122-074448.jpg) |
| 시청 | 10 | 개방 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3404904665) | 사진 없음 |
| 시청 | 11 | 개방 | 도로(추정) | 2.50m | [위치](https://www.openstreetmap.org/node/3404904663) | 사진 없음 |
| 시청 | 12 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3404904662) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-City-hall-station-entrance-12-20181126-073604.jpg) |
| 홍대입구 | 7 | 유리 | 사진과 도로 | 5.30m | [위치](https://www.openstreetmap.org/node/3404932007) | [사진](https://commons.wikimedia.org/wiki/File:Korail-K314-Hongik-university-station-entrance-7-20191023-080740.jpg) |
| 홍대입구 | 9 | 판형 | 사진과 도로 | 7.20m | [위치](https://www.openstreetmap.org/node/3404932011) | [사진](https://commons.wikimedia.org/wiki/File:Hongik-university-station-entrance-9-20181121-083316.jpg) |
| 홍대입구 | 1 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3404932012) | [사진](https://m.blog.naver.com/tokeruna26/224497529314) |
| 홍대입구 | 3 | 판형 | 도로(추정) | 2.50m | [위치](https://www.openstreetmap.org/node/3404932004) | 사진 없음 |
| 홍대입구 | 4 | 판형 | 도로(추정) | 0.50m | [위치](https://www.openstreetmap.org/node/3404932005) | 사진 없음 |
| 홍대입구 | 5 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3404932006) | 사진 없음 |
| 홍대입구 | 8 | 판형 | 사진과 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3404932010) | [사진](https://commons.wikimedia.org/wiki/File:Hongik-university-station-entrance-8-20181121-083542.jpg) |
| 망월사 | 1 | 건물 | 건물 외벽 | 4.35m | [위치](https://www.openstreetmap.org/node/3404991198) | [사진](https://commons.wikimedia.org/wiki/File:%EB%A7%9D%EC%9B%94%EC%82%AC%EC%97%AD_1%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 도봉 | 3 | 건물 | 도로 | 7.07m | [위치](https://www.openstreetmap.org/node/3404991203) | [사진](https://commons.wikimedia.org/wiki/File:Korail-114-Dobong-station-entrance-3-20181126-123802.jpg) |
| 방학 | 1 | 판형 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3404991204) | [사진](https://commons.wikimedia.org/wiki/File:Korail_banghak_station_exit1.jpg) |
| 녹천 | 3 | 아치 | 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3404991209) | [사진](https://www.youtube.com/watch?v=0yLHzcPJ5go&t=435s) |
| 월계 | 3 | 아치 | 역 중심 | 4.50m | [위치](https://www.openstreetmap.org/node/3404991214) | [사진](https://commons.wikimedia.org/wiki/File:Korail-118-Wolgye-station-entrance-3-20181126-134330.jpg) |
| 청량리 | 2 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404991232) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222616703552) |
| 종로5가 | 1 | 판형 | 사진과 도로 | 5.30m | [위치](https://www.openstreetmap.org/node/3404991255) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-129-Jongno-5ga-station-entrance-01-20181122-114940.jpg) |
| 종로5가 | 3 | 판형 | 도로 | 4.50m | [위치](https://www.openstreetmap.org/node/3404991257) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-129-Jongno-5ga-station-entrance-03-20181122-114856.jpg) |
| 대방 | 3 | 건물 | 건물 외벽 | 1.60m | [위치](https://www.openstreetmap.org/node/3404991287) | [사진](https://commons.wikimedia.org/wiki/File:20230621_%EB%8C%80%EB%B0%A9%EC%97%AD_3%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 석수 | 1 | 건물 | 건물 외벽 | 6.50m | [위치](https://www.openstreetmap.org/node/3404991298) | [사진](https://commons.wikimedia.org/wiki/File:230813_%EC%84%9D%EC%88%98%EC%97%AD_%EC%A0%95%EB%A9%B4.jpg) |
| 관악 | 2 | 유리 | 사진 | 7.50m | [위치](https://www.openstreetmap.org/node/3405090068) | [사진](https://commons.wikimedia.org/wiki/File:20230712_%EA%B4%80%EC%95%85%EC%97%AD_2%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 서강대 | 2 | 유리 | 도로 | 5.70m | [위치](https://www.openstreetmap.org/node/3406378780) | [사진](https://commons.wikimedia.org/wiki/File:Korail-K313-Sogang-university-station-entrance-2-20191023-082702.jpg) |
| 한남 | 1 | 건물 | 건물 외벽 | 6.00m | [위치](https://www.openstreetmap.org/node/3406529998) | [사진](https://commons.wikimedia.org/wiki/File:Korail-K113-Hannam-station-entrance-1-20191023-095436.jpg) |
| 덕소 | 1 | 건물 | 건물 외벽 | 8.00m | [위치](https://www.openstreetmap.org/node/3406591686) | [사진](https://commons.wikimedia.org/wiki/File:Korail_Deokso_Station_Exit1.jpg) |
| 매교 | 1 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3406668526) | [사진](https://commons.wikimedia.org/wiki/File:Maegyo_Station_20131130_080636.jpg) |
| 매탄권선 | 4 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3406698019) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222787440621) |
| 매탄권선 | 1 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3406698022) | [사진](https://commons.wikimedia.org/wiki/File:Maetangwonseon_Station_20131130_084358.jpg) |
| 부개 | 1 | 판형 | 역 중심 | 6.00m | [위치](https://www.openstreetmap.org/node/3406758808) | [사진](https://commons.wikimedia.org/wiki/File:%EB%B6%80%EA%B0%9C%EC%97%AD.jpg) |
| 간석 | 1 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3406758822) | [사진](https://commons.wikimedia.org/wiki/File:%EA%B0%84%EC%84%9D%EC%97%AD_1%EB%B2%88_%EC%B6%9C%EA%B5%AC.jpg) |
| 간석 | 2 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3406758823) | [사진](https://commons.wikimedia.org/wiki/File:%EA%B0%84%EC%84%9D%EC%97%AD_2%EB%B2%88%EC%B6%9C%EA%B5%AC%EC%AA%BD.jpg) |
| 제물포 | 1 | 건물 | 건물 외벽 | 7.00m | [위치](https://www.openstreetmap.org/node/3406758832) | [사진](https://commons.wikimedia.org/wiki/File:%EC%A0%9C%EB%AC%BC%ED%8F%AC%EC%97%AD_1%EB%B2%88%EC%B6%9C%EA%B5%AC%EC%AA%BD.jpg) |
| 국제업무지구 | 5 | 아치 | 도로 | 4.35m | [위치](https://www.openstreetmap.org/node/3406783893) | [사진](https://commons.wikimedia.org/wiki/File:Incheon_Songdo_International_Business_District_metro_station.JPG) |
| 수내 | 3 | 판형 | 역 중심 | 0.00m | [위치](https://www.openstreetmap.org/node/3406803030) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222624460379) |
| 동막 | 1 | 아치 | 사진과 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3408130064) | [사진](https://commons.wikimedia.org/wiki/File:Incheon-Rapid-Transit-1-Dongmak-station-1-entrance.jpg) |
| 예술회관 | 2 | 유리 | 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3408130696) | [사진](https://commons.wikimedia.org/wiki/File:%EC%9D%B8%EC%B2%9C_%EC%98%88%EC%88%A0%ED%9A%8C%EA%B4%80%EC%97%AD_2%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 작전 | 1 | 개방 | 사진과 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3408130755) | [사진](https://commons.wikimedia.org/wiki/File:IRTC-Jakjeon_Station-Exit_no.1.JPG) |
| 경인교대입구 | 1 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130768) | [사진](https://commons.wikimedia.org/wiki/File:IRTC-Gyeongin_Natl_Univ_of_Educ_Station-Exit_no.1.JPG) |
| 선정릉 | 3 | 판형 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3408222533) | [사진](https://commons.wikimedia.org/wiki/File:20260814_%EC%84%A0%EC%A0%95%EB%A6%89%EC%97%AD_3%EB%B2%88_%EC%B6%9C%EA%B5%AC.jpg) |
| 압구정로데오 | 7 | 유리 | 사진과 도로 | 4.70m | [위치](https://www.openstreetmap.org/node/3408226165) | [사진](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K212-Apgujeongrodeo-station-entrance-7-20181123-120814.jpg) |
| 압구정로데오 | 2 | 개방 | 사진과 도로 | 5.30m | [위치](https://www.openstreetmap.org/node/3408226166) | [사진](https://commons.wikimedia.org/wiki/File:Apgujeong_Rodeo_Stantion_Exit_2_2012.JPG) |
| 공항화물청사 | 2 | 아치 | 역 중심 | 4.61m | [위치](https://www.openstreetmap.org/node/3408263977) | [사진](https://m.blog.naver.com/qkrtmdwns0x/220277041363) |
| 양재시민의숲 | 1 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408315045) | [사진](https://m.blog.naver.com/qkrtmdwns0x/220347648252) |
| 의정부중앙 | 2 | 유리 | 계단 | 1.00m | [위치](https://www.openstreetmap.org/node/3408392955) | [사진](https://commons.wikimedia.org/wiki/File:Uijeongbu_Jung-ang_Station_Entrance2.jpg) |
| 수지구청 | 1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/4066059970) | [사진](https://m.blog.naver.com/qkrtmdwns0x/220617027120) |
| 마곡 | 1 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/4603040884) | [사진](https://commons.wikimedia.org/wiki/File:20241026_%EB%A7%88%EA%B3%A1%EC%97%AD_1%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 검단사거리 | 1 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/4651015179) | [사진](https://m.blog.naver.com/qkrtmdwns0x/220804307903) |
| 숭의 | 4 | 판형 | 사진과 도로 | 1.50m | [위치](https://www.openstreetmap.org/node/4896547596) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222700252647) |
| 만수 | 4 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021522531) | [사진](https://m.blog.naver.com/qkrtmdwns0x/220804366893) |
| 서해구청 | 1 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021594244) | [사진](https://commons.wikimedia.org/wiki/File:Q20823464_Seo-gu_Office_I210_Exit1.jpg) |
| 완정 | 1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021652786) | [사진](https://m.blog.naver.com/qkrtmdwns0x/220804312826) |
| 완정 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021652787) | [사진](https://commons.wikimedia.org/wiki/File:Q20823459_Wanjeong_Station_Exit_2.jpg) |
| 독정 | 1 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021665335) | [사진](https://m.blog.naver.com/qkrtmdwns0x/220804315506) |
| 삼동 | 1 | 건물 | 건물 외벽 | 0.00m | [위치](https://www.openstreetmap.org/node/5021735066) | [사진](https://commons.wikimedia.org/wiki/File:Samdong_Station_Exit_1.jpg) |
| 언주 | 1 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021735068) | [사진](https://commons.wikimedia.org/wiki/File:Eonju_Station_20150328_141620467.JPG) |
| 석바위시장 | 1 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021750538) | [사진](https://m.blog.naver.com/qkrtmdwns0x/220804353493) |
| 상현 | 1 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021777101) | [사진](https://m.blog.naver.com/qkrtmdwns0x/220617038586) |
| 광교중앙 | 4 | 유리 | 사진과 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/5021801272) | [사진](https://commons.wikimedia.org/wiki/File:Q21025132_Gwanggyo_Jungang_A04.jpg) |
| 주안국가산단 | 1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021826301) | [사진](https://commons.wikimedia.org/wiki/File:Q20823472_Juan_National_Industrial_Complex_Exit_1.jpg) |
| 모래내시장 | 1 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021867720) | [사진](https://m.blog.naver.com/qkrtmdwns0x/220804364312) |
| 모래내시장 | 4 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021868223) | [사진](https://commons.wikimedia.org/wiki/File:%EB%AA%A8%EB%9E%98%EB%82%B4%EC%8B%9C%EC%9E%A5%EC%97%AD4%EB%B2%88%EC%B6%9C%EA%B5%AC_2024.jpg) |
| 성복 | 1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021935287) | [사진](https://m.blog.naver.com/qkrtmdwns0x/220617033337) |
| 화계 | 2 | 건물 | 건물 외벽 | 1.60m | [위치](https://www.openstreetmap.org/node/5086939515) | [사진](https://m.blog.naver.com/qkrtmdwns0x/221108665282) |
| 아시아드경기장 | 1 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5213532058) | [사진](https://commons.wikimedia.org/wiki/File:Q20823463_Asiad_Stadium_Station_Exit_1.jpg) |
| 시흥능곡 | 1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5715318302) | [사진](https://commons.wikimedia.org/wiki/File:SIheung_Neunggok_Stn._Entrance_1.jpg) |
| 시흥시청 | 3 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5715318310) | [사진](https://commons.wikimedia.org/wiki/File:Siheung_City_Hall_Stn._Entrance_3.jpg) |
| 가재울 | 1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5748704433) | [사진](https://commons.wikimedia.org/wiki/File:ITC-Gajaeul_Stn-Exit_1.jpg) |
| 가오리 | 2 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5917225407) | [사진](https://m.blog.naver.com/qkrtmdwns0x/221108667542) |
| 삼양 | 1 | 판형 | 사진과 도로 | 3.50m | [위치](https://www.openstreetmap.org/node/5917225410) | [사진](https://m.blog.naver.com/qkrtmdwns0x/221108662657) |
| 선부 | 1 | 판형 | 역 중심 | 0.00m | [위치](https://www.openstreetmap.org/node/5921531685) | [사진](https://commons.wikimedia.org/wiki/File:Seonbu_Stn._Entrance_1.jpg) |
| 마곡나루 | 5 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5968926279) | [사진](https://www.airportrailroad.com/train/normal/info/049/0) |
| 중앙보훈병원 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/6102706364) | [사진](https://commons.wikimedia.org/wiki/File:938_VHS_Medical_Center_Exit.2.jpg) |
| 송파나루 | 1 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/6102706381) | [사진](https://commons.wikimedia.org/wiki/File:934_Songpanaru_Exit.1.jpg) |
| 킨텍스 | 1 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/6139304189) | [사진](https://commons.wikimedia.org/wiki/File:20241230_%ED%82%A8%ED%85%8D%EC%8A%A4%EC%97%AD_1%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 킨텍스 | 5 | 판형 | 역 중심 | 0.00m | [위치](https://www.openstreetmap.org/node/6139304190) | [사진](https://commons.wikimedia.org/wiki/File:20241230_%ED%82%A8%ED%85%8D%EC%8A%A4%EC%97%AD_5%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 킨텍스 | 2 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/6139304194) | [사진](https://commons.wikimedia.org/wiki/File:20241230_%ED%82%A8%ED%85%8D%EC%8A%A4%EC%97%AD_2%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 미사 | 2 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/7797852235) | [사진](https://commons.wikimedia.org/wiki/File:20200808_%EB%AF%B8%EC%82%AC%EC%97%AD_2%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 독립문 | 3-1 | 판형 | 사진과 도로 | 5.70m | [위치](https://www.openstreetmap.org/node/8218137042) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222665119235) |
| 경기광주 | 2 | 건물 | 건물 외벽 | 1.60m | [위치](https://www.openstreetmap.org/node/8233523244) | [사진](https://sta.nuttari.net/overseas/korea/gyeonggang/gyeonggi-gwangju) |
| 송도달빛축제공원 | 1 | 판형 | 역 중심 | 0.00m | [위치](https://www.openstreetmap.org/node/8239031460) | [사진](https://commons.wikimedia.org/wiki/File:Songdo_Moonlight_Festival_Park_Station_exit_1.jpg) |
| 죽전 | 2 | 건물 | 건물 외벽 | 6.50m | [위치](https://www.openstreetmap.org/node/3406775042) | — |
| 죽전 | 3 | 건물 | 건물 외벽 | 6.50m | [위치](https://www.openstreetmap.org/node/3406775041) | — |
| 어천 | 1 | 건물 | 건물 외벽 | 6.50m | [위치](https://www.openstreetmap.org/node/8292641501) | [사진](https://commons.wikimedia.org/wiki/File:20201002_%EC%96%B4%EC%B2%9C%EC%97%AD_1%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 사리 | 1 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8292665749) | [사진](https://commons.wikimedia.org/wiki/File:20200917_%EC%82%AC%EB%A6%AC%EC%97%AD_1%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 진접 | 2 | 유리 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8539885739) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223061825159) |
| 당곡 | 1 | 판형 | 사진과 도로 | 6.40m | [위치](https://www.openstreetmap.org/node/9787649491) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222763617641) |
| 보라매병원 | 1 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/9787649493) | [사진](https://commons.wikimedia.org/wiki/File:20220210_%EB%B3%B4%EB%9D%BC%EB%A7%A4%EB%B3%91%EC%9B%90%EC%97%AD_1%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) · [측면](https://commons.wikimedia.org/wiki/File:20220124_%EB%B3%B4%EB%9D%BC%EB%A7%A4%EB%B3%91%EC%9B%90%EC%97%AD_%EC%B6%9C%EC%9E%85%EA%B5%AC.jpg) |
| 원종 | 4 | 판형 | 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/11015720683) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223201004842) |
| 고속터미널 | 5 | 아치 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3146849639) | [사진](https://m.blog.naver.com/jeon704/223625328457) |
| 천호 | 10 | 유리 | 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3396455850) | [사진](https://m.blog.naver.com/jeon704/223245720880) |
| 잠실 | 10 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171598) | [사진](https://m.blog.naver.com/jeon704/222599287500) |
| 모란 | 4 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171657) | [사진](https://m.blog.naver.com/jeon704/222135622170) |
| 청구 | 3 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401297210) | [사진](https://m.blog.naver.com/gtree5115/224364772359) |
| 노원 | 10 | 판형 | 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3401392480) | [사진](https://m.blog.naver.com/gtree5115/224364645939) |
| 경마공원 | 2 | 아치 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403176404) | [사진](https://m.blog.naver.com/jeon704/224413040473) |
| 수리산 | 3 | 판형 | 사진과 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3403270357) | [사진](https://m.blog.naver.com/jeon704/223845402354) |
| 화서 | 5 | 아치 | 역 중심 | 0.00m | [위치](https://www.openstreetmap.org/node/8212082156) | [사진](https://m.blog.naver.com/jeon704/222096891259) |

## 7·8호선에 더한 출구

위 표에 없던 7·8호선 역의 출구를 같은 지도 자료에서 찾아 더했다. 차도, 건물, 다른 출구, 지상 선로와 겹치지 않고 비탈이 0.9 m 안인 곳만 넣었다. 도로는 게임에 그린 폭을 쓰므로, 지도 위치가 차도 안에 들어가는 출구는 보도까지 옮겼다.

방향 근거가 '사진과 도로'인 출구는 사진에서 차도가 어느 쪽에 있는지 보고 들어가는 방향을 정했다. '도로'는 가까운 도로를 따라 역 중심 쪽으로 내려간다고 본 추정이다. 이미 사진으로 확인한 출구에 같은 규칙을 대면 열에 일곱쯤 맞는다. '사진 없음'인 출구의 차양과 색은 같은 역에서 번호가 가까운 출구를 따랐고, 그런 출구도 없으면 지붕 없는 화강석 입구로 두었다. 실제 모양과 다를 수 있다.

다산 1·2번, 단대오거리 5번, 모란 11번, 부천시청 2번, 삼산체육관 5번, 상동 8번, 노원 6번은 나중에 더했다. 노원 6번은 사진처럼 차도를 오른쪽에 두고 보도 가운데에 놓았다. 실제 입구는 폭 3.16 m보다 넓다. 삼산체육관 5번의 모양은 사진을 따랐다. 사진에 번호는 없지만 1~4번과 지붕이 달라 5번으로 보았고, 방향은 추정이다. 나머지 여섯 곳은 번호가 보이는 사진을 찾지 못해 방향과 모양이 추정이다. 다산 1·2번의 방향은 3·4번을 따랐다. 노원 5번, 태릉입구 2번, 구리 6·7번, 남위례 1·5번, 몽촌토성 1번은 지도의 점이 건물 안이거나 놓을 자리가 없어 넣지 않았다.

일산 1번은 지도 점이 역 건물 안에 있어 건물 앞벽으로 옮겼다. 표의 15.54m는 지도 점에서 옮긴 거리이며, 앞벽의 자리는 앱의 역 건물 모형에 맞춘 추정이다.

관악 2번은 사진에서 역 건물이 출구 뒤에 있어, 건물을 보고 섰던 방향을 뒤집었다.

앱은 넓은 도로를 비탈의 높은 쪽에 맞추므로 낮은 쪽 보도가 땅보다 높다. 보도가 땅보다 15 cm 넘게 높은 출구는 보도 높이에 세운다. 둘레의 포장은 보도나 땅으로 비스듬히 내려가고, 60 cm 넘게 떨어지는 곳에는 바닥을 받치고 난간을 두른다. 건물 윤곽은 1~2 m씩 어긋나 있어, 출구나 그 앞 2.2 m에 걸친 건물은 2 m 안에서 가장 짧은 쪽으로 비켜 놓는다. 높이와 비킨 거리는 모형을 맞추기 위한 것이며 실측이 아니다.

가산디지털단지 10번은 지도에서 계단이 옆 건물의 벽에서 끝난다. 벽 앞에 사람이 설 자리를 두려고 내려가는 쪽으로 2m 물렸다. 사진으로 확인한 자리가 아니라 추정이다.

| 역 | 출구 | 차양 | 방향 근거 | 입구 위치 조정 | 지도 | 사진 |
|---|---|---|---|---:|---|---|
| 잠실 | 1 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171489) | 사진 없음 |
| 잠실 | 2 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171490) | 사진 없음 |
| 잠실 | 2-1 | 판형 | 도로 | 1.50m | [위치](https://www.openstreetmap.org/node/3401171491) | 사진 없음 |
| 잠실 | 2-2 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/7218094717) | 사진 없음 |
| 잠실 | 2-3 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/7218094718) | 사진 없음 |
| 잠실 | 3 | 판형 | 도로 | 5.50m | [위치](https://www.openstreetmap.org/node/3401171492) | 사진 없음 |
| 잠실 | 5 | 판형 | 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3401171594) | 사진 없음 |
| 잠실 | 7 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/357880576) | 사진 없음 |
| 잠실 | 8 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3413847626) | 사진 없음 |
| 잠실 | 11 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171597) | 사진 없음 |
| 잠실 | 4 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3401171593) | 사진 없음 |
| 잠실 | 6 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3401171595) | 사진 없음 |
| 상동 | 2 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/2697271774) | 사진 없음 |
| 상동 | 3 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/2697271772) | 사진 없음 |
| 상동 | 4 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/2712534499) | 사진 없음 |
| 상동 | 5 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/2697271771) | 사진 없음 |
| 상동 | 6 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/2697271769) | 사진 없음 |
| 상동 | 7 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/2697271770) | 사진 없음 |
| 상동 | 8 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/2697271830) | 사진 없음 |
| 부천시청 | 3 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/2735909680) | 사진 없음 |
| 부천시청 | 4 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/2735909665) | 사진 없음 |
| 부천시청 | 5 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/2735909669) | 사진 없음 |
| 부천시청 | 2 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/2735909685) | 사진 없음 |
| 고속터미널 | 1 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3146856929) | 사진 없음 |
| 고속터미널 | 6 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3146857229) | 사진 없음 |
| 고속터미널 | 8 | 아치 | 도로 | 0.50m | [위치](https://www.openstreetmap.org/node/3146849197) | 사진 없음 |
| 고속터미널 | 8-1 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3146857129) | 사진 없음 |
| 고속터미널 | 8-2 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3146849198) | 사진 없음 |
| 가산디지털단지 | 4 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3192369180) | 사진 없음 |
| 가산디지털단지 | 5 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3192369182) | 사진 없음 |
| 가산디지털단지 | 6 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3192369178) | 사진 없음 |
| 가산디지털단지 | 7 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3191735345) | 사진 없음 |
| 가산디지털단지 | 8 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/13011535791) | 사진 없음 |
| 가산디지털단지 | 9 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3191735569) | [사진](https://commons.wikimedia.org/wiki/File:%EA%B0%80%EC%82%B0%EB%94%94%EC%A7%80%ED%84%B8%EB%8B%A8%EC%A7%80%EC%97%AD_9%EB%B2%88_%EC%B6%9C%EA%B5%AC%2C_2025%EB%85%84_12%EC%9B%94_%EA%B2%A8%EC%9A%B8_%ED%92%8D%EA%B2%BD.jpg) |
| 가산디지털단지 | 10 | 유리 | 계단 | 6.84m | [위치](https://www.openstreetmap.org/node/5331126026) | 사진 없음 |
| 암사 | 1 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3396455839) | 사진 없음 |
| 암사 | 2 | 아치 | 도로 | 1.50m | [위치](https://www.openstreetmap.org/node/3396455841) | 사진 없음 |
| 암사 | 3 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3396455842) | 사진 없음 |
| 천호 | 1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3396455843) | 사진 없음 |
| 천호 | 2 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3396455844) | 사진 없음 |
| 천호 | 3 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3396455845) | 사진 없음 |
| 천호 | 4 | 유리 | 도로 | 5.50m | [위치](https://www.openstreetmap.org/node/3396455846) | 사진 없음 |
| 천호 | 5 | 유리 | 도로 | 8.00m | [위치](https://www.openstreetmap.org/node/3396455851) | 사진 없음 |
| 천호 | 6 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3396455852) | 사진 없음 |
| 천호 | 7 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3396455848) | 사진 없음 |
| 천호 | 8 | 유리 | 도로 | 4.03m | [위치](https://www.openstreetmap.org/node/3396455847) | 사진 없음 |
| 천호 | 9 | 유리 | 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3396455849) | 사진 없음 |
| 강동구청 | 1 | 개방 | 도로 | 1.50m | [위치](https://www.openstreetmap.org/node/3396455853) | 사진 없음 |
| 강동구청 | 2 | 개방 | 도로 | 3.91m | [위치](https://www.openstreetmap.org/node/3396455855) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-812-Gangdong-gu-office-station-entrance-2-20181125-125818.jpg) |
| 강동구청 | 3 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3396455856) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-812-Gangdong-gu-office-station-entrance-3-20181125-125938.jpg) |
| 강동구청 | 4 | 개방 | 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/3396455857) | 사진 없음 |
| 굴포천 | 2 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401129418) | 사진 없음 |
| 굴포천 | 3 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401129415) | 사진 없음 |
| 굴포천 | 4 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401129414) | 사진 없음 |
| 굴포천 | 5 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401129413) | 사진 없음 |
| 굴포천 | 6 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401129412) | 사진 없음 |
| 굴포천 | 7 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401129411) | 사진 없음 |
| 굴포천 | 8 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401129416) | 사진 없음 |
| 부평구청 | 1 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401135020) | 사진 없음 |
| 부평구청 | 2 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401135021) | 사진 없음 |
| 부평구청 | 3 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401135022) | 사진 없음 |
| 부평구청 | 4 | 아치 | 도로 | 0.50m | [위치](https://www.openstreetmap.org/node/3401135024) | 사진 없음 |
| 부평구청 | 5 | 아치 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3401135023) | 사진 없음 |
| 부평구청 | 6 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401135025) | 사진 없음 |
| 부평구청 | 7 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401135026) | 사진 없음 |
| 부평구청 | 9 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401135018) | 사진 없음 |
| 삼산체육관 | 1 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401145764) | 사진 없음 |
| 삼산체육관 | 2 | 아치 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3401145763) | 사진 없음 |
| 삼산체육관 | 4 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401145762) | 사진 없음 |
| 삼산체육관 | 5 | 판형 | 역(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3401145760) | [사진](https://m.blog.naver.com/digmon2001/220604260049) |
| 몽촌토성 | 2 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171485) | 사진 없음 |
| 몽촌토성 | 3 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171486) | 사진 없음 |
| 석촌 | 2 | 개방 | 도로 | 3.50m | [위치](https://www.openstreetmap.org/node/3401171600) | 사진 없음 |
| 석촌 | 3 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171601) | 사진 없음 |
| 석촌 | 4 | 판형 | 도로 | 2.50m | [위치](https://www.openstreetmap.org/node/3401171602) | 사진 없음 |
| 석촌 | 5 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171603) | 사진 없음 |
| 석촌 | 8 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171606) | 사진 없음 |
| 송파 | 3 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171609) | 사진 없음 |
| 송파 | 4 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171610) | 사진 없음 |
| 가락시장 | 1 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171611) | 사진 없음 |
| 가락시장 | 2 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171612) | 사진 없음 |
| 가락시장 | 3 | 개방 | 도로 | 1.50m | [위치](https://www.openstreetmap.org/node/3401171613) | 사진 없음 |
| 가락시장 | 4 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171614) | 사진 없음 |
| 가락시장 | 5 | 개방 | 도로 | 14.88m | [위치](https://www.openstreetmap.org/node/3401171615) | 사진 없음 |
| 가락시장 | 6 | 개방 | 도로 | 6.00m | [위치](https://www.openstreetmap.org/node/3401171616) | 사진 없음 |
| 가락시장 | 7 | 개방 | 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3401171617) | 사진 없음 |
| 가락시장 | 8 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171618) | 사진 없음 |
| 문정 | 3 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171619) | 사진 없음 |
| 문정 | 4 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171622) | 사진 없음 |
| 장지 | 1 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171623) | 사진 없음 |
| 장지 | 4 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171625) | 사진 없음 |
| 복정 | 2 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171630) | 사진 없음 |
| 복정 | 3 | 개방 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171629) | 사진 없음 |
| 남한산성입구 | 1 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171635) | [사진](https://commons.wikimedia.org/wiki/File:Korea_SeoulSubway_Line8_Namhansanseong_Station_002.jpg) |
| 남한산성입구 | 4 | 개방 | 도로 | 7.75m | [위치](https://www.openstreetmap.org/node/3401171634) | 사진 없음 |
| 단대오거리 | 4 | 개방 | 도로 | 0.71m | [위치](https://www.openstreetmap.org/node/3401171641) | 사진 없음 |
| 단대오거리 | 6 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171643) | 사진 없음 |
| 단대오거리 | 5 | 개방 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3401171642) | 사진 없음 |
| 신흥 | 1 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171645) | 사진 없음 |
| 신흥 | 2 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171646) | 사진 없음 |
| 수진 | 1 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171652) | 사진 없음 |
| 수진 | 2 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401171651) | 사진 없음 |
| 모란 | 3 | 판형 | 도로 | 2.50m | [위치](https://www.openstreetmap.org/node/3401171658) | 사진 없음 |
| 모란 | 5 | 유리 | 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/3401171660) | 사진 없음 |
| 모란 | 6 | 유리 | 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3401171659) | 사진 없음 |
| 모란 | 7 | 유리 | 도로 | 3.50m | [위치](https://www.openstreetmap.org/node/3401171656) | 사진 없음 |
| 모란 | 8 | 유리 | 도로 | 1.50m | [위치](https://www.openstreetmap.org/node/3401171655) | 사진 없음 |
| 모란 | 9 | 유리 | 도로 | 3.54m | [위치](https://www.openstreetmap.org/node/3401171661) | 사진 없음 |
| 모란 | 10 | 유리 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3401171662) | 사진 없음 |
| 모란 | 11 | 유리 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3401171663) | 사진 없음 |
| 신중동 | 2 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401205512) | 사진 없음 |
| 신중동 | 3 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401205510) | 사진 없음 |
| 신중동 | 4 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401205507) | 사진 없음 |
| 신중동 | 5 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401205513) | 사진 없음 |
| 신중동 | 6 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401205508) | 사진 없음 |
| 신중동 | 7 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401205509) | 사진 없음 |
| 춘의 | 1 | 판형 | 사진과 도로 | 0.50m | [위치](https://www.openstreetmap.org/node/3401207447) | [사진](https://m.blog.naver.com/digmon2001/220027742815) |
| 춘의 | 2 | 판형 | 도로 | 0.50m | [위치](https://www.openstreetmap.org/node/3401207448) | 사진 없음 |
| 춘의 | 4 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401207442) | [사진](https://m.blog.naver.com/digmon2001/220027742815) |
| 춘의 | 5 | 판형 | 사진과 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3401207443) | [사진](https://m.blog.naver.com/digmon2001/220027742815) |
| 춘의 | 6 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401207444) | 사진 없음 |
| 춘의 | 7 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401207445) | 사진 없음 |
| 춘의 | 8 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401207446) | [사진](https://m.blog.naver.com/digmon2001/220027742815) |
| 부천종합운동장 | 1 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401246431) | [사진](https://m.blog.naver.com/digmon2001/223242304101) |
| 부천종합운동장 | 3 | 판형 | 도로 | 5.00m | [위치](https://www.openstreetmap.org/node/3401246430) | 사진 없음 |
| 부천종합운동장 | 5 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/11015720661) | [사진](https://commons.wikimedia.org/wiki/File:20230629_%EB%B6%80%EC%B2%9C%EC%A2%85%ED%95%A9%EC%9A%B4%EB%8F%99%EC%9E%A5%EC%97%AD_5%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 부천종합운동장 | 6 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/11015720660) | 사진 없음 |
| 까치울 | 2 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401252351) | 사진 없음 |
| 까치울 | 3 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401252348) | 사진 없음 |
| 까치울 | 4 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401252349) | 사진 없음 |
| 까치울 | 5 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401252350) | 사진 없음 |
| 온수 | 5 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401272852) | 사진 없음 |
| 온수 | 6 | 아치 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3401272858) | 사진 없음 |
| 온수 | 7 | 아치 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3401272857) | 사진 없음 |
| 온수 | 8 | 아치 | 도로 | 5.02m | [위치](https://www.openstreetmap.org/node/3401272856) | 사진 없음 |
| 철산 | 1 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8230271045) | 사진 없음 |
| 철산 | 2 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401275590) | 사진 없음 |
| 천왕 | 2 | 판형 | 도로 | 1.80m | [위치](https://www.openstreetmap.org/node/4638213723) | 사진 없음 |
| 광명사거리 | 1 | 개방 | 도로 | 0.50m | [위치](https://www.openstreetmap.org/node/3401278365) | 사진 없음 |
| 광명사거리 | 2 | 개방 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3401278364) | 사진 없음 |
| 광명사거리 | 3 | 개방 | 도로 | 0.50m | [위치](https://www.openstreetmap.org/node/3401278363) | 사진 없음 |
| 광명사거리 | 4 | 개방 | 도로 | 0.50m | [위치](https://www.openstreetmap.org/node/3401278362) | 사진 없음 |
| 광명사거리 | 5 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401278361) | 사진 없음 |
| 광명사거리 | 6 | 개방 | 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3401278360) | 사진 없음 |
| 광명사거리 | 7 | 개방 | 도로 | 1.50m | [위치](https://www.openstreetmap.org/node/3401278357) | 사진 없음 |
| 광명사거리 | 9 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401278359) | 사진 없음 |
| 광명사거리 | 10 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401278366) | 사진 없음 |
| 남구로 | 3 | 아치 | 도로 | 11.92m | [위치](https://www.openstreetmap.org/node/3401280355) | 사진 없음 |
| 남구로 | 4 | 아치 | 도로 | 3.35m | [위치](https://www.openstreetmap.org/node/3401280356) | 사진 없음 |
| 남구로 | 5 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401280358) | 사진 없음 |
| 남구로 | 6 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401280360) | 사진 없음 |
| 대림 | 1 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401285412) | 사진 없음 |
| 대림 | 2 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401285411) | 사진 없음 |
| 대림 | 3 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401285407) | 사진 없음 |
| 대림 | 5 | 아치 | 도로 | 4.50m | [위치](https://www.openstreetmap.org/node/3401285408) | 사진 없음 |
| 대림 | 6 | 아치 | 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3401285409) | 사진 없음 |
| 대림 | 7 | 아치 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3401285410) | 사진 없음 |
| 대림 | 9 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401285414) | 사진 없음 |
| 대림 | 10 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401285415) | 사진 없음 |
| 대림 | 11 | 아치 | 도로 | 0.50m | [위치](https://www.openstreetmap.org/node/3401285417) | 사진 없음 |
| 대림 | 12 | 아치 | 도로 | 1.50m | [위치](https://www.openstreetmap.org/node/3401285416) | 사진 없음 |
| 신풍 | 6 | 개방 | 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3401287159) | 사진 없음 |
| 보라매 | 1 | 개방 | 도로 | 1.50m | [위치](https://www.openstreetmap.org/node/3401289399) | 사진 없음 |
| 보라매 | 2 | 개방 | 도로 | 12.00m | [위치](https://www.openstreetmap.org/node/3401289400) | 사진 없음 |
| 보라매 | 3 | 개방 | 도로 | 7.75m | [위치](https://www.openstreetmap.org/node/3401289401) | 사진 없음 |
| 보라매 | 4 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401289403) | 사진 없음 |
| 보라매 | 7 | 개방 | 사진과 도로 | 9.00m | [위치](https://www.openstreetmap.org/node/3401289397) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-742-Boramae-station-entrance-7-20191023-150302.jpg) |
| 신대방삼거리 | 1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401292058) | 사진 없음 |
| 신대방삼거리 | 2 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401292056) | 사진 없음 |
| 신대방삼거리 | 5 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401292057) | 사진 없음 |
| 신대방삼거리 | 6 | 개방 | 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3401292059) | 사진 없음 |
| 장승배기 | 1 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401292649) | 사진 없음 |
| 장승배기 | 2 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401292648) | 사진 없음 |
| 장승배기 | 3 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401292646) | 사진 없음 |
| 장승배기 | 4 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401292647) | 사진 없음 |
| 상도 | 2 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401294929) | 사진 없음 |
| 숭실대입구 | 1 | 유리 | 도로 | 5.41m | [위치](https://www.openstreetmap.org/node/3401294937) | 사진 없음 |
| 숭실대입구 | 2 | 유리 | 도로 | 0.50m | [위치](https://www.openstreetmap.org/node/3401294934) | 사진 없음 |
| 남성 | 4 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401294938) | 사진 없음 |
| 이수 | 4 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401296511) | 사진 없음 |
| 이수 | 5 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401296509) | 사진 없음 |
| 이수 | 6 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401296508) | 사진 없음 |
| 이수 | 7 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401296506) | 사진 없음 |
| 이수 | 8 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401296505) | 사진 없음 |
| 이수 | 9 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401296503) | 사진 없음 |
| 이수 | 10 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401296502) | 사진 없음 |
| 이수 | 12 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401296507) | 사진 없음 |
| 태릉입구 | 1 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401296533) | 사진 없음 |
| 태릉입구 | 3 | 개방 | 도로 | 5.50m | [위치](https://www.openstreetmap.org/node/3401296535) | 사진 없음 |
| 태릉입구 | 4 | 개방 | 도로 | 9.25m | [위치](https://www.openstreetmap.org/node/3401296534) | 사진 없음 |
| 태릉입구 | 5 | 개방 | 도로 | 8.25m | [위치](https://www.openstreetmap.org/node/3401296537) | 사진 없음 |
| 태릉입구 | 6 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401296530) | 사진 없음 |
| 태릉입구 | 7 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401296531) | 사진 없음 |
| 태릉입구 | 8 | 개방 | 도로 | 3.50m | [위치](https://www.openstreetmap.org/node/3401296532) | 사진 없음 |
| 내방 | 1 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401300622) | 사진 없음 |
| 내방 | 2 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401300628) | 사진 없음 |
| 내방 | 6 | 개방 | 도로 | 3.50m | [위치](https://www.openstreetmap.org/node/3401300625) | 사진 없음 |
| 내방 | 7 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401300624) | 사진 없음 |
| 내방 | 8 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401300623) | 사진 없음 |
| 반포 | 1 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401312752) | 사진 없음 |
| 반포 | 2 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401312751) | 사진 없음 |
| 반포 | 3 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401312754) | 사진 없음 |
| 반포 | 4 | 개방 | 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3401312753) | 사진 없음 |
| 학동 | 3 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401314265) | 사진 없음 |
| 학동 | 4 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401314263) | 사진 없음 |
| 학동 | 6 | 개방 | 도로 | 1.50m | [위치](https://www.openstreetmap.org/node/3401314266) | 사진 없음 |
| 학동 | 7 | 개방 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3401314267) | 사진 없음 |
| 학동 | 8 | 개방 | 도로 | 1.50m | [위치](https://www.openstreetmap.org/node/3401314268) | 사진 없음 |
| 학동 | 9 | 개방 | 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3401314270) | 사진 없음 |
| 학동 | 10 | 개방 | 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3401314271) | 사진 없음 |
| 청담 | 1 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401324801) | 사진 없음 |
| 청담 | 2 | 아치 | 도로 | 2.50m | [위치](https://www.openstreetmap.org/node/3401324800) | 사진 없음 |
| 청담 | 3 | 아치 | 도로 | 5.00m | [위치](https://www.openstreetmap.org/node/3401324797) | 사진 없음 |
| 청담 | 4 | 아치 | 도로 | 2.50m | [위치](https://www.openstreetmap.org/node/3401324795) | 사진 없음 |
| 청담 | 5 | 아치 | 도로 | 3.50m | [위치](https://www.openstreetmap.org/node/3401324796) | 사진 없음 |
| 청담 | 6 | 아치 | 도로 | 4.50m | [위치](https://www.openstreetmap.org/node/3401315388) | 사진 없음 |
| 청담 | 7 | 아치 | 도로 | 3.50m | [위치](https://www.openstreetmap.org/node/3401315385) | 사진 없음 |
| 청담 | 8 | 아치 | 도로 | 2.50m | [위치](https://www.openstreetmap.org/node/3401315386) | 사진 없음 |
| 청담 | 13 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401324799) | 사진 없음 |
| 청담 | 14 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401324802) | 사진 없음 |
| 논현 | 1 | 개방 | 도로 | 3.35m | [위치](https://www.openstreetmap.org/node/3401317019) | 사진 없음 |
| 논현 | 2 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401317020) | 사진 없음 |
| 논현 | 3 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/9776544718) | 사진 없음 |
| 논현 | 7 | 판형 | 도로 | 5.59m | [위치](https://www.openstreetmap.org/node/3401317013) | 사진 없음 |
| 논현 | 8 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401317016) | 사진 없음 |
| 논현 | 9 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401317015) | 사진 없음 |
| 강남구청 | 1 | 유리 | 사진과 도로 | 9.25m | [위치](https://www.openstreetmap.org/node/3401319739) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-730-Gangnam-gu-office-station-entrance-1-20181123-114554.jpg) |
| 강남구청 | 3 | 개방 | 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3401319741) | 사진 없음 |
| 강남구청 | 3-1 | 개방 | 도로 | 3.50m | [위치](https://www.openstreetmap.org/node/5926091497) | 사진 없음 |
| 강남구청 | 4 | 개방 | 도로 | 6.00m | [위치](https://www.openstreetmap.org/node/3401319738) | 사진 없음 |
| 건대입구 | 1 | 개방 | 계단 | 2.00m | [위치](https://www.openstreetmap.org/node/3401331718) | 사진 없음 |
| 건대입구 | 2 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401331716) | 사진 없음 |
| 건대입구 | 4 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/11465385629) | 사진 없음 |
| 건대입구 | 5 | 개방 | 도로 | 5.50m | [위치](https://www.openstreetmap.org/node/3401331717) | 사진 없음 |
| 건대입구 | 6 | 개방 | 도로 | 0.50m | [위치](https://www.openstreetmap.org/node/3401331719) | 사진 없음 |
| 어린이대공원 | 1 | 개방 | 도로 | 0.50m | [위치](https://www.openstreetmap.org/node/3401334030) | 사진 없음 |
| 어린이대공원 | 5 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401334027) | 사진 없음 |
| 어린이대공원 | 6 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401334029) | 사진 없음 |
| 군자 | 1 | 개방 | 도로 | 0.50m | [위치](https://www.openstreetmap.org/node/3401335728) | 사진 없음 |
| 군자 | 2 | 개방 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3401335729) | 사진 없음 |
| 군자 | 3 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401335730) | 사진 없음 |
| 군자 | 4 | 개방 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3401335731) | 사진 없음 |
| 군자 | 5 | 개방 | 도로 | 5.50m | [위치](https://www.openstreetmap.org/node/3401335734) | 사진 없음 |
| 군자 | 6 | 개방 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3401335735) | 사진 없음 |
| 군자 | 7 | 개방 | 도로 | 1.50m | [위치](https://www.openstreetmap.org/node/3401335733) | [사진](https://commons.wikimedia.org/wiki/File:Gunja_station_Seoul_05.JPG) |
| 군자 | 8 | 개방 | 도로 | 2.50m | [위치](https://www.openstreetmap.org/node/3401335732) | 사진 없음 |
| 중곡 | 1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401335738) | 사진 없음 |
| 용마산 | 2 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401335742) | 사진 없음 |
| 사가정 | 3 | 유리 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3401340636) | 사진 없음 |
| 사가정 | 4 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8230068953) | 사진 없음 |
| 면목 | 3 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401343716) | 사진 없음 |
| 상봉 | 1 | 유리 | 사진과 도로 | 8.75m | [위치](https://www.openstreetmap.org/node/3401358044) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-720-Sangbong-station-entrance-1-20181122-160352.jpg) |
| 상봉 | 2 | 개방 | 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3401358047) | 사진 없음 |
| 상봉 | 3 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401358049) | 사진 없음 |
| 상봉 | 4 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401358050) | 사진 없음 |
| 상봉 | 5 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401358048) | 사진 없음 |
| 상봉 | 6 | 개방 | 도로 | 6.00m | [위치](https://www.openstreetmap.org/node/3401358045) | 사진 없음 |
| 상봉 | 7 | 개방 | 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3401358051) | 사진 없음 |
| 상봉 | 8 | 개방 | 도로 | 3.50m | [위치](https://www.openstreetmap.org/node/3401358046) | 사진 없음 |
| 중화 | 1 | 유리 | 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3401367564) | 사진 없음 |
| 중화 | 2 | 유리 | 도로 | 0.50m | [위치](https://www.openstreetmap.org/node/3401367562) | 사진 없음 |
| 중화 | 4 | 유리 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3401367563) | 사진 없음 |
| 먹골 | 1 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401382920) | 사진 없음 |
| 먹골 | 2 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401382926) | 사진 없음 |
| 먹골 | 3 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401382923) | 사진 없음 |
| 먹골 | 4 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401382922) | 사진 없음 |
| 먹골 | 7 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401382921) | 사진 없음 |
| 공릉 | 1 | 유리 | 도로 | 4.50m | [위치](https://www.openstreetmap.org/node/3401383828) | 사진 없음 |
| 공릉 | 2 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401383831) | 사진 없음 |
| 공릉 | 4 | 유리 | 사진과 도로 | 9.00m | [위치](https://www.openstreetmap.org/node/3401383829) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-716-Gongneung-station-entrance-4-20181122-145024.jpg) |
| 하계 | 1 | 유리 | 도로 | 5.50m | [위치](https://www.openstreetmap.org/node/3401386239) | 사진 없음 |
| 하계 | 4 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401386238) | 사진 없음 |
| 하계 | 5 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401386235) | 사진 없음 |
| 하계 | 6 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401386240) | 사진 없음 |
| 중계 | 2 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401391019) | 사진 없음 |
| 중계 | 3 | 유리 | 도로 | 9.50m | [위치](https://www.openstreetmap.org/node/3401391021) | 사진 없음 |
| 중계 | 5 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401391020) | 사진 없음 |
| 마들 | 1 | 개방 | 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3401391457) | 사진 없음 |
| 마들 | 2 | 개방 | 도로 | 1.50m | [위치](https://www.openstreetmap.org/node/3401391458) | 사진 없음 |
| 마들 | 3 | 개방 | 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3401391453) | 사진 없음 |
| 마들 | 4 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401391452) | 사진 없음 |
| 마들 | 5 | 개방 | 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3401391451) | 사진 없음 |
| 마들 | 6 | 판형 | 사진과 도로 | 3.50m | [위치](https://www.openstreetmap.org/node/3401391454) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-712-Madeul-station-entrance-6-20181122-134200.jpg) |
| 마들 | 7 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401391456) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-712-Madeul-station-entrance-7-20181122-134440.jpg) |
| 마들 | 8 | 판형 | 사진과 도로 | 1.50m | [위치](https://www.openstreetmap.org/node/3401391455) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-712-Madeul-station-entrance-8-20181122-134622.jpg) |
| 노원 | 1 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401392482) | 사진 없음 |
| 노원 | 2 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401392481) | 사진 없음 |
| 노원 | 4 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401392475) | 사진 없음 |
| 노원 | 7 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401392476) | 사진 없음 |
| 노원 | 8 | 판형 | 도로 | 13.65m | [위치](https://www.openstreetmap.org/node/3401392478) | 사진 없음 |
| 노원 | 9 | 판형 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3401392479) | 사진 없음 |
| 노원 | 6 | 아치 | 사진과 도로 | 4.01m | [위치](https://www.openstreetmap.org/node/3401392474) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-Nowon-station-entrance-06-20181122-140122.jpg) |
| 수락산 | 1 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401408353) | 사진 없음 |
| 수락산 | 2 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401408356) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-711-Suraksan-station-entrance-2-20181122-132624.jpg) |
| 수락산 | 4 | 아치 | 도로 | 0.50m | [위치](https://www.openstreetmap.org/node/3401408357) | 사진 없음 |
| 수락산 | 5 | 아치 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3401408355) | 사진 없음 |
| 수락산 | 6 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401408354) | 사진 없음 |
| 구리 | 1 | 판형 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3406590842) | 사진 없음 |
| 구리 | 2 | 판형 | 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3406590843) | 사진 없음 |
| 구리 | 3 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3406590844) | 사진 없음 |
| 석남 | 1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021677752) | 사진 없음 |
| 석남 | 2 | 유리 | 도로 | 1.50m | [위치](https://www.openstreetmap.org/node/8754538371) | 사진 없음 |
| 석남 | 3 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8754538374) | 사진 없음 |
| 석남 | 4 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8754538373) | 사진 없음 |
| 석남 | 7 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8754538372) | 사진 없음 |
| 석남 | 8 | 유리 | 도로 | 9.00m | [위치](https://www.openstreetmap.org/node/5021677753) | 사진 없음 |
| 산곡 | 1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8754538356) | 사진 없음 |
| 산곡 | 2 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8754538354) | 사진 없음 |
| 산곡 | 3 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8754538353) | 사진 없음 |
| 산곡 | 4 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8754538352) | 사진 없음 |
| 산곡 | 5 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8754538351) | 사진 없음 |
| 산곡 | 6 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8754538350) | 사진 없음 |
| 암사역사공원 | 1 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/12121814693) | 사진 없음 |
| 암사역사공원 | 2 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/12121814692) | 사진 없음 |
| 장자호수공원 | 2 | 유리 | 도로 | 8.75m | [위치](https://www.openstreetmap.org/node/12121815001) | 사진 없음 |
| 장자호수공원 | 3 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/12121814700) | 사진 없음 |
| 장자호수공원 | 4 | 유리 | 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/12121814699) | 사진 없음 |
| 장자호수공원 | 5 | 유리 | 도로 | 7.75m | [위치](https://www.openstreetmap.org/node/12121815003) | 사진 없음 |
| 장자호수공원 | 6 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/12121814698) | 사진 없음 |
| 동구릉 | 2 | 유리 | 도로 | 5.50m | [위치](https://www.openstreetmap.org/node/12121815018) | 사진 없음 |
| 동구릉 | 3 | 판형 | 도로 | 0.50m | [위치](https://www.openstreetmap.org/node/12121815017) | 사진 없음 |
| 동구릉 | 4 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/12121815019) | 사진 없음 |
| 다산 | 3 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/12121815038) | 사진 없음 |
| 다산 | 5 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/12121815041) | 사진 없음 |
| 다산 | 6 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/12121815040) | 사진 없음 |
| 다산 | 1 | 판형 | 이웃 출구(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/12121815036) | 사진 없음 |
| 다산 | 2 | 판형 | 이웃 출구(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/12121815037) | 사진 없음 |

## 3·4호선의 길가 승강기

유리 승강기 탑이 사진에 나온 아홉 역에 탑 열 개를 세웠다. 유리 색, 골조 색, 받침돌, 파란 띠는 사진을 보고 정했다. 크기(3.0m × 3.0m, 높이 4.7m)는 문 높이를 자로 삼은 추정이다. 문 앞 유리 차양과 손잡이는 여러 사진에 공통으로 보이는 모양을 함께 쓴 **공용 모델**이다.

| 역 | 자리의 근거 | 사진 |
|---|---|---|
| 수서, 정부과천청사(두 곳), 한대앞 | 지도의 승강기 점 | [한대앞](https://m.blog.naver.com/jeon704/222417008687), [수서](https://data.si.re.kr/photo/06A04604Dc40000), [정부과천청사](https://m.blog.naver.com/digmon2001/220811301348) |
| 정발산, 마두, 오남, 총신대입구, 경마공원, 과천 | 지도에 점이 없어 출구 옆 빈자리에 놓은 추정 | [정발산](https://m.blog.naver.com/digmon2001/220025321676), [마두](https://m.blog.naver.com/digmon2001/220025303387), [오남](https://m.blog.naver.com/digmon2001/222682627826), [총신대입구](https://m.blog.naver.com/digmon2001/220975596869), [경마공원](https://m.blog.naver.com/digmon2001/50179706572), [과천](https://m.blog.naver.com/digmon2001/220197525102) |

### 길가 승강기를 모든 노선으로

그 뒤 탑을 389역 597곳으로 늘렸다. 자료는 [`street-lifts.json`](../native/metal/src/port/data/street-lifts.json), 모양은 [`street_lifts.rs`](../native/metal/src/port/scene/stations/street_lifts.rs)에 있다.

- **자료에서 읽은 자리 454곳.** [서울시 지하철역 엘리베이터 위치정보](https://data.seoul.go.kr/dataList/OA-21212/S/1/datasetView.do)(OA-21212, 이용허락범위 제한 없음, 2026-12-26 받음)에서 439곳, [OpenStreetMap](https://www.openstreetmap.org/copyright)의 승강기 점에서 15곳이다. 차도, 건물, 출구, 선로와 겹치면 9 m 안의 가장 가까운 빈자리로 옮겼다. 네 곳 가운데 셋쯤은 1 m도 옮기지 않았다. 앱의 도로가 실제보다 넓거나 건물에 붙어 자리가 없는 22곳은 뺐다. 선릉 10번(1.1 m)과 관악산 1번(0.9 m, 추정 자리) 옆의 탑은 출구 벽에 걸려 옆으로 더 옮겼다. 선릉은 문이 출구 앞을 보게 돌렸다. 높은 길까지 올린 출구 옆의 탑은 땅이 아니라 그 출구의 바닥에서 탄다.
- **추정한 자리 141곳.** 자료가 없는 지하역에는 번호가 가장 작은 출구에서 5~22 m 떨어진 빈자리에 하나만 세웠다(`"source": "estimate"`).
- **사진에서 읽은 자리 1곳.** 서울대벤처타운 2번 출구는 마주 볼 때 오른쪽에 승강기가 붙어 있다([내 손안에 서울](https://mediahub.seoul.go.kr/archives/2004788)). 떨어진 거리는 추정이다.
- 관악산 1번 출구 옆의 추정 자리는 뺐다. 출구를 앞과 옆에서 찍은 사진 일곱 장에 승강기가 없다. 실제 자리는 모른다.
- 지상역과 고가역은 승강기가 역사 안이나 벽에 붙으므로 넣지 않았다. 당산, 용산, 공항터미널도 뺐다.
- 문은 길과 나란히, 되도록 출구 쪽을 본다. 자료에는 방향이 없어 추정이다.
- 모양은 사진에서 본 여덟 가지다. 정발산(42389), 광화문(23918), 마두(42019), 수서(19865), 경마공원(42165), 과천(23517), 총신대입구(43139), 오남(45384), 봉은사(1393), 석촌(44623), 걸포북변(43599), 고촌(43676), 풍무(44551), 마곡나루(43694), 5~8호선의 이태원(23800), 구산(23880), 돌곶이(42662), 대림(45873), 춘의(41977), 부평구청(29015), 중곡(23293). 사진이 없는 역이 어느 모양인지는 모르며, 운영 기관에 따라 나눠 쓴 **공용 모델**이다. 5~8호선은 사진 여덟 장이 모두 초록 유리라 그 둘(흰 띠가 있는 것과 없는 것)만 쓴다.
- 유리 안에는 기둥과 들보만 보이고, 문 앞에는 강철 문틀과 층 표시, 유리 차양, 둥글게 이어진 두 줄 손잡이가 달린 낮은 비탈이 있다. 치수는 추정이다.

## 3·4호선에 더한 출구

지하역마다 한두 곳만 서 있던 3·4호선 출구를 지도에 있는 만큼 더했다. 아래 표의 위치는 지도 점을 차도·건물·다른 출구와 겹치지 않는 가장 가까운 자리로 옮긴 것이다. 게임의 보도가 땅보다 40–60cm 높은 곳에서는 바닥을 보도 높이로 올리고(`curb`), 보도가 그보다 높은 둑 위에 있으면 보도 뒤 땅에 놓았다. 방향은 지도에 계단이 있으면 그 축을 따르고, 없으면 가장 가까운 차도와 나란히 역 중심 쪽으로 내려간다고 보았다. 직접 본 방향이 아니므로 반대일 수 있다.

모양 칸에 사진이 있는 출구만 그 출구의 사진을 보고 정했다. 나머지는 사진을 찾지 못해 같은 역에서 번호가 가까운 출구의 모양을 옮긴 **공용 모델**이다. 표지 기둥의 색은 그 역 다른 출구의 사진을 따랐다. 대화–삼송과 선바위–범계의 사진은 모두 파란 기둥이어서 이미 있던 출구의 기둥도 파랗게 바꾸었다. 자리가 모자라 놓지 못한 출구는 무악재 3·4, 불광 2, 성신여대입구 3·6, 숙대입구 9, 충무로 5·6·7, 명동 7, 회현 4, 서울역 6·7·8, 범계 4·5·6, 홍제 1·2, 독립문 1, 안국 4, 신사 1·4·5, 대청 1·4, 수서 1·2·3·5-1·5-2·7, 대곡 6·7이다. 학여울 1번은 넓은 흰 건물이라 공용 모양에 맞지 않아 뺐다.

| 역 | 출구 | 차양 | 방향 근거 | 입구 위치 조정 | 지도 | 모양 |
|---|---|---|---|---:|---|---|
| 대화 | 2 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538127) | 1번 모양 |
| 대화 | 3 | 아치 | 도로 | 3.20m | [위치](https://www.openstreetmap.org/node/3403538126) | 4번 모양 |
| 대화 | 5 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538130) | 4번 모양 |
| 대화 | 6 | 아치 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3403538131) | 4번 모양 |
| 주엽 | 3 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538137) | 2번 모양 |
| 주엽 | 4 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/6126344588) | [사진](https://m.blog.naver.com/digmon2001/220025352176) |
| 주엽 | 5 | 아치 | 도로 | 6.00m | [위치](https://www.openstreetmap.org/node/6126344592) | [사진](https://m.blog.naver.com/digmon2001/220025352176) |
| 주엽 | 7 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538133) | 6번 모양 |
| 주엽 | 8 | 유리 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3403538136) | 6번 모양 |
| 정발산 | 2 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538142) | 1번 모양 |
| 정발산 | 3 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538143) | 1번 모양 |
| 정발산 | 4 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538141) | 1번 모양 |
| 마두 | 1 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538144) | [사진](https://m.blog.naver.com/digmon2001/220025303387) |
| 마두 | 2 | 아치 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/6730954136) | 1번 모양 |
| 마두 | 3 | 아치 | 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/6730954135) | 4번 모양 |
| 마두 | 5 | 아치 | 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3403538148) | [사진](https://m.blog.naver.com/digmon2001/220025303387) |
| 마두 | 6 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538149) | 5번 모양 |
| 마두 | 7 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538150) | 5번 모양 |
| 마두 | 8 | 아치 | 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/3403538151) | 5번 모양 |
| 백석 | 1 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538152) | 5번 모양 |
| 백석 | 2 | 아치 | 도로 | 12.00m | [위치](https://www.openstreetmap.org/node/3403538153) | 5번 모양 |
| 백석 | 3 | 아치 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3403538154) | 5번 모양 |
| 백석 | 4 | 아치 | 도로 | 1.50m | [위치](https://www.openstreetmap.org/node/3403538155) | 5번 모양 |
| 백석 | 6 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538157) | 5번 모양 |
| 백석 | 7 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538158) | 5번 모양 |
| 백석 | 8 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538159) | 5번 모양 |
| 대곡 | 1 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538164) | 4번 모양 |
| 대곡 | 2 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538163) | 4번 모양 |
| 대곡 | 3 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538162) | 4번 모양 |
| 대곡 | 5 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538160) | 4번 모양 |
| 대곡 | 8 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/12556235554) | 4번 모양 |
| 화정 | 1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538168) | 4번 모양 |
| 화정 | 2 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538167) | 4번 모양 |
| 화정 | 3 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538166) | 4번 모양 |
| 원흥 | 3 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538178) | 2번 모양 |
| 원흥 | 4 | 유리 | 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3403538176) | 2번 모양 |
| 원흥 | 5 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538175) | 2번 모양 |
| 원흥 | 6 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538177) | 2번 모양 |
| 원흥 | 7 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538182) | 2번 모양 |
| 원흥 | 8 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538181) | 2번 모양 |
| 삼송 | 2 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538184) | 1번 모양 |
| 삼송 | 3 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538185) | 1번 모양 |
| 삼송 | 4 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538186) | 1번 모양 |
| 삼송 | 5 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538187) | 1번 모양 |
| 삼송 | 6 | 유리 | 도로 | 10.00m | [위치](https://www.openstreetmap.org/node/3403538190) | 1번 모양 |
| 삼송 | 7 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538188) | 1번 모양 |
| 삼송 | 8 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538189) | 1번 모양 |
| 구파발 | 1 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538895) | 2번 모양 |
| 구파발 | 4 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/4631140781) | 3번 모양 |
| 연신내 | 1 | 판형 | 도로 | 4.92m | [위치](https://www.openstreetmap.org/node/3401440829) | 3번 모양 |
| 연신내 | 2 | 판형 | 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/3401440830) | 3번 모양 |
| 연신내 | 3 | 판형 | 도로 | 4.50m | [위치](https://www.openstreetmap.org/node/3401440833) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-Yeonsinnae-station-entrance-3-20191021-093330.jpg) |
| 연신내 | 4 | 유리 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3401440834) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-Yeonsinnae-station-entrance-4-20191021-093002.jpg) |
| 연신내 | 5 | 유리 | 도로 | 3.50m | [위치](https://www.openstreetmap.org/node/3401440835) | 4번 모양 |
| 연신내 | 6 | 판형 | 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3401440832) | 7번 모양 |
| 연신내 | 7 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401440831) | [사진](https://commons.wikimedia.org/wiki/File:20260630_%EC%97%B0%EC%8B%A0%EB%82%B4%EC%97%AD_7%EB%B2%88_%EC%B6%9C%EA%B5%AC.jpg) |
| 불광 | 1 | 판형 | 도로 | 4.61m | [위치](https://www.openstreetmap.org/node/3401440824) | 2번 모양 |
| 불광 | 3 | 판형 | 도로 | 4.50m | [위치](https://www.openstreetmap.org/node/3401440827) | [사진](https://m.blog.naver.com/digmon2001/220026467638) |
| 불광 | 4 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401440825) | 3번 모양 |
| 불광 | 5 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401440823) | 6번 모양 |
| 불광 | 6 | 개방 | 도로 | 2.50m | [위치](https://www.openstreetmap.org/node/3401440820) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-Bulgwang-station-entrance-6-20191022-121326.jpg) |
| 불광 | 7 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401440819) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-Bulgwang-station-entrance-7-20191022-121146.jpg) |
| 불광 | 8 | 개방 | 도로 | 3.61m | [위치](https://www.openstreetmap.org/node/3401440822) | [사진](https://commons.wikimedia.org/wiki/File:20230725_%EB%B6%88%EA%B4%91%EC%97%AD_8%EB%B2%88_%EC%B6%9C%EA%B5%AC.jpg) |
| 불광 | 9 | 개방 | 도로 | 6.00m | [위치](https://www.openstreetmap.org/node/3401440821) | [사진](https://commons.wikimedia.org/wiki/File:20230725_%EB%B6%88%EA%B4%91%EC%97%AD_9%EB%B2%88_%EC%B6%9C%EA%B5%AC.jpg) |
| 녹번 | 1 | 판형 | 도로 | 2.50m | [위치](https://www.openstreetmap.org/node/3403538897) | 2번 모양 |
| 녹번 | 3 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538900) | 2번 모양 |
| 홍제 | 3 | 판형 | 도로 | 15.00m | [위치](https://www.openstreetmap.org/node/3403538905) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-324-Hongje-station-entrance-3-20191022-140054.jpg) |
| 홍제 | 4 | 판형 | 도로 | 9.06m | [위치](https://www.openstreetmap.org/node/3403538903) | 3번 모양 |
| 독립문 | 4 | 판형 | 도로 | 17.00m | [위치](https://www.openstreetmap.org/node/3403538910) | 3번 모양 |
| 독립문 | 5 | 판형 | 도로 | 17.00m | [위치](https://www.openstreetmap.org/node/3403538908) | 3번 모양 |
| 경복궁 | 1 | 개방 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538911) | 3번 모양 |
| 경복궁 | 2 | 개방 | 계단 | 3.00m | [위치](https://www.openstreetmap.org/node/5779812094) | 3번 모양 |
| 경복궁 | 5 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538917) | 4번 모양 |
| 경복궁 | 6 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538916) | 4번 모양 |
| 경복궁 | 7 | 개방 | 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/5268237649) | 4번 모양 |
| 안국 | 5 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538923) | 4번 모양 |
| 종로3가 | 1 | 개방 | 도로 | 0.50m | [위치](https://www.openstreetmap.org/node/3403195787) | 13번 모양 |
| 종로3가 | 2 | 개방 | 도로 | 0.50m | [위치](https://www.openstreetmap.org/node/3403195788) | 13번 모양 |
| 종로3가 | 2-1 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403195782) | 13번 모양 |
| 종로3가 | 3 | 개방 | 계단 | 9.01m | [위치](https://www.openstreetmap.org/node/3361170795) | 13번 모양 |
| 종로3가 | 4 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403195791) | 13번 모양 |
| 종로3가 | 5 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403195792) | 13번 모양 |
| 종로3가 | 6 | 개방 | 계단 | 0.50m | [위치](https://www.openstreetmap.org/node/3361170993) | 13번 모양 |
| 종로3가 | 7 | 개방 | 계단 | 1.00m | [위치](https://www.openstreetmap.org/node/3361170794) | 13번 모양 |
| 종로3가 | 8 | 개방 | 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3361170793) | 13번 모양 |
| 종로3가 | 9 | 개방 | 도로 | 7.00m | [위치](https://www.openstreetmap.org/node/3403195781) | 13번 모양 |
| 종로3가 | 10 | 개방 | 계단 | 0.50m | [위치](https://www.openstreetmap.org/node/3403195783) | 13번 모양 |
| 종로3가 | 11 | 개방 | 계단 | 1.12m | [위치](https://www.openstreetmap.org/node/3403195784) | 13번 모양 |
| 종로3가 | 12 | 개방 | 계단 | 2.50m | [위치](https://www.openstreetmap.org/node/3403195786) | 13번 모양 |
| 종로3가 | 14 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403195790) | 13번 모양 |
| 종로3가 | 15 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403195789) | 13번 모양 |
| 을지로3가 | 1 | 판형 | 도로 | 8.14m | [위치](https://www.openstreetmap.org/node/3403538933) | 12번 모양 |
| 을지로3가 | 2 | 판형 | 도로 | 7.57m | [위치](https://www.openstreetmap.org/node/3403538932) | 12번 모양 |
| 을지로3가 | 3 | 판형 | 도로 | 6.50m | [위치](https://www.openstreetmap.org/node/3403538924) | 12번 모양 |
| 을지로3가 | 5 | 판형 | 도로 | 5.00m | [위치](https://www.openstreetmap.org/node/3403538929) | 12번 모양 |
| 을지로3가 | 6 | 판형 | 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/3403538925) | 12번 모양 |
| 을지로3가 | 7 | 판형 | 도로 | 12.00m | [위치](https://www.openstreetmap.org/node/3403538927) | 12번 모양 |
| 을지로3가 | 8 | 판형 | 도로 | 4.72m | [위치](https://www.openstreetmap.org/node/3403538930) | 12번 모양 |
| 을지로3가 | 9 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403538931) | 12번 모양 |
| 을지로3가 | 10 | 판형 | 도로 | 10.82m | [위치](https://www.openstreetmap.org/node/3403538926) | 12번 모양 |
| 을지로3가 | 11 | 판형 | 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3403538934) | 12번 모양 |
| 충무로 | 3 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403067520) | 4번 모양 |
| 충무로 | 4 | 개방 | 도로 | 7.50m | [위치](https://www.openstreetmap.org/node/3403067519) | [사진](https://commons.wikimedia.org/wiki/File:%EC%B6%A9%EB%AC%B4%EB%A1%9C%EC%97%AD_4%EB%B2%88%EC%B6%9C%EA%B5%AC.JPG) |
| 동대입구 | 1 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403548290) | 3번 모양 |
| 동대입구 | 2 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403548291) | 3번 모양 |
| 동대입구 | 4 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403549593) | 3번 모양 |
| 약수 | 1 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401297215) | 3번 모양 |
| 약수 | 2 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401297216) | 3번 모양 |
| 약수 | 3 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401297217) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-Yaksu-station-entrance-03-20181125-083618.jpg) |
| 약수 | 4 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401297219) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-Yaksu-station-entrance-04-20181125-084058.jpg) |
| 약수 | 5 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401297220) | 4번 모양 |
| 약수 | 6 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401297213) | 4번 모양 |
| 약수 | 7 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401297212) | 4번 모양 |
| 약수 | 8 | 개방 | 도로 | 0.50m | [위치](https://www.openstreetmap.org/node/3401297211) | 4번 모양 |
| 약수 | 9 | 개방 | 도로 | 0.50m | [위치](https://www.openstreetmap.org/node/3401297214) | 4번 모양 |
| 약수 | 10 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401297218) | 4번 모양 |
| 금호 | 1 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3413945328) | 2번 모양 |
| 압구정 | 1 | 유리 | 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3403605129) | 3번 모양 |
| 압구정 | 2 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403605130) | 3번 모양 |
| 압구정 | 6 | 판형 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3403605131) | 5번 모양 |
| 신사 | 6 | 개방 | 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3403630029) | 4번 모양 |
| 신사 | 7 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403630028) | 8번 모양 |
| 잠원 | 1 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403630036) | 3번 모양 |
| 잠원 | 2 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403630039) | 3번 모양 |
| 고속터미널 | 2 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3146849230) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-Express-bus-terminal-station-entrance-2-20181123-133212.jpg) |
| 고속터미널 | 3 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3146849471) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-Express-bus-terminal-station-entrance-3-20181123-132620.jpg) |
| 고속터미널 | 4 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3146849472) | 3번 모양 |
| 고속터미널 | 7 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3146849231) | 5번 모양 |
| 교대 | 1 | 판형 | 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/2408650071) | 2번 모양 |
| 교대 | 3 | 판형 | 도로 | 6.50m | [위치](https://www.openstreetmap.org/node/3403630048) | 2번 모양 |
| 교대 | 4 | 판형 | 도로 | 6.50m | [위치](https://www.openstreetmap.org/node/3403630049) | 5번 모양 |
| 교대 | 6 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403630046) | 5번 모양 |
| 교대 | 7 | 판형 | 도로 | 6.50m | [위치](https://www.openstreetmap.org/node/3403630047) | 5번 모양 |
| 교대 | 8 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403630043) | 5번 모양 |
| 교대 | 9 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403630042) | 12번 모양 |
| 교대 | 10 | 판형 | 도로 | 0.50m | [위치](https://www.openstreetmap.org/node/3403630041) | 12번 모양 |
| 교대 | 11 | 판형 | 도로 | 9.00m | [위치](https://www.openstreetmap.org/node/3403630040) | 12번 모양 |
| 교대 | 13 | 판형 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3403630051) | 12번 모양 |
| 교대 | 14 | 판형 | 도로 | 4.47m | [위치](https://www.openstreetmap.org/node/3403630052) | 12번 모양 |
| 남부터미널 | 1 | 판형 | 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3403630053) | 5번 모양 |
| 남부터미널 | 2 | 판형 | 도로 | 3.64m | [위치](https://www.openstreetmap.org/node/3403630054) | 5번 모양 |
| 남부터미널 | 3 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403630055) | 5번 모양 |
| 남부터미널 | 4 | 판형 | 도로 | 1.80m | [위치](https://www.openstreetmap.org/node/3403630056) | 5번 모양 |
| 남부터미널 | 4-1 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403630057) | 5번 모양 |
| 남부터미널 | 4-2 | 판형 | 도로 | 4.92m | [위치](https://www.openstreetmap.org/node/3403630058) | 5번 모양 |
| 양재 | 1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/1925380670) | 5번 모양 |
| 양재 | 2 | 유리 | 도로 | 0.50m | [위치](https://www.openstreetmap.org/node/1918317450) | 5번 모양 |
| 양재 | 3 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/1925380671) | 5번 모양 |
| 양재 | 4 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/1925380672) | 5번 모양 |
| 양재 | 6 | 유리 | 도로 | 3.50m | [위치](https://www.openstreetmap.org/node/1925380692) | 5번 모양 |
| 양재 | 7 | 판형 | 도로 | 4.50m | [위치](https://www.openstreetmap.org/node/3403630061) | [사진](https://commons.wikimedia.org/wiki/File:Yangjae_Station_exit_7_seoul-_july2010.jpg) |
| 양재 | 8 | 판형 | 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/3403630063) | 7번 모양 |
| 매봉 | 3 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404836885) | 2번 모양 |
| 매봉 | 4 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404836884) | 2번 모양 |
| 도곡 | 2 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/1925380575) | 1번 모양 |
| 도곡 | 3 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5926995238) | 4번 모양 |
| 대치 | 1 | 아치 | 도로 | 5.41m | [위치](https://www.openstreetmap.org/node/3404836887) | 4번 모양 |
| 대치 | 2 | 아치 | 도로 | 5.50m | [위치](https://www.openstreetmap.org/node/3404836886) | 4번 모양 |
| 대치 | 3 | 아치 | 도로 | 5.00m | [위치](https://www.openstreetmap.org/node/3404836890) | 4번 모양 |
| 대치 | 4 | 아치 | 도로 | 7.50m | [위치](https://www.openstreetmap.org/node/5933946995) | [사진](https://commons.wikimedia.org/wiki/File:Q100860_Daechi_A04.JPG) |
| 대치 | 7 | 개방 | 도로 | 3.50m | [위치](https://www.openstreetmap.org/node/3404836889) | 6번 모양 |
| 대치 | 8 | 개방 | 도로 | 2.50m | [위치](https://www.openstreetmap.org/node/3404836888) | 6번 모양 |
| 대청 | 5 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404838205) | 6번 모양 |
| 대청 | 6 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404838206) | [사진](https://commons.wikimedia.org/wiki/File:Daecheong_Station_6.JPG) |
| 대청 | 7 | 판형 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3404838201) | 6번 모양 |
| 대청 | 8 | 판형 | 도로 | 11.18m | [위치](https://www.openstreetmap.org/node/3404838202) | 6번 모양 |
| 일원 | 3 | 판형 | 도로 | 1.50m | [위치](https://www.openstreetmap.org/node/3404838209) | 2번 모양 |
| 일원 | 4 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404838212) | 2번 모양 |
| 일원 | 5 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404838213) | 6번 모양 |
| 수서 | 1-1 | 개방 | 도로 | 13.00m | [위치](https://www.openstreetmap.org/node/3404838220) | 4번 모양 |
| 수서 | 6 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404838218) | 5번 모양 |
| 가락시장 | 2-1 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5930287084) | 7번 모양 |
| 경찰병원 | 3 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404838225) | [사진](https://commons.wikimedia.org/wiki/File:%EC%A0%91%EC%9D%B4%EC%8B%9D%EC%BA%90%EB%85%B8%ED%94%BC_3%ED%98%B8%EC%84%A0%EA%B2%BD%EC%B0%B0%EB%B3%91%EC%9B%90%EC%97%AD_3%EB%B2%88%EC%B6%9C%EC%9E%85%EA%B5%AC_%ED%8F%89%EC%83%81%EC%8B%9C.jpg) |
| 경찰병원 | 4 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3404838224) | 3번 모양 |
| 오금 | 1 | 판형 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3401436586) | [사진](https://commons.wikimedia.org/wiki/File:Seoul_Metro-Line_3-Ogeum_Stn-Exit_1.JPG) |
| 오금 | 2 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401436587) | [사진](https://commons.wikimedia.org/wiki/File:Ogeum_station_exit_2.JPG) |
| 오금 | 3 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401436592) | 2번 모양 |
| 오금 | 4 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5915757373) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-Ogeum-station-entrance-4-20180915-102128.jpg) |
| 오금 | 6 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401436589) | 5번 모양 |
| 오금 | 7 | 개방 | 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3401436588) | 5번 모양 |
| 진접 | 1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8539885738) | 2번 모양 |
| 진접 | 4 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8539885743) | 3번 모양 |
| 진접 | 5 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8539885744) | 3번 모양 |
| 진접 | 6 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8539885745) | 3번 모양 |
| 오남 | 2 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8787897978) | 1번 모양 |
| 쌍문 | 3 | 판형 | 도로 | 1.50m | [위치](https://www.openstreetmap.org/node/3401474882) | 2번 모양 |
| 수유 | 2 | 유리 | 도로 | 1.50m | [위치](https://www.openstreetmap.org/node/3401474886) | 1번 모양 |
| 수유 | 4 | 유리 | 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/3401474889) | 3번 모양 |
| 수유 | 5 | 유리 | 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3401474890) | 3번 모양 |
| 수유 | 6 | 판형 | 도로 | 2.24m | [위치](https://www.openstreetmap.org/node/3401474888) | 7번 모양 |
| 미아 | 2 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401474891) | 1번 모양 |
| 미아 | 4 | 유리 | 도로 | 8.00m | [위치](https://www.openstreetmap.org/node/3401490096) | 3번 모양 |
| 미아 | 5 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401490097) | 3번 모양 |
| 미아 | 6 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401490098) | 7번 모양 |
| 미아 | 8 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401490093) | 7번 모양 |
| 미아사거리 | 3 | 유리 | 도로 | 3.50m | [위치](https://www.openstreetmap.org/node/3401490103) | [사진](https://commons.wikimedia.org/wiki/File:Miasageori_Station_20140228_152947.JPG) |
| 미아사거리 | 4 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401490102) | 3번 모양 |
| 미아사거리 | 5 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401490101) | 3번 모양 |
| 미아사거리 | 6 | 유리 | 도로 | 4.47m | [위치](https://www.openstreetmap.org/node/3401490100) | 3번 모양 |
| 길음 | 1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401490105) | 3번 모양 |
| 길음 | 2 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401490106) | 3번 모양 |
| 길음 | 4 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401490108) | 3번 모양 |
| 길음 | 7 | 유리 | 도로 | 6.32m | [위치](https://www.openstreetmap.org/node/3401490111) | 6번 모양 |
| 길음 | 8 | 유리 | 도로 | 0.50m | [위치](https://www.openstreetmap.org/node/3401490112) | 6번 모양 |
| 길음 | 9 | 유리 | 도로 | 2.50m | [위치](https://www.openstreetmap.org/node/3401490113) | 6번 모양 |
| 길음 | 10 | 유리 | 도로 | 5.59m | [위치](https://www.openstreetmap.org/node/3401490114) | 6번 모양 |
| 성신여대입구 | 5 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401490121) | 4번 모양 |
| 성신여대입구 | 7 | 유리 | 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/3401490116) | 4번 모양 |
| 한성대입구 | 1 | 개방 | 도로 | 5.00m | [위치](https://www.openstreetmap.org/node/3401490127) | 3번 모양 |
| 한성대입구 | 2 | 개방 | 도로 | 1.41m | [위치](https://www.openstreetmap.org/node/3401490126) | 3번 모양 |
| 한성대입구 | 6 | 판형 | 도로 | 3.50m | [위치](https://www.openstreetmap.org/node/3401490125) | 5번 모양 |
| 한성대입구 | 7 | 판형 | 도로 | 1.50m | [위치](https://www.openstreetmap.org/node/3401490128) | 5번 모양 |
| 혜화 | 4 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401490130) | 3번 모양 |
| 동대문 | 2 | 유리 | 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/5195544031) | 1번 모양 |
| 동대문 | 3 | 판형 | 도로 | 3.50m | [위치](https://www.openstreetmap.org/node/3403067499) | 4번 모양 |
| 동대문 | 5 | 판형 | 도로 | 6.00m | [위치](https://www.openstreetmap.org/node/3403067501) | 4번 모양 |
| 동대문 | 6 | 판형 | 도로 | 3.50m | [위치](https://www.openstreetmap.org/node/3403067496) | 4번 모양 |
| 동대문 | 7 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403067495) | 4번 모양 |
| 동대문 | 8 | 판형 | 도로 | 6.00m | [위치](https://www.openstreetmap.org/node/3403067494) | 4번 모양 |
| 동대문 | 9 | 판형 | 도로 | 2.24m | [위치](https://www.openstreetmap.org/node/3403067493) | 4번 모양 |
| 동대문 | 10 | 판형 | 도로 | 8.20m | [위치](https://www.openstreetmap.org/node/3403063092) | 4번 모양 |
| 동대문역사문화공원 | 1 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403067505) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222616528175) |
| 동대문역사문화공원 | 2 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403067506) | 1번 모양 |
| 동대문역사문화공원 | 3 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403067507) | 1번 모양 |
| 동대문역사문화공원 | 4 | 개방 | 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/1561114419) | 1번 모양 |
| 동대문역사문화공원 | 5 | 개방 | 도로 | 6.00m | [위치](https://www.openstreetmap.org/node/3403067508) | 7번 모양 |
| 동대문역사문화공원 | 6 | 개방 | 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3403067510) | 7번 모양 |
| 동대문역사문화공원 | 7 | 개방 | 도로 | 2.50m | [위치](https://www.openstreetmap.org/node/3403067509) | [사진](https://commons.wikimedia.org/wiki/File:%EB%8F%99%EB%8C%80%EB%AC%B8%EC%9A%B4%EB%8F%99%EC%9E%A5%EC%97%AD_7%EB%B2%88%EC%B6%9C%EC%9E%85%EA%B5%AC.JPG) |
| 동대문역사문화공원 | 8 | 개방 | 도로 | 13.15m | [위치](https://www.openstreetmap.org/node/3403067502) | 7번 모양 |
| 동대문역사문화공원 | 9 | 개방 | 도로 | 14.50m | [위치](https://www.openstreetmap.org/node/3403067503) | 7번 모양 |
| 동대문역사문화공원 | 10 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403067504) | 7번 모양 |
| 동대문역사문화공원 | 11 | 개방 | 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3403067511) | 7번 모양 |
| 동대문역사문화공원 | 12 | 개방 | 도로 | 4.50m | [위치](https://www.openstreetmap.org/node/3403067512) | 7번 모양 |
| 동대문역사문화공원 | 13 | 개방 | 도로 | 6.00m | [위치](https://www.openstreetmap.org/node/3403188371) | 7번 모양 |
| 동대문역사문화공원 | 14 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403188372) | 7번 모양 |
| 충무로 | 1 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403067522) | 4번 모양 |
| 충무로 | 2 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403067523) | 4번 모양 |
| 명동 | 5 | 유리 | 도로 | 7.07m | [위치](https://www.openstreetmap.org/node/3403067531) | 4번 모양 |
| 명동 | 6 | 유리 | 도로 | 4.03m | [위치](https://www.openstreetmap.org/node/3403067532) | 4번 모양 |
| 명동 | 8 | 유리 | 도로 | 7.50m | [위치](https://www.openstreetmap.org/node/3403067527) | 4번 모양 |
| 명동 | 9 | 유리 | 도로 | 15.21m | [위치](https://www.openstreetmap.org/node/3403067524) | 4번 모양 |
| 명동 | 10 | 유리 | 도로 | 13.87m | [위치](https://www.openstreetmap.org/node/3403067525) | 4번 모양 |
| 회현 | 1 | 개방 | 도로 | 16.40m | [위치](https://www.openstreetmap.org/node/3403067542) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-425-Hoehyeon-station-entrance-1-20181124-080708.jpg) |
| 회현 | 3 | 개방 | 도로 | 8.08m | [위치](https://www.openstreetmap.org/node/3403067551) | 2번 모양 |
| 회현 | 5 | 개방 | 도로 | 10.00m | [위치](https://www.openstreetmap.org/node/3403067548) | 4번 모양 |
| 서울역 | 1 | 판형 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3390512293) | 5번 모양 |
| 서울역 | 2 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403067559) | 5번 모양 |
| 서울역 | 9 | 판형 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3403067558) | 5번 모양 |
| 서울역 | 9-1 | 판형 | 도로 | 8.85m | [위치](https://www.openstreetmap.org/node/3390524793) | 5번 모양 |
| 서울역 | 10 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403067560) | 14번 모양 |
| 서울역 | 11 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403067562) | 14번 모양 |
| 서울역 | 12 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403067564) | 14번 모양 |
| 서울역 | 13 | 개방 | 도로 | 16.00m | [위치](https://www.openstreetmap.org/node/3403067565) | 14번 모양 |
| 서울역 | 14 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403067563) | [사진](https://commons.wikimedia.org/wiki/File:Exit_14%2C_Seoul_Station_20251022.jpg) |
| 서울역 | 15 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403067566) | 14번 모양 |
| 숙대입구 | 3 | 유리 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3403175955) | 2번 모양 |
| 숙대입구 | 4 | 개방 | 도로 | 6.50m | [위치](https://www.openstreetmap.org/node/3403175956) | 5번 모양 |
| 숙대입구 | 6 | 개방 | 도로 | 6.00m | [위치](https://www.openstreetmap.org/node/3403175963) | 5번 모양 |
| 숙대입구 | 7 | 개방 | 도로 | 17.00m | [위치](https://www.openstreetmap.org/node/3403175962) | 5번 모양 |
| 숙대입구 | 8 | 개방 | 도로 | 12.26m | [위치](https://www.openstreetmap.org/node/3403175959) | 5번 모양 |
| 숙대입구 | 10 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403175957) | 5번 모양 |
| 삼각지 | 1 | 아치 | 도로 | 3.50m | [위치](https://www.openstreetmap.org/node/2385324673) | 2번 모양 |
| 삼각지 | 3 | 아치 | 도로 | 5.50m | [위치](https://www.openstreetmap.org/node/2385324659) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-Samgakji-station-entrance-03-20181126-153626.jpg) |
| 삼각지 | 4 | 아치 | 도로 | 5.00m | [위치](https://www.openstreetmap.org/node/2385324664) | 3번 모양 |
| 삼각지 | 5 | 아치 | 도로 | 1.50m | [위치](https://www.openstreetmap.org/node/2385324669) | 6번 모양 |
| 삼각지 | 8 | 개방 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3193995784) | 7번 모양 |
| 삼각지 | 9 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/2385324694) | 7번 모양 |
| 삼각지 | 10 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/2385324697) | 13번 모양 |
| 삼각지 | 11 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/2385324687) | 13번 모양 |
| 삼각지 | 12 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/2385324681) | 13번 모양 |
| 삼각지 | 13 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401297227) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-Samgakji-station-entrance-13-20181126-154242.jpg) |
| 삼각지 | 14 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401297228) | 13번 모양 |
| 신용산 | 1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403175967) | 2번 모양 |
| 신용산 | 4 | 판형 | 도로 | 5.00m | [위치](https://www.openstreetmap.org/node/3403175964) | 3번 모양 |
| 신용산 | 6 | 유리 | 도로 | 4.50m | [위치](https://www.openstreetmap.org/node/3403175966) | 5번 모양 |
| 이촌 | 3 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403175976) | 2번 모양 |
| 이촌 | 3-1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5272944237) | 2번 모양 |
| 이촌 | 4 | 판형 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3403175978) | 5번 모양 |
| 총신대입구 | 1 | 판형 | 도로 | 7.50m | [위치](https://www.openstreetmap.org/node/3401296515) | 2번 모양 |
| 총신대입구 | 13 | 유리 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3401296512) | 11번 모양 |
| 총신대입구 | 14 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401296514) | 11번 모양 |
| 사당 | 1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403175989) | 14번 모양 |
| 사당 | 2 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403175990) | 14번 모양 |
| 사당 | 3 | 유리 | 계단 | 1.50m | [위치](https://www.openstreetmap.org/node/3403175991) | 14번 모양 |
| 사당 | 4 | 유리 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3403175992) | 14번 모양 |
| 사당 | 5 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403175988) | 14번 모양 |
| 사당 | 6 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403175987) | 14번 모양 |
| 사당 | 7 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403175986) | 14번 모양 |
| 사당 | 8 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403175985) | 14번 모양 |
| 사당 | 9 | 유리 | 계단 | 4.50m | [위치](https://www.openstreetmap.org/node/3403175982) | 14번 모양 |
| 사당 | 10 | 유리 | 계단 | 4.12m | [위치](https://www.openstreetmap.org/node/3403175980) | 14번 모양 |
| 사당 | 11 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403175979) | 14번 모양 |
| 사당 | 12 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403175981) | 14번 모양 |
| 사당 | 13 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403175983) | 14번 모양 |
| 선바위 | 2 | 유리 | 도로 | 1.50m | [위치](https://www.openstreetmap.org/node/3403176398) | 1번 모양 |
| 선바위 | 3 | 유리 | 도로 | 0.50m | [위치](https://www.openstreetmap.org/node/3403176397) | 1번 모양 |
| 선바위 | 4 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403176401) | 1번 모양 |
| 선바위 | 5 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403176400) | 1번 모양 |
| 선바위 | 6 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403176402) | 1번 모양 |
| 경마공원 | 1 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403176403) | 2번 모양 |
| 경마공원 | 3 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403176406) | 2번 모양 |
| 경마공원 | 4 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403176407) | 2번 모양 |
| 경마공원 | 5 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403176408) | 2번 모양 |
| 경마공원 | 6 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403176405) | 2번 모양 |
| 대공원 | 1 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403176409) | [사진](https://commons.wikimedia.org/wiki/File:Seoul_Line4_Daegongwon_Station.jpg) |
| 대공원 | 2 | 아치 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3403176411) | 1번 모양 |
| 대공원 | 3 | 아치 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3403176412) | 1번 모양 |
| 대공원 | 4 | 유리 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/5812750620) | 5번 모양 |
| 대공원 | 6 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403176410) | 5번 모양 |
| 과천 | 1 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403176414) | [사진](https://m.blog.naver.com/digmon2001/220197525102) |
| 과천 | 2 | 판형 | 도로 | 5.00m | [위치](https://www.openstreetmap.org/node/3403176415) | 1번 모양 |
| 과천 | 3 | 판형 | 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3403176416) | 1번 모양 |
| 과천 | 4 | 유리 | 도로 | 0.50m | [위치](https://www.openstreetmap.org/node/3403176417) | 5번 모양 |
| 과천 | 6 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403176420) | [사진](https://m.blog.naver.com/digmon2001/220197525102) |
| 정부과천청사 | 1 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403176423) | 7번 모양 |
| 정부과천청사 | 2 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403176422) | 7번 모양 |
| 정부과천청사 | 3 | 아치 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3403176426) | 7번 모양 |
| 정부과천청사 | 4 | 아치 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3403176431) | 7번 모양 |
| 정부과천청사 | 5 | 아치 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3403176430) | 7번 모양 |
| 정부과천청사 | 6 | 아치 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3403176429) | 7번 모양 |
| 정부과천청사 | 7 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403176428) | [사진](https://m.blog.naver.com/digmon2001/220811301348) |
| 정부과천청사 | 10 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403176424) | 11번 모양 |
| 정부과천청사 | 11 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403176425) | [사진](https://m.blog.naver.com/digmon2001/220811301348) |
| 인덕원 | 2 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403176433) | 1번 모양 |
| 인덕원 | 3 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403176434) | 1번 모양 |
| 인덕원 | 4 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403176435) | 1번 모양 |
| 인덕원 | 5 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403176436) | 8번 모양 |
| 인덕원 | 6 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403176437) | 8번 모양 |
| 인덕원 | 7 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403176438) | 8번 모양 |
| 평촌 | 1 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403188126) | 2번 모양 |
| 평촌 | 3 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403188123) | [사진](https://m.blog.naver.com/jeon704/223778371279) |
| 평촌 | 4 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403188124) | 3번 모양 |
| 범계 | 1 | 유리 | 도로 | 7.28m | [위치](https://www.openstreetmap.org/node/3403188127) | 7번 모양 |
| 범계 | 2 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403188128) | 7번 모양 |
| 범계 | 3 | 유리 | 도로 | 8.50m | [위치](https://www.openstreetmap.org/node/3403188129) | 7번 모양 |
| 범계 | 4-1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403188131) | 7번 모양 |
| 범계 | 8 | 유리 | 계단 | 10.59m | [위치](https://www.openstreetmap.org/node/6542203015) | 7번 모양 |

## 9호선과 김포골드라인의 출구

한 역에 한두 곳만 서 있던 9호선과 김포골드라인의 출구를 지도에 있는 만큼 더하고, 번호가 찍힌 사진으로 모양을 다시 정했다. 위치는 [3·4호선에 더한 출구](#34호선에-더한-출구)와 같은 방법으로 지도 점을 차도, 건물, 다른 출구와 겹치지 않는 가장 가까운 자리로 옮긴 것이다. 방향도 지도에 계단이 없으면 역 중심 쪽으로 내려간다고 본 추정이라 반대일 수 있다.

9호선 1단계 구간(개화–신논현)의 출구는 거의 모두 앞으로 기운 금속 문틀이고, 언주–종합운동장은 넓은 돌기둥 둘에 얇은 판 지붕이다. 송파나루와 석촌고분에는 지붕 없는 계단이 많다. 김포골드라인은 앞과 옆이 위로 벌어진 검은 차양 하나로 통일되어 있다.

입구 폭과 계단 수는 사진에서 사람과 에스컬레이터에 견준 추정이고, 양옆에 빈 보도가 모자라면 더 좁다. 폭을 넓히느라 이미 있던 출구도 옆으로 1.2 m 안에서 옮겼다. 사진이 없는 출구는 같은 역의 다른 출구를 따랐다. 선유도 3·6번은 모퉁이마다 에스컬레이터 출구와 계단 출구가 하나씩 있다고 본 추정이다.

자리가 모자라 놓지 못한 출구는 가양 3, 신방화 6, 신논현 2·4·5·6·7, 여의도 2·3이다. 당산 1–4, 동작 1–4, 노량진 1·2는 지상 역사의 출입구라 넣지 않았고, 종합운동장 10–16은 이어진 지하보도의 입구라 뺐다. 구래는 지도에 출구 점이 없어 추정한 입구 하나만 있다.

입구 칸의 '에'는 에스컬레이터, '계'는 계단이며 길에서 볼 때 왼쪽부터 적었다.

| 역 | 출구 | 모양 | 폭 | 입구 | 앞 계단 | 방향 근거와 옮긴 거리 | 지도 | 근거 |
|---|---|---|---:|---|---:|---|---|---|
| 신방화 | 8 | 금속 문틀 | 4.2 m | 에·에 | 3 | 그대로 | [위치](https://www.openstreetmap.org/node/3235365152) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222692003572) |
| 국회의사당 | 2 | 금속 문틀 | 5.6 m | 에·계·에 | 4 | 그대로 | [위치](https://www.openstreetmap.org/node/3380540293) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222692200122) |
| 공항시장 | 1 | 금속 문틀 | 4.2 m | 에·에 | 3 | 그대로 | [위치](https://www.openstreetmap.org/node/3396415907) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222691997732) |
| 마곡나루 | 1 | 금속 문틀 | 4.2 m | 에·에 | 3 | 그대로 | [위치](https://www.openstreetmap.org/node/3396415921) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222692015138) |
| 양천향교 | 3 | 금속 문틀 | 4.2 m | 에·에 | 4 | 그대로 | [위치](https://www.openstreetmap.org/node/3396415923) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222692035444) |
| 가양 | 2 | 금속 문틀 | 4.2 m | 에·에 | 3 | 그대로 | [위치](https://www.openstreetmap.org/node/3396415931) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222692053153) |
| 증미 | 4 | 금속 문틀 | 4.2 m | 에·에 | 3 | 그대로 | [위치](https://www.openstreetmap.org/node/3396415940) | [사진](https://history.seoul.go.kr/archive/bbsctt/view.do?bbscttSn=2507080026&key=2211220005) |
| 증미 | 3 | 금속 문틀 | 4.2 m | 에·에 | 1 | 그대로 | [위치](https://www.openstreetmap.org/node/3396415941) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222692084898) |
| 등촌 | 4 | 금속 문틀 | 4.2 m | 에·에 | 2 | 그대로 | [위치](https://www.openstreetmap.org/node/3396415949) | [사진](https://commons.wikimedia.org/wiki/File:20250702_%EB%93%B1%EC%B4%8C%EC%97%AD_4%EB%B2%88_%EC%B6%9C%EA%B5%AC.jpg) |
| 염창 | 4 | 금속 문틀 | 4.2 m | 에·에 | 2 | 그대로 | [위치](https://www.openstreetmap.org/node/3396415953) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222692101836) |
| 신목동 | 1 | 금속 문틀 | 4.2 m | 에·에 | 1 | 그대로 | [위치](https://www.openstreetmap.org/node/3396415955) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222692113579) |
| 선유도 | 2 | 금속 문틀 | 4.4 m | 에·에 | 3 | 그대로 | [위치](https://www.openstreetmap.org/node/3396415959) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-line-9-912-Seonyudo-station-entrance-2-20180914-160302.jpg) |
| 선유도 | 7 | 금속 문틀 | 4.2 m | 에·에 | 4 | 그대로 | [위치](https://www.openstreetmap.org/node/3396415960) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222692131828) |
| 국회의사당 | 1 | 금속 문틀 | 4.2 m | 에·에 | 2 | 그대로 | [위치](https://www.openstreetmap.org/node/3396415978) | [사진](https://commons.wikimedia.org/wiki/File:National_Assembly_Station_exit_1_in_2018.jpg) |
| 여의도 | 5 | 판형 | 4.4 m | 에·에 | 1 | 그대로 | [위치](https://www.openstreetmap.org/node/3396415983) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-line-9-915-Yeouido-station-entrance-5-20180913-174448.jpg) |
| 노들 | 5 | 유리 | 3.2 m | 계 | 0 | 그대로 | [위치](https://www.openstreetmap.org/node/3396422898) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222693972069) |
| 신반포 | 1 | 금속 문틀 | 4.2 m | 에·에 | 2 | 그대로 | [위치](https://www.openstreetmap.org/node/3396456905) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222694028682) |
| 신반포 | 4 | 금속 문틀 | 4.0 m | 에·에 | 3 | 그대로 | [위치](https://www.openstreetmap.org/node/3396456906) | [사진](https://commons.wikimedia.org/wiki/File:20240611_%EC%8B%A0%EB%B0%98%ED%8F%AC%EC%97%AD_4%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 흑석 | 2 | 금속 문틀 | 5.2 m | 계·에·에 | 4 | 그대로 | [위치](https://www.openstreetmap.org/node/3401120488) | [사진](https://commons.wikimedia.org/wiki/File:Heukseok_Station_Exit_2.jpg) |
| 흑석 | 4 | 아치 | 4.4 m | 계 | 4 | 그대로 | [위치](https://www.openstreetmap.org/node/3401120490) | [사진](https://commons.wikimedia.org/wiki/File:Heukseok_Station_Exit_4.jpg) |
| 동작 | 5 | 판형 | 4.4 m | 계 | 0 | 그대로 | [위치](https://www.openstreetmap.org/node/3401123573) | [사진](https://commons.wikimedia.org/wiki/File:Seoul_920_Dongjak_Exit_5.jpg) |
| 선정릉 | 2 | 판형 | 4.8 m | 에·에 | 4 | 그대로 | [위치](https://www.openstreetmap.org/node/3408222531) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-line-9-927-Seonjeongneung-station-entrance-2-20181124-104744.jpg) |
| 선정릉 | 1 | 판형 | 3.4 m | 계 | 4 | 그대로 | [위치](https://www.openstreetmap.org/node/3408222532) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-line-9-927-Seonjeongneung-station-entrance-1-20181124-104400.jpg) |
| 선정릉 | 4 | 판형 | 3.4 m | 계 | 4 | 그대로 | [위치](https://www.openstreetmap.org/node/3408222534) | [사진](https://m.blog.naver.com/qkrtmdwns0x/223344961033) |
| 구반포 | 1 | 금속 문틀 | 3.2 m | 계 | 3 | 그대로 | [위치](https://www.openstreetmap.org/node/3413867728) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222694019253) |
| 사우 | 1 | 검은 차양 | 4.2 m | 에·에 | 1 | 그대로 | [위치](https://www.openstreetmap.org/node/4637318110) | [사진](https://m.blog.naver.com/qkrtmdwns0x/221682762136) |
| 언주 | 4 | 판형 | 3.2 m | 에·에 | 0 | 그대로 | [위치](https://www.openstreetmap.org/node/5021735071) | [사진](https://commons.wikimedia.org/wiki/File:Eonju_Station_20150328_142130902.JPG) |
| 언주 | 5 | 판형 | 4.2 m | 에·에 | 1 | 그대로 | [위치](https://www.openstreetmap.org/node/5021735072) | [사진](https://commons.wikimedia.org/wiki/File:Eonju_Station_exit_5.jpg) |
| 봉은사 | 1 | 판형 | 4.2 m | 에·에 | 0 | 그대로 | [위치](https://www.openstreetmap.org/node/5021760171) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-line-9-929-Bongeunsa-station-entrance-1-20181124-111252.jpg) |
| 봉은사 | 2 | 판형 | 4.2 m | 에·에 | 4 | 그대로 | [위치](https://www.openstreetmap.org/node/5021760172) | [사진](https://commons.wikimedia.org/wiki/File:Bongeunsa_Station_20150328_151210404.JPG) |
| 삼성중앙 | 3 | 판형 | 3.2 m | 에·에 | 3 | 그대로 | [위치](https://www.openstreetmap.org/node/5021945749) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-line-9-928-Samseong-jungang-station-entrance-3-20181124-110320.jpg) |
| 삼성중앙 | 4 | 판형 | 4.2 m | 에·에 | 2 | 그대로 | [위치](https://www.openstreetmap.org/node/5021945750) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-line-9-928-Samseong-jungang-station-entrance-4-20181124-110512.jpg) |
| 마곡나루 | 2 | 금속 문틀 | 3.6 m | 계 | 4 | 그대로 | [위치](https://www.openstreetmap.org/node/5968926276) | [사진](https://mediahub.seoul.go.kr/archives/2015694) |
| 중앙보훈병원 | 3 | 판형 | 4.2 m | 에·에 | 1 | 그대로 | [위치](https://www.openstreetmap.org/node/6102706363) | [사진](https://commons.wikimedia.org/wiki/File:938_VHS_Medical_Center_Exit.3.jpg) |
| 중앙보훈병원 | 1 | 판형 | 4.2 m | 에·에 | 1 | 그대로 | [위치](https://www.openstreetmap.org/node/6102706365) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222694353273) |
| 한성백제 | 3 | 경사 유리 | 4.2 m | 에·에 | 1 | 그대로 | [위치](https://www.openstreetmap.org/node/6102706377) | [사진](https://commons.wikimedia.org/wiki/File:935_Hansung_Baekje_Exit.3.jpg) |
| 한성백제 | 1 | 경사 유리 | 4.2 m | 에·에 | 1 | 그대로 | [위치](https://www.openstreetmap.org/node/6102706379) | [사진](https://commons.wikimedia.org/wiki/File:935_Hansung_Baekje_Exit.1.jpg) |
| 삼전 | 4 | 유리 | 3.2 m | 계 | 0 | 그대로 | [위치](https://www.openstreetmap.org/node/6102706796) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222694221314) |
| 장기 | 1 | 검은 차양 | 4.2 m | 에·에 | 1 | 그대로 | [위치](https://www.openstreetmap.org/node/6152833903) | [사진](https://m.blog.naver.com/qkrtmdwns0x/221682779655) |
| 풍무 | 1 | 검은 차양 | 4.6 m | 에·에 | 1 | 그대로 | [위치](https://www.openstreetmap.org/node/7218642724) | [사진](https://m.blog.naver.com/digmon2001/221761036233) |
| 올림픽공원 | 4 | 은색 판형 | 4.0 m | 계 | 1 | 그대로 | [위치](https://www.openstreetmap.org/node/8227072104) | [사진](https://commons.wikimedia.org/wiki/File:936_Olympic_Park_Exit.4.jpg) |
| 양촌 | 2 | 검은 차양 | 3.8 m | 계 | 0 | 그대로 | [위치](https://www.openstreetmap.org/node/8236527545) | [사진](https://m.blog.naver.com/digmon2001/221762249365) |
| 마산 | 1 | 검은 차양 | 4.2 m | 에·에 | 2 | 그대로 | [위치](https://www.openstreetmap.org/node/8236576379) | [사진](https://m.blog.naver.com/qkrtmdwns0x/221682821581) |
| 운양 | 1 | 검은 차양 | 4.2 m | 에·에 | 1 | 그대로 | [위치](https://www.openstreetmap.org/node/8236600726) | [사진](https://m.blog.naver.com/qkrtmdwns0x/221682774921) |
| 걸포북변 | 1 | 검은 차양 | 4.4 m | 에·에 | 1 | 그대로 | [위치](https://www.openstreetmap.org/node/8236609290) | [사진](https://m.blog.naver.com/digmon2001/221762231401) |
| 고촌 | 1 | 검은 차양 | 4.2 m | 에·에 | 1 | 그대로 | [위치](https://www.openstreetmap.org/node/8236652806) | [사진](https://m.blog.naver.com/digmon2001/221761026422) |
| 둔촌오륜 | 1 | 판형 | 4.2 m | 계 | 0 | 그대로 | [위치](https://www.openstreetmap.org/node/6102706372) | [사진](https://m.blog.naver.com/jeon704/223320427113) |
| 양천향교 | 4 | 개방 | 3.2 m | 계 | 0 | 그대로 | [위치](https://www.openstreetmap.org/node/3396415929) | [사진](https://commons.wikimedia.org/wiki/File:906_Yangcheon_Hyanggyo_Exit_No.4.JPG) |
| 가양 | 1 | 금속 문틀 | 4.2 m | 에·에 | 2 | 그대로 | [위치](https://www.openstreetmap.org/node/3396415938) | [사진](https://commons.wikimedia.org/wiki/File:Gayang_Station_Line9_Exit_No.1.JPG) |
| 증미 | 1 | 금속 문틀 | 4.4 m | 에·에 | 2 | 그대로 | [위치](https://www.openstreetmap.org/node/3396415939) | [사진](https://commons.wikimedia.org/wiki/File:Q59989_Jeungmi_A04.JPG) |
| 샛강 | 1 | 금속 문틀 | 4.2 m | 에·에 | 3 | 그대로 | [위치](https://www.openstreetmap.org/node/3396415986) | [사진](https://commons.wikimedia.org/wiki/File:Saetgang_Station_1.JPG) |
| 흑석 | 3 | 금속 문틀 | 3.4 m | 에·에 | 4 | 그대로 | [위치](https://www.openstreetmap.org/node/3401120489) | [사진](https://commons.wikimedia.org/wiki/File:Heukseok_Station_Line9_Exit.jpg) |
| 흑석 | 1 | 금속 문틀 | 3.8 m | 에·에 | 2 | 그대로 | [위치](https://www.openstreetmap.org/node/3401120491) | [사진](https://commons.wikimedia.org/wiki/File:Heukseok_Station_Exit_1.jpg) |
| 석촌 | 6 | 판형 | 4.2 m | 에·에 | 3 | 그대로 | [위치](https://www.openstreetmap.org/node/3401171604) | [사진](https://m.blog.naver.com/digmon2001/221461839796) |
| 선정릉 | 3 | 판형 | 4.2 m | 에·에 | 4 | 그대로 | [위치](https://www.openstreetmap.org/node/3408222533) | [사진](https://commons.wikimedia.org/wiki/File:20260814_%EC%84%A0%EC%A0%95%EB%A6%89%EC%97%AD_3%EB%B2%88_%EC%B6%9C%EA%B5%AC.jpg) |
| 언주 | 1 | 판형 | 4.2 m | 에·에 | 1 | 그대로 | [위치](https://www.openstreetmap.org/node/5021735068) | [사진](https://commons.wikimedia.org/wiki/File:Eonju_Station_20150328_141620467.JPG) |
| 중앙보훈병원 | 2 | 판형 | 4.2 m | 에·에 | 1 | 그대로 | [위치](https://www.openstreetmap.org/node/6102706364) | [사진](https://commons.wikimedia.org/wiki/File:938_VHS_Medical_Center_Exit.2.jpg) |
| 등촌 | 2 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/3158880798) | 같은 역 추정 |
| 신방화 | 1 | 금속 문틀 | 4.2 m | 에·에 | 2 | 계단, 0.0 m | [위치](https://www.openstreetmap.org/node/3235365150) | 같은 역 추정 |
| 국회의사당 | 4 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 0.5 m | [위치](https://www.openstreetmap.org/node/3355353493) | 같은 역 추정 |
| 국회의사당 | 6 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/3355353694) | 같은 역 추정 |
| 국회의사당 | 3 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/3380540193) | 같은 역 추정 |
| 국회의사당 | 5 | 금속 문틀 | 5.8 m | 에·계·에 | 4 | 도로, 1.0 m | [위치](https://www.openstreetmap.org/node/3380540294) | [사진](https://commons.wikimedia.org/wiki/File:National_Assembly_Station_5.JPG) |
| 신논현 | 3 | 금속 문틀 | 2.4 m | 계 | 2 | 도로, 9.8 m | [위치](https://www.openstreetmap.org/node/3396343278) | 같은 역 추정 |
| 김포공항 | 2 | 개방 | 3.2 m | 계 | 0 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/3396415903) | 같은 역 추정 |
| 김포공항 | 4 | 개방 | 3.2 m | 계 | 0 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/3396415906) | 같은 역 추정 |
| 공항시장 | 4 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 4.5 m | [위치](https://www.openstreetmap.org/node/3396415908) | 같은 역 추정 |
| 공항시장 | 2 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 3.5 m | [위치](https://www.openstreetmap.org/node/3396415910) | 같은 역 추정 |
| 공항시장 | 3 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 4.5 m | [위치](https://www.openstreetmap.org/node/3396415911) | 같은 역 추정 |
| 신방화 | 2 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 3.2 m | [위치](https://www.openstreetmap.org/node/3396415914) | 같은 역 추정 |
| 신방화 | 3 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 3.5 m | [위치](https://www.openstreetmap.org/node/3396415915) | 같은 역 추정 |
| 신방화 | 7 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 6.5 m | [위치](https://www.openstreetmap.org/node/3396415916) | 같은 역 추정 |
| 신방화 | 4 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/3396415918) | 같은 역 추정 |
| 신방화 | 5 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/3396415919) | 같은 역 추정 |
| 양천향교 | 2 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 8.0 m | [위치](https://www.openstreetmap.org/node/3396415922) | 같은 역 추정 |
| 양천향교 | 1 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 2.0 m | [위치](https://www.openstreetmap.org/node/3396415924) | 같은 역 추정 |
| 양천향교 | 8 | 금속 문틀 | 4.2 m | 에·에 | 3 | 도로, 0.5 m | [위치](https://www.openstreetmap.org/node/3396415925) | [사진](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=4030) |
| 양천향교 | 7 | 금속 문틀 | 4.2 m | 에·에 | 1 | 도로, 1.0 m | [위치](https://www.openstreetmap.org/node/3396415926) | [사진](https://commons.wikimedia.org/wiki/File:Yangcheonhyanggyo_Station_7.JPG) |
| 양천향교 | 6 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 3.0 m | [위치](https://www.openstreetmap.org/node/3396415927) | 같은 역 추정 |
| 양천향교 | 5 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 2.5 m | [위치](https://www.openstreetmap.org/node/3396415928) | 같은 역 추정 |
| 가양 | 9 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 6.7 m | [위치](https://www.openstreetmap.org/node/3396415930) | [사진](https://commons.wikimedia.org/wiki/File:Gayang_Station_9.JPG) |
| 가양 | 4 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/3396415933) | 같은 역 추정 |
| 가양 | 5 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 3.5 m | [위치](https://www.openstreetmap.org/node/3396415934) | 같은 역 추정 |
| 가양 | 6 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/3396415935) | 같은 역 추정 |
| 가양 | 7 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/3396415936) | 같은 역 추정 |
| 가양 | 8 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 2.5 m | [위치](https://www.openstreetmap.org/node/3396415937) | 같은 역 추정 |
| 증미 | 2 | 금속 문틀 | 4.2 m | 에·에 | 3 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/3396415942) | [사진](https://commons.wikimedia.org/wiki/File:Q59989_Jeungmi_A06.JPG) |
| 등촌 | 1 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 2.0 m | [위치](https://www.openstreetmap.org/node/3396415943) | 같은 역 추정 |
| 등촌 | 8 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/3396415944) | 같은 역 추정 |
| 등촌 | 7 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 2.5 m | [위치](https://www.openstreetmap.org/node/3396415945) | 같은 역 추정 |
| 등촌 | 6 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/3396415946) | 같은 역 추정 |
| 등촌 | 5 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/3396415947) | 같은 역 추정 |
| 등촌 | 3 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 2.0 m | [위치](https://www.openstreetmap.org/node/3396415948) | [사진](https://m.blog.naver.com/jeon704/224183025026) |
| 염창 | 1 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 3.5 m | [위치](https://www.openstreetmap.org/node/3396415950) | 같은 역 추정 |
| 염창 | 2 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 2.5 m | [위치](https://www.openstreetmap.org/node/3396415951) | 같은 역 추정 |
| 염창 | 3 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 5.0 m | [위치](https://www.openstreetmap.org/node/3396415952) | 같은 역 추정 |
| 신목동 | 3 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/3396415954) | 같은 역 추정 |
| 신목동 | 2 | 금속 문틀 | 3.2 m | 에·에 | 2 | 도로, 4.9 m | [위치](https://www.openstreetmap.org/node/3396415956) | 같은 역 추정 |
| 선유도 | 1 | 개방 | 3.2 m | 계 | 3 | 도로, 2.0 m | [위치](https://www.openstreetmap.org/node/3396415957) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-line-9-912-Seonyudo-station-entrance-1-20180914-160404.jpg) |
| 선유도 | 8 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/3396415958) | 같은 역 추정 |
| 선유도 | 6 | 개방 | 3.2 m | 계 | 2 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/3396415961) | 같은 역 추정 |
| 선유도 | 5 | 개방 | 3.2 m | 계 | 1 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/3396415962) | [사진](https://commons.wikimedia.org/wiki/File:%EC%84%A0%EC%9C%A0%EB%8F%84%EC%97%AD_2025.jpg) |
| 선유도 | 4 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 0.5 m | [위치](https://www.openstreetmap.org/node/3396415963) | 같은 역 추정 |
| 선유도 | 3 | 개방 | 3.2 m | 계 | 2 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/3396415964) | 같은 역 추정 |
| 당산 | 5 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/3396415969) | 같은 역 추정 |
| 당산 | 6 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/3396415970) | 같은 역 추정 |
| 여의도 | 1 | 판형 | 3.2 m | 계 | 0 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/3396415979) | 같은 역 추정 |
| 여의도 | 4 | 판형 | 3.2 m | 계 | 0 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/3396415982) | 같은 역 추정 |
| 여의도 | 6 | 판형 | 3.2 m | 계 | 0 | 도로, 2.0 m | [위치](https://www.openstreetmap.org/node/3396415984) | 같은 역 추정 |
| 샛강 | 4 | 금속 문틀 | 2.7 m | 계 | 2 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/3396415985) | 같은 역 추정 |
| 샛강 | 3 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 7.0 m | [위치](https://www.openstreetmap.org/node/3396415987) | 같은 역 추정 |
| 샛강 | 2 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 2.5 m | [위치](https://www.openstreetmap.org/node/3396415988) | 같은 역 추정 |
| 노량진 | 6 | 금속 문틀 | 4.4 m | 에·에 | 0 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/3396415991) | [사진](https://m.blog.naver.com/jeon704/222927381000) |
| 노량진 | 5 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 0.5 m | [위치](https://www.openstreetmap.org/node/3396415992) | 같은 역 추정 |
| 노량진 | 4 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/3396422893) | 같은 역 추정 |
| 노량진 | 3 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 5.0 m | [위치](https://www.openstreetmap.org/node/3396422894) | 같은 역 추정 |
| 노량진 | 8 | 금속 문틀 | 3.2 m | 에·에 | 2 | 도로, 4.5 m | [위치](https://www.openstreetmap.org/node/3396422895) | [사진](https://m.blog.naver.com/qkrtmdwns0x/222693965879) |
| 노들 | 1 | 유리 | 3.2 m | 계 | 0 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/3396422897) | 같은 역 추정 |
| 노들 | 2 | 유리 | 3.2 m | 계 | 0 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/3396422899) | 같은 역 추정 |
| 노들 | 4 | 유리 | 3.2 m | 계 | 0 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/3396422900) | 같은 역 추정 |
| 노들 | 3 | 유리 | 3.2 m | 계 | 0 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/3396422901) | 같은 역 추정 |
| 신논현 | 1 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 3.0 m | [위치](https://www.openstreetmap.org/node/3396445128) | 같은 역 추정 |
| 신반포 | 2 | 금속 문틀 | 4.2 m | 에·에 | 0 | 도로, 6.7 m | [위치](https://www.openstreetmap.org/node/3396456907) | [사진](https://m.blog.naver.com/jeon704/223287820595) |
| 신반포 | 3 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 3.0 m | [위치](https://www.openstreetmap.org/node/3396456908) | 같은 역 추정 |
| 동작 | 6 | 아치 | 3.8 m | 계 | 0 | 도로, 3.0 m | [위치](https://www.openstreetmap.org/node/3401123574) | [사진](https://commons.wikimedia.org/wiki/File:Dongjak_Station_Line9_Exit.jpg) |
| 동작 | 7 | 아치 | 3.2 m | 계 | 0 | 도로, 9.0 m | [위치](https://www.openstreetmap.org/node/3401123575) | 같은 역 추정 |
| 동작 | 8 | 아치 | 3.2 m | 계 | 0 | 도로, 9.5 m | [위치](https://www.openstreetmap.org/node/3401123576) | 같은 역 추정 |
| 올림픽공원 | 3 | 은색 판형 | 3.2 m | 계 | 0 | 도로, 2.0 m | [위치](https://www.openstreetmap.org/node/3401446009) | 같은 역 추정 |
| 종합운동장 | 6 | 은색 판형 | 3.2 m | 계 | 0 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/3404875698) | 같은 역 추정 |
| 종합운동장 | 7 | 은색 판형 | 3.2 m | 계 | 0 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/3404875699) | 같은 역 추정 |
| 종합운동장 | 5 | 은색 판형 | 3.2 m | 계 | 0 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/3404875700) | 같은 역 추정 |
| 종합운동장 | 3 | 은색 판형 | 3.2 m | 계 | 0 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/3404875701) | 같은 역 추정 |
| 종합운동장 | 4 | 은색 판형 | 3.2 m | 계 | 0 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/3404875702) | 같은 역 추정 |
| 종합운동장 | 2 | 은색 판형 | 4.6 m | 계 | 0 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/3404875704) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-Sports-complex-station-entrance-2-20180914-142930.jpg) |
| 종합운동장 | 1 | 은색 판형 | 3.2 m | 계 | 0 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/3404875705) | 같은 역 추정 |
| 동작 | 9 | 아치 | 3.2 m | 계 | 0 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/3408485097) | 같은 역 추정 |
| 신논현 | 9 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/3413867727) | 같은 역 추정 |
| 구반포 | 2 | 판형 | 4.4 m | 에·계 | 3 | 도로, 2.0 m | [위치](https://www.openstreetmap.org/node/3413867729) | [사진](https://m.blog.naver.com/digmon2001/50187275788) |
| 구반포 | 3 | 판형 | 4.4 m | 에·계 | 0 | 도로, 8.5 m | [위치](https://www.openstreetmap.org/node/3413867730) | [사진](https://m.blog.naver.com/digmon2001/50187275788) |
| 봉은사 | 7 | 판형 | 4.2 m | 에·에 | 1 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/3824607465) | 같은 역 추정 |
| 노량진 | 3-1 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/4636818142) | 같은 역 추정 |
| 언주 | 2 | 판형 | 4.2 m | 에·에 | 1 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/5021735069) | [사진](https://commons.wikimedia.org/wiki/File:Eonju_Station_20150328_141745736.JPG) |
| 언주 | 3 | 판형 | 4.2 m | 에·에 | 1 | 도로, 5.0 m | [위치](https://www.openstreetmap.org/node/5021735070) | [사진](https://commons.wikimedia.org/wiki/File:Eonju_Station_20150328_142026478.JPG) |
| 언주 | 6 | 판형 | 4.2 m | 에·에 | 1 | 도로, 6.5 m | [위치](https://www.openstreetmap.org/node/5021735073) | [사진](https://commons.wikimedia.org/wiki/File:Eonju_Station_20150328_142415246.JPG) |
| 언주 | 7 | 판형 | 4.2 m | 에·에 | 1 | 도로, 1.0 m | [위치](https://www.openstreetmap.org/node/5021735074) | [사진](https://commons.wikimedia.org/wiki/File:Eonju_Station_20150328_142650066.JPG) |
| 봉은사 | 3 | 판형 | 4.2 m | 에·에 | 2 | 도로, 6.3 m | [위치](https://www.openstreetmap.org/node/5021760173) | [사진](https://commons.wikimedia.org/wiki/File:Bongeunsa_Station_20150328_151433196.JPG) |
| 봉은사 | 4 | 판형 | 4.2 m | 에·에 | 0 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/5021760174) | [사진](https://commons.wikimedia.org/wiki/File:Bongeunsa_Station_20150328_151548677.JPG) |
| 봉은사 | 5 | 개방 | 3.2 m | 계 | 3 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/5021760175) | [사진](https://commons.wikimedia.org/wiki/File:Bongeunsa_Station_20150328_151950014.JPG) |
| 봉은사 | 6 | 판형 | 4.2 m | 에·에 | 4 | 도로, 2.5 m | [위치](https://www.openstreetmap.org/node/5021760176) | [사진](https://commons.wikimedia.org/wiki/File:Bongeunsa_Station_20150328_152026204.JPG) |
| 삼성중앙 | 1 | 판형 | 4.2 m | 에·에 | 2 | 도로, 2.0 m | [위치](https://www.openstreetmap.org/node/5021945747) | [사진](https://commons.wikimedia.org/wiki/File:Samseong_Jungang_Station_20150328_144831986.JPG) |
| 삼성중앙 | 2 | 판형 | 4.2 m | 에·에 | 1 | 도로, 0.5 m | [위치](https://www.openstreetmap.org/node/5021945748) | [사진](https://commons.wikimedia.org/wiki/File:Samseong_Jungang_Station_20150328_144938634.JPG) |
| 삼성중앙 | 5 | 판형 | 4.2 m | 에·에 | 1 | 도로, 2.5 m | [위치](https://www.openstreetmap.org/node/5021945751) | [사진](https://commons.wikimedia.org/wiki/File:Samseong_Jungang_Station_20150328_145446309.JPG) |
| 삼성중앙 | 6 | 판형 | 4.2 m | 에·에 | 1 | 도로, 1.0 m | [위치](https://www.openstreetmap.org/node/5021945752) | [사진](https://commons.wikimedia.org/wiki/File:Samseong_Jungang_Station_20150328_145542425.JPG) |
| 가양 | 10 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/5618095758) | 같은 역 추정 |
| 마곡나루 | 3 | 금속 문틀 | 4.2 m | 에·에 | 0 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/5968926277) | [사진](https://m.blog.naver.com/jeon704/222910552260) |
| 마곡나루 | 4 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/5968926278) | 같은 역 추정 |
| 마곡나루 | 6 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/5968926280) | 같은 역 추정 |
| 종합운동장 | 9 | 판형 | 5.8 m | 계·에·에 | 3 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/6033315006) | [사진](https://m.blog.naver.com/digmon2001/220340410765) |
| 종합운동장 | 10 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/7530818088) | 사진 없음 |
| 종합운동장 | 11 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/7530818087) | 사진 없음 |
| 종합운동장 | 12 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/7530818090) | 사진 없음 |
| 종합운동장 | 13 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/7530818089) | 사진 없음 |
| 종합운동장 | 14 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/7530818091) | 사진 없음 |
| 종합운동장 | 15 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/7530818092) | 사진 없음 |
| 종합운동장 | 16 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/7530818093) | 사진 없음 |
| 둔촌오륜 | 2 | 판형 | 4.2 m | 계 | 0 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/6102706371) | 같은 역 추정 |
| 삼전 | 3 | 유리 | 3.2 m | 계 | 0 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/6102706797) | 같은 역 추정 |
| 삼전 | 2 | 유리 | 3.2 m | 계 | 0 | 도로, 6.6 m | [위치](https://www.openstreetmap.org/node/6102706798) | 같은 역 추정 |
| 삼전 | 1 | 유리 | 3.2 m | 계 | 0 | 도로, 4.5 m | [위치](https://www.openstreetmap.org/node/6102706799) | 같은 역 추정 |
| 풍무 | 2 | 검은 차양 | 4.4 m | 에·에 | 1 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/7218642723) | [사진](https://m.blog.naver.com/digmon2001/221761036233) |
| 노량진 | 9 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/8208979816) | 같은 역 추정 |
| 당산 | 12 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/8217937516) | 같은 역 추정 |
| 당산 | 13 | 금속 문틀 | 4.4 m | 에·에 | 2 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/8217973917) | [사진](https://blog.hamatokotan.com/station/kr/dangsan/) |
| 당산 | 11 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 1.5 m | [위치](https://www.openstreetmap.org/node/8217973918) | 같은 역 추정 |
| 당산 | 7 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/8217973919) | [사진](https://m.blog.naver.com/correctgame/224486330894) |
| 당산 | 10 | 곡면 유리 | 4.6 m | 에·에 | 1 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/8217973920) | [사진](https://m.blog.naver.com/correctgame/224486330894) |
| 당산 | 9 | 금속 문틀 | 4.2 m | 에·에 | 3 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/8217973921) | [사진](https://m.blog.naver.com/200manwonman/224508990820) |
| 당산 | 8 | 금속 문틀 | 4.2 m | 에·에 | 2 | 도로, 4.5 m | [위치](https://www.openstreetmap.org/node/8217973922) | 같은 역 추정 |
| 언주 | 8 | 판형 | 4.2 m | 에·에 | 1 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/8233375929) | [사진](https://commons.wikimedia.org/wiki/File:Eonju_Station_20150328_142802685.JPG) |
| 삼성중앙 | 7 | 판형 | 4.2 m | 에·에 | 1 | 도로, 2.5 m | [위치](https://www.openstreetmap.org/node/8233402936) | [사진](https://commons.wikimedia.org/wiki/File:Samseong_Jungang_Station_20150328_145644899.JPG) |
| 걸포북변 | 2 | 검은 차양 | 4.2 m | 에·에 | 1 | 도로, 1.0 m | [위치](https://www.openstreetmap.org/node/8236609291) | [사진](https://m.blog.naver.com/digmon2001/221762231401) |
| 사우 | 2 | 검은 차양 | 4.2 m | 에·에 | 1 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/8236631651) | 같은 역 추정 |
| 사우 | 3 | 검은 차양 | 4.2 m | 에·에 | 1 | 도로, 0.0 m | [위치](https://www.openstreetmap.org/node/8236631652) | 같은 역 추정 |
| 고촌 | 2 | 검은 차양 | 4.6 m | 에·에 | 3 | 도로, 5.0 m | [위치](https://www.openstreetmap.org/node/8236652807) | [사진](https://m.blog.naver.com/digmon2001/221761026422) |
| 신논현 | 8 | 금속 문틀 | 3.2 m | 에·에 | 2 | 도로, 8.3 m | [위치](https://www.openstreetmap.org/node/9776527215) | 같은 역 추정 |
| 노량진 | 7 | 금속 문틀 | 2.4 m | 계 | 2 | 도로, 7.0 m | [위치](https://www.openstreetmap.org/node/3396415990) | 같은 역 추정 |
| 석촌 | 3 | 판형 | 4.2 m | 에·에 | 2 | 그대로 | [위치](https://www.openstreetmap.org/node/3401171601) | [사진](https://m.blog.naver.com/digmon2001/221461839796) |
| 석촌 | 4 | 개방 | 3.2 m | 계 | 1 | 그대로 | [위치](https://www.openstreetmap.org/node/3401171602) | [사진](https://m.blog.naver.com/digmon2001/221461839796) |
| 석촌 | 5 | 개방 | 3.2 m | 계 | 1 | 그대로 | [위치](https://www.openstreetmap.org/node/3401171603) | [사진](https://m.blog.naver.com/digmon2001/221461839796) |
| 석촌 | 8 | 유리 | 3.2 m | 계 | 0 | 그대로 | [위치](https://www.openstreetmap.org/node/3401171606) | [사진](https://commons.wikimedia.org/wiki/File:Seokchon_Station_Exit_8_Pole_Sign_1.jpg) |

### 길가 승강기

9호선과 김포골드라인에도 유리 승강기 탑 열 개를 세웠다. 만드는 코드는 [3·4호선의 길가 승강기](#34호선의-길가-승강기)와 같다. 9호선 동쪽 역의 탑은 맑은 녹색 유리에 짙은 띠가 있고 문이 출구 반대쪽에 있다. 골드라인의 탑은 검은 틀에 허리 높이의 흰 띠가 있다. 높이 5.2~5.4 m는 추정이다.

| 역 | 자리의 근거 | 사진 |
|---|---|---|
| 양천향교, 삼성중앙, 종합운동장 | 지도의 승강기 점 | 없음. 같은 구간의 다른 역을 따른 추정 |
| 석촌고분 3, 송파나루 3, 석촌 5번 출구 옆 | 사진에서 출구 바로 왼쪽 | [석촌고분](https://commons.wikimedia.org/wiki/File:932_Seokchon_Gobun_Exit.3.jpg), [송파나루](https://commons.wikimedia.org/wiki/File:934_Songpanaru_Exit.3.jpg), [석촌](https://m.blog.naver.com/digmon2001/221461839796) |
| 걸포북변, 고촌(두 곳), 풍무 | 출구 옆 빈자리에 놓은 추정 | [걸포북변](https://m.blog.naver.com/digmon2001/221762231401), [고촌](https://m.blog.naver.com/digmon2001/221761026422), [풍무](https://m.blog.naver.com/digmon2001/221761036233) |

## 인천1·2호선과 서해선에 더한 출구

지도에 번호가 있으나 빠져 있던 출구 135곳이다. 차도, 건물, 다른 출구, 지상 선로와 겹치지 않는 가장 가까운 보도 위에 놓았다. 방향은 14곳을 지도의 계단에서, 나머지를 도로에서 추정했다. 모양은 7곳만 사진으로 보았고 나머지는 같은 역에서 번호가 가까운 출구의 모양을 옮긴 **공용 모델**이다. 예술회관 3번, 검단사거리 2번, 서부여성회관 2번은 놓을 빈 보도가 없어 빠졌다.

소사 6·7번은 사진으로 유리 지붕과 방향을 확인해 더했다. 부평 5·6·8번은 지도의 점에 놓았고 여는 쪽과 모양은 추정이다. 부평 2번은 역사 안이라, 소사 4·5번은 건물 안이라 넣지 않았다. 센트럴파크 3번은 지도의 점이 4번과 2.3 m 거리라 따로 넣지 않았다. 주안 5번은 사진대로 경인선 철망 옆에서 서쪽으로 열었고, 6번의 방향은 추정이다.

| 역 | 출구 | 차양 | 방향 근거 | 입구 위치 조정 | 지도 | 모양 |
|---|---|---|---|---:|---|---|
| 검단호수공원 | 1 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/13009309028) | 4번 모양 |
| 검단호수공원 | 2 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/13009309030) | 4번 모양 |
| 검단호수공원 | 3 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/13009309031) | 4번 모양 |
| 신검단중앙 | 1 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/13009309024) | 2번 모양 |
| 신검단중앙 | 3 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/13009309026) | 2번 모양 |
| 신검단중앙 | 4 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/13009309027) | 2번 모양 |
| 아라 | 2 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/13009309001) | 1번 모양 |
| 아라 | 3 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/13009309002) | 1번 모양 |
| 아라 | 4 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/13009309003) | 5번 모양 |
| 아라 | 6 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/13009309005) | 5번 모양 |
| 아라 | 7 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/13009309006) | 5번 모양 |
| 아라 | 8 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/13009309007) | 5번 모양 |
| 박촌 | 1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8239162843) | 4번 모양 |
| 박촌 | 2 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8239162840) | 4번 모양 |
| 박촌 | 3 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8239162841) | 4번 모양 |
| 임학 | 1 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3152004139) | 4번 모양 |
| 임학 | 2 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3152004137) | 4번 모양 |
| 임학 | 3 | 개방 | 도로 | 0.50m | [위치](https://www.openstreetmap.org/node/3152004138) | 4번 모양 |
| 계산 | 1 | 개방 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3152004131) | 4번 모양 |
| 계산 | 2 | 개방 | 도로 | 0.50m | [위치](https://www.openstreetmap.org/node/3408130773) | 4번 모양 |
| 계산 | 3 | 개방 | 도로 | 0.50m | [위치](https://www.openstreetmap.org/node/3152004133) | 4번 모양 |
| 계산 | 5 | 개방 | 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3152004135) | 4번 모양 |
| 경인교대입구 | 2 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130764) | 1번 모양 |
| 경인교대입구 | 3 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130766) | 1번 모양 |
| 경인교대입구 | 4 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130765) | 1번 모양 |
| 경인교대입구 | 5 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130763) | 1번 모양 |
| 경인교대입구 | 6 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130767) | 1번 모양 |
| 작전 | 3 | 유리 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3408130761) | 2번 모양 |
| 작전 | 4 | 유리 | 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/3408130762) | 2번 모양 |
| 작전 | 5 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130760) | 2번 모양 |
| 작전 | 6 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130759) | 2번 모양 |
| 작전 | 7 | 유리 | 도로 | 6.00m | [위치](https://www.openstreetmap.org/node/3408130758) | 2번 모양 |
| 작전 | 8 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130757) | 2번 모양 |
| 갈산 | 1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130751) | 2번 모양 |
| 갈산 | 3 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130754) | [사진](https://commons.wikimedia.org/wiki/File:IRTC-Galsan_Station-Exit_no.3.JPG) |
| 갈산 | 4 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130752) | 3번 모양 |
| 부평시장 | 1 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130747) | 2번 모양 |
| 부평시장 | 3 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130749) | 2번 모양 |
| 부평시장 | 4 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130748) | 2번 모양 |
| 동수 | 2 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130741) | [사진](https://commons.wikimedia.org/wiki/File:Dongsu_Station-Exit_no.2.JPG) |
| 동수 | 3 | 아치 | 도로 | 0.50m | [위치](https://www.openstreetmap.org/node/3408130740) | 2번 모양 |
| 동수 | 4 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130739) | 2번 모양 |
| 부평삼거리 | 1 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130738) | 3번 모양 |
| 부평삼거리 | 2 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130736) | 3번 모양 |
| 부평삼거리 | 4 | 개방 | 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3408130737) | 3번 모양 |
| 간석오거리 | 2 | 유리 | 도로 | 10.00m | [위치](https://www.openstreetmap.org/node/3408130718) | 1번 모양 |
| 간석오거리 | 3 | 유리 | 도로 | 13.83m | [위치](https://www.openstreetmap.org/node/3408130719) | 1번 모양 |
| 간석오거리 | 4 | 유리 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3408130720) | 1번 모양 |
| 간석오거리 | 5 | 유리 | 도로 | 6.00m | [위치](https://www.openstreetmap.org/node/3408130721) | 1번 모양 |
| 간석오거리 | 6 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130722) | 1번 모양 |
| 간석오거리 | 7 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130723) | 1번 모양 |
| 간석오거리 | 8 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130724) | 1번 모양 |
| 간석오거리 | 9 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8239131054) | 1번 모양 |
| 인천시청 | 1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130711) | 4번 모양 |
| 인천시청 | 2 | 유리 | 도로 | 0.50m | [위치](https://www.openstreetmap.org/node/3408130710) | 4번 모양 |
| 인천시청 | 8 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130704) | 4번 모양 |
| 인천시청 | 9 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130712) | 4번 모양 |
| 예술회관 | 1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130695) | 2번 모양 |
| 예술회관 | 4 | 유리 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3408130700) | 2번 모양 |
| 예술회관 | 5 | 유리 | 도로 | 1.00m | [위치](https://www.openstreetmap.org/node/3408130702) | 2번 모양 |
| 예술회관 | 6 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130703) | 8번 모양 |
| 예술회관 | 7 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/4331640176) | 8번 모양 |
| 예술회관 | 9 | 유리 | 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/3408130698) | 8번 모양 |
| 예술회관 | 10 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130693) | 8번 모양 |
| 예술회관 | 11 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130694) | 8번 모양 |
| 인천터미널 | 1 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130088) | 6번 모양 |
| 인천터미널 | 2 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130091) | 6번 모양 |
| 인천터미널 | 3 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130092) | 6번 모양 |
| 인천터미널 | 4 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130089) | 6번 모양 |
| 인천터미널 | 5 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130090) | 6번 모양 |
| 문학경기장 | 1 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/2444013784) | 2번 모양 |
| 선학 | 1 | 판형 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130085) | 2번 모양 |
| 선학 | 3 | 판형 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130083) | 2번 모양 |
| 선학 | 4 | 판형 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130084) | 2번 모양 |
| 신연수 | 2 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130082) | 1번 모양 |
| 신연수 | 3 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130081) | 1번 모양 |
| 신연수 | 4 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130079) | 1번 모양 |
| 원인재 | 1 | 아치 | 도로 | 3.00m | [위치](https://www.openstreetmap.org/node/3408130076) | 6번 모양 |
| 원인재 | 2 | 아치 | 계단 | 7.00m | [위치](https://www.openstreetmap.org/node/3408130074) | 6번 모양 |
| 원인재 | 3 | 아치 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130073) | 6번 모양 |
| 원인재 | 4 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130077) | 6번 모양 |
| 원인재 | 5 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130078) | 6번 모양 |
| 동춘 | 1 | 판형 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3193940702) | [사진](https://commons.wikimedia.org/wiki/File:Dongchun_Stn._Exit_1.jpg) |
| 동춘 | 2 | 판형 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130068) | 1번 모양 |
| 동춘 | 3 | 판형 | 계단 | 1.00m | [위치](https://www.openstreetmap.org/node/3195551856) | 1번 모양 |
| 동춘 | 4 | 판형 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3195551858) | 1번 모양 |
| 동춘 | 5 | 판형 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3195552462) | 1번 모양 |
| 동춘 | 6 | 판형 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3195551860) | 1번 모양 |
| 동막 | 3 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130065) | 2번 모양 |
| 동막 | 4 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130063) | 2번 모양 |
| 캠퍼스타운 | 2 | 아치 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3208074691) | 1번 모양 |
| 캠퍼스타운 | 4 | 아치 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3208074693) | 3번 모양 |
| 테크노파크 | 2 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3406783908) | 1번 모양 |
| 테크노파크 | 3 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3406783906) | 1번 모양 |
| 테크노파크 | 4 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3406783905) | 1번 모양 |
| 지식정보단지 | 3 | 판형 | 도로 | 10.44m | [위치](https://www.openstreetmap.org/node/3406783903) | 2번 모양 |
| 지식정보단지 | 4 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3406783902) | 2번 모양 |
| 인천대입구 | 2 | 아치 | 계단 | 0.00m | [위치](https://www.openstreetmap.org/node/3205020815) | 1번 모양 |
| 인천대입구 | 3 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3406783898) | 1번 모양 |
| 인천대입구 | 4 | 아치 | 도로 | 5.00m | [위치](https://www.openstreetmap.org/node/8239068275) | 1번 모양 |
| 인천대입구 | 5 | 아치 | 도로 | 7.50m | [위치](https://www.openstreetmap.org/node/13052320765) | 1번 모양 |
| 센트럴파크 | 1 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3406783896) | 2번 모양 |
| 국제업무지구 | 1 | 판형 | 도로 | 3.50m | [위치](https://www.openstreetmap.org/node/8239047857) | 2번 모양 |
| 검단사거리 | 3 | 유리 | 도로 | 4.92m | [위치](https://www.openstreetmap.org/node/4641366562) | 1번 모양 |
| 서해구청 | 4 | 유리 | 도로 | 2.50m | [위치](https://www.openstreetmap.org/node/5021594247) | 3번 모양 |
| 가정 | 3 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5219303088) | 같은 노선의 흔한 모양 |
| 가정 | 4 | 유리 | 도로 | 2.00m | [위치](https://www.openstreetmap.org/node/5219303089) | 같은 노선의 흔한 모양 |
| 인천가좌 | 2 | 아치 | 도로 | 12.00m | [위치](https://www.openstreetmap.org/node/5213531119) | [사진](https://commons.wikimedia.org/wiki/File:Q20823470_Incheon_Gajwa_Station_Exit_2.jpg) |
| 인천시청 | 3 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130708) | 4번 모양 |
| 인천시청 | 5 | 유리 | 도로 | 1.50m | [위치](https://www.openstreetmap.org/node/3408130707) | 4번 모양 |
| 인천시청 | 6 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130706) | 4번 모양 |
| 인천시청 | 7 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3408130705) | 4번 모양 |
| 석천사거리 | 2 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5219283304) | [사진](https://commons.wikimedia.org/wiki/File:%EC%84%9D%EC%B2%9C%EC%82%AC%EA%B1%B0%EB%A6%AC%EC%97%AD_2%EB%B2%88_%EC%B6%9C%EC%9E%85%EA%B5%AC_%EC%95%BC%EA%B0%84.jpg) |
| 석천사거리 | 4 | 아치 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5219283306) | 3번 모양 |
| 모래내시장 | 2 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021868221) | 1번 모양 |
| 모래내시장 | 3 | 유리 | 도로 | 0.50m | [위치](https://www.openstreetmap.org/node/5021868222) | 4번 모양 |
| 만수 | 1 | 유리 | 도로 | 0.50m | [위치](https://www.openstreetmap.org/node/5021519191) | 2번 모양 |
| 만수 | 3 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5021522532) | 2번 모양 |
| 남동구청 | 3 | 유리 | 도로 | 5.50m | [위치](https://www.openstreetmap.org/node/5021960425) | [사진](https://commons.wikimedia.org/wiki/File:%EB%82%A8%EB%8F%99%EA%B5%AC%EC%B2%AD%EC%97%AD_3%EB%B2%88_%EC%B6%9C%EC%9E%85%EA%B5%AC.jpg) |
| 남동구청 | 4 | 유리 | 도로 | 3.50m | [위치](https://www.openstreetmap.org/node/5021960426) | [사진](https://commons.wikimedia.org/wiki/File:%EB%82%A8%EB%8F%99%EA%B5%AC%EC%B2%AD%EC%97%AD_4%EB%B2%88_%EC%B6%9C%EC%9E%85%EA%B5%AC.jpg) |
| 원종 | 1 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/11015720681) | 4번 모양 |
| 원종 | 2 | 판형 | 도로 | 2.50m | [위치](https://www.openstreetmap.org/node/11015720685) | 4번 모양 |
| 원종 | 3 | 판형 | 도로 | 5.00m | [위치](https://www.openstreetmap.org/node/11015720684) | 4번 모양 |
| 소새울 | 1 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5695856132) | 3번 모양 |
| 소새울 | 2 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5695856134) | 3번 모양 |
| 소새울 | 4 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5695856133) | 3번 모양 |
| 시흥대야 | 2 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5921531707) | 1번 모양 |
| 시흥대야 | 3 | 개방 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8239337887) | 1번 모양 |
| 신천 | 5 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8239335212) | 4번 모양 |
| 신천 | 6 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/8239335213) | 4번 모양 |
| 시흥능곡 | 3 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5715318305) | 2번 모양 |
| 초지 | 1 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3403277115) | 4번 모양 |
| 초지 | 2 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5921531577) | 4번 모양 |
| 초지 | 3 | 판형 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5921531576) | 4번 모양 |
| 시우 | 3 | 유리 | 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/5921531572) | 2번 모양 |
| 상왕십리 | 1-1 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/8212295828) | 사진 없음 |
| 상왕십리 | 2 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3404901181) | 사진 없음 |
| 상왕십리 | 5 | 판형 | 도로(추정) | 1.00m | [위치](https://www.openstreetmap.org/node/3404901180) | 사진 없음 |
| 상왕십리 | 6 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3404901179) | 사진 없음 |
| 신당 | 1 | 개방 | 도로(추정) | 3.50m | [위치](https://www.openstreetmap.org/node/3401297204) | 사진 없음 |
| 신당 | 2 | 판형 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401297206) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-Sindang-station-entrance-02-20181122-090658.jpg) |
| 신당 | 3 | 판형 | 도로(추정) | 0.00m | [위치](https://www.openstreetmap.org/node/3401297207) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-Sindang-station-entrance-03-20181122-090304.jpg) |
| 신당 | 4 | 개방 | 도로(추정) | 5.50m | [위치](https://www.openstreetmap.org/node/3401297205) | 사진 없음 |
| 신당 | 5 | 개방 | 사진과 도로 | 4.00m | [위치](https://www.openstreetmap.org/node/3401297196) | [사진](https://m.blog.naver.com/digmon2001/50188041068) |
| 신당 | 12 | 개방 | 사진과 도로 | 0.00m | [위치](https://www.openstreetmap.org/node/3401297201) | [사진](https://m.blog.naver.com/digmon2001/50188041068) |

## 출입구 둘레의 가로수와 가로등

지하철이 밑으로 지나는 길에도 길과 역 상자 사이에 흙이 1.5 m 넘게 남으면 가로수, 가로등, 신호등, 정류장, 보행자를 놓는다. 흙이 그보다 얇거나 길이 다리 위에 있으면 놓지 않는다. 앞서는 깊이와 상관없이 역 위 큰길을 모두 비워 두었다.

나무와 기둥은 출입구 바닥과 첫 디딤판 앞 1.6~3 m, 길가 승강기 자리를 피한다. 가로수의 위치와 간격(9.1 m)은 실측이 아니라 공용 규칙이다.

너비 10 m 이상의 길에 서는 나무는 높이 7.6~10.4 m, 폭 4.3~5.2 m이다. 사진 속 사람, 버스, 가로등과 견주어 눈으로 어림한 크기다. 다음 역은 출구에서 170 m 안의 나무를 사진에서 본 종류로 바꿨다. 잎 색은 여름을 기준으로 했고, 한 종류가 줄지은 것으로 단순화했다.

| 종류 | 역 |
| --- | --- |
| 메타세쿼이아 | 주엽, 경마공원, 둔촌오륜, 새말 |
| 은행나무 | 구파발, 잠원, 쌍문, 미아사거리, 샛강, 가오리, 삼양사거리 |
| 플라타너스 | 신사, 혜화, 남태령, 정부과천청사, 수리산, 등촌, 신목동 |
| 소나무 | 약수, 수유, 미아 |
| 느티나무 | 여의도, 송산 |

## 출입구 안의 계단

출입구 자리의 지형과 보도, 길은 잘라 내지 않는다. 입구 바닥에 얇은 판 한 장(`src/scene/stairwell.ts`)을 놓고, 판의 셰이더가 시선을 땅 밑으로 이어 계단과 옆벽, 끝의 앞턱, 그 뒤 천장과 아래 참을 찾아 그린다. 어느 쪽에서 보아도 깊이가 맞는다. 에스컬레이터 칸은 같은 계산에 금속 발판과 옆판을 쓴다.

| 값 | 근거 |
| --- | --- |
| 옆벽 색 열두 역(백석, 마두, 불광, 안국, 종로3가, 경복궁, 잠원, 양재, 수서, 일원, 경찰병원, 신사) | 사진에서 눈으로 읽음 |
| 앞턱의 어두운 역명 띠, 천장의 가로 등, 발판의 밝은 미끄럼막이 줄, 양쪽 손잡이 | 백석, 불광, 신사, 안국 사진의 공통 모양 |
| 단 높이 0.155 m, 너비 0.3 m, 서른 단, 참 3.5 m | 추정. 모든 출구가 같다 |
| 나머지 역의 옆벽 색 | 공용 값 |

띠에 역 이름은 없다. 아래 참은 눈에 보이는 모양일 뿐이고, 입구에 들어서면 앞서와 같이 역 안으로 이어진다.

## 출구의 에스컬레이터 머리와 점자 블록

에스컬레이터 칸의 위쪽 끝은 모든 출구가 함께 쓴다(`moving_stairs::street_head`). 끝이 둥글게 돌아가는 손잡이와 쇠 테, 홈이 난 발판, 노란 빗살 줄, 앞이 검고 위에 불이 켜지는 쇠기둥은 사진에서 확인했다(#528, #23705, #1128, #1125, #18999). 9호선과 그 뒤에 지은 역의 문틀 출구는 옆판이 유리이고(#528, #23705, #4661), 나머지는 짙은 강철로 두었다. 강철은 역촌(#1128)과 버티고개(#18999)에서 본 것이며 다른 역은 같은 것으로 본 추정이다. 초록 불이 어느 칸에 켜지는지도 추정이다.

문턱 앞의 노란 띠는 점이 돋은 블록, 길로 이어지는 띠는 줄 블록이다(#1125, #18999). 앞 계단에는 돌 사이의 이음을 넣었다(#528, #4661). 이음의 간격은 추정이다.

서울교통공사 구간의 돌기둥이 선 출구에는 휠체어 그림의 `편의시설 이용안내` 판을 사진에서 보이는 쪽 기둥에 달았다. 출구와 쪽은 `exit-form.json`의 `plate`에 있다(왼쪽 49곳, 오른쪽 45곳. 역촌 2 #1128, 안국 2 #20856, 개롱 4 #1127은 왼쪽, 한성대입구 4 #1178은 오른쪽). 양쪽에 `지하철입구`만 있는 출구(김포공항 1 #28665, 천왕 4 #28415, 영등포시장 4 #28423, 군자 6 #28561)와 사진으로 확인하지 못한 출구에는 달지 않는다. 역촌과 버티고개의 지붕 앞에는 `지하철입구`를 새긴 돌기둥을 세웠다(#1128, #18999).

출구 옆의 노란 모래함(`sand_bin`)은 사당 3번(#20859), 공항철도 역 앞(#24885), 운연 1번(#25828) 사진에서 보았다. 옆에 1.1 m 넘게 빈 출구 가운데 다섯에 하나꼴로 둔 것은 추정이다.

## 출구에서 보도까지의 바닥

사진의 출구는 차도의 턱에서 산울타리나 건물 벽까지 이어진 포장 위에 서 있다(남태령 #20767, 양천향교 #23705, 개롱 #1127, 버티고개 #18999). 앱에는 문 앞에 사다리꼴 포장 한 장만 있고 둘레는 잔디였다. `scene/stations/exit_walk.rs`가 땅에 선 지하 출구마다 바닥을 네모반듯하게 깐다.

- 옆, 앞, 뒤로 14 m 안에 길의 보도가 있으면 거기까지 깔고, 마지막 1.6 m에서 보도 높이로 오른다. 한쪽의 여러 줄 가운데 절반이 넘게 보도를 만날 때만 그쪽을 넓힌다.
- 길이 없는 쪽은 옆 3.8 m, 앞 7.5 m, 뒤 4.8 m에서 화강석 턱으로 끝난다. 절반이 조금 안 되는 출구에는 턱 뒤에 산울타리를 둔다. 이 길이와 어느 출구에 울타리가 있는지는 추정이다.
- 차도, 물, 선로, 다른 출구의 구멍, 이미 만든 광장에는 깔지 않는다. 기운 지붕의 출구에서는 이미 있는 앞마당(`exit_court.rs`) 바로 밑에 깔아 길까지 잇는다. 벽에 붙은 출구, 보도 위에 바로 선 출구도 뺀다.
- 문 앞에서 끝나던 노란 점자 띠를 이 바닥을 따라 보도까지 잇는다(개롱 #1127, 마장 #1125). 꺾이는 자리에는 점형 블록을 둔다.
- 길 옆으로 돌아 나가는 출구에서 띠와 경고 블록, 바닥 옆면 몇 장이 뒤집혀 있어 그려지지 않던 것을 고쳤다(`guide_blocks`).

9호선, 공항철도, 김포골드라인에서 지도에는 있는데 앱에 없던 출구 16곳(디지털미디어시티 7·8·9번, 여의도 2·3번, 마산 2·3·4번, 운양 2·3·4번, 장기 2~6번)을 더했다. 자리는 지도의 점에서 차도와 건물을 피한 가장 가까운 자리이고 옮긴 거리는 위 표에 있다. 장기 2·3·6번은 10 m 안팎 옮겼다. 여의도 3번은 지도의 계단 길을 따랐고, 나머지는 역 쪽으로 내려간다고 추정했다. 지붕은 같은 역의 1번 출구를 따랐다. 앱의 차도와 건물이 보도를 덮어 놓을 자리가 없는 가양 3번, 신논현 2·4번, 신방화 6번은 넣지 않았다.
