# 3·4호선 지상역의 지붕과 승강장

대상은 3호선 대곡·원당·지축과 4호선 불암산부터 오이도까지의 지상역이다. 이 역들은 그동안 승강장마다 같은 모양의 낮은 지붕을 썼다. 사진과 영상을 따라 선로까지 덮는 큰 지붕과 승강장별 지붕을 나누어 다시 만들었다. 색의 바탕값은 [역 공통 관찰표](seoul-station-survey.md)와 [방향별 관찰표](seoul-platform-details.md)에 있다.

## 값의 근거

| 구분 | 내용 |
|---|---|
| 사진에서 확인 | 지붕의 단면 모양, 채광창 자리, 골조 색, 창과 벽의 순서, 기둥이 있는 줄, 계단이 오르내리는 방향 |
| 사진에서 추정 | 지붕 높이, 골조 간격, 창턱과 창 윗선의 높이, 기둥 굵기. 승강장 폭과 안전문 높이를 자로 삼았다 |
| 공용 모델 | 승강장 폭과 길이, 안전문, 등, 안내판, 의자, 가선 부속 |
| 확인하지 못함 | 준공 도면의 치수, 한쪽 방면 사진만 있는 역의 반대편 벽, 승강장 끝 지붕의 마감 |

실측 도면은 구하지 못했다. 사진은 형태와 색을 읽는 데만 썼고 게임 자료에 넣지 않았다.

## 선로까지 덮는 지붕

단면은 `src/scene/stations/line-sheds.ts`의 표에 역마다 한 줄씩 있다. 높이는 레일 윗면 기준이다.

| 역 | 실사 | 반영한 모양 |
|---|---|---|
| 대곡 314 | [대화 방면 승강장](https://commons.wikimedia.org/wiki/File:315_Daegok_Station_Platform_for_Daehwa.JPG), [2019년](https://commons.wikimedia.org/wiki/File:Seoul-metro-314-Daegok-station-platform-20191021-100416.jpg), [2023년](https://commons.wikimedia.org/wiki/File:20230722_대곡역_3호선_승강장.jpg) | 녹색 골판과 선로 옆 채광 띠, 승강장 위의 회색 격자 보, 주황색 테두리 보, 안전문 쪽의 흰 원기둥, 이어진 창 |
| 원당 316 | [승강장](https://commons.wikimedia.org/wiki/File:Wondang_Station_Platform.JPG), [답사 글](https://m.blog.naver.com/qkrtmdwns0x/223459505178) | 박공지붕과 회녹색 서까래, 누렇게 바랜 채광판, 벽에 붙은 기둥, 주황색 띠, 끝 벽 |
| 불암산 409 | [2022년](https://commons.wikimedia.org/wiki/File:20220302_당고개역_승강장.jpg), [2018년](https://commons.wikimedia.org/wiki/File:Seoul-metro-409-Danggogae-station-platform-20181126-115154.jpg), [2025년](https://commons.wikimedia.org/wiki/File:20250515_불암산역_승강장.jpg) | 선로 위의 파란 격자 유리 볼트, 승강장 위의 평평한 판 천장, 굵은 원기둥, 녹색 창틀과 벽돌 벽 |
| 상계 410 | [개통 초기 난간이 있던 때](https://commons.wikimedia.org/wiki/File:Seoul_subway_line4_Sanggye_station_platform.jpg), [2025년](https://commons.wikimedia.org/wiki/File:20250515_상계역_승강장.jpg) | 끝이 꺾인 아치 골조, 흰 중앙 채광창, 주황빛 작은 채광판, 짙은 창틀과 베이지색 타일 |
| 노원 411 | [승강장](https://commons.wikimedia.org/wiki/File:Nowon_station_line_4_platform.jpg), [2018년](https://commons.wikimedia.org/wiki/File:Seoul-metro-411-Nowon-station-platform-20181126-111944.jpg) | 파란 격자 트러스와 넓은 채광창, 벽 위의 크림색 곡면, 타일 붙임기둥 |
| 창동 412 | [2026년](https://commons.wikimedia.org/wiki/File:20260929_4호선_창동역_승강장.jpg), [2018년](https://commons.wikimedia.org/wiki/File:Seoul-metro-412-Chang-dong-station-platform-20181126-120822.jpg) | 파란 서까래, 두 선로 위를 덮는 유리 채광창, 타일 벽과 창 |
| 동작 431 | [2019년](https://commons.wikimedia.org/wiki/File:Seoul-metro-431-Dongjak-station-platform-20191022-155014.jpg), [승강장](https://commons.wikimedia.org/wiki/File:Q60053_Dongjak_A02.jpg) | 갈회색 서까래와 좁은 채광창, 흰 판 벽 사이의 창, 이촌 방면에만 있는 흰 원통과 네모 기둥 |
| 산본 444 | [승강장](https://commons.wikimedia.org/wiki/File:444_Sanbon_02.JPG), [답사 글](https://m.blog.naver.com/qkrtmdwns0x/222721858990) | 두 홈을 함께 덮는 큰 박공지붕, 짙은 녹색 골판과 옅은 파란 골조 |
| 수리산 445 | [사당 방면](https://commons.wikimedia.org/wiki/File:Q497879_Surisan_A02.JPG), [답사 글](https://m.blog.naver.com/digmon2001/224447033632) | 가운데가 열린 두 지붕을 잇는 민트색 꺾쇠 골조, 짙은 창틀과 흰 판 벽 |
| 상록수 448 | [방향판과 채광창](https://m.blog.naver.com/qkrtmdwns0x/222722023778) | 네 선로와 두 홈을 덮는 옅은 파란 아치 골조, 넓은 중앙 채광창, 크림색 판 벽과 낮은 창 띠 |
| 고잔 451 | [승강장](https://commons.wikimedia.org/wiki/File:Gojan_Station_Platform.jpg) | 벽에서 벽까지 이어진 민트색 아치 다리, 어두운 골판, 벽 가까이에서 바뀌는 반투명 판 |
| 중앙 450 | [끝에서 본 지붕](https://commons.wikimedia.org/wiki/File:Jungang_Station_17.JPG), [안쪽](https://commons.wikimedia.org/wiki/File:Jungang_Station_09.JPG), [2020년](https://commons.wikimedia.org/wiki/File:20200917_중앙역_승강장.jpg) | 기둥 줄에서 내려앉았다가 다시 솟아 벽으로 둥글게 내려오는 단면, 반투명 어깨 채광판 |
| 초지 452 | [승강장](https://commons.wikimedia.org/wiki/File:452_Choji_01.JPG), [선로 쪽](https://commons.wikimedia.org/wiki/File:Choji_station_4.JPG) | 민트색 서까래와 짙은 골판, 벽 쪽 기둥 줄의 빨간 띠, 베이지색 골판 벽과 크림색 타일 |
| 정왕 455 | [2020년](https://commons.wikimedia.org/wiki/File:20200925_정왕역_승강장.jpg), [역명판 뒤의 지붕](https://commons.wikimedia.org/wiki/File:Jeongwang_Station_3.JPG) | 선로 위의 촘촘한 붉은 골조와 유리 볼트, 승강장 위의 붉은 경사 천장, 분홍 원기둥 |

## 승강장마다 따로 있는 지붕

| 역 | 실사 | 반영한 모양 |
|---|---|---|
| 지축 319 | [승강장](https://commons.wikimedia.org/wiki/File:Jichuk_Station_Platform.JPG), [반대쪽](https://commons.wikimedia.org/wiki/File:Q79841_Jichuk_A02.jpg) | 기둥 한 줄에서 양쪽으로 들리는 나비 지붕과 주황색 역명 띠 |
| 반월 447 | [승강장](https://commons.wikimedia.org/wiki/File:Q490591_Banwol_A02.JPG), [답사 글](https://m.blog.naver.com/qkrtmdwns0x/222722017254) | 가운데의 반투명 볼트와 양쪽의 평평한 처마 |
| 신길온천 454, 오이도 456 | [신길온천](https://commons.wikimedia.org/wiki/File:20200913_신길온천역_승강장.jpg), [오이도](https://commons.wikimedia.org/wiki/File:Oido_Station_2014_01.JPG) | 낮은 아치 모양의 파란 천장과 가는 골조, 기둥에서 휘어 오르는 받침 |
| 한대앞 449, 안산 453 | [한대앞](https://commons.wikimedia.org/wiki/File:20200911_한대앞역_승강장.jpg), [안산](https://commons.wikimedia.org/wiki/File:20200911_안산역_승강장.jpg) | 강관 격자 트러스와 기둥 줄 위의 누런 채광 띠 |

한대앞은 사진마다 트러스 구간과 단순한 보 구간이 함께 보인다. 어디서 바뀌는지 알 수 없어 전체를 트러스로 만들었다. 오이도 대합실 아래의 흰 원기둥 구간은 나누지 않았다.

## 지하 승강장의 벽과 역명판

벽 무늬는 `wall-patterns.json`에 적는다. 높이는 승강장 바닥에서 잰 미터 값이고, 타일 줄에 맞춰 가장 가까운 칸으로 옮긴다. 줄의 높이와 간격은 0.2m로 본 타일 칸을 세어 정한 **사진 추정**이다. 실측 도면은 없다. 양쪽 벽이 다른 역은 역명판의 화살표로 방향을 가려 한쪽에만 적었다.

| 역 | 실사 | 반영한 벽 |
|---|---|---|
| 마두 312 | [사진](https://commons.wikimedia.org/wiki/File:20210721_%EB%A7%88%EB%91%90%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) | 크림색 타일 위쪽의 주황 띠 |
| 백석 313 | [사진](https://commons.wikimedia.org/wiki/File:%EB%B0%B1%EC%84%9D%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.JPG) | 아래는 하늘색, 위는 회백색 타일 |
| 화정 315 | [사진](https://commons.wikimedia.org/wiki/File:20210807_%ED%99%94%EC%A0%95%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) | 아래는 살구색 타일, 그 위에 회색 화강석 턱. 턱에서 솟는 화강석 테 아치 안도 살구색이다. 천장 밑에 주황 띠와 가는 초록 줄. 아치의 폭과 간격은 추정 |
| 무악재 325 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-325-Muakjae-station-sign-20191022-142336.jpg) | 흰 타일 사이의 가는 연두색 줄 네 개 |
| 경복궁 327 | [사진](https://commons.wikimedia.org/wiki/File:%EA%B2%BD%EB%B3%B5%EA%B6%81%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.JPG) | 회색 석재 큰 판 |
| 약수 333 | [사진](https://commons.wikimedia.org/wiki/File:Yaksu-S3-Y.JPG) | 세로로 긴 살구색 타일 |
| 압구정 336 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-336-Apgujeong-station-sign-20181125-093504.jpg) | 세로로 긴 크림색 타일 |
| 신사 337 | [사진](https://commons.wikimedia.org/wiki/File:Q100839_Sinsa_B01.jpg) | 오금 방면 벽의 카키색 사선과 흩어진 색 타일 |
| 잠원 338 | [사진](https://commons.wikimedia.org/wiki/File:Q100842_Jamwon_A01.JPG) | 대화 방면 벽의 갈색 계단 무늬 |
| 고속터미널 339 | [사진](https://commons.wikimedia.org/wiki/File:20250730_3%ED%98%B8%EC%84%A0_%EA%B3%A0%EC%86%8D%ED%84%B0%EB%AF%B8%EB%84%90%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) | 베이지색 석재 판. 대화 방면은 갈색 가로 띠, 오금 방면은 갈색 사선 |
| 남부터미널 341 | [사진](https://commons.wikimedia.org/wiki/File:Q100848_Nambu_Bus_Terminal_A01.JPG) | 대화 방면은 붉은 벽돌, 반대쪽은 흰 타일 |
| 양재 342 | [사진](https://commons.wikimedia.org/wiki/File:20260814_3%ED%98%B8%EC%84%A0_%EC%96%91%EC%9E%AC%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) | 회백색 타일을 나누는 분홍빛 겹줄, 주황 타일 무리, 벽 맨 위의 굵은 [주황 띠](https://commons.wikimedia.org/wiki/File:Q100852_Yangjae_B01.jpg) |
| 매봉 343 | [사진](https://commons.wikimedia.org/wiki/File:Q100856_Maebong_A01.JPG) | 누운 벽돌 타일과 갈색 세로줄 |
| 도곡 344 | [사진](https://blog.hamatokotan.com/station/kr/dogok/) | 분홍 벽돌 타일, 거친 회색 줄과 갈색 줄 |
| 학여울 346 | [사진](https://commons.wikimedia.org/wiki/File:20260226_%ED%95%99%EC%97%AC%EC%9A%B8%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) | 세로로 긴 흰 타일, 짙은 줄눈과 굵은 이음 줄 |
| 대청 347 | [사진](https://commons.wikimedia.org/wiki/File:20260307_%EB%8C%80%EC%B2%AD%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) | 어긋내지 않고 줄 맞춰 쌓은 누운 크림색 타일과 검은 줄눈 |
| 수서 349 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-349-Suseo-station-platform-20181123-160058.jpg) | 세로로 긴 흰 타일, 주황 띠 위의 노란 띠 |
| 일원 348 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-348-Irwon-station-platform-20181123-150050.jpg) | 흰 타일 사이의 갈색 기둥 모양 |
| 쌍문 413 | [사진](https://commons.wikimedia.org/wiki/File:20220319_%EC%8C%8D%EB%AC%B8%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) | 2022년에 바뀐 크림색 큰 판, 벽 아래와 천장 밑의 짙은 띠 |
| 수유 414 | [사진](https://commons.wikimedia.org/wiki/File:Q490483_Suyu_A01.JPG) | 진접 방면 역명판 뒤의 베이지색 부조와 금속 테 |
| 미아 415 | [사진](https://commons.wikimedia.org/wiki/File:20220428_%EB%AF%B8%EC%95%84%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) | 오이도 방면은 회색 금속판과 하늘색 가로관(납작한 줄로 그림), 진접 방면은 옛 크림색 타일 |
| 미아사거리 416 | [사진](https://commons.wikimedia.org/wiki/File:Miasageori_Station_20140228_152131.JPG) | 누운 크림색 타일과 폭이 다른 주황 세로줄 |
| 성신여대입구 418 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-418-Sungshin-womens-university-station-sign-20181126-095342.jpg) | 붉은 벽돌 |
| 동대문 421 | [사진](https://commons.wikimedia.org/wiki/File:Dongdaemun_Platform%28Line_4%29.JPG) | 흰 큰 판과 하늘색 띠 |
| 충무로 423 | [사진](https://commons.wikimedia.org/wiki/File:Seoul_subway_Line_4_Chungmuro_station_platform_20130503.jpg) | 크림색 타일과 회색 줄 |
| 삼각지 428 | [사진](https://commons.wikimedia.org/wiki/File:20260220_4%ED%98%B8%EC%84%A0_%EC%82%BC%EA%B0%81%EC%A7%80%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) | 붉은 벽돌 |
| 신용산 429 | [사진](https://commons.wikimedia.org/wiki/File:Sinyongsan_Station_20230408_003.jpg) | 세로 타일과 주황 벽돌 기둥 모양 |
| 이촌 430 | [사진](https://commons.wikimedia.org/wiki/File:20260723_4%ED%98%B8%EC%84%A0_%EC%9D%B4%EC%B4%8C%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) | 역명판 뒤의 갈색 석재와 검은 테두리 |
| 남태령 434 | [사진](https://commons.wikimedia.org/wiki/File:20260725_%EB%82%A8%ED%83%9C%EB%A0%B9%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5%28%EB%B6%88%EC%95%94%EC%82%B0_%EB%B0%A9%EB%A9%B4%29.jpg) | 녹색·주황·베이지색이 반복되는 큰 판과 파란 띠 |
| 선바위 435 | [사진](https://commons.wikimedia.org/wiki/File:20200905_%EC%84%A0%EB%B0%94%EC%9C%84%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) | 2020년 사진의 흰 큰 판 |
| 경마공원 436 | [사진](https://m.blog.naver.com/digmon2001/50179706572) | 흰 타일과 붉은 줄 두 개 |
| 대공원 437 | [사진](https://commons.wikimedia.org/wiki/File:20240909_%EB%8C%80%EA%B3%B5%EC%9B%90%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%902.jpg) | 석재 벽의 파란·분홍 반원 |
| 과천 438 | [사진](https://commons.wikimedia.org/wiki/File:20260725_%EA%B3%BC%EC%B2%9C%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) | 녹색 누운 타일과 분홍 줄 |
| 정부과천청사 439 | [사진](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=4084) | 흰 타일과 노란 아래벽, 녹색·주황 조각 |
| 인덕원 440 | [사진](https://commons.wikimedia.org/wiki/File:20260725_%EC%9D%B8%EB%8D%95%EC%9B%90%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) | 금속 줄 사이의 연두색 타일과 주황 조각 |
| 남부터미널 341, 매봉 343, 남태령 434 | 통로를 가로질러 놓인 회색·베이지 널판 천장 | [남부터미널](https://commons.wikimedia.org/wiki/File:Nbbtmns02.jpg), [매봉](https://commons.wikimedia.org/wiki/File:Mebosta04.jpg), [남태령](https://commons.wikimedia.org/wiki/File:%EC%84%9C%EC%9A%B8%EC%A7%80%ED%95%98%EC%B2%A0_4%ED%98%B8%EC%84%A0_%EB%82%A8%ED%83%9C%EB%A0%B9%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 매봉 343 | 벽 쪽과 문 쪽의 평평한 띠 사이가 얕게 솟은 널판 천장. 솟은 높이 0.42 m는 추정 | [사진 1](https://commons.wikimedia.org/wiki/File:Mebosta02.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:Mebosta04.jpg) |
| 대치 345 | 기둥 줄과 문 쪽 등 사이가 얕게 솟은 널판 천장, 솟은 곳의 양쪽 가장자리에 등 | [사진](https://commons.wikimedia.org/wiki/File:Daechista02.jpg) |
| 학여울 346 | 통로 위가 얕게 솟은 흰 판 천장. 가장자리에 어두운 틈, 가운데에 등 한 줄 | [사진 1](https://commons.wikimedia.org/wiki/File:Seoul-metro-346-Hangnyeoul-station-platform-20181123-151632.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:Hangnyeoul_station_platform_20121229.jpg) |
| 독립문 326 | 문 쪽 등을 따라 붉은 널 띠 | [사진](https://m.blog.naver.com/qkrtmdwns0x/222665119235) |
| 수유 414 | 문 쪽 절반이 벽 쪽보다 한 단 높음. 단 높이 0.42 m는 추정 | [사진 1](https://commons.wikimedia.org/wiki/File:Seoul-metro-414-Suyu-station-platform-20181126-105240.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:Seoul_subway_line4_Suyu_station_platform.jpg) |
| 길음 417, 경마공원 436 | 안전문이 생긴 뒤의 사진에 맞춰 널판을 네모 판으로 바꿈 | [길음](https://m.blog.naver.com/qkrtmdwns0x/222659567011), [경마공원](https://m.blog.naver.com/jeon704/224413040473) |
| 가락시장 350 | 네모 등 두 줄을 2 m마다 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-350-Garak-market-station-platform-20181124-163118.jpg) |
| 백석 313 | 선로 너머 하늘색 타일에 연두·짙은 녹색 가로 띠, 역명판 옆 연두·파랑 세로 띠. 간격은 추정 | [사진 1](https://commons.wikimedia.org/wiki/File:%EB%B0%B1%EC%84%9D%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.JPG), [사진 2](https://commons.wikimedia.org/wiki/File:313_Baekseok_Sign.JPG) |
| 과천 438 | 벽돌을 더 밝은 연두로 | [사진](https://commons.wikimedia.org/wiki/File:20260725_%EA%B3%BC%EC%B2%9C%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) |
| 수리산 445, 고잔 451, 초지 452 | 승강장 기둥에 두르는 띠. 수리산 주황·빨강·노랑, 고잔 빨강·파랑, 초지 노랑·빨강. 초지의 비스듬한 끝은 수평으로 단순화 | [수리산](https://m.blog.naver.com/digmon2001/224447033632), [고잔](https://m.blog.naver.com/qkrtmdwns0x/222104129111), [초지](https://m.blog.naver.com/jeon704/222087662892) |
| 가락시장 350, 대야미 446 | 상자꼴 돌 의자, 주황 의자 | [가락시장](https://commons.wikimedia.org/wiki/File:Seoul_Metro_Line_3_Garak_Market_Platform.JPG), [대야미](https://commons.wikimedia.org/wiki/File:%EB%8C%80%EC%95%BC%EB%AF%B8%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 노원 411, 중앙 450, 오이도 456 | 지붕 뼈대와 기둥의 색을 사진에 맞춤 | [노원](https://mediahub.seoul.go.kr/archives/2014269), [중앙](https://commons.wikimedia.org/wiki/File:Jungang_Station_platform_in_Ansan.JPG), [오이도](https://commons.wikimedia.org/wiki/File:Oido_Station_2014_01.JPG) |
| 구파발 320, 녹번 323, 홍제 324, 독립문 326, 안국 328, 동대입구 332, 금호 334, 신용산 429 | 통로를 가로질러 놓인 갈색 널판 천장. 널 폭 0.3 m와 이음 폭은 추정 | [구파발](https://commons.wikimedia.org/wiki/File:Gupabal_Station_platform_in_2018.jpg), [녹번](https://m.blog.naver.com/qkrtmdwns0x/222665223892), [홍제](https://commons.wikimedia.org/wiki/File:Hongje_Station_4.JPG), [동대입구](https://commons.wikimedia.org/wiki/File:Seoul-metro-332-Dongguk-university-station-platform-20181124-085626.jpg), [금호](https://commons.wikimedia.org/wiki/File:Geumho_Station.JPG), [독립문](https://commons.wikimedia.org/wiki/File:Q79970_Dongnimmun_A02.jpg), [안국](https://commons.wikimedia.org/wiki/File:Seoul-metro-328-Anguk-station-platform-20181126-080708.jpg), [신용산](https://commons.wikimedia.org/wiki/File:Sinyongsan_Station_Platform.JPG) |
| 약수 333, 교대 340 | 갈색이던 천장을 밝은 회색으로 바꿈 | [약수](https://commons.wikimedia.org/wiki/File:Seoul-metro-333-Yaksu-station-platform-20181125-083352.jpg), [교대](https://commons.wikimedia.org/wiki/File:Seoul-metro-340-Seoul-national-university-of-education-station-platform-20181123-134608.jpg) |
| 한대앞 449 | 지붕 밑에 겹쳐 있던 붉은 판을 뺌 | [사진](https://commons.wikimedia.org/wiki/File:Hanyang_University_at_Ansan_Station_platform_20200816_150210.jpg) |
| 평촌 441 | [사진](https://commons.wikimedia.org/wiki/File:Pyeongchon_station_nameplate.jpg) | 회갈색 석재와 분홍 아래벽 |
| 범계 442 | [사진](https://commons.wikimedia.org/wiki/File:Beomgye_Station_442_8.jpg) | 노란 윗벽, 흰 아래벽과 주황 바둑무늬 |

섬식 역은 선로 건너 벽에 무늬가 있다. 색과 무늬의 짜임은 사진에서 읽었고, 되풀이되는 간격과 높이는 추정이다.

| 역 | 실사 | 반영한 선로 건너 벽 |
|---|---|---|
| 구파발 320 | [사진](https://commons.wikimedia.org/wiki/File:Gupabal_Station.jpg) | 갈색 벽돌에 크림색 꺾은 줄 |
| 연신내 321 | [사진](https://commons.wikimedia.org/wiki/File:%EC%97%B0%EC%8B%A0%EB%82%B4%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.JPG) | 흰 선 타일에 드문드문한 갈색 조각 |
| 녹번 323 | [사진 1](https://commons.wikimedia.org/wiki/File:Nokbeon_Station_2.JPG), [사진 2](https://m.blog.naver.com/pigpig8235/224304263402) | 흰 타일에 역명판 밑으로 솟은 갈색 산 모양, 위와 아래의 짙은 갈색 띠. 산의 폭과 되풀이는 추정 |
| 홍제 324 | [사진](https://commons.wikimedia.org/wiki/File:Hongje_Station_4.JPG) | 계단처럼 오르내리는 갈색 줄 |
| 독립문 326 | [사진](https://commons.wikimedia.org/wiki/File:Dongnimmun_Station_3.JPG) | 붉은색과 검은색의 비스듬한 줄과 막대 |
| 안국 328 | [사진](https://commons.wikimedia.org/wiki/File:Anguksta02.jpg) | 짙은 타일 |
| 종로3가 329 | [사진](https://m.blog.naver.com/gtree5115/224183671294) | 짙은 남색 벽돌 |
| 동대입구 332 | [사진](https://commons.wikimedia.org/wiki/File:Dongguk_University_Station_3.JPG) | 적갈색 벽돌 |
| 교대 340 | [사진](https://m.blog.naver.com/pigpig8235/224402951931) | 밝은 점이 있는 베이지 타일 |
| 서울역 426 | [선로 건너 벽](https://commons.wikimedia.org/wiki/File:Seoulin01.jpg), [계단 벽](https://commons.wikimedia.org/wiki/File:Seoul_Station_%28Seoul_Subway_Line_4%29_20230408_008.jpg) | 붉은 벽돌에 황토색 사선. 실제의 꺾인 돌림무늬를 사선으로 줄였다 |

충무로 3호선, 가락시장, 경찰병원, 오금은 큰 판 벽으로 바꾸었다. 정발산과 삼송은 3 cm 간격의 세로 골이 있는 금속판이다([정발산 사진](https://commons.wikimedia.org/wiki/File:20210807_%EC%A0%95%EB%B0%9C%EC%82%B0%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg)). 골 간격은 사진 추정이다. 불광은 갈색과 노란 꽃 타일이 비스듬히 내려가는 [배치](https://commons.wikimedia.org/wiki/File:Bulgwang_Station_20220419_002.jpg)를 따르되 꽃 그림은 넣지 않았다. [주엽](https://m.blog.naver.com/digmon2001/220025352176)은 하늘색 타일 위에 주황 띠를 둘렀다. 안국, 종로3가, 대치, 오금과 4호선 성신여대입구, 동대문, 동대문역사문화공원, 명동, 회현의 기둥은 타일 대신 큰 판으로 감쌌다.

서울교통공사 구간의 벽 역명판은 검은 상자를 없애고, 벽 전체를 지나는 노선색 띠와 폭 2.08m의 둥근 판으로 바꾸었다. 코레일 구간은 둥근 판만 벽에 붙이고 노선색 띠를 그 위에 둔다. 위 띠의 역 이름은 그리지 않았다.

역명판 모양이 다른 역은 따로 그렸다. 크기는 모두 사진 추정이다.

| 모양 | 역 |
|---|---|
| 둥근 판 양옆에 이웃 역 날개판, 띠 없음 | [정발산](https://m.blog.naver.com/qkrtmdwns0x/223437692557), [원흥](https://commons.wikimedia.org/wiki/File:317Wonheung.JPG), 삼송 |
| 테를 두른 네모판에 점선 노선도 | 안국, 종로3가, 충무로 3호선, 가락시장, [쌍문](https://commons.wikimedia.org/wiki/File:20220319_%EC%8C%8D%EB%AC%B8%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) |
| 짙은 바탕에 흰 글자 | [진접](https://commons.wikimedia.org/wiki/File:20220319_%EC%A7%84%EC%A0%91%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg), [오남](https://commons.wikimedia.org/wiki/File:20220319_%EC%98%A4%EB%82%A8%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg), 별내별가람 |
| 벽에 바로 쓴 글자와 위쪽의 밝은 띠 | [경찰병원](https://commons.wikimedia.org/wiki/File:351_%EA%B2%BD%EC%B0%B0%EB%B3%91%EC%9B%90.JPG), [오금](https://commons.wikimedia.org/wiki/File:352_%EC%98%A4%EA%B8%88.JPG) |
| 세로로 긴 액자판 | [선바위](https://m.blog.naver.com/qkrtmdwns0x/222721726011) |

굵은 기둥에 감긴 역명판은 두 가지다. 서울교통공사 역(지축 위쪽의 3호선과 4호선 전부)은 흰 바탕에 점선 노선도가 있는 판이다. [구파발](https://m.blog.naver.com/qkrtmdwns0x/223113315197), [연신내](https://commons.wikimedia.org/wiki/File:Yeonsinnae_Station_%28Seoul_Subway_Line_3%29_20230408_001.jpg), [경복궁](https://m.blog.naver.com/qkrtmdwns0x/222665109816), [동대입구](https://m.blog.naver.com/qkrtmdwns0x/222866335807), [대치](https://m.blog.naver.com/qkrtmdwns0x/222664160820), [서울역](https://commons.wikimedia.org/wiki/File:Seoul_Station_%28Seoul_Subway_Line_4%29_20230408_005.jpg), [동대문역사문화공원](https://m.blog.naver.com/qkrtmdwns0x/222616528175) 등 열네 역의 사진이 모두 이 모양이었다. 코레일 구간의 [대화](https://commons.wikimedia.org/wiki/File:20210721_%EB%8C%80%ED%99%94%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg)와 [백석](https://m.blog.naver.com/qkrtmdwns0x/223437724221)은 주황 줄 아래에 이웃 역을 양쪽 동그라미로 놓고 가운데에 큰 화살표를 그린다. 사진이 없는 역은 같은 회사 역의 모양을 따랐다. 연신내의 흰 기둥에는 위쪽에 [주황 띠](https://commons.wikimedia.org/wiki/File:20260630_3%ED%98%B8%EC%84%A0_%EC%97%B0%EC%8B%A0%EB%82%B4%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg)가 있다.

승강장 천장은 사진에서 거의 흰색이다. 진접선, 과천선과 4호선 일부 역은 사진을 다시 보고 바탕색을 흰색에 가깝게 고쳤다.

과천, 정부과천청사, 인덕원, 범계는 사진에 승강장 안쪽 기둥이 없어 없앴다. 근거는 [과천](https://commons.wikimedia.org/wiki/File:20260725_%EA%B3%BC%EC%B2%9C%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg), [인덕원](https://commons.wikimedia.org/wiki/File:20260725_%EC%9D%B8%EB%8D%95%EC%9B%90%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) 등 승강장을 길게 찍은 사진이다. 사진에 나오지 않은 끝부분은 확인하지 못했다.

지하역 천장은 바닥에서 3.3m로 낮추었다. 모양을 고르는 표는 [방 모양 문서](seoul-platform-form.md)에 있다. 대부분 평천장이고 여섯 역이 다르다.

| 역 | 사진 | 천장 |
|---|---|---|
| 경복궁 327 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-327-Gyeongbokgung-station-platform-20181126-084528.jpg) | 가운데가 둥글게 솟은 흰 천장, 양쪽은 어두운 낮은 천장 |
| 회현 425 | [사진](https://commons.wikimedia.org/wiki/File:425_Hoehyeon_station_20240702_110833.jpg) | 가운데가 둥글게 솟은 천장 |
| 충무로 331 | [2018년 사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-331-Chungmuro-station-platform-20181124-084930.jpg) | 섬 가운데의 돌벽에서 양쪽으로 휘어 오르는 세로 골 천장 |
| 잠원 338 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-338-Jamwon-station-platform-20181125-101012.jpg) | 뒷벽에서 휘어 오르는 천장 |
| 쌍문 413 | [사진](https://commons.wikimedia.org/wiki/File:20220319_%EC%8C%8D%EB%AC%B8%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) | 평천장에 두 줄씩 나란한 어두운 홈 |
| 미아 415 | [사진](https://commons.wikimedia.org/wiki/File:20220209_%EB%AF%B8%EC%95%84%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) | 오이도 방면만 검은 속 앞에 은색 긴 살 |

[불광](https://commons.wikimedia.org/wiki/File:%EB%B6%88%EA%B4%91%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.JPG)과 [삼송](https://commons.wikimedia.org/wiki/File:Samsong_Station_Platform.JPG)에는 두 선로 사이의 회색 각기둥을 넣었다.

## 행선판과 역명판

3·4호선의 승강장 행선판은 열차의 행선지와 관계없이 정해진 역 이름을 적고 화살표로 열차 쪽을 가리킨다. 판의 자료와 그림은 `src/scene/stations/line34-boards.ts`에 있다. 금정은 역에 맞춘 다른 판을 쓴다. 아래 표는 코레일 구간의 파란 판이다.

| 구간 | 방향 | 적힌 역 | 선로 번호 | 근거 |
|---|---|---|---|---|
| 대화~삼송 | 오금 | 불광·종로3가·교대·오금 | 없음 | [주엽](https://m.blog.naver.com/qkrtmdwns0x/223437692557), [대곡](https://m.blog.naver.com/qkrtmdwns0x/223145722692), [삼송](https://m.blog.naver.com/qkrtmdwns0x/223535894011) |
| 원흥 | 오금 | 불광·종로3가·교대·수서·오금 | 없음 | [원흥](https://m.blog.naver.com/qkrtmdwns0x/223528002526) |
| 선바위~초지 | 불암산 | 사당·서울역·불암산 | 1, 산본과 상록수는 3 | [선바위](https://m.blog.naver.com/qkrtmdwns0x/222721726011), [산본](https://m.blog.naver.com/qkrtmdwns0x/222721858990), [상록수](https://m.blog.naver.com/qkrtmdwns0x/222722023778) |
| 안산~정왕 | 불암산 | 초지·왕십리·불암산 | 1 | [안산](https://commons.wikimedia.org/wiki/File:20200911_%EC%95%88%EC%82%B0%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 오이도 | 불암산 | 정왕·왕십리·불암산 | 3 | [오이도](https://m.blog.naver.com/qkrtmdwns0x/222700229097) |
| 대화~삼송 | 대화 | 대화 | 없음 | 사진 없음, 추정 |
| 선바위~정왕 | 오이도 | 안산·오이도 또는 오이도 | 2 | 사진 없음, 추정 |

사진의 "당고개"는 지금 이름인 "불암산"으로 적었다. 사진을 보지 못한 역은 같은 구간의 판을 따랐고, 이미 지난 역은 뺐다. [평촌](https://m.blog.naver.com/qkrtmdwns0x/222721807739)의 판에는 화장실과 나가는 곳이 함께 적혀 있지만 그 부분은 만들지 않았다.

파란 역명판은 노란 줄이 다음 역 아래에서 비스듬히 꺾여 내려오고 지나온 역이 흐리다([산본](https://commons.wikimedia.org/wiki/File:444_Sanbon_01.JPG), [고잔](https://commons.wikimedia.org/wiki/File:Q490271_Gojan_A01.JPG)). 같은 판을 쓰는 다른 코레일 노선도 모양이 같아 함께 바꾸었다([월계](https://commons.wikimedia.org/wiki/File:Korail-118-Wolgye-station-sign-20181126-134112.jpg), [행신](https://commons.wikimedia.org/wiki/File:K320_Haengsin_Station_Sign.JPG)).

### 서울교통공사 구간

지축~오금과 불암산~남태령의 행선판은 검은 테를 두른 흰 등 상자이다. 열차가 서는 쪽 끝에 노선 번호 동그라미가 있고, 가는 세로줄 다음에 역 이름을 가까운 역부터 적는다. 진접~별내별가람은 검은 판에 화살표와 "타는 곳"을 함께 적는다. 창동의 판은 사진에서 검은 바탕이지만 같은 구간의 흰 판으로 두었다.

사진에서 읽은 이름은 `native/metal/src/port/data/hub-boards.json`에 역과 방향마다 적었다. `+`는 역 번호가 커지는 쪽이다. 사진이 없는 역과 방향은 이웃 판에 자주 나오는 역 가운데 앞에 남은 것을 다섯까지 적은 추정이다.

| 방향 | 사진으로 이름을 읽은 역 |
|---|---|
| 대화 | [녹번](https://m.blog.naver.com/qkrtmdwns0x/222665223892), [무악재](https://m.blog.naver.com/qkrtmdwns0x/222665215720), [독립문](https://m.blog.naver.com/qkrtmdwns0x/222665119235), [경복궁](https://m.blog.naver.com/qkrtmdwns0x/222665109816), [옥수](https://m.blog.naver.com/qkrtmdwns0x/222639421874), [신사](https://m.blog.naver.com/qkrtmdwns0x/222786669480), [교대](https://m.blog.naver.com/qkrtmdwns0x/222786859692), [남부터미널](https://m.blog.naver.com/qkrtmdwns0x/222726402820), [도곡](https://m.blog.naver.com/qkrtmdwns0x/222624409178), [대청](https://m.blog.naver.com/qkrtmdwns0x/223312679691), [일원](https://m.blog.naver.com/qkrtmdwns0x/222726390247) |
| 오금 | [지축](https://m.blog.naver.com/qkrtmdwns0x/222665243041), [동대입구](https://m.blog.naver.com/qkrtmdwns0x/222866335807), [금호](https://m.blog.naver.com/qkrtmdwns0x/222663995357), [압구정](https://m.blog.naver.com/qkrtmdwns0x/222664008232), [잠원](https://m.blog.naver.com/qkrtmdwns0x/222664065444), [매봉](https://m.blog.naver.com/qkrtmdwns0x/222664074301), [학여울](https://m.blog.naver.com/qkrtmdwns0x/222664172195) |
| 오이도 | [진접](https://m.blog.naver.com/qkrtmdwns0x/223061825159), [별내별가람](https://m.blog.naver.com/qkrtmdwns0x/222680069678), [불암산](https://m.blog.naver.com/qkrtmdwns0x/223872186375), [상계](https://m.blog.naver.com/qkrtmdwns0x/223885034167), [창동](https://m.blog.naver.com/qkrtmdwns0x/224525466336), [수유](https://m.blog.naver.com/qkrtmdwns0x/222718027426), [동대문](https://m.blog.naver.com/qkrtmdwns0x/222616606081), [회현](https://m.blog.naver.com/qkrtmdwns0x/222616551129), [삼각지](https://m.blog.naver.com/qkrtmdwns0x/223885169678), [신용산](https://m.blog.naver.com/qkrtmdwns0x/222786911736), [이촌](https://m.blog.naver.com/qkrtmdwns0x/222786939414), [동작](https://m.blog.naver.com/qkrtmdwns0x/222693993449) |
| 진접 | [남태령](https://m.blog.naver.com/qkrtmdwns0x/222721719273) |

### 나가는 곳 판

구파발~수서와 쌍문~남태령의 계단 위 판은 흰 칸에 화살표와 동그라미 친 출구 번호, 노란 칸에 "나가는 곳"을 적는다([수유](https://commons.wikimedia.org/wiki/File:Seoul-metro-414-Suyu-station-platform-20181126-105240.jpg), [수유 다른 쪽](https://commons.wikimedia.org/wiki/File:Seoul_subway_line4_Suyu_station_platform.jpg)). 번호는 `native/metal/src/port/data/subway-entrances.json`에 있는 그 역의 출구를 모두 적은 것이라, 계단마다 나뉜 실제 번호와 다를 수 있다. 번호 자료가 없는 옥수와 학여울은 "출구"만 적는다.

### 벽에 붙는 비품

구파발~수서와 쌍문~남태령(땅 위에 있는 동작 제외)의 상대식 승강장 벽에는 고객 안내 게시판, 소화전과 소화기, 빨간 비상전화 기둥, 파란 구호용품 보관함을 둔다. 모양은 [삼각지](https://commons.wikimedia.org/wiki/File:20260922_4%ED%98%B8%EC%84%A0_%EC%82%BC%EA%B0%81%EC%A7%80%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [수유](https://commons.wikimedia.org/wiki/File:Seoul-metro-414-Suyu-station-platform-20181126-105240.jpg), [남부터미널](https://commons.wikimedia.org/wiki/File:Seoul-metro-341-Nambu-bus-terminal-station-platform-20181125-102832.jpg), [대청](https://commons.wikimedia.org/wiki/File:20260307_%EB%8C%80%EC%B2%AD%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [녹번](https://m.blog.naver.com/qkrtmdwns0x/222665223892) 사진을 따른 **공용 모델**이고, 놓인 자리와 개수는 **추정**이다. 게시물의 글과 그림은 지어낸 빈 무늬이다. 섬식 승강장과 별도 벽 모양을 쓰는 역에는 두지 않는다.

## 플라스틱 의자

서울교통공사 구간의 섬식 역에는 기둥을 둥글게 두른 단 위에 색깔 있는 플라스틱 의자가 놓여 있다. 색과 단의 재질은 `native/metal/src/port/data/plastic-seats.json`에 있다.

| 구분 | 역 |
|---|---|
| 기둥을 두른 의자 | [구파발](https://commons.wikimedia.org/wiki/File:Gupabal_Station_platform_in_2018.jpg), [홍제](https://commons.wikimedia.org/wiki/File:Seoul-metro-324-Hongje-station-sign-20191022-135030.jpg), [독립문](https://commons.wikimedia.org/wiki/File:Seoul-metro-326-Dongnimmun-station-platform-20181123-170640.jpg), [동대입구](https://commons.wikimedia.org/wiki/File:Seoul-metro-332-Dongguk-university-station-platform-20181124-085626.jpg), [약수](https://commons.wikimedia.org/wiki/File:Seoul-metro-333-Yaksu-station-platform-20181125-083352.jpg), [금호](https://commons.wikimedia.org/wiki/File:Seoul-metro-334-Geumho-station-platform-20181125-091716.jpg), [명동](https://commons.wikimedia.org/wiki/File:Myeongdong_Station_001.jpg), [4호선 서울역](https://commons.wikimedia.org/wiki/File:Seoul-metro-426-Seoul-station-platform-20181122-172938.jpg) |
| 기둥을 두른 의자 | [녹번](https://commons.wikimedia.org/wiki/File:Seoul-metro-323-Nokbeon-station-platform-20191022-130254.jpg), 한성대입구. 한성대입구는 기둥 위 천장에 살 모양 원판도 있다 |
| 벽을 따라 놓인 의자 | 무악재, 압구정, 신사, 잠원, 양재, 삼각지, 신용산, 이촌, 범계 |
| 의자 없는 원형 단 | 길음, [연신내](https://commons.wikimedia.org/wiki/File:Yeonsinnae_Station_%28Seoul_Subway_Line_3%29_20230408_001.jpg) |

대치는 선로 쪽 천장이 승강장을 가로지르는 좁은 판이고, 기둥 줄 위의 비스듬한 판은 밝은 은색이며, 선로 건너 벽 위쪽이 둥글다([사진](https://commons.wikimedia.org/wiki/File:Daechista02.jpg)). 무악재 천장은 작은 구멍이 촘촘한 갈색 판에 붉은 띠가 가로지른다([사진](https://m.blog.naver.com/qkrtmdwns0x/222665215720)). 잠원의 둥근 천장은 승강장을 따라 놓인 살이고 붉은 테가 1.2 m쯤마다 있다([사진](https://commons.wikimedia.org/wiki/File:338jamwon.jpg)). 일원은 벽과 천장이 만나는 모서리를 은색 금속이 둥글게 감싼다([사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-348-Irwon-station-platform-20181123-150050.jpg)). 오이도 역사 밑에는 흰 둥근 기둥이 두 줄로 선다([사진](https://commons.wikimedia.org/wiki/File:20200912_%EC%98%A4%EC%9D%B4%EB%8F%84%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A52.jpg)). 붉은 띠의 간격, 구멍과 살의 크기, 기둥의 자리와 굵기는 사진 추정이다.

미아 진접 방면의 기둥은 작은 타일을 두른 원기둥이다. 크림색 바탕에 초록 띠가 위아래로 한 줄씩 있고, 계단 옆 기둥만 두 색이 뒤바뀐다. 굵기는 추정이다. [안전문 설치 전](https://commons.wikimedia.org/wiki/File:Seoul_subway_line4_Mia_station_platform.jpg), [2018년](https://commons.wikimedia.org/wiki/File:Seoul-metro-415-Mia-station-platform-20181126-103620.jpg)

미아사거리 기둥의 흰 타일 띠 두 줄과 대공원 기둥의 회색 석재 띠 네 줄도 같은 자료에 있다.

의자 색은 사진에서 읽었다. 어느 기둥에 의자가 있는지, 한 단에 몇 개인지, 단의 지름은 사진 추정이다. 독립문 기둥의 파랑·남색·빨강 띠와 홍제 기둥의 갈색 띠도 함께 넣었다.

신사의 45도로 놓인 타일(905, 27404, 27845, 26161, 41708)과 남태령 선로 건너의 휜 벽(24707, 2068)은 [`line34_rest.rs`](../native/metal/src/port/scene/stations/line34_rest.rs)가 그린다. 타일 크기, 색 타일의 자리와 휜 깊이는 추정이다. 대화 천장의 연두·주황 판은 안전문이 없던 때의 사진에만 있어 넣지 않았다(24600, 25781 / 지금은 30278, 4685).

남은 차이가 있다. 삼각지 일부 구간의 흰 타일은 아직 없다. 삼각지의 흰 타일은 사진(2840, 26476, 30960)에서 자리를 알 수 없었다. 삼각지 바닥의 비스듬한 갈색 줄은 [`survey_rest.rs`](../native/metal/src/port/scene/stations/survey_rest.rs)가 그린다(28590, 29230, 26055, 30959, 30960). 돌의 크기와 무늬가 시작하는 자리는 추정이다. 남태령 승강장 쪽 벽은 사진에서 안쪽으로 휘지만(18921, 23429, 28418) 여기서는 곧은 벽이다. 선바위 벽이 기울었는지는 사진(38701, 33701, 38700)에서 확인하지 못했다.

정발산, 화정, 원당, 원흥, 미아, 대공원, 과천, 평촌, 초지, 오이도의 긴 의자는 등받이 없는 나무 평상이다. 색은 사진에서 읽었고 자리는 공용 배치를 따른다.

대곡, 미아사거리, 충무로 4호선, 반월, 한대앞도 나무 평상, 동대문은 은색 평상으로 바꿨다. 쌍문은 팔걸이가 있는 흰 의자와 흰 돌 의자, 수유는 등받이가 있는 검은 돌 의자다. 크기는 사진에서 추정했다. [상계](https://m.blog.naver.com/qkrtmdwns0x/223885034167), [쌍문](https://m.blog.naver.com/qkrtmdwns0x/222718022559), [수유](https://m.blog.naver.com/qkrtmdwns0x/222718027426), [동대문](https://m.blog.naver.com/qkrtmdwns0x/222616606081), [한대앞](https://m.blog.naver.com/jeon704/222417008687), [미아사거리](https://m.blog.naver.com/pigpig8235/224312170037)

받침이나 틀이 남다른 의자는 역마다 따로 그린다. 모양과 색은 사진에서 읽었고 치수와 자리는 추정이다.

| 모양 | 역 |
| --- | --- |
| 납작한 강철 고리 두 개 사이에 나무판 | [진접](https://m.blog.naver.com/qkrtmdwns0x/223061825159), [오남](https://m.blog.naver.com/qkrtmdwns0x/222677708556), [별내별가람](https://m.blog.naver.com/qkrtmdwns0x/222680069678) |
| 강철 고리 사이에 회색이나 흰 판 | [성신여대입구](https://m.blog.naver.com/qkrtmdwns0x/222719326440), [숙대입구](https://m.blog.naver.com/qkrtmdwns0x/222647597081), [남태령](https://m.blog.naver.com/qkrtmdwns0x/222721719273) |
| 화강석 받침 둘 사이에 나무판 | [매봉](https://m.blog.naver.com/qkrtmdwns0x/222664074301), [도곡](https://m.blog.naver.com/qkrtmdwns0x/222624409178), [불암산](https://m.blog.naver.com/qkrtmdwns0x/223872186375) |
| 주물 다리에 살을 댄 등받이 의자 | [남부터미널](https://m.blog.naver.com/qkrtmdwns0x/222726402820), [학여울](https://m.blog.naver.com/qkrtmdwns0x/222664172195) |
| 통나무 받침 위의 나무판 | [상계](https://m.blog.naver.com/qkrtmdwns0x/223885034167) |
| 양 끝이 바닥까지 굽은 주황색 판 | [동대문역사문화공원](https://m.blog.naver.com/qkrtmdwns0x/222616528175) |
| 가로 살을 댄 나무 의자 | [대청](https://m.blog.naver.com/qkrtmdwns0x/223312679691) |
| 기둥 사이에 등을 맞댄 붉은 긴 의자 | [학여울](https://m.blog.naver.com/qkrtmdwns0x/222664172195) |
| 벽을 따라 놓인 긴 돌 선반 | [경마공원](https://m.blog.naver.com/jeon704/224413040473) |
| 회색 상자 두 개 | [오금](https://m.blog.naver.com/qkrtmdwns0x/222657333009) |

벽에 붙은 플라스틱 의자 대신 나무나 돌 평상이 놓인 역도 있다. [대화](https://m.blog.naver.com/qkrtmdwns0x/222669274581), [주엽](https://m.blog.naver.com/qkrtmdwns0x/223437680876), [삼송](https://m.blog.naver.com/qkrtmdwns0x/223535894011), [종로3가](https://m.blog.naver.com/qkrtmdwns0x/223268783509), [진접](https://m.blog.naver.com/qkrtmdwns0x/223061825159) 등 열네 역을 평상으로 바꾸었다. [불광](https://m.blog.naver.com/digmon2001/220026467638)은 노란 의자 셋과 하늘색 의자 셋이 갈색 받침 위에 있다.

## 바닥 무늬

무늬가 뚜렷한 역은 승강장 바닥에 다른 색 돌을 넣었다. 자리는 승강장 끝에서 잰 거리로 적는다. 섬식 승강장은 반대쪽 끝에 똑같이 뒤집어 놓고, 상대식 승강장은 벽에서 자른다. 폭은 옆에 놓인 바닥돌 수로, 선로 방향 간격은 사진 한두 장으로 추정했다.

| 역 | 무늬 |
|---|---|
| 홍제 324 | 기둥 줄 옆의 끊어진 검은 띠 |
| 독립문 326 | 기둥 사이에 놓인 검은 돌 고리 |
| 동대입구 332 | 갈색 기와 무늬. 기둥 아래에도 밝은 띠 |
| 약수 333 | 짙고 옅은 회색 바둑판 |
| 금호 334 | 통로를 가로지르는 짙은 줄 |
| 회현 425 | 짙은 회색 세로 띠 |
| 서울역 426 | 검은 세로 줄과 그 안쪽의 비스듬한 회색 띠. [사진](https://commons.wikimedia.org/wiki/File:Seoul_Station_%28Seoul_Subway_Line_4%29_20230408_006.jpg) |
| 녹번 323 | 드문드문 섞인 회색 돌. [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-323-Nokbeon-station-platform-20191022-130254.jpg) |
| 안국 328 | 작은 돌을 둥글게 두른 무늬. [사진](https://commons.wikimedia.org/wiki/File:Anguk_Station_20230402_003.jpg) |
| 종로3가 329 | 기둥 줄 바깥의 짙은 띠. [사진](https://commons.wikimedia.org/wiki/File:Jongno_3-ga_Station_%28Seoul_Subway_Line_3%29_20230408_005.jpg) |
| 을지로3가 330 | 짙고 옅은 회색이 섞인 판석. [사진](https://commons.wikimedia.org/wiki/File:Euljiro_3-ga_Station_20240929_005.jpg) |
| 길음 417 | 회갈색 돌이 섞인 판석 |
| 한성대입구 419 | 회색 격자 띠 |
| 동대문 421 | 어두운 바닥에 밝은 세로 띠 |
| 사당 433 | 가운데의 밝은 띠 |
| 불광 322 | 두 줄로 어긋난 회색 막대. [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-322-Bulgwang-station-platform-20191022-122032.jpg) |
| 주엽 310, 정발산 311, 마두 312, 백석 313 | 회색 판석 사이의 분홍 화강석. [백석 사진](https://m.blog.naver.com/qkrtmdwns0x/223437724221) |
| 상계 410 | 갈색과 회색이 섞인 판석 |
| 삼송 318 | 갈색 돌이 섞인 판석. [사진](https://commons.wikimedia.org/wiki/File:Samsong_Station_20230401_005.jpg) |
| 고속터미널 339 | 드문드문 놓인 짙은 돌. [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-339-Express-bus-terminal-station-platform-20181123-133652.jpg) |
| 양재 342 | 승강장 끝 쪽의 계단꼴 갈색 돌. [사진](https://commons.wikimedia.org/wiki/File:20260814_3%ED%98%B8%EC%84%A0_%EC%96%91%EC%9E%AC%EC%97%AD_%EC%88%98%EC%84%9C%EB%B0%A9%EB%A9%B4_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 일원 348 | 흰 타일을 둘러싼 회색 틀. [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-348-Irwon-station-platform-20181123-150050.jpg) |
| 수서 349 | 통로를 가로지르는 갈색 띠. [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-349-Suseo-station-platform-20181123-160058.jpg) |
| 가락시장 350 | 어긋나게 놓인 검은 막대. [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-350-Garak-market-station-platform-20181124-163118.jpg) |
| 경찰병원 351 | 통로를 가로지르는 검은 띠 |
| 상록수 448, 고잔 451 | 0.4 m 타일 네 장마다 겹친 팔각 줄무늬([상록수](https://commons.wikimedia.org/wiki/File:230903_%EC%83%81%EB%A1%9D%EC%88%98%EC%97%AD.jpg), [고잔](https://commons.wikimedia.org/wiki/File:Gojan_Station_Platform.jpg)) |
| 총신대입구 432 | 회색 돌 사이의 연두색 돌. [사진](https://commons.wikimedia.org/wiki/File:From_Seoul_subway_%28first_half_or_2013%29_00.JPG) |
| 동작 431 | 회색과 누런 회색이 섞인 돌 |
| 안산 453 | 가운데에만 팔각 줄무늬 타일, 양쪽 가장자리는 회색 판석. [사진](https://commons.wikimedia.org/wiki/File:20200911_%EC%95%88%EC%82%B0%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg). 다른 구간은 [판석뿐인 사진](https://commons.wikimedia.org/wiki/File:20200729_%EC%95%88%EC%82%B0%EC%97%AD.jpg)이 있어 승강장 절반에만 깔았고, 어느 쪽 절반인지는 추정이다 |
| 미아사거리 416 | 어긋나게 박힌 작은 짙은 돌이 있는 구간과 민무늬 0.2 m 타일 구간이 번갈아 나옴. 길이는 추정 |
| 남태령 434 | 드문드문 놓인 짙은 돌 |
| 선바위 435 | 회색 돌이 섞인 판석. [사진](https://commons.wikimedia.org/wiki/File:SMS_435_Seonbawi_Platform_1.jpg) |
| 미아 415 | 점자블록 옆의 짙은 띠가 안쪽으로 꺾였다가 끊어진다. [사진](https://commons.wikimedia.org/wiki/File:20220209_%EB%AF%B8%EC%95%84%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 과천 438 | 0.4m 두 가지 회색 바둑판. [사진](https://commons.wikimedia.org/wiki/File:20260725_%EA%B3%BC%EC%B2%9C%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 범계 442 | 짙은 줄로 나눈 흰 바닥. [사진](https://commons.wikimedia.org/wiki/File:Anyang036.JPG) |

경복궁에는 가운데에 기둥이 선 팔각 의자를 놓고, 바닥을 짙은 회색으로 바꿨다. 기둥은 여덟 면에 돌 블록 줄눈이 있는 석재 기둥이고, 블록 높이는 사진에서 센 열한 단으로 추정했다.

안국의 기둥은 2018년과 2023년 사진에 맞춰 흰 판을 붙인 각기둥으로 바꿨다. 백석의 기둥은 흰 판을 두른 굵은 둥근 기둥이다. [대화](https://commons.wikimedia.org/wiki/File:310_Daehwa_Platform.JPG)는 연두색 타일에 갈색 타일이 계단처럼 감아 오르고, [고속터미널](https://commons.wikimedia.org/wiki/File:Seoul-metro-339-Express-bus-terminal-station-platform-20181123-133652.jpg)은 두 가지 회색 띠가 비스듬히 감긴다. 종로3가와 을지로3가는 2018년까지 돌과 타일 기둥이었지만 [2023년 종로3가](https://commons.wikimedia.org/wiki/File:Jongno_3-ga_Station_%28Seoul_Subway_Line_3%29_20230408_005.jpg)와 [2024년 을지로3가](https://commons.wikimedia.org/wiki/File:Euljiro_3-ga_Station_20240929_003.jpg) 사진처럼 흰 판을 두른 지금 모습을 따른다. 감기는 각도와 줄 간격은 추정이다. 을지로3가 안전문은 2022년 뒤 사진의 짙은 회색 틀이고, 동대문 안전문은 문 옆 기둥이 보라색이다. 녹번 기둥에는 주황 세로 타일 줄을 넣었다. 서울역 기둥은 가로로 긴 벽돌이지만 지금은 세로 타일로 그린다. 사진은 위의 의자 표와 같다.

[대치](https://commons.wikimedia.org/wiki/File:Daechista02.jpg)는 기둥 줄 위에서 은색 판이 비스듬히 천장까지 올라가고 그 끝을 따라 등이 이어진다. 굵은 기둥은 녹색이 도는 밝은 회색이다. [회현](https://commons.wikimedia.org/wiki/File:425_Hoehyeon_station_20240702_121347.jpg)의 둥근 천장에는 회색과 크림색 판이 번갈아 놓인다.

## 벽 타일과 천장, 의자를 다시 맞춘 역

모두 사진 추정이다. 색과 무늬는 사진에서 읽고, 치수는 역명판이나 의자와 견주어 정했다.

| 역 | 고친 것 | 자료 |
|---|---|---|
| 대화 309 | 회색 천장판 사이의 주황과 연두 판 | [사진](https://commons.wikimedia.org/wiki/File:310_Daehwa_Platform.JPG) |
| 홍제 324, 약수 333 | 기둥을 두른 의자에 노란색을 더함. 약수는 노랑, 초록, 파랑 | [홍제](https://commons.wikimedia.org/wiki/File:Hongje_Station_4.JPG), [약수](https://commons.wikimedia.org/wiki/File:333yaksu.jpg) |
| 독립문 326, 서울역 426 | 기둥의 작은 네모 타일 | 위의 의자 표 |
| 동대입구 332 | 갈색 타일 기둥 위아래의 돋을 무늬 띠 | [사진](https://commons.wikimedia.org/wiki/File:Dongguk_University_Station_2.JPG) |
| 교대 340 | 노란 타일 기둥의 흰 세로줄 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-340-Seoul-national-university-of-education-station-platform-20181123-134608.jpg) |
| 오남 406 | 초록과 흰 타일을 엇갈리게 쌓은 판, 벽 쪽 천장의 갈색 살 | [사진](https://commons.wikimedia.org/wiki/File:20220319_%EC%98%A4%EB%82%A8%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 노원 411 | 가로로 긴 타일 벽, 한 칸 걸러 난 창, 벽 앞의 유리 대기실. 자리와 크기는 사진 추정 | [벽](https://commons.wikimedia.org/wiki/File:Seoul-metro-411-Nowon-station-platform-20181126-111944.jpg) [대기실](https://mediahub.seoul.go.kr/archives/2014269) |
| 도곡 344 | 둥근 돋을 무늬 천장판과 벽 위의 주황 등 홈 | [사진 1](https://commons.wikimedia.org/wiki/File:Seoul-metro-344-Dogok-station-platform-20181123-145202.jpg) [사진 2](https://commons.wikimedia.org/wiki/File:Dogok_Station_2.JPG) |
| 수서 349 | 둥근 돋을 무늬 천장판 | [사진 1](https://commons.wikimedia.org/wiki/File:Seoul-Metro-3-Suseo-station-platform.jpg) [사진 2](https://commons.wikimedia.org/wiki/File:Q46157_Suseo_B02.JPG) |
| 혜화 420 | 사진에 없는 갈색 세로 띠를 뺌 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-420-Hyehwa-station-platform-20181126-094530.jpg) |
| 충무로 423 | 한 변 약 0.1 m의 작은 타일, 회색 가로줄 두 줄, 보라색 계단 무늬. 무늬의 윗부분만 사진에 있어 나머지 모양과 간격은 추정 | [무늬](https://m.blog.naver.com/qkrtmdwns0x/224333143399), [가로줄](https://commons.wikimedia.org/wiki/File:Seoul_subway_Line_4_Chungmuro_station_platform_20130503.jpg) |
| 명동 424, 회현 425 | 안전문 머리 위의 자주색 경사면. 회현 통로 가운데에는 등을 맞댄 파란 의자 | [회현 안전문](https://commons.wikimedia.org/wiki/File:%ED%9A%8C%ED%98%84%EC%97%AD_2.jpg), [의자](https://m.blog.naver.com/qkrtmdwns0x/222616551129) |
| 구파발 320, 녹번 323, 홍제 324, 경복궁 327, 안국 328, 미아사거리 416 | 계단 옆벽과 계단 앞 네모 기둥의 타일·돌 마감. 기둥 크기는 추정 | [구파발](https://m.blog.naver.com/qkrtmdwns0x/223113315197), [녹번](https://m.blog.naver.com/qkrtmdwns0x/222665223892), [홍제](https://m.blog.naver.com/qkrtmdwns0x/223113301443), [경복궁](https://commons.wikimedia.org/wiki/File:Gyeongbokgung_Station_20230126_005.jpg), [안국](https://m.blog.naver.com/qkrtmdwns0x/223113282193), [미아사거리](https://data.si.re.kr/photo/06C01201Dc50000) |
| 대화 309, 수유 414, 매봉 343 | 바닥에 드문드문 섞인 짙은 돌, 매봉은 밝은 세로줄과 작은 검은 조각. 간격은 추정 | [대화](https://commons.wikimedia.org/wiki/File:310_Daehwa_Platform.JPG), [수유](https://m.blog.naver.com/qkrtmdwns0x/222718027426), [매봉](https://commons.wikimedia.org/wiki/File:Mebosta04.jpg) |
| 평촌 441 | 풀빛 회색 돌판과 가는 초록 줄, 아래쪽 분홍 돌판 | [사진](https://commons.wikimedia.org/wiki/File:Pyeongchst11.jpg) |
| 구파발 320, 압구정 336, 양재 342, 동대문역사문화공원 422, 명동 424 | 통로의 등을 선로와 직각으로 돌림 | [구파발](https://commons.wikimedia.org/wiki/File:Gupabal_Station_Platform.JPG), [압구정](https://commons.wikimedia.org/wiki/File:Seoul-metro-336-Apgujeong-station-platform-20181125-093558.jpg), [양재](https://commons.wikimedia.org/wiki/File:Seoul-metro-342-Yangjae-station-platform-20181125-104822.jpg), [동대문역사문화공원](https://commons.wikimedia.org/wiki/File:20250515_4%ED%98%B8%EC%84%A0_%EB%8F%99%EB%8C%80%EB%AC%B8%EC%97%AD%EC%82%AC%EB%AC%B8%ED%99%94%EA%B3%B5%EC%9B%90%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [명동](https://commons.wikimedia.org/wiki/File:Seoul_subway_line4_Myeong-dong_station_platform.jpg) |
| 진접 405 / 대공원 437, 정부과천청사 439, 범계 442 / 선바위 435 | 통로의 등을 둥근 매입등 / 네모 등 / 짧은 막대 등으로 바꿈 | [진접](https://commons.wikimedia.org/wiki/File:20220319_%EC%A7%84%EC%A0%91%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [대공원](https://commons.wikimedia.org/wiki/File:20240909_%EB%8C%80%EA%B3%B5%EC%9B%90%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [정부과천청사](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=4084), [범계](https://commons.wikimedia.org/wiki/File:Anyang036.JPG), [선바위](https://commons.wikimedia.org/wiki/File:SMS_435_Seonbawi_Platform_1.jpg) |
| 양재 342, 도곡 344 | 안전문 틀을 크림색과 회색으로 바꿈 | [양재](https://commons.wikimedia.org/wiki/File:20260814_3%ED%98%B8%EC%84%A0_%EC%96%91%EC%9E%AC%EC%97%AD_%EC%88%98%EC%84%9C%EB%B0%A9%EB%A9%B4_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [도곡](https://commons.wikimedia.org/wiki/File:Seoul-metro-344-Dogok-station-platform-20181123-145202.jpg) |
| 옥수 335 | 색 의자 옆 벽에 붙은 초록 보관함 | [사진](https://commons.wikimedia.org/wiki/File:Oksu_Station_%28Seoul_Line_3%29_20220430_003.jpg) |
| 창동 412 | 창가 색 의자 옆의 파란 보관함 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-412-Chang-dong-station-platform-20181126-120822.jpg) |
| 안국 328 | 네모 기둥 밑을 두른 흰 팔각 받침 의자. 네 기둥에 하나꼴은 추정 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-328-Anguk-station-platform-20181126-080708.jpg) |
| 동작 431 | 은색 기둥 사이 유리로 된 승강기. 자리와 크기는 추정 | [사진](https://commons.wikimedia.org/wiki/File:Dongjak_station_seoul_subway_line4_20090830.jpg) |
| 인덕원 440 | 서울 쪽 승강장 벽에 붙은 유리 매점. 글자는 넣지 않음 | [사진](https://commons.wikimedia.org/wiki/File:Indeogwon2.jpg) |
| 중앙 450 | 나무 상자 하나로 받친 평상 | [사진](https://commons.wikimedia.org/wiki/File:20200917_%EC%A4%91%EC%95%99%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 지축 319 | 승강장 가운데의 철판과 유리로 된 대기실. 자리와 크기는 추정 | [사진](https://commons.wikimedia.org/wiki/File:Q79841_Jichuk_A04.jpg) |
| 옥수 335 | 창가의 유리 대기실. 자리와 크기는 추정 | [사진](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=4099) |
| 노원 411, 창동 412 | 창가 벽 앞의 색 의자. 색의 차례는 일부만 보여 추정 | [노원](https://commons.wikimedia.org/wiki/File:Seoul-metro-411-Nowon-station-platform-20181126-111944.jpg), [창동](https://commons.wikimedia.org/wiki/File:Seoul-metro-412-Chang-dong-station-platform-20181126-120822.jpg) |
| 수리산 445 | 초록 기둥의 빨강·주황·노랑 띠 | [사진](https://commons.wikimedia.org/wiki/File:Q497879_Surisan_A02.JPG) |
| 금정 443~오이도 456 | 지붕에 매단 파란 역명판을 사진의 비율로 바꾸고, 끝이 접힌 노란 줄과 흐린 앞 역 이름을 넣음. 443·446·451·453·455는 사진 추정, 나머지는 공용 모델 | [금정](https://www.wikitree.co.kr/articles/236625), [대야미](https://commons.wikimedia.org/wiki/File:Q490578_Daeyami_A01.jpg), [고잔](https://commons.wikimedia.org/wiki/File:Q490271_Gojan_A01.JPG), [안산](https://commons.wikimedia.org/wiki/File:Q497991_Ansan_A01.JPG), [정왕](https://commons.wikimedia.org/wiki/File:Q490469_Jeongwang_A01.JPG) |

3·4호선의 평천장은 밝은 바닥에서 되비친 빛을 받아 사진에서 거의 흰색이다. 화면에서는 더 어둡고 갈색이어서 천장색에 1.25배(좁은 상대식은 1.5배)를 곱했다. 배율은 사진과 화면을 나란히 놓고 맞춘 값이다.

동호대로의 한 구간이 옥수역 승강장을 가로질러 자동차가 승강장 안에 서 있었다. 이 구간의 차로 폭을 역 옆에서만 좁혔다. 도로 자리는 지도 자료이고 좁힌 폭은 추정이다.

## 선로와 승강장의 배치

지도의 단면(승강장과 선로의 순서)을 화면의 배치와 역마다 견주고, 다른 곳은 사진으로 확인했다.

| 역 | 사진에서 본 모습 | 화면 | 근거 |
|---|---|---|---|
| 산본 444 | 섬 두 개와 선로 네 개. 안전문 너머로 맞은편 안전문이 바로 보임 | 안쪽 두 선로에 정차 | [답사 글](https://m.blog.naver.com/qkrtmdwns0x/222721858990) |
| 상록수 448 | 안쪽에만 안전문이 있고, 바깥 끝은 창 벽을 마주 보는 스테인리스 난간 | 안쪽 두 선로에 정차, 바깥은 난간 | [2023년 사진](https://commons.wikimedia.org/wiki/File:230903_%EC%83%81%EB%A1%9D%EC%88%98%EC%97%AD.jpg) |
| 신길온천 454 | 왼쪽 안전문, 오른쪽 난간. 난간 너머 선로에 열차가 서 있음 | 안쪽 두 선로에 정차, 바깥은 난간 | [2020년 사진](https://commons.wikimedia.org/wiki/File:20200913_%EC%8B%A0%EA%B8%B8%EC%98%A8%EC%B2%9C%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 한대앞 449 | 섬 양쪽에 모두 안전문. 한쪽 머리판은 하늘색 띠, 맞은쪽은 주황 띠(수인분당선) | 4호선은 안쪽 두 선로에 정차. 바깥 두 선로는 수인분당선 | [2020년 사진](https://commons.wikimedia.org/wiki/File:Hanyang_University_at_Ansan_Station_platform_20200816_150210.jpg) |
| 안산 453 | 섬 양쪽에 모두 안전문 | 안쪽 두 선로에 정차. 바깥에도 안전문 | [2020년 사진](https://commons.wikimedia.org/wiki/File:20200729_%EC%95%88%EC%82%B0%EC%97%AD.jpg) |
| 오이도 456 | 섬 양쪽에 모두 안전문 | 바깥 두 선로에 정차. 회차역이라 쓰는 선로가 섞임 | [2020년 사진](https://commons.wikimedia.org/wiki/File:20200912_%EC%98%A4%EC%9D%B4%EB%8F%84%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A52.jpg) |
| 충무로 331 | 기둥이 없는 섬. 가운데에 화강석 벽이 길게 서고, 벽 끝 사이로 환승 통로가 뚫림 | 화강석 벽 네 토막, 받침돌, 돌 의자, 휘어 오르는 골 천장 | [2018년 사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-331-Chungmuro-station-platform-20181124-084930.jpg) |
| 남태령 434 | 기둥이 없는 섬. 가운데에 주황·초록·살구색 세로 줄무늬 벽이 서고 위로 갈수록 안쪽으로 휨 | 계단 앞뒤로 나뉜 줄무늬 벽, 위쪽 파란 띠, 역명 띠, 손잡이, 계단 옆면의 줄무늬. 줄 폭과 휘는 정도는 사진 추정 | [2018년 사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-434-Namtaeryeong-station-platform-20181121-133204.jpg) |

안쪽 정차는 다른 자료 두 가지와도 맞는다. 노선 자료의 상행과 하행 간격이 이 다섯 역에서 2.8~5.1 m이고(바깥 선로라면 28 m 남짓), 대합실 표지의 승강장 번호가 2번과 3번이다. 산본의 바깥 난간은 상록수를 따른 추정이다.

[경찰병원](https://commons.wikimedia.org/wiki/File:Seoul_Metro-Line_3-Nat%27l_Police_Hospital_Stn-Platform.JPG)과 [오금](https://commons.wikimedia.org/wiki/File:Seoul_Metro-Line_3-Ogeum_Stn-Platform.JPG)은 선로 쪽 벽이 터널처럼 안으로 휘어 있다. 평평한 벽 대신 아래위가 모두 선로 쪽으로 굽은 판을 세우고, 판 이음 자리에 짙은 돌 띠를 둘렀다. 굽은 정도와 띠 간격(18.8 m)은 사진 추정이다.

대공원 437은 [사진](https://commons.wikimedia.org/wiki/File:Korail_Gwacheon_Line_Seoul_Grand_Park_Station_Platform.jpg)에서 굵은 벽돌 기둥 줄이 승강장 끝까지 이어진다. 폭을 8.4 m, 기둥 줄을 끝에서 4.7 m로 잡았다. 고속터미널 339는 [사진](https://commons.wikimedia.org/wiki/File:Seoul-Metro-3-Express-Bus-Terminal-station-platform.jpg)에서 두 선로 사이에 크림색 기둥과 낮은 판벽이 있다. 네 값은 모두 사진 추정이다.

바깥 난간은 문 자리마다 열려 있다. 난간의 높이와 살 간격, 충무로 벽의 두께(2.6 m)와 통로의 자리는 사진 추정이다. 충무로는 승강장 폭을 다른 섬식 역보다 2.4 m 넓게 잡아 벽 양쪽에 4 m 남짓한 길이 남는다.

### 섬식 역의 기둥 줄

3·4호선 섬식 역은 대부분 섬 가운데에 굵은 기둥이 한 줄로 선다. 사진마다 기둥 바로 너머에 반대쪽 안전문이나 선로가 보인다. 두 줄인 역은 경복궁, 동대문, 동대문역사문화공원, 회현, 사당이다. 기둥 지름 1.0~1.6 m는 천장 높이를 자로 삼은 추정이다. 한 줄인 역의 계단은 [구파발](https://m.blog.naver.com/qkrtmdwns0x/223113315197) 사진의 사람 키로 어림해 폭 3 m로 넓혔고, 다른 역은 같은 값을 썼다.

한 줄로 확인한 사진: [대화 309](https://commons.wikimedia.org/wiki/File:310_Daehwa_Platform.JPG), [백석 313](https://m.blog.naver.com/qkrtmdwns0x/223437724221), [구파발 320](https://commons.wikimedia.org/wiki/File:Seoul-metro-320-Gupabal-station-platform-20191022-123416.jpg), [연신내 321](https://commons.wikimedia.org/wiki/File:Yeonsinnae_Station_%28Seoul_Subway_Line_3%29_20230408_001.jpg), [녹번 323](https://commons.wikimedia.org/wiki/File:Seoul-metro-323-Nokbeon-station-platform-20191022-130254.jpg), [홍제 324](https://commons.wikimedia.org/wiki/File:Seoul-metro-324-Hongje-station-platform-20191022-135200.jpg), [독립문 326](https://commons.wikimedia.org/wiki/File:Seoul-metro-326-Dongnimmun-station-platform-20181123-170640.jpg), [안국 328](https://commons.wikimedia.org/wiki/File:Seoul-metro-328-Anguk-station-platform-20181126-080708.jpg), [종로3가 329](https://commons.wikimedia.org/wiki/File:Seoul-metro-329-Jongno-3ga-station-platform-20181126-080042.jpg), [을지로3가 330](https://m.blog.naver.com/qkrtmdwns0x/222866324926), [동대입구 332](https://commons.wikimedia.org/wiki/File:Seoul-metro-332-Dongguk-university-station-platform-20181124-085626.jpg), [약수 333](https://commons.wikimedia.org/wiki/File:Seoul-metro-333-Yaksu-station-platform-20181125-083352.jpg), [금호 334](https://commons.wikimedia.org/wiki/File:Seoul-metro-334-Geumho-station-platform-20181125-091716.jpg), [교대 340](https://commons.wikimedia.org/wiki/File:340seoulnatlunivofedu.jpg), [대치 345](https://m.blog.naver.com/qkrtmdwns0x/222664160820), [길음 417](https://commons.wikimedia.org/wiki/File:Seoul-metro-417-Gireum-station-platform-20181126-100416.jpg), [한성대입구 419](https://commons.wikimedia.org/wiki/File:Seoul-metro-419-Hansung-university-station-platform-20181126-091736.jpg), [명동 424](https://commons.wikimedia.org/wiki/File:Myeongdong_Station_001.jpg), [서울역 426](https://commons.wikimedia.org/wiki/File:Seoul-metro-426-Seoul-station-platform-20181122-172938.jpg).

교대와 사당은 섬이 더 넓다. 교대는 노란 안전선에서 기둥까지 5 m 가까이 되고, 사당은 두 기둥 줄 사이가 7 m쯤이다. 둘 다 승강장 폭을 11 m로 잡고 계단을 교대 4.8 m, 사당 4.6 m로 넓혔다. 동대문은 오이도 쪽에서 섬 가운데가 하늘색 띠를 두른 흰 판 벽으로 막히고 문 앞 길만 남는다([안전문 쪽 길](https://commons.wikimedia.org/wiki/File:Dongdaemun_Platform%28Line_4%29.JPG), [표지판](https://m.blog.naver.com/qkrtmdwns0x/222616606081)). 벽의 길이 35 m, 두께 2.4 m와 시작하는 자리는 추정이다.

### 수서의 세 번째 선로

수서 3호선은 승강장 둘에 선로가 셋이다. 대화 방면은 양쪽에 안전문이 있는 섬이고 가운데에 둥근 기둥이 한 줄로 선다([사진](https://commons.wikimedia.org/wiki/File:Q46157_Suseo_B04.JPG)). 오금 방면은 벽을 등진 승강장이다([사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-349-Suseo-station-platform-20181123-160058.jpg)). 지도의 선로도 벽 쪽 승강장, 선로 둘, 섬, 선로 하나의 차례다. 어느 쪽이 섬인지는 벽 역명판의 화살표 방향으로 판단했다. 강동과 같은 배치를 쓰며, 섬 쪽에서만 바깥 선로를 그린다.

### 두 선로 사이의 기둥 줄

상대식 역에서 안전문이 생기기 전의 사진을 보면 두 선로 사이에 네모 기둥이 줄지어 선다. 아래 역에 같은 기둥을 세웠다. 간격 5.6 m와 굵기는 추정이고, 실제보다 가늘다. 화면의 선로 간격이 3.86 m로 좁기 때문이다. 사진으로 확인하지 못한 역에는 넣지 않았다. 사진 속 기둥에 붙은 둥근 역명판은 아직 없다.

| 역 | 색 | 자료 |
|---|---|---|
| 주엽 310 | 옅은 회색 | [사진](https://commons.wikimedia.org/wiki/File:%EC%A3%BC%EC%97%BD%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.JPG) |
| 정발산 311 | 옅은 회색 | [사진](https://commons.wikimedia.org/wiki/File:Platform_of_Jeongbalsan_Station_20100129_001.jpg) |
| 마두 312 | 회색 | [사진](https://commons.wikimedia.org/wiki/File:%EB%A7%88%EB%91%90%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.JPG) |
| 남부터미널 341 | 누런 회색 | [사진](https://commons.wikimedia.org/wiki/File:Nbbtmns02.jpg) |
| 수서 349 | 풀빛 회색 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-Metro-3-Suseo-station-platform.jpg) |
| 수유 414 | 하늘빛 회색 | [사진](https://commons.wikimedia.org/wiki/File:Seoul_subway_line4_Suyu_station_platform.jpg) |
| 미아 415 | 짙은 회색 | [사진](https://commons.wikimedia.org/wiki/File:Seoul_subway_line4_Mia_station_platform.jpg) |
| 미아사거리 416 | 푸른 회색 | [사진](https://commons.wikimedia.org/wiki/File:Seoul_subway_line4_Miasamgeori_station_platform.jpg) |
| 혜화 420 | 회색 | [사진](https://commons.wikimedia.org/wiki/File:Hyehwast01.jpg) |
| 총신대입구 432 | 청록 | [사진](https://commons.wikimedia.org/wiki/File:Isasta02.jpg) |
| 선바위 435 | 회색 | [사진](https://commons.wikimedia.org/wiki/File:Seoul_Subway_Line_4_Seonbawi_Station_Platform.JPG) |
| 경마공원 436 | 회색 | [사진](https://m.blog.naver.com/digmon2001/50179706572) |
| 대공원 437 | 회색 | [사진](https://commons.wikimedia.org/wiki/File:Korail_Gwacheon_Line_Seoul_Grand_Park_Station_Platform.jpg) |
| 과천 438 | 회색 | [사진](https://commons.wikimedia.org/wiki/File:Gwacheon_Station_Platform.JPG) |
| 정부과천청사 439 | 회색 | [사진](https://commons.wikimedia.org/wiki/File:Seoul_Subway_Line_4_Government_Complex_Gwacheon_Station_Platform.JPG) |
| 평촌 441 | 베이지 | [사진](https://commons.wikimedia.org/wiki/File:Korail_Seoulline4_Pyeongchon_Stn.jpg) |
| 범계 442 | 베이지 | [사진](https://commons.wikimedia.org/wiki/File:Beomgyest00.jpg) |

## 승강장 계단과 환기구
공용 계단은 타일을 두른 계단실이다. 사진에서 모양이 다른 역은 따로 만든다. 폭과 각도는 사진 추정이고, 계단이 놓인 자리는 공용 모양을 따른다.

| 역 | 계단 | 자료 |
|---|---|---|
| 경복궁 327 | 기둥 사이로 오르는 폭 2.5 m 돌계단. 옆은 가로 살 난간, 가운데에 두 줄 손잡이 | [사진](https://commons.wikimedia.org/wiki/File:Gyeongbokgung_Station_20230126_005.jpg) |
| 신사 337 | 높이 1 m쯤의 돌 난간 | [사진](https://commons.wikimedia.org/wiki/File:Sinsa02.jpg) |
| 교대 340, 사당 433 | 교대 4.8 m, 사당 4.6 m. 사진에서 잰 어림값 | 교대는 답사 사진, [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-433-Sadang-station-platform-20181121-132458.jpg) |
| 매봉 343 | 유리 난간 | [사진](https://commons.wikimedia.org/wiki/File:Mebosta03.jpg) |
| 가락시장 350, 별내별가람 408 | 은색 옆판의 에스컬레이터 두 대가 나란히 있고 벽 쪽으로도 지나갈 수 있음. 승강장 폭 7 m와 6.8 m, 벽과의 거리 1.2 m와 1.7 m는 추정 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-350-Garak-market-station-platform-20181124-163118.jpg) [사진](https://commons.wikimedia.org/wiki/File:20220319_%EB%B3%84%EB%82%B4%EB%B3%84%EA%B0%80%EB%9E%8C%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 오금 352 | 계단 대신 은색 옆판의 에스컬레이터 한 대 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-352-Ogeum-station-platform-20181124-165932.jpg) |
| 주엽 310, 마두 312, 삼송 318, 불광 322, 신사 337, 잠원 338, 매봉 343, 수유 414, 충무로 4호선 423, 선바위 435 | 벽에서 기둥 줄까지 채우는 폭 2.9 m. 모서리에 기둥이 있는 불광과 수유는 2.4 m. 가운데 난간 없음. 폭은 상대식 역 공용 규칙을 따름 | [주엽](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=4018) [마두](https://commons.wikimedia.org/wiki/File:20210721_%EB%A7%88%EB%91%90%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) [삼송](https://commons.wikimedia.org/wiki/File:Samsong_Station_Platform.JPG) [불광](https://commons.wikimedia.org/wiki/File:Seoul-metro-322-Bulgwang-station-platform-20191022-122032.jpg) [잠원](https://commons.wikimedia.org/wiki/File:Seoul-metro-338-Jamwon-station-platform-20181125-101012.jpg) [수유](https://commons.wikimedia.org/wiki/File:Seoul-metro-414-Suyu-station-platform-20181126-105240.jpg) [충무로](https://commons.wikimedia.org/wiki/File:Seoul_subway_Line_4_Chungmuro_station_platform_20130503.jpg) [선바위](https://commons.wikimedia.org/wiki/File:SMS_435_Seonbawi_Platform_1.jpg) |
| 삼각지 428 | 폭 2.2 m | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-428-Samgakji-station-platform-20181126-153424.jpg) |

천장 환기구는 마두·백석·화정·경찰병원·진접에 둥근 것을, 압구정·대청·동대문·이촌·사당에 네모난 살창을 8.4 m마다 둔다. 크기와 간격은 사진 추정이다.
정부과천청사의 계단은 폭 2.9 m로 넓혔고(실제는 더 넓음), 진접은 벽 쪽 천장에 밝은 등 띠를 넣었다. 둘 다 사진 추정이다.

## 바깥 난간과 계단 둘레

| 역 | 사진에서 본 것 | 화면 | 근거 |
| --- | --- | --- | --- |
| [대야미](https://commons.wikimedia.org/wiki/File:%EB%8C%80%EC%95%BC%EB%AF%B8%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [반월](https://m.blog.naver.com/qkrtmdwns0x/222722017254), [고잔](https://commons.wikimedia.org/wiki/File:Q490271_Gojan_A02.JPG) | 승강장 바깥은 낮은 턱 위의 세로살 난간 | 가로대 세 줄을 세로살로 바꾸고 콘크리트 턱을 14 cm로 낮춤 | 사진 추정 |
| 반월 | 계단 둘레에 크림색 허리벽과 물빛 판, 그 위에 옥색 틀의 유리. 윗줄은 뿌연 유리 ([승강장](https://commons.wikimedia.org/wiki/File:Q490591_Banwol_A02.JPG), [계단 앞](https://m.blog.naver.com/kyho1993/224478432041)) | 양옆과 막힌 끝에 같은 창벽을 세움 | 사진 추정. 높이와 칸 너비는 문 높이에 견준 값 |

## 옥수역 지붕

바깥쪽 지붕은 [2022년 사진](https://commons.wikimedia.org/wiki/File:Oksu_Station_%28Seoul_Line_3%29_20220430_003.jpg)과 [국가철도공단 자료](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=4099)에 맞춰 거의 비치지 않는 우윳빛 판으로 바꾸고, 밝은 가로 창틀 세 줄과 촘촘한 흰 살을 넣었다. 살 간격과 창 높이는 사진 추정이다.

한대앞에서 오이도까지 여덟 역은 4호선과 수인분당선이 함께 선다. 지붕, 바닥, 정면은 4호선 번호로 한 번만 적고 수인분당선에서도 그대로 쓴다. 신길온천의 정면만 4호선에서만 보인다.

## 길에서 본 지상역

지상역은 길에서 보면 교각 위의 긴 지붕으로만 보였다. 사진에 있는 정면을 열두 역에 붙였다. `src/scene/stations/station-front.ts`가 판벽, 창, 출입문, 차양, 승강기 탑, 역 이름판을 그린다. 재료와 색, 이름판의 모양은 사진에서 읽었다. 길이와 높이, 층 높이, 문 자리는 모두 추정이다. 이름판에는 역 이름만 쓰고 기관 표시와 가게 간판은 넣지 않았다.

| 역 | 정면 | 자료 |
|---|---|---|
| 대곡 314 | 붉은 타일 3층, 처마 밑의 짙은 띠창, 밝은 승강기 탑, 지붕 위의 파란 판 | [사진](https://m.blog.naver.com/digmon2001/223738495706) |
| 원당 316 | 흰 판벽과 주황 띠 두 줄. 아래로 도로가 지난다 | [사진](https://commons.wikimedia.org/wiki/File:Wondang_Station.JPG) |
| 수리산 445 | 2·3번 출구 쪽: 밝은 판벽, 양쪽에서 올라와 만나는 유리 계단 둘, 거기서 대합실로 오르는 통로와 이를 받치는 초록 빗기둥, 초록 유리 승강기, 지붕 위의 파란 글자판. 1번 출구 쪽: 벽을 따라 오르는 계단이 앞길을 건너는 초록 육교와 만나고 다시 대합실로 오름. 어느 쪽인지와 선로 방향 자리는 지도의 출구·계단·육교에 맞춤. 치수와 기울기는 추정이고 도로 표지는 없음 | [사진](https://m.blog.naver.com/digmon2001/224447033632) |
| 대야미 446 | 도로 위의 주황색 콘크리트 테두리와 이를 받치는 둥근 기둥, 살로 된 이름판 | [2021년 사진](https://commons.wikimedia.org/wiki/File:Daeyami_Station_in_2021.jpg) |
| 반월 447 | 선로 아래쪽에 따로 선 낮은 벽돌 역사. 흰 처마와 갈색 모임지붕, 위로 솟은 채광창 | [사진](https://commons.wikimedia.org/wiki/File:Korail_Banwol_Stn.JPG) |
| 상록수 448 | 크림색 판벽, 분홍 가는 줄 사이의 띠창, 벽에 붙은 파란 글자 | [사진](https://commons.wikimedia.org/wiki/File:448_Sangnoksu_Main.jpg) |
| 중앙 450 | 붉은 벽돌 위에 얹힌 긴 크림색 벽, 하늘색 줄 사이의 띠창 | [사진](https://commons.wikimedia.org/wiki/File:450_Jungang_1.jpg) |
| 고잔 451 | 밝은 돌판 위의 초록 유리 띠, 검은 차양, 초록 유리 승강기 탑 | [사진](https://commons.wikimedia.org/wiki/File:Gojan_Station_10.JPG) |
| 초지 452 | 하늘색과 연보라 칸이 섞인 흰 판벽, 차양 위의 높은 격자창 | [사진](https://commons.wikimedia.org/wiki/File:Choji_station_1.JPG) |
| 신길온천 454 | 위가 반원이고 아래로 좁아지는 초록 유리창 | [2024년 사진](https://commons.wikimedia.org/wiki/File:Singiloncheon_Station_Exit_1_20240719_%281%29.jpg) |
| 정왕 455 | 짙은 격자 유리벽 사이의 큰 흰 아치 | [사진](https://commons.wikimedia.org/wiki/File:31_big.jpg) |
| 오이도 456 | 여러 단으로 나오고 물러난 흰 판벽 가운데의 반원통 유리창 | [사진](https://m.blog.naver.com/digmon2001/220635631675) |

반월과 오이도의 자리와 크기는 지도의 건물 윤곽을 따랐다. 오이도 역사는 승강장 가운데에서 남쪽으로 약 92 m 떨어져 있다. 반월은 지도의 낮은 건물 대신 이 모형을 세운다.

정면이 어느 쪽인지는 사진의 배경과 지도의 도로·출입구 자리를 견주어 골랐다. 상록수, 중앙, 고잔, 초지, 정왕, 원당, 신길온천은 양쪽에 같은 모양을 두었다. 상록수~정왕의 문은 지도의 번호 출구가 있는 자리에 맞추었다. 반대쪽 정면을 확인할 사진은 없다. 승강장 창 뒤에는 밝은 판을 대어 정면의 뒷면이 비치지 않게 했다.

고잔의 승강장 지붕은 밖에서 보면 [하늘색 골판](https://m.blog.naver.com/jihwan090428/223048853036)이고, 정왕은 아치 양옆 위로 [갈색 둥근 지붕](https://commons.wikimedia.org/wiki/File:31_big.jpg)이 보인다. 신길온천은 역사 옆의 넓은 계단 위에 [초록 유리 반원 지붕](https://m.blog.naver.com/digmon2001/222251709697)을 얹었다. 계단은 지도의 1번과 2번 출구 자리를 따라 양쪽에 두었다. [1번 쪽 사진](https://commons.wikimedia.org/wiki/File:Singiloncheon_Station_Exit_1_20240719_%281%29.jpg)에서도 정면의 오른쪽 끝에 있다. 계단의 폭 5 m는 추정이고, 2번 쪽 정면의 역 이름은 확인할 사진이 없다.

### 역 앞마당

지상역의 문 앞은 `stations/station_yard.rs`의 공용 부품으로 만든다. 바닥 포장, 화강석 계단과 경사로, 점자블록, 화단, 가로등, 차 막는 말뚝, 안이 비치는 유리문, 상호 없는 가게 창, 자판기, 출구 번호판이 있다. 포장은 땅의 높낮이를 따라 깔리고 지도의 차도 앞에서 화강석 경계석으로 끝난다.

| 역 | 바닥 | 근거 |
|---|---|---|
| 중앙 450 | 붉은 벽돌 | 사진 |
| 고잔 451 | 붉은색과 분홍색, 황토색 블록이 얼룩지게 섞임 | 사진 |
| 안산 453 | 붉은 벽돌에 회색 블록의 네모 테 | 사진 |
| 상록수 448 | 회색 판돌 | 사진 |
| 신길온천 454 | 작은 회색 블록 | 사진 |
| 정왕 455 | 옅은 황토색과 회색 블록 | 사진 |
| 원당 316, 대야미 446, 불암산 409, 상계 410 | 판돌, 벽돌, 판돌, 작은 회색 블록 | 공용 모양. 사진으로 맞추지 않음 |

포장의 넓이와 무늬, 화단·가로등·자판기의 자리와 수는 추정이다. 가게 창에는 실제 상호를 쓰지 않았다. 코레일 역의 파란 출구판은 한글을 크게, 영문과 한자를 그 옆에 두 줄로 쓰고, 서울교통공사 역은 짙은 띠에 노란 출구 번호를 쓴다.

## 출구 앞의 큰 건축물

`line34-town.ts`에서 만든다. 공용 지도의 건물 하나를 그 자리에서 바꿔 그린다.

| 자리 | 만든 것 | 근거와 추정 | 사진 |
|---|---|---|---|
| 동대문 421 | 흥인지문. 돌 축대와 양옆 계단, 두 층 기와지붕, 앞쪽의 반달 모양 옹성 | 자리와 방향은 지도의 건물 터. 높이와 칸 수, 옹성이 트인 쪽은 추정. 홍예는 뚫리지 않은 어두운 면 | [사진](https://data.si.re.kr/photo/07W00704Ca30000%EC%97%AD%EC%82%AC) |
| 독립문 326 | 독립문. 돌 아치와 난간 | 지도에 건물 터가 없어 고가 옆 빈 잔디에 놓고 고가와 직각으로 세움. 자리와 크기는 추정 | [사진](https://data.si.re.kr/photo/06N00705Cd40000) |
| 동대입구 332 | 장충체육관의 둥근 벽과 밝은 돔 | 자리와 지름은 지도의 건물 터. 사진은 고치기 전과 공사 중 모습이라 지금의 벽 모양과 입구 자리는 추정 | [1](https://data.si.re.kr/photo/05X08301Da6000), [2](https://seoulsuburban.com/2011/12/11/dongguk-university-station-%eb%8f%99%eb%8c%80%ec%9e%85%ea%b5%ac%ec%97%ad-line-3-station-332/) |

## 선로변

3호선 백석~지축과 4호선 반월~상록수는 시가지 밖의 흙둑 위를 달린다. 운전실 영상을 5초마다 뽑아 같은 자리의 화면과 비교했다.

| 구간 | 영상에서 본 것 | 고친 것 | 구분 |
|---|---|---|---|
| 백석~지축, 반월~상록수의 땅 위 구간 | 자갈 도상 양쪽이 바로 풀 비탈로 이어짐. 난간벽은 다리에만 있음 | 흙둑 구간의 콘크리트 난간벽을 없애고 풀 비탈로 바꿈 | 사진 추정 |
| 원당 앞뒤 깎기 구간 | 밝은 베이지색 콘크리트 옹벽과 같은 색 갓돌 | 짙은 갈색 벽을 밝게 바꾸고 짧은 기둥을 없앰. 갓돌은 땅의 기울기를 따라 이어짐 | 색은 사진 추정, 높이는 지형 자료 |
| 대곡에서 화정 쪽으로 약 880 m | 청록색 판형 거더의 수도권제1순환고속도로가 선로 위를 비스듬히 넘고, 위가 벌어진 흰 둥근 기둥이 받침 | 도로를 선로 위로 올리고 거더와 기둥을 만듦. 한 방향 4차로 | 위치는 지도 자료, 거더 높이와 기둥 간격은 사진 추정 |
| 백석에서 대곡 쪽 1.55~1.75 km | 굴을 나온 선로가 양쪽 콘크리트 옹벽 사이로 오르고, 옹벽이 끝나는 곳 위를 연녹색 거더의 고속도로가 넘음 | 레일을 최대 11 m 내려 옹벽 사이로 옮기고 고속도로를 선로 위로 올림 | 다리 위치는 지도 자료, 레일과 땅 높이는 영상과 고도 격자로 잡은 추정 |
| 백석 쪽 옹벽이 낮아지는 끝 | 옹벽 위에 밝은 세로 기둥과 어두운 골이 번갈아 있는 난간벽, 그 위의 가는 난간 | 벽 높이가 2.8 m보다 낮은 곳부터 난간벽을 세움 | [영상 90초](https://www.youtube.com/watch?v=yHWBW80aEOk&t=90s). 골 간격 1.6 m와 높이는 추정 |
| 화정에서 원당 쪽 1.43~1.57 km | 두 굴 사이 왼쪽에만 서는 베이지색 벽. 짧은 굴 앞에서 끝나고 그 앞뒤는 풀숲 | 벽을 굴에서 떼어 옮기고 높이를 3.4 m로 고침 | [영상 453~459초](https://www.youtube.com/watch?v=yHWBW80aEOk&t=453s). 자리는 주행 시간으로 계산, 높이는 추정 |
| 대곡~화정 북쪽 들판 | 긴 흰 비닐하우스가 구획마다 줄지어 있음 | 선로에서 70~210 m 떨어진 들에 세 동씩 묶은 비닐하우스 구획 32곳 | [영상 207~240초](https://www.youtube.com/watch?v=yHWBW80aEOk&t=207s). 구획의 자리와 길이는 추정 |
| 원당에서 원흥 쪽 0.55 km부터 | 낮은 벽과 풀 비탈 사이로 달리다 말굽형 굴 하나에 두 선로가 함께 들어감 | 상자 굴 대신 말굽형 입구와 기둥 없는 둥근 굴. 높은 옹벽은 굴 바로 앞 60 m 안쪽에만 둠 | 입구는 사진 추정. 굴 안의 영상이 없어 원흥 앞 약 0.66 km까지 이어진다고 보았음 |
| 삼송에서 지축 쪽 0.51~1.0 km | 굴을 나와 높은 옹벽 사이를 지나고, 9초 뒤에는 옹벽 없이 차량기지와 나란한 높이 | 굴 밖의 오름을 앞당겨 옹벽 구간을 약 480 m에서 300 m로 줄임 | [영상 39~48초](https://www.youtube.com/watch?v=-9OR7YaHIpM&t=39s). 기울기는 추정 |
| 반월~상록수 | 반월 쪽 고가는 한쪽이 흰 말뚝의 녹색 그물 울타리, 상록수 쪽 굴 앞은 한쪽이 얼룩진 높은 벽이고 반대쪽이 녹색 울타리 | 난간벽 자리에 울타리와 벽을 세움 | 사진 추정. 굴 입구 위치는 지도 자료 |
| 한대앞~초지의 고가 | 낮은 난간 위에 연두·민트·흰 띠를 가로로 쌓은 방음판 | 고가 양쪽에 높이 약 1.8m의 띠 방음판을 세움 | 색은 [사진](https://commons.wikimedia.org/wiki/File:Jungang_Station_02.JPG), 역 사이에서 이어지는 길이는 추정 |

대곡에서 화정으로 가는 길은 비닐하우스가 있는 들판 위의 낮은 둑이다. 영상 3분 27초와 3분 54초에 선로변 울타리가 보이지 않아 이 구간의 줄 울타리를 뺐다. 백석 쪽 둑(1분 36초~1분 51초)과 원당 앞뒤(8분 3초~8분 21초, 10분 이후)도 같다. 옹벽은 약 1.04km부터 시작하고 상자 모양 갱구는 약 1.34km에 있다. 전에는 두 역의 땅 높이를 곧은 선으로 이어 들판이 실제보다 5m 넘게 높았고, 그 탓에 600m 지점부터 깊은 옹벽 사이를 달렸다. `native/metal/src/port/data/surface-levels.json`에 역 사이의 땅 높이를 몇 점 넣고 레일도 그에 맞춰 내렸다. 화정에서 원당 쪽 1.4~2.0km도 같은 방법으로 고쳐, 왼쪽에만 낮은 벽이 있고 오른쪽은 숲이다. 땅 높이는 64m 고도 격자를 참고한 추정이고, 레일 높이는 구배 35‰ 안에서 갱구에 맞춘 추정이다.

지도 자료만으로는 고속도로가 선로 아래로 지나가는 것으로 풀렸다. `src/scene/teal-overpass.ts`가 이 다리의 두 줄만 골라 위로 넘긴다. 기둥은 선로와 겹치는 자리를 피해 세운다.

자료: [3호선 운전실 영상](https://www.youtube.com/watch?v=yHWBW80aEOk) 1:36~1:51, 3:18~4:10, 7:33~8:06, 9:48~10:21.

원당역 앞 깎기 구간이 끝나는 곳에 붉은 아치 육교를 놓았다. [운전실 영상](https://www.youtube.com/watch?v=yHWBW80aEOk)의 8분 12초에 보인다. 자리는 영상의 주행 시간으로 정했고, 높이와 길이, 아치의 높이, 양쪽 경사로는 추정이다.

### 기둥 없는 둥근 터널

지하 구간은 대부분 두 선로 사이에 기둥이 선 상자 터널이다. 운전실 영상에서 아래 두 구간만 기둥 없이 두 선로를 함께 덮는 둥근 천장이었다. 단면은 9호선의 쌍선 아치와 같은 공용 모델이고, 시작과 끝은 영상의 주행 시간으로 어림한 추정이다. 자료는 `src/scene/seoul-tunnel.ts`의 `drives`에 있다.

| 구간 | 둥근 천장 | 영상 |
|---|---|---|
| 길음 → 성신여대입구 | 길음에서 118~1,165m | [6분 24초~7분 35초](https://www.youtube.com/watch?v=kpXvZb3JV1s&t=399s) |
| 일원 ← 수서 | 일원에서 420~1,130m | [54초~1분 24초](https://www.youtube.com/watch?v=K6xeZlGCaSs&t=54s) |

## 색을 다루는 방법

지상역 지붕 밑면은 땅에서 올라오는 갈색 빛을 받아 붉어 보인다. `src/scene/stations/line-sheds.ts`는 지붕 색을 그 반대쪽으로 조금 옮겨 회색이 회색으로 보이게 한다.

관찰표의 천장색은 낮에 찍은 사진에서 그늘진 아랫면을 읽은 값이다. 그대로 칠하면 장면의 그늘이 한 번 더 겹쳐 사진보다 어두워진다. 이 지붕들은 골판을 2.6배, 골조를 1.5배로 밝힌 칠 색을 쓰고 가장 밝은 성분을 0.86에서 멈춘다. 배율은 사진과 화면을 나란히 놓고 맞춘 값이다.

바깥벽의 겉면은 승강장 판 옆면보다 4.5cm 밖에 둔다. 두 면이 겹쳐 밖에서 깜박이던 문제를 막는다.

## 등·의자·창 앞 역명판을 고친 역

색과 배치는 사진에서 읽었다. 등 간격, 의자 길이, 띠가 역명판 옆으로 더 나간 길이 3.4 m는 사진 추정이다.

| 역 | 고친 것 | 사진 |
| --- | --- | --- |
| 경복궁 327 | 가운데 둥근 천장 전체가 이어진 빛으로 밝음 | [사진 1](https://commons.wikimedia.org/wiki/File:Seoul-metro-327-Gyeongbokgung-station-platform-20181126-084528.jpg) |
| 대치 345 | 문 옆 이어진 등과 기둥 쪽 천장 모서리의 비스듬한 등갓 한 줄 | [사진 1](https://commons.wikimedia.org/wiki/File:Daechista02.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:Q100860_Daechi_A02.JPG) |
| 쌍문 413 | 통로의 짧은 등을 둥근 매입등으로 바꿈 | [사진 1](https://commons.wikimedia.org/wiki/File:20220319_%EC%8C%8D%EB%AC%B8%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 미아사거리 416 | 통로의 등은 승강장을 가로지르는 짧은 형광등이다. 둥근 매입등으로 잘못 적었던 것을 앱에서 고침. 사진 원장 24771, 25541, 21423 | [사진 1](https://commons.wikimedia.org/wiki/File:Seoul_subway_line4_Miasamgeori_station_platform.jpg) |
| 무악재 325, 을지로3가 330 | 통로의 짧은 등이 승강장을 가로지름. 사진 원장 24961, 20108, 4689 / 25574, 25698, 31647, 33484 | |
| 남태령 434 | 통로에는 등이 없고 문 옆에만 이어진 등 한 줄 | [사진 1](https://commons.wikimedia.org/wiki/File:20260725_%EB%82%A8%ED%83%9C%EB%A0%B9%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5%28%EB%B6%88%EC%95%94%EC%82%B0_%EB%B0%A9%EB%A9%B4%29.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:%EC%84%9C%EC%9A%B8%EC%A7%80%ED%95%98%EC%B2%A0_4%ED%98%B8%EC%84%A0_%EB%82%A8%ED%83%9C%EB%A0%B9%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 무악재 325 | 벽 의자의 파란 받침 | [사진 1](https://commons.wikimedia.org/wiki/File:Seoul-metro-325-Muakjae-station-platform-20191022-142500.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:Muakjae_Station_2.JPG) |
| 혜화 420 | 벽을 따라 낮게 놓인 검은 돌 단과 그 위의 판 세 장 | [사진 1](https://commons.wikimedia.org/wiki/File:Seoul-metro-420-Hyehwa-station-platform-20181126-094530.jpg) |
| 이촌 430 | 벽 의자의 갈색 받침과 밝은 윗면 | [사진 1](https://commons.wikimedia.org/wiki/File:Seoul-metro-430-Ichon-station-platform-20191022-152320.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:20260723_4%ED%98%B8%EC%84%A0_%EC%9D%B4%EC%B4%8C%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) |
| 불암산 409, 상계 410, 창동 412 | 창 앞의 가는 지주에 걸린 하늘색 띠와 알약형 역명판 | [사진 1](https://commons.wikimedia.org/wiki/File:20250515_%EB%B6%88%EC%95%94%EC%82%B0%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:Q490507_Sanggye_A01.JPG), [사진 3](https://commons.wikimedia.org/wiki/File:412changdong.jpg) |
| 불광 322 | 연신내 쪽 끝, 6호선 갈아타는 자리의 모서리가 둥근 연두색 굵은 기둥 넷과 위쪽 유리 띠. 기둥 크기·간격·수는 추정 | [사진 1](https://commons.wikimedia.org/wiki/File:Bulgwang_Station_Platform%28Line_3%29.JPG), [사진 2](https://m.blog.naver.com/digmon2001/220026467638) |
| 금정 443 | 두 섬 지붕 밑의 촘촘한 입체 트러스와 짙은 골판, 문 가까이로 낮게 건 등. 가로대 간격 2.7 m는 추정 | [사진 1](https://commons.wikimedia.org/wiki/File:20250517_%EA%B8%88%EC%A0%95%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:Korail-P149-443-Geumjeong-station-platform-20181127-095536.jpg), [사진 3](https://www.wikitree.co.kr/articles/236625) |
| 약수 333, 남부터미널 341 | 약수 기둥 둘레는 최근 사진대로 플라스틱 의자를 빼고 돌 단만 남김. 남부터미널 벽 의자는 거의 검은 나무 살 | [약수](https://commons.wikimedia.org/wiki/File:20260807_3%ED%98%B8%EC%84%A0_%EC%95%BD%EC%88%98%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [남부터미널](https://commons.wikimedia.org/wiki/File:Q100848_Nambu_Bus_Terminal_A01.JPG) |
| 대화 309 | 매끈한 흰 판을 두른 굵은 기둥과 옅은 회색 판 천장. 기둥 반지름 0.88 m는 추정 | [사진](https://m.blog.naver.com/qkrtmdwns0x/222669274581) |
| 주엽 310 | 벽의 파란 타일을 양쪽에 붙임. 한쪽만 사진으로 보았고 반대쪽은 추정 | [사진](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=4018) |
| 원당 316 | 남색 바탕의 `타는 곳` 안내판 | [사진](https://m.blog.naver.com/qkrtmdwns0x/223459505178) |
| 지축 319 | 지붕 보와 골판을 회색 쪽으로 옮김 | [사진 1](https://commons.wikimedia.org/wiki/File:Jichuk_Station_Platform.JPG), [사진 2](https://m.blog.naver.com/qkrtmdwns0x/222665243041) |
| 무악재 325 | 천장을 가로지르는 살의 간격을 5.6 m로 줄임(추정) | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-325-Muakjae-station-platform-20191022-142500.jpg) |
| 경복궁 327 | 선로 건너 벽의 밝은 띠 두 줄과 주황 줄. 띠 높이는 추정 | [사진 1](https://commons.wikimedia.org/wiki/File:Gyeongbokgung_Station_20230126_007.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:%EA%B2%BD%EB%B3%B5%EA%B6%81%EC%97%AD2.jpg) |
| 안국 328 | 네모 기둥에 밝은 테의 가로 역명판, 기둥 둘레의 흰 받침 의자를 넓힘. 크기는 추정 | [사진 1](https://commons.wikimedia.org/wiki/File:Seoul-metro-328-Anguk-station-platform-20181126-080708.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:Anguk_Station_20230402_001.jpg) |
| 고속터미널 339 | 벽 줄무늬를 폭 0.24 m로 촘촘하게 고치고 줄무늬에 새긴 역 이름을 넣음. 기둥은 회갈색 돌을 나선으로 쌓은 무늬. 줄 폭과 글자 간격은 추정 | [사진 1](https://commons.wikimedia.org/wiki/File:Express_Bus_Terminal_Station_20230408_001.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:20250730_3%ED%98%B8%EC%84%A0_%EA%B3%A0%EC%86%8D%ED%84%B0%EB%AF%B8%EB%84%90%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [사진 3](https://commons.wikimedia.org/wiki/File:Seoul-metro-339-Express-bus-terminal-station-platform-20181123-133652.jpg), [사진 4](https://blog.hamatokotan.com/station/kr/expressbusterminal/) |
| 잠원 338 | 통로의 짧은 등을 빼고 문 옆의 이어진 등 한 줄만 둠 | [사진 1](https://commons.wikimedia.org/wiki/File:Seoul-metro-338-Jamwon-station-platform-20181125-101012.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:Jamwon02.jpg) |
| 남부터미널 341 | 통로의 네모 기둥을 가늘게, 붉은 벽돌을 덜 붉게, 바닥에 짙은 판석을 섞음. 기둥 폭 0.51 m는 추정 | [사진 1](https://commons.wikimedia.org/wiki/File:Seoul-metro-341-Nambu-bus-terminal-station-platform-20181125-102832.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:Nbbtmns03.jpg) |
| 학여울 346, 수서 349 | 천장을 사진만큼 밝은 회색으로 고침 | [학여울](https://m.blog.naver.com/gtree5115/224273961536), [수서](https://commons.wikimedia.org/wiki/File:Seoul-metro-349-Suseo-station-platform-20181123-160058.jpg) |
| 대청 347 | 벽 앞 바닥의 주황 타일 띠와 벽 위 끝의 주황 띠. 폭은 추정 | [사진 1](https://commons.wikimedia.org/wiki/File:Seoul-metro-347-Daecheong-station-platform-20181123-154530.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:Daecheong_Station.JPG) |
| 가락시장 350 | 네모 매입등을 세 줄로 늘림. 줄 간격은 추정 | [사진 1](https://commons.wikimedia.org/wiki/File:Seoul-metro-350-Garak-market-station-platform-20181124-163118.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:Seoul_Metro_Line_3_Garak_Market_Platform.JPG) |
| 오금 352 | 천장의 둥근 환기구 | [사진 1](https://commons.wikimedia.org/wiki/File:Seoul-metro-352-Ogeum-station-platform-20181124-165932.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:Seoul_Metro-Line_3-Ogeum_Stn-Platform.JPG) |
| 약수 333, 금호 334 | 기둥의 갈색 띠를 줄눈 있는 타일로 바꾸고, 금호는 밑동 바로 위로 내림 | [약수](https://commons.wikimedia.org/wiki/File:Seoul-metro-333-Yaksu-station-platform-20181125-083352.jpg), [금호 1](https://commons.wikimedia.org/wiki/File:Geumho_Station.JPG), [금호 2](https://commons.wikimedia.org/wiki/File:Seoul-metro-334-Geumho-station-platform-20181125-091716.jpg) |
| 동대입구 332 | 기둥 타일을 노란 기가 도는 갈색으로 고침 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-332-Dongguk-university-station-platform-20181124-085626.jpg) |
| 교대 340 | 짙은 점무늬 판석에 밝은 띠를 넣음. 띠 간격은 추정 | [사진 1](https://commons.wikimedia.org/wiki/File:Seoul-metro-340-Seoul-national-university-of-education-station-platform-20181123-134608.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:340seoulnatlunivofedu.jpg) |
| 지축 319 | 승강장 바닥을 바랜 회녹색으로, 문 쪽 띠는 더 밝은 초록으로 나눔 | [사진](https://commons.wikimedia.org/wiki/File:Q79841_Jichuk_A02.jpg) |
| 고속터미널 339 | 벽 위쪽의 주황 띠에 역 이름을 바로 인쇄한 모습 | [사진](https://commons.wikimedia.org/wiki/File:20250730_3%ED%98%B8%EC%84%A0_%EA%B3%A0%EC%86%8D%ED%84%B0%EB%AF%B8%EB%84%90%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 상계 410 | 창 아래 크림색 세로 타일과 0.8 m마다 지나는 주황 타일 줄. 줄 간격은 추정 | [사진 1](https://commons.wikimedia.org/wiki/File:20250515_%EC%83%81%EA%B3%84%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:Q490507_Sanggye_A01.JPG) |
| 노원 411 | 골조를 짙은 청록으로, 바닥 타일을 회베이지에 갈색이 섞인 모습으로 고침 | [사진 1](https://commons.wikimedia.org/wiki/File:Seoul-metro-411-Nowon-station-platform-20181126-111944.jpg), [사진 2](https://mediahub.seoul.go.kr/archives/2014269) |
| 창동 412 | 검은 바탕의 행선판, 흰 벽돌 타일에 갈색 벽돌이 드문드문 섞인 창 아래 벽, 짙은 청록 골조. 갈색 벽돌은 사진보다 적게 넣음 | [사진 1](https://m.blog.naver.com/qkrtmdwns0x/224525466336), [사진 2](https://m.blog.naver.com/qkrtmdwns0x/224525466336), [사진 3](https://commons.wikimedia.org/wiki/File:20260929_4%ED%98%B8%EC%84%A0_%EC%B0%BD%EB%8F%99%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 미아사거리 416 | 짙은 회색 판을 촘촘히 섞은 바닥, 옅은 벽돌빛 벽. 판의 간격은 사진 추정 | [사진 1](https://data.si.re.kr/photo/06C01201Dc50000), [사진 2](https://commons.wikimedia.org/wiki/File:Seoul_subway_line4_Miasamgeori_station_platform.jpg), [사진 3](https://m.blog.naver.com/pigpig8235/224312170037) |
| 성신여대입구 418 | 벽돌 벽의 붉은 기를 줄이고 황토빛으로 고침 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-418-Sungshin-womens-university-station-sign-20181126-095342.jpg) |
| 혜화 420 | 더 짙은 회색 판석에 짙은 판을 섞음 | [사진 1](https://commons.wikimedia.org/wiki/File:Seoul-metro-420-Hyehwa-station-platform-20181126-094530.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:Hyehwast01.jpg) |
| 동대문 421 | 짙은 돌바닥에 밝은 띠 한 줄 | [사진 1](https://commons.wikimedia.org/wiki/File:Dongdaemun_Platform%28Line_4%29.JPG), [사진 2](https://commons.wikimedia.org/wiki/File:Seoul-metro-421-Dongdaemun-station-platform-20181126-091214.jpg) |
| 신용산 429 | 바닥에 회색 테를 두른 네모 무늬와 가로 띠. 크기와 간격은 추정 | [사진](https://commons.wikimedia.org/wiki/File:Sinyongsan_Station_20230408_003.jpg) |
| 충무로 423 | 역명판의 하늘색 띠가 이웃 역 이름에서 끝남. 바닥을 가로지르는 짙은 띠의 간격은 추정 | [사진 1](https://commons.wikimedia.org/wiki/File:Seoul-metro-423-Chungmuro-station-platform-20181124-083612.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:Seoul_subway_Line_4_Chungmuro_station_platform_20130503.jpg) |
| 명동 424 | 바닥을 회갈색 화강석으로 고침 | [사진 1](https://commons.wikimedia.org/wiki/File:Seoul-metro-424-Myeongdong-station-platform-20181124-081658.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:Myeongdong_Station_Platform.JPG) |
| 서울역 426 | 밝은 판석에 짙은 줄. 두 줄 사이에는 [2023년 사진](https://commons.wikimedia.org/wiki/File:Seoul_Station_%28Seoul_Subway_Line_4%29_20230408_006.jpg)처럼 검정과 회색 막대를 비스듬히 엮은 무늬가 군데군데 있다. 길이와 간격은 추정 | [사진 1](https://commons.wikimedia.org/wiki/File:Seoul-metro-426-Seoul-station-platform-20181122-173020.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:Seoul-metro-426-Seoul-station-platform-20181122-172938.jpg) |
| 동대문 421, 동대문역사문화공원 422, 명동 424, 회현 425, 백석 313, 도곡 345 | 흰 기둥을 윤나는 판으로 하고 세로 이음 네 줄을 넣음 | [사진 1](https://commons.wikimedia.org/wiki/File:Seoul-metro-421-Dongdaemun-station-platform-20181126-091214.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:Seoul-metro-422-Dongdaemun-history-and-culture-park-station-platform-20181126-151026.jpg), [사진 3](https://commons.wikimedia.org/wiki/File:Myeongdong_Station_001.jpg), [사진 4](https://commons.wikimedia.org/wiki/File:425_Hoehyeon_station_20240702_110833.jpg), [사진 5](https://m.blog.naver.com/qkrtmdwns0x/223437724221), [사진 6](https://commons.wikimedia.org/wiki/File:Daechista02.jpg) |
| 동대문역사문화공원 422 | 옅은 회색 바닥에 분홍빛 화강석 띠 두 줄. 띠의 자리는 추정 | [사진 1](https://commons.wikimedia.org/wiki/File:20250515_4%ED%98%B8%EC%84%A0_%EB%8F%99%EB%8C%80%EB%AC%B8%EC%97%AD%EC%82%AC%EB%AC%B8%ED%99%94%EA%B3%B5%EC%9B%90%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:Seoul-metro-422-Dongdaemun-history-and-culture-park-station-platform-20181126-151026.jpg) |
| 숙대입구 427, 삼각지 428 | 바닥을 회베이지로 하고 삼각지 벽돌의 붉은 기를 줄임 | [사진 1](https://commons.wikimedia.org/wiki/File:Seoul-metro-427-Sookmyung-womens-university-station-platform-20181126-170444.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:20260220_4%ED%98%B8%EC%84%A0_%EC%82%BC%EA%B0%81%EC%A7%80%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [사진 3](https://commons.wikimedia.org/wiki/File:20260922_4%ED%98%B8%EC%84%A0_%EC%82%BC%EA%B0%81%EC%A7%80%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 이촌 430 | 밝은 띠 사이에 짙은 화강석 판. 크기는 사진 추정 | [사진 1](https://m.blog.naver.com/qkrtmdwns0x/222786939414), [사진 2](https://commons.wikimedia.org/wiki/File:Q58957_Ichon_A02.JPG) |
| 동작 431 | 벽의 은색 기둥에 붙은 파란 테 세로 역명판. 창틀에 걸린 알약형은 옛 모습이다. 기둥 밑을 두른 원통은 윤나는 흰 판. 판의 크기는 추정 | [2019년](https://commons.wikimedia.org/wiki/File:Seoul-metro-431-Dongjak-station-platform-20191022-155014.jpg), [답사 사진](https://m.blog.naver.com/qkrtmdwns0x/222693993449) |
| 경마공원 436 | 승강장을 7.6 m로 넓히고 안쪽 4.4 m에 흰 타일 기둥 한 줄. 한쪽 끝은 벽이 기둥 줄까지 나옴. 아래 벽은 회색, 위쪽 띠는 자주색과 남회색. 너비와 벽이 나오는 자리는 사진 추정 | [사진 1](https://m.blog.naver.com/digmon2001/50179706572), [사진 2](https://m.blog.naver.com/digmon2001/50179706572), [사진 3](https://m.blog.naver.com/jeon704/224413040473) |
| 과천 438, 정부과천청사 439, 인덕원 440, 평촌 441, 범계 442 | 벽 위의 짙은 파란 띠를 천장 바로 밑으로 올림 | [사진 1](https://commons.wikimedia.org/wiki/File:20260725_%EA%B3%BC%EC%B2%9C%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg), [사진 2](https://m.blog.naver.com/jeon704/223778371279), [사진 3](https://commons.wikimedia.org/wiki/File:20260725_%EC%9D%B8%EB%8D%95%EC%9B%90%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 과천 438, 인덕원 440, 평촌 441 | 벽 타일과 돌판의 초록과 분홍을 더 옅게 함 | [사진 1](https://commons.wikimedia.org/wiki/File:20260725_%EA%B3%BC%EC%B2%9C%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:Indeogwon2.jpg), [사진 3](https://commons.wikimedia.org/wiki/File:Pyeongchst11.jpg) |
| 남태령 434 | 바닥의 노란 기를 줄여 회색으로 고침 | [사진 1](https://commons.wikimedia.org/wiki/File:20260725_%EB%82%A8%ED%83%9C%EB%A0%B9%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5%28%EB%B6%88%EC%95%94%EC%82%B0_%EB%B0%A9%EB%A9%B4%29.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:Seoul-metro-434-Namtaeryeong-station-platform-20181121-133204.jpg) |
| 고잔 451 | 곧은 기둥을 빼고, 바깥으로 불룩하게 휜 넓은 연녹색 다리가 지붕을 받치게 함. 빨강·흰색·파랑 띠. 옆면 투명판에 가로 살을 더함. 다리의 굽은 정도와 간격은 사진 추정 | [사진 1](https://m.blog.naver.com/qkrtmdwns0x/222104129111), [사진 2](https://commons.wikimedia.org/wiki/File:Q490271_Gojan_A02.JPG), [사진 3](https://m.blog.naver.com/qkrtmdwns0x/222104129111) |
| 중앙 450 | 바깥쪽 반투명 처마를 창 가까이까지 둥글게 내리고 골조 색을 옅게 함 | [사진 1](https://commons.wikimedia.org/wiki/File:Jungang_Station_platform_in_Ansan.JPG), [사진 2](https://commons.wikimedia.org/wiki/File:450_Jungang_platform_2.jpg) |
| 반월 447 | 기둥을 회색 섞인 옥색으로, 띠를 좁은 주황색으로 고침 | [사진 1](https://m.blog.naver.com/qkrtmdwns0x/222722017254), [사진 2](https://m.blog.naver.com/kyho1993/224478432041) |
| 서울역 426 | 천장을 좁은 널로 바꿈 | [사진 1](https://commons.wikimedia.org/wiki/File:Seoul-metro-426-Seoul-station-platform-20181122-173020.jpg) |
| 과천 438 | 바둑판 바닥의 밝은 돌을 덜 희게 함 | [사진 1](https://commons.wikimedia.org/wiki/File:20260725_%EA%B3%BC%EC%B2%9C%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 한성대입구 419 | 기둥 타일을 폭 7 cm로 좁히고 위쪽에 황토색 타일 띠, 세로 띠는 윤이 나는 철판으로. 타일 폭은 사진에서 센 추정 | [사진 1](https://commons.wikimedia.org/wiki/File:Seoul-metro-419-Hansung-university-station-platform-20181126-091736.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:419samseongyo.jpg) |
| 동대문 421 | 기둥의 파란 띠를 역명판 가운데 높이로 내림. 높이 1.72 m는 추정 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-421-Dongdaemun-station-platform-20181126-091214.jpg) |
| 신용산 429 | 갈색 천장 판을 받치는 은색 막대를 길이 방향으로 넣음. 간격 1.25 m는 추정 | [사진](https://m.blog.naver.com/qkrtmdwns0x/222786911736) |
| 대공원 437 | 기둥 줄을 따라 이어지는 옅은 돌 원무늬. 지름 3 m와 자리는 추정. 기둥에 하나 더 있던 띠를 뺌 | [사진 1](https://m.blog.naver.com/qkrtmdwns0x/222721735668), [사진 2](https://commons.wikimedia.org/wiki/File:Korail_Gwacheon_Line_Seoul_Grand_Park_Station_Platform.jpg) |
| 수리산 445 | 기둥 띠를 위에서부터 주황·빨강·주황으로 고침 | [사진 1](https://commons.wikimedia.org/wiki/File:Q497879_Surisan_A02.JPG), [사진 2](https://m.blog.naver.com/digmon2001/224447033632) |
| 신길온천 454 | 기둥에 주황·빨강·주황 세 띠. 높이는 추정 | [사진](https://m.blog.naver.com/digmon2001/222251709697) |

## 앱에서 더 맞춘 것

사진에서 읽은 모습이고 치수와 간격은 추정이다.

| 역 | 달라진 것 |
|---|---|
| 경찰병원 351, 오금 352 | 벽에 바로 쓴 글자(2010년) 대신 주황 테를 두른 흰 네모 역명판 |
| 양재 342 | 안전문 머리 위의 자주색 경사면 |
| 남부터미널 341 | 등받이 의자를 붉은 널과 검은 주물 다리로 |
| 무악재 325, 압구정 336, 혜화 420, 삼각지 428, 신용산 429 | 색 의자 말고도 놓여 있는 다른 의자. 차례로 교회식 나무 의자, 회색 철 평상, 두꺼운 널 평상, 철 평상, 흰 좌판에 고리 틀. 승강장 바깥쪽 자리에 두었고 자리는 추정 |
| 한대앞 449 | 지붕을 가운데 촘촘한 입체 트러스와 양 끝의 골판·보로 나눔. 양 끝 길이는 28 %씩으로 추정 |
| 신길온천 454 | 난간 뒤 상록수 울타리. 거리 4.2 m와 키는 추정 |
| 범계 442 | 대합실 기둥 아래의 갈색 세로 조각 두 줄 |
| 오남 406 | 대합실 노란 원반 밑의 부챗살과 천장의 흰 살 |
| 별내별가람 408 | 대합실의 굵은 기둥과 둥근 유리 난간 |
| 잠원 338 | 고속터미널 방면 벽의 역명판 둘레 6 m를 노란 타일로. 밝고 짙은 타일이 섞인 자리는 추정 |
| 반월 447, 중앙 450, 신길온천 454 | 지붕 기둥에 붙은 파란 세로 역명판. 높이는 추정 |
| [양재 342](https://commons.wikimedia.org/wiki/File:20260814_3%ED%98%B8%EC%84%A0_%EC%96%91%EC%9E%AC%EC%97%AD_%EC%88%98%EC%84%9C%EB%B0%A9%EB%A9%B4_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) | 안전문 머리판과 천장 사이의 가는 골 띠와 기운 자주색 판. 기울기는 추정 |
| [수리산 445](https://m.blog.naver.com/digmon2001/224447033632) | 승강장 밖 선로 양쪽의 방음벽. 대야미 쪽은 동쪽이 밝은 판, 서쪽이 짙은 세로 골판이다. 산본 쪽은 한쪽에 투명 창 한 줄이 있는데, 어느 쪽 승강장 끝의 사진인지는 추정이고 벽의 길이도 추정 |
| [한대앞 449](https://m.blog.naver.com/jeon704/222417008687) | 2번 출구의 화강석 집. 계단 아래쪽에 유리 박공이 있는 둥근 지붕과 화강석 기둥 셋. 치수는 사진 속 사람 키로 잡은 추정 |
| 상록수 448, 중앙 450, 고잔 451, 정왕 455 | 매단 역명판의 괄호 안 부역명. 정왕은 사진대로 옛 이름(한국산업기술대) |
| [안산 453](https://commons.wikimedia.org/wiki/File:Ansan_fall_2014_06.JPG) | 1번 출구 쪽 정면. 붉은 벽돌 건물, 창 띠, 파란 역 이름판, 벽돌 원통, 넓은 계단과 둥근 지붕 둘. 지도에서 1번 출구 왼쪽에 있는 유일한 건물 윤곽(상가로 적힘) 자리에 놓음. 치수와 그 윤곽이 이 건물이라는 것은 추정 |

## 앱에서만 고친 것 (46회차)

웹 화면이 아니라 사진에 맞춰 Rust에서 바로 고쳤다. 치수와 간격은 추정이다.

| 역 | 실사 | 반영한 것 |
| --- | --- | --- |
| 미아사거리 416 | #21423, #24771 | 0.2 m 베이지 타일의 모서리마다 0.1 m 짙은 돌이 놓이고, 줄마다 한 칸씩 밀려 비스듬한 줄을 이루는 바닥 |
| 창동 412 | #25388, #34540, #5982 | 벽돌 셋에 하나쯤이 갈색인 낮은 벽, 좁은 창, 파란 보와 그 위의 둘째 창 줄 |
| 동대문 421 | #20123 | 한 기둥 걸러 승강장 양 끝을 보는 남색 1호선 갈아타는 곳 판 |
| 원당 316 | #4390 | 대화 방면 행선판도 남색 바탕에 3호선 원과 타는 곳. 대화 방면 판의 사진은 없어 오금 방면과 같다고 보았다 |
| 3·4호선 코레일 구간 | #4384, #4467 | 행선판의 파랑을 사진만큼 덜 선명하게 |
| 노원 411 | #18619 | 0.2 m 베이지 타일에 짙은 줄눈, 벽 쪽으로 세 장씩 무리 지은 갈색 타일. 한 장의 크기는 폭 0.3 m 점자블록에 견준 값, 무리의 자리와 되풀이는 사진 추정 |
| 창동 412 | #20118, #4201 | 0.2 m 회색 타일에 짙은 줄눈, 승강장 가운데를 따라 꼭짓점이 맞닿은 짙은 마름모. 여덟 장 폭의 속 빈 것 둘, 네 장 폭 셋, 두 장 폭 여럿의 차례이고 멀리 보이는 작은 것의 수는 추정 |
| 매봉 343 | #851 | 0.2 m 회색 타일을 일곱 장씩 묶은 밭 사이로 옅은 돌띠가 지나고, 만나는 자리마다 검은 돌. 띠는 사진에서 0.16 m쯤이나 타일에 맞추어 0.2 m로 둠 |
| 일원 348 | #805, #28446 | 두 장·아홉 장 폭의 0.2 m 흰 타일 밭 사이로 매끈한 짙은 돌띠. 가로로는 두 띠 사이에 타일 한 줄. 가로 띠의 간격 4.2 m는 원근으로 어림한 추정 |
| 대공원 437 | #38690, #24672, #38688, #25705, #32113 | 기둥은 폭 0.067 m 세로 벽돌 두 줄과 0.11 m 화강석 띠가 0.45 m마다 되풀이되고 벽돌마다 색이 조금씩 다름. 맨 아래 띠와 맨 위 띠에 가는 금속 테. 치수는 기둥 지름 0.96 m에 견준 사진 추정. 승강장·계단·대합실의 벽은 알이 굵은 회색 화강석 |
| 지축 319, 창동 412, 산본 444, 한대앞 449, 초지 452, 안산 453과 널판이 없는 다른 지붕 | #4687, #20118, #3444, #3537, #350, #26236, #24868, #7410, #295 | 지붕 밑면은 골이 비탈을 따라 내려가는 골판. 골의 간격은 공용 모델의 값. 사진으로 본 역은 앞에 적은 여섯 역이고, 나머지는 같은 꼴로 미루어 정함 |
| 초지 452 | #26236, #46503 | 창 위와 창 사이의 벽도 골판이며 틀과 같은 색의 가로대 둘이 지나감. 가로대의 높이는 사진 추정 |
