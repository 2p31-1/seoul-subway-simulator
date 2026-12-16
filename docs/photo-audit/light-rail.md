# 경전철·공항 자기부상 실사 대조

[전 역 검토](../seoul-station-audit.md)의 의정부부터 공항 자기부상까지 71역. GTX-A는 제외했다. [역 목록](../../public/data/seoul.json)의 정방향 순서이며 의정부 공통 구간은 `Kj`와 `KjD`를 각각 찍고 한 행에 묶었다. 실사 71건과 Metal 86장을 대조했다. 45역은 승강장 공간, 26역은 외관·표지 등 부분 대조다. 역번호는 앱 검색용이다.

```sh
~/Applications/SeoulMetal.app/Contents/MacOS/seoul-metal --route Kj --station 범골 \
  --view platform --time 12:00 --hide-hud --capture "$TMPDIR/Kj-U112.png"
```

- **Metal**은 설치본 `2422d8c`의 정방향 주간 승강장 화면이다. 재빌드하지 않았다. 역방향·야간·화면 밖 설비는 미대조다. 화면에 안 보인다는 사실과 모델에 없다는 판단을 구분한다.
- **웹**은 같은 리비전의 코드 대조다. 웹 렌더 실측은 전 역 미대조다. 아래 **외부**·**지하**는 [지상 판정](../../src/seoul/network.ts#L80)과 [역사 분기](../../src/scene/station.ts#L107)를 따른다. 외부는 [일반 경사 지붕](../../src/scene/openStation.ts#L214)·[철골 지주와 소형 표지](../../src/scene/openStation.ts#L280), 지하는 [벽 띠](../../src/scene/station.ts#L305)·[선형 조명](../../src/scene/station.ts#L739)이다. 양쪽 모두 [한국형 전고 승강장문](../../src/scene/station.ts#L386)을 기본으로 쓴다.
- 링크는 직접 본 사진의 출처다. Commons는 파일 설명의 촬영일 기준이며, 기사 게재일은 따로 표시했다. **부분**은 표지·외관 등 특정 부분만 확인한 경우다. 사진의 연도와 현재가 다를 수 있어 과거 시설을 그대로 복원하라는 뜻은 아니다.

## 의정부경전철 `Kj`·`KjD` — 16역

두 계통 모두 검은 가로형 매달림 역명판, 주황 띠 각기둥, 청회색 측판 위가 열린 모습이다. 실사에서 창가 세로판과 가새가 보이는 역은 웹의 소형 기둥 표지·처마 버팀대와도 다르다. 창가 사진만으로 승강장문 형식이나 계단 위치를 결정하지 않는다.

| 역 | 사진·시점 | 직접 확인한 구조 | 웹·Metal 차이와 수정 대상 |
|---|---|---|---|
| U110 발곡 | [2021 외경](https://commons.wikimedia.org/wiki/File:Balgok_stn.png) | 하천변 고가, 청색 외피와 노란 테두리, 외부 계단 | 부분. 웹 외부 분류와 부합. Metal 내부에서 외피·계단 미대조 |
| U111 회룡 | [2012 벽면](https://commons.wikimedia.org/wiki/File:111_U111_Hoeryong_06.jpg) | 밝은 패널 벽 앞 갈색 세로판과 장비함 | 부분. 두 모델의 공통 기둥 표지 대신 벽면 표지 검토. 벽 전체 길이는 불명 |
| U112 범골 | [2012 창가](https://commons.wikimedia.org/wiki/File:U112_Bumgol_01.jpg) | 창 너머 녹색 망, 청색 대각재, U112 세로판 | 부분. 두 모델에 창호·가새 검토. 이 각도로 운동장 배치는 미대조 |
| U113 경전철의정부 | [2012 창가](https://commons.wikimedia.org/wiki/File:U112_LRT_Uijeongbu_12.jpg) | 파일명과 달리 표지에 U113 의정부. 창 너머 근접 건물과 사선재 | 부분. Metal 가로판만으로는 창가 세로판을 대체하지 못함. 웹도 창틀 필요 |
| U114 의정부시청 | [2012 창가](https://commons.wikimedia.org/wiki/File:U114_Uijeongbu_City_Hall_01.jpg) | 상부 막음판 아래 큰 창과 양쪽 사선재, 시청 표기 | 부분. 양쪽 모두 지붕까지 이어지는 창벽 검토 |
| U115 흥선 | [2012 계단 옆](https://commons.wikimedia.org/wiki/File:U115_HeungSeon_01.jpg) | 난간 뒤 전면 창, 중간 가로대와 청색 가새 | 부분. Metal 벤치 뒤 개방부와 다름. 웹 처마 아래 창벽 추가 검토 |
| U117 의정부중앙 | [2012 창가](https://commons.wikimedia.org/wiki/File:U117_ijeongbu_Jungang_01.jpg) | 창 하단 돌출 개폐창, 기둥 양옆 사선재 | 부분. 두 모델 모두 고정 측판과 별도로 개폐창·프레임 필요 |
| U118 동오 | [2012 에스컬레이터 옆](https://commons.wikimedia.org/wiki/File:U118_Dongo_01.jpg) | 유리 난간과 뒤편 창, 건너편 아파트 | 부분. 두 모델의 외부형과 달리 난간 뒤도 유리로 둘러싸임 |
| U119 새말 | [2012 측면](https://commons.wikimedia.org/wiki/File:U119_Saemal_01.jpg) | 긴 유리 난간 너머 격자 창과 하부 패널 | 부분. Metal 측판 위 빈 공간, 웹 외부형에 창 분할 검토 |
| U120 경기도청북부청사 | [2012 창가](https://commons.wikimedia.org/wiki/File:U120_Geonggido_north_goverment_office_01.jpg) | 에스컬레이터 끝, 긴 세로 역명판과 창 상단 패널 | 부분. 가로판 외에 긴 기둥 표지·창 상부 마감 필요 |
| U121 효자 | [2012 창가](https://commons.wikimedia.org/wiki/File:U121_Hyoja_01.jpg) | 난간 옆 세로판, 창과 낮은 불투명 하단 | 부분. 두 모델 모두 하단 위 창과 대각재 검토 |
| U122 곤제 | [2012 창가](https://commons.wikimedia.org/wiki/File:U122_Gonjae.jpg) | 창 너머 녹지와 전선, 기둥 왼쪽 가새 | 부분. 두 모델의 처마와 측벽 사이 유리 분할 검토 |
| U123 어룡 | [2012 창가](https://commons.wikimedia.org/wiki/File:U123_Eoyong_01.jpg) | 계단 난간, 창 아래 띠 바닥, 사선재 한 쌍 | 부분. Metal 단색 바닥과 다름. 웹·Metal 창틀 및 난간 구간 바닥 검토 |
| U124 송산 | [2012 창가](https://commons.wikimedia.org/wiki/File:U124_Songan_01.jpg) | 금속 손잡이와 그 뒤 청색 대각재, 세로판 | 부분. 두 모델 모두 개방 측면 대신 난간 뒤 창벽 검토 |
| U125 탑석 | [2012 창가](https://commons.wikimedia.org/wiki/File:U125_Tapseok_01.jpg) | 기둥 옆 아래가 열린 환기창, 양쪽 가새 | 부분. 양 계통에 창 모듈 공유. 분기·종착 설비 미대조 |
| 임시 차량기지임시승강장 (`KjD`만) | [2021-11-03 이데일리 게재·의정부시 제공](https://image.edaily.co.kr/images/Photo/files/NP/S/2021/11/PS21110300975.jpg) | 출입문에서 열차 쪽. 아치형 철골 지붕 아래 개집표기, 금속 난간, T자 유도블록과 열차 옆 낮은 울타리 | **별도 모델 우선**. 웹 일반 지붕·전고문, Metal 개방형 고가역·높은 문과 다름. 사진에서 보이는 입구와 난간부터 분리 |

## 용인경전철 `Kk` — 15역

모두 2013-04-27 승강장 사진이다. 당시의 낮은 유리 난간과 웹·Metal의 높은 문이 다르지만 **현재 문 형식은 미대조**이므로 철거 근거로 쓰지 않는다. 웹은 외부형 경사 지붕, Metal은 선로 위로 하늘이 보이는 평평한 차양과 녹색 띠 각기둥이다. 지붕을 하나로 통일하지 말고 아래처럼 곡률·채광 위치를 나눌 필요가 있다.

| 역 | 사진·시점 | 직접 확인한 구조 | 웹·Metal 차이와 수정 대상 |
|---|---|---|---|
| Y110 기흥 | [2013 승강장](https://commons.wikimedia.org/wiki/File:Giheung-y-s.JPG) | 삼각 트러스와 아치형 중앙 천창, 광택 바닥과 대기 의자 | 양쪽 렌더러 모두 중앙부까지 트러스로 연결. Metal 사각 기둥 열과 넓은 실사 통로 비교 필요 |
| Y111 강남대 | [2013 선로 쪽](https://commons.wikimedia.org/wiki/File:Gangnam_university-s.jpg) | 둥근 타일 기둥과 낮은 금속 천장, 맞은편 상행 에스컬레이터 | 두 모델의 각진 지주를 원주로 바꾸고 천장 아래 선형 조명 검토 |
| Y112 지석 | [2013 승강장 끝](https://commons.wikimedia.org/wiki/File:Jiseok-s.JPG) | 비교적 평평한 보, 직사각 채광창, 끝 전면 유리 | Metal 차양과 달리 빛이 지붕 안으로 듦. 웹 경사면에 채광 구간 필요 |
| Y113 어정 | [2013 승강장](https://commons.wikimedia.org/wiki/File:Eojeong-s.JPG) | 직선 횡보, 가운데 밝은 격자 띠와 외측 창 | 두 모델의 분리 차양 대신 중앙 채광대와 유리벽 검토 |
| Y114 동백 | [2013 승강장](https://commons.wikimedia.org/wiki/File:Dongbaek-s.JPG) | 사각 천창과 유리 난간, 맞은편 긴 창 | 두 모델의 일반 지붕과 다름. 유리 난간 옆 통로와 천창 분리 |
| Y115 초당 | [2013 계단 쪽](https://commons.wikimedia.org/wiki/File:Chodang-s.JPG) | 평보 사이 두 열의 사각 천창, 계단 유리 난간, 바닥에 격자 그림자 | 일반 차양 대신 양쪽 모두 격자 천창·채광 그림자 검토 |
| Y116 삼가 | [2013 승강장](https://commons.wikimedia.org/wiki/File:Samga-s.JPG) | 평평한 지붕 아래 길게 이어지는 천창, 한쪽 창면 | 웹·Metal 지붕의 불투명 구간 일부를 채광창으로 분리 |
| Y117 시청·용인대 | [2013 선로 쪽](https://commons.wikimedia.org/wiki/File:Sicheongyongindae-s.JPG) | 굵은 곡선 횡보, 아치 정상의 분할 천창 | 두 모델의 각진 차양 대신 아치와 짧은 채광 패널 검토 |
| Y118 명지대 | [2013 선로 쪽](https://commons.wikimedia.org/wiki/File:Myeongjidae-s.JPG) | 맞은편까지 이어지는 굽은 리브, 외측 유리벽 | Metal은 벽 상부가 열림. 웹도 측벽과 지붕을 함께 연결 |
| Y119 김량장 | [2013 승강장 끝](https://commons.wikimedia.org/wiki/File:Gimnyangjang-s.JPG) | 아치 옆 긴 창과 채광 띠, 광택 있는 바닥 | 양쪽 모두 창벽과 곡면 지붕 필요 |
| Y120 용인중앙시장 | [2013 옛 운동장·송담대](https://commons.wikimedia.org/wiki/File:Undongjangsongdamdae-s.JPG) | 아치 중앙 채광부, 끝 유리문과 창가 좌석 | 웹·Metal 지붕과 끝단 수정. 개명 전 표기는 복원 대상 아님 |
| Y121 고진 | [2013 승강장](https://commons.wikimedia.org/wiki/File:Gojin-s.JPG) | 내려가는 계단과 선로 사이 통로, 격자 천창의 그림자 | Metal 기둥 열과 다름. 웹도 계단 상부와 평천장 채광 검토 |
| Y122 보평 | [2013 승강장](https://commons.wikimedia.org/wiki/File:Bopyeong-s.JPG) | 큰 외창 옆 에스컬레이터, 위쪽은 직선형 보와 밝은 직사각 채광대 | 두 모델 모두 선로 위까지 이어지는 보·채광대 검토 |
| Y123 둔전 | [2013 승강장](https://commons.wikimedia.org/wiki/File:Dunjeon-s.JPG) | 선로 옆 난간과 창가 계단 입구, 활 모양 횡보 | 웹·Metal 천장에 활 모양 보 추가 검토 |
| Y124 전대·에버랜드 | [2013 승강장](https://commons.wikimedia.org/wiki/File:Jeondae_Everland-s.jpg) | 낮은 판 천장 아래 사각 조명, 창가에서 올라가는 계단과 에스컬레이터 | Metal 일반 기둥 열과 다름. 웹도 계단실·낮은 천장 연결 검토 |

## 우이신설선 `Kl` — 13역

웹 지하형의 [문 상자·유리 띠](../../src/scene/openStation.ts#L62)는 기본 회색과 청회색이다. Metal은 연두 띠 벽·각기둥, 검은 매달림 역명판, 어두운 바닥이 반복된다. 실사의 짙은 문 상부·가느다란 연두선과 벽 매입 역명판을 구분해야 한다.

| 역 | 사진·시점 | 직접 확인한 구조 | 웹·Metal 차이와 수정 대상 |
|---|---|---|---|
| S110 북한산우이 | [2018 승강장](https://commons.wikimedia.org/wiki/File:Bukhansan_Ui_Station_Platform_1.jpg) | 문 위 두 줄 조명, 벽면 대형 지도와 출구 안내 | 웹 선형등은 유사. Metal은 중앙 한 줄이 두드러짐. 지도·문 상부 조명 검토 |
| S111 솔밭공원 | [2018 승강장](https://commons.wikimedia.org/wiki/File:Solbat_Park_Station_Platform_1.jpg) | 밝은 광택 바닥, 적색 유리 띠, 벽 가까이 열린 통로 | 웹 유리 띠 색, Metal 바닥·통로 기둥 검토 |
| S112 4.19민주묘지 | [2018 승강장](https://commons.wikimedia.org/wiki/File:April_19th_National_Cemetery_Station_Platform_1.jpg) | 광고판 아래 벽 벤치와 승차 위치별 노란 바닥 표식 | Metal 벤치는 있으나 기둥이 통로에 돌출. 웹·Metal 문 앞 표식 검토 |
| S113 가오리 | [2017 벽](https://commons.wikimedia.org/wiki/File:Gaori.jpg) | 검은 판에 다국어 역명, 이웃 역과 점선 화살표 | 부분. 웹 벽 띠·Metal 매달림판과 별도인 매입판 검토 |
| S114 화계 | [2017 승강장](https://commons.wikimedia.org/wiki/File:Hwagye_Platform.jpg) | 흰 패널 벽과 목재 벤치, 벽 내 소방함, 출구 안내 | 웹 벽 분할·소방함, Metal 기둥 없이 이어지는 벤치 통로 검토 |
| S115 삼양 | [2017 벽](https://commons.wikimedia.org/wiki/File:Samyang.jpg) | 어두운 회색 패널에 검은 직사각 역명판과 녹색 로고 | 부분. 양쪽 모델에 벽판 비례와 로고 검토 |
| S116 삼양사거리 | [2018 문](https://commons.wikimedia.org/wiki/File:Samyang_Sageori_Station_Screendoor_1.jpg) | 문 위 연두선, 양쪽 역명 사이 소형 전광판 | 부분. 웹 회색 문 상자와 Metal 빈 문 상부에 표시기 검토 |
| S117 솔샘 | [2018 벽](https://commons.wikimedia.org/wiki/File:Solsaem_Station_1.jpg) | 밝은 금속 패널 한 칸에 검은 역명판, 옆 별도 안내문 | 부분. 양쪽 모델의 수평 띠와 다른 패널 분할 필요 |
| S118 북한산보국문 | [2018 계단](https://commons.wikimedia.org/wiki/File:Bukhansan_Bogungmun_Station_Platform_1.jpg) | 문 옆 좁은 통로, 바로 올라가는 계단과 녹색 손잡이 | 웹 계단 배치와 Metal 벤치 구간의 위치를 같은 방향에서 추가 확인. 난간 마감 검토 |
| S119 정릉 | [2018 승차문](https://commons.wikimedia.org/wiki/File:Jeongneung_Station_Platform_1.jpg) | 문 위 소형 화면, 계단 옆 검정·노랑 세로 출구 표지 | 두 모델 모두 매달림 안내와 별도로 계단 입구 표지 필요 |
| S120 성신여대입구 | [2017 벽](https://commons.wikimedia.org/wiki/File:Sungshin_Women's_University.jpg) | 역명 밑 돈암 병기, 왼쪽 보문 방향 화살표 | 부분. 웹·Metal 벽 매입판의 줄바꿈 검토. 4호선은 미대조 |
| S121 보문 | [2017 승강장](https://commons.wikimedia.org/wiki/File:Ui_Bomun_Platform.jpg) | 문 앞 노란 대기 구역과 화살표, 문 위 긴 등과 안쪽 점등 | 웹 선형등과 부분 유사. Metal 두 줄 유도블록과 별도로 승차 표식 필요 |
| S122 신설동 | [2018 문](https://commons.wikimedia.org/wiki/File:Sinseol-dong_Station_Ui_LRT_Screendoor_1.jpg) | 신설동·보문 사이 다행 행선 표시기, 상단 장방형 조명 | 부분. 웹 기본 문 상자·Metal 무표기 상부와 달라 종점 문 헤더 검토 |

## 김포골드라인 `Km` — 10역

양촌만 웹 외부형이고 Metal도 이 역만 하늘이 보인다. 나머지는 웹 지하형, Metal 황색 띠 각기둥과 어두운 바닥이다. 양촌은 지상이라는 점과 승강장이 야외에 노출된다는 점을 구별해야 한다.

| 역 | 사진·시점 | 직접 확인한 구조 | 웹·Metal 차이와 수정 대상 |
|---|---|---|---|
| G100 양촌 | [2026 승강장](https://commons.wikimedia.org/wiki/File:양촌역_승강장.png) | 천장 배관 노출, 유리문·창 너머 녹지, 벽 지도와 청색 유리 난간 | **지상 실내형으로 분리**. 웹 외부 지붕과 Metal 노출된 하늘·건물은 사진과 다름 |
| G101 구래 | [2026 승강장](https://commons.wikimedia.org/wiki/File:구래역_승강장.png) | 양쪽 승강장문 사이 중앙 기둥, 커다란 원반 조명 | **배치 우선 검토**. Metal 한쪽 벽·의자와 다름. 웹 섬식 판정·조명 확인 필요 |
| G102 마산 | [2026 승강장](https://commons.wikimedia.org/wiki/File:김포마산역_승강장.png) | 얇은 천장 줄눈, 통로 위 두 화면, 파란 대기 표식 | 웹·Metal 문별 바닥 표식과 통로 위 화면 검토 |
| G103 장기 | [2026 승강장](https://commons.wikimedia.org/wiki/File:장기역_승강장.png) | 두 화면, 단차 있는 천장, 밝은 파란 대기선 | Metal 어두운 바닥과 다름. 웹도 천장 단차·표시기 배치 검토 |
| G104 운양 | [2026 승강장](https://commons.wikimedia.org/wiki/File:운양역_승강장.png) | 통로 위 짧은 곡면 천장이 반복되고 벽 쪽 금속 패널이 이어짐 | 웹 평천장과 Metal 중앙등 대신 곡면 구획 검토 |
| G105 걸포북변 | [2026 승강장](https://commons.wikimedia.org/wiki/File:걸포북변역_승강장.png) | 문 위 검은 루버, 에스컬레이터 앞 직각으로 꺾이는 유도선 | 두 모델의 공통 천장과 다름. 루버와 계단 앞 바닥 경계 검토 |
| G106 사우 | [2019 승강장](https://commons.wikimedia.org/wiki/File:GimpoGoldline-Sau_Station-Platform.jpg) | 문 위 줄지은 작은 등, 짙은 녹색 패널, 벽 쪽 흰 좌석 | 웹 선형등·Metal 목재색 벤치와 다름. 등 간격과 좌석 마감 검토 |
| G107 풍무 | [2026 승강장](https://commons.wikimedia.org/wiki/File:풍무역_승강장.png) | 천장 아래 두 화면, 벽 안내물과 검은 벤치, 청색 대기선 | 웹·Metal 승차 위치 표시와 벽 부착물, 벤치 색 검토 |
| G108 고촌 | [2026 승강장](https://commons.wikimedia.org/wiki/File:김포고촌역_승강장.png) | 통로 위 화면, 벽 쪽 긴 좌석과 끝 에스컬레이터 | Metal 전경 각기둥 위치 재검토. 웹·Metal 통로 위 표시기 검토 |
| G109 김포공항 | [2026 김포선 승강장](https://commons.wikimedia.org/wiki/File:20260618_김포_도시철도_김포공항역_승강장.jpg) | 문 옆 짙은 녹색 패널, 큰 양면 모니터와 사각 매입등 | 웹 지하 선형등·Metal 역명판 위주 구성과 달라 모니터·등 검토. 건너편은 미대조 |

## 신림선 `Kn` — 11역

웹 지하형과 Metal의 청색 수평 띠·기둥만으로는 실사의 밝은 문 상부와 출구 안내 구성을 재현하기 어렵다. Metal 화면 오른쪽을 크게 차지하는 기둥은 먼저 시점을 옮겨 **화면 가림과 실제 지주 배치**를 따로 검사할 대상이다.

| 역 | 사진·시점 | 직접 확인한 구조 | 웹·Metal 차이와 수정 대상 |
|---|---|---|---|
| S401 샛강 | [2022 신림선](https://commons.wikimedia.org/wiki/File:20220529_신림선_샛강역_승강장.jpg) | 흰 패널 끝벽, 비상구와 벽 위 녹색 표시, 광택 바닥 | 웹 벽 띠·Metal 어두운 바닥과 다름. 끝벽과 출입구 구획 검토 |
| S402 대방 | [2026 신림선](https://commons.wikimedia.org/wiki/File:20260628_신림선_대방역_승강장.jpg) | 문 정면의 휠체어·유모차 표시와 바닥 승차 표식 | 부분. 웹·Metal 고정문과 바닥에 교통약자 구역 표시 검토 |
| S403 서울지방병무청 | [2022 승강장](https://commons.wikimedia.org/wiki/File:20220531_서울지방병무청역_승강장.jpg) | 흰 문 상부, 검은 왼쪽 화살표 안내판과 끝 유리문 | Metal 우측 기둥이 전경을 가림. 웹도 역명과 별도인 출구 안내판 검토 |
| S404 보라매 | [2022 신림선](https://commons.wikimedia.org/wiki/File:20220528_신림선_보라매역_승강장.jpg) | 긴 사각등 옆 원형 환기구, 흰 벽과 좁은 색 띠 | Metal 기둥 가림과 천장 구획, 웹 기본 선형등 옆 환기구 검토 |
| S405 보라매공원 | [2022 승강장](https://commons.wikimedia.org/wiki/File:20220528_보라매공원역_승강장.jpg) | 사각 매입등과 유리 난간 옆 넓은 바닥 | 웹 선형등·Metal 기둥 열과 다름. 유리 난간 쪽 여유 폭 검토. 다른 승강장은 미대조 |
| S406 보라매병원 | [2022 승강장](https://commons.wikimedia.org/wiki/File:20220531_보라매병원역_승강장.jpg) | 끝벽 비상문, 검은 방향판과 밝은 매입등 | 두 모델 공통 직선등 외에 끝벽 비상문과 안내 검토 |
| S407 당곡 | [2022 승강장](https://commons.wikimedia.org/wiki/File:20220531_당곡역_승강장.jpg) | 흰 문 상부, 왼쪽 방향 안내와 끝벽 문 두 곳 | 웹 끝벽 구획 확인. Metal 우측 기둥 가림 수정 후 출입구 대조 |
| S408 신림 | [2025 신림선](https://commons.wikimedia.org/wiki/File:20250706_신림선_신림역_승강장.jpg) | 양쪽 문 사이 큰 타일 기둥과 등진 벤치, 녹색 바닥선 | Metal 양면 구성 유사. 웹·Metal 기둥 하부 마감과 양면 좌석 검토 |
| S409 서원 | [2022 승강장](https://commons.wikimedia.org/wiki/File:20220529_서원역_승강장.jpg) | 밝은 천장과 어두운 방향판, 광택 바닥 | 웹 선형등과 부분 유사. Metal 굽은 승강장 전체 곡률은 미대조. 바닥 마감 검토 |
| S410 서울대벤처타운 | [2022 승강장](https://commons.wikimedia.org/wiki/File:20220528_서울대벤처타운역_승강장.jpg) | 직사각등 옆 원형 환기구, 흰 문 상부와 가로 안내판 | 웹 천장 환기구와 Metal 문 위 안내·바닥 밝기 검토 |
| S411 관악산 | [2022 승강장](https://commons.wikimedia.org/wiki/File:Gwanaksan_station_platform.jpg) | 정면의 계단과 에스컬레이터, 문 앞 노란 유도선과 검은 화살표 | 웹·Metal 단일 기본형과 다름. 종점 바닥 동선 및 계단 폭 검토 |

## 인천공항 자기부상 `Kp` — 6역

웹은 [공항철도 전용 역사](../../src/scene/openStation.ts#L169)를 `Ke`에만 적용한다. Metal 6장 모두 하늘이 보이는 차양·황색 띠 각기둥·청색 측판이다. 외관만 확인한 역의 실내는 다른 역에서 복제하지 않는다.

| 역 | 사진·시점 | 직접 확인한 구조 | 웹·Metal 차이와 수정 대상 |
|---|---|---|---|
| 101 인천공항1터미널 | [2016 개집표기에서 안쪽](https://commons.wikimedia.org/wiki/File:Incheon_Airport_Maglev_Station_Platform.jpg) | 곡면 대공간 안 양측 흰 아치 통로, 중앙 개집표기와 운행 화면 | **별도 실내형 우선**. 웹 외부형과 Metal 노천 승강장 모두 다름. 공항철도 지하 승강장으로 대체하지 않음 |
| 102 장기주차장 | [2016 외경](https://commons.wikimedia.org/wiki/File:Long_Term_Parking_Station.jpg) | 굽은 지붕 아래 궤도 진입구, 하층 보행교·외부 계단 | 부분. 웹 경사 지붕과 다른 둥근 처마. Metal 내부에서 하층 연결부 미대조 |
| 103 합동청사 | [2016 외경](https://commons.wikimedia.org/wiki/File:Administration_Complex_Station.jpg) | 긴 불투명 패널 벽과 상부 유리띠, 둥근 지붕과 외부 계단 | 부분. 웹·Metal 개방 측면 대신 외피 검토. 실내 문 형식 미대조 |
| 104 파라다이스시티 | [2019 승강장](https://commons.wikimedia.org/wiki/File:StationParadiseCity.jpg) | 노란 받침의 검은 원기둥과 원형등, 천창과 청색 문 상단 | 웹 철골 지주·Metal 황색 상단 띠 각기둥과 다름. 원주와 채광 구조 검토 |
| 105 워터파크 | [2016-12-18 천장](https://t1.daumcdn.net/cfile/tistory/99E256395A40A8DC14) · [방문 기록](https://platfrom.tistory.com/entry/워터파크역인천) | 큰 격자 채광창, 원형등이 달린 검은 지주, 노란 출구판 | 부분. 웹 일반 지붕·Metal 열린 하늘 대신 유리 천창과 가로보 검토 |
| 106 용유 | [2016 외경](https://commons.wikimedia.org/wiki/File:Yongyu_Maglev_Station.jpg) | 두꺼운 곡선 처마와 큰 격자 유리벽, 하층 연결 데크 | 부분. 웹 경사 지붕과 Metal 개방 측면에 곡면 외피 검토. 종단 선로 미대조 |
