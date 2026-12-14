# 수도권 전철 시뮬레이터 자료 출처

이 게임은 비공식 개인 프로젝트입니다. 철도 운영기관의 공식 시뮬레이터나 운행 안내 서비스가 아닙니다.

## 지리 정보와 위성 영상

- © [OpenStreetMap contributors](https://www.openstreetmap.org/copyright). [Geofabrik South Korea](https://download.geofabrik.de/asia/south-korea.html)의 2026년 12월 추출본에서 철도 경로, 역, 건물, 도로, 수계를 가공했습니다. OpenStreetMap에서 파생한 데이터베이스에는 [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/)이 적용됩니다. 변환 코드는 저장소의 `scripts/seoul`에 있습니다.
- **Contains modified Copernicus Sentinel data 2025**. [Sentinel-2 L2A COG](https://registry.opendata.aws/sentinel-2-l2a-cogs/)의 2025년 7월 10일 가시광 합성 영상에서 선로 주변을 추출해 재투영·재표본화하고 수면과 녹지를 추정했습니다. 원본은 S2C의 타일 52SCG, 52SBG, 52SCF, 52SCH, 52SBF, 52SBH입니다. [Copernicus 이용 조건](https://dataspace.copernicus.eu/terms-and-conditions)
- [Terrain Tiles](https://registry.opendata.aws/terrain-tiles/) by Mapzen. Terrarium 타일에서 지형 높이를 추출했습니다. [원자료 및 귀속 표시](https://github.com/tilezen/joerd/blob/master/docs/attribution.md)에는 NASA, USGS, SRTM 등을 포함한 출처별 조건이 나와 있습니다.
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
