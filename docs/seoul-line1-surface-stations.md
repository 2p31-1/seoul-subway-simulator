# 1호선 지상역의 지붕과 역사

경인선 개봉~동인천, 경부선 가산디지털단지~두정, 천안과 장항선 전체 역, 경원선 동두천~도봉과 방학·녹천~회기, 그리고 남영·대방·신길·서동탄의 지상역은 지붕 모양과 선로 위 역사가 서로 다르다. 예전 모델은 모든 역에 가운데 기둥 한 줄, 평평한 지붕, 같은 크기의 육교를 놓았다. 지금은 `src/scene/stations/gyeongin-halls.ts`의 역별 자료로 만든다. 구로·구일·신도림·영등포·금정·광명·보산은 각자의 모델을 쓴다. 창동의 역 위 건물은 준공 뒤 외벽 사진을 찾지 못해 범위·높이(42m)·색이 모두 추정값이다. 연천·전곡 역사는 지도에 외곽 상자만 있어 선로 방향 폭 28~30m를 추정했다.

## 자료의 구분

- **지도에서 옮긴 값**: 선로 위 역사의 앞뒤·좌우 끝. 도시 건물 자료(`public/data/seoul-buildings.bin`, OpenStreetMap)의 외곽선을 정차 중심과 선로 가운데를 기준으로 바꾼 값이다. 같은 건물이 겹치지 않도록 도시 쪽의 해당 건물은 그리지 않는다. 역사 밑의 가장 바깥 측선 위치는 `public/data/seoul-yards.bin`에서 옮겼고, 벽과 기둥은 그 선로에서 2.7m 이상 떨어뜨렸다.
- **사진으로 추정한 값**: 역사 높이와 색, 지붕 모양, 기둥 줄 수, 타일 기둥의 띠. 오류동 본관, 군포·의왕·명학·수원·금천구청·두정에서 외곽선이 승강장을 다 덮지 않는 쪽의 끝도 추정이다.
- **공통 모델**: 지붕의 높이와 단면, 기둥 간격 9.6m, 대합실 바닥 밑면 6.46m, 덮개 있는 계단의 길이 14.4m, 역명판 간격. 실측한 값이 아니다.

아래 표에 없는 역의 기둥 줄 수(역곡·소사·부천·송내·백운·동암·간석·도화·대방)는 같은 구간 사진에서 미루어 정했다.

## 지붕

- **꺾인 지붕**: 기둥 두 줄 위의 가로보 사이는 낮은 박공이고 바깥쪽 날개는 선로를 향해 올라간다.
- **둥근 지붕**: 같은 뼈대에 휜 골판을 얹었다. 주안부터 동인천까지 쓴다.
- **곧은 날개·휜 날개**: 가운데 가로보 하나에서 양쪽 날개가 올라간다. 경부선 역 대부분이 이 모양이다.
- **두 선로를 덮는 지붕**: 승강장 바깥벽에서 벽까지 이어지고 선로 위는 채광판이다. 가능·망월사·도봉·방학은 박공, 덕계·녹양은 둥근 모양이다. 처마 4.95m, 용마루 7.55m는 방학역 사진으로 추정했다.
- **반원 지붕**: 동두천중앙·지행·양주는 네 선로와 두 승강장을 한 지붕이 덮는다. 가운데에 채광창이 있고 어깨부터 난간까지 휜 유리다. 꼭대기 9.7m는 추정값이다.

지붕은 승강장 끝에서 8m 안쪽에서 끝나고, 선로 위 역사 밑에서는 역사의 바닥이 지붕을 대신한다. 전차선은 그 바닥에 매단다.

지붕 밑면은 골이 비탈을 따라 내려가는 접은 강판으로 그린다. 골 간격 0.2m는 추정이다.

## 통과선 쪽의 난간

석수·관악·명학·의왕·직산·두정은 섬식 승강장의 바깥쪽에만 전철이 선다. 바깥쪽에는 안전문이, 통과선 쪽에는 살 난간이 있다([석수](https://commons.wikimedia.org/wiki/File:20230711_%EC%84%9D%EC%88%98%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [관악](https://commons.wikimedia.org/wiki/File:20230712_%EA%B4%80%EC%95%85%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [명학 2026](https://commons.wikimedia.org/wiki/File:20260707_%EB%AA%85%ED%95%99%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [의왕](https://commons.wikimedia.org/wiki/File:1%ED%98%B8%EC%84%A0_uiwang_platform.JPG), [직산](https://m.blog.naver.com/qkrtmdwns0x/222898480757), [두정](https://m.blog.naver.com/qkrtmdwns0x/223861903871)). 의왕 사진은 안전문을 달기 전이라 통과선 쪽이 지금도 난간인지는 미루어 정했다. 금천구청·안양·성균관대·수원·병점·평택·성환은 사진에서 양쪽 모두 안전문이다. 난간 높이 1.1m와 한 짝 2.4m는 추정이다.

직산과 두정은 상대식으로 그리던 것을 섬식 두 개로 바로잡았다. 두 섬 사이의 통과선은 두 줄만 그린다. 두정의 실제 선로는 더 많다.

## 역별 근거

| 역 | 지붕 | 역사 | 사진 |
| --- | --- | --- | --- |
| 100-3 연천 | 두 줄 기둥, 경사 지붕, 채광창 | 선로 위 | [승강장](https://commons.wikimedia.org/wiki/File:Q483790_Yeoncheon_05.jpg) · [역사](https://commons.wikimedia.org/wiki/File:Q483790_Yeoncheon_01.jpg) |
| 100-2 전곡 | 곧은 날개 | 선로 위 | [승강장](https://commons.wikimedia.org/wiki/File:Q483775_Jeongok_02.jpg) · [역사](https://commons.wikimedia.org/wiki/File:Q483775_Jeongok_01.jpg) |
| 100-1 청산 | 벽 쪽 기둥에서 선로로 올라가는 지붕, 유리벽 | 승강장 아래 대합실 | [승강장](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=4111) · [역사](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=4111) |
| 100 소요산 | 벽 쪽 기둥에서 선로로 올라가는 지붕, 유리벽 | 승강장 아래 대합실 | [승강장](https://commons.wikimedia.org/wiki/File:%EC%86%8C%EC%9A%94%EC%82%B0%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5_%EB%B6%81%ED%96%89.png) · [역사](https://commons.wikimedia.org/wiki/File:Korail_Gyeongwon_Line_Soyosan_Station.jpg) |
| 101 동두천 | 휜 날개 | 선로 위 유리벽 역사 | [승강장](https://commons.wikimedia.org/wiki/File:Dgduchst01.jpg) · [다른 사진](https://commons.wikimedia.org/wiki/File:Dgduchst04.jpg) |
| 103 동두천중앙 | 반원 지붕, 어깨는 유리 | 승강장 아래 대합실 | [승강장](https://m.blog.naver.com/qkrtmdwns0x/222704799971) · [역사](https://commons.wikimedia.org/wiki/File:Dongducheonjungang_Station.jpg) |
| 104 지행 | 반원 지붕, 어깨는 유리 | 승강장 아래 대합실 | [승강장](https://commons.wikimedia.org/wiki/File:Jihaeng_Station_Platforms.JPG) · [바깥](https://commons.wikimedia.org/wiki/File:Jihaeng_Station_-_Looking_North.JPG) |
| 105 덕정 | 휜 날개 | 승강장 아래 대합실 | [승강장](https://commons.wikimedia.org/wiki/File:20210626_%EB%8D%95%EC%A0%95%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 106 덕계 | 두 선로를 덮는 둥근 지붕 | 승강장 아래 대합실 | [승강장](https://commons.wikimedia.org/wiki/File:Deokgye_Stn._Platform.jpg) |
| 107 양주 | 반원 지붕, 어깨는 유리 | 승강장 아래 대합실 | [승강장 2023](https://commons.wikimedia.org/wiki/File:20230617_%EC%96%91%EC%A3%BC%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 108 녹양 | 두 선로를 덮는 둥근 지붕 | 승강장 아래 대합실 | [승강장](https://commons.wikimedia.org/wiki/File:Nogyang-pf.jpg) |
| 109 가능 | 두 선로를 덮는 박공 | 승강장 아래 대합실 | [승강장](https://commons.wikimedia.org/wiki/File:109_Ganeung.jpg) |
| 110 의정부 | 곧은 날개 | 선로 위 역사와 백화점 건물 | [광장](https://commons.wikimedia.org/wiki/File:Uijeongbu_Station.JPG) · [승강장](https://commons.wikimedia.org/wiki/File:Q490234_Uijeongbu_A02.JPG) |
| 111 회룡 | 휜 날개 | 북쪽, 선로 위 | [승강장](https://commons.wikimedia.org/wiki/File:Q490254_Hoeryong_A02.JPG) |
| 112 망월사 | 두 선로를 덮는 박공, 타일 벽 | 승강장 아래 대합실 | [승강장](https://commons.wikimedia.org/wiki/File:Mangwolsa_Stn._platform.jpg) |
| 113 도봉산 | 휜 날개 | 기존 육교 유지 | [승강장 2018](https://commons.wikimedia.org/wiki/File:Korail-113-Dobongsan-station-platform-20181122-124704.jpg) · [녹색 보](https://commons.wikimedia.org/wiki/File:Korail-Dobongsan-station-platform.jpg) |
| 114 도봉 | 두 선로를 덮는 박공, 타일 벽 | 승강장 아래 대합실 | [승강장](https://commons.wikimedia.org/wiki/File:%EB%8F%84%EB%B4%89%EC%97%AD_%EB%B0%A9%ED%95%99%EB%B0%A9%EB%A9%B4_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 115 방학 | 두 선로를 덮는 박공, 창 달린 벽 | 승강장 아래 대합실 | [승강장](https://commons.wikimedia.org/wiki/File:Korail-115-Banghak-station-platform-20181126-132324.jpg) · [다른 사진](https://blog.hamatokotan.com/station/kr/banghak/) |
| 116 창동 | 곧은 날개 | 선로 위 상업 건물 | [승강장](https://commons.wikimedia.org/wiki/File:20260710_1%ED%98%B8%EC%84%A0_%EC%B0%BD%EB%8F%99%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) · [공사 중 전경](https://data.si.re.kr/photo/06J03102Dc62000) |
| 117 녹천 | 휜 날개 | 남쪽, 선로 위 | [승강장](https://commons.wikimedia.org/wiki/File:Korail-117-Nokcheon-station-platform-20181126-142406.jpg) |
| 118 월계 | 곧은 날개 | 남쪽, 선로 위 | [승강장](https://commons.wikimedia.org/wiki/File:Korail-118-Wolgye-station-platform-20181126-134020.jpg) |
| 119 광운대 | 곧은 날개 | 기존 육교 유지 | [승강장](https://commons.wikimedia.org/wiki/File:Korail-119-Kwangwoon-university-station-platform-20181122-123400.jpg) |
| 120 석계 | 둥근 지붕, 두 줄 | 기존 육교 유지 | [승강장](https://commons.wikimedia.org/wiki/File:1%EC%84%9D%EA%B3%84%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.JPG) |
| 121 신이문 | 휜 날개 | 선로 위 | [승강장](https://commons.wikimedia.org/wiki/File:Korail-121-Sinimun-station-platform-20180914-094326.jpg) |
| 122 외대앞 | 곧은 날개 | 남쪽, 선로 위 | [승강장](https://commons.wikimedia.org/wiki/File:Hankuk_Univ._of_Foreign_Studies_Stn-Platform.JPG) |
| 123 회기 | 둥근 지붕, 두 줄 | 선로 위 | [승강장](https://commons.wikimedia.org/wiki/File:20260801_1%ED%98%B8%EC%84%A0_%ED%9A%8C%EA%B8%B0%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) · [다른 사진](https://commons.wikimedia.org/wiki/File:Hoegista02.jpg) |
| 134 남영 | 휜 날개 | 승강장 아래 대합실 | [승강장](https://sta.nuttari.net/overseas/korea/gyeongbu/namyeong) |
| 138 신길 | 꺾인 지붕, 기둥 두 줄 | 기존 육교 유지 | [승강장 2023](https://commons.wikimedia.org/wiki/File:20230711_%EC%8B%A0%EA%B8%B8%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 143 개봉 | 꺾인 지붕, 두 줄 | 선로 위 | [승강장 2024](https://commons.wikimedia.org/wiki/File:20240914_%EA%B0%9C%EB%B4%89%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) · [끝쪽](https://blog.hamatokotan.com/station/kr/gaebong/) |
| 144 오류동 | 꺾인 지붕, 두 줄 | 선로 위와 공원 데크 | [데크 아래](https://m.blog.naver.com/qkrtmdwns0x/224374262609) · [항공 2020](https://data.si.re.kr/photo/06G03203Db82000) · [선로 배치](https://data.si.re.kr/photo/06G03204Db32000) |
| 145 온수 | 꺾인 지붕, 두 줄 | 선로 위 | [승강장 2024](https://commons.wikimedia.org/wiki/File:20240608_1%ED%98%B8%EC%84%A0_%EC%98%A8%EC%88%98%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5_2.jpg) |
| 149 중동 | 꺾인 지붕, 두 줄 | 선로 위 | [승강장](https://m.blog.naver.com/qkrtmdwns0x/224376616677) |
| 151 부개 | 꺾인 지붕, 두 줄 | 선로 위, 원형 타일 기둥 | [승강장](https://commons.wikimedia.org/wiki/File:Bugae_Station_%282%29.JPG) |
| 152 부평 | 꺾인 지붕, 채광판 | 선로 위 건물, 계단은 아래로 | [승강장](https://commons.wikimedia.org/wiki/File:Korail-Bupyeong_Station-Platform-2.jpg) |
| 156 주안 | 둥근 지붕, 두 줄 | 선로 위 건물, 계단은 아래로 | [승강장 2025](https://commons.wikimedia.org/wiki/File:20250703_1%ED%98%B8%EC%84%A0_%EC%A3%BC%EC%95%88%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 158 제물포 | 둥근 지붕, 한 줄 | 선로 위 | [승강장](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=4103) |
| 159 도원 | 둥근 지붕, 두 줄 | 선로 위 | [승강장](https://commons.wikimedia.org/wiki/File:%EB%8F%84%EC%9B%90%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 160 동인천 | 둥근 지붕, 채광판 | 승강장 아래 대합실 | [승강장](https://commons.wikimedia.org/wiki/File:Korail_Gyeongin_Line_Dongincheon_Station_Platform_Guro_Direction.JPG) |
| P142 가산디지털단지 | 꺾인 지붕, 두 줄 | 선로 위, 원형 타일 기둥 | [승강장](https://commons.wikimedia.org/wiki/File:Q54328_Gasan_Digital_Complex_A02.JPG) · [지붕 밑](https://blog.hamatokotan.com/station/kr/gasandigitalcomplex/) · [항공 2020](https://data.si.re.kr/photo/06H00205Db50000) |
| P143 독산 | 휜 날개, 네 갈래 강관 기둥 | 선로 위, 원형 타일 기둥 | [승강장 2026](https://commons.wikimedia.org/wiki/File:20261023_%EB%8F%85%EC%82%B0%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) · [대합실 밑](https://sta.nuttari.net/overseas/korea/gyeongbu/doksan) |
| P144 금천구청 | 곧은 날개 | 선로 위 | [승강장 2023](https://commons.wikimedia.org/wiki/File:20230711_%EA%B8%88%EC%B2%9C%EA%B5%AC%EC%B2%AD%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) · [항공](https://data.si.re.kr/photo/07H00301Dc52000%EC%A7%84%ED%99%94) |
| P145 석수 | 곧은 날개 | 남쪽 끝 | [항공 2020](https://data.si.re.kr/photo/06H02503Db62000) |
| P146 관악 | 곧은 날개 | 남쪽 끝 | [승강장 2023](https://commons.wikimedia.org/wiki/File:20230712_%EA%B4%80%EC%95%85%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| P147 안양 | 휜 날개 | 선로 위 유리벽 역사 | [승강장 2023](https://commons.wikimedia.org/wiki/File:20230708_%EC%95%88%EC%96%91%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) · [광장](https://commons.wikimedia.org/wiki/File:Anyang_Station_%281%29.jpg) |
| P148 명학 | 휜 날개 | 북쪽 끝 | [지붕](https://commons.wikimedia.org/wiki/File:Q137202_Myeonghak_A01.jpg) |
| P150 군포 | 휜 날개, 채광판 | 선로 위 | [승강장](https://commons.wikimedia.org/wiki/File:Gunpo_Stn._Platform.jpg) |
| P151 당정 | 휜 날개 | 선로 위 | [승강장](https://www.joongboo.com/news/articleView.html?idxno=1153687) · [3번 출구](https://commons.wikimedia.org/wiki/File:Korail_Dangjeong_station_exit_3.jpg) |
| P152 의왕 | 곧은 날개 | 선로 위 | [승강장](https://commons.wikimedia.org/wiki/File:1%ED%98%B8%EC%84%A0_uiwang_platform.JPG) · [역사](https://commons.wikimedia.org/wiki/File:Q54302_Uiwang_A01.jpg) |
| P153 성균관대 | 휜 날개 | 선로 위, 녹색 기와 | [승강장 2023](https://commons.wikimedia.org/wiki/File:20230712_%EC%84%B1%EA%B7%A0%EA%B4%80%EB%8C%80%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) · [역사](https://commons.wikimedia.org/wiki/File:Korail_Sungkyunkwan_University_Station_building.jpg) |
| P154 화서 | 곧은 날개, 벽돌 담 | 선로 위 | [승강장](https://m.blog.naver.com/sindorimstation/224406498271) · [역사](https://commons.wikimedia.org/wiki/File:Hwaseo_Station_-_Front.JPG) |
| P155 수원 | 휜 날개 | 선로 위 역사 | [승강장 2018](https://commons.wikimedia.org/wiki/File:Korail-P155-Suwon-station-platform-20181127-111254.jpg) · [광장](https://commons.wikimedia.org/wiki/File:SuwonStation.jpg) |
| P156 세류 | 곧은 날개 | 승강장 아래 통로 | [승강장 2019](https://commons.wikimedia.org/wiki/File:Korail-P156-Seryu-station-platform-20191021-150330.jpg) · [통로](https://m.blog.naver.com/jeon704/223850375752) |
| P157 병점 | 휜 날개 | 선로 위 | [승강장 2018](https://commons.wikimedia.org/wiki/File:Korail-P157-Byeongjeom-station-platform-20181127-104600.jpg) · [역사](https://commons.wikimedia.org/wiki/File:Byeongjeomsta.jpg) |
| P158 세마 | 곧은 날개 | 승강장 아래 대합실 | [올라가는 계단](https://m.blog.naver.com/qkrtmdwns0x/222898323209) |
| P159 오산대 | 곧은 날개 | 선로 위 | [승강장](https://m.blog.naver.com/qkrtmdwns0x/222898334402) · [역사](https://m.blog.naver.com/wjdrjsals25/224461636933) |
| P160 오산 | 곧은 날개 | 선로 위 | [대합실](https://m.blog.naver.com/qkrtmdwns0x/222898361360) |
| P161 진위 | 곧은 날개 | 선로 위 | [역사](https://commons.wikimedia.org/wiki/File:Korail_Gyeongbu_Line_Jinwi_Station2.JPG) |
| P162 송탄 | 휜 날개 | 남쪽, 둥근 지붕 | [승강장](https://commons.wikimedia.org/wiki/File:SongtanStationtraintoSeoul.jpg) · [역사](https://commons.wikimedia.org/wiki/File:Songtan_Station_Outside-06a.jpg) |
| P163 서정리 | 곧은 날개 | 북쪽 | [승강장](https://commons.wikimedia.org/wiki/File:Seojeongri_station_metro.jpg) · [선로](https://commons.wikimedia.org/wiki/File:202403_Tracks_at_Seojeong-ri_Station.jpg) · [역사](https://commons.wikimedia.org/wiki/File:Korail_seojeong-ri_station.jpg) |
| P164 평택지제 | 곧은 날개 | 선로 위 | [승강장](https://commons.wikimedia.org/wiki/File:202403_Southbound_Line_1_Platform_of_PyeongtaekJije_Station.jpg) · [동쪽 역사](https://commons.wikimedia.org/wiki/File:202403_Eastern_Station_Building_of_Pyeongtaek-Jije.jpg) |
| P165 평택 | 휜 날개 | 기존 육교 유지 | [승강장](https://commons.wikimedia.org/wiki/File:202403_Platform_1%2C2_of_Pyeongtaek_Station.jpg) |
| P166 성환 | 휜 날개 | 선로 위, 녹색 둥근 지붕 | [승강장 2024](https://commons.wikimedia.org/wiki/File:Seonghwan_Station_Platform_20240720_%281%29.jpg) · [기둥머리](https://m.blog.naver.com/qkrtmdwns0x/222898468690) · [역사](https://commons.wikimedia.org/wiki/File:Seonghwan_Station.jpg) |
| P167 직산 | 휜 날개 | 선로 위 | [승강장](https://commons.wikimedia.org/wiki/File:Jiksan_Stn._platform.jpg) · [역사](https://commons.wikimedia.org/wiki/File:Jiksan_Station.jpg) |
| P168 두정 | 휜 날개 | 남쪽 끝, 둥근 지붕 | [승강장 2020](https://commons.wikimedia.org/wiki/File:%EB%91%90%EC%A0%95%EC%97%AD20200711_191300.jpg) · [선로 2008](https://commons.wikimedia.org/wiki/File:2008-11-08_-_Dujeong_Station_Tracks.JPG) · [역사](https://commons.wikimedia.org/wiki/File:Korail_Dujeong_station.jpg) |
| P169 천안 | 곧은 날개 | 기존 육교 유지 | [승강장 2026](https://commons.wikimedia.org/wiki/File:20260725_%EC%B2%9C%EC%95%88%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| P170 봉명 | 곧은 날개 | 선로 위 | [승강장](https://commons.wikimedia.org/wiki/File:%EB%B4%89%EB%AA%85%EC%97%AD20200529_174640.jpg) · [역사](https://commons.wikimedia.org/wiki/File:Bongmyeong_Station2.jpg) |
| P171 쌍용 | 곧은 날개 | 기존 육교 유지 | [승강장](https://commons.wikimedia.org/wiki/File:%EC%8C%8D%EC%9A%A9%EC%97%AD20200529_194059.jpg) · [역사](https://commons.wikimedia.org/wiki/File:Ssangyong_korea_nazarene_univ_station.jpg) |
| P172 아산 | 두 선로를 덮는 박공, 유리벽 | 승강장 아래 대합실 | [승강장 2021](https://commons.wikimedia.org/wiki/File:20211209_%EC%95%84%EC%82%B0%EC%97%AD_1%ED%98%B8%EC%84%A0_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) · [역사](https://commons.wikimedia.org/wiki/File:AsanSta.jpg) |
| P173 탕정 | 두 선로를 덮는 박공 | 승강장 아래 대합실 | [승강장](https://commons.wikimedia.org/wiki/File:Tangjeong_station_platform_%282%29.jpg) |
| P174 배방 | 휜 날개 | 선로 위, 둥근 지붕 | [승강장](https://commons.wikimedia.org/wiki/File:Baebang_Stn._platform.jpg) · [역사](https://commons.wikimedia.org/wiki/File:Baebang_Station.JPG) |
| P176 온양온천 | 두 선로를 덮는 둥근 지붕, 유리벽 | 승강장 아래 대합실 | [승강장 2009](https://commons.wikimedia.org/wiki/File:2009-09-25_-_Panorama_of_Onyang_Oncheon_Station_Platform.jpg) · [역사](https://commons.wikimedia.org/wiki/File:NewOnyangOncheonSta.jpg) |
| P177 신창 | 곧은 날개 | 기존 육교 유지 | [승강장](https://commons.wikimedia.org/wiki/File:%EC%8B%A0%EC%B0%BD%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.JPG) · [다른 쪽](https://blog.hamatokotan.com/station/kr/sinchang/) |
| P157-1 서동탄 | 곧은 날개 | 기존 육교 유지 | [승강장](https://commons.wikimedia.org/wiki/File:Korail-P157-1-Seodongtan-station-platform-20191021-153142.jpg) · [역사](https://commons.wikimedia.org/wiki/File:2011-04-29_-_Seodongtan_Station.jpg) |

사진에는 안전문이 생기기 전이나 역사를 고치기 전 모습이 섞여 있다. 상점 이름과 광고는 옮기지 않았다.

연천역은 지도에서 1·2번 승강장이 한 섬으로 붙어 있고 사진에도 양쪽에 안전문이 있다. 바깥에 옛 승강장이 하나 더 있어 상대식으로 잘못 읽던 것을 섬식으로 바로잡았다.

## 선로변의 벽

`src/seoul/line1-lineside.ts`는 선로 옆 벽의 위치를 지도 좌표의 꺾은선으로 담는다. `src/scene/line1-lineside.ts`가 이를 양방향 모두 같은 자리에 그린다.

- **지도에서 옮긴 벽**: OpenStreetMap의 `barrier=wall`, `barrier=retaining_wall`, `wall=noise_barrier` 선. 선로에서 12m 안쪽만 쓰고 선로와 겹치는 부분은 뺐다. 높이와 마감은 추정이다.
- **차창 영상에서 읽은 벽**: [금천구청~영등포 오른쪽 창](https://www.youtube.com/watch?v=7IZCumA9B_c). 구로~신도림의 초록 방음벽과 덤불, 신도림~영등포의 골판 벽과 낮은 담, 독산~가산디지털단지의 콘크리트 담과 초록 울타리, 금천구청~독산의 투명 방음벽이다. 시작과 끝은 80m쯤 틀릴 수 있고, 선로에서 떨어진 거리는 가장 바깥 측선에서 5.2m로 정했다.

벽은 노반 높이에 서고 밑동은 비탈 아래까지 내려간다. 도로와 물이 지나는 곳에서는 끊는다.

## 남은 차이

- 급행 통과선과 화물선, 역 앞 광장, 역사 내부는 단순하다.
- 도봉산·천안·광운대·석계·대방·신길·평택·쌍용·신창·서동탄의 역사는 예전 공통 육교다.
- 가산디지털단지~구로의 나란한 고가와 녹색 거더 교량, 금천구청 남쪽의 그림 담장은 아직 없다.
- 역사의 창 배열과 층수는 높이에서 계산한 반복 무늬다.

## 확인

`node --test tests/line1-surface-stations.test.mjs`는 양방향의 모든 대상 역에서 기둥, 계단, 역사가 본선과 급행선의 차량 자리를 막지 않는지, 겹치는 도시 건물이 모두 자료에 있는지 검사한다. `tests/line1-lineside.test.mjs`는 벽이 본선에서 떨어져 있고 양방향에서 같은 자리에 서는지 검사한다.
