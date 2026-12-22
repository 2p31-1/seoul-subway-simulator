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
| 화정 315 | [사진](https://commons.wikimedia.org/wiki/File:20210807_%ED%99%94%EC%A0%95%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) | 벽돌색 아치 테두리와 주황 띠 |
| 무악재 325 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-325-Muakjae-station-sign-20191022-142336.jpg) | 흰 타일 사이의 가는 연두색 줄 네 개 |
| 경복궁 327 | [사진](https://commons.wikimedia.org/wiki/File:%EA%B2%BD%EB%B3%B5%EA%B6%81%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.JPG) | 회색 석재 큰 판 |
| 약수 333 | [사진](https://commons.wikimedia.org/wiki/File:Yaksu-S3-Y.JPG) | 세로로 긴 살구색 타일 |
| 압구정 336 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-336-Apgujeong-station-sign-20181125-093504.jpg) | 세로로 긴 크림색 타일 |
| 신사 337 | [사진](https://commons.wikimedia.org/wiki/File:Q100839_Sinsa_B01.jpg) | 오금 방면 벽의 카키색 사선과 흩어진 색 타일 |
| 잠원 338 | [사진](https://commons.wikimedia.org/wiki/File:Q100842_Jamwon_A01.JPG) | 대화 방면 벽의 갈색 계단 무늬 |
| 고속터미널 339 | [사진](https://commons.wikimedia.org/wiki/File:20250730_3%ED%98%B8%EC%84%A0_%EA%B3%A0%EC%86%8D%ED%84%B0%EB%AF%B8%EB%84%90%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) | 베이지색 석재 판과 갈색 가로 띠 |
| 남부터미널 341 | [사진](https://commons.wikimedia.org/wiki/File:Q100848_Nambu_Bus_Terminal_A01.JPG) | 대화 방면은 붉은 벽돌, 반대쪽은 흰 타일 |
| 양재 342 | [사진](https://commons.wikimedia.org/wiki/File:20260814_3%ED%98%B8%EC%84%A0_%EC%96%91%EC%9E%AC%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) | 회백색 타일을 나누는 분홍빛 겹줄 |
| 매봉 343 | [사진](https://commons.wikimedia.org/wiki/File:Q100856_Maebong_A01.JPG) | 누운 벽돌 타일과 갈색 세로줄 |
| 도곡 344 | [사진](https://blog.hamatokotan.com/station/kr/dogok/) | 분홍 벽돌 타일, 거친 회색 줄과 갈색 줄 |
| 학여울 346 | [사진](https://commons.wikimedia.org/wiki/File:20260226_%ED%95%99%EC%97%AC%EC%9A%B8%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) | 세로로 긴 회백색 타일과 짙은 이음 줄 |
| 대청 347 | [사진](https://commons.wikimedia.org/wiki/File:20260307_%EB%8C%80%EC%B2%AD%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) | 누운 크림색 타일 |
| 일원 348 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-348-Irwon-station-platform-20181123-150050.jpg) | 흰 타일 사이의 갈색 기둥 모양 |
| 쌍문 413 | [사진](https://commons.wikimedia.org/wiki/File:20220319_%EC%8C%8D%EB%AC%B8%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) | 2022년에 바뀐 크림색 큰 판 |
| 수유 414 | [사진](https://commons.wikimedia.org/wiki/File:Q490483_Suyu_A01.JPG) | 진접 방면 역명판 뒤의 베이지색 부조와 금속 테 |
| 미아 415 | [사진](https://commons.wikimedia.org/wiki/File:20220428_%EB%AF%B8%EC%95%84%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) | 오이도 방면의 회색 금속판 |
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
| 평촌 441 | [사진](https://commons.wikimedia.org/wiki/File:Pyeongchon_station_nameplate.jpg) | 회갈색 석재와 분홍 아래벽 |
| 범계 442 | [사진](https://commons.wikimedia.org/wiki/File:Beomgye_Station_442_8.jpg) | 노란 윗벽, 흰 아래벽과 주황 바둑무늬 |

정발산, 삼송, 충무로 3호선, 가락시장, 경찰병원, 오금은 큰 판 벽으로 바꾸었다. 불광은 꽃 모양 타일을 넣었다. 안국, 종로3가, 대치, 오금과 4호선 성신여대입구, 동대문, 동대문역사문화공원, 명동, 회현의 기둥은 타일 대신 큰 판으로 감쌌다.

서울교통공사 구간의 벽 역명판은 검은 상자를 없애고, 벽 전체를 지나는 노선색 띠와 폭 2.08m의 둥근 판으로 바꾸었다. 코레일 구간은 둥근 판만 벽에 붙이고 노선색 띠를 그 위에 둔다. 위 띠의 역 이름은 그리지 않았다.

승강장 천장은 사진에서 거의 흰색이다. 진접선, 과천선과 4호선 일부 역은 사진을 다시 보고 바탕색을 흰색에 가깝게 고쳤다.

과천, 정부과천청사, 인덕원, 범계는 사진에 승강장 안쪽 기둥이 없어 없앴다. 근거는 [과천](https://commons.wikimedia.org/wiki/File:20260725_%EA%B3%BC%EC%B2%9C%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg), [인덕원](https://commons.wikimedia.org/wiki/File:20260725_%EC%9D%B8%EB%8D%95%EC%9B%90%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) 등 승강장을 길게 찍은 사진이다. 사진에 나오지 않은 끝부분은 확인하지 못했다.

지하역 천장은 바닥에서 3.3m로 낮추었다. 모양을 고르는 표는 [방 모양 문서](seoul-platform-form.md)에 있다. 대부분 평천장이고 네 역이 다르다.

| 역 | 사진 | 천장 |
|---|---|---|
| 경복궁 327 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-327-Gyeongbokgung-station-platform-20181126-084528.jpg) | 가운데가 둥글게 솟은 흰 천장, 양쪽은 어두운 낮은 천장 |
| 회현 425 | [사진](https://commons.wikimedia.org/wiki/File:425_Hoehyeon_station_20240702_110833.jpg) | 가운데가 둥글게 솟은 천장 |
| 충무로 331 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-331-Chungmuro-station-platform-20181124-084930.jpg) | 뒷벽에서 휘어 오르는 천장 |
| 잠원 338 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-338-Jamwon-station-platform-20181125-101012.jpg) | 뒷벽에서 휘어 오르는 천장 |

[불광](https://commons.wikimedia.org/wiki/File:%EB%B6%88%EA%B4%91%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.JPG)과 [삼송](https://commons.wikimedia.org/wiki/File:Samsong_Station_Platform.JPG)에는 두 선로 사이의 회색 각기둥을 넣었다.

## 플라스틱 의자

서울교통공사 구간의 섬식 역에는 기둥을 둥글게 두른 단 위에 색깔 있는 플라스틱 의자가 놓여 있다. 색과 단의 재질은 `src/seoul/plastic-seats.json`에 있다.

| 구분 | 역 |
|---|---|
| 기둥을 두른 의자 | [구파발](https://commons.wikimedia.org/wiki/File:Gupabal_Station_platform_in_2018.jpg), [홍제](https://commons.wikimedia.org/wiki/File:Seoul-metro-324-Hongje-station-sign-20191022-135030.jpg), [독립문](https://commons.wikimedia.org/wiki/File:Seoul-metro-326-Dongnimmun-station-platform-20181123-170640.jpg), [동대입구](https://commons.wikimedia.org/wiki/File:Seoul-metro-332-Dongguk-university-station-platform-20181124-085626.jpg), [약수](https://commons.wikimedia.org/wiki/File:Seoul-metro-333-Yaksu-station-platform-20181125-083352.jpg), [금호](https://commons.wikimedia.org/wiki/File:Seoul-metro-334-Geumho-station-platform-20181125-091716.jpg), [명동](https://commons.wikimedia.org/wiki/File:Myeongdong_Station_001.jpg), [4호선 서울역](https://commons.wikimedia.org/wiki/File:Seoul-metro-426-Seoul-station-platform-20181122-172938.jpg) |
| 의자 없는 검은 원형 단 | [연신내](https://commons.wikimedia.org/wiki/File:Yeonsinnae_Station_%28Seoul_Subway_Line_3%29_20230408_001.jpg) |

미아사거리 기둥의 흰 타일 띠 두 줄과 대공원 기둥의 회색 석재 띠 네 줄도 같은 자료에 있다.

의자 색은 사진에서 읽었다. 어느 기둥에 의자가 있는지, 한 단에 몇 개인지, 단의 지름은 사진 추정이다. 독립문 기둥의 파랑·남색·빨강 띠와 홍제 기둥의 갈색 띠도 함께 넣었다.

남은 차이가 있다. 고속터미널의 사선 벽과 나선 무늬 기둥, 신사의 45도로 놓인 타일 줄눈, 삼각지 일부 구간의 흰 타일은 아직 없다. 남태령과 선바위 벽은 사진에서 안쪽으로 기울거나 휘지만 여기서는 곧은 벽이다. 경복궁 승강장 가운데의 팔각 의자도 없다.

## 섬식 역의 바닥 무늬

무늬가 뚜렷한 일곱 역은 승강장 바닥에 다른 색 돌을 넣었다. 자리는 승강장 끝에서 잰 거리로 적고 반대쪽 끝에 똑같이 뒤집어 놓는다. 폭은 옆에 놓인 바닥돌 수로, 선로 방향 간격은 사진 한두 장으로 추정했다.

| 역 | 무늬 |
|---|---|
| 홍제 324 | 기둥 줄 옆의 끊어진 검은 띠 |
| 독립문 326 | 기둥 사이에 놓인 검은 돌 고리 |
| 동대입구 332 | 갈색 기와 무늬. 기둥 아래에도 밝은 띠 |
| 약수 333 | 짙고 옅은 회색 바둑판 |
| 금호 334 | 통로를 가로지르는 짙은 줄 |
| 회현 425 | 짙은 회색 세로 띠 |
| 서울역 426 | 검은 세로 줄 |

경복궁에는 가운데에 기둥이 선 팔각 의자를 놓고, 바닥을 짙은 회색으로 바꿨다. 서울역 기둥은 가로로 긴 벽돌이지만 지금은 세로 타일로 그린다. 사진은 위의 의자 표와 같다.

## 선로변

3호선 백석~지축과 4호선 반월~상록수는 시가지 밖의 흙둑 위를 달린다. 운전실 영상을 5초마다 뽑아 같은 자리의 화면과 비교했다.

| 구간 | 영상에서 본 것 | 고친 것 | 구분 |
|---|---|---|---|
| 백석~지축, 반월~상록수의 땅 위 구간 | 자갈 도상 양쪽이 바로 풀 비탈로 이어짐. 난간벽은 다리에만 있음 | 흙둑 구간의 콘크리트 난간벽을 없애고 풀 비탈로 바꿈 | 사진 추정 |
| 원당 앞뒤 깎기 구간 | 밝은 베이지색 콘크리트 옹벽과 같은 색 갓돌 | 짙은 갈색 벽을 밝게 바꾸고 짧은 기둥을 없앰 | 색은 사진 추정, 높이는 지형 자료 |
| 대곡에서 화정 쪽으로 약 880 m | 청록색 판형 거더의 수도권제1순환고속도로가 선로 위를 비스듬히 넘고, 위가 벌어진 흰 둥근 기둥이 받침 | 도로를 선로 위로 올리고 거더와 기둥을 만듦. 한 방향 4차로 | 위치는 지도 자료, 거더 높이와 기둥 간격은 사진 추정 |

지도 자료만으로는 고속도로가 선로 아래로 지나가는 것으로 풀렸다. `src/scene/teal-overpass.ts`가 이 다리의 두 줄만 골라 위로 넘긴다. 기둥은 선로와 겹치는 자리를 피해 세운다.

자료: [3호선 운전실 영상](https://www.youtube.com/watch?v=yHWBW80aEOk) 1:36~1:51, 3:18~4:10, 7:33~8:06, 9:48~10:21.

## 색을 다루는 방법

지상역 지붕 밑면은 땅에서 올라오는 갈색 빛을 받아 붉어 보인다. `src/scene/stations/line-sheds.ts`는 지붕 색을 그 반대쪽으로 조금 옮겨 회색이 회색으로 보이게 한다.

관찰표의 천장색은 낮에 찍은 사진에서 그늘진 아랫면을 읽은 값이다. 그대로 칠하면 장면의 그늘이 한 번 더 겹쳐 사진보다 어두워진다. 이 지붕들은 골판을 2.6배, 골조를 1.5배로 밝힌 칠 색을 쓰고 가장 밝은 성분을 0.86에서 멈춘다. 배율은 사진과 화면을 나란히 놓고 맞춘 값이다.

바깥벽의 겉면은 승강장 판 옆면보다 4.5cm 밖에 둔다. 두 면이 겹쳐 밖에서 깜박이던 문제를 막는다.
