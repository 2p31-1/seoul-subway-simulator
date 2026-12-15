# 수도권 전철 시뮬레이터 자료 출처

이 게임은 비공식 개인 프로젝트입니다. 철도 운영기관의 공식 시뮬레이터나 운행 안내 서비스가 아닙니다.

## 지리 정보와 위성 영상

- © [OpenStreetMap contributors](https://www.openstreetmap.org/copyright). [Geofabrik South Korea](https://download.geofabrik.de/asia/south-korea.html)의 2026년 12월 추출본에서 철도 경로, 역, 건물, 도로, 수계를 가공했습니다. OpenStreetMap에서 파생한 데이터베이스에는 [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/)이 적용됩니다. 변환 코드는 저장소의 `scripts/seoul`에 있습니다.
- **Contains modified Copernicus Sentinel data 2025**. [Sentinel-2 L2A COG](https://registry.opendata.aws/sentinel-2-l2a-cogs/)의 2025년 7월 10일 가시광 합성 영상에서 선로 주변을 추출해 재투영·재표본화했습니다. 원본은 S2C의 타일 52SCG, 52SBG, 52SCF, 52SCH, 52SBF, 52SBH입니다. [Copernicus 이용 조건](https://dataspace.copernicus.eu/terms-and-conditions)
- © ESA WorldCover project 2021 / Contains modified Copernicus Sentinel data (2021) processed by ESA WorldCover consortium. [WorldCover 2021 v200](https://doi.org/10.5281/zenodo.7254221) N36E126의 10m급 지도를 16m 격자로 재표본화해 수면·수목·경작지·초지·기타로 통합했습니다. [이용 조건](https://esa-worldcover.org/en/data-access)과 [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)이 적용됩니다. 논밭 경계와 작물 배치는 추정입니다.
- [Terrain Tiles](https://registry.opendata.aws/terrain-tiles/) by Mapzen. Terrarium 타일에서 지형 높이를 추출했습니다. [원자료 및 귀속 표시](https://github.com/tilezen/joerd/blob/master/docs/attribution.md)에는 NASA, USGS, SRTM 등을 포함한 출처별 조건이 나와 있습니다.
- 경인선 개봉~인천의 지표와 레일 높이는 [Copernicus DEM GLO-30](https://registry.opendata.aws/copernicus-dem/) 2021 공개본의 N37 E126 표면 높이, Mapzen 지형 표본과 OpenStreetMap 교량·절토부를 대조해 추정했습니다. 건물과 식생도 높이에 포함돼 있어 구간별로 보정했습니다. [자료 사용 조건](https://dataspace.copernicus.eu/explore-data/data-collections/copernicus-contributing-missions/collections-description/COP-DEM)
  > produced using Copernicus WorldDEM-30 © DLR e.V. 2010-2014 and © Airbus Defence and Space GmbH 2014-2018 provided under COPERNICUS by the European Union and ESA; all rights reserved.
- [서울교통공사 지하철역 깊이 정보](https://data.seoul.go.kr/dataList/OA-13305/F/1/datasetView.do)에서 역별 지반고와 레일면고, 깊이, 승강장 형식을 사용했습니다. 지형과 기준을 맞추기 위한 높이 보정, 결측치 추정, 역 사이 구배 보간은 게임 제작 과정에서 수행했습니다. [서울시 한강 하저터널 소개](https://mediahub.seoul.go.kr/news/article/newsArticlePrintPopup.do?articleNo=2007934)도 참고했습니다.

## 운행 자료

사용자가 지정한 RailNetwork-Tools의 역번호, 배선도와 시간표 변환 결과를 사용했습니다. 시각표의 적용일은 자료별로 다릅니다. 노선별로 일치하는 정차 순서를 찾아 운행 계통에 연결했고, 같은 방향의 일반 열차 정차 중에 진행하는 급행의 시각을 비교해 일부 대피를 추정했습니다. 차량 운용, 진로, 신호와 대피는 실제 관제와 차이가 있습니다. 외부 자료의 재배포 권한은 별도로 확인해야 합니다. 원본 엑셀 파일은 포함하지 않았습니다.

## 차량 및 건축물 참고 자료

직접 만든 3D 형상과 표지, 재질을 사용했습니다. 아래 사진은 외형과 배치를 조사할 때 참고했으며 게임에 원본 사진을 포함하지 않았습니다.

- 한국어 위키백과와 Wikimedia Commons의 [311000호대](https://ko.wikipedia.org/wiki/한국철도공사_311000호대_전동차), [2000호대 VVVF](https://ko.wikipedia.org/wiki/서울교통공사_2000호대_VVVF_전동차), [9000호대](https://ko.wikipedia.org/wiki/서울시메트로9호선_9000호대_전동차), [공항철도 2000호대](https://ko.wikipedia.org/wiki/공항철도_2000호대_전동차) 등 차량 외부와 객실 사진
- [강남역](https://ko.wikipedia.org/wiki/강남역), [성수역](https://ko.wikipedia.org/wiki/성수역), [용산역](https://ko.wikipedia.org/wiki/용산역), [동작역](https://ko.wikipedia.org/wiki/동작역), [노량진역](https://ko.wikipedia.org/wiki/노량진역)의 역명판, 지붕과 승강장 사진
- [용산역사박물관 한강철교 자료](https://museum.yongsan.go.kr/articles/view?boardCode=webzine_new&category=C8002-1&id=305&volume=C8001-2), [서울신문 용산역 일대 사진](https://www.twig24.com/news/localnews/local_seoul/seoul_ys/2024/12/10/20241210026005), [동작대교](https://ko.wikipedia.org/wiki/동작대교), [청담대교](https://ko.wikipedia.org/wiki/청담대교), [여의도 63빌딩](https://ko.wikipedia.org/wiki/63빌딩)

기존 렌더러의 공용 재질·소리·서체에는 [공용 자산의 이용 조건](./ASSETS.md)이 적용됩니다.

## 운전실과 후부 전망 영상

아래 자료의 프레임과 게임 실행 화면을 대조했습니다. 원본 영상이나 추출한 사진·소리를 배포 파일에 넣지 않았습니다. 아래 시간은 영상 안의 재생 위치입니다.

- [1호선 인천 → 연천](https://www.youtube.com/watch?v=vVKWyFbRGKY&t=3820s)에서 노량진 승강장과 육교, [회색 트러스와 양옆의 녹색 철교](https://www.youtube.com/watch?v=vVKWyFbRGKY&t=3886s), [북단 접근부](https://www.youtube.com/watch?v=vVKWyFbRGKY&t=3930s), [용산역](https://www.youtube.com/watch?v=vVKWyFbRGKY&t=3996s)을 확인했습니다. [무궁화호의 서울역 출발 후부 전망](https://www.youtube.com/watch?v=11Lu96qJOYE&t=291s)에서 반대쪽 배치도 비교했습니다. [광운대 → 신창](https://www.youtube.com/watch?v=S9hQu2RW5nw)도 참고했습니다.
- [2호선 전지적 기관사 시점](https://www.youtube.com/watch?v=gPu-4oOsXZc&t=50s), [3호선 삼송 → 지축](https://www.youtube.com/watch?v=-9OR7YaHIpM&t=38s), [안산선 금정 → 오이도](https://www.youtube.com/watch?v=Xb9Mz3hb3k0&t=1470s), [7호선 청담대교](https://www.youtube.com/watch?v=GjxTana-niU&t=136s), [8호선 별내 → 암사](https://www.youtube.com/watch?v=NNj2ehp9ba8)
- [경의선 일산 → 서울](https://www.youtube.com/watch?v=Rtw5IQgPVdw), [경강선 판교 → 여주](https://www.youtube.com/watch?v=y1SC3C0GhiI), [수인선 송도 → 소래포구](https://www.youtube.com/watch?v=pJRXAFrvnYg), [서해선 소사 → 원시](https://www.youtube.com/watch?v=Ym81vVETkzY), [서해선 지상 선로](https://www.youtube.com/watch?v=lbsHm1rNqEg)
- [한강철교](https://encykorea.aks.ac.kr/Article/E0060958), [동작대교](https://encykorea.aks.ac.kr/Article/E0016754), [청담대교 기술 자료](https://www.codil.or.kr/filebank/construction/SP/CIGCSP420470/CIGCSP420470.pdf), [서울연구원 용산역 사진](https://data.si.re.kr/photo/04u06115dc1000), [용산역 승강장](https://commons.wikimedia.org/wiki/File:20250815_1호선_용산역_승강장.jpg)
- 카카오맵 로드뷰의 [이촌동 아파트 후면](https://map.kakao.com/link/roadview/37.524373,126.956611)과 [방음벽](https://map.kakao.com/link/roadview/37.524566,126.957342), [새남터 기념성당](https://muakjae.com/44/?bmode=view&idx=162654460)
- 사용자 제공 전두부·운전대·객실 사진과 [수도권 전철 사진](https://tabinosyasoukara.yu-nagi.com/seoul2022-8.html), [철도경제신문](https://www.redaily.co.kr/news/articleView.html?idxno=1734)을 참고했습니다. 운전실과 객실 구성에는 여러 차량의 공용 요소가 있습니다.
- [1호선 출입문 녹음 1](https://www.youtube.com/watch?v=DxkCQmPxqfE), [1호선 출입문 녹음 2](https://www.youtube.com/watch?v=6VUVjdaIucQ), [서울교통공사 경고음](https://www.youtube.com/watch?v=5L3wCnFshOw)의 주파수와 시간 간격을 참고해 경고음, 문 구동과 충격음을 합성했습니다. 한국어와 영어 안내는 기기의 음성 합성 기능을 사용합니다.
- 방음벽의 재질과 좌우 위치는 [경인선](https://www.youtube.com/watch?v=vVKWyFbRGKY&t=2305s), [방학~도봉](https://www.youtube.com/watch?v=vVKWyFbRGKY&t=5530s), [경부선](https://www.youtube.com/watch?v=S9hQu2RW5nw&t=5150s), [장항선](https://www.youtube.com/watch?v=S9hQu2RW5nw&t=8300s) 주행 영상과 OSM의 방음벽 태그를 참고했습니다. 노량진역의 [역사](https://www.openstreetmap.org/way/299211053)와 [육교](https://www.openstreetmap.org/way/299211059)는 [무궁화호 후부 영상](https://www.youtube.com/watch?v=11Lu96qJOYE&t=366s)과 대조했습니다.
- [국립국악원의 환승음악 소개](https://www.gugak.go.kr/site/program/board/basicboard/view?boardid=47953&boardtypeid=60&lang=ko&menuid=001005006001), [얼씨구야의 악기와 장단](https://www.fnnews.com/news/201502071022223667), [차내 방송 문안 예시](https://seore.org/w/문서:안내방송/열차/도시철도)를 참고했습니다. 게임에서 재생하는 음악은 별도로 작곡하고 합성한 곡입니다.

## 운전대·운전 방식·설비

- [서울시 사령시스템과 신호설비](https://news.seoul.go.kr/citybuild/archives/200445), [2호선 ATO 실증 계획](https://mas.smc.seoul.kr/record/appendixDownload.do?key=5b06bc45ebbfdc04b49e047925c6c72684ef23eedb50b85ff9ce8ca61b4020047d15548a2b883375#page=44), [철도 신호 및 열차 제어방식](https://www.codil.or.kr/filebank/original/RK/OTKCRK210764/OTKCRK210764.pdf#page=31), [도시철도 시스템 일반](https://www.srail.or.kr/editor/2022/09/27/file2.pdf#page=330)을 참고했습니다. 2호선은 장치 실증을 가정했습니다. 5~9호선과 인천 1·2호선, 공항철도, 신분당선 및 일부 경전철·자기부상철도는 자동운전 기능을 한 정차역 단위로 단순화했습니다. 차량별 영업 운전 모드, 공압계, 폐색과 연동장치는 근사입니다.
- 사용자가 제공한 운전대 사진과 [6호선 운전실 영상](https://www.youtube.com/watch?v=avUTO8exvzE&t=613s)을 참고했습니다. 주변 열차는 해당 계통에 수록된 시각표에서 보간합니다. 동일 선로의 다른 계통이나 회송, 실제 지연은 표시되지 않을 수 있습니다. [서울교통공사 실시간 열차 운행 정보](https://smss.seoulmetro.co.kr/traininfo/traininfoUserView.do)는 참고용이며 서버에 연결하지 않습니다.
- [국가철도공단 전차선로](https://www.kr.or.kr/sub/info.do?m=050406&s=krhome), [서울교통공사 신호설비 현황](https://data.seoul.go.kr/dataList/OA-13229/S/1/datasetView.do)을 참고했습니다. 곡선 반경과 구배·거리 표기는 게임 선형에서 계산합니다. 역 구내 배선과 전선·표지·지상자 위치는 추정치입니다.
- 객실 LCD는 [신형 1호선](https://www.youtube.com/watch?v=0apTCWFVgrY), [2호선](https://www.youtube.com/watch?v=JyC70rPgBvA), [312016](https://www.youtube.com/watch?v=AUJ-04XdVt8)을 참고했습니다. 광고는 이 프로젝트에서 만든 예시입니다. 역명 표기는 [구로역](https://commons.wikimedia.org/wiki/File:Guro_station_sign.jpg), [강남역](https://commons.wikimedia.org/wiki/File:20250513_2호선_강남역_역명판.jpg) 사진과 [철도 설계 자료](https://www.codil.or.kr/filebank/original/RK/OTKCRK230861/OTKCRK230861.pdf)를 참고했습니다. [코레일체](https://info.korail.com/info/contents.do?key=721)와 [서울서체](https://www.seoul.go.kr/seoul/font.do)는 로컬 설치본을 우선하며, 배포물에 포함하지 않습니다.

## 추가 영상 관찰 기록

| 구간 | 확인한 장면과 한계 |
| --- | --- |
| 경원선 전곡 → 연천 | [전곡 구내](https://www.youtube.com/watch?v=vVKWyFbRGKY&t=8650s), [단선과 평야](https://www.youtube.com/watch?v=vVKWyFbRGKY&t=8810s), [하천 인접부](https://www.youtube.com/watch?v=vVKWyFbRGKY&t=8970s), [콘크리트 벽](https://www.youtube.com/watch?v=vVKWyFbRGKY&t=9030s), [투명 상단 방음벽](https://www.youtube.com/watch?v=vVKWyFbRGKY&t=9060s). 시점별 거리와 지면 높이는 DEM과 역간 거리에서 추정했습니다. |
| 노량진·전곡 | [노량진역 계단과 입구](https://www.youtube.com/watch?v=KelxRJS8FgE&t=116s), [뉴타운 항공 촬영](https://www.youtube.com/watch?v=P9U3-x9UV2A&t=38s), [전곡읍 거리](https://www.youtube.com/watch?v=R-UDOPV_8Y8&t=236s). 항공 촬영은 주변 시가지 참고용입니다. |
| 4~6·9호선 | [과천선 VR](https://www.youtube.com/watch?v=dICU4n7vUFI&t=225s), [5호선 터널](https://www.youtube.com/watch?v=eQgkIcObkxY&t=55s), [6호선 창문 너머 전방](https://www.youtube.com/watch?v=h6hSkyVX24A&t=95s), [9호선 여의도~노량진](https://www.youtube.com/watch?v=rgWF_vBONXU&t=165s). 6호선은 창문 무늬로 세부 판독이 어렵습니다. |
| 수도권 도시철도 | [인천 2호선](https://www.youtube.com/watch?v=D0nF5q4J4-s&t=855s), [신분당선](https://www.youtube.com/watch?v=K0zVF_Sr4Hk&t=85s), [우이신설선](https://www.youtube.com/watch?v=RfjamPI-6Vo&t=27s), [신림선](https://www.youtube.com/watch?v=7enmTJVVihw&t=235s), [에버라인](https://www.youtube.com/watch?v=Jt-wJk5vgaQ&t=285s), [김포골드라인](https://www.youtube.com/watch?v=sN0W-XDa-Ws&t=215s), [자기부상철도](https://www.youtube.com/watch?v=BKQa4SI5QPM&t=159s). 전면 창을 통한 주행 장면을 포함합니다. |
| 일반철도·광역철도 | [ITX-청춘 경춘선](https://www.youtube.com/watch?v=rAkNrb5keQA&t=2305s), [서해선 소사~원시](https://www.youtube.com/watch?v=Ym81vVETkzY&t=47s). 다른 열차의 전면 영상도 포함합니다. |

## 수도권 외곽 구간과 도시 풍경

- [의정부경전철 차량 정보](https://www.ulrt.co.kr/doc/contents/secure/train.php), [발곡행 전면](https://www.youtube.com/watch?v=BxtZRlTuhHQ&t=443s), [탑석~회룡 후부 전망](https://www.youtube.com/watch?v=bWxxYs9I6j0&t=496s), [신림선 차량 정보](https://www.sillimlrt.com/kr/html/sub04/040301.html), [용인경전철 시스템](https://ever-line.co.kr/page/?M2_IDX=28957). 고무차륜 주행면과 안내륜, 선형유도전동기 반응판의 배치·형상을 참고했습니다.
- [서해철도 업무 보고](https://ms.smc.seoul.kr/attach/record/SEOUL/appendix/a11/A0057426.pdf?time=20260617050548#page=7)의 소사~원시 신호 전환 계획을 참고해 대곡 방면 직결 운행 시점을 가정했습니다.
- [광명 셔틀](https://www.youtube.com/watch?v=luRq5AuN1Jc&t=696s)의 고가 하부, [동인천발 급행](https://www.youtube.com/watch?v=ljT6kYDY1Q4&t=1836s)의 도심 구조물, [천안발 급행](https://www.youtube.com/watch?v=ABSAeSrvsG8&t=2376s)의 복복선과 측벽을 확인했습니다.
- [서울시 보행환경 사진](https://mediahub.seoul.go.kr/archives/2007645), [교차로 사진](https://go.seoul.co.kr/news/newsView.php?id=20251128500175), [서울 전기버스](https://www.etnews.com/20220418000180), [철도 주변 송전선](https://www.youtube.com/watch?v=7Wf_mAEagv8&t=408s)을 참고했습니다. 도로명·송전선은 OSM의 표기 범위에 한하며, 도로변 전주와 일부 횡단보도 위치는 추정입니다. 도로 교통량과 배차는 별도로 모사합니다.
- 용산·노량진은 OSM의 [역사](https://www.openstreetmap.org/way/210309806), [승강장과](https://www.openstreetmap.org/way/458500958) [인접 구조물](https://www.openstreetmap.org/way/458500959), [보행 연결부](https://www.openstreetmap.org/way/428895606)를 기준으로 철골과 지붕, 계단의 위치를 추정했습니다. 일반열차 승강장은 전철에서 보이는 부분 위주로 축약했습니다.
- [지상역 주행 장면](https://www.youtube.com/watch?v=gPu-4oOsXZc&t=3594s), [역사 참고 영상 1](https://www.youtube.com/watch?v=SpviukGfpmQ), [영상 2](https://www.youtube.com/watch?v=Pe3aee7BBjw), [영상 3](https://www.youtube.com/watch?v=5wGPoBolOuI)을 대조했습니다. 2호선 성수·구의·강변·뚝섬·잠실나루 등은 역마다 차양과 기둥 형상을 달리했습니다.
- [인천연구원 경전철 자료](https://www.ii.re.kr/storage/board/basic/2025/06/18/BASIC_ATTACH_1750242906429.pdf#page=28)와 [철도산업정보센터 차량도감](https://www.kric.go.kr/jsp/board/portal/sub02/rcd/railDogam6Detail.jsp?p_id=A030504001&seq=89)을 참고했습니다. 의정부경전철은 2량 총장 26.14 m를 사용했고 연결기, 문 간격과 실내 치수는 추정했습니다.
- [경강선 계획 자료](https://frdb2.ivyro.net/154.htm), [371000호대](https://itwiki.kr/w/한국철도공사_371000호대_전동차), [361000호대](https://itwiki.kr/w/한국철도공사_361000호대_전동차)의 영업 최고속도를 참고해 경강선과 경춘선은 터널을 포함해 상한을 110 km/h로 두었습니다. 실제 지점별 속도표는 확보하지 못해 곡선에서는 게임 선형에서 계산한 권장 속도에 따라 감속합니다.

## 차량기지, 강변과 객실

- 9호선 개화역은 [김포공항에서 진입](https://www.youtube.com/watch?v=1dCc7_OklwE&t=257s), [차량기지와 승강장](https://www.youtube.com/watch?v=F3eXA1j1wWw&t=87s), [반원형 지붕](https://www.youtube.com/watch?v=m8zceTXHcBU&t=130s), [안전문 표지](https://www.youtube.com/watch?v=qI9EvkYQhg0&t=17s)를 참고했습니다. 교차선과 유치선은 경관용입니다. 실제 열차의 승강장 변경과 입출고 운전은 구현하지 않았습니다.
- [이촌동에서 본 한강](https://www.youtube.com/watch?v=BL5W_VNoN0A&t=88s), [무궁화호 후방 영상](https://www.youtube.com/watch?v=11Lu96qJOYE&t=309s), [파크원 설계사 자료](https://rshp.com/projects/mixed-use/parc-1/), [서울시 원효대교 자료](https://futureheritage.seoul.go.kr/futureHeritageMeet/futureHeritage/view.do?htNo=306)를 참고했습니다. 건물 외장과 원효대교 경간·높이는 추정했습니다.
- [객실 좌석과 승객 배치](https://www.youtube.com/watch?v=W1RNr8viInU&t=144s)는 자세와 혼잡도 참고용입니다. 승객은 절차적으로 만든 3D 모델로 좌석과 승강장에 배치했습니다. 2호선 운전대는 사용자 사진에서 기기 위치와 크기를 추정했습니다. TGIS의 차량별 상태에는 편성 공통값을 사용합니다.
- [경춘선 청량리 방향 주행 영상](https://www.youtube.com/watch?v=xd6NO3G6Lh8&t=1860s)과 [경강선 여주 방향 주행 영상](https://www.youtube.com/watch?v=y1SC3C0GhiI&t=600s)을 참고했습니다. 경춘선 영상은 춘천발 청량리행 ITX-청춘 운전실에서 촬영한 영상입니다. 복선 산악 터널의 아치 형상과 단선 구간의 갱문, 측벽 케이블과 조명 간격은 추정입니다.

## 5·6호선 행선 안내와 운전실

- 5호선은 [실차 출입문 위 안내](https://www.youtube.com/watch?v=AtS9SYdDJV4&t=42s), [객실 내부](https://www.youtube.com/watch?v=7Xuj0rd0uHI&t=10s), [객실 끝 표시기](https://www.youtube.com/watch?v=4l4nn5IjP1A&t=62s)와 [화면 재현 영상](https://www.youtube.com/watch?v=ws6kmdWqiGo&t=430s)을 참고했습니다. 5017로 표시되는 기존 모델에 4차분의 객실 안내 장치를 적용했습니다. 화면에는 선택한 행선 경로를 그립니다.
- 6호선은 [실차 안내 1](https://www.youtube.com/watch?v=hu_bGlQ52uw&t=36s), [실차 안내 2](https://www.youtube.com/watch?v=7MeUKei4A1s&t=15s), [실차 안내 3](https://www.youtube.com/watch?v=HKgQL2pHZKA&t=3s), [구산에서 응암](https://www.youtube.com/watch?v=vV0OKyoKTlc&t=11s)을 참고했습니다. 세로 노선과 갈색 띠, 환승 안내를 반영했습니다. 두 노선 모두 광고는 창작했으며 전환 주기는 추정치입니다.
- 5호선 운전실의 위치 표시는 강동까지 마천·하남 방면 열차를 함께 그립니다. 6호선은 응암 진입 전과 순환 후의 위치를 하나로 연결합니다. 위치 기호와 노선도 비례, 탭은 게임용으로 단순화했습니다.

## 경강선과 경원선·경춘선 추가 참고 자료

- 경강선 지상역 8곳은 [삼동역 드론 영상](https://www.youtube.com/watch?v=oqaX4FKqF3c&t=45s), 한국철도공사의 [삼동](https://www.youtube.com/watch?v=y1SC3C0GhiI&t=470s), [경기광주](https://www.youtube.com/watch?v=y1SC3C0GhiI&t=754s), [초월](https://www.youtube.com/watch?v=y1SC3C0GhiI&t=1054s), [곤지암](https://www.youtube.com/watch?v=y1SC3C0GhiI&t=1412s) 영상과 [삼동 승강장](https://commons.wikimedia.org/wiki/File:Samdong_stn_3.jpg), [곤지암 승강장](https://commons.wikimedia.org/wiki/File:20200725_곤지암역_승강장.jpg), [이천역 전경](https://commons.wikimedia.org/wiki/File:Icheon_Station_Panorama.jpg), [여주역 전경](https://commons.wikimedia.org/wiki/File:Yeoju_stn_1.jpg) 사진 및 OSM 윤곽을 참고했습니다. 지하 초월역은 여주 방향 승강장 끝을 지나 노출됩니다. 분기부 간섭을 피하기 위해 곤지암·부발·여주 승강장을 90m로 축약했습니다. 건물 높이, 조경과 주차장은 추정입니다.
- [전곡~연천](https://www.youtube.com/watch?v=vVKWyFbRGKY&t=8760s), [경춘선](https://www.youtube.com/watch?v=xd6NO3G6Lh8&t=1400s), [Sentinel-2](https://registry.opendata.aws/sentinel-2-l2a-cogs/), [ESA WorldCover](https://doi.org/10.5281/zenodo.7254221)를 바탕으로 논둑·농로와 구릉 수목을 배치했습니다. 전곡 저층 주택군과 비닐하우스의 개수와 위치, 필지 경계, 작물은 추정입니다.

## 추가 참고 자료

- [신분당선 운영사 공지](https://www.shinbundang.co.kr/notice/notice1_view.jsp?viewNo=1358)의 2026년 11월 6일 역별 출발 분을 사용했습니다. 운행 연결·열차번호·초 단위 시각과 도착 시각은 추정입니다.
- [2026년](https://astro.kasi.re.kr/kor/life/post/calendarData?year=2026)과 [2027년 월력요항](https://astro.kasi.re.kr/kor/life/post/calendarData?year=2027), [공휴일 규정](https://www.law.go.kr/lsInfoP.do?chrClsCd=010102&lsiSeq=285779&viewCls=lsRvsDocInfoR)은 열차 위치 화면의 평일·휴일 구분에 참고했습니다.
- [서울시 궤도 설계 기준](https://news.seoul.go.kr/citybuild/archives/200564), [국가철도공단 궤도](https://www.kr.or.kr/sub/info.do?m=05040301), [전차선로](https://www.kr.or.kr/sub/info.do?m=050406&s=krhome), [SR 철도 교재](https://www.srail.or.kr/editor/2022/09/27/file2.pdf#page=259)를 참고했습니다. 곡선표 반경·캔트, 부재 크기와 신호기 위치는 게임 선형과 대표 형식으로 추정합니다.
- [한강철교 사진](https://www.mk.co.kr/en/culture/11976021), [동작대교](https://data.si.re.kr/photo/01103401ba1000), [용산 승강장](https://commons.wikimedia.org/wiki/File:20250815_1호선_용산역_승강장.jpg), [강남역](https://commons.wikimedia.org/wiki/File:20260808_2호선_강남역_내선순환_승강장.jpg), [구로역](https://commons.wikimedia.org/wiki/File:141_구로_Guro.JPG), [광운대역](https://commons.wikimedia.org/wiki/File:Korail-119-Kwangwoon-university-station-sign-20181126-140354.jpg), [개화기지](https://skywalker222.tistory.com/486)를 지도와 대조했습니다. 여주 선두부 여유 5m와 지점별 계단, 전주 위치는 추정입니다.
- [서울드래곤시티](https://www.seouldragoncity.com/web/kr/aboutus.asp), [노량진수산시장](https://www.spacea.com/renew/works_detail.html?idx=645), [이촌 대림아파트](https://v.daum.net/v/20180601094405539) 외장과 [배전주](https://news.nate.com/view/20180302n01573), [철탑](https://www.ohmynews.com/NWS_Web/View/img_pg.aspx?CNTN_CD=IE002262110)의 부재는 사진을 참고해 단순화했습니다.
- [전기버스](https://www.etnews.com/20220418000180), [쏘나타 택시](https://www.hyundai.com/kr/ko/e/vehicles/sonata-taxi/intro), [싼타페](https://www.hyundai.com/kr/ko/e/vehicles/santafe/intro), [구로구 동시 보행신호](https://www.guro.go.kr/www/selectBbsNttView.do?bbsNo=665&key=1793&nttNo=210531&pageIndex=17&pageUnit=10)를 참고했습니다. 신호 주기와 교통량은 추정입니다.
- [서울시 5호선 전동차](https://mediahub.seoul.go.kr/archives/2003699), [차량 사진](https://www.redaily.co.kr/news/articleView.html?idxno=2761), [코레일 좌석](https://info.korail.com/info/selectBbsNttView.do?bbsNo=199&key=911&nttNo=15924), [구형 객실](https://commons.wikimedia.org/wiki/File:Korail5109_inner.jpg), [신형 객실](https://commons.wikimedia.org/wiki/File:20260905_31234편성_내부.jpg)을 참고했습니다. 일부 차량은 인접 편성의 형식을 사용합니다.
- 객실 LCD는 [용산](https://www.youtube.com/watch?v=KwMqnVzstEk&t=22s), [강남](https://www.youtube.com/watch?v=B33AjuvCv4U&t=4s), [수서](https://www.youtube.com/watch?v=Ll-mICu7-QQ&t=3s), [동작](https://www.youtube.com/watch?v=JFPudC1PYYY&t=7s), [노원](https://www.youtube.com/watch?v=48NcSGa1jCY&t=71s), [암사](https://www.youtube.com/watch?v=wAvtx0caH6Q&t=2s) 영상을 참고했습니다. 표시 간격과 차량 세대별 세부 항목은 추정입니다. 선행·후속 열차는 [S-NAVI 소개](https://www.kric.go.kr/jsp/board/portal/sub01/railNewsDetail.jsp?p_id1=M01060101&p_id2=619782&p_id3=2025.03.20)를 참고해 저장 시각표를 보간했습니다.

## 일반열차와 고속열차 자료

[한국철도공사 열차운임 및 시간표](https://info.korail.com/info/contents.do?key=857)의 2026년 11월 3일 적용 자료에서 무궁화호, ITX-새마을, KTX, KTX-산천, KTX-이음, KTX-청룡의 열차번호 733개와 정차 시각 2,750건을 추렸습니다. 복합열차 번호를 유지하고 원본 엑셀 파일은 포함하지 않았습니다.

[차량 소개](https://info.korail.com/info/contents.do?key=847), [일반열차](https://info.korail.com/info/contents.do?key=1507), [KTX-이음](https://info.korail.com/info/contents.do?key=1505), [KTX-청룡](https://info.korail.com/info/contents.do?key=2731), [통과 영상](https://www.youtube.com/watch?v=0OUkAdWoBJQ)을 참고해 배경용 차량을 제작했습니다. 무궁화호는 8200호대 기관차와 객차 6량으로 통일했고, 도색과 객차별 길이, 지붕 설비 위치에는 추정이 포함됩니다.

## 지상 구간과 환승역

- 7호선은 [장암 출발 영상](https://www.youtube.com/watch?v=75HL-jZ6Hvk&t=164s), [청담대교 전방](https://www.youtube.com/watch?v=GjxTana-niU&t=173s)과 [객실 창가](https://www.youtube.com/watch?v=UM_g4s36ukA&t=16s)를 참고했습니다. 청담대교는 2025년 7월 10일 Sentinel-2 영상으로 한강 양안을 대조했습니다. 장암역은 [임시역 운영](https://mediahub.seoul.go.kr/archives/2019661) 이전 기준입니다.
- 8호선은 [서울시 남위례역 소개](https://mediahub.seoul.go.kr/archives/2003578)와 [지상역 영상](https://www.youtube.com/watch?v=EFLHdRhwE2o&t=30s)을 참고했습니다.
- 공항철도는 [수색직결선 영상](https://www.youtube.com/watch?v=JE5gdh1exTA&t=35s), [마곡철교 제원](https://encykorea.aks.ac.kr/Article/E0081085), [영종대교 단면도](https://www.hiway21.com/YJBridge/02_info/page5_1.jsp), [하부도로 영상](https://www.youtube.com/watch?v=k4VWtfxGfUM&t=63s)과 [제1터미널](https://www.airportrailroad.com/static/file/emergency_incheon.pdf)·[제2터미널](https://www.airportrailroad.com/static/file/emergency_incheonT2.pdf) 안내도를 참고했습니다. 직결선은 경관용이고 두 공항역은 일반열차 승강장 위주로 구현했습니다.
- [사리역 전후](https://www.youtube.com/watch?v=9Ea7jFvnkZQ&t=86s), [송도 부근](https://www.youtube.com/watch?v=pJRXAFrvnYg&t=80s), [송도~인천 연장](https://www.lscns.co.kr/upload/download/LS_2015_reports_korean.pdf#page=30) 및 [공항철도 강체 전차선 자료](https://koreascience.kr/article/JAKO201505042695668.pdf#page=3)를 참고했습니다. 지지 간격과 전환 위치는 게임 선형을 기준으로 추정했습니다.
- [경의선 문산 출발](https://www.youtube.com/watch?v=0XOtOw_jRxs&t=380s)과 [일산 출발](https://www.youtube.com/watch?v=Rtw5IQgPVdw&t=730s), [중앙선 양수철교 일대](https://www.youtube.com/watch?v=z-pLJKqOJSA), [양평군 자전거길](https://www.yp21.go.kr/bike/contents.do?key=807)을 참고했습니다. 교각 위치, 절개지와 방음벽 높이는 추정했습니다.
- 광명역은 [경기건축포털](https://ggarchimap.gg.go.kr/archives/gg_building-presentday/07/57/2584/)과 [열차 및 승강장 사진](https://commons.wikimedia.org/wiki/File:Two_KTX_trains_and_two_metro_trains_in_Gwangmyeong_Station.JPG)을 참고했습니다. 승강장과 선로는 OSM 위치를 이용하고 아치 높이와 연결통로 간격은 추정했습니다.

## 도로와 상점

- [국가교통정보센터 전국표준노드링크](https://its.go.kr/nodelink/nodelinkRef) 2026년 12월 1일자 서울 구간의 방향별 차로 수와 OSM 도로를 대조해 노량진로·노들로와 뚝섬·성수 일대 아차산로를 보정했습니다. 중앙분리대 위치와 차로 폭은 추정치입니다.
- [서울시 버스정류소 위치정보](https://data.seoul.go.kr/dataList/OA-15067/A/1/datasetView.do), [서울시 버스노선별 정류소 정보](https://data.seoul.go.kr/dataList/OA-1095/A/1/datasetView.do) 2026년 11월 2일 자료와 [TOPIS](https://topis.seoul.go.kr/map/openBusMap.do)의 간선·지선 구분과 시종점을 썼습니다. 지상 구간 주변 정류장 1,389곳, 노선 298개를 추렸습니다. 도로에 연결할 수 있는 가로변 정류장만 표시하며 정류장별 노선 번호는 최대 4개입니다.
- [서울시 가로변 승차대 표준설계도](https://publicdesign.seoul.go.kr/web/noti/arch/archArccDetail.do?archv_no=F1027077AA4B0176E053C0A8A022FBF7&archv_cntnts_no=31E9E2C6FDA40110E063C0A8A022DD53), [북창동 정류장](https://mediahub.seoul.go.kr/archives/169386), [도로명판 안내](https://www.juso.go.kr/introduction/RoadAddress?section=section_04), [종로 표지](https://commons.wikimedia.org/wiki/File:Jong-ro_Sign.jpg)와 [가로등](https://news.seoul.go.kr/gov/archives/539324)을 참고했습니다. 정류장 쉼터는 도로 폭을, 방향 표지는 진행 방향과 인근 역 좌표를 이용해 추정했습니다.
- [기아 K5](https://www.kia.com/kr/vehicles/k5/specification), 현대 [쏘나타 택시](https://www.hyundai.com/kr/ko/e/vehicles/sonata-taxi/intro)·[싼타페](https://www.hyundai.com/kr/ko/e/vehicles/santafe/intro)·[포터Ⅱ](https://www.hyundai.com/kr/ko/e/vehicles/porter2/intro)·[스타리아](https://www.hyundai.com/kr/ko/e/vehicles/the-new-staria-hybrid/intro) 및 [서울 전기버스](https://www.etnews.com/20220418000180) 사진과 제원을 참고했습니다. 차체 윤곽과 유리, 바퀴, 도색은 직접 만든 근사 모델입니다.
- OSM에서 지상 철도 주변 편의점과 건물·도로를 대조한 125개 후보 중 지형과 건물 조건에 맞는 곳에 매장을 배치했습니다. [GS25](https://www.fnnews.com/news/202308150501040933), [CU](https://www.mk.co.kr/en/business/11011929), [세븐일레븐](https://www.koreanwonexchange.jp/exchange/wowpass/407/), [이마트24](https://www.seoulnavi.com/shop/3266/) 사진에서 간판 색과 외형을 참고했습니다. 사진과 로고 원본 파일은 포함하지 않았습니다.

## 공항철도 일반열차 223편성

[공항철도 차량기지 반입 영상](https://www.youtube.com/watch?v=PnVALjQA0xU&t=118s), [주행 시험 기록](https://www.youtube.com/watch?v=Rr-qd-bRdO8&t=156s), [외부 촬영](https://www.youtube.com/watch?v=_XKAIfdnQ1o&t=15s), [객실 사진](https://wmiraew.tistory.com/374), [출입문 위 노선도](https://www.youtube.com/watch?v=A2Oj4Jx2TTQ), [신형 전동차 소개](https://www.fnnews.com/news/202509120831124939)를 참고했습니다. 독립 계기 화면 세 개와 보조 모니터, 6인 좌석, 수하물 선반, 개방형 연결통로를 제작했습니다. 표시기 문안과 갱신 주기, 설비 치수와 위치는 사진을 바탕으로 추정했습니다. 적용 대상은 일반열차입니다.

중랑역 [본선](https://www.openstreetmap.org/way/405047359), [대피선](https://www.openstreetmap.org/way/405047350), [망우선 분기](https://www.openstreetmap.org/way/404546101)를 이용해 통과열차가 회기·상봉 방면으로 이어지도록 했습니다. 경춘선과 경의중앙선이 같은 구간에서 만나는 KTX 시각은 상봉역 중심을 기준으로 하며 별도 KTX 저상홈은 생략했습니다.

## 종단 설비와 정차 방호

- [서울시 신호 설비](https://news.seoul.go.kr/citybuild/archives/200445)와 [7호선 건설 자료](https://www.codil.or.kr/filebank/construction/SP/CIGCSP510255/CIGCSP510255.pdf#page=2)를 참고해 장암은 ATC와 승강장 통신 루프를 적용했습니다. [경인선](https://k-raildex.com/lines/line-gyeongin/)과 [수인선](https://k-raildex.com/lines/line-suin/)의 인천역은 ATS로 구분했습니다. [SR 자료의 그림 6-33과 표 8-14](https://www.srail.or.kr/editor/2022/09/27/file2.pdf#page=260)를 참고해 정차위치표지와 정지 한계표지, 지상자 외형을 만들었습니다. 정차점 기준 위치와 제동 곡선은 게임에서 추정했습니다.
- 차막이는 OpenStreetMap의 [개화](https://www.openstreetmap.org/node/2351052961), [수인분당선 인천](https://www.openstreetmap.org/node/5910775270), [에버라인 기흥](https://www.openstreetmap.org/node/5892827672), [의정부경전철 차량기지임시승강장](https://www.openstreetmap.org/node/6385356935) 선로 끝을 게임 선형에 투영했습니다. 충격량과 탈선 동작은 시각 효과를 위한 가정입니다.

## 노량진역과 한강철교

- [연천발 인천행](https://www.openstreetmap.org/relation/16850861)과 [청량리발 천안 급행](https://www.openstreetmap.org/relation/10565519)은 D선 하행, [천안발 청량리 급행](https://www.openstreetmap.org/relation/10565521)은 D선 상행을 기준으로 삼았습니다. [서울발](https://www.openstreetmap.org/relation/10685419)·[서울행](https://www.openstreetmap.org/relation/10685420) 경부 급행은 C선, [용산발](https://www.openstreetmap.org/relation/16534787)·[구로발](https://www.openstreetmap.org/relation/16534788) 급행선 운행은 B·A선으로 구분했습니다.
- [선상역사 사진](https://commons.wikimedia.org/wiki/File:Noryangjin_Station_in_2018.jpg), [출입구와 승강기](https://brunch.co.kr/@soujirou83/421), [승강장 배치](https://ko.wikipedia.org/wiki/노량진역#1호선_승강장), [무궁화호 후부 영상](https://www.youtube.com/watch?v=11Lu96qJOYE&t=366s)을 비교했습니다. 5번 고상홈과 6번 저상홈 단차, 7번 저상홈의 높이와 폭은 추정값입니다.
- [수산시장 설계사 사진](https://www.spacea.com/renew/works_detail.html?idx=645), [운동장 방구망과 담장](https://sjhitec.co.kr/galleryboard/?bmode=view&idx=6644056), [시장 건물 지도](https://www.openstreetmap.org/way/606419988)에서 외벽, 지붕, 옛 시장 부지의 그물망과 콘크리트 담을 참고했습니다. [국가철도공단 궤도 사진](https://www.kr.or.kr/sub/info.do?m=05040301)을 참고해 PC 침목과 체결구를 모델링했습니다. 예비 레일, 침목, 케이블 릴은 여유 공간에 추정 배치했습니다.

## 지상 구간의 가선 지지물

[SR 도시철도 시스템 일반 7.2.1.2.1](https://www.srail.or.kr/editor/2022/09/27/file2.pdf#page=188)의 지지물 구분과 아래 영상을 참고했습니다. 표에 든 구간의 형상을 인근 선로에 적용했습니다. 경간, 높이, 급전선 수와 전주별 위치는 근사값입니다.

| 구간 | 비교한 지점과 외형 |
| --- | --- |
| 1호선 | [노량진](https://www.youtube.com/watch?v=11Lu96qJOYE&t=352s) 복선별 빔과 상부 철틀, [경인선](https://www.youtube.com/watch?v=vVKWyFbRGKY&t=2305s) 횡단 트러스, [경부선](https://www.youtube.com/watch?v=S9hQu2RW5nw&t=5150s) 복복선 위 급전선틀, [방학](https://www.youtube.com/watch?v=vVKWyFbRGKY&t=5530s) 원형주와 [의정부](https://www.youtube.com/watch?v=vVKWyFbRGKY&t=6850s) 조합철주 |
| 서울 지상 구간 | [2호선](https://www.youtube.com/watch?v=gPu-4oOsXZc&t=80s)과 [3호선](https://www.youtube.com/watch?v=-9OR7YaHIpM&t=82s) 고가 복선 위의 낮은 빔 |
| 수도권 | [경의선](https://www.youtube.com/watch?v=Rtw5IQgPVdw&t=560s) 대피선, [안산선](https://www.youtube.com/watch?v=Xb9Mz3hb3k0&t=1570s)과 [경강선](https://www.youtube.com/watch?v=y1SC3C0GhiI&t=1180s) 지상 기둥 |
| 공항철도 | [수색 부근](https://www.youtube.com/watch?v=JE5gdh1exTA&t=25s)의 방음벽 옆 원형주와 상부 지지대. 분기부는 유사 구간을 바탕으로 추정 |

## 용산 북단과 영등포·신도림

- [용산 북단 운전실 영상](https://www.youtube.com/watch?v=vVKWyFbRGKY&t=4077s)과 OpenStreetMap의 [용산선](https://www.openstreetmap.org/relation/8818553), [고속열차 연결선](https://www.openstreetmap.org/relation/12239797)을 대조해 녹색 거더와 벽식 교각을 배치했다. 철도 선형은 way 308993307·308993311·380059536·380059578을 참고했다. 고가의 높이, 분기부 접속과 지지물 간격은 추정치다. 일반열차 시각표의 서울~청량리 사이 운행 시각은 보간한다.
- 용산 북쪽 고가 아래 일반선과 구내선은 [경부1선](https://www.openstreetmap.org/way/27694985), [측선](https://www.openstreetmap.org/way/380059565), [반대 방향 선로](https://www.openstreetmap.org/way/770798673)와 way 380059562·380059550·380059551을 참조했다. 전철선 기준 횡단면 사이를 보간하고 구내 분기와 교각 이격은 게임 선형에 맞췄다.
- 영등포역은 [전면](https://www.youtube.com/watch?v=vVKWyFbRGKY&t=3368s), [후면](https://www.youtube.com/watch?v=11Lu96qJOYE&t=579s), [고가차도 로드뷰](https://map.kakao.com/?panoid=1212737322&pan=148&zoom=0&map_type=TYPE_MAP&map_attribute=ROADVIEW&urlX=479373.0&urlY=1115800.0)와 OSM 624851875~624851882를 참고했다. 선로 높이는 주변 개활지 표고에서 추정한 16m로 통일했다.
- 신도림은 [구내 선로 영상](https://www.youtube.com/watch?v=vVKWyFbRGKY&t=3170s), [선상역사](https://www.openstreetmap.org/way/553675216), [Esri World Imagery](https://server.arcgisonline.com/ArcGIS/rest/services/World_Imagery/MapServer/tile/18/101568/223471)를 참고했다. 지붕과 구 승강장 치수는 사진에서 추정했다. 위성사진과 거리 영상은 형태 확인에만 사용했다.

## 구로 분기와 경인선

- 구로 [선상역사](https://www.openstreetmap.org/way/252928033)와 [환승육교](https://www.openstreetmap.org/way/842067227)는 [구로역 로드뷰](https://map.kakao.com/?panoid=1212673747&pan=120&zoom=0&map_type=TYPE_MAP&map_attribute=ROADVIEW&urlX=473537.0&urlY=1112020.0), [경인선 상행](https://www.youtube.com/watch?v=vVKWyFbRGKY&t=2896s)과 대조했다. 남쪽 입체교차는 [경부선 하행](https://www.youtube.com/watch?v=S9hQu2RW5nw&t=1970s)과 OSM 311725666·311725639·315014331·311725625·314992663을 기준으로 구현했다. 분기와 교각 간격은 근사했다.
- 구일역은 [구로 착발 영상](https://www.youtube.com/watch?v=16R3CetB4Sg), [안양천 쪽 로드뷰](https://map.kakao.com/?panoid=1212851820&pan=359.3&zoom=0&map_type=TYPE_MAP&map_attribute=ROADVIEW&urlX=471557.0&urlY=1110302.0), OSM 311725617·311725620·311725621·311725670을 참고했다. 4번 상층과 1~3번 하층의 높이 차는 8.8m로 추정했다.
- 개봉~동인천 18개 역은 OSM의 승강장 외곽을 사용했다. 역별 폭과 참조한 way 번호는 [승강장 표](../../src/seoul/gyeongin-platforms.ts)에 있다. 통과선 난간은 [중동역 사진](https://www.fnnews.com/news/202602140727297882)을 참고했다. 오류동 유치선은 [인천연구원 배선도](https://www.ii.re.kr/storage/report/BB0000007691.pdf#page=56), [현장 사진](https://www.codil.or.kr/filebank/original/RK/OTKCRK185143/OTKCRK185143.pdf#page=57), [도로 쪽 시야](https://map.kakao.com/?panoid=1212988073&pan=158&zoom=0&map_type=TYPE_MAP&map_attribute=ROADVIEW&urlX=465608.0&urlY=1110017.0)와 대조했다. 분기 위치와 선간 거리는 게임 안의 승강장과 주행 경로에 맞췄다.
- 인천역 [배선 자료](https://www.ii.re.kr/storage/report/BB0000013176.pdf), [2번선 직선화 보도](https://www.youtube.com/watch?v=Xfu1MQ4NKJA)와 OSM 차막이 2394400586·2394400540·2394400539를 참고했다. 10량 편성 중심을 기준으로 정차점을 옮기고 시각표에 승강장 정보가 없어 1번 도착, 2번 출발로 정했다.
- [일반열차 전방](https://www.youtube.com/watch?v=vVKWyFbRGKY&t=1251s), [정차역 진입](https://www.youtube.com/watch?v=vVKWyFbRGKY&t=1467s), [급행 부개 통과](https://www.youtube.com/watch?v=ljT6kYDY1Q4&t=901s), [SR 교재](https://www.srail.or.kr/editor/2022/09/27/file2.pdf#page=111)를 참고했다. 3등식 진행등의 녹색과 청록색은 영상에 보이는 색을 근사했다. 공식 색도와 노선별 규격은 확인하지 못했다. 게임의 선행 열차 위치는 시각표에서 추정한다. 자갈과 침목 색은 [소사 부근 영상](https://www.youtube.com/watch?v=vVKWyFbRGKY&t=2305s)을 기준으로 조정했다.

## 지하 터널과 강체 전차선

- 9호선은 [여의도와 샛강 주행 영상](https://www.youtube.com/watch?v=rgWF_vBONXU&t=165s), 서울시의 [2단계 연결](https://news.seoul.go.kr/citybuild/archives/204495), [석촌역~방이사거리 524m](https://news.seoul.go.kr/citybuild/archives/215233), [올림픽공원 1,274m 단선병렬 터널](https://news.seoul.go.kr/citybuild/archives/216475) 자료를 참조했다. 게임은 역 사이 대표 단면을 사용하므로 실제 개착·아치·실드 공법 경계와 다를 수 있다.
- 신분당선 지하 구간은 [신사~강남 주행 영상](https://www.youtube.com/watch?v=K0zVF_Sr4Hk&t=85s)과 [SR 교재](https://www.srail.or.kr/editor/2022/09/27/file2.pdf#page=192)를 참고했다. R-Bar 알루미늄 단면, 전차선, 절연 지지물과 이음부를 각각 모델링했다. 지지 간격과 높이는 추정값이다.

- [한국터널공학회 터널기술 제3권 제4호의 903공구 설계 단면과 환기 계획](https://www.apub.kr/ebook/jkta/tunnel_3-4/tunnel_3-4.pdf#page=7)을 참고해 공항시장~신방화 구간의 복선 아치 중앙에 격벽을 설치했다. 길이는 계획도에서 읽은 약 533m, 선로 중심 간격은 도면 범위 안에서 4.65m로 잡았다. [국회 구간 굴진 기록](https://www.newswire.co.kr/newsRead.php?no=108728)에 나온 상·하행 합계 2,390m와 1,224m를 양방향에 균등 배분해 당산 쪽 1,195m, 여의도 쪽 612m에 각각 원형 터널을 배치했다. 역간 중앙 기준의 시종점과 입구 형상은 게임용 추정이다. [서울시 3단계 시공 안내](https://news.seoul.go.kr/citybuild/archives/210308)의 919~921공구도 참고했다.
- [같은 논문의 910공구 설계도 그림 18·21](https://www.apub.kr/ebook/jkta/tunnel_3-4/tunnel_3-4.pdf#page=17)에서 복선 터널 두 구간의 길이 315.42m와 161.376m, 가운데 개착 환기구 길이 31.30m를 읽었다. [샛강역 거리표](https://k-raildex.com/stations/stn-saetgang/) 17.7km를 기준으로 첫 아치 시작을 약 414m 떨어진 지점으로 잡았다. 정차 위치와 환기구 루버 등 세부 형상은 추정했다.

## 9호선 지하 승강장

- 서울시메트로9호선의 [김포공항역 평면·단면도 A-102·103·111](https://www.g2b.go.kr/pn/pnp/pnpe/UntyAtchFile/downloadFile.do?bidPbancNo=20240909684&bidPbancOrd=000&fileSeq=15&fileType=&prcmBsneSeCd=07#page=8), [공항철도 안내](https://www.airportrailroad.com/train/normal/info/050/0), [지하 3층](https://www.youtube.com/watch?v=3AtYkI4Ha9A&t=25s)과 [지하 4층](https://www.youtube.com/watch?v=3AtYkI4Ha9A&t=56s) 영상을 참고했다. 지하 3층은 중앙보훈병원과 서울역 방면, 지하 4층은 개화와 인천공항 방면이다. 승강장 길이 약 200m와 층간 높이 차 약 6.9m를 적용했다. 진입부 단선 구간의 길이와 내부 시설물 위치는 추정했다.
- 가양역은 [설계도 A-501, 21쪽](https://www.g2b.go.kr/pn/pnp/pnpe/UntyAtchFile/downloadFile.do?bidPbancNo=20240909598&bidPbancOrd=000&fileSeq=15&fileType=&prcmBsneSeCd=07#page=21)의 내폭 27.8m와 승강장 길이 165m를 적용했다. 양쪽 섬 폭과 계단 위치는 도면 비례를 따랐다. [급행](https://commons.wikimedia.org/wiki/File:20250508_가양역_급행_역명판.jpg)과 [일반](https://commons.wikimedia.org/wiki/File:20250508_가양역_일반_역명판.jpg) 안내, [실내 마감](https://platfrom.tistory.com/entry/가양역서울), [빨간색 띠와 유리문](https://www.youtube.com/watch?v=fjo0hN96TrY&t=10s)을 대조했다. 마곡나루·동작의 문 위 안내도 승강장 면별로 구분했다.
- [여의도역 승강장](https://commons.wikimedia.org/wiki/File:20260712_9호선_여의도역_승강장.jpg)과 [안전문](https://commons.wikimedia.org/wiki/File:20250601_9호선_여의도역_스크린도어.jpg), [샛강역 안전문](https://commons.wikimedia.org/wiki/File:20260727_9호선_샛강역_스크린도어.jpg), [봉은사역 역명판](https://commons.wikimedia.org/wiki/File:20260830_봉은사역_역명판.jpg), [석촌역 승강장](https://commons.wikimedia.org/wiki/File:20240902_석촌역_9호선_승강장.jpg)과 [벽면 역명판](https://commons.wikimedia.org/wiki/File:20230325_9호선_석촌역_역명판.jpg)을 참고해 나머지 지하 35개 역의 조명, 기둥과 표지 양식을 구분했다. 부역명은 사진 촬영 당시 표기를 참고했다. 개별 역 계단의 절대 위치와 출구 전체는 조사하지 못했다.

## 상가와 보행 시설

- [소상공인시장진흥공단 상가(상권)정보](https://www.data.go.kr/data/15083033/fileData.do) 2026년 9월 30일 자료의 상호, 업종과 층 정보를 지도 좌표로 연결했습니다. 지도 건물·도로에 맞춘 점포 배치와 도로 시설 자료에는 © [OpenStreetMap contributors](https://www.openstreetmap.org/copyright), ODbL 1.0이 적용됩니다. 점포의 폭과 층 정보가 없는 곳의 배치, 유리벽과 내부 집기는 추정입니다.
- [카페 사진](https://www.foodnews.co.kr/news/articleView.html?idxno=112713)과 [점포 외관](https://www.mk.co.kr/news/economy/11213949)을 참고했습니다. [노량진](https://map.kakao.com/?panoid=1212071323&map_attribute=ROADVIEW), [석계](https://map.kakao.com/?panoid=1197569988&map_attribute=ROADVIEW), [동인천](https://map.kakao.com/?panoid=1214030454&map_attribute=ROADVIEW), [송현시장](https://map.kakao.com/?panoid=1214032075&map_attribute=ROADVIEW) 거리 사진으로 확인한 가판대와 차양은 게임의 도로 폭에 맞춰 배치했습니다.
- [도로안전시설 설치 및 관리 지침](https://www.law.go.kr/LSW/admRulInfoP.do?admRulSeq=2100000283726)과 [서울시 보행신호등](https://mediahub.seoul.go.kr/archives/2013423)을 외형에 참고했습니다. 지도의 교통정온화 표식에는 고원식 횡단보도 등 여러 종류가 포함됩니다.
- 경춘선 마석 터널 주변은 [위성사진](https://server.arcgisonline.com/ArcGIS/rest/services/World_Imagery/MapServer/tile/18/101432/223791), [거리 사진](https://map.kakao.com/?panoid=1202946491&pan=105&map_attribute=ROADVIEW), [마을길 접속점](https://www.openstreetmap.org/way/1227652835)을 대조했습니다. 지형과 도로의 높이는 게임용 보간 결과입니다. 개화역의 전차선과 기지 진입부는 [개화역 주행 영상](https://www.youtube.com/watch?v=F3eXA1j1wWw)을 참고했습니다.
