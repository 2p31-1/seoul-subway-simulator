# 역별 승강장 재질과 형상 근거

[역별 데이터](../native/metal/src/port/data/station-survey.json)는 계통과 역번호를 함께 사용한다. 같은 노선의 여러 계통에서 같은 승강장을 모델링할 때는 한 번의 관찰을 함께 쓴다. 역번호가 같아도 다른 노선의 승강장은 구별한다. 2호선 성수와 신도림, 경의중앙선 가좌는 계통별로 행을 나눴다. 2호선 당산은 별도 모델을 사용한다.

표의 809행은 806개 노선별 역번호에 위 세 분기역의 계통 구분을 더한 수다. 급행이나 종착역이 다른 계통까지 펼치면 데이터는 1,041행이다.

- 사진·영상 열은 이미지에서 판독한 항목을 나타낸다. 기록 열은 [기존 실사 대조](photo-audit/index.md)의 해당 행과 거기서 가져온 항목을 나타낸다. 사진 파일은 게임에 포함하지 않는다. 영상 링크는 확인한 장면에서 시작한다.
- 기둥 단면은 원형과 각형으로 단순화했고 조명은 사진에서 확인한 대표 방향이나 형태 한 가지를 쓴다. 색상은 사진 조명과 마감의 영향을 받는 근사값이다. 망월사는 2014년 사진을 참고했다. 촬영 이후 개량, 방향별 차이, 정확한 색상과 치수는 확인되지 않았다.
- 천장색은 승강장에서 올려다본 지붕 밑면의 색이다. 바깥에서 보이는 윗면에는 쓰지 않으며, 윗면은 사진으로 확인하지 않은 공용 색이다. 유리와 판을 섞은 검암·운서·광교, 개화의 투명한 곡면 지붕과 건대입구의 어두운 지붕은 한 겹으로 그려 안팎의 색이 같다.
- 자료의 범위는 사진에서 보인 승강장 일부다. 역명판 근접 사진은 주변 벽색, 외부 사진은 처마와 골조 등 보이는 부분만 참고했다. 구조에 따라 기둥·측벽 등이 없거나 별도 모델로 그려지는 역에서는 일부 항목이 표시되지 않을 수 있다.
- [외측 창벽](../native/metal/src/port/data/station-glazing.json)은 아래 표의 사진을 참고해 노선과 역번호 조합 26곳의 창틀·유리·하부 벽을 구분한다. 높이와 간격은 사진으로 추정했으며 반대편을 확인하지 못한 곳은 같은 형태를 적용했다.
- 한남역 지붕은 [2019년 10월 승강장 사진](https://commons.wikimedia.org/wiki/File:Korail-K113-Hannam-station-platform-20191023-095108.jpg), [승강장과 서빙고로 쪽 사진](https://sta.nuttari.net/overseas/korea/gyeongwon/hannam)을 보고 따로 만들었다. 양쪽 외벽에서 선로 쪽으로 올라가는 두 지붕 사이가 하늘로 열려 있고 가로보가 전차선을 받친다. 서빙고로 쪽은 붉은 벽돌 옹벽 위에 창벽이 선다. 높이와 경사는 사진으로 추정했다. 예전 녹색 도장 대신 2019년 이후의 회색 도장을 따른다. 대합실과 고객대기실은 만들지 않았다.
- 용산·이촌·서빙고·한남·응봉·왕십리 경의중앙선 안전문 위의 가는 띠는 각 역 사진에서 확인한 민트색이다. 경춘선은 신내부터 춘천까지 같은 띠를 쓴다. 중앙선 도심~지평, 경의선 문산~수색, 회기~덕소와 서해선 일산~곡산도 같다.
- 경춘선 별내~춘천 역의 지붕은 [역별 단면](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/canopies.ts)으로 나눈다. 갈매와 천마산은 기존 모델을 쓴다. 높이·곡률·부재 간격은 모두 사진 추정이다.
  - 섬마다 따로 선 지붕: [퇴계원](https://commons.wikimedia.org/wiki/File:Toegyewon_Station%2C_Gyeonggi-do_Korea_4.jpg)·[마석](https://commons.wikimedia.org/wiki/File:20240921_%EB%A7%88%EC%84%9D%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg)·[대성리](https://commons.wikimedia.org/wiki/File:Q49973_Daesongri_A03.jpg)·[상천](https://commons.wikimedia.org/wiki/File:%EC%83%81%EC%B2%9C%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.png)·[굴봉산](https://m.blog.naver.com/qkrtmdwns0x/222879416828)·[춘천](https://commons.wikimedia.org/wiki/File:Q49994_Chuncheon_A02.JPG)은 완만한 아치, [청평](https://commons.wikimedia.org/wiki/File:%EC%B2%AD%ED%8F%89%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.png)과 [김유정](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=4120)은 가운데가 높은 경사, [사릉](https://m.blog.naver.com/sykongpocket/221173738332)은 가운데가 낮은 나비꼴이다.
  - 선로 위까지 덮고 가운데가 하늘로 열린 지붕: [별내](https://commons.wikimedia.org/wiki/File:Byeollae-S.JPG)·[금곡](https://commons.wikimedia.org/wiki/File:%EA%B8%88%EA%B3%A1%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg)·[평내호평](https://commons.wikimedia.org/wiki/File:Pyeongnae-Hopyeong_Station_2.JPG)·[가평](https://commons.wikimedia.org/wiki/File:Gapyeong_Station_2.JPG)·[백양리·강촌](https://m.blog.naver.com/cho040705/221764486737). [남춘천](https://m.blog.naver.com/ferrovia/70108691765)은 가운데를 녹색 판과 채광창이 번갈아 막는다. 지붕이 선로 위까지 덮는 역은 전차선을 지붕 골조에 매단다. 평내호평과 가평은 양쪽 지붕의 보가 열린 틈을 건너 이어진다.
  - 중앙선 도심~지평도 같은 방식으로 나눈다. [도심](https://m.blog.naver.com/qkrtmdwns0x/222829115445)은 선로 위까지 덮고 채광창이 이어지며, [팔당](https://commons.wikimedia.org/wiki/File:K128_Paldang_02.jpg)은 반투명 창이 든 아치 트러스, [운길산](https://m.blog.naver.com/qkrtmdwns0x/222829158822)은 기둥에서 뻗은 버팀대가 받치는 나비꼴, [오빈](https://m.blog.naver.com/qkrtmdwns0x/222829308520)은 외벽에서 선로 쪽으로 올라가는 외쪽 지붕이다. [양수](https://commons.wikimedia.org/wiki/File:Platform_of_Yangsu_station.jpg)·[신원](https://m.blog.naver.com/qkrtmdwns0x/222829222377)·[국수](https://m.blog.naver.com/qkrtmdwns0x/222829234060)·[아신](https://m.blog.naver.com/stculture09/221893452970)·[양평](https://m.blog.naver.com/qkrtmdwns0x/222829407923)·[원덕](https://m.blog.naver.com/stculture09/220970737098)·[용문](https://m.blog.naver.com/legodosa23/224024056524)·[지평](https://m.blog.naver.com/gbus909/223840276594)은 완만한 아치다. 도심·팔당·운길산·신원·국수·오빈은 대합실이 승강장 아래에 있고 나머지는 위에 있다.
  - 경의선 문산~곡산. [문산](https://m.blog.naver.com/jihwan090428/222566866217)은 녹색 아치와 두 줄 기둥, [파주](https://commons.wikimedia.org/wiki/File:Paju-pf.jpg)는 낮은 아치, [월롱](https://commons.wikimedia.org/wiki/File:%EC%9B%94%EB%A1%B1%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.png)은 녹색 골조에 반투명 골판이 섞인 평평한 지붕이다. [금촌](https://commons.wikimedia.org/wiki/File:Q59875_Geumchon_A02-b.jpg)은 가운데 두 선로를 반투명 아치가 덮고 바깥에 푸른 루버벽이 선다. [금릉](https://m.blog.naver.com/qkrtmdwns0x/221176102024)은 흰 관이 비스듬히 뻗은 기둥, [운정](https://commons.wikimedia.org/wiki/File:Unjeong-pf.jpg)은 바깥 기둥 줄에서 선로 쪽으로 휘어 오르는 지붕(높이는 이 사진 한 장으로 어림했고, 바깥 날개의 끝은 추정), [야당](https://commons.wikimedia.org/wiki/File:Yadang_Station_20151105_121930.jpg)·[백마](https://m.blog.naver.com/jihwan090428/223714178709)·[곡산](https://commons.wikimedia.org/wiki/File:20260704_%EA%B3%A1%EC%82%B0%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg)은 가운데가 낮은 나비꼴, [탄현](https://m.blog.naver.com/stculture09/220243515731)은 녹색 채광판이 든 트러스, [일산](https://commons.wikimedia.org/wiki/File:K326_Ilsan_Station_Platform_3_and_4.JPG)과 [풍산](https://commons.wikimedia.org/wiki/File:20260704_%ED%92%8D%EC%82%B0%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg)은 아치다. 파주·월롱·금촌은 대합실이 아래에 있다. 일산·풍산·백마·곡산은 서해선 승강장에도 같은 지붕을 쓴다. 백마의 대합실 바로 밑 격자 천장은 만들지 않았다.
  - 대곡~수색과 망우~덕소. [대곡](https://commons.wikimedia.org/wiki/File:20260703_%EA%B2%BD%EC%9D%98%EC%A4%91%EC%95%99%EC%84%A0%2C_%EC%84%9C%ED%95%B4%EC%84%A0_%EB%8C%80%EA%B3%A1%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg)은 두 줄 기둥 위 아치, [능곡](https://m.blog.naver.com/jihwan090428/223719397525)은 반투명 골판이 섞인 나비꼴, [행신](https://m.blog.naver.com/qkrtmdwns0x/222729429885)·[양원](https://m.blog.naver.com/j0508jh/222201676086)은 낮은 나비꼴, [강매](https://commons.wikimedia.org/wiki/File:Gangmae_Station_20150304_163159.jpg)는 두 줄 기둥 위 트러스, [한국항공대](https://commons.wikimedia.org/wiki/File:20260703_%ED%95%9C%EA%B5%AD%ED%95%AD%EA%B3%B5%EB%8C%80%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5_2.jpg)·[망우](https://commons.wikimedia.org/wiki/File:Mangu_subway_station_2.JPG)는 낮은 아치, [도농](https://m.blog.naver.com/qkrtmdwns0x/222837123038)은 녹색 아치다. [수색](https://blog.hamatokotan.com/station/kr/susaek/)은 비스듬한 관 기둥 위에 푸른 채광판이 들고 처마 판이 물결친다. [덕소](https://commons.wikimedia.org/wiki/File:20240921_%EB%8D%95%EC%86%8C%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A52.jpg)는 양쪽이 녹색 반투명판인 나비꼴이다. [구리](https://m.blog.naver.com/jeon704/223694112478)와 [양정](https://m.blog.naver.com/stculture09/221510629496)은 네 선로를 한 아치로 덮으며 구리는 가운데가 채광창이고 양정은 골조 사이가 열려 있다. 한국항공대·구리·양정은 대합실이 아래에 있다. 행신과 덕소 대합실 밑의 다른 천장, 대곡의 서해선 쪽 승강장은 만들지 않았다.
  - [회기](https://commons.wikimedia.org/wiki/File:20260801_%EA%B2%BD%EC%9D%98%EC%A4%91%EC%95%99%EC%84%A0_%ED%9A%8C%EA%B8%B0%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg)는 녹색 아치, [상봉](https://commons.wikimedia.org/wiki/File:Korail-K120-Sangbong-station-platform-2-3-20191023-122538.jpg)은 낮은 아치, [중랑](https://commons.wikimedia.org/wiki/File:20240825_%EC%A4%91%EB%9E%91%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg)은 네 선로를 덮는 아치에 채광창이 있다. 중랑과 상봉은 대합실이 아래에 있다. 세 역과 망우는 경춘선에도 같은 지붕을 쓴다.
  - 지붕 밑면은 사진에서 잰 색보다 밝게 칠한다. 화면에는 자갈과 바닥에서 되비치는 빛이 없어 그대로 쓰면 골조가 보이지 않기 때문이다.
  - 대합실은 사릉·천마산·춘천만 선로 위에 두고 나머지는 아래로 내려가는 계단을 둔다. 승강장의 나가는 곳 화살표와 대합실 계단 사진으로 판단했다. 유리 고객대기실은 사진에서 확인한 역에 두었으며 위치와 개수는 추정이다.
- 의정부경전철 15개 역은 [같은 표준형 역사](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/uline.ts)로 그린다. [동오역 끝](https://commons.wikimedia.org/wiki/File:U_Line_Dongo_Station.JPG)에서 보이는 청록 테두리, 두 선로와 승강장을 함께 덮는 아치, 칸마다 나뉜 푸른 채광창, 양끝 벽을 따랐다. [동오](https://m.blog.naver.com/digmon2001/221029616929)와 [경전철의정부](https://m.blog.naver.com/digmon2001/221029644844)의 나가는 곳 화살표가 아래를 가리키므로 대합실은 아래에 둔다. [회룡](https://m.blog.naver.com/shinjh1501/224344012754)은 승강장 층에 개찰구가 있어 계단을 두지 않았다. 실제 회룡의 넓은 홀은 만들지 않았고 다른 역과 같은 창벽을 쓴다. 차량기지 임시승강장은 채광창 없는 철골 지붕이다. 안전문 머리에는 [흰 판에 앞뒤 역 이름만](https://m.blog.naver.com/digmon2001/221029644844) 쓰고, 역명은 [기둥의 주황색 세로판](https://m.blog.naver.com/qkrtmdwns0x/223414841244)에 단다. 따로 선 역명판은 사진에 없어 뺐다. 옛 사진의 붉은 발매트는 최근 사진에서 [회룡](https://m.blog.naver.com/qkrtmdwns0x/223342461198)에만 남아 있다. 치수는 모두 사진 추정이다. 고가 높이가 6.5 m로 고정되어 있어 아래층은 노란 띠와 흰 벽의 윗부분만 그린다.
- 경의중앙선과 경춘선 지상역 대부분은 [팔당](https://m.blog.naver.com/qkrtmdwns0x/222829148197)처럼 긴 노란 줄 없이 안전문마다 점자블록 한 줄만 둔다. 이촌·서빙고·왕십리·회기·중랑·망우·양원·도농·양정·덕소·평내호평은 긴 줄에 붉은 블록이 섞여 있다. 대곡·행신·한국항공대·구리는 붉은 블록 없이 노란 줄이 이어진다. 용산은 [긴 줄 없이 안전문마다 블록이 두 줄](https://m.blog.naver.com/qkrtmdwns0x/222788634221)이다. [중랑](https://commons.wikimedia.org/wiki/File:20211126_%EC%A4%91%EB%9E%91%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg)·양원·[양정](https://m.blog.naver.com/qkrtmdwns0x/222837126122)·한국항공대는 승강장 안쪽을 따라가는 줄이 없고, [한국항공대](https://m.blog.naver.com/qkrtmdwns0x/223766150862)는 계단에 가까운 문에서 유도블록이 갈라진다. 역마다 안전문 앞 사진으로 나눴다.
- 문 앞 블록에서 안쪽으로 뻗는 유도블록은 계단에 가까운 문 한 곳에만 놓았다. [야당](https://m.blog.naver.com/qkrtmdwns0x/220538872276), [백마](https://m.blog.naver.com/qkrtmdwns0x/223200931762), [강매](https://m.blog.naver.com/qkrtmdwns0x/222669084044), [응봉](https://m.blog.naver.com/qkrtmdwns0x/222639445126), [상봉](https://m.blog.naver.com/qkrtmdwns0x/223670963197), [양원](https://m.blog.naver.com/qkrtmdwns0x/222837119538), [구리](https://m.blog.naver.com/qkrtmdwns0x/223543828478), [오빈](https://m.blog.naver.com/qkrtmdwns0x/222829308520), [남춘천](https://m.blog.naver.com/qkrtmdwns0x/222879460897), [천마산](https://m.blog.naver.com/qkrtmdwns0x/222705493936) 사진에서 읽었다. 승강장 전경에는 대부분의 문에 유도블록이 없다. 어느 문에서 시작해 어디서 꺾이는지는 추정이다. 의정부경전철은 [문 앞 둘째 줄과 유도블록](https://m.blog.naver.com/qkrtmdwns0x/223414882418)이 한 문에만 있고 [나머지 문](https://m.blog.naver.com/qkrtmdwns0x/223413677554)에는 검은 돌만 있어, 문마다 깔던 둘째 줄을 없앴다.
- [원덕](https://m.blog.naver.com/qkrtmdwns0x/222829420816)과 [용문](https://m.blog.naver.com/legodosa23/224024056524) 바닥에는 짙은 판석과 승강장을 가로지르는 금속 이음 덮개를, [강매](https://commons.wikimedia.org/wiki/File:Gangmae_Station_20150304_163159.jpg)에는 이음 덮개를 넣었다. 판석의 간격과 덮개의 자리는 추정이다.
- 백마의 역사 밑 천장은 굵은 보 대신 칸이 작은 얕은 금속 격자로 바꿨다. 격자 간격 0.6 m는 바닥 판석과 견준 추정이다.
- 용산 경의중앙선 천장은 밝은 판을 회색 띠가 격자로 나누고 흰 각기둥이 받친다. 띠 간격은 추정이다. 응봉은 승강장에 기둥이 없다. [하늘색 벽판](https://sta.nuttari.net/overseas/korea/gyeongwon/eungbong)을 포도주색 띠가 마름모로 나누고 띠 사이에 세모꼴 유리창이 나며, 벽판마다 [분홍과 초록 세모](https://m.blog.naver.com/qkrtmdwns0x/222639445126)가 하나씩 붙어 있다. 지붕은 어두운 골판과 투명판을 번갈아 덮었다. 모두 역 사진의 모습이며 벽판과 지붕 띠의 치수는 추정이다.
- 서빙고·한남·응봉 승강장에는 유리 대기실과 음료 자판기를 두었다. 있는 것은 사진으로 확인했고 놓인 자리는 추정이다. 자판기 상표는 옮기지 않았다.
- 갈매·남춘천은 고가 승강장 아래와 바깥벽을 거리 사진대로 만들었다. 남춘천은 회색 외벽 아래로 기둥이 늘어선 두 층이 열려 있고, 갈매는 흰 골판 아래에 밝은 석재 층과 유리 입구가 있다. 기둥 간격과 깊이, 역 이름이 붙은 쪽은 추정이다. 남춘천 앞 흰 아치 육교는 만들지 않았다.
- 이촌·한남 경의중앙선과 의정부경전철은 사진대로 안전문 쪽에만 점자블록을 둔다.
- 우이신설선 13개 역은 같은 마감을 쓴다. 승강장에는 가운데 기둥과 광고판을 두지 않는다. 짙은 회색 안전문 머리와 연두색 띠, 바깥으로 기운 천장 마구리, 투명 유리 난간, 검은 역명판을 [화계](https://commons.wikimedia.org/wiki/File:Hwagye_Platform.jpg), [4.19민주묘지](https://commons.wikimedia.org/wiki/File:April_19th_National_Cemetery_Station_Platform_1.jpg), [삼양사거리](https://m.blog.naver.com/digmon2001/221159942229), [북한산우이](https://m.blog.naver.com/qkrtmdwns0x/221108676706) 사진에서 옮겼다. 천장 높이 3.7m는 안전문에 견준 추정이다.
- 우이신설선 [터널](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/ui-tunnel.ts)은 [전 구간 전면 영상](https://www.youtube.com/watch?v=aDO82uHJgZQ)을 따른다. 북한산우이~화계는 벽기둥이 촘촘한 상자형, 삼양~신설동은 선로마다 따로 뚫은 원형이다. 원형 터널에는 반대편 굴 쪽에 난간 달린 통로가 있고, 솔샘~삼양과 정릉 북쪽에 짧은 상자형 구간이 끼어 있다. 바뀌는 자리는 주행 시간의 비율로 어림했고 지름, 통로 높이, 두 굴의 간격은 추정이다.
- 같은 영상에서 본 [건넘선 방](https://www.youtube.com/watch?v=aDO82uHJgZQ&t=39s)은 벽기둥 없이 넓게 트인 상자로 만들고 건넘선을 놓았다. 솔밭공원 북쪽에는 [벽에서 끝나는 짧은 유치선](https://www.youtube.com/watch?v=aDO82uHJgZQ&t=1329s)이 있다. 바닥은 침목이 드러나지 않는 매끈한 콘크리트이고 벽 등이 둘레를 비춘다. 방의 길이와 건넘선 자리는 주행 시간으로 어림했다.
- 경의중앙선 전철주를 사진에 맞췄다. 도심부터 지평까지와 한국항공대·능곡·일산·운천은 회색 강관 기둥 위로 강관 하나가 선로를 건너고, 그 위의 작은 틀에 급전선이 걸린다([양수](https://commons.wikimedia.org/wiki/File:Platform_of_Yangsu_station.jpg), [팔당](https://commons.wikimedia.org/wiki/File:Paldang_Station_20190320_140604.jpg), [양평](https://commons.wikimedia.org/wiki/File:K135_Yangpyeong_05.jpg), [원덕](https://m.blog.naver.com/stculture09/220970737098), [한국항공대](<https://commons.wikimedia.org/wiki/File:Hwajeon_Station_Platform_(2009).JPG>)). 경의선의 다른 역은 둥근 기둥 위에 트러스를 얹는다([디지털미디어시티](<https://blog.hamatokotan.com/station/kr/digitalmediacity/>), [수색](<https://blog.hamatokotan.com/station/kr/susaek/>)). 두 가닥만 지나는 곳은 선로마다 강관 기둥이 하나씩 선다([국수](https://m.blog.naver.com/qkrtmdwns0x/222829234060), [파주](<https://commons.wikimedia.org/wiki/File:파주역_승강장_(공사중).jpg>), [운천](https://m.blog.naver.com/qkrtmdwns0x/223119797821)). 기둥 굵기 0.32 m, 가로보 0.22 m는 사진 추정이고, 도심과 사진이 없는 사이 구간은 같은 모양으로 보았다(`src/scene/catenary-types.ts`).
- 운천은 선로 한 가닥에 승강장이 하나다. 임진강행 기준 오른쪽에 승강장과 역사가 있고 문산과 임진강 사이에 교행선이 없는 모습을 [사진](https://m.blog.naver.com/qkrtmdwns0x/223119797821)에서 확인해, 문산 쪽 분기부터 임진강 쪽 분기까지 단선으로 잇고 맞은편 승강장을 없앴다. 두 분기기의 자리는 추정이다. 승강장 뒤 난간은 운천이 [유리판](https://commons.wikimedia.org/wiki/File:%ED%8C%8C%EC%A3%BC%EC%9A%B4%EC%B2%9C%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.png), 임진강이 [짙은 갈색 판자](https://m.blog.naver.com/plmokmijn456/224205962043), 도라산 서울 방면이 [위쪽에 문살 무늬를 넣은 검은 철책](https://m.blog.naver.com/mariokart01/224125902375), 디지털미디어시티 문산 방면이 [높은 회색 타공판](https://commons.wikimedia.org/wiki/File:Korail_Gyeongui_Line_Digital_Media_City_Station_Platform_no.4.jpg)이다. 높이와 기둥 간격은 사진으로 어림했다.
- 운천·임진강·도라산은 선로 위 역사를 없앴다. 운천은 [개찰구가 승강장과 같은 높이로 이어지는 모습](https://m.blog.naver.com/qkrtmdwns0x/223119797821)을 보고 역사를 지도 자리(선로에서 12 m)로 옮겨 벽돌벽이 승강장 뒤를 막게 했고, 임진강도 [같은 높이의 문](https://m.blog.naver.com/qkrtmdwns0x/223119792568)으로 드나들어 계단을 뺐다. 도라산은 승강장에 [돌벽과 유리로 둘러싼 내려가는 계단실](https://commons.wikimedia.org/wiki/File:North_bound_%288747492770%29.jpg)이 있어 계단을 아래로 돌렸다. 운천 개찰구 칸의 크기, 임진강 승객이 걸어 나가는 쪽, 도라산 계단의 자리와 깊이는 추정이다.
- 신내와 천마산의 지상 역사는 모형만 있고 장면에 나오지 않던 것을 바로잡았다. 신내 역사 꼭대기 층은 선로 위 통로와 높이가 비슷하지만 둘이 어떻게 이어지는지는 사진에서 확인하지 못했다.
- 경춘선과 경의중앙선의 역 사이 다리 56곳이 풀 덮인 둑으로 그려지던 것을 [교각이 선 고가](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/rail-ground.ts)로 바꿨다. 다리의 양 끝은 OpenStreetMap에서 읽었고, 경춘선은 [전면 영상](https://www.youtube.com/watch?v=xd6NO3G6Lh8)에서 강관 난간 너머로 땅이 낮게 보이는 자리와 견주었다. 교각의 간격과 모양은 다른 고가와 같은 공용 모형이다. 선로가 땅에서 2.4 m 안쪽인 문산~월롱, 양평~용문의 다리와 신답철교는 선로 높이 자료가 맞지 않아 아직 둑으로 남는다.
- 경의중앙선 효창공원앞~가좌 지하 승강장은 회색 머리에 청록 줄을 두른 짙은 안전문, 캡슐형 역명판, 짙은 석재 바닥을 쓴다. [효창공원앞](https://commons.wikimedia.org/wiki/File:Korail-K311-Hyochang-park-station-platform-20191023-073744.jpg), [공덕](https://commons.wikimedia.org/wiki/File:Korail-K312-Gongdeok-station-platform-20191022-190230.jpg), [서강대](https://m.blog.naver.com/qkrtmdwns0x/222609641953), [가좌](https://m.blog.naver.com/qkrtmdwns0x/221328887356) 사진을 봤다. 공덕 벽은 밝고 어두운 판이 번갈아 선다. [디지털미디어시티](https://commons.wikimedia.org/wiki/File:Korail_Gyeongui_Line_Digital_Media_City_Station_Platform_no.4.jpg)와 가좌 지상 승강장의 지붕도 역별 단면으로 나눴다.
- 경의중앙선 왕십리는 승강장 위에만 흰 격자 천장을 달고, 밑동을 돌로 두른 각기둥 한 줄과 한 변 0.6 m인 짙은 돌과 푸른 회색 돌을 [엇갈리게](https://commons.wikimedia.org/wiki/File:Korail-K116-Wangsimni-station-platform-20180914-083716.jpg) 바닥에 둔다. [승강장 사진](https://commons.wikimedia.org/wiki/File:20260719_경의중앙선_왕십리역_승강장.jpg)을 따랐고 격자 간격과 짙은 돌의 자리는 추정이다.
- 경의선 [신촌](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/sinchon.ts)은 역사 건물 아래의 절개지 승강장이다. 흰 타일 벽, 선로 위의 어두운 빈 곳, 승강장 위에만 매단 격자 천장과 양쪽 조명 줄을 [승강장 사진](https://commons.wikimedia.org/wiki/File:Korail-P314-Sinchon-station-platform-20191022-182627.jpg)에서 옮겼다. 높이는 안전문에 견준 추정이다.
- [용산~응봉 강변 선로 옆](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/seoul/noise-w5.ts)은 [2021년 차창 영상](https://www.youtube.com/watch?v=Xh5pBU8MKYw)에서 오른쪽만 확인했다. 덩굴 덮인 벽과 철망, 도로 옹벽, 풀밭을 구간별로 두었다. 거리는 시간으로 어림해 100m쯤 어긋날 수 있다. 왼쪽은 확인하지 못했다.
- [운길산](https://m.blog.naver.com/qkrtmdwns0x/222829158822) 바깥 선로 옆에는 위가 안으로 휜 초록 유리 바람막이를 세웠다. 높이는 [역 정면 사진](https://commons.wikimedia.org/wiki/File:Ungilsan_Station_in_Jungang_Line.jpg)에 견준 추정이다. 경의선 [서울역](https://commons.wikimedia.org/wiki/File:Korail-P313-Seoul-station-platform-20191021-112212.jpg) 승강장 바깥쪽은 갈색 널판 담이다.
- 의정부경전철 고가의 콘크리트 난간벽과 바깥 가로대 세 줄은 [전면 영상](https://www.youtube.com/watch?v=Rzso56A6ehI)을 따른다. 1호선 위를 지나는 회룡과 흥선~의정부중앙은 레일 사이가 7.5m가 되도록 고가를 높였다. 실측이 아니다.
- 경춘선과 중앙선 [역사 건물](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/houses.ts)은 [백양리](https://commons.wikimedia.org/wiki/File:백양리역_건물.jpg)의 금색 쌍아치, [강촌](https://commons.wikimedia.org/wiki/File:Gangchon_station.JPG)의 유리 원통, [양수](https://commons.wikimedia.org/wiki/File:Yangsu_Station_in_Jungang_Line.jpg)의 층진 흰 벽, [팔당](https://commons.wikimedia.org/wiki/File:Korail_Paldang_Station.JPG)의 깊은 처마, [김유정](https://commons.wikimedia.org/wiki/File:%EA%B2%BD%EC%B6%98%EC%84%A0_%EA%B9%80%EC%9C%A0%EC%A0%95%EC%97%AD.JPG)의 한옥, [대성리](https://commons.wikimedia.org/wiki/File:Q49973_Daesongri_A01.jpg)의 흰 아치와 유리벽, [가평](https://commons.wikimedia.org/wiki/File:GapyeongSta.jpg)의 흰 날개 지붕, [용문](https://commons.wikimedia.org/wiki/File:YongmunSta.jpg)의 돌문과 기와지붕, [지평](https://commons.wikimedia.org/wiki/File:Jipyeong_station_20121006_01.jpg)의 비스듬한 유리벽과 벽돌 별관, [춘천](https://commons.wikimedia.org/wiki/File:20231226_%EC%B6%98%EC%B2%9C%EC%97%AD_%EC%A0%84%EA%B2%BD.jpg)의 휜 유리 정면과 초록 박공, [천마산](https://commons.wikimedia.org/wiki/File:%EC%B2%9C%EB%A7%88%EC%82%B0_%EC%97%AD%EC%82%AC.jpg)의 비스듬히 뚫린 외벽, [신내](https://commons.wikimedia.org/wiki/File:Sinnae_Station_20131228_104952.JPG)의 흰 판벽과 짙은 지붕을 따로 만들었다. 용문·춘천·천마산·신내는 건물 자리가 선로와 겹쳐 광장이 있을 법한 쪽으로 옮겨 놓았고 깊이는 추정이다. 위치와 바닥 크기는 OpenStreetMap 건물, 높이는 문과 사람에 견준 추정이다. 김유정역의 광장 쪽 방향은 사진으로 어림했다.
- [파주·월롱·신원·국수·아신·오빈·마석](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/houses-jungang.ts)도 역사 건물을 따로 만들었다. 파주는 짙은 원통과 황토색 차양, 색이 섞인 유리 띠, 월롱은 연푸른 판벽과 [둥근 차양](<https://commons.wikimedia.org/wiki/File:Wollong_Station.JPG>), 선로 쪽 벽의 [푸른 역명판](<https://commons.wikimedia.org/wiki/File:Wollong_Station_2.JPG>), 신원은 [두 겹 평지붕과 발코니 안내판](<https://commons.wikimedia.org/wiki/File:K131_Sinwon_01.jpg>), 국수는 [흰 틀 속 갈색 판벽과 옥색 유리](<https://commons.wikimedia.org/wiki/File:Guksu_Station_in_Jungang_Line.jpg>)와 [선로 쪽의 회색 벽과 물결 처마](https://m.blog.naver.com/qkrtmdwns0x/222829234060), 아신은 [기둥 위의 푸른 유리층](<https://commons.wikimedia.org/wiki/File:Asin_Station.jpg>), 오빈은 [갈색 유리 상자](<https://commons.wikimedia.org/wiki/File:K134_Obin_01.jpg>), 마석은 [살을 두른 유리 원통](<https://commons.wikimedia.org/wiki/File:%EB%A7%88%EC%84%9D%EC%97%AD_%EC%A0%84%EA%B2%BD.JPG>)을 따랐다. 위치와 바닥 크기는 OpenStreetMap 건물이고, 높이와 옆면·깊이, 국수와 월롱을 뺀 네 역의 선로 쪽 벽은 추정이다.
- 광장이나 큰길을 마주 보는 [별내·퇴계원·평내호평·청평·양정·원덕·디지털미디어시티·한국항공대](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/houses-plaza.ts) 역사도 따로 만들었다. 별내는 [길 쪽으로 접혀 내려오는 청록 지붕과 비스듬한 흰 판](<https://commons.wikimedia.org/wiki/File:Byeollae-station.jpg>), 퇴계원은 [위로 벌어지는 기둥이 받친 깊은 차양](<https://commons.wikimedia.org/wiki/File:Toegyewon_Station%2C_Gyeonggi-do_Korea_2.jpg>), 평내호평은 [넓은 계단 위의 창 없는 흰 덩어리](https://blog.hamatokotan.com/station/kr/pyeongnaehopyeong/), 청평은 [새 역사](<https://commons.wikimedia.org/wiki/File:New_Cheongpyeong_Station.JPG>), 양정은 [초록 역명판](<https://commons.wikimedia.org/wiki/File:Yangjeong_Station%2C_Gyeonggi-do.jpg>), 원덕은 [낮은 유리 역사](<https://commons.wikimedia.org/wiki/File:Gare_de_Wondeok.jpg>), 디지털미디어시티는 [6번 출구 쪽](<https://commons.wikimedia.org/wiki/File:Korail-K316-Digital-media-city-station-entrance-6-20191023-090732.jpg>), 한국항공대는 [활처럼 휜 지붕](<https://commons.wikimedia.org/wiki/File:Hwajeon_Station_Gyeongui_Line_%282009%29.JPG>)을 보고 만들었다. 너비와 높이는 문 크기에 견준 추정이고, 지도에 건물 자리가 없거나 선로에 걸친 역은 마을 쪽에 두었다.
- 선로를 덮는 대합실이 있는 [능곡·곡산·백마·풍산·일산·문산](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/houses-ilsan.ts)은 [공용 외벽](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/over-halls.ts) 앞에 정면을 덧댔다. 능곡은 [5층 흰 벽과 양 끝이 뾰족한 역명판, 휜 차양](<https://commons.wikimedia.org/wiki/File:Neunggok_Station_2017.JPG>), 곡산은 [베이지 돌벽 위 초록 유리와 둥근 모서리](https://m.blog.naver.com/ianhan/221177262871), 백마는 [조금 휜 흰 벽과 초록 유리 탑 넷](<https://commons.wikimedia.org/wiki/File:Baengma_Station.JPG>), 풍산은 [한쪽 끝이 들린 긴 갈색 차양과 타원 유리 대합실](<https://commons.wikimedia.org/wiki/File:Korail_Gyeongui_Line_Pungsan_Station.JPG>), 일산은 [계단 위 높은 현관](https://m.blog.naver.com/nakai0090/224500367650), 문산은 [모서리 탑 위의 붉은 고리](<https://commons.wikimedia.org/wiki/File:Munsan_Station.JPG>)다. 어느 쪽이 정면인지는 지도 건물의 치우침과 둘레 건물 수로 정한 추정이다.
- 백마 1번, 문산 1번, 곡산 2번의 [문 앞](../native/metal/src/port/scene/stations/house_mouths.rs)은 출구 사진을 보고 만들었다. 백마는 돌 턱 한 단과 밝은 경사판, 끊긴 유리 차양 사이의 유리 승강기, 문산은 처마 밑으로 물러난 어두운 유리문과 둥근 등 사이의 남색 이름 판, 곡산은 다섯 단 위의 네모난 문간과 모서리의 원기둥, 봉에 매단 이름 판이다. 치수는 문과 계단에 견준 어림이고, 백마 문 무리의 자리와 곡산 문간 안쪽의 깊이는 추정이다.
- 행신 1번과 양수 1번에는 [역사로 오르는 계단](../native/metal/src/port/scene/stations/house_stairs.rs)을 넣었다. 행신은 우물 천장 차양 밑에서 계단과 양옆 에스컬레이터가 오르고, 양수는 역사 왼쪽 끝에서 비스듬한 흰 벽 뒤로 넓은 계단과 에스컬레이터가 유리벽을 따라 오른다. 계단이 놓인 쪽은 사진에서 읽었고 폭, 길이, 높이는 추정이다.
- [행신·탄현·야당·운정·금릉·금촌](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/houses-unjeong.ts)에도 정면을 더했다. 행신은 [베이지 돌벽과 모서리 유리, 지붕 위 역명판](<https://commons.wikimedia.org/wiki/File:Haengsin_Station.jpg>), 탄현은 [은회색 판벽과 지붕 위 유리 상자](<https://commons.wikimedia.org/wiki/File:Tanhyeon_stn.jpg>), 야당은 [흰 벽의 긴 초록 창과 비스듬한 에스컬레이터 지붕](<https://commons.wikimedia.org/wiki/File:Yadang_Station_20151105_122253.jpg>), 운정은 [넓은 계단 위의 흰 활 지붕](<https://commons.wikimedia.org/wiki/File:Unjeong_Station_20151105_121425.jpg>), 금릉은 [사선 계단이 붙은 회색 벽](<https://commons.wikimedia.org/wiki/File:Geumneung_Station_in_2021.jpg>), 금촌은 [위가 좁아지는 흰 판벽과 물결 차양](<https://commons.wikimedia.org/wiki/File:Geumchon_Station.JPG>)이다. 정면이 선 쪽과 크기는 추정이다. 양원 대합실에는 [선로 위의 유리 박공](https://commons.wikimedia.org/wiki/File:Jungang_Line_Yangwon_Station_2.JPG)을 올렸다.
- [망우](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/houses-mangu.ts)는 지도 건물(111×23 m) 자리에 [흰 판벽의 3층 역사와 오른쪽 유리 계단탑](https://data.si.re.kr/photo/04Y01101da8000)을 세웠다. 길이와 폭은 지도 값이고 층 높이와 창 나눔은 사진 추정이다.
- [수색·운천·임진강·도라산·상천](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/houses-north.ts) 역사도 따로 만들었다. 수색은 [긴 판벽 위에 유리 층을 올리고 문산 쪽 끝을 비스듬한 유리로 자른 모양](https://commons.wikimedia.org/wiki/File:Susaek_train_stn.jpg)이고, 운천은 [황토색 벽돌 단층과 회색으로 접힌 처마](https://m.blog.naver.com/qkrtmdwns0x/223119797821)다. 임진강은 [가운데만 위로 벌어진 지붕](https://commons.wikimedia.org/wiki/File:Imjingang_Station_in_2021.jpg)과 [선로 쪽 역명판](https://commons.wikimedia.org/wiki/File:Imjingang_Station_Platform.jpg), 도라산은 [한쪽으로 길게 내려오는 아치 지붕과 살판 위의 역명](https://commons.wikimedia.org/wiki/File:Dorasan_station.jpg), 상천은 [크림색 판벽과 유리 격자 차양](https://m.blog.naver.com/qkrtmdwns0x/222904306597)을 따랐다. 자리는 지도 건물의 중심이고 높이, 깊이, 창 나눔은 사진 추정이다. 운천은 정면 말고는 건물 전체가 나온 사진이 없어 길이와 선로 어느 쪽에 서는지도 추정이다.
- 서울역에서 갈라지는 경의선 열차에서도 디지털미디어시티~문산의 역 정면이 같은 건물로 나온다.
- 고가 아래에 대합실이 있는 [구리·도심·운길산·금곡·굴봉산](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/viaduct-fronts.ts)은 거리 쪽 외벽과 입구를 따로 만들었다. 구리는 [둥근 장식이 달린 회색 판벽과 초록 덮개 보도](<https://commons.wikimedia.org/wiki/File:Guri_Stn._K123.jpg>), 도심은 [아래로 부풀어 나온 판벽과 살창, 유리 승강기, 둥근 기둥](<https://commons.wikimedia.org/wiki/File:DosimSta.jpg>), 운길산은 [초록 유리 아래의 흰 띠벽과 네모 기둥 현관](<https://commons.wikimedia.org/wiki/File:Ungilsan_Station_in_Jungang_Line.jpg>), 금곡은 [흰 기둥 사이 계단과 은색 차양](<https://m.blog.naver.com/qkrtmdwns0x/222902753431>), 굴봉산은 [노란 껍데기와 파란 살창, 갈색 타일 벽, 흰 원반 차양](<https://m.blog.naver.com/qkrtmdwns0x/222879416828>)을 따랐다. 칸 너비, 깊이, 이름이 걸린 쪽은 추정이다. 금곡과 굴봉산은 큰 역명 글자가 나온 사진이 없어 달지 않았다.
- [덕소·강매](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/houses-gates.ts)는 선로 위 대합실로 올라가는 거리 계단을 더했다. 덕소는 [두 겹 은색 지붕과 초록 살창, 옆의 둥근 유리 건물](<https://commons.wikimedia.org/wiki/File:Korail_Deokso_Station_Exit1.jpg>), 강매는 [한쪽이 들린 흰 차양과 비스듬한 기둥](<https://commons.wikimedia.org/wiki/File:Gangmae_Station_20150304_163534.jpg>)이다. 선로 어느 쪽에 서는지와 크기는 추정이다.
- [청량리 지상 승강장](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/cheongnyangni.ts)은 역사 밑에 있다. [굵은 두 색 원기둥과 판 천장, 선로 위의 어두운 상판](<https://m.blog.naver.com/correctgame/224279755597>)을 따랐다. 선로와 나란한 긴 등 두 줄과 [기둥 사이의 짙은 격자 돌](https://commons.wikimedia.org/wiki/File:Korail-K117-Cheongnyangni-station-platform-20191023-103456.jpg)도 넣었다. 상판의 높이와 길이, 그 위 유리 층, 격자가 놓이는 간격은 추정이다.
- 이촌과 서빙고의 기둥은 [은색 통기둥에 파란 띠, 네모난 돌 받침](<https://blog.hamatokotan.com/station/kr/seobinggo/>)이다. 서빙고 승강장 뒤쪽 가장자리는 안전문 대신 난간이다. 야당은 [바닥의 짧은 짙은 줄](<https://commons.wikimedia.org/wiki/File:Yadang_Station_20151105_121930.jpg>)을 넣고, 백마·일산·금촌은 [기둥 아래쪽을 감싼 굵은 판](<https://m.blog.naver.com/qkrtmdwns0x/221176106758>)을 더했다. 지름과 간격은 추정이다.
- [서빙고](<https://m.blog.naver.com/qkrtmdwns0x/222639376720>), [한남](<https://m.blog.naver.com/qkrtmdwns0x/222639386325>), [중랑](<https://m.blog.naver.com/qkrtmdwns0x/222639487950>), [강매](<https://m.blog.naver.com/qkrtmdwns0x/222669084044>), [야당](<https://commons.wikimedia.org/wiki/File:Yadang_Station_%281%29.JPG>), [금촌](<https://m.blog.naver.com/qkrtmdwns0x/221176106758>)의 등은 이어진 띠가 아니라 기둥 양옆에 하나씩 단 흰 투광등이다. [월롱](<https://commons.wikimedia.org/wiki/File:%EC%9B%94%EB%A1%B1%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.png>)은 기둥의 옅은 판 위로 검은 배관이 드러나고, [야당](<https://commons.wikimedia.org/wiki/File:Yadang_Station_%281%29.JPG>)은 기둥 밑에 검은 네모 돌판이 깔려 있다. 두 역과 [파주](<https://commons.wikimedia.org/wiki/File:Paju-pf.jpg>), [곡산](<https://commons.wikimedia.org/wiki/File:20260704_%EA%B3%A1%EC%82%B0%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg>)은 열차가 서지 않는 쪽 난간을 따라 노란 점자 띠가 이어진다. 등의 간격과 크기, 띠와 난간 사이 거리는 사진 추정이다.
- 대피선이 바깥으로 도는 섬식 승강장 가운데 [능곡](<https://m.blog.naver.com/jihwan090428/223719397525>), [국수](<https://m.blog.naver.com/qkrtmdwns0x/222829234060>), [망우](<https://blog.hamatokotan.com/station/kr/mangu/>), [팔당](<https://commons.wikimedia.org/wiki/File:Paldang_Station_20190320_140604.jpg>), [퇴계원](<https://m.blog.naver.com/qkrtmdwns0x/222891253421>)과 운정, 수색은 대피선 쪽에 안전문 대신 스테인리스 난간이 선다. 능곡과 국수는 난간 사이 문 자리에만, 나머지는 난간을 따라 죽 노란 점자블록이 있다. 망우와 능곡의 난간은 [세로살](<https://commons.wikimedia.org/wiki/File:Q59852_Neunggok_A03.JPG>)이다. 난간 한 칸의 길이는 안전문 간격에 맞춘 추정이다. [회기](<https://blog.hamatokotan.com/station/kr/hoegi/>)와 문산의 기둥은 옅은 판이 끝나는 위쪽이 초록 철골이다.
- 구리, 도심, 운길산, 강매, 백마, 탄현, 금촌, 서강대 승강장에는 음료 자판기를, 구리, 행신, 대곡, 지평에는 유리 대기실을 둔다. 승강장 사진에 있는 것을 옮겼고, 승강장 안에서 놓인 자리와 간격은 추정이다. 구리·도심·양정은 기둥이 바깥벽에 붙어 있어 비품도 벽을 등진다. 자판기의 상표는 그리지 않는다. 청량리 승강장 천장에는 양쪽 띠 등 말고도 선로와 직각인 짧은 등을 둘씩 단다. 간격은 추정이다.
- [곡산](<https://m.blog.naver.com/ianhan/221177262871>), [운정](<https://commons.wikimedia.org/wiki/File:Unjeong-pf.jpg>), [청량리](<https://m.blog.naver.com/correctgame/224279755597>), [왕십리](<https://commons.wikimedia.org/wiki/File:Q17184_Wangsimni_A04.JPG>) 승강장에서 올라가는 길은 계단이 아니라 나란한 [에스컬레이터 두 대](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/escalators.ts)다. 운정은 바깥 옆벽이 흰색, 안쪽이 민트색이고 두 대가 두 줄 기둥 사이에 든다. 나머지는 옆판이 짙은 색이다. 대수와 옆판 색은 사진에서 읽었고, 길이와 기울기는 있던 계단 자리에 맞춘 추정이다.
- [응봉](<https://m.blog.naver.com/qkrtmdwns0x/222639445126>), [상봉](<https://blog.hamatokotan.com/station/kr/sangbong/>), [용문](<https://m.blog.naver.com/qkrtmdwns0x/221319492809>), [파주](<https://m.blog.naver.com/qkrtmdwns0x/221176116868>)의 등은 이어진 띠가 아니라 형광등 하나 길이만큼씩 끊긴 줄이다. 길이 1.24 m, 간격 2.3 m는 사진 추정이다. [왕십리](<https://m.blog.naver.com/qkrtmdwns0x/222624363301>)는 네모 기둥에서 승강장 길이 방향을 보는 면에 세로 역명표를 단다.
- 중랑의 바깥벽은 [크림색 판 두 단 위에 미닫이 창 한 줄, 그 위에 큰 창](<https://commons.wikimedia.org/wiki/File:20211126_%EC%A4%91%EB%9E%91%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg>)이고, 창 사이에 [네모난 크림색 기둥](<https://m.blog.naver.com/qkrtmdwns0x/222639487950>)이 선다. 높이는 너비 2.5 m인 역명판에 견준 추정이다. [오빈](<https://commons.wikimedia.org/wiki/File:K134_Obin_03.jpg>)은 지붕 가장자리가 검붉고, [원덕](<https://m.blog.naver.com/stculture09/220970737098>)의 대피선 쪽 난간에는 짙은 투명판이 끼어 있다. 승강장 자판기 앞면에는 불 켜진 진열대 네 단을 그리고, [왕십리](<https://m.blog.naver.com/qkrtmdwns0x/222624363301>)에 세 대, [청량리](<https://m.blog.naver.com/qkrtmdwns0x/222616703552>)에 두 대를 둔다. 병 색의 차례와 놓인 자리는 임의로 정한 것이다.
- 청량리·회기·중랑·망우는 경의중앙선과 경춘선이, 문산은 셔틀이, 의정부경전철은 차량기지행이 같은 승강장을 쓴다. 어느 열차로 가도 기둥, 천장, 바닥 색이 같도록 값을 하나로 맞췄다. 상봉은 승강장이 서로 달라 따로 둔다.
- 망우, 수색, 아신, 원덕의 역사는 지도 위치 그대로 두면 모델의 대피선이나 방음벽과 겹쳐, 바깥 대피선까지 비켜 세웠다. 옮긴 거리는 모델의 선로 간격에 맞춘 값이다. 신원과 아신 방음벽의 초록은 [아신](<https://commons.wikimedia.org/wiki/File:K133_Asin_01.jpg>)과 [신원](<https://m.blog.naver.com/qkrtmdwns0x/222829222377>) 사진에 맞춰 밝혔다.
- [신원·국수·아신](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/refuge-walls.ts)의 문산 방면 승강장 뒤에는 대피선 너머로 초록 방음벽이 선다. 신원과 아신은 두 색 판벽, 국수는 위쪽이 유리로 굽은 낮은 벽이다. 구리는 벽에서 튀어나온 갈색 판기둥과 창을 가로지르는 가새, 양정은 갈색 기둥과 타일 벽, 오빈은 밝은 판기둥과 높은 창이다. 회기는 굵은 원기둥, 망우는 계단 옆만 네모난 판기둥이고, 덕소 지붕은 가운데 띠를 뺀 나머지가 초록 유리다. 높이와 폭은 추정이다.
- 같은 파일에서 여섯 역의 바깥 담도 만든다. [운길산](https://m.blog.naver.com/qkrtmdwns0x/222829158822)은 양쪽에 위가 안으로 굽은 초록 반투명 벽, [양수](https://commons.wikimedia.org/wiki/File:K130_Yangsu_01.jpg)는 가운데가 유리인 초록 판벽, [팔당](https://commons.wikimedia.org/wiki/File:Paldang_Station_20190320_140604.jpg)은 낮은 콘크리트 담 위 풀 비탈과 초록 울타리다. [덕소](https://m.blog.naver.com/qkrtmdwns0x/223080594905)는 용문 방면이 돌결 담, 문산 방면이 측선 뒤의 골판 담이고, [운정](https://commons.wikimedia.org/wiki/File:Unjeong_Station_20151105_121657.jpg)은 돌결 담 위에 회색 판과 투명판, [능곡](https://commons.wikimedia.org/wiki/File:Q59852_Neunggok_A02.JPG)은 초록과 베이지 판 사이에 유리를 끼웠다. 어느 쪽 담인지는 승강장 번호 안내판으로 정했고, 양수와 운정의 반대쪽은 사진이 없어 비워 두었다. 높이와 길이는 사진 추정이다.
- [천마산](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/cheonmasan.ts) 승강장은 흰 판벽에 한쪽이 비스듬한 세로 창이 띄엄띄엄 나고, 평평한 흰 판 천장을 벽에서 뻗은 둥근 관이 받친다. 기둥은 없다. 갈매는 선로 위 한 줄만 유리이고 벽 아래는 회색 화강석이며, 갈매와 금곡 승강장 가운데에는 지붕에 닿지 않는 스테인리스 조명 기둥이 선다. 신내 기둥은 네모난 돌 위에, 청평의 네 관은 저마다 작은 돌 위에 선다. 대성리 바닥에는 어두운 돌띠가 엇갈려 놓였다. 창 간격, 기둥 굵기와 돌띠 간격은 추정이다.
- 역 광장 끝에는 [파란 세로 역명 기둥](<https://commons.wikimedia.org/wiki/File:Byeollae-exit-2.jpg>)을 세웠다. 천마산·청평·양정·한국항공대는 [검은 기둥](<https://commons.wikimedia.org/wiki/File:Cheonmasan_Station_20131130_110919.jpg>)이다. 광장 안에서 선 자리는 추정이다.
- 의정부경전철 역의 양 끝에는 [길로 내려가는 덮개 있는 계단](https://m.blog.naver.com/digmon2001/221029616929)과 [회색 바탕 출구판](https://m.blog.naver.com/digmon2001/221029606080), 주황 기둥을 [더했다](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/uline-street.ts). 회룡의 외벽 띠는 [주황색](https://m.blog.naver.com/storyum2016/224243047069)이다. 지도에 출구 계단이 따로 있는 쪽에는 두지 않았다.
- 강매 지붕은 [기둥에서 양쪽으로 뻗는 굵은 흰 관과 격자 트러스](<https://commons.wikimedia.org/wiki/File:20260704_%EA%B0%95%EB%A7%A4%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg>)로 받쳤다. 탄현 기둥은 [아래 굵은 부분만 회백색](https://m.blog.naver.com/stculture09/220243515731)이고, 퇴계원 기둥 밑에는 [네모난 돌](<https://commons.wikimedia.org/wiki/File:Toegyewon_Station%2C_Gyeonggi-do_Korea_4.jpg>)이 있다. 이촌의 은색 원기둥은 [지름 약 0.6 m](<https://commons.wikimedia.org/wiki/File:Ichon_station_02.JPG>)로 보았다.
- 경의중앙선과 경춘선의 평지역은 레일을 주변 땅과 거의 같은 높이에 둔다. 예전에는 레일 높이 자료가 없는 지상역이 모두 땅보다 6.5 m 높아서, 실제로는 선로를 넘어가는 도로 다리가 선로 밑에 들어가 있었다. [곡산 역 앞](https://m.blog.naver.com/ianhan/221177262871), [일산 승강장 끝](https://m.blog.naver.com/nakai0090/224500367650), [백마 옆 건널목](https://m.blog.naver.com/jihwan090428/223714178709), [탄현 승강장](<https://commons.wikimedia.org/wiki/File:%ED%83%84%ED%98%84%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.JPG>)에서 땅과 선로의 높이가 비슷하다. 문산~강매(금촌 제외), 수색, 디지털미디어시티, 청량리, 회기, 양원, 도농, 덕소, 아신, 양평~지평, 사릉, 천마산, 춘천의 값은 이 사진들과 승강장 위로 난 계단, 64 m 지형 표본으로 정한 **추정**이다. 측량한 레일 높이가 아니다.
- 광운대에서 상봉으로 가는 선로도 중랑천 앞까지는 동네 길과 비슷한 높이로 달린다. [옆 창문 영상](https://www.youtube.com/watch?v=DRWXtPhUCZU)에서 벽돌집 1층과 방음벽 밑동이 창과 나란하고, 중랑천을 건넌 뒤에는 단층집 지붕이 창 아래로 내려간다. 레일 높이 네 점은 이 화면과 64 m 지형 표본으로 정한 추정이다. [선로 옆](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/gwangun-verge.ts)의 관목과 방음벽 뒤 나무 줄, 연두색 전기 설비 건물과 함, 녹색 철망도 같은 영상에서 보고 두었다. 자리는 화면 시각으로 어림했다.
- [풍산](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/pungsan.ts)은 절개지 안에 있다. 승강장 뒤로 걷어 낸 선로 자리가 남아 있고 그 너머에 [두루미와 갈대를 새긴 돌 옹벽](https://m.blog.naver.com/jeon704/224102792288)이 선다. [반대편 승강장 뒤](https://m.blog.naver.com/qkrtmdwns0x/223200926694)에도 옹벽이 이어진다. 옹벽 높이 약 6 m는 지붕 처마에 견준 추정이고, 양 끝이 낮아지는 모양은 지형 자료를 따른 추정이다. 벽은 회백색 블록이고 역사 밑으로도 끊기지 않는다. 새김판의 그림은 비슷하게만 옮겼고 블록 크기와 새김판 간격은 추정이다.
- 대합실이 승강장 위를 덮는 구간은 [따로 만든 천장과 기둥](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/undercroft.ts)을 쓴다. [백마](<https://commons.wikimedia.org/wiki/File:20260704_%EB%B0%B1%EB%A7%88%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg>)는 격자 천장과 가운데 한 줄의 굵은 각기둥, [덕소](<https://commons.wikimedia.org/wiki/File:20240921_%EB%8D%95%EC%86%8C%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg>)는 흰 금속 천장과 푸른 띠를 두른 흰 원기둥, [도농](<https://commons.wikimedia.org/wiki/File:Donong_Station_4.JPG>)은 흰 천장과 타일 각기둥, [곡산](<https://commons.wikimedia.org/wiki/File:Goksan_Station_2.JPG>)은 콘크리트 바닥판과 흰 각기둥이다. 구간 길이와 기둥 간격은 추정이다. [대합실 겉면](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/over-halls.ts)은 [운정](<https://commons.wikimedia.org/wiki/File:Unjeong_Station.jpg>)의 둥근 지붕과 녹색 유리, [야당](<https://commons.wikimedia.org/wiki/File:Yadang_Station_20151105_122253.jpg>)의 흰 벽과 청록 창처럼 역마다 색을 나눴다. 선로를 건너는 부분의 폭과 높이는 공용 모형이다. 대합실 양옆의 거리 쪽 건물은 OpenStreetMap 건물 터를 그대로 따르고, 층수는 [일산](https://commons.wikimedia.org/wiki/File:K326_Ilsan_Station_Platform_3.JPG), [도농](<https://commons.wikimedia.org/wiki/File:Donong_Station_4.JPG>) 같은 사진에서 세거나 추정했다. 창 배치와 출입구 자리는 추정이다.
- 승강장 기둥도 역마다 나눴다. 도심은 가운데가 비어 있고 [굵은 회색 원통이 둘씩 유리벽 앞에 기울어](https://m.blog.naver.com/overroad89/220538585111) 서며, 바깥쪽에 [베이지색 판 천장](https://m.blog.naver.com/qkrtmdwns0x/222829115445)이 내려앉는다. 금곡은 [가는 철기둥 아래에 네모난 스테인리스 덮개](<https://commons.wikimedia.org/wiki/File:%EA%B8%88%EA%B3%A1%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg>)를 씌웠다. 퇴계원은 [돌 받침 위의 두 줄 기둥](<https://commons.wikimedia.org/wiki/File:Toegyewon_Station%2C_Gyeonggi-do_Korea_4.jpg>), 수색은 [곧은 관 둘레로 휜 관이 퍼지는 기둥 묶음](https://blog.hamatokotan.com/station/kr/susaek/) 두 줄, 백마는 [가운데 한 줄](https://m.blog.naver.com/jihwan090428/223714178709), 원덕은 [띠 없는 흰 원기둥](https://m.blog.naver.com/qkrtmdwns0x/222829420816), 지평은 [회백색 원기둥](https://m.blog.naver.com/qkrtmdwns0x/222829451240)이다. 굵기와 간격, 기운 각도는 사진에서 어림한 추정이다. 지평 기둥의 벌어진 밑동은 아직 나타내지 못했다.
- 경춘선 역에서 선로 위를 건너는 구조물은 [별도 모형](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/crossings.ts)이다. 중랑의 둥근 창이 난 유리 지붕과 통로, 망우의 두 줄 창 역사, 천마산의 청록색 통로, 청평 가운데의 큰 지붕, [굴봉산](https://commons.wikimedia.org/wiki/File:%EA%B5%B4%EB%B4%89%EC%82%B0%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.JPG)의 서울 쪽 끝을 덮는 회색 통로를 [상행 운전실 영상](https://www.youtube.com/watch?v=xd6NO3G6Lh8)에서 본 모습으로 나눴다. 놓인 자리와 높이, 길이는 안전문을 기준으로 어림했다.
- 경의중앙선·경춘선에서 승강장 밖으로 갈라진 네 선로 사이는 같은 높이의 자갈 노반으로 잇는다. [대성리](https://blog.hamatokotan.com/station/kr/daeseongri/) 승강장 끝에서 본 모습처럼 가운데에 풀이 난 띠를 둔다.
- 우이신설선 천장은 안전문 쪽에만 긴 등이 두 줄로 이어지고, 그 안쪽에는 짧은 등이 가로로 띄엄띄엄 놓인다([북한산우이](<https://commons.wikimedia.org/wiki/File:Bukhansan_Ui_Station_Platform_1.jpg>), [솔밭공원](<https://commons.wikimedia.org/wiki/File:Solbat_Park_Station_Platform_1.jpg>), [4.19민주묘지](<https://commons.wikimedia.org/wiki/File:April_19th_National_Cemetery_Station_Platform_1.jpg>)). [성신여대입구](https://m.blog.naver.com/qkrtmdwns0x/222719326440)는 안쪽이 네모난 판 등이다. 옆벽에는 [화계](<https://commons.wikimedia.org/wiki/File:Hwagye_Platform.jpg>)처럼 흰 소화전 함을 묻었다. 등 간격과 함의 자리는 추정이고, 사진이 없는 역은 같은 모양을 썼다.
- 우이신설선 계단은 승강장 옆벽에 붙은 회색 화강석 계단이다. 선로 쪽에만 투명 유리 난간이 있고 유리 단면이 옅은 초록으로 보인다. 계단 밑에는 노란 "나가는곳" 기둥과 점자블록을, 앞쪽 벽에는 세로로 긴 노란 안내판을 두었다. [삼양](https://m.blog.naver.com/digmon2001/221159949547), [솔샘](https://m.blog.naver.com/digmon2001/221159466905), [북한산보국문](https://commons.wikimedia.org/wiki/File:Bukhansan_Bogungmun_Station_Platform_1.jpg), [정릉](https://commons.wikimedia.org/wiki/File:Jeongneung_Station_Platform_1.jpg) 사진을 따랐다. 계단이 놓인 거리와 너비, 다른 역에 같은 모양을 쓴 것은 추정이다. 안내판의 출구 번호는 역마다 확인하지 못해 뺐다.
- 우이신설선 [문 앞](https://m.blog.naver.com/qkrtmdwns0x/221108673895)은 돌기 블록 한 줄과 화살표를 그린 노란 띠이고, 가운데에서 유도블록이 나온다. 연두색 표시 줄은 사진에 없어 뺐다.
- 우이신설선 승강장 천장의 짧은 등 사이에는 네모난 환기구를 두었다. 화계와 4.19민주묘지 사진에서 읽었고, 다른 역과 환기구 간격은 추정이다.
- 경춘선 상봉은 두 선로 사이의 [넓은 섬식 승강장](https://commons.wikimedia.org/wiki/File:20260729_%EA%B2%BD%EC%B6%98%EC%84%A0_%EC%83%81%EB%B4%89%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) 한 면이다. 지도에서 두 선로는 승강장 구간에 13~15 m 떨어진다. 휜 지붕과 [아래가 갈색인 두 줄 기둥](https://commons.wikimedia.org/wiki/File:20211106_%EA%B2%BD%EC%B6%98%EC%84%A0_%EC%83%81%EB%B4%89%EC%97%AD.jpg), 대합실로 내려가는 [계단과 에스컬레이터](https://commons.wikimedia.org/wiki/File:20260729_%EC%83%81%EB%B4%89%EC%97%AD_%EA%B2%BD%EC%B6%98%EC%84%A0_%ED%83%80%EB%8A%94%EA%B3%B3_%EC%97%90%EC%8A%A4%EC%BB%AC%EB%A0%88%EC%9D%B4%ED%84%B0_%EB%B0%8F_%EA%B3%84%EB%8B%A8.jpg), 매점과 음료 판매대, 5번 선로 쪽 초록·파랑 방음벽을 [따로 만들었다](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/sangbong.ts). 치수와 시설의 자리는 사진 추정이다.
- 경의중앙선 상봉의 2번 승강장은 뒤쪽 3번 선로까지 이어지는 섬식이라 [양쪽 가장자리에 안전문](<https://commons.wikimedia.org/wiki/File:Korail-K120-Sangbong-station-platform-2-3-20191023-122538.jpg>)이 있다. 1번은 상대식이고 바깥에 [안쪽으로 기운 금속판 담](<https://commons.wikimedia.org/wiki/File:Korail-K120-Sangbong-station-platform-1-20181122-162850.jpg>)이 선다. 3번 선로와 경춘선 섬의 자리는 지도의 선로 중심선에서 쟀고, 승강장 폭과 담 치수는 사진 추정이다. 회기의 역사 다리는 옆 1호선 선로까지 건너도록 넓혔다(기둥 자리는 추정).
- 효창공원앞~가좌 지하 승강장의 점자블록은 문 앞에만 한 줄로 깔린다([효창공원앞](<https://commons.wikimedia.org/wiki/File:Q487828_Hyochang_Park_B02.jpg>), [홍대입구](<https://commons.wikimedia.org/wiki/File:Q54267_Hongik_University_A02.JPG>), [가좌](https://m.blog.naver.com/qkrtmdwns0x/221328887356)). 공덕의 굵은 원기둥에는 [휘어 붙은 청록 역명판](<https://commons.wikimedia.org/wiki/File:Korail-K312-Gongdeok-station-sign-20191022-190054.jpg>)이 있다. 효창공원앞·홍대입구·가좌의 [음료](https://m.blog.naver.com/qkrtmdwns0x/222609636490) [자판기](https://m.blog.naver.com/qkrtmdwns0x/223330340635)는 상표를 빼고 두었으며 놓인 자리와 기둥 지름은 추정이다.
- 경의중앙선 옥수의 바깥벽 쪽에는 [회색 살 머리판을 얹은 유리 대기실과 자판기](https://m.blog.naver.com/qkrtmdwns0x/222639421874), [주황 창틀의 매점](https://www.flickr.com/photos/dadaturtle/19463105914/)이 있다. 매점 사진은 2015년 것이라 지금과 다를 수 있다. 역 중심에서 잰 거리와 크기는 추정이다.
- 의정부경전철의 내려가는 계단은 [바깥벽에 붙고](https://m.blog.naver.com/qkrtmdwns0x/223413670084) 선로 쪽만 [유리 난간과 굵은 손잡이](https://m.blog.naver.com/qkrtmdwns0x/223412527965)로 막는다. 바닥에는 [적갈색 돌 띠](https://m.blog.naver.com/qkrtmdwns0x/223414882418)가 승강장을 가로지르다 [벽 쪽에서 검은 돌](https://m.blog.naver.com/qkrtmdwns0x/224326006151)로 바뀐다. 아래층은 [주황 테두리 안에 창을 낸 흰 판벽](<https://commons.wikimedia.org/wiki/File:U_Line_Saemal_Station.JPG>)이고 처마에서 청록 V자 버팀대가 내려온다. [의정부시청](<https://commons.wikimedia.org/wiki/File:Uijeongbu_City_Hall_Station.JPG>)은 테두리 안이 모두 주황이다. 판벽 높이와 띠 간격은 사진에서 어림했다.
- 흥선에서 의정부시청으로 갈 때 오른쪽에는 [난간보다 높은 숲 비탈](https://www.youtube.com/watch?v=BxtZRlTuhHQ&t=1023s)이 이어진다. 비탈의 너비와 나무 높이는 추정이다. 서빙고에서 한남으로 가는 오른쪽 옹벽 밑은 [덤불](https://www.youtube.com/watch?v=Xh5pBU8MKYw&t=450s)로 덮었다.
- 광운대에서 상봉으로 가는 오른쪽은 [밝은 회색 살판 방음벽](https://www.youtube.com/watch?v=DRWXtPhUCZU&t=189s), [가는 연두 띠](https://www.youtube.com/watch?v=DRWXtPhUCZU&t=210s), [크림색 바탕의 연두 띠](https://www.youtube.com/watch?v=DRWXtPhUCZU&t=231s), [환기구가 달린 초록 가건물](https://www.youtube.com/watch?v=DRWXtPhUCZU&t=249s) 순서다. 서빙고에서 한남으로 가는 오른쪽 덩굴 울타리는 [창 가운데 높이까지 오르고 윗선이 고르지 않다](https://www.youtube.com/watch?v=Xh5pBU8MKYw&t=425s). 한남과 옥수 사이에는 [두 줄 철제 난간](https://www.youtube.com/watch?v=Xh5pBU8MKYw&t=575s)과 [흰 턱 위의 흰 난간](https://www.youtube.com/watch?v=Xh5pBU8MKYw&t=590s)이, 응봉 앞에는 강을 가리는 [큰 나무 줄](https://www.youtube.com/watch?v=Xh5pBU8MKYw&t=755s)이 있다. 시작과 끝은 영상 시각으로 어림했고 높이는 추정이다. 1,150~1,470 m에는 [청록 기둥과 지붕이 옆 선로를 덮은 자리](https://www.youtube.com/watch?v=DRWXtPhUCZU&t=156s)가 있다. 용산에서 이촌으로 가는 오른쪽은 [덤불 비탈과 그 위의 녹색 철망](https://www.youtube.com/watch?v=Xh5pBU8MKYw)으로 만들었다.
- 중랑천을 건너 상봉까지는 [투명 방음벽 바로 뒤에 붉은 기와 단층집, 회색 다세대, 긴 벽돌 연립](https://www.youtube.com/watch?v=DRWXtPhUCZU&t=375s)이 붙어 있다. 지도에는 이 집들이 거의 없어 [따로 두었다](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/sangbong-villas.ts). 종류의 순서는 화면을 따랐고, 자리와 크기는 길과 지도의 건물을 피해 어림했다. 청록 덮개 아래의 [옆 선로](https://www.youtube.com/watch?v=DRWXtPhUCZU&t=159s)도 자갈 위에 놓았다. 용산과 이촌 사이의 비탈은 [덤불이 빈틈없이 덮고 위에 녹색 철망](https://www.youtube.com/watch?v=Xh5pBU8MKYw&t=125s)이 선다.
- 역 정면의 지붕 위 역명은 사진에서 건물 폭과 견준 크기로 다시 맞췄다. 행신과 금촌은 파란 판에 흰 글자, 퇴계원은 옅은 회청색 판에 파란 글자다.
- 경의중앙선과 경춘선 지상역에 매단 파란 역명판은 가로세로가 약 3 대 1이다([한국항공대](https://commons.wikimedia.org/wiki/File:20170721_Gyeongui_Line_Hwajeon_Stn..jpg), [도농](https://commons.wikimedia.org/wiki/File:Donong_Station_20221228_005.jpg), [굴봉산](https://m.blog.naver.com/qkrtmdwns0x/222879416828)). 역 번호가 흰 테두리 원인 판과 초록 원인 판이 섞여 있어 [역마다 사진대로 나눴다](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/line-plaques.ts). 용산, 광운대, 상봉, 구리, 풍산, 문산, 운천은 읽을 만한 사진이 없어 초록 원으로 두었다. 크기 2.4 × 0.8 m는 사진 추정이다.
- 이 노선들의 안전문은 [유리를 허리 높이 회색 가로대로 나누고 검은 테를 둘렀다](https://commons.wikimedia.org/wiki/File:Korail-K115-Eungbong-station-platform-20191023-100414.jpg). 비상문에는 붉은 막대, 문짝 아래에는 노란 주의 띠가 있다. [회기](https://blog.hamatokotan.com/station/kr/hoegi/)와 [상봉 경춘선 승강장](https://commons.wikimedia.org/wiki/File:20260729_%EA%B2%BD%EC%B6%98%EC%84%A0_%EC%83%81%EB%B4%89%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg)은 나뉘지 않은 유리라 그대로 두었다. 용산, 왕십리, 중랑, 상봉 경의중앙선 승강장은 분명한 사진이 없어 바꾸지 않았다.
- 대곡의 기둥은 [돌판을 두 단으로 두른 원기둥](https://commons.wikimedia.org/wiki/File:Korail-K322-Daegok-station-platform-20191021-101626.jpg)이고, 곡산은 [흰 판을 두른 기둥 둘 사이로 에스컬레이터 두 대](https://m.blog.naver.com/ianhan/221177262871)가 오른다. 백마의 노란 블록 안쪽에는 [짙은 돌띠](https://commons.wikimedia.org/wiki/File:20260704_%EB%B0%B1%EB%A7%88%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg)를 깔았다. 띠의 간격은 어림값이다.
- 우이신설선 승강장 바닥은 [등이 비치는 연마 화강석](https://m.blog.naver.com/qkrtmdwns0x/221108657750)으로 바꿨다.
- 우이신설선 승강장의 벽은 [어두운 줄눈으로 나뉜 가로로 긴 광택 판](https://commons.wikimedia.org/wiki/File:Hwagye_Platform.jpg)이고 천장은 벽만큼 밝다. 매단 안내판은 번호 칸이 없는 얇은 검은 판이며, 화살표가 [안전문 쪽](https://commons.wikimedia.org/wiki/File:April_19th_National_Cemetery_Station_Platform_1.jpg)을 가리킨다. 판 크기는 사진 추정이다.
- 이촌을 떠나면 [어린 나무와 풀 뒤로 덩굴 덮인 옹벽](https://www.youtube.com/watch?v=Xh5pBU8MKYw&t=225s)이 물러나 있고, 한강교회를 지나면 [회색 돌을 막쌓기한 비탈](https://www.youtube.com/watch?v=Xh5pBU8MKYw&t=260s)이 나온다. 옥수를 떠난 뒤에는 [풀밭 너머 버드나무 줄](https://www.youtube.com/watch?v=Xh5pBU8MKYw&t=730s)이 강을 가린다. 거리는 주행 시간으로 나눈 추정이다.
- 의정부경전철은 새말~동오 [왼쪽의 키 큰 나무 줄](https://www.youtube.com/watch?v=Rzso56A6ehI&t=498s)과 곤제~효자 [왼쪽의 숲](https://www.youtube.com/watch?v=Rzso56A6ehI&t=273s)을 심었다. 의정부시청을 지나 [오른쪽에 선 검은 유리 건물 두 채](https://www.youtube.com/watch?v=Rzso56A6ehI&t=846s)는 지도에 없어 [따로 두었다](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/uline-towers.ts). 자리와 높이는 화면에서 어림했다.
- 의정부경전철 차량기지로 들어가는 길의 오른쪽 마당에는 [안내궤도 세 가닥](https://www.youtube.com/watch?v=BxtZRlTuhHQ)을 놓았다. 가닥 수는 영상에서 셌고 간격과 길이는 추정이다.
- 용산~이촌과 서빙고~한남 선로변의 덤불과 울타리는 [오른쪽 창문 영상](https://www.youtube.com/watch?v=Xh5pBU8MKYw)을 따라 채웠다. 거리는 주행 시간으로 어림했다.
- 경춘선 남춘천~청량리의 방음벽, 난간, 울타리는 [청량리행 전면 영상](https://www.youtube.com/watch?v=xd6NO3G6Lh8)을 3초마다 읽어 [구간별로](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/seoul/noise-w3.ts) 놓았다. 백양리 강변의 물결무늬 흰 난간과 고가의 강관 난간도 여기서 나왔다. [트러스 다리](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/gyeongchun-spans.ts)는 [강촌](https://www.youtube.com/watch?v=xd6NO3G6Lh8&t=587s), [북한강](https://www.youtube.com/watch?v=xd6NO3G6Lh8&t=910s), [청평 남쪽](https://www.youtube.com/watch?v=xd6NO3G6Lh8&t=1429s), [대성리 남쪽](https://www.youtube.com/watch?v=xd6NO3G6Lh8&t=1587s) 네 곳이다. 자리는 터널 갱구와 승강장 끝에 맞춘 어림이고 높이와 칸 수는 화면에서 읽은 추정이다.
- 경의중앙선 청량리~중랑은 경춘선 열차와 같은 선로를 달리므로 같은 영상에서 읽은 벽을 [함께 쓴다](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/seoul/noise-w5.ts). 중랑을 지나 두 선로가 갈라진 뒤에는 경의중앙선 옆에 서는 남쪽 벽만 옮겼다. 상봉 앞 북쪽의 초록·파랑 띠 벽은 다른 선로 너머에 있어 이 노선에는 그리지 않는다.
- 경의중앙선 양원의 망우 쪽 어귀 양쪽 방음벽은 [역 서쪽에서 찍은 사진](https://commons.wikimedia.org/wiki/File:Jungang_Line_Yangwon_Station_1.JPG)을 따랐다. 길 쪽은 안으로 기운 황갈색 판과 초록 판, 건너편은 덩굴이 덮은 벽이다. 역에서 뻗는 길이는 추정이다.
- 차량기지임시승강장과 고가 사이는 난간 없는 [기지 평지](https://www.youtube.com/watch?v=BxtZRlTuhHQ&t=39s)다. 왼쪽은 초록 철망과 소나무 줄, 오른쪽은 흰 세로 살 울타리와 [조명탑](https://www.youtube.com/watch?v=BxtZRlTuhHQ&t=70s)이다. 구간 거리는 주행 시간으로 나눈 추정이다.
- 경의중앙선과 경춘선 지상 승강장의 안전문 상단에는 판을 덧대지 않고 역 이름을 바로 인쇄했다([구리](https://m.blog.naver.com/qkrtmdwns0x/223543828478), [대곡](https://m.blog.naver.com/jihwan090428/223719397525), [금곡](https://m.blog.naver.com/qkrtmdwns0x/222902753431), [김유정](https://m.blog.naver.com/qkrtmdwns0x/222879453554)). 화살표는 다음 역 이름의 바깥쪽에 있고, 지나온 역은 흐린 글씨다. 글자 크기는 사진 추정이다.
- 역 앞 광장은 [백마](https://commons.wikimedia.org/wiki/File:Baengma_Station.JPG)가 붉은 벽돌에 회녹색 띠, [마석](https://commons.wikimedia.org/wiki/File:%EB%A7%88%EC%84%9D%EC%97%AD_%EC%A0%84%EA%B2%BD.JPG)이 회갈색 바닥에 붉은 띠다. 띠 간격은 추정이다.
- 경의중앙선과 경춘선의 문 앞 바닥은 네 가지다(사진 추정). 문 앞에만 노란 판을 둔 역([문산](https://m.blog.naver.com/qkrtmdwns0x/223119806621), [금촌](https://m.blog.naver.com/qkrtmdwns0x/221176106758), [백양리](https://m.blog.naver.com/qkrtmdwns0x/222879423214)), 노란 띠에서 문 앞만 분홍인 역([망우](https://m.blog.naver.com/qkrtmdwns0x/223068889598)), 그 뒤에 노란 판을 한 줄 더 댄 역([양원](https://m.blog.naver.com/qkrtmdwns0x/222837119538), [도농](https://m.blog.naver.com/qkrtmdwns0x/222837123038), [중랑](https://m.blog.naver.com/qkrtmdwns0x/222639487950)), 띠와 문 앞이 모두 노란 역([옥수](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=4099), [디지털미디어시티](https://commons.wikimedia.org/wiki/File:Korail-K316-Digital-media-city-station-platform-20191023-084934.jpg))으로 나눴다.
- 기둥의 파란 세로 역명판은 [파주](https://m.blog.naver.com/qkrtmdwns0x/221176116868), [덕소](https://m.blog.naver.com/qkrtmdwns0x/223080594905), [김유정](https://m.blog.naver.com/qkrtmdwns0x/222879453554), [신내](https://m.blog.naver.com/pigpig8235/223995543395), [청평](https://m.blog.naver.com/qkrtmdwns0x/222904294632) 사진을 따라 폭 0.33 m, 길이 1.1 m로 두었다. 치수는 안전문 높이에 견준 사진 추정이다. 판은 선로 쪽을 보지만 [문산](https://m.blog.naver.com/jihwan090428/222566866217)과 서빙고, 디지털미디어시티에서는 승강장 길이 방향을 본다. 대피선이 있는 섬에서는 매단 역명판이 양쪽 가장자리 위에 하나씩 걸린다([월롱](https://commons.wikimedia.org/wiki/File:Wollong_Station_3.JPG), [망우](https://blog.hamatokotan.com/station/kr/mangu/)).
- 승강장 자판기는 사진에 나온 역에만 둔다. 회색과 크림색 기계([일산](<https://m.blog.naver.com/qkrtmdwns0x/223198751278>), [도농](<https://m.blog.naver.com/qkrtmdwns0x/222837123038>) 등)와 경춘선의 붉은 판매대([가평](<https://m.blog.naver.com/qkrtmdwns0x/222904320625>), [강촌](<https://m.blog.naver.com/qkrtmdwns0x/222879431227>) 등) 두 가지에, [청평](https://m.blog.naver.com/qkrtmdwns0x/222904294632)처럼 짙은 회색 틀 끝에 주황 띠를 댄 것을 더해 공용 모델은 세 가지다. 놓인 자리는 추정이다.
- [일산](https://commons.wikimedia.org/wiki/File:K326_Ilsan_Station_Platform_3_and_4.JPG), [용문](https://m.blog.naver.com/legodosa23/224024056524), [춘천](https://commons.wikimedia.org/wiki/File:Q49994_Chuncheon_A02.JPG)도 상대식이 아니라 섬식 한 면이고, [양평](https://commons.wikimedia.org/wiki/File:K135_Yangpyeong_05.jpg)은 통과선 양쪽에 섬식이 한 면씩 있다. 지도의 두 선로 간격도 이와 맞는다.
- 대피선이 있는 경의중앙선·경춘선 역(문산, 파주, 월롱, 금촌, 운정, 백마, 능곡, 수색, 망우, 도농, 덕소, 팔당, 운길산, 양수, 신원, 국수, 아신, 원덕, 퇴계원, 사릉, 평내호평, 마석, 대성리, 청평, 가평, 강촌, 김유정)은 섬식 두 면 사이의 본선 두 줄에 열차가 선다. 안전문은 [2번과 3번](https://m.blog.naver.com/qkrtmdwns0x/222829222377)에 [마주 보고](https://m.blog.naver.com/qkrtmdwns0x/222829298784) 있고, 1번과 4번 대피선은 [바깥쪽](https://m.blog.naver.com/sykongpocket/221173738332)으로 돈다. [운전실 화면](https://www.youtube.com/watch?v=xd6NO3G6Lh8)과 지도의 본선 간격 3~6 m도 같다. 표지 사진이 없는 쪽의 번호는 추정이다.
- [회기](https://commons.wikimedia.org/wiki/File:20260801_%EA%B2%BD%EC%9D%98%EC%A4%91%EC%95%99%EC%84%A0_%ED%9A%8C%EA%B8%B0%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg)는 두 방향이 섬식 한 면을 함께 쓰고, 1호선 섬이 바로 옆에 있다. 지도에서 1호선 선로는 용문 방면 선로의 왼쪽 4.7 m와 18.5 m에 있다. [능곡](https://commons.wikimedia.org/wiki/File:Q59852_Neunggok_A03.JPG)은 섬식 네 면이고 2번과 7번 선로가 35 m 떨어진다. [가운데 두 면](https://commons.wikimedia.org/wiki/File:Q59852_Neunggok_A04.JPG)에는 안전문이 없다. 이웃 승강장의 지붕과 기둥 치수는 [사진 추정](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/neighbour.ts)이다.
- 경의중앙선 [청량리](https://m.blog.naver.com/qkrtmdwns0x/222616703552)는 상대식이고 섬식은 1호선이다. 서울역 지선의 [가좌](https://m.blog.naver.com/qkrtmdwns0x/221328887356)는 1·2번 섬식 한 면이며, 행신과 강매의 서울역 방면은 안쪽 2번에 선다. [한국항공대](https://commons.wikimedia.org/wiki/File:20260703_%ED%95%9C%EA%B5%AD%ED%95%AD%EA%B3%B5%EB%8C%80%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5_2.jpg)와 [디지털미디어시티](https://commons.wikimedia.org/wiki/File:Korail_Gyeongui_Line_Digital_Media_City_Station_Platform_no.4.jpg)의 용산 방면은 3번, 문산 방면은 4번이다. 두 역은 [2·3번이 섬식 한 면](https://commons.wikimedia.org/wiki/File:20260703_%ED%95%9C%EA%B5%AD%ED%95%AD%EA%B3%B5%EB%8C%80%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5_2.jpg)이고, 지도에서 1·2번 선로는 3번 선로의 왼쪽 11~16 m에 있다. 서울역 지선은 1·2번 선로를 쓴다. [지평](https://m.blog.naver.com/qkrtmdwns0x/222829451240)은 3·4번 섬식 한 면에서 되돌아가고, 두 선로 건너에 다른 섬이 있다. 선로 간격은 지도, 건너편 승강장의 폭과 지붕은 사진 추정이다.
- 대합실이 승강장 아래에 있는 경의중앙선·경춘선 역의 계단은 승강장 바닥판과 노반을 뚫고 내려간다.

| 계통 | 번호 | 역 | 사진·영상 | 기록 |
|---|---|---|---|---|
| K1·K1S | 100-3 | 연천 | [골조·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Q483790_Yeoncheon_05.jpg) | — |
| K1·K1S | 100-2 | 전곡 | [골조·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Q483775_Jeongok_02.jpg) | — |
| K1·K1S | 100-1 | 청산 | [골조·바닥·조명·단면·기둥색·벽](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_cd=M020204&board_seq=4111&q_naGubunALL=all) | — |
| K1·K1S | 100 | 소요산 | [기둥 하단·골조·바닥·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:소요산역_승강장_북행.png) | — |
| K1·K1S | 101 | 동두천 | [골조·처마·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Dongducheon_Station_Platform.jpg) | — |
| K1·K1S | 102 | 보산 | [골조·사재·바닥·단면·기둥색](https://www.youtube.com/watch?v=qFa0jgVU304&t=0s) · [끝벽](https://commons.wikimedia.org/wiki/File:Bosan_train_station_north.jpg) | — |
| K1·K1S | 103 | 동두천중앙 | [골조·사재·바닥·단면·기둥색](https://www.youtube.com/watch?v=HIdI9N5trXo&t=147s) | — |
| K1·K1S | 104 | 지행 | [골조·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Jihaeng_Station_Platforms.JPG) | — |
| K1·K1S | 105 | 덕정 | [골조·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20210626_덕정역_승강장.jpg) | — |
| K1·K1S | 106 | 덕계 | [골조·천장·바닥](https://commons.wikimedia.org/wiki/File:Deokgye-pf.png) | — |
| K1·K1S | 107 | 양주 | [골조·바닥](https://commons.wikimedia.org/wiki/File:20230617_양주역_승강장.jpg) | [격자](photo-audit/k1.md#L56) |
| K1·K1S | 108 | 녹양 | [기둥 하단·골조·바닥·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:Nogyang-pf.jpg) | — |
| K1·K1S | 109 | 가능 | [골조·루버](https://commons.wikimedia.org/wiki/File:109_Ganeung.jpg) | — |
| K1·K1S·K1D | 110 | 의정부 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Q490234_Uijeongbu_A02.JPG) | — |
| K1·K1S·K1D | 111 | 회룡 | [띠·기둥 하단·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Q490254_Hoeryong_A02.JPG) | — |
| K1·K1S·K1D | 112 | 망월사 | [기둥 하단·골조·바닥·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:Mangwolsa_Stn._platform.jpg) | — |
| K1·K1S·K1D | 113 | 도봉산 | [기둥 하단·골조·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Korail-113-Dobongsan-station-platform-20181122-124704.jpg) | — |
| K1·K1S·K1D | 114 | 도봉 | [기둥 하단·바닥·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:도봉역_방학방면_승강장.jpg) | — |
| K1·K1S·K1D | 115 | 방학 | [띠·기둥 하단·골조·바닥·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:Korail-115-Banghak-station-platform-20181126-132324.jpg) | — |
| K1·K1S·K1D | 116 | 창동 | [기둥 하단·골조·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260710_1호선_창동역_승강장.jpg) | [사재](photo-audit/k1.md#L70) |
| K1·K1S·K1D | 117 | 녹천 | [띠·기둥 하단·골조·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Korail-117-Nokcheon-station-platform-20181126-141730.jpg) | — |
| K1·K1S·K1D | 118 | 월계 | [기둥 하단·골조·처마·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Korail-118-Wolgye-station-platform-20181126-134020.jpg) | — |
| K1·K1S·K1D | 119 | 광운대 | [기둥 하단·골조·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Korail-119-Kwangwoon-university-station-platform-20181122-123400.jpg) | — |
| K1·K1S·K1D | 120 | 석계 | [띠·골조·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:1석계역_승강장.JPG) | — |
| K1·K1S·K1D | 121 | 신이문 | [띠·기둥 하단·골조·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Korail-121-Sinimun-station-platform-20180914-094326.jpg) | — |
| K1·K1S·K1D | 122 | 외대앞 | [띠·기둥 하단·골조·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Korail-122-Hankuk-university-of-foreign-studies-station-platform-20180914-085450.jpg) | — |
| K1·K1S·K1D | 123 | 회기 | [기둥 하단·골조·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260801_1호선_회기역_승강장.jpg) | — |
| K1·K1S·K1D | 124 | 청량리 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Seoul-metro-124-Cheongnyangni-station-platform-20191023-110350.jpg) | — |
| K1·K1S·K1D | 125 | 제기동 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Q490277_Jegi-dong_A02.jpg) | — |
| K1·K1S·K1D | 126 | 신설동 | [천장·바닥·조명·격자](https://commons.wikimedia.org/wiki/File:20210420_신설동역_1호선_승강장.jpg) | — |
| K1·K1S·K1D | 127 | 동묘앞 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:127_Dongmyo_Turnstile_and_Platform_for_Guro.JPG) | 통로의 가로 등과 문 위의 이어진 등(26769, 26574, 28530, 40157) |
| K1·K1S·K1D | 128 | 동대문 | [천장·바닥·조명·루버·벽](https://commons.wikimedia.org/wiki/File:20210606_1호선_동대문역_승강장.jpg) | — |
| K1·K1S·K1D | 129 | 종로5가 | [기둥 하단·천장·바닥·조명·루버·단면·기둥색](https://commons.wikimedia.org/wiki/File:20211016_종로5가역_승강장.jpg) | — |
| K1·K1S·K1D | 130 | 종로3가 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20240719_1호선_종로3가역_승강장.jpg) | — |
| K1·K1S·K1D | 131 | 종각 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20240413_종각역_승강장.jpg) | — |
| K1·K1S·K1D | 132 | 시청 | [바닥·조명·벽](https://commons.wikimedia.org/wiki/File:132cityhall.jpg) | 흰 천장 쪽 통로의 가로 등과 문 위의 이어진 등(26688, 24527, 28633, 27983) |
| K1·K1S·K1D | 133 | 서울역 | [천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260718_1호선_서울역_섬식_승강장.jpg) | — |
| K1·K1S·K1D | 134 | 남영 | [띠·골조·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Q137143_Namyeong_A01.JPG) | — |
| K1·K1S·K1D | 135 | 용산 | [기둥 하단·천장·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20250815_1호선_용산역_승강장.jpg) | — |
| K1·K1S·K1D | 136 | 노량진 | [골조·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20250815_1호선_노량진역_승강장.jpg) | — |
| K1·K1S·K1D | 137 | 대방 | [골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20250517_1호선_대방역_승강장.jpg) | — |
| K1·K1S·K1D | 138 | 신길 | [기둥 하단·골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20230711_신길역_승강장.jpg) | — |
| K1·K1S·K1D·K1G | 139 | 영등포 | [골조·처마·바닥](https://commons.wikimedia.org/wiki/File:202403_L1_Platforms_at_Yeongdeungpo_Station.jpg) | — |
| K1·K1S·K1D·K1G | 140 | 신도림 | [골조·사재·바닥](https://commons.wikimedia.org/wiki/File:20260815_1호선_신도림역_승강장.jpg) | — |
| K1·K1S·K1D·K1G | 141 | 구로 | [기둥 하단·골조·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:141_Guro_Platform_4_and_5.JPG) | — |
| K1 | 142 | 구일 | [골조·처마·바닥·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:Korail_guil_station_platform_1st_floor.jpg) | — |
| K1 | 143 | 개봉 | [띠·골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20240914_개봉역_승강장.jpg) | — |
| K1 | 144 | 오류동 | [바닥·조명](https://commons.wikimedia.org/wiki/File:144oryudong.jpg) | — |
| K1 | 145 | 온수 | [띠·골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20240608_1호선_온수역_승강장.jpg) | — |
| K1 | 146 | 역곡 | [골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Yeokgok_Station_in_2016.JPG) | — |
| K1 | 147 | 소사 | [띠·기둥 하단·골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260703_1호선_소사역_승강장.jpg) | — |
| K1 | 148 | 부천 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20240608_1호선_부천역_승강장.jpg) | — |
| K1 | 149 | 중동 | [띠·처마·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:149jungdong.jpg) | — |
| K1 | 150 | 송내 | [기둥 하단·골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Q490524_Songnae_A02.JPG) | — |
| K1 | 151 | 부개 | [띠·기둥 하단·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Bugae_Station_%282%29.JPG) | — |
| K1 | 152 | 부평 | [띠·기둥 하단·골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20250703_1호선_부평역_승강장.jpg) | — |
| K1 | 153 | 백운 | [띠·처마·단면·기둥색](https://commons.wikimedia.org/wiki/File:백운역_승강장.jpg) | — |
| K1 | 154 | 동암 | [골조](https://commons.wikimedia.org/wiki/File:Dongam_Station_3.JPG) | — |
| K1 | 155 | 간석 | [골조·천장·처마](https://commons.wikimedia.org/wiki/File:Ganseok_Station_3.JPG) | — |
| K1 | 156 | 주안 | [골조·바닥·벽](https://commons.wikimedia.org/wiki/File:20250703_1호선_주안역_승강장.jpg) | — |
| K1 | 157 | 도화 | [골조·천장·처마](https://commons.wikimedia.org/wiki/File:Korail_Gyeongin_Line_Dohwa_Station.jpg) | [기둥색](photo-audit/k1-platform-evidence.md#L35) |
| K1 | 158 | 제물포 | [띠·기둥 하단·골조·처마·단면·기둥색](https://commons.wikimedia.org/wiki/File:Korail-Jemulpo_Station-Platform_2.jpg) | — |
| K1 | 159 | 도원 | [처마](https://commons.wikimedia.org/wiki/File:도원역_승강장.jpg) | — |
| K1 | 160 | 동인천 | [기둥 하단·골조·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260708_동인천역_승강장.jpg) | — |
| K1 | 161 | 인천 | [바닥](https://commons.wikimedia.org/wiki/File:20260708_1호선_인천역_승강장_2.jpg) | — |
| K1S·K1D·K1G | P142 | 가산디지털단지 | [기둥 하단·골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Q54328_Gasan_Digital_Complex_A02.JPG) | — |
| K1S·K1D·K1G | P143 | 독산 | [띠·기둥 하단·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20261023_독산역_승강장_2.jpg) | — |
| K1S·K1D·K1G | P144 | 금천구청 | [골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20230711_금천구청역_승강장.jpg) | — |
| K1S·K1D | P145 | 석수 | [띠·기둥 하단·골조·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20230711_석수역_승강장.jpg) | — |
| K1S·K1D | P146 | 관악 | [골조·처마·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20230712_관악역_승강장.jpg) | — |
| K1S·K1D | P147 | 안양 | [천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260707_안양역_승강장.jpg) | — |
| K1S·K1D | P148 | 명학 | [띠·골조·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260707_명학역_승강장.jpg) | — |
| K1S·K1D | P149 | 금정 | [골조·사재·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20250517_금정역_승강장.jpg) | — |
| K1S·K1D | P150 | 군포 | [띠·골조·처마·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Gunpo_Stn._Platform.jpg) | — |
| K1S·K1D | P151 | 당정 | [골조·천장·조명·벽](https://www.youtube.com/watch?v=K3fuOnKAawg&t=0s) | — |
| K1S·K1D | P152 | 의왕 | [기둥 하단·골조·처마·단면·기둥색](https://commons.wikimedia.org/wiki/File:1호선_uiwang_platform.JPG) | — |
| K1S·K1D | P153 | 성균관대 | [띠·골조·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20230712_성균관대역_승강장.jpg) | — |
| K1S·K1D | P154 | 화서 | [처마·바닥](https://commons.wikimedia.org/wiki/File:Q54305_Hwaseo_A02.jpg) | [천장](photo-audit/k1.md#L148) |
| K1S·K1D | P155 | 수원 | [기둥 하단·골조·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Korail-P155-Suwon-station-platform-20181127-111254.jpg) | — |
| K1S·K1D | P156 | 세류 | [골조·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Korail-P156-Seryu-station-platform-20191021-150330.jpg) | — |
| K1S·K1D | P157 | 병점 | [골조·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Korail-P157-Byeongjeom-station-platform-20181127-104600.jpg) | — |
| K1S | P158 | 세마 | [골조·천장·단면·기둥색](https://www.youtube.com/watch?v=IQMqboZ4xhI&t=0s) | — |
| K1S | P159 | 오산대 | [골조·바닥](https://www.youtube.com/watch?v=tv2USBL9xgg&t=0s) | — |
| K1S | P160 | 오산 | [띠·기둥 하단·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260905_오산역_전철_승강장.jpg) | — |
| K1S | P161 | 진위 | [골조·천장·벽](https://commons.wikimedia.org/wiki/File:Korail_Gyeongbu_Line_Jinwi_Station5.jpg) | — |
| K1S | P162 | 송탄 | [골조·바닥·기둥색](https://commons.wikimedia.org/wiki/File:송탄역_승강장_스크린도어.jpg) | — |
| K1S | P163 | 서정리 | [띠·골조·처마·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Seojeongri_station_metro.jpg) | [사재](photo-audit/k1-platform-evidence.md#L55) |
| K1S | P164 | 평택지제 | [골조·바닥·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:202403_Southbound_Line_1_Platform_of_PyeongtaekJije_Station.jpg) | [천장](photo-audit/k1.md#L163) |
| K1S | P165 | 평택 | [골조·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20201003_평택역_승강장.jpg) | [격자](photo-audit/k1.md#L164) |
| K1S | P166 | 성환 | [골조·천장·바닥·단면](https://commons.wikimedia.org/wiki/File:20211117_성환역_승강장.jpg) | [기둥색](photo-audit/k1.md#L165) |
| K1S | P167 | 직산 | [골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Jiksan_Stn._platform.jpg) | — |
| K1S | P168 | 두정 | [천장·처마](https://commons.wikimedia.org/wiki/File:2008-11-08_-_Dujeong_Station_Tracks.JPG) | — |
| K1S | P169 | 천안 | [골조·사재·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260725_천안역_승강장.jpg) | [천장](photo-audit/k1.md#L168) |
| K1S | P170 | 봉명 | [골조·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:봉명역20200529_174640.jpg) | — |
| K1S | P171 | 쌍용 | [골조·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:쌍용역20200529_194059.jpg) | — |
| K1S | P172 | 아산 | [골조·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20211209_아산역_1호선_승강장.jpg) | — |
| K1S | P173 | 탕정 | [골조·사재·바닥·벽](https://commons.wikimedia.org/wiki/File:Tangjeong_station_platform_%282%29.jpg) | [조명](photo-audit/k1.md#L172) |
| K1S | P174 | 배방 | [골조·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Baebang_Stn._platform.jpg) | — |
| K1S | P176 | 온양온천 | [골조·사재·천장](https://commons.wikimedia.org/wiki/File:온양온천역-20200705_200149.jpg) | — |
| K1S | P177 | 신창 | [골조·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:신창역_승강장.JPG) | — |
| K1D | P157-1 | 서동탄 | [기둥 하단·골조·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Korail-P157-1-Seodongtan-station-platform-20191021-153142.jpg) | — |
| K1G | P144-1 | 광명 | [천장·바닥·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:K410_Gwangmyeong_Platform_for_Yeongdeungpo.JPG) | — |
| K2 | 201 | 시청 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20250515_2호선_시청역_승강장.jpg) | — |
| K2 | 202 | 을지로입구 | [기둥 하단·천장·바닥·조명·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:20260801_을지로입구역_승강장.jpg) | — |
| K2 | 203 | 을지로3가 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20260627_2호선_을지로3가역_승강장.jpg) | — |
| K2 | 204 | 을지로4가 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-204-Euljiro-4ga-station-platform-20181122-082334.jpg) | — |
| K2 | 205 | 동대문역사문화공원 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20250802_2호선_동대문역사문화공원역_승강장.jpg) | — |
| K2 | 206 | 신당 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-206-Sindang-station-platform-20181122-085852.jpg) | — |
| K2 | 207 | 상왕십리 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20260716_상왕십리역_승강장.jpg) | — |
| K2 | 208 | 왕십리 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20250513_2호선_왕십리역_승강장.jpg) | — |
| K2 | 209 | 한양대 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-209-Hanyang-university-station-platform-20180916-095226.jpg) | — |
| K2 | 210 | 뚝섬 | [골조·천장·바닥·루버·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:20260501_뚝섬역_승강장.jpg) | — |
| K2 | 211 | 성수 | [기둥 하단·골조·바닥·단면](https://commons.wikimedia.org/wiki/File:20250708_성수역_승강장.jpg) | [기둥색](photo-audit/k2.md#L34) |
| K2 | 212 | 건대입구 | [기둥 하단·골조·사재·바닥·조명·루버·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:20250708_2호선_건대입구역_승강장.jpg) | [천장](photo-audit/k2.md#L35) |
| K2 | 213 | 구의 | [골조·바닥·조명](https://commons.wikimedia.org/wiki/File:Q488778_Guui_B02.jpg) | [사재·천장](photo-audit/k2.md#L36) |
| K2 | 214 | 강변 | [기둥 하단·골조·바닥·조명·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:Q488101_Gangbyeon_A02.jpg) | [사재](photo-audit/k2.md#L37) |
| K2 | 215 | 잠실나루 | [기둥 하단·골조·바닥·조명·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-215-Jamsillaru-station-platform-20181121-162414.jpg) | [사재·천장](photo-audit/k2.md#L38) |
| K2 | 216 | 잠실 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260801_2호선_잠실역_승강장_%28외선순환%29.jpg) | [벽](photo-audit/k2.md#L39) |
| K2 | 217 | 잠실새내 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20250721_잠실새내역_승강장.jpg) | — |
| K2 | 218 | 종합운동장 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20250705_2호선_종합운동장역_승강장.jpg) | — |
| K2 | 219 | 삼성 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:20260817_삼성역_승강장.jpg) · [기둥 하단·단면·기둥색·계단벽](https://mediahub.seoul.go.kr/archives/2014434) | — |
| K2 | 220 | 선릉 | [기둥 하단·천장·바닥·조명·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:20250513_2호선_선릉역_승강장.jpg) | — |
| K2 | 221 | 역삼 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20250705_역삼역_승강장.jpg) | — |
| K2 | 222 | 강남 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:20260707_2호선_강남역_승강장.jpg) | — |
| K2 | 223 | 교대 | [기둥 하단·천장·바닥·조명·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-223-Seoul-national-university-of-education-station-platform-20181123-142000.jpg) | — |
| K2 | 224 | 서초 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20250513_서초역_승강장.jpg) | — |
| K2 | 225 | 방배 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20260516_방배역_승강장.jpg) | — |
| K2 | 226 | 사당 | [기둥 하단·천장·바닥·조명·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:20250627_2호선_사당역_승강장.jpg) | — |
| K2 | 227 | 낙성대 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:20250723_낙성대역_승강장.jpg) | — |
| K2 | 228 | 서울대입구 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20250513_서울대입구역_승강장.jpg) | — |
| K2 | 229 | 봉천 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20210411_봉천역_승강장.jpg) | — |
| K2 | 230 | 신림 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20250513_신림역_승강장%28봉천방면%29.jpg) | — |
| K2 | 231 | 신대방 | [기둥 하단·골조·사재·바닥·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:20260730_신대방역_승강장.jpg) | — |
| K2 | 232 | 구로디지털단지 | [골조·바닥·조명·루버·벽](https://commons.wikimedia.org/wiki/File:20250730_구로디지털단지역_승강장.jpg) | [사재·천장](photo-audit/k2.md#L55) |
| K2 | 233 | 대림 | [기둥 하단·골조·바닥·루버·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-233-Daerim-station-platform-20181121-112312.jpg) | [사재](photo-audit/k2.md#L56) |
| K2 | 234 | 신도림 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20250713_2호선_신도림역_승강장.jpg) | — |
| K2 | 235 | 문래 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20260627_문래역_승강장.jpg) | — |
| K2 | 236 | 영등포구청 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20260627_2호선_영등포구청역_승강장.jpg) | — |
| K2 | 238 | 합정 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:20250802_2호선_합정역_승강장.jpg) | [벽](photo-audit/k2.md#L61) |
| K2 | 239 | 홍대입구 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:20250801_2호선_홍대입구역_승강장.jpg) | — |
| K2 | 240 | 신촌 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20230624_2호선_신촌역_승강장.jpg) | — |
| K2 | 241 | 이대 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-241-Ewha-womans-university-station-platform-20181121-080224.jpg) | — |
| K2 | 242 | 아현 | [기둥 하단·천장·바닥·조명·루버·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:20260718_아현역_승강장.jpg) | — |
| K2 | 243 | 충정로 | [띠·기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20250801_2호선_충정로역_승강장.jpg) | — |
| K2S | 211 | 성수 | [골조·단면·기둥색](https://commons.wikimedia.org/wiki/File:20250708_성수역_승강장.jpg) | — |
| K2S | 211-1 | 용답 | [기둥 하단·골조·사재·바닥·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-211-1-Yongdap-station-platform-20181122-101700.jpg) | [천장](photo-audit/k2.md#L73) |
| K2S | 211-2 | 신답 | [골조·바닥·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:20260304_신답역_승강장.jpg) | [사재](photo-audit/k2.md#L74) |
| K2S | 211-3 | 용두 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Yongdu_Station_20241102_004.jpg) | — |
| K2S | 211-4 | 신설동 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-211-4-Sinseol-dong-station-platform-20181122-111634.jpg) | — |
| K2D | 234 | 신도림 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Q43298_Sindorim_A04.JPG) | — |
| K2D | 234-1 | 도림천 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-234-1-Dorimcheon-station-platform-20181121-095504.jpg) | — |
| K2D | 234-2 | 양천구청 | [띠·기둥 하단·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Seoul-metro-234-2-Yangcheon-gu-office-station-platform-20181121-100822.jpg) | — |
| K2D | 234-3 | 신정네거리 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-234-3-Sinjeongnegeori-station-platform-20181121-102204.jpg) | — |
| K2D | 234-4 | 까치산 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20250405_2호선_까치산역_승강장.jpg) | — |
| K3 | 309 | 대화 | [천장·바닥·벽](https://commons.wikimedia.org/wiki/File:20200620_대화역_승강장.jpg) | — |
| K3 | 310 | 주엽 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:20240126_주엽역.jpg) | — |
| K3 | 311 | 정발산 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20210807_정발산역_승강장.jpg) | — |
| K3 | 312 | 마두 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20210721_마두역_승강장.jpg) | — |
| K3 | 313 | 백석 | [천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:313_Baekseok_Platform.JPG) | — |
| K3 | 314 | 대곡 | [골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20230722_대곡역_3호선_승강장.jpg) | — |
| K3 | 315 | 화정 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20210807_화정역_승강장.jpg) | — |
| K3 | 316 | 원당 | [골조·천장·바닥·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:Wondang_Station_Platform.JPG) | — |
| K3 | 317 | 원흥 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Wonheung_Station_20150304_155804.jpg) | — |
| K3 | 318 | 삼송 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:Samsong_Station_20230401_005.jpg) | [벽](photo-audit/k34.md#L40) |
| K3 | 319 | 지축 | [골조·천장·바닥](https://commons.wikimedia.org/wiki/File:Q79841_Jichuk_A04.jpg) | — |
| K3 | 320 | 구파발 | [천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Gupabal_Station_platform_in_2018.jpg) | — |
| K3 | 321 | 연신내 | [띠·기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260630_3호선_연신내역_승강장.jpg) | — |
| K3 | 322 | 불광 | [기둥 하단·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:불광역_승강장.JPG) | — |
| K3 | 323 | 녹번 | [기둥 하단·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Seoul-metro-323-Nokbeon-station-platform-20191022-130254.jpg) | — |
| K3 | 324 | 홍제 | [띠·기둥 하단·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Hongje_Station_Platform.JPG) | — |
| K3 | 325 | 무악재 | [천장·바닥·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-325-Muakjae-station-platform-20191022-142500.jpg) | — |
| K3 | 326 | 독립문 | [띠·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Q79970_Dongnimmun_A02.jpg) | — |
| K3 | 327 | 경복궁 | [바닥·격자·단면·기둥색](https://commons.wikimedia.org/wiki/File:Seoul-metro-327-Gyeongbokgung-station-platform-20181126-084528.jpg) | [천장](photo-audit/k34.md#L49) |
| K3 | 328 | 안국 | [기둥 하단·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Anguk_Station_20230402_003.jpg) | — |
| K3 | 329 | 종로3가 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20240719_종로3가역_3호선_승강장.jpg) | [벽](photo-audit/k34.md#L51) |
| K3 | 330 | 을지로3가 | [천장·바닥](https://commons.wikimedia.org/wiki/File:20260627_3호선_을지로3가역_승강장.jpg) | — |
| K3 | 331 | 충무로 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Seoul_subway_Line_3_Chungmuro_station_platform_20130503.jpg) | — |
| K3 | 332 | 동대입구 | [천장·바닥·기둥색](https://commons.wikimedia.org/wiki/File:Dongguk_University_Station_in_July_2014.JPG) | [단면](photo-audit/k34.md#L54) |
| K3 | 333 | 약수 | [띠·기둥 하단·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260807_3호선_약수역_승강장.jpg) | — |
| K3 | 334 | 금호 | [띠·기둥 하단·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20250730_금호역_승강장.jpg) | — |
| K3 | 335 | 옥수 | [기둥 하단·골조·바닥·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:Oksu_Station_%28Seoul_Line_3%29_20220430_003.jpg) | — |
| K3 | 336 | 압구정 | [천장·바닥·벽](https://commons.wikimedia.org/wiki/File:20260807_압구정역_승강장.jpg) | — |
| K3 | 337 | 신사 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20250730_3호선_신사역_승강장.jpg) | — |
| K3 | 338 | 잠원 | [천장·바닥·조명·격자·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-338-Jamwon-station-platform-20181125-101012.jpg) | — |
| K3 | 339 | 고속터미널 | [천장·조명·벽](https://commons.wikimedia.org/wiki/File:20250730_3호선_고속터미널역_승강장.jpg) | — |
| K3 | 340 | 교대 | [기둥 하단·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20241012_3호선_교대역_승강장.jpg) | — |
| K3 | 341 | 남부터미널 | [기둥 하단·바닥·조명·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-341-Nambu-bus-terminal-station-platform-20181125-102832.jpg) | — |
| K3 | 342 | 양재 | [천장·바닥](https://commons.wikimedia.org/wiki/File:20260814_3호선_양재역_승강장.jpg) | — |
| K3 | 343 | 매봉 | [천장·바닥·벽](https://commons.wikimedia.org/wiki/File:이인희_개포동_00078.jpg) | — |
| K3 | 344 | 도곡 | [천장·바닥·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-344-Dogok-station-platform-20181123-145202.jpg) | — |
| K3 | 345 | 대치 | [바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Q100860_Daechi_A01.JPG) | — |
| K3 | 346 | 학여울 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20260226_학여울역_승강장.jpg) | — |
| K3 | 347 | 대청 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20260307_대청역_승강장.jpg) | — |
| K3 | 348 | 일원 | [천장·바닥·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-348-Irwon-station-platform-20181123-150050.jpg) | — |
| K3 | 349 | 수서 | [띠·기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260117_3호선_수서역_승강장.jpg) | — |
| K3 | 350 | 가락시장 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-350-Garak-market-station-platform-20181124-163118.jpg) | — |
| K3 | 351 | 경찰병원 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Seoul_Metro-Line_3-Nat'l_Police_Hospital_Stn-Platform.JPG) | — |
| K3 | 352 | 오금 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Seoul-metro-352-Ogeum-station-platform-20181124-165626.jpg) | — |
| K4 | 405 | 진접 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20220319_진접역_승강장.jpg) | — |
| K4 | 406 | 오남 | [천장·바닥·벽](https://commons.wikimedia.org/wiki/File:20220319_오남역_승강장.jpg) · [조명](https://mediahub.seoul.go.kr/archives/2004060) | — |
| K4 | 408 | 별내별가람 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20220319_별내별가람역_승강장.jpg) | — |
| K4 | 409 | 불암산 | [기둥 하단·골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20250515_불암산역_승강장.jpg) | — |
| K4 | 410 | 상계 | [골조·바닥·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:410sanggye.jpg) | — |
| K4 | 411 | 노원 | [기둥 하단·골조·사재·바닥·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-411-Nowon-station-platform-20181126-111944.jpg) | — |
| K4 | 412 | 창동 | [골조·천장·바닥·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-412-Chang-dong-station-platform-20181126-120822.jpg) | — |
| K4 | 413 | 쌍문 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20220319_쌍문역_승강장.jpg) | — |
| K4 | 414 | 수유 | [기둥 하단·천장·바닥·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-414-Suyu-station-platform-20181126-105240.jpg) | — |
| K4 | 415 | 미아 | [천장·바닥·루버·벽](https://commons.wikimedia.org/wiki/File:20220428_미아역_승강장.jpg) | [단면](photo-audit/k34.md#L89) |
| K4 | 416 | 미아사거리 | [띠·바닥·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:416mia3geori.jpg) | — |
| K4 | 417 | 길음 | [띠·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Seoul-metro-417-Gireum-station-platform-20181126-100416.jpg) | — |
| K4 | 418 | 성신여대입구 | [천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Seoul-metro-418-Sungshin-womens-university-station-platform-20181126-095252.jpg) | — |
| K4 | 419 | 한성대입구 | [기둥 하단·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Seoul-metro-419-Hansung-university-station-platform-20181126-091736.jpg) | — |
| K4 | 420 | 혜화 | [띠·천장·바닥·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:Seoul_Subway_Line_4_Hyehwa_Station_Platform.JPG) | — |
| K4 | 421 | 동대문 | [띠·기둥 하단·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Seoul-metro-421-Dongdaemun-station-platform-20181126-091214.jpg) | — |
| K4 | 422 | 동대문역사문화공원 | [기둥 하단·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20250827_4호선_동대문역사문화공원역_승강장.jpg) | — |
| K4 | 423 | 충무로 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:20250827_4호선_충무로역_승강장.jpg) | — |
| K4 | 424 | 명동 | [기둥 하단·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Seoul-metro-424-Myeongdong-station-platform-20181124-081658.jpg) | — |
| K4 | 425 | 회현 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:425_Hoehyeon_station_20240702_110852.jpg) | — |
| K4 | 426 | 서울역 | [띠·기둥 하단·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Seoul-metro-426-Seoul-station-platform-20181122-172938.jpg) | — |
| K4 | 427 | 숙대입구 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-427-Sookmyung-womens-university-station-platform-20181126-170444.jpg) | — |
| K4 | 428 | 삼각지 | [천장·바닥·벽](https://commons.wikimedia.org/wiki/File:20260922_4호선_삼각지역_승강장.jpg) | — |
| K4 | 429 | 신용산 | [천장·바닥·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-429-Sinyongsan-station-platform-20191022-153114.jpg) | — |
| K4 | 430 | 이촌 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20260723_4호선_이촌역_승강장.jpg) | — |
| K4 | 431 | 동작 | [골조·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20250721_4호선_동작역_승강장.jpg) | — |
| K4 | 432 | 총신대입구 | [천장·바닥](https://commons.wikimedia.org/wiki/File:20260811_4호선_총신대입구역_승강장.jpg) | — |
| K4 | 433 | 사당 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260319_4호선_사당역_승강장.jpg) | — |
| K4 | 434 | 남태령 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20260725_남태령역_승강장%28불암산_방면%29.jpg) | — |
| K4 | 435 | 선바위 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20200905_선바위역_승강장.jpg) | — |
| K4 | 436 | 경마공원 | [띠·기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Seoul_Racecourse_Park_Station_Platform.JPG) | — |
| K4 | 437 | 대공원 | [띠·기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20240909_대공원역_승강장.jpg) | — |
| K4 | 438 | 과천 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20260725_과천역_승강장.jpg) | — |
| K4 | 439 | 정부과천청사 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:20200905_정부과천청사역_승강장.jpg) | — |
| K4 | 440 | 인덕원 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20260725_인덕원역_승강장.jpg) | — |
| K4 | 441 | 평촌 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:441_Pyeongchon_Platform.jpg) | — |
| K4 | 442 | 범계 | [천장·바닥·벽](https://commons.wikimedia.org/wiki/File:Anyang036.JPG) | — |
| K4 | 443 | 금정 | [골조·사재·천장·바닥·조명·기둥색](https://commons.wikimedia.org/wiki/File:20250517_금정역_승강장.jpg) | — |
| K4 | 444 | 산본 | [띠·골조·천장·단면·기둥색](https://commons.wikimedia.org/wiki/File:444_Sanbon_02.JPG) | — |
| K4 | 445 | 수리산 | [띠·골조·바닥·기둥색](https://commons.wikimedia.org/wiki/File:Q497879_Surisan_A02.JPG) | — |
| K4 | 446 | 대야미 | [기둥 하단·골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:대야미역_승강장.jpg) | [사재](photo-audit/k34.md#L120) |
| K4 | 447 | 반월 | [띠·골조·처마·바닥·기둥색](https://commons.wikimedia.org/wiki/File:Q490591_Banwol_A02.JPG) | — |
| K4 | 448 | 상록수 | [골조·바닥·기둥색](https://commons.wikimedia.org/wiki/File:230903_상록수역.jpg) | — |
| K4 | 449 | 한대앞 | [기둥 하단·골조·사재·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20200911_한대앞역_승강장.jpg) | — |
| K4 | 450 | 중앙 | [골조·사재·천장·바닥·기둥색](https://commons.wikimedia.org/wiki/File:20260708_중앙역_승강장.jpg) | — |
| K4 | 451 | 고잔 | [띠·골조·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20200927_고잔역_승강장.jpg) | [사재](photo-audit/k34.md#L125) |
| K4 | 452 | 초지 | [골조·천장·바닥·조명](https://commons.wikimedia.org/wiki/File:20260429_4호선_수인분당선_초지역_승강장.jpg) | — |
| K4 | 453 | 안산 | [기둥 하단·골조·사재·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20200911_안산역_승강장.jpg) | — |
| K4 | 454 | 신길온천 | [골조·천장·바닥](https://commons.wikimedia.org/wiki/File:20200913_신길온천역_승강장.jpg) | [처마](photo-audit/k34.md#L128) |
| K4 | 455 | 정왕 | [골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20200925_정왕역_승강장.jpg) | [사재](photo-audit/k34.md#L129) |
| K4 | 456 | 오이도 | [기둥 하단·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20200912_오이도_승강장.jpg) | [골조·천장](photo-audit/k34.md#L130) |
| K5·K5M | 510 | 방화 | [천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260721_방화역_승강장.jpg) · [기둥색](https://commons.wikimedia.org/wiki/File:Banghwa_Station.JPG) | [띠](photo-audit/k58.md#L60) |
| K5·K5M | 511 | 개화산 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20260721_개화산역_승강장.jpg) | [기둥색](photo-audit/k58.md#L61) |
| K5·K5M | 512 | 김포공항 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260617_5호선_김포공항역_승강장.jpg) · [벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-512-Gimpo-international-airport-station-platform-20180914-170534.jpg) | — |
| K5·K5M | 513 | 송정 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-513-Songjeong-station-platform-20180915-170418.jpg) | — |
| K5·K5M | 514 | 마곡 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-514-Magok-station-platform-20180915-165412.jpg) | — |
| K5·K5M | 515 | 발산 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-515-Balsan-station-platform-20180915-164124.jpg) | — |
| K5·K5M | 516 | 우장산 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-516-Ujangsan-station-platform-20180915-162646.jpg) | — |
| K5·K5M | 517 | 화곡 | [기둥 하단·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Hwagok_Station.JPG) | — |
| K5·K5M | 518 | 까치산 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20250405_5호선_까치산역_승강장.jpg) | — |
| K5·K5M | 519 | 신정 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-519-Sinjeong-station-platform-20180915-155622.jpg) | — |
| K5·K5M | 520 | 목동 | [천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Mok-dong_Stn._Platform.jpg) | — |
| K5·K5M | 521 | 오목교 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20260721_오목교역_승강장.jpg) | — |
| K5·K5M | 522 | 양평 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20260721_양평역%28서울%29_승강장.jpg) | — |
| K5·K5M | 523 | 영등포구청 | [기둥 하단·천장·바닥·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-523-Yeongdeungpo-gu-office-station-platform-20180915-151326.jpg) | — |
| K5·K5M | 524 | 영등포시장 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20260726_영등포시장역_승강장.jpg) | — |
| K5·K5M | 525 | 신길 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260721_5호선_신길역_승강장.jpg) | — |
| K5·K5M | 526 | 여의도 | [기둥 하단·천장·바닥](https://commons.wikimedia.org/wiki/File:20250727_5호선_여의도역_승강장.jpg) · [기둥색](https://commons.wikimedia.org/wiki/File:Seoul-metro-526-Yeouido-station-platform-20180913-173838.jpg) | [조명·단면·기둥색](photo-audit/k58.md#L76) |
| K5·K5M | 527 | 여의나루 | [기둥 하단·천장·바닥·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:20250727_여의나루역_승강장.jpg) | — |
| K5·K5M | 528 | 마포 | [기둥 하단·천장·바닥·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:20260717_마포역_승강장.jpg) | — |
| K5·K5M | 529 | 공덕 | [띠·기둥 하단·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20250801_5호선_공덕역_승강장.jpg) · [벽](https://commons.wikimedia.org/wiki/File:529gongdeok.jpg) | — |
| K5·K5M | 530 | 애오개 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-530-Aeogae-station-platform-20180915-134138.jpg) | — |
| K5·K5M | 531 | 충정로 | [띠·기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20250801_5호선_충정로역_승강장.jpg) · [벽·천장](https://commons.wikimedia.org/wiki/File:Chgjgns06.jpg) | — |
| K5·K5M | 532 | 서대문 | [기둥 하단·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:532seodaemun.jpg) · [벽](https://commons.wikimedia.org/wiki/File:Seodaemst02.jpg) | — |
| K5·K5M | 533 | 광화문 | [기둥 하단·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:533gwanghwamun.jpg) · [벽](https://commons.wikimedia.org/wiki/File:Seoul_Subway_Line_5_Gwanghwamun_Station_Platform.JPG) | — |
| K5·K5M | 534 | 종로3가 | [천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260717_5호선_종로3가역_승강장.jpg) · [벽](https://commons.wikimedia.org/wiki/File:534jongno3ga.jpg) | — |
| K5·K5M | 535 | 을지로4가 | [천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20250730_5호선_을지로4가역_승강장.jpg) · [벽](https://commons.wikimedia.org/wiki/File:Eulji4ga09.jpg) | — |
| K5·K5M | 536 | 동대문역사문화공원 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20250708_5호선_동대문역사문화공원역_승강장.jpg) · [벽](https://commons.wikimedia.org/wiki/File:Ddmstdm02.jpg) | — |
| K5·K5M | 537 | 청구 | [기둥 하단·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Seoul-metro-537-Cheonggu-station-platform-20180914-074246.jpg) | — |
| K5·K5M | 538 | 신금호 | [천장·바닥·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-538-Singeumho-station-platform-20180914-074744.jpg) | — |
| K5·K5M | 539 | 행당 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260719_행당역_승강장.jpg) | — |
| K5·K5M | 540 | 왕십리 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-540-Wangsimni-station-platform-20180915-071200.jpg) | — |
| K5·K5M | 541 | 마장 | [기둥 하단·천장·바닥·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-541-Majang-station-platform-20180915-073230.jpg) | [조명](photo-audit/k58.md#L91) |
| K5·K5M | 542 | 답십리 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-542-Dapsimni-station-platform-20180915-075546.jpg) | — |
| K5·K5M | 543 | 장한평 | [기둥 하단·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Seoul-metro-543-Janghanpyeong-station-platform-20180915-075956.jpg) | — |
| K5·K5M | 544 | 군자 | [띠·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20250708_5호선_군자역_승강장.jpg) | — |
| K5·K5M | 545 | 아차산 | [천장·바닥·격자·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-545-Achasan-station-platform-20180914-110404.jpg) | — |
| K5·K5M | 546 | 광나루 | [기둥 하단·천장·바닥·격자·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260730_광나루역_승강장.jpg) · [벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-546-Gwangnaru-station-platform-20180914-112002.jpg) | — |
| K5·K5M | 547 | 천호 | [천장·바닥·격자](https://commons.wikimedia.org/wiki/File:20260730_5호선_천호역_승강장.jpg) | [벽](photo-audit/k58.md#L97) |
| K5·K5M | 548 | 강동 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20230401_강동역_승강장.jpg) | — |
| K5 | 549 | 길동 | [천장·바닥·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-549-Gil-dong-station-platform-20180914-114506.jpg) | — |
| K5 | 550 | 굽은다리 | [천장·바닥·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-550-Gubeundari-station-platform-20180914-115822.jpg) | — |
| K5 | 551 | 명일 | [천장·바닥·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-551-Myeongil-station-platform-20180914-122322.jpg) | — |
| K5 | 552 | 고덕 | [천장·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-552-Godeok-station-platform-20180914-123614.jpg) | — |
| K5 | 553 | 상일동 | [천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20210408_상일동역_승강장.jpg) | — |
| K5 | 554 | 강일 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20210408_강일역_승강장.jpg) | — |
| K5 | 555 | 미사 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20230719_미사역_승강장.jpg) | — |
| K5 | 556 | 하남풍산 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20200808하남풍산역_승강장.jpg) | — |
| K5 | 557 | 하남시청 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:20210408_하남시청역_승강장.jpg) | [격자·벽](photo-audit/k58.md#L112) |
| K5 | 558 | 하남검단산 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20210327_하남검단산역_승강장.jpg) | [단면·기둥색](photo-audit/k58.md#L113) |
| K5M | P549 | 둔촌동 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-P549-Dunchon-dong-station-platform-20180915-092648.jpg) | — |
| K5M | P550 | 올림픽공원 | [천장·바닥·벽](https://commons.wikimedia.org/wiki/File:P550_Olympic_Park_Platform_line_5.jpg) | 통로의 가로 등(4731, 32619, 30394) |
| K5M | P551 | 방이 | [천장·바닥·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-P551-Bangi-station-platform-20180915-100048.jpg) | 문 쪽 등열은 [조명](photo-audit/k58.md#L121), 통로의 가로 등은 사진 4730, 32615, 30391 |
| K5M | P552 | 오금 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Seoul-metro-P552-Ogeum-station-platform-20180915-101544.jpg) | — |
| K5M | P553 | 개롱 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-P553-Gaerong-station-platform-20180915-103628.jpg) | — |
| K5M | P554 | 거여 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20230401_거여역_승강장.jpg) | [벽](photo-audit/k58.md#L124) |
| K5M | P555 | 마천 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:P555_Macheon_Platform_Terminal.JPG) | — |
| K6 | 610 | 응암 | [기둥 하단·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Eungam_Station_20201009_003.jpg) · [벽](https://commons.wikimedia.org/wiki/File:%EC%9D%91%EC%95%94%EC%97%AD.jpg) | — |
| K6 | 611 | 역촌 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Yeokchon_Station_20210628_002.jpg) | — |
| K6 | 612 | 불광 | [기둥 하단·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Seoul-metro-612-Bulgwang-station-platform-20191022-120406.jpg) | — |
| K6 | 613 | 독바위 | [천장·바닥·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-613-Dokbawi-station-platform-20191022-110236.jpg) | — |
| K6 | 614 | 연신내 | [천장·바닥·벽](https://commons.wikimedia.org/wiki/File:20260626_6호선_연신내역_승강장.jpg) | — |
| K6 | 615 | 구산 | [천장·바닥·벽](https://commons.wikimedia.org/wiki/File:Q490250_Gusan_A02.jpg) | — |
| K6 | 616 | 새절 | [기둥 하단·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Seoul-metro-616-Saejeol-station-platform-20191022-095904.jpg) | — |
| K6 | 617 | 증산 | [천장·바닥·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-617-Jeungsan-station-platform-20191022-092906.jpg) | — |
| K6 | 618 | 디지털미디어시티 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-618-Digital-media-city-station-platform-20191022-092532.jpg) | — |
| K6 | 619 | 월드컵경기장 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Seoul-metro-619-Worldcup-stadium-station-platform-20191021-082732.jpg) | — |
| K6 | 620 | 마포구청 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-620-Mapo-gu-office-station-platform-20191022-084150.jpg) | — |
| K6 | 621 | 망원 | [천장·바닥·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-621-Mangwon-station-platform-20191022-083606.jpg) | — |
| K6 | 622 | 합정 | [기둥 하단·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20250802_6호선_합정역_승강장.jpg) | — |
| K6 | 623 | 상수 | [기둥 하단·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Seoul-metro-623-Sangsu-station-platform-20191022-080508.jpg) · [벽](https://commons.wikimedia.org/wiki/File:%EC%83%81%EC%88%98%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.JPG) | — |
| K6 | 624 | 광흥창 | [기둥 하단·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Seoul-metro-624-Gwangheungchang-station-platform-20191022-073750.jpg) · [벽](https://commons.wikimedia.org/wiki/File:SMRT_Seoul_Subway_Line_6_Gwangheungchang_Station.jpg) | — |
| K6 | 625 | 대흥 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Daeheung_Station_Platform.JPG) | — |
| K6 | 626 | 공덕 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260807_6호선_공덕역_승강장.jpg) | — |
| K6 | 627 | 효창공원앞 | [천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Q487828_Hyochang_Park_B07.jpg) | — |
| K6 | 628 | 삼각지 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:20260220_6호선_삼각지역_승강장.jpg) · [벽](https://commons.wikimedia.org/wiki/File:SamgakjiStation_Line6.jpg) | — |
| K6 | 629 | 녹사평 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Noksapyeong_Station_%28Seoul_Subway_Line_6%29_20230430_003.jpg) · [벽·기둥색](https://commons.wikimedia.org/wiki/File:Noksa08.jpg) | — |
| K6 | 630 | 이태원 | [천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Q490082_Itaewon_A02.jpg) · [벽](https://commons.wikimedia.org/wiki/File:Itwst02.jpg) | — |
| K6 | 631 | 한강진 | [천장·바닥·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-631-Hangangjin-station-platform-20181126-162100.jpg) | [단면·기둥색](photo-audit/k58.md#L152) |
| K6 | 632 | 버티고개 | [바닥·벽](https://commons.wikimedia.org/wiki/File:20260807_버티고개역_승강장.jpg) | — |
| K6 | 633 | 약수 | [천장·바닥·벽](https://commons.wikimedia.org/wiki/File:20260807_6호선_약수역_승강장.jpg) | — |
| K6 | 634 | 청구 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-634-Cheonggu-station-platform-20180913-185800.jpg) | — |
| K6 | 635 | 신당 | [띠·기둥 하단·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Seoul-metro-635-Sindang-station-platform-20181125-085706.jpg) | — |
| K6 | 636 | 동묘앞 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Seoul-metro-636-Dongmyo-station-platform-20181125-165100.jpg) | — |
| K6 | 637 | 창신 | [기둥 하단·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Seoul-metro-637-Changsin-station-platform-20181125-154400.jpg) · [벽](https://commons.wikimedia.org/wiki/File:Changsinsta02.jpg) | — |
| K6 | 638 | 보문 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:보문역_역명판.JPG) · [벽](https://commons.wikimedia.org/wiki/File:6bomun.JPG) | — |
| K6 | 639 | 안암 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Anam-pf.jpg) | — |
| K6 | 640 | 고려대 | [천장·바닥·벽](https://commons.wikimedia.org/wiki/File:고려대역_역명판.JPG) | — |
| K6 | 641 | 월곡 | [기둥 하단·천장·바닥·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-641-Wolgok-station-platform-20181125-144806.jpg) | — |
| K6 | 642 | 상월곡 | [기둥 하단·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Seoul-metro-642-Sangwolgok-station-platform-20181125-141500.jpg) | — |
| K6 | 643 | 돌곶이 | [기둥 하단·천장·바닥·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-643-Dolgoji-station-platform-20181125-143710.jpg) | — |
| K6 | 644 | 석계 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-644-Seokgye-station-platform-20180914-100310.jpg) | — |
| K6 | 645 | 태릉입구 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260504_6호선_태릉입구역_승강장.jpg) | — |
| K6 | 646 | 화랑대 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-646-Hwarangdae-station-platform-20181125-134024.jpg) | — |
| K6 | 647 | 봉화산 | [기둥 하단·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Seoul-metro-647-Bonghwasan-station-platform-20181125-140246.jpg) | — |
| K6 | 648 | 신내 | [기둥 하단·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:SinnaeStationLine6Platform.jpg) | [조명](photo-audit/k58.md#L169) |
| K7 | 709 | 장암 | [골조·천장·바닥·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-709-Jangam-station-platform-20181122-130516.jpg) | — |
| K7 | 710 | 도봉산 | [골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Seoul-metro-710-Dobongsan-station-platform-20181122-125514.jpg) | — |
| K7 | 711 | 수락산 | [띠·기둥 하단·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Seoul-metro-711-Suraksan-station-platform-20181122-131912.jpg) | — |
| K7 | 712 | 마들 | [기둥 하단·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Seoul-metro-712-Madeul-station-platform-20181122-133350.jpg) | — |
| K7 | 713 | 노원 | [띠·기둥 하단·천장·바닥·조명·기둥색](https://commons.wikimedia.org/wiki/File:Seoul-metro-713-Nowon-station-platform-20181122-135330.jpg) | — |
| K7 | 714 | 중계 | [띠·기둥 하단·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Seoul-metro-714-Junggye-station-platform-20181122-141446.jpg) | — |
| K7 | 715 | 하계 | [띠·기둥 하단·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Seoul-metro-715-Hagye-station-platform-20181122-142904.jpg) | — |
| K7 | 716 | 공릉 | [천장·바닥·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-716-Gongneung-station-platform-20181122-144542.jpg) | — |
| K7 | 717 | 태릉입구 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260504_7호선_태릉입구역_승강장.jpg) | — |
| K7 | 718 | 먹골 | [천장·바닥·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-718-Meokgol-station-platform-20181122-150028.jpg) | — |
| K7 | 719 | 중화 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-719-Junghwa-station-platform-20181122-154506.jpg) | — |
| K7 | 720 | 상봉 | [천장·바닥·조명·격자·벽](https://commons.wikimedia.org/wiki/File:20260729_7호선_상봉역_승강장.jpg) | — |
| K7 | 721 | 면목 | [천장·바닥·조명·격자·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-721-Myeonmok-station-platform-20181123-091204.jpg) | — |
| K7 | 722 | 사가정 | [천장·바닥·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-722-Sagajeong-station-platform-20181123-093542.jpg) | — |
| K7 | 723 | 용마산 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-723-Yongmasan-station-platform-20181123-094014.jpg) | — |
| K7 | 724 | 중곡 | [천장·바닥·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-724-Junggok-station-platform-20181123-100846.jpg) | — |
| K7 | 725 | 군자 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20260729_7호선_군자역_승강장.jpg) | — |
| K7 | 726 | 어린이대공원 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:Q68853_Children's_Grand_Park_A02.jpg) | [벽](photo-audit/k58.md#L192) |
| K7 | 727 | 건대입구 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-727-Konkuk-university-station-platform-20181123-085836.jpg) | — |
| K7 | 728 | 자양 | [기둥 하단·골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20240229_자양역_승강장.jpg) | — |
| K7 | 729 | 청담 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20240607_청담역_승강장.jpg) | — |
| K7 | 730 | 강남구청 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20250721_7호선_강남구청역_승강장.jpg) | — |
| K7 | 731 | 학동 | [천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Q68914_Hak-dong_A02.jpg) | — |
| K7 | 732 | 논현 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20250721_7호선_논현역_승강장.jpg) | — |
| K7 | 733 | 반포 | [천장·바닥·벽](https://commons.wikimedia.org/wiki/File:Q68927_Banpo_A02.jpg) | — |
| K7 | 734 | 고속터미널 | [기둥 하단·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20250721_7호선_고속터미널역_승강장.jpg) | — |
| K7 | 735 | 내방 | [천장·바닥·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-735-Naebang-station-platform-20191022-163224.jpg) | — |
| K7 | 736 | 이수 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:20260811_7호선_이수역_승강장.jpg) | — |
| K7 | 737 | 남성 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20230322_남성역_승강장.jpg) | — |
| K7 | 738 | 숭실대입구 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20260729_숭실대입구역_승강장.jpg) | [단면·기둥색](photo-audit/k58.md#L204) |
| K7 | 739 | 상도 | [천장·바닥·벽](https://commons.wikimedia.org/wiki/File:20260811_상도역_승강장.jpg) | — |
| K7 | 740 | 장승배기 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20210604_장승배기역_승강장.jpg) | — |
| K7 | 741 | 신대방삼거리 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:20210604_신대방삼거리역_승강장.jpg) | [벽](photo-audit/k58.md#L207) |
| K7 | 742 | 보라매 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20250721_7호선_보라매역_승강장.jpg) | — |
| K7 | 743 | 신풍 | [천장·바닥·조명·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:20240831_신풍역_승강장.jpg) | — |
| K7 | 744 | 대림 | [천장·바닥](https://commons.wikimedia.org/wiki/File:20260212_7호선_대림역_승강장.jpg) | [조명](photo-audit/k58.md#L210) |
| K7 | 745 | 남구로 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20260622_남구로역_승강장.jpg) | — |
| K7 | 746 | 가산디지털단지 | [천장·바닥](https://commons.wikimedia.org/wiki/File:20260212_7호선_가산디지털단지역_승강장.jpg) | — |
| K7 | 747 | 철산 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-747-Cheolsan-station-platform-20191023-161824.jpg) | — |
| K7 | 748 | 광명사거리 | [천장·바닥·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-748-Gwangmyeongsageori-station-platform-20191023-163306.jpg) | — |
| K7 | 749 | 천왕 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-749-Cheonwang-station-platform-20191023-165832.jpg) | — |
| K7 | 750 | 온수 | [띠·기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260622_7호선_온수역_승강장_장암방면.jpg) | — |
| K7 | 751 | 까치울 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Kkachiul_station_platform_20121030_1452.jpg) | — |
| K7 | 752 | 부천종합운동장 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20230629_부천종합운동장_7호선_승강장.jpg) | — |
| K7 | 753 | 춘의 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Chunui_Station_2.JPG) | [벽](photo-audit/k58.md#L219) |
| K7 | 754 | 신중동 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Sinjung-dong_Station_platform_20121030_1540.jpg) | — |
| K7 | 755 | 부천시청 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Bucheonsicheong-20121030-1.JPG) | — |
| K7 | 756 | 상동 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Sangdong-Seoul7-20121030-1.JPG) | — |
| K7 | 757 | 삼산체육관 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20241003_삼산체육관역_승강장.jpg) | — |
| K7 | 758 | 굴포천 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Gulpocheon-20121030-1.jpg) | — |
| K7 | 759 | 부평구청 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20230706_7호선_부평구청역_승강장.jpg) | — |
| K7 | 760 | 산곡 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20210522_산곡역.jpg) | — |
| K7 | 761 | 석남 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:20210522_7호선_석남역_승강장.jpg) | — |
| K8 | 804 | 별내 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:20240810_8호선_별내역_승강장.jpg) | — |
| K8 | 805 | 다산 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Dasan_station_platform.jpg) | — |
| K8 | 806 | 동구릉 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Donggureung_station_platform.jpg) | [격자](photo-audit/k58.md#L235) |
| K8 | 807 | 구리 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20240810_8호선_구리역_승강장.jpg) | 통로의 가로 등(18527, 4376, 29296, 18682) |
| K8 | 808 | 장자호수공원 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Jangja_Lake_Park_station_platform.jpg) | — |
| K8 | 809 | 암사역사공원 | [천장·바닥·루버·벽](https://commons.wikimedia.org/wiki/File:20240810_암사역사공원역_승강장.jpg) | — |
| K8 | 810 | 암사 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20240810_암사역_승강장.jpg) | — |
| K8 | 811 | 천호 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Seoul-metro-811-Cheonho-station-platform-20180914-133038.jpg) | — |
| K8 | 812 | 강동구청 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-812-Gangdong-gu-office-station-platform-20181125-124856.jpg) | — |
| K8 | 813 | 몽촌토성 | [띠·기둥 하단·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Seoul-metro-813-Mongchontoseong-station-platform-20181125-123038.jpg) | — |
| K8 | 814 | 잠실 | [띠·기둥 하단·골조·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20250708_8호선_잠실역_승강장.jpg) | — |
| K8 | 815 | 석촌 | [기둥 하단·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Seoul-metro-815-Seokchon-station-platform-20181125-115304.jpg) | — |
| K8 | 816 | 송파 | [천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20240902_송파역_승강장.jpg) | — |
| K8 | 817 | 가락시장 | [기둥 하단·천장·바닥·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-817-Garak-market-station-platform-20181124-162212.jpg) | — |
| K8 | 818 | 문정 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20250713_문정역_승강장.jpg) | — |
| K8 | 819 | 장지 | [기둥 하단·천장·바닥·조명·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-819-Jangji-station-platform-20181124-155732.jpg) | — |
| K8 | 820 | 복정 | [띠·기둥 하단·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:820_Bokjeong_Platform.JPG) | — |
| K8 | 821 | 남위례 | [기둥 하단·골조·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Namwirye_station_platform.jpg) | — |
| K8 | 822 | 산성 | [천장·바닥·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-821-Sanseong-station-platform-20181124-132048.jpg) | — |
| K8 | 823 | 남한산성입구 | [기둥 하단·천장·바닥·조명·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-822-Namhansanseong-station-platform-20181124-132444.jpg) | — |
| K8 | 824 | 단대오거리 | [천장·바닥·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-823-Dandaeogeori-station-platform-20181124-134354.jpg) | — |
| K8 | 825 | 신흥 | [천장·바닥·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-824-Sinheung-station-platform-20181124-142334.jpg) | — |
| K8 | 826 | 수진 | [기둥 하단·천장·바닥·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-825-Sujin-station-platform-20181124-143344.jpg) | — |
| K8 | 827 | 모란 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:20240902_8호선_모란역_승강장.jpg) | — |
| Ke | A01 | 서울역 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20260529_공항철도_서울역_종착역_승강장.jpg) | — |
| Ke | A02 | 공덕 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Q54272_Gongdeok_A05.JPG) | — |
| Ke | A03 | 홍대입구 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:20260829_인천국제공항철도_홍대입구역_승강장.jpg) | — |
| Ke | A04 | 디지털미디어시티 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Digital_Media_City_Station_20220701_011.jpg) | — |
| Ke | A042 | 마곡나루 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20260730_인천공항철도_마곡나루역_승강장.jpg) | — |
| Ke | A05 | 김포공항 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260618_인천국제공항철도_김포공항역_승강장.jpg) | — |
| Ke | A06 | 계양 | [골조·사재·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20250702_공항철도_계양역_승강장_2.jpg) | — |
| Ke | A07 | 검암 | [골조·사재·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20250703_검암역_승강장.jpg) | — |
| Ke | A071 | 청라국제도시 | [골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:청라국제도시역_승강장.jpg) | — |
| Ke | A072 | 영종 | [골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Yeongjong_Station_%282%29.JPG) | — |
| Ke | A08 | 운서 | [골조·사재·천장·바닥](https://commons.wikimedia.org/wiki/File:Unseo_station_platform_2026.jpg) | — |
| Ke | A09 | 공항화물청사 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:AREX-Incheon_International_Airport_Cargo_Terminal_Stn-Platform_No_2-2.jpg) | — |
| Ke | A10 | 인천공항1터미널 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:202403_AREX_Local_Platform_1,2_of_Incheon_International_Airport_Terminal_1_Station.jpg) | [격자](photo-audit/airport.md#L40) |
| Ke | A11 | 인천공항2터미널 | [천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Q31178924_ICN_Terminal_2_02.jpg) | [격자](photo-audit/airport.md#L41) |
| Kb | I201 | 검단오류 | [골조·천장·바닥·조명](https://commons.wikimedia.org/wiki/File:Q20823454_Geomdan_Oryu_A02.jpg) | — |
| Kb | I202 | 왕길 | [골조·천장·바닥·조명](https://commons.wikimedia.org/wiki/File:Q20823455_Wangil_A02.jpg) | — |
| Kb | I203 | 검단사거리 | [천장·바닥·조명·벽](https://m.blog.naver.com/digmon2001/220933033619) | — |
| Kb | I204 | 마전 | [천장·바닥·조명·벽](https://m.blog.naver.com/digmon2001/220933025002) | — |
| Kb | I205 | 완정 | [바닥·벽](https://www.youtube.com/watch?v=D0nF5q4J4-s&t=558s) | — |
| Kb | I206 | 독정 | [천장·바닥·조명·벽](https://m.blog.naver.com/digmon2001/220846722996) | — |
| Kb | I207 | 검암 | [골조·천장·바닥·조명](https://commons.wikimedia.org/wiki/File:Q54257_Geomam_B02.jpg) | — |
| Kb | I208 | 검바위 | [골조·천장·바닥·조명](https://commons.wikimedia.org/wiki/File:Q20823461_Geombawi_A02.jpg) | — |
| Kb | I209 | 아시아드경기장 | [천장·바닥·조명·벽](https://m.blog.naver.com/digmon2001/220846654605) | — |
| Kb | I210 | 서해구청 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20260702_서해구청역_승강장.jpg) | — |
| Kb | I211 | 가정 | [기둥 하단·천장·바닥·조명·단면·기둥색·벽](https://m.blog.naver.com/digmon2001/220795911508) | — |
| Kb | I212 | 가정중앙시장 | [천장·바닥·조명·벽](https://m.blog.naver.com/digmon2001/220846627406) | — |
| Kb | I213 | 석남 | [천장·바닥·조명·벽](https://m.blog.naver.com/ndh7782/222151527545) | — |
| Kb | I214 | 서부여성회관 | [천장·바닥·조명·벽](https://m.blog.naver.com/digmon2001/220808297429) | — |
| Kb | I215 | 인천가좌 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:Q20823470_Incheon_Gajwa_A02.jpg) | — |
| Kb | I216 | 가재울 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Q20823471_Gajaeul_A02.jpg) | — |
| Kb | I217 | 주안국가산단 | [천장·바닥·조명](https://m.blog.naver.com/digmon2001/220807420027) | — |
| Kb | I218 | 주안 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Q497944_Juan_A02.jpg) | — |
| Kb | I219 | 시민공원 | [천장·바닥·조명·벽](https://m.blog.naver.com/j0508jh/221223890877) | — |
| Kb | I220 | 석바위시장 | [천장·바닥·조명·벽](https://m.blog.naver.com/digmon2001/220806451550) | — |
| Kb | I221 | 인천시청 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:Q491008_Incheon_city_hall_A04.jpg) | — |
| Kb | I222 | 석천사거리 | [천장·바닥·조명·벽](https://m.blog.naver.com/digmon2001/220796733830) | — |
| Kb | I223 | 모래내시장 | [천장·바닥·조명·벽](https://m.blog.naver.com/digmon2001/220796744209) | — |
| Kb | I224 | 만수 | [천장·바닥·조명·벽](https://m.blog.naver.com/digmon2001/220796756895) | — |
| Kb | I225 | 남동구청 | [천장·바닥·조명·벽](https://m.blog.naver.com/digmon2001/220796783772) | — |
| Kb | I226 | 인천대공원 | [천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Q20823480_Incheon_grand_park_station_platform.jpg) | — |
| Kb | I227 | 운연 | [골조·천장·바닥·조명](https://commons.wikimedia.org/wiki/File:Q20823481_Unyeon_A03.jpg) | — |
| Ka | I107 | 검단호수공원 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20250702_검단호수공원역_승강장.jpg) | — |
| Ka | I108 | 신검단중앙 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20250702_신검단중앙역_승강장.jpg) | — |
| Ka | I109 | 아라 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20250702_아라역_승강장.jpg) | — |
| Ka | I110 | 계양 | [골조·사재·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20250702_인천1호선_계양역_승강장.jpg) | — |
| Ka | I111 | 귤현 | [천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:인천지하철1호선_귤현역_하선_승강장.jpg) | — |
| Ka | I112 | 박촌 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:ITC-Bakchon_Stn-Platform.jpg) | — |
| Ka | I113 | 임학 | [천장·바닥·조명·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:Incheon_Rapid_Transit_1_Imhak_Station_Platform.jpg) | — |
| Ka | I114 | 계산 | [천장·바닥·조명·벽](https://m.blog.naver.com/overroad89/220714126571) | — |
| Ka | I115 | 경인교대입구 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Gyeongin_National_University_of_Education_Station_3.JPG) | — |
| Ka | I116 | 작전 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Q490985_Jakjeon_A02.JPG) | — |
| Ka | I117 | 갈산 | [천장·바닥·조명·벽](https://m.blog.naver.com/digmon2001/220142056753) | — |
| Ka | I118 | 부평구청 | [천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20230706_인천_1호선_부평구청역_승강장.jpg) | — |
| Ka | I119 | 부평시장 | [천장·바닥·조명·벽](https://m.blog.naver.com/digmon2001/50191711654) | — |
| Ka | I120 | 부평 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:20250703_인천1호선_부평역_승강장.jpg) | — |
| Ka | I121 | 동수 | [천장·바닥·조명·벽](https://m.blog.naver.com/digmon2001/220648692933) | — |
| Ka | I122 | 부평삼거리 | [천장·바닥·조명·벽](https://m.blog.naver.com/digmon2001/220701418348) | — |
| Ka | I123 | 간석오거리 | [천장·조명](https://commons.wikimedia.org/wiki/File:간석오거리역_스크린도어.jpg) | — |
| Ka | I124 | 인천시청 | [천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Q491008_Incheon_city_hall_A02.jpg) | — |
| Ka | I125 | 예술회관 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Q491210_Arts_Center_Station_A02.jpg) | — |
| Ka | I126 | 인천터미널 | [기둥 하단·천장·바닥·조명·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:인천터미널역_지하_플랫폼_탑승지역.jpg) | — |
| Ka | I127 | 문학경기장 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:IRTC_Incheon_Subway_Line_1_Munhak_Sports_Complex_Station.jpg) | — |
| Ka | I128 | 선학 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:IRTC_Seonhak_Station.jpg) | — |
| Ka | I129 | 신연수 | [띠·기둥 하단·천장·바닥·조명·단면·기둥색](https://m.blog.naver.com/digmon2001/220496787292) | — |
| Ka | I130 | 원인재 | [천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20230708_인천_1호선_원인재역_승강장.jpg) | — |
| Ka | I131 | 동춘 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Dongchun_Stn._Platform.jpg) | — |
| Ka | I132 | 동막 | [천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Q491237_Dongmak_A02.jpg) | — |
| Ka | I133 | 캠퍼스타운 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Campus_Town_Station_20150304_135901.jpg) | — |
| Ka | I134 | 테크노파크 | [띠·기둥 하단·천장·바닥·조명·단면·기둥색](https://m.blog.naver.com/digmon2001/220373106625) | — |
| Ka | I135 | 지식정보단지 | [띠·기둥 하단·천장·바닥·조명·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:ITC-BIT_Zone_Stn-Platform.jpg) | — |
| Ka | I136 | 인천대입구 | [천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20230706_인천대입구역_승강장.jpg) | — |
| Ka | I137 | 센트럴파크 | [천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Central_Park_Stn._Platform.jpg) | — |
| Ka | I138 | 국제업무지구 | [띠·기둥 하단·천장·바닥·조명·단면·기둥색](https://m.blog.naver.com/digmon2001/220373141734) | — |
| Ka | I139 | 송도달빛축제공원 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:인천지하철1호선_송도달빛축제공원역_하선_승강장_전경.jpg) | — |
| K9 | 901 | 개화 | [골조·사재·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260618_개화역_승강장.jpg) | [조명](photo-audit/airport.md#L132) |
| K9·K9X | 902 | 김포공항 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:202403_AREX_and_L9_Eastbound_Platform_of_Gimpo_International_Airport_Station.jpg) | — |
| K9·K9X | 903 | 공항시장 | [기둥 하단·천장·바닥·조명·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:20260721_공항시장역_승강장.jpg) | — |
| K9·K9X | 904 | 신방화 | [기둥 하단·천장·바닥·조명·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:20260721_신방화역_승강장.jpg) | — |
| K9·K9X | 905 | 마곡나루 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260730_9호선_마곡나루역_승강장.jpg) | — |
| K9·K9X | 906 | 양천향교 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:906_Yangcheon_Hyanggyo_Platform.JPG) | — |
| K9·K9X | 907 | 가양 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20250702_가양역_승강장.jpg) | — |
| K9·K9X | 908 | 증미 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Q59989_Jeungmi_A02.JPG) | — |
| K9·K9X | 909 | 등촌 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20250702_등촌역_승강장.jpg) | — |
| K9·K9X | 910 | 염창 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Yeomchang_Station_Platform.jpg) | — |
| K9·K9X | 911 | 신목동 | [천장·바닥·조명·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:20260728_신목동역_승강장.jpg) | — |
| K9·K9X | 912 | 선유도 | [기둥 하단·천장·바닥·조명·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-line-9-912-Seonyudo-station-platform-20180914-155830.jpg) | — |
| K9·K9X | 913 | 당산 | [기둥 하단·골조·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260730_9호선_당산역_승강장.jpg) | — |
| K9·K9X | 914 | 국회의사당 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260809_국회의사당역_승강장.jpg) | — |
| K9·K9X | 915 | 여의도 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:20260712_9호선_여의도역_승강장.jpg) | — |
| K9·K9X | 916 | 샛강 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20250824_9호선_샛강역_승강장.jpg) | — |
| K9·K9X | 917 | 노량진 | [띠·기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260905_9호선_노량진역_승강장.jpg) | — |
| K9·K9X | 918 | 노들 | [기둥 하단·천장·바닥·조명·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:Q60049_Nodeul_A02.jpg) | — |
| K9·K9X | 919 | 흑석 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Q52307_Heukseok_A02.jpg) | — |
| K9·K9X | 920 | 동작 | [천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20250721_9호선_동작역_급행_일반_승강장.jpg) | — |
| K9·K9X | 921 | 구반포 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20240611_구반포역_승강장.jpg) | — |
| K9·K9X | 922 | 신반포 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20240611_신반포역_승강장.jpg) | — |
| K9·K9X | 923 | 고속터미널 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:20250906_9호선_고속터미널역_승강장.jpg) | — |
| K9·K9X | 924 | 사평 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20260513_사평역_승강장.jpg) | — |
| K9·K9X | 925 | 신논현 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:20260814_9호선_신논현역_승강장_및_스크린도어.jpg) | — |
| K9·K9X | 926 | 언주 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Eonju_Station_20150328_141133947.JPG) | — |
| K9·K9X | 927 | 선정릉 | [천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20250721_9호선_선정릉역_승강장.jpg) | — |
| K9·K9X | 928 | 삼성중앙 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Samseong_Jungang_Station_20150328_144538418.JPG) | — |
| K9·K9X | 929 | 봉은사 | [천장·바닥·조명·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:20260830_봉은사역_승강장.jpg) | — |
| K9·K9X | 930 | 종합운동장 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20250705_9호선_종합운동장역_승강장.jpg) | — |
| K9·K9X | 931 | 삼전 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:931_Samjeon_Platform.jpg) | — |
| K9·K9X | 932 | 석촌고분 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Seokchon_Gobun_Station_2.JPG) | — |
| K9·K9X | 933 | 석촌 | [천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20240902_석촌역_9호선_승강장.jpg) | — |
| K9·K9X | 934 | 송파나루 | [천장·바닥·조명·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:934_Songpanaru_platform.jpg) | — |
| K9·K9X | 935 | 한성백제 | [기둥 하단·천장·바닥·조명·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:935_Hansung_Baekje_platform.jpg) | — |
| K9·K9X | 936 | 올림픽공원 | [기둥 하단·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:936_Olympic_Park_Platform_line9.jpg) | — |
| K9·K9X | 937 | 둔촌오륜 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:937_Dunchon_Oryun_Platform.jpg) | — |
| K9·K9X | 938 | 중앙보훈병원 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:938_VHS_Medical_Center_Down_train_Platform.jpg) | — |
| Kj·KjD | U110 | 발곡 | [골조·천장·바닥](https://t1.daumcdn.net/cfile/tistory/242A474B52ED2B4A04) | — |
| Kj·KjD | U111 | 회룡 | [골조·천장](https://t1.daumcdn.net/cfile/tistory/2723AC4B52ED2B3133) | — |
| Kj·KjD | U112 | 범골 | [골조](https://t1.daumcdn.net/cfile/tistory/2344804952ED2B6706) | — |
| Kj·KjD | U113 | 경전철의정부 | [골조·바닥·벽](https://t1.daumcdn.net/cfile/tistory/22132A4B52ED2B5E0B) | — |
| Kj·KjD | U114 | 의정부시청 | [골조·바닥](https://t1.daumcdn.net/cfile/tistory/2171D44952ED2B7620) | — |
| Kj·KjD | U115 | 흥선 | [골조·천장](https://t1.daumcdn.net/cfile/tistory/2754BE4952ED2B6C01) | — |
| Kj·KjD | U117 | 의정부중앙 | [골조·바닥·벽](https://t1.daumcdn.net/cfile/tistory/264FFE4952ED2B9603) | [격자](photo-audit/light-rail.md#L28) |
| Kj·KjD | U118 | 동오 | [골조·바닥·벽](https://t1.daumcdn.net/cfile/tistory/27557E4952ED2B8601) | — |
| Kj·KjD | U119 | 새말 | [골조·바닥](https://t1.daumcdn.net/cfile/tistory/243C6C4C52ED2D4A14) | — |
| Kj·KjD | U120 | 경기도청북부청사 | [골조·바닥·벽](https://t1.daumcdn.net/cfile/tistory/2630774952ED2BA434) | — |
| Kj·KjD | U121 | 효자 | [골조·바닥](https://t1.daumcdn.net/cfile/tistory/261F164C52ED2D5C1D) | — |
| Kj·KjD | U122 | 곤제 | [골조·바닥·벽](https://t1.daumcdn.net/cfile/tistory/225B0D4C52ED2D5333) | [격자](photo-audit/light-rail.md#L33) |
| Kj·KjD | U123 | 어룡 | [골조·바닥](https://t1.daumcdn.net/cfile/tistory/2670CF4552ED2D7033) | [격자](photo-audit/light-rail.md#L34) |
| Kj·KjD | U124 | 송산 | [골조·천장·바닥](https://t1.daumcdn.net/cfile/tistory/220E304552ED2D6805) | — |
| Kj·KjD | U125 | 탑석 | [골조·바닥·벽](https://t1.daumcdn.net/cfile/tistory/235EE54552ED2D7B11) | [격자](photo-audit/light-rail.md#L36) |
| KjD | 임시 | 차량기지임시승강장 | [골조·천장·바닥](https://image.edaily.co.kr/images/Photo/files/NP/S/2021/11/PS21110300975.jpg) | — |
| Kk | Y110 | 기흥 | [골조·사재·천장·바닥](https://commons.wikimedia.org/wiki/File:Giheung-y-s.JPG) | — |
| Kk | Y111 | 강남대 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Gangnam_university-s.jpg) | — |
| Kk | Y112 | 지석 | [골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Jiseok-s.JPG) | — |
| Kk | Y113 | 어정 | [골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Eojeong-s.JPG) | [격자](photo-audit/light-rail.md#L48) |
| Kk | Y114 | 동백 | [골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Dongbaek-s.JPG) | — |
| Kk | Y115 | 초당 | [골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Chodang-s.JPG) | — |
| Kk | Y116 | 삼가 | [골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Samga-s.JPG) | — |
| Kk | Y117 | 시청·용인대 | [골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Sicheongyongindae-s.JPG) | — |
| Kk | Y118 | 명지대 | [골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Myeongjidae-s.JPG) | — |
| Kk | Y119 | 김량장 | [골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Gimnyangjang-s.JPG) | — |
| Kk | Y120 | 용인중앙시장 | [골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Undongjangsongdamdae-s.JPG) | — |
| Kk | Y121 | 고진 | [골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Gojin-s.JPG) | [격자](photo-audit/light-rail.md#L56) |
| Kk | Y122 | 보평 | [골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Bopyeong-s.JPG) | — |
| Kk | Y123 | 둔전 | [골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Dunjeon-s.JPG) | — |
| Kk | Y124 | 전대·에버랜드 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:Jeondae_Everland-s.jpg) | — |
| Kl | S110 | 북한산우이 | [천장·조명·벽](https://commons.wikimedia.org/wiki/File:Bukhansan_Ui_Station_Platform_1.jpg) | — |
| Kl | S111 | 솔밭공원 | [천장·바닥·조명·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:Solbat_Park_Station_Platform_1.jpg) | — |
| Kl | S112 | 4.19민주묘지 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:April_19th_National_Cemetery_Station_Platform_1.jpg) | — |
| Kl | S113 | 가오리 | [바닥·벽](https://www.youtube.com/watch?v=aDO82uHJgZQ&t=1092s) | — |
| Kl | S114 | 화계 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Hwagye_Platform.jpg) | — |
| Kl | S115 | 삼양 | [바닥·벽](https://www.youtube.com/watch?v=aDO82uHJgZQ&t=894s) | — |
| Kl | S116 | 삼양사거리 | [조명](https://commons.wikimedia.org/wiki/File:Samyang_Sageori_Station_Screendoor_1.jpg) | — |
| Kl | S117 | 솔샘 | [벽](https://commons.wikimedia.org/wiki/File:Solsaem_Station_1.jpg) | — |
| Kl | S118 | 북한산보국문 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Bukhansan_Bogungmun_Station_Platform_1.jpg) | — |
| Kl | S119 | 정릉 | [바닥·조명](https://commons.wikimedia.org/wiki/File:Jeongneung_Station_Platform_1.jpg) | — |
| Kl | S120 | 성신여대입구 | [벽](https://www.youtube.com/watch?v=aDO82uHJgZQ&t=240s) | — |
| Kl | S121 | 보문 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:Ui_Bomun_Platform.jpg) | — |
| Kl | S122 | 신설동 | [조명](https://commons.wikimedia.org/wiki/File:Sinseol-dong_Station_Ui_LRT_Screendoor_1.jpg) | [벽](photo-audit/light-rail.md#L79) |
| Km | G100 | 양촌 | [골조·천장·바닥·조명](https://commons.wikimedia.org/wiki/File:양촌역_승강장.png) | — |
| Km | G101 | 구래 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:구래역_승강장.png) | — |
| Km | G102 | 마산 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:김포마산역_승강장.png) | — |
| Km | G103 | 장기 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:장기역_승강장.png) | — |
| Km | G104 | 운양 | [골조·천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:운양역_승강장.png) | — |
| Km | G105 | 걸포북변 | [천장·바닥·조명·루버·벽](https://commons.wikimedia.org/wiki/File:걸포북변역_승강장.png) | — |
| Km | G106 | 사우 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:GimpoGoldline-Sau_Station-Platform.jpg) | — |
| Km | G107 | 풍무 | [천장·바닥·조명·루버·벽](https://commons.wikimedia.org/wiki/File:풍무역_승강장.png) | — |
| Km | G108 | 고촌 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:김포고촌역_승강장.png) | — |
| Km | G109 | 김포공항 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:20260618_김포_도시철도_김포공항역_승강장.jpg) | — |
| Kn | S401 | 샛강 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20220529_신림선_샛강역_승강장.jpg) | — |
| Kn | S402 | 대방 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:20260628_신림선_대방역_승강장.jpg) | — |
| Kn | S403 | 서울지방병무청 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20220531_서울지방병무청역_승강장.jpg) | — |
| Kn | S404 | 보라매 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20220528_신림선_보라매역_승강장.jpg) | — |
| Kn | S405 | 보라매공원 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20220528_보라매공원역_승강장.jpg) | — |
| Kn | S406 | 보라매병원 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20220531_보라매병원역_승강장.jpg) | — |
| Kn | S407 | 당곡 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20220531_당곡역_승강장.jpg) | — |
| Kn | S408 | 신림 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20250706_신림선_신림역_승강장.jpg) | — |
| Kn | S409 | 서원 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:20220529_서원역_승강장.jpg) | — |
| Kn | S410 | 서울대벤처타운 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:20220528_서울대벤처타운역_승강장.jpg) | — |
| Kn | S411 | 관악산 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Gwanaksan_station_platform.jpg) | — |
| Kp | 101 | 인천공항1터미널 | [골조·천장·바닥](https://commons.wikimedia.org/wiki/File:Incheon_Airport_Maglev_Station_Platform.jpg) | — |
| Kp | 102 | 장기주차장 | [처마](https://commons.wikimedia.org/wiki/File:Long_Term_Parking_Station.jpg) | — |
| Kp | 103 | 합동청사 | [처마](https://commons.wikimedia.org/wiki/File:Administration_Complex_Station.jpg) | [조명](photo-audit/light-rail.md#L126) |
| Kp | 104 | 파라다이스시티 | [골조·천장·바닥·조명](https://commons.wikimedia.org/wiki/File:StationParadiseCity.jpg) | [기둥 하단·단면·기둥색](photo-audit/light-rail.md#L127) |
| Kp | 105 | 워터파크 | [골조·천장·조명](https://t1.daumcdn.net/cfile/tistory/99E256395A40A8DC14) | — |
| Kp | 106 | 용유 | [처마](https://commons.wikimedia.org/wiki/File:Yongyu_Maglev_Station.jpg) | — |
| Kc·KcS·KcN | K335 | 문산 | [기둥 하단·골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:K335_Munsan_Platform_1.JPG) | — |
| Kc·KcS | K334 | 파주 | [기둥 하단·골조·사재·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Paju-pf.jpg) | — |
| Kc·KcS | K333 | 월롱 | [골조·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:월롱역_승강장.png) | — |
| Kc·KcS | K331 | 금촌 | [기둥 하단·골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Q59875_Geumchon_A02-b.jpg) | — |
| Kc·KcS | K330 | 금릉 | [기둥 하단·골조·천장·바닥·단면·기둥색](https://m.blog.naver.com/qkrtmdwns0x/221176102024) | — |
| Kc·KcS | K329 | 운정 | [골조·천장·바닥·기둥색](https://commons.wikimedia.org/wiki/File:Unjeong-pf.jpg) | — |
| Kc·KcS | K328 | 야당 | [골조·천장·바닥·기둥색](https://commons.wikimedia.org/wiki/File:Yadang_Station_%281%29.JPG) | — |
| Kc·KcS | K327 | 탄현 | [기둥 하단·골조·천장·단면·기둥색](https://m.blog.naver.com/stculture09/220243515731) | — |
| Kc·KcS | K326 | 일산 | [기둥 하단·골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20231003_일산역_승강장.jpg) | — |
| Kc·KcS | K325 | 풍산 | [골조·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260704_풍산역_승강장.jpg) | — |
| Kc·KcS | K324 | 백마 | [기둥 하단·천장·바닥·조명·격자·기둥색](https://commons.wikimedia.org/wiki/File:20260704_백마역_승강장.jpg) | — |
| Kc·KcS | K323 | 곡산 | [골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260704_곡산역_승강장.jpg) | — |
| Kc·KcS | K322 | 대곡 | [기둥 하단·골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260703_경의중앙선,_서해선_대곡역_승강장.jpg) | — |
| Kc·KcS | K321 | 능곡 | [띠·골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20210413_능곡역_승강장.jpg) | — |
| Kc·KcS | K320 | 행신 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:행신역_경의중앙선_승강장_2.jpg) | — |
| Kc·KcS | K319 | 강매 | [골조·사재·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260704_강매역_승강장.jpg) | — |
| Kc·KcS | K318 | 한국항공대 | [골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260703_한국항공대역_승강장.jpg) | — |
| Kc·KcS | K317 | 수색 | [골조·천장·처마·바닥·단면·기둥색](https://m.blog.naver.com/gbus909/223997847661) | — |
| Kc·KcS | K316 | 디지털미디어시티 | [골조·천장·조명](https://commons.wikimedia.org/wiki/File:디지털미디어시티역_경의중앙선_승강장.jpg) | — |
| Kc | K315 | 가좌 | [천장·바닥·조명·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:Korail-K315-Gajwa-station-platform-3-20191021-104216.jpg) | — |
| Kc | K314 | 홍대입구 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:20260429_경의중앙선_홍대입구역_승강장.jpg) | — |
| Kc | K313 | 서강대 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Sogang_University_Station_20140317_105350.jpg) | — |
| Kc | K312 | 공덕 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Q54272_Gongdeok_A03.JPG) | — |
| Kc | K311 | 효창공원앞 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Q487828_Hyochang_Park_B02.jpg) | — |
| Kc | K110 | 용산 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:용산역_평면환승.jpg) | — |
| Kc | K111 | 이촌 | [띠·기둥 하단·골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Q58957_Ichon_A04.JPG) | — |
| Kc | K112 | 서빙고 | [띠·골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:202403_Platform_1_of_Seobinggo_Station.jpg) | — |
| Kc | K113 | 한남 | [기둥 하단·골조·천장·바닥·단면·기둥색·창벽](https://commons.wikimedia.org/wiki/File:Korail-K113-Hannam-station-platform-20191023-095108.jpg) | — |
| Kc | K114 | 옥수 | [골조·사재·천장·바닥](https://commons.wikimedia.org/wiki/File:Oksu_Station_%28Gyeongui_Jungang_Line%29_20220430_002.jpg) | — |
| Kc | K115 | 응봉 | [골조·사재·천장·바닥](https://commons.wikimedia.org/wiki/File:Korail-K115-Eungbong-station-platform-20191023-100414.jpg) | — |
| Kc | K116 | 왕십리 | [골조·천장·바닥·조명·격자·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260719_경의중앙선_왕십리역_승강장.jpg) | — |
| Kc | K117 | 청량리 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Q20417_Cheongnyangni_B02.JPG) | — |
| Kc | K118 | 회기 | [기둥 하단·골조·천장·바닥·조명·기둥색](https://commons.wikimedia.org/wiki/File:20260801_경의중앙선_회기역_승강장.jpg) | — |
| Kc | K119 | 중랑 | [골조·천장·바닥](https://commons.wikimedia.org/wiki/File:20240825_중랑역_승강장.jpg) | — |
| Kc | K120 | 상봉 | [골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260729_경의중앙선_상봉역_승강장.jpg) | — |
| Kc | K121 | 망우 | [골조·천장·바닥·벽](https://commons.wikimedia.org/wiki/File:Q49994_Mangu_A03.JPG) | — |
| Kc | K122 | 양원 | [기둥 하단·골조·천장·바닥·조명·단면·기둥색](https://m.blog.naver.com/j0508jh/222201676086) | — |
| Kc | K123 | 구리 | [골조·천장·바닥](https://commons.wikimedia.org/wiki/File:20240810_경의중앙선_구리역_승강장.jpg) | — |
| Kc | K124 | 도농 | [골조·천장·바닥](https://commons.wikimedia.org/wiki/File:Donong_Station_20221228_005.jpg) | — |
| Kc | K125 | 양정 | [골조·천장·바닥·조명·기둥색·벽](https://m.blog.naver.com/stculture09/221510629496) | [사재](photo-audit/northeast.md#L74) |
| Kc | K126 | 덕소 | [띠·기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20240921_덕소역_승강장.jpg) | — |
| Kc | K127 | 도심 | [골조·천장·바닥·단면·기둥색](https://m.blog.naver.com/overroad89/220538585111) | — |
| Kc | K128 | 팔당 | [골조·사재·천장·단면·기둥색](https://commons.wikimedia.org/wiki/File:K128_Paldang_02.jpg) | — |
| Kc | K129 | 운길산 | [골조·사재·바닥·단면·기둥색](https://m.blog.naver.com/sykongpocket/221211154875) | — |
| Kc | K130 | 양수 | [골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Platform_of_Yangsu_station.jpg) | — |
| Kc | K131 | 신원 | [띠·골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:K131_Sinwon_03.jpg) | — |
| Kc | K132 | 국수 | [골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:K132_Guksu_04.jpg) | — |
| Kc | K133 | 아신 | [골조·천장·바닥·조명·단면·기둥색](https://m.blog.naver.com/stculture09/221893452970) | [사재](photo-audit/northeast.md#L82) |
| Kc | K134 | 오빈 | [골조·천장·바닥·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:K134_Obin_04.jpg) | [사재](photo-audit/northeast.md#L83) |
| Kc | K135 | 양평 | [골조·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:K135_Yangpyeong_04.jpg) | — |
| Kc | K136 | 원덕 | [띠·기둥 하단·골조·천장·바닥·단면·기둥색](https://m.blog.naver.com/stculture09/220970737098) | — |
| Kc | K137 | 용문 | [골조·천장·바닥·조명·단면·기둥색](https://m.blog.naver.com/legodosa23/224024056524) | — |
| Kc | K138 | 지평 | [골조·천장·처마·바닥·기둥색](https://m.blog.naver.com/gbus909/223840276594) | — |
| KcS | P314 | 신촌 | [천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Korail-P314-Sinchon-station-platform-20191022-182627.jpg) | — |
| KcS | P313 | 서울역 | [기둥 하단·골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Korail-P313-Seoul-station-platform-20191021-112212.jpg) | — |
| KcN | K336 | 운천 | [골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:파주운천역_승강장.png) | — |
| KcN·KcD | K337 | 임진강 | [골조·천장·바닥·단면·기둥색](https://m.blog.naver.com/plmokmijn456/224205962043) | — |
| KcD | K338 | 도라산 | [골조·천장·바닥·단면·기둥색](https://m.blog.naver.com/mariokart01/224125902375) | — |
| Kf | K117 | 청량리 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://m.blog.naver.com/sindorimstation/224512616240) | — |
| Kf | K118 | 회기 | [기둥 하단·골조·천장·바닥·조명·기둥색](https://commons.wikimedia.org/wiki/File:20260801_경의중앙선_회기역_승강장.jpg) | — |
| Kf | K119 | 중랑 | [골조·천장·바닥·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:Korail-K119-Jungnang-station-platform-1-20191023-121426.jpg) | — |
| Kf·KfG | K120 | 상봉 | [골조·천장·바닥](https://commons.wikimedia.org/wiki/File:20260729_경춘선_상봉역_승강장.jpg) | — |
| Kf·KfG | K121 | 망우 | [기둥 하단·천장·바닥·단면·기둥색](https://m.blog.naver.com/sykongpocket/220940357274) | — |
| Kf·KfG | P122 | 신내 | [기둥 하단·골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Sinnae_Station_20131228_104612.JPG) | — |
| Kf·KfG | P123 | 갈매 | [골조·천장·바닥·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:Galmae_Station_20131228_111558.JPG) | — |
| Kf·KfG | P124 | 별내 | [골조·천장·바닥](https://commons.wikimedia.org/wiki/File:20240921_경춘선_별내역_승강장.jpg) | — |
| Kf·KfG | P125 | 퇴계원 | [골조·천장·바닥](https://commons.wikimedia.org/wiki/File:20240921_퇴계원역_승강장.jpg) | — |
| Kf·KfG | P126 | 사릉 | [골조·천장·바닥·단면·기둥색](https://m.blog.naver.com/sykongpocket/221173738332) | — |
| Kf·KfG | P127 | 금곡 | [골조·사재·바닥·기둥색](https://commons.wikimedia.org/wiki/File:금곡역_승강장.jpg) | — |
| Kf·KfG | P128 | 평내호평 | [골조·사재·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Pyeongnae-Hopyeong_Station_2.JPG) | — |
| Kf·KfG | P129 | 천마산 | [사재·천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:천마산역_승강장.jpg) | — |
| Kf·KfG | P130 | 마석 | [골조·사재·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20240921_마석역_승강장.jpg) | — |
| Kf·KfG | P131 | 대성리 | [골조·천장·바닥·조명·기둥색](https://commons.wikimedia.org/wiki/File:20211107_대성리역_승강장.jpg) | — |
| Kf·KfG | P132 | 청평 | [띠·골조·사재·천장·바닥·기둥색](https://commons.wikimedia.org/wiki/File:청평역_승강장.png) | — |
| Kf·KfG | P133 | 상천 | [띠·골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:상천역_승강장.png) | [처마](photo-audit/northeast.md#L119) |
| Kf·KfG | P134 | 가평 | [기둥 하단·골조·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:가평역_승강장.png) | — |
| Kf·KfG | P135 | 굴봉산 | [바닥·벽](https://commons.wikimedia.org/wiki/File:굴봉산역_승강장과_터널_2.JPG) | — |
| Kf·KfG | P136 | 백양리 | [골조·사재·천장·바닥·단면·기둥색](https://m.blog.naver.com/cho040705/221764486737) | — |
| Kf·KfG | P137 | 강촌 | [골조·천장·바닥·단면·기둥색](https://m.blog.naver.com/cho040705/221764486737) | [사재](photo-audit/northeast.md#L123) |
| Kf·KfG | P138 | 김유정 | [골조·사재·천장·처마·바닥·기둥색](https://commons.wikimedia.org/wiki/File:김유정역_승강장.JPG) | — |
| Kf·KfG | P139 | 남춘천 | [골조·사재·천장·바닥·단면·기둥색](https://m.blog.naver.com/ferrovia/70108691765) | — |
| Kf·KfG | P140 | 춘천 | [골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Q49994_Chuncheon_A02.JPG) | — |
| KfG | 119 | 광운대 | [골조·천장·바닥·단면·기둥색](https://m.blog.naver.com/izoa0486/220894563766) | [처마](photo-audit/northeast.md#L127) |
| Kd | K209 | 청량리 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20201017_수인분당선_청량리역_승강장.jpg) | — |
| Kd | K210 | 왕십리 | [천장·바닥·조명·격자·단면·기둥색](https://commons.wikimedia.org/wiki/File:202403_Bundang_Line_Platform_of_Wangsimni_Station.jpg) | — |
| Kd | K211 | 서울숲 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:20260505_서울숲역_승강장.jpg) | — |
| Kd | K212 | 압구정로데오 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20260813_압구정로데오역_승강장.jpg) | — |
| Kd | K213 | 강남구청 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20250709_수인분당선_강남구청역_승강장.jpg) | — |
| Kd | K214 | 선정릉 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:20260505_수인분당선_선정릉역_승강장.jpg) | — |
| Kd | K215 | 선릉 | [띠·기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260730_수인분당선_선릉역_승강장.jpg) | — |
| Kd | K216 | 한티 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K216-Hanti-station-platform-20181121-153334.jpg) | — |
| Kd | K217 | 도곡 | [띠·기둥 하단·천장·바닥·조명·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:Dogok_Station_4.JPG) | — |
| Kd | K218 | 구룡 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K218-Guryong-station-platform-20181124-121206.jpg) | — |
| Kd | K219 | 개포동 | [띠·천장·바닥·조명·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K219-Gaepo-dong-station-platform-20181124-114118.jpg) | — |
| Kd | K220 | 대모산입구 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K220-Daemosan-station-platform-20181124-121638.jpg) | — |
| Kd | K221 | 수서 | [띠·기둥 하단·천장·바닥·조명·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K221-Suseo-station-platform-20181123-161126.jpg) | — |
| Kd | K222 | 복정 | [천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20250713_수인분당선_복정역_승강장.jpg) | — |
| Kd | K223 | 가천대 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K223-Gachon-university-station-platform-20181124-152922.jpg) | — |
| Kd | K224 | 태평 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Q46180_Taepyeong_B04.jpg) | 선로와 나란한 짧은 등(561, 4233, 30460, 32722, 40018) |
| Kd | K225 | 모란 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:20240902_수인분당선_모란역_승강장.jpg) | — |
| Kd | K226 | 야탑 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Q46186_Yatap_A02.JPG) | [단면](photo-audit/south.md#L40) |
| Kd | K227 | 이매 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20240429_수인분당선_이매역_승강장.jpg) | — |
| Kd | K228 | 서현 | [띠·기둥 하단·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:서현역_승강장.jpg) | — |
| Kd | K229 | 수내 | [띠·기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260707_수내역_승강장.jpg) | — |
| Kd | K230 | 정자 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Q31038_Jeongja_C02.jpg) | — |
| Kd | K231 | 미금 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:K231_Migeum_02.jpg) | — |
| Kd | K232 | 오리 | [띠·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20250713_오리역_승강장.jpg) | — |
| Kd | K233 | 죽전 | [기둥 하단·골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20250713_죽전역_승강장.jpg) | — |
| Kd | K234 | 보정 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:K234_bojeong_04.jpg) | — |
| Kd | K235 | 구성 | [기둥 하단·천장·바닥·조명·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:K235_guseong_03.jpg) | — |
| Kd | K236 | 신갈 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:K236_singal_02.jpg) | — |
| Kd | K237 | 기흥 | [천장·바닥·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:K237_gihung_05.jpg) | — |
| Kd | K238 | 상갈 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://m.blog.naver.com/valiant_story/20200419426) | [벽](photo-audit/south.md#L52) |
| Kd | K239 | 청명 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:K239_Cheongmyeong02.jpg) | — |
| Kd | K240 | 영통 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://m.blog.naver.com/urban_ist/140174551356) · [벽](https://commons.wikimedia.org/wiki/File:K240Yeongtong.jpg) | — |
| Kd | K241 | 망포 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:K241_Mangpo_Platform_for_Wangsimni.JPG) | — |
| Kd | K242 | 매탄권선 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Maetangwonseon_Station_20131130_084805.jpg) | — |
| Kd | K243 | 수원시청 | [기둥 하단·천장·바닥·조명·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:Q702299_Suwon_City_Hall_A02.JPG) | — |
| Kd | K244 | 매교 | [기둥 하단·천장·바닥·조명·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:Maegyo_Station_20131130_081025.jpg) | — |
| Kd | K245 | 수원 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260707_수인분당선_수원역_승강장.jpg) | — |
| Kd | K246 | 고색 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20200912_고색역_승강장.jpg) | — |
| Kd | K247 | 오목천 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20200917_오목천역_승강장.jpg) | — |
| Kd | K248 | 어천 | [골조·천장·바닥·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:20201002_어천역_승강장.jpg) | — |
| Kd | K249 | 야목 | [골조·천장·바닥·기둥색](https://commons.wikimedia.org/wiki/File:20201007_야목역_승강장.jpg) | — |
| Kd | K250 | 사리 | [기둥 하단·골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20200917_사리역_승강장.jpg) | — |
| Kd | K251 | 한대앞 | [기둥 하단·골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260727_한대앞역_승강장.jpg) | — |
| Kd | K252 | 중앙 | [골조·천장·바닥·벽](https://commons.wikimedia.org/wiki/File:20260708_중앙역_승강장.jpg) | — |
| Kd | K253 | 고잔 | [골조·천장](https://commons.wikimedia.org/wiki/File:230909_고잔역_승강장.jpg) | — |
| Kd | K254 | 초지 | [골조·천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20260429_4호선_수인분당선_초지역_승강장.jpg) | — |
| Kd | K255 | 안산 | [기둥 하단·골조·사재·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20200911_안산역_승강장.jpg) | — |
| Kd | K256 | 신길온천 | [띠·골조·천장·바닥·조명·기둥색](https://commons.wikimedia.org/wiki/File:20200913_신길온천역_승강장.jpg) · [계단벽](https://commons.wikimedia.org/wiki/File:Singiloncheon_Station_Platform_20240719.jpg) | — |
| Kd | K257 | 정왕 | [골조·사재·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20200925_정왕역_승강장.jpg) | — |
| Kd | K258 | 오이도 | [기둥 하단·골조·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260708_오이도역_승강장.jpg) | — |
| Kd | K259 | 달월 | [골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Darwol_Station_Platform_20240728.jpg) | [사재](photo-audit/south.md#L73) |
| Kd | K260 | 월곶 | [골조·사재·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Q547111_Wolgot_A02.jpg) | — |
| Kd | K261 | 소래포구 | [골조·사재·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20210803_소래포구역_승강장.jpg) | — |
| Kd | K262 | 인천논현 | [기둥 하단·골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Incheon_Nonhyeon_Station_platform.JPG) | — |
| Kd | K263 | 호구포 | [골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:Hogupo_Station_platform.JPG) | — |
| Kd | K264 | 남동인더스파크 | [골조·천장·처마·바닥](https://commons.wikimedia.org/wiki/File:Namdong_Induspark_Station_3.JPG) | — |
| Kd | K265 | 원인재 | [골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20230708_수인분당선_원인재역_승강장.jpg) | — |
| Kd | K266 | 연수 | [골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260708_연수역_승강장.jpg) | — |
| Kd | K267 | 송도 | [골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260708_송도역_승강장.jpg) | — |
| Kd | K269 | 인하대 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Q1593043_Inha_University_A02.jpg) | — |
| Kd | K270 | 숭의 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Q16095154_Sungui_A01.jpg) | — |
| Kd | K271 | 신포 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:Sinpo_station,_Platform_1.jpg) | — |
| Kd | K272 | 인천 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20260708_수인분당선_인천역_승강장.jpg) | — |
| Kg | D04 | 신사 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20220606_신분당선_신사역_승강장.jpg) | — |
| Kg | D05 | 논현 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:20220606_신분당선_논현역_승강장.jpg) | — |
| Kg | D06 | 신논현 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:20220606_신분당선_신논현역_승강장.jpg) | — |
| Kg | D07 | 강남 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20240907_신분당선_강남역_승강장.jpg) | — |
| Kg | D08 | 양재 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260814_신분당선_양재역_승강장.jpg) | — |
| Kg | D09 | 양재시민의숲 | [천장·조명·벽](https://commons.wikimedia.org/wiki/File:D09YangjaeCitizen'sForest.jpg) | — |
| Kg | D10 | 청계산입구 | [천장·조명·벽](https://commons.wikimedia.org/wiki/File:Cheonggyesan_Station_3.JPG) | — |
| Kg | D11 | 판교 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20240907_신분당선_판교역_승강장.jpg) | — |
| Kg | D12 | 정자 | [바닥·벽](https://commons.wikimedia.org/wiki/File:Q31038_Jeongja_B03.jpg) | — |
| Kg | D13 | 미금 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:美金01.jpg) | — |
| Kg | D14 | 동천 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Q21025128_Dongcheon_A02.jpg) | — |
| Kg | D15 | 수지구청 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Q21025129_Suji-gu_Office_Station_A02.jpg) | — |
| Kg | D16 | 성복 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Q21025130_Seongbok_A02.jpg) | — |
| Kg | D17 | 상현 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Q21025131_Sanghyeon_A02.jpg) | — |
| Kg | D18 | 광교중앙 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:Q21025132_Gwanggyo_Jungang_A02.jpg) | [단면·기둥색](photo-audit/south.md#L105) |
| Kg | D19 | 광교 | [골조·사재·천장·바닥](https://commons.wikimedia.org/wiki/File:Q21025133_Gwanggyo_A02.jpg) | [기둥색](photo-audit/south.md#L106) |
| Kh | K409 | 판교 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260707_경강선_판교역_승강장.jpg) | — |
| Kh | K410 | 성남 | [천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20240330_경강선_성남역_승강장.jpg) | [벽](photo-audit/south.md#L113) |
| Kh | K411 | 이매 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20240429_경강선_이매역_승강장.jpg) | — |
| Kh | K412 | 삼동 | [골조·천장·바닥](https://commons.wikimedia.org/wiki/File:Samdong_stn_3.jpg) | — |
| Kh | K413 | 경기광주 | [골조·바닥](https://elecs.tistory.com/196) | — |
| Kh | K414 | 초월 | [천장·바닥·조명·벽](https://elecs.tistory.com/195) | — |
| Kh | K415 | 곤지암 | [골조·천장·바닥](https://commons.wikimedia.org/wiki/File:20200725_곤지암역_승강장.jpg) | — |
| Kh | K416 | 신둔도예촌 | [처마·기둥색](https://elecs.tistory.com/193) | — |
| Kh | K417 | 이천 | [골조·천장·바닥·기둥색](https://elecs.tistory.com/192) | [사재](photo-audit/south.md#L120) |
| Kh | K418 | 부발 | [골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:부발역_승강장.png) | — |
| Kh | K419 | 세종대왕릉 | [골조·천장·처마·바닥·단면·기둥색](https://elecs.tistory.com/188) | — |
| Kh | K420 | 여주 | [골조·천장·바닥·단면·기둥색](https://elecs.tistory.com/187) | [띠](photo-audit/south.md#L123) |
| Ki | S07 | 일산 | [기둥 하단·골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20231003_일산역_승강장.jpg) | — |
| Ki | S08 | 풍산 | [골조·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260704_풍산역_승강장.jpg) | — |
| Ki | S09 | 백마 | [기둥 하단·천장·바닥·조명·격자·기둥색](https://commons.wikimedia.org/wiki/File:20260704_백마역_승강장.jpg) | — |
| Ki | S10 | 곡산 | [골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260704_곡산역_승강장.jpg) | — |
| Ki | S11 | 대곡 | [기둥 하단·골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20260703_경의중앙선,_서해선_대곡역_승강장.jpg) | [사재](photo-audit/south.md#L133) |
| Ki | S12 | 능곡 | [띠·골조·천장·바닥·단면·기둥색](https://commons.wikimedia.org/wiki/File:20230701_서해선_능곡역_승강장.jpg) | — |
| Ki | S13 | 김포공항 | [기둥 하단·천장·바닥·조명·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:20260815_서해선_김포공항역_승강장.jpg) | — |
| Ki | S14 | 원종 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:20260703_원종역_승강장.jpg) | — |
| Ki | S15 | 부천종합운동장 | [천장·바닥·벽](https://commons.wikimedia.org/wiki/File:20260822_서해선_부천종합운동장역_승강장.jpg) | — |
| Ki | S16 | 소사 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20260703_서해선_소사역_승강장.jpg) | — |
| Ki | S17 | 소새울 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:서해선_소새울역_승강장.jpg) | — |
| Ki | S18 | 시흥대야 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Siheung_Daeya_Stn._Platform.jpg) | — |
| Ki | S19 | 신천 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Sincheon_Stn._Platform.jpg) | — |
| Ki | S20 | 신현 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Sinhyeon_Stn._Platform.jpg) | — |
| Ki | S22 | 시흥시청 | [기둥 하단·천장·바닥·조명·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:Siheung_City_Hall_Stn._Platform.jpg) | — |
| Ki | S23 | 시흥능곡 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:SIheung_Neunggok_Stn._Platform.jpg) | — |
| Ki | S24 | 달미 | [기둥 하단·천장·바닥·조명·단면·기둥색·벽](https://commons.wikimedia.org/wiki/File:Dalmi_Stn._Platform.jpg) | — |
| Ki | S25 | 선부 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Seonbu_Station_Seohae_Line_Platform_20250101.jpg) | — |
| Ki | S26 | 초지 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20260727_서해선_초지역_승강장.jpg) | — |
| Ki | S27 | 시우 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20211123_시우역_승강장.jpg) | — |
| Ki | S28 | 원시 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:Wonsi_Stn._Platform.jpg) | — |
| Ko | X101 | 운정중앙 | [골조·천장·바닥·조명·루버](https://commons.wikimedia.org/wiki/File:20241230_운정중앙역_승강장.jpg) | — |
| Ko | X102 | 킨텍스 | [골조·천장·바닥·조명·루버](https://commons.wikimedia.org/wiki/File:20241230_킨텍스역_승강장.jpg) | — |
| Ko | X103 | 대곡 | [골조·천장·바닥·조명·루버](https://commons.wikimedia.org/wiki/File:20241230_GTX-A_대곡역_승강장.jpg) | — |
| Ko | X105 | 연신내 | [골조·천장·바닥·조명·루버](https://commons.wikimedia.org/wiki/File:20241230_GTX-A_연신내역_승강장.jpg) | — |
| Ko | X106 | 서울역 | [천장·바닥·조명](https://commons.wikimedia.org/wiki/File:20260627_GTX_A_서울역_승강장.jpg) | — |
| KoS | X108 | 수서 | [천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20240330_gtx_수서역_승강장.jpg) | — |
| KoS | X109 | 성남 | [기둥 하단·천장·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:20240330_성남역_승강장.jpg) | — |
| KoS | X110 | 구성 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20240704_GTX_구성역_승강장.jpg) | — |
| KoS | X111 | 동탄 | [천장·바닥·조명·벽](https://commons.wikimedia.org/wiki/File:20260307GTX_A_동탄역_승강장.jpg) | — |
| KcS | K315 | 가좌 | [골조·바닥·조명·단면·기둥색](https://commons.wikimedia.org/wiki/File:Korail-K315-Gajwa-station-platform-1-2-20191021-105516.jpg) | — |
