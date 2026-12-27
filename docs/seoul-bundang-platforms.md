# 수인분당선 지하 승강장

지하역 40곳은 [역별 값](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/bundang.ts)과 [공용 지하 승강장 모듈](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/fitout.ts)로 만든다. 문 위에서 천장으로 기울어지는 밝은 판, 판과 천장이 만나는 자리의 줄 조명, 문마다 놓인 짧은 노란 점자판, 문 위의 노란 줄은 노선 공통이다. 벽 쪽에는 점자 줄이 없고, 선릉~도곡, 복정, 태평~야탑, 서현, 수내, 미금은 문 앞으로 노란 줄이 이어진다. 태평, 야탑, 수내, 미금, 인하대에는 계단으로 꺾어 가는 줄도 있다. 꺾이는 자리는 계단에 가까운 문으로 정했다. 벽, 기둥, 바닥은 역마다 다르다.

| 역 | 사진에서 확인한 모습 | 근거 |
|---|---|---|
| 서울숲 | 회색 벽판, 노란 알약 모양 역명판 | [사진 1](https://commons.wikimedia.org/wiki/File:20260505_%EC%84%9C%EC%9A%B8%EC%88%B2%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:K211Seoulforest.jpg) |
| 압구정로데오 | 옅은 초록이 도는 흰 벽판, 벽 맨 위의 회색 환기 틈 한 줄(높이 0.36 m는 추정), 붉은 기가 도는 바닥 | [사진 1](https://commons.wikimedia.org/wiki/File:20260813_%EC%95%95%EA%B5%AC%EC%A0%95%EB%A1%9C%EB%8D%B0%EC%98%A4%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:K212Apgujeongrodeo.jpg) |
| 강남구청 | 점박이 화강석 벽과 같은 돌을 두른 굵은 원기둥, 검은 굽, 바닥의 짙은 가로 막대, 천장을 가로지르는 분홍빛 띠와 드문 네모 조명 | [사진 1](https://commons.wikimedia.org/wiki/File:20250709_%EC%88%98%EC%9D%B8%EB%B6%84%EB%8B%B9%EC%84%A0_%EA%B0%95%EB%82%A8%EA%B5%AC%EC%B2%AD%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:K213Gangnamguoffice.jpg) |
| 선정릉 | 점박이 화강석 벽, 역명판 뒤에서 천장 쪽으로 벌어지는 짙은 석재, 검정·황토·황토·검정 네모 한 줄, 가는 검은 줄, 떨어진 검정 네모 두 개가 1.2 m마다 되풀이되는 바닥, 천장을 가로지르는 분홍빛 띠 | [사진 1](https://commons.wikimedia.org/wiki/File:20260505_%EC%88%98%EC%9D%B8%EB%B6%84%EB%8B%B9%EC%84%A0_%EC%84%A0%EC%A0%95%EB%A6%89%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:20260505_%EC%88%98%EC%9D%B8%EB%B6%84%EB%8B%B9%EC%84%A0_%EC%84%A0%EC%A0%95%EB%A6%89%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg), [사진 3](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K214-Seonjeongneung-station-platform-20181124-103718.jpg), [사진 4](https://commons.wikimedia.org/wiki/File:20260505_%EC%88%98%EC%9D%B8%EB%B6%84%EB%8B%B9%EC%84%A0_%EC%84%A0%EC%A0%95%EB%A6%89%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) |
| 선릉 | 화강석 벽을 가로지르는 노란 띠와 초록 줄, 초록 원기둥, 길이 방향으로 놓인 짙은 판과 옅은 가로 줄 바닥 | [사진 1](https://commons.wikimedia.org/wiki/File:20260730_%EC%88%98%EC%9D%B8%EB%B6%84%EB%8B%B9%EC%84%A0_%EC%84%A0%EB%A6%89%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:Q20204_Seolleung_A01.JPG), [사진 3](https://commons.wikimedia.org/wiki/File:20250709_%EC%88%98%EC%9D%B8%EB%B6%84%EB%8B%B9%EC%84%A0_%EC%84%A0%EB%A6%89%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 한티 | 거친 회색 화강석 벽과 노란 띠, 빨간 네모 기둥, 흰색·회색·짙은 회색 판이 엇갈린 바닥 | [사진 1](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K216-Hanti-station-platform-20181121-153334.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K216-Hanti-station-platform-20181121-154500.jpg), [사진 3](https://m.blog.naver.com/simbumgi0723/221353275070) |
| 도곡 | 가운데 승강장, 주황 띠를 두른 지름 1.6 m쯤의 노란 원기둥과 그 밑 검은 네모 바닥, 길이 방향 조명과 천장을 가로지르는 노란 띠 | [사진 1](https://commons.wikimedia.org/wiki/File:Dogok_Station_4.JPG), [사진 2](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K217-Dogok-station-platform-20181123-144006.jpg) |
| 구룡 | 화강석 벽의 검은 세로줄과 노란 띠 | [사진 1](https://commons.wikimedia.org/wiki/File:Q491571_Guryong_A01.JPG) |
| 개포동 | 흰 벽판과 노란 띠 | [사진 1](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K219-Gaepo-dong-station-platform-20181124-114118.jpg) |
| 대모산입구 | 노란 띠 위는 흰 벽판, 아래는 베이지색 벽판, 등받이가 벽에 붙은 의자 | [사진 1](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K220-Daemosan-station-platform-20181124-121638.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:K220daemosan.jpg) |
| 수서 | 작은 크림색 타일과 옅은 보라부터 짙은 파랑까지 네 줄 띠, 벽 위 노란 띠, 아래가 파란 타일 원기둥, 사선 무늬 바닥, 길이 방향 조명 | [사진 1](https://commons.wikimedia.org/wiki/File:Q46157_Suseo_A01.JPG), [사진 2](https://commons.wikimedia.org/wiki/File:Korail-bundang-line-Suseo-station-platform.jpg) |
| 복정 | 가운데 승강장, 나무 의자를 두른 산호색 원기둥, 길이 방향 조명 | [사진 1](https://commons.wikimedia.org/wiki/File:20250713_%EC%88%98%EC%9D%B8%EB%B6%84%EB%8B%B9%EC%84%A0_%EB%B3%B5%EC%A0%95%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:20250713_%EC%88%98%EC%9D%B8%EB%B6%84%EB%8B%B9%EC%84%A0_%EB%B3%B5%EC%A0%95%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) |
| 가천대 | 밀짚색 타일 벽을 흰 타일 줄이 가로세로로 나눈다. 벽 위 노란 띠, 회색 판이 섞인 바닥 | [사진 1](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K223-Gachon-university-station-platform-20181124-152922.jpg), [벽](https://m.blog.naver.com/simbumgi0723/221235847601) |
| 태평 | 붉은 벽돌을 두 장씩 짝지어 비스듬히 엮고 사이마다 작은 회색 네모를 둔 벽, 벽 아래 밝은 석재, 선로 방향으로 반 칸씩 어긋난 두 톤 회색 긴 판 바닥. 계단 옆은 벽돌이 아니라 밝은 화강석이다 | [사진 1](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K224-Taepyeong-station-sign-20181124-151326.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K224-Taepyeong-station-platform-20181124-151432.jpg), [사진 3](https://commons.wikimedia.org/wiki/File:Q46180_Taepyeong_B03.jpg) |
| 모란 | 흰 벽판, 길이 방향 줄 조명. 2018년 사진의 파란 타일 벽 대신 2024년 9월 사진을 따랐다. 바닥에는 ㄷ자 화강석 테가 되풀이되며, 테의 간격과 폭은 사진에서 어림했다 | [사진 1](https://commons.wikimedia.org/wiki/File:20240902_%EC%88%98%EC%9D%B8%EB%B6%84%EB%8B%B9%EC%84%A0_%EB%AA%A8%EB%9E%80%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:20240902_%EC%88%98%EC%9D%B8%EB%B6%84%EB%8B%B9%EC%84%A0_%EB%AA%A8%EB%9E%80%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) |
| 야탑 | 짙은 벽돌 벽과 역명판을 감싸는 벽돌 아치, 벽 위 노란 띠, 벽을 따라 두 줄로 이어진 짙은 네모 무늬와 문 앞의 작은 네모밭, 크림색 타일을 붙인 계단 옆 | [사진 1](https://commons.wikimedia.org/wiki/File:Q46186_Yatap_A02.JPG), [사진 2](https://m.blog.naver.com/qkrtmdwns0x/222624449304) |
| 이매 | 밝은 회색 타일 위 크림색 세로 줄, 줄마다 위쪽에 짙은 갈색과 회갈색 토막, 흰 원기둥, 노란 띠 | [사진 1](https://commons.wikimedia.org/wiki/File:Q46188_Imae_A01.JPG), [사진 2](https://commons.wikimedia.org/wiki/File:K227_imae_01.jpg), [사진 3](https://m.blog.naver.com/jeon704/222157818073) |
| 서현 | 흰 판 천장과 길이 방향 조명 두 줄, 아래와 위에 갈색·황토색 띠를 두른 타일 원기둥 한 줄, 역명판 둘레의 갈색 계단 무늬 타일, 벽 위 노란 띠, 기둥 양옆과 벽 쪽을 잇는 회색 바닥 띠 | [사진 1](https://commons.wikimedia.org/wiki/File:Q46190_Seohyeon_A02.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:Q46190_Seohyeon_A01.jpg), [사진 3](https://commons.wikimedia.org/wiki/File:20240429_%EC%84%9C%ED%98%84%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg), [사진 4](https://m.blog.naver.com/qkrtmdwns0x/222624455347) |
| 수내 | 흰 세로 타일(10×20 cm)에 하늘색 가로 띠 두 줄, 벽 위 노란 띠, 장미색·갈색·크림색 세로 벽돌을 두른 굵은 원기둥 | [사진 1](https://commons.wikimedia.org/wiki/File:Q46201_Sunae_B01.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:Q46201_Sunae_B02.jpg), [사진 3](https://commons.wikimedia.org/wiki/File:20260707_%EC%88%98%EB%82%B4%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) |
| 정자 | 크림색 타일, 옅은 초록 줄, 벽 위 노란 띠, 가운데가 흰 검은 고리(3×3장) 네 개씩을 한 묶음으로 놓은 바닥, 같은 타일을 두른 네모 기둥, 천장을 가로지르는 살구색 띠 | [사진 1](https://commons.wikimedia.org/wiki/File:Q31038_Jeongja_C02.jpg) |
| 미금 | 크림색 타일의 옅은 초록 무늬, 벽 위 노란 띠, 벽 아래 초록 물결 타일, 길이 방향 조명, 천장을 가로지르는 띠 | [사진 1](https://commons.wikimedia.org/wiki/File:K231_Migeum_02.jpg) |
| 오리 | 두 승강장, 연두 띠를 두른 연보라 타일 기둥, 기둥 위아래 연두 띠, 문 쪽 조명 옆 황토색 천장 띠, 바깥 선로 너머의 연두 타일 벽과 하늘색 아랫단 | [사진 1](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=4069), [사진 2](https://commons.wikimedia.org/wiki/File:20250713_%EC%98%A4%EB%A6%AC%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 보정 | 흰 벽판 아래 회색 판, 계단 둘레만 황토색 판, 밝은 줄눈 | [사진 1](https://commons.wikimedia.org/wiki/File:K234_bojeong_04.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:Q46203_Bojeong_A01.JPG) |
| 구성 | 회색 화강석 벽, 아래가 짙은 회색인 흰 원기둥, 계단 옆은 황토색 원기둥과 크림색 벽 | [사진 1](https://commons.wikimedia.org/wiki/File:K235_guseong_03.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:Q46207_Guseong_A01.JPG) |
| 신갈 | 밝은 벽판 아래 회갈색 판, 밝은 줄눈, 윤이 나는 회색 바닥 | [사진 1](https://m.blog.naver.com/qkrtmdwns0x/222698204219), [사진 2](https://commons.wikimedia.org/wiki/File:K236_singal_03.jpg) |
| 기흥 | 두 승강장, 아래 1.1 m가 회녹색인 흰 원기둥, 벽 아래 올리브색 판 | [사진 1](https://commons.wikimedia.org/wiki/File:K237_gihung_05.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:%EA%B8%B0%ED%9D%A5%EC%97%AD_%282%29.jpg) |
| 상갈 | 검은 굽을 두른 굵은 흰 원기둥, 흰 벽판 아래 회색 판, 기둥 뒤의 드문 네모 조명 | [사진 1](https://m.blog.naver.com/valiant_story/20200419426), [사진 2](https://m.blog.naver.com/valiant_story/20200419426), [사진 3](https://commons.wikimedia.org/wiki/File:Q218337_Sanggal_A01.JPG) |
| 청명 | 굵은 흰 원기둥, 옅은 녹백색 벽판 아래 짙은 녹회색 판, 기둥 뒤의 드문 네모 조명 | [사진 1](https://commons.wikimedia.org/wiki/File:K239_Cheongmyeong02.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:K239Cheongmyeong.jpg) |
| 영통 | 굵은 흰 원기둥과 벽 아래 회색 판, 기둥 뒤의 드문 네모 조명 | [사진 1](https://m.blog.naver.com/urban_ist/140174551356) |
| 망포 | 두 승강장, 굵은 흰 원기둥. 계단 둘레의 벽과 기둥은 하늘색, 드문 네모 조명 | [사진 1](https://commons.wikimedia.org/wiki/File:K241_Mangpo_Platform_for_Wangsimni.JPG) |
| 매탄권선 | 흰 벽판 아래 청회색 판 | [사진 1](https://commons.wikimedia.org/wiki/File:Maetangwonseon_Station_20131130_084752.jpg) |
| 수원시청 | 흰 원기둥과 청회색 아랫벽 | [사진 1](https://commons.wikimedia.org/wiki/File:Q702299_Suwon_City_Hall_A02.JPG), [사진 2](https://commons.wikimedia.org/wiki/File:Q702299_Suwon_City_Hall_A01.JPG) |
| 매교 | 흰 원기둥과 청회색 아랫벽 | [사진 1](https://commons.wikimedia.org/wiki/File:Maegyo_Station_20131130_081025.jpg) |
| 수원 | 옅은 분홍빛 벽판 아래 회색 판, 굵은 원기둥 | [사진 1](https://commons.wikimedia.org/wiki/File:20260707_%EC%88%98%EC%9D%B8%EB%B6%84%EB%8B%B9%EC%84%A0_%EC%88%98%EC%9B%90%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K245-Suwon-station-platform-20181127-112558.jpg), [사진 3](https://commons.wikimedia.org/wiki/File:Q54306_Suwon_A01.JPG) |
| 고색 | 섬식 승강장 두 개, 네모 판 조명. 굵은 청회색 원기둥과 흰 원기둥이 번갈아 서고 사이에 나무 의자가 놓인다. 번갈아 서는 차례는 사진 한 장의 추정이다 | [사진 1](https://m.blog.naver.com/ianhan/222918097847), [사진 2](https://m.blog.naver.com/ianhan/222918097847) |
| 오목천 | 네모 판 조명, 벽 아래 0.8 m쯤 회색 판, 역명판 뒤로 짧은 회색 띠(길이는 추정) | [사진 1](https://commons.wikimedia.org/wiki/File:20200917_%EC%98%A4%EB%AA%A9%EC%B2%9C%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 인하대 | 흰 원기둥, 네모난 세로 역명판, 안전문 앞의 짙은 석재 띠와 바닥을 가로지르는 가는 짙은 줄 | [사진 1](https://commons.wikimedia.org/wiki/File:Q1593043_Inha_University_A02.jpg) |
| 숭의 | 벽 한 칸에서 천장으로 휘어 오르는 회색 돌 틀 네 줄, 네모 조명이 두 줄로 놓인 천장, 벽 아래 화강석, 안전문 앞의 짙은 석재 띠와 바닥을 가로지르는 가는 짙은 줄 | [사진 1](https://commons.wikimedia.org/wiki/File:Q16095154_Sungui_A01.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:Q16095154_Sungui_Station_A01.jpeg) |
| 신포 | 숭의와 같은 돌 틀 네 줄과 그 사이의 푸른 유리, 옅은 벽판과 네모 조명, 네모난 세로 역명판, 안전문 앞의 짙은 석재 띠와 바닥을 가로지르는 가는 짙은 줄 | [사진 1](https://commons.wikimedia.org/wiki/File:Sinpo_station%2C_Platform_1.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:Q18815348_Sinpo_Station_A01.jpeg) |
| 인천 | 굵은 분홍빛 원기둥, 섬식 승강장 가운데 양쪽에 선 회색 벽돌 벽과 붉은 벽돌 아치, 안전문 앞의 짙은 석재 띠와 바닥을 가로지르는 가는 짙은 줄 | [사진 1](https://commons.wikimedia.org/wiki/File:20260708_%EC%88%98%EC%9D%B8%EB%B6%84%EB%8B%B9%EC%84%A0_%EC%9D%B8%EC%B2%9C%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [사진 2](https://commons.wikimedia.org/wiki/File:Q497898_Incheon_B05.jpg), [사진 3](https://m.blog.naver.com/digmon2001/220645849211) |

역명판은 노란 테를 두른 흰 알약 모양이고 양옆 날개에 이웃역을 적는다. 모양과 글자 자리는 서울숲, 압구정로데오, 매탄권선 사진을 따랐다. 수서, 복정, 오리, 고색처럼 다른 형식의 판도 함께 쓰는 역이 있으나 승강장 벽에는 같은 형식을 둔다. 괄호 안의 병기 역명은 적지 않았다. 수서, 가천대, 야탑, 서현, 정자, 미금의 벽 판에는 날개가 없다. 도곡, 복정, 오리, 망포의 승강장 가운데 기둥에는 위에 역 번호와 이름, 아래 두 칸에 이웃역을 적은 세로 판을 양쪽에 붙였다. 도곡과 망포는 노란 판, 복정과 오리는 노란 테의 흰 판이다. 판은 기둥을 따라 휘어 있고, 복정 사진의 기둥 굵기에 견주어 높이를 1.7 m까지로 잡았다. 복정 기둥에는 나무 의자가 둥글게 붙어 있다. 오목천 벽과 고색 계단 옆벽에는 노란 테를 두른 흰 세로 판, 인하대~신포 벽에는 주황 테를 두른 흰 세로 판이 있다. 인하대~신포의 노란 판 사진은 2020년 전의 옛 역 번호가 적힌 것이라 쓰지 않았고, 새 번호가 적힌 [숭의 답사 사진](https://m.blog.naver.com/qkrtmdwns0x/222700252647)을 따랐다. 판의 화살표는 그 앞 선로의 열차가 가는 쪽을 가리킨다. 고색 판이 붙은 정확한 자리는 사진에 드러나지 않아 계단 옆벽 가운데로 정했다. 계단 둘레 벽은 상갈·청명·매탄권선이 연두, 매교가 주황, 수원이 분홍이다. 상갈과 청명은 대합실 쪽 계단 사진만 보고 승강장도 같다고 추정했다. 서현을 뺀 앞의 타일 벽 역들과 수내는 벽 위 노란 띠에 앞뒤 역 이름과 화살표가 적혀 있어, 역명판 위 3.6 m 구간에 같은 배열로 넣었다. 수내 사진에서 역명판 폭 3.6 m를 자로 삼아 판 중심 높이 1.88 m와 노란 띠 중심 2.98 m를 구했고, 한티와 매탄권선 사진의 비율도 이와 비슷하다.

문 위 역명 줄은 회백색 판에 노란 번호, 역명, 이웃역, 화살표를 적는다. 모든 지하역에 같은 형식을 쓴다.

벽을 따라 역명판이 16 m마다 있고 그 아래에 나무 의자를 두 개씩 놓는다. 개포동, 대모산입구, 이매, 한티는 등받이를 벽에 붙였다. 역명판 사이에는 종이 넉 장을 넣은 안내 게시판과 음료 자판기 두 대, 보관함을 번갈아 둔다. 의자와 역명판이 함께 놓인 모습은 대모산입구, 이매, 모란, 수원시청 사진에서, 자판기와 보관함은 [태평 사진](https://m.blog.naver.com/qkrtmdwns0x/222624442836)에서, 게시판은 [매교 사진](https://m.blog.naver.com/qkrtmdwns0x/222788349705)에서 확인했다.

## 승강장 둘에 선로 넷인 역

오리, 죽전, 기흥, 망포, 고색, 야목, 안산, 신길온천, 오이도, 월곶, 인천논현, 남동인더스파크, 송도에는 섬식 승강장 두 개가 있다. 열차는 가운데 두 선로에 서고, 바깥쪽 두 선로는 대피선이다. OpenStreetMap 노선 경로에서 상행과 하행의 간격이 3~8 m로 재어진다. 바깥 선로를 쓴다면 28 m쯤 되어야 한다. 죽전, 월곶, 인천논현, 남동인더스파크의 스크린도어 설치 전 사진에도 본선 두 가닥이 두 승강장 사이로 지나간다. 송도는 3번 쪽에만 안전문이 있고 4번 쪽은 난간뿐이라 바깥 두 면을 난간으로 만들었다. 1번 쪽은 4번과 같다고 본 추정이다.

한대앞은 두 방향의 간격이 27 m로, 승강장 두 개를 사이에 둔 바깥 선로가 맞다. 왕십리는 14 m로, 승강장 하나를 양쪽에서 쓴다. 3번과 4번이 한 승강장의 양면인 사진과 같다. 그 옆 경의중앙선 승강장과 두 선로는 OpenStreetMap 노선 경로의 간격 5.8 m와 18.4 m에 맞춰 [따로 세웠다](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/deck-hall.ts). 안전문과 기둥만 단순하게 만들었고 계단은 없다. 한 지도에서는 두 노선이 저마다의 승강장과 대합실을 짓는다. 두 계단이 서로 반대쪽으로 올라가므로 대합실도 둘이고, 경의중앙선의 역사 층이 수인분당선 대합실 자리를 비워 둔다. 방의 크기는 추정이다.

## 추정하거나 줄인 것

- 상대식 지하 승강장 두 선로 사이에는 콘크리트 기둥이 줄지어 있다. 선릉, 수서, 태평, 모란, 이매, 수내, 정자, 미금, 오리 사진에서 네모 기둥과 네 칸 남짓마다 붙은 둥근 역명판을 확인했다. 수원은 유리문 너머로 둥근 기둥이 보인다. 한티, 구룡, 개포동, 대모산입구, 가천대, 야탑, 서현의 네모 기둥과 상갈~매교의 둥근 기둥은 이웃 역에 맞춘 추정이라 역명판을 붙이지 않았다. 서울숲~선정릉, 보정, 구성, 신갈, 오목천, 인하대, 숭의, 신포는 확인할 사진이 없어 기둥을 넣지 않았다.
- 복정은 8호선 승강장이 위, 수인분당선 승강장이 아래에 있고 계단이나 에스컬레이터 하나로 갈아탄다. 공용 깊이 17 m로는 두 노선이 겹쳐서 수인분당선을 23 m로 두었다. 층 차례는 공개된 역 설명을 따랐고 깊이 m는 추정이다.
- 기둥 길이 1.15 m와 간격 3.4 m는 사진에서 어림했다. 폭은 양쪽 차체에서 0.25 m씩 떨어지도록 정했다. 역명판 아래 화살표는 보는 사람의 왼쪽 역을 가리킨다. 정자와 미금 사진이 모두 그렇다.
- 천장 높이 3.24 m와 벽판, 기둥 크기는 안전문과 견주어 잡았다. 기둥 간격과 계단 자리는 공통값이다.
- 역명판, 의자, 자판기, 게시판의 간격은 공통값이다. 실제 자리와 개수는 역마다 다르다. 게시물 내용은 색 네모로만 나타냈다.
- 윤 나는 바닥의 짙은 토막은 바닥과 같은 돌 재질로 그린다. 전에는 갈색이 짙은 화강석 그림 위에 색을 얹어 회색과 베이지 토막이 검게 보였다.
- 한티, 수서, 선정릉 바닥 무늬의 치수와 되풀이 간격은 사진에서 어림했다. 한티는 여덟 장마다 지나는 짙은 가로줄과 그 사이의 ㄷ자 짙은 테두리, 분홍 돌이 섞인 가운데 판으로 만들었다. 승강장 폭에 맞춰 돌 한 장을 0.6 m보다 작게 줄였다.
- 인천 바닥의 짙은 가로줄은 문 쪽에서 두 장 길이로 끊는다. 옆벽 앞을 따라가는 짙은 줄은 아직 없다.
- 야탑 벽돌은 가로로 쌓은 무늬로 줄였다. 벽돌 아치는 사진에 역명판 위의 한 곳만 보여 모든 역명판에 같은 크기로 되풀이했다.
- 수서 기둥의 간격과 굵기, 야탑 문 앞 네모밭의 간격은 추정이다.
- 벽 위 노란 띠의 글자는 역명판 바로 위에만 있다. 실제 띠에는 다른 자리에도 되풀이되며, 수서의 환승 안내와 병기 역명은 넣지 않았다. 띠의 높이와 폭은 사진에서 어림한 값이다.
- 수내에는 기둥과 같은 세로 벽돌을 붙인 벽도 있다. 자리를 사진으로 정하지 못해 긴 옆벽은 모두 흰 타일로 두었다.
- 정자의 타일 그림은 색 띠로만 나타냈다. 수서의 파란 띠는 역명판 오른쪽에서 끊기고 사분원 두 줄로 내려와 한 단 낮은 띠로 이어진다. 사분원의 반지름과 역명판마다 되풀이한 것은 추정이다.
- 미금, 구성, 신갈, 상갈, 매탄권선, 매교, 고색, 인하대는 계단 앞 천장에 유리 연기막을 매달았다. 깊이 0.58 m와 계단에서 2.3 m 떨어진 자리는 추정이다.
- 천장을 가로지르는 색 띠는 사진에 한두 줄만 보인다. 기둥마다(기둥이 없으면 9.6 m마다) 놓은 것과 폭은 추정이다. 미금 물결 한 마디 1.4 m, 오리 바깥벽의 단 높이도 사진에서 어림했다.
- 선릉, 한티, 구룡, 개포동, 대모산입구의 벽 역명판은 노란 띠 위에 흰 알약 판을 얹은 모양이다. 이웃 역 이름과 화살표는 판의 날개가 아니라 띠에 바로 적는다. 다섯 역 모두 벽 사진에서 확인했다. 판 길이 2.3 m와 글자 간격은 벽 돌판 너비와 견준 추정이다. 한티는 판 양 끝 아래로 검은 세로 줄이 걸레받이까지 내려온다. 구룡의 폭 0.3 m 검은 돌 띠는 역명판 가운데 뒤를 지나며, 판과 노란 띠 위아래로만 보인다. 띠 간격 8 m는 사진의 돌판 여덟 장쯤에 맞춘 추정이다.
- 선릉은 2026년 7월 사진에서 천장판이 뜯겨 있다. 공사 중 모습으로 보고 2025년 사진의 천장판을 따랐다. 공사가 끝난 뒤의 모습은 확인하지 못했다.
- 서현의 마감판이 없는 천장은 [공사 중 사진](https://commons.wikimedia.org/wiki/File:%EC%84%9C%ED%98%84%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg)이라 따르지 않았다.
- 서현 벽의 계단 무늬는 사진 세 장에서 본 두 모양을 16 m마다 번갈아 놓았다. 갈색 덩어리의 오른쪽 절반과 되풀이 순서, 바닥 띠의 폭 0.42 m와 가로 띠 간격 4 m는 추정이다.
- 인천 승강장의 아치는 가운데 23 m에 양쪽 여섯 칸씩 세웠다. 아치 폭 1.9 m와 칸 수는 사진에서 어림했고, 기둥에 붙은 돋을새김 판의 무늬는 가로줄로 줄였다. 인천과 신포 통로의 아치와 벽돌 장식은 아직 없다.
- 숭의와 신포의 돌 틀은 벽에서 0.55 m, 천장에서 2.1 m 나온다. 천장 높이를 3.24 m로 놓고 신포 사진에서 비례로 잰 값이다. 한 줄 폭 0.4 m, 간격 1.2 m, 계단에서 떨어진 거리는 추정이며, 양쪽 승강장에 같은 모양으로 두었다.

## 서울 지하역 대합실의 시설 (앱)

[`bundang_sites.rs`](../native/metal/src/port/scene/stations/bundang_sites.rs)가 맡는다. 재료와 색은 사진에서 보았고 크기와 자리는 추정이다. 그림의 도안은 새로 그렸다.

| 역 | 넣은 것 | 사진 |
|---|---|---|
| 서울숲 | 짙은 세로 돌, 물결 타일 그림 | 37160, 46034 |
| 압구정로데오 | 베이지 돌 두 줄과 짙은 토막 | 40076, 32755 |
| 한티 | 검은 천장의 금속 잎과 색유리 | 23451, 23452 |
| 도곡 | 선로 너머의 회색 판과 노란 띠. 안전문을 달기 전 사진이 주된 근거 | 25667, 32746 |
| 구룡 | 섞인 베이지 타일, 화살표 띠, 팔각 의자, 바닷가 그림 | 40044, 35363, 33985 |
| 개포동 | 골 진 벽의 줄눈, 돌단과 그릇 | 40042, 34503 |
| 대모산입구 | 벽 아래 대리석, 산 그림, 나무 의자, 출구 계단의 흰 타일 | 40031, 25724, 40027, 32727 |

수서의 대합실은 견줄 사진이 없었다. 강남구청의 곡선 천장과 선릉의 산 사진 벽은 넣지 않았다.
