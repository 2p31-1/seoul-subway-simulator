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

## 색을 다루는 방법

관찰표의 천장색은 낮에 찍은 사진에서 그늘진 아랫면을 읽은 값이다. 그대로 칠하면 장면의 그늘이 한 번 더 겹쳐 사진보다 어두워진다. 이 지붕들은 골판을 2.6배, 골조를 1.5배로 밝힌 칠 색을 쓰고 가장 밝은 성분을 0.86에서 멈춘다. 배율은 사진과 화면을 나란히 놓고 맞춘 값이다.

바깥벽의 겉면은 승강장 판 옆면보다 4.5cm 밖에 둔다. 두 면이 겹쳐 밖에서 깜박이던 문제를 막는다.
