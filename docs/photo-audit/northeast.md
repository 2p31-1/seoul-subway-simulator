# 경의중앙·경춘 실사 대조 — 2422d8c 및 6b6dd1e 승강장 보완

## 교량부터 고칠 곳

1. **운길산 → 양수: 현역 복선에서만 녹색 트러스를 제거한다.** [프림커피 사진 묶음](https://m.blog.naver.com/bl85219/222268269896)(2021-06-10 게시, 파일명 2021-02-26)에서 `093927`은 수면 쪽에서 본 두 교량이다. 가까운 구교는 세로 보강판이 있는 강재 거더와 짧은 간격의 교각, 뒤쪽 신교는 교각 쪽으로 하연이 내려가는 콘크리트 거더와 전차선 문형주다. `100933`의 목재 바닥·백색 구획선·난간, `101226`의 녹슨 문형 트러스와 상부 X 가새는 **자전거길**이다. 옆 현역선에는 이 골조가 없다.
   - [웹 운길산 +576 m](../images/seoul/ungilsan.jpg)는 선로 위가 열려 있다. 우측은 교행 차량에 가려 구교 판정 불가. Metal 동일 위치는 복선 양옆과 머리 위로 녹색 사재·횡보가 연속되고 우측에 갈색 구교가 또 있다. `drone +770 --yaw 75`로 갈색 3연과 녹색 연속 골조를 동시에 확인했다. 양수 역방향 `drone +900`에서는 물과 땅 경계도 직각으로 꺾인다.
   - 이후 Metal은 [현역 복선](../../native/metal/src/scenery/yangsu.rs#L39)과 [구교](../../native/metal/src/scenery/yangsu.rs#L130)를 분리했다. [수정 후 화면](../images/seoul/metal/yangsu.jpg)에서 복선 위가 열려 있다. [웹](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/jungang.ts#L12)은 구교 단경간을 서쪽 6·동쪽 6, 당시 Metal은 7·5로 배분했다. 사진으로 양안 전체 경간을 세지 못했으므로 어느 쪽도 확정값으로 쓰지 않는다. 팔당 → 운길산 서쪽 고가도 별도 실사 미대조.
2. **가평 → 굴봉산: 중앙 아치 구간을 특정한다.** [2018-05-19 북향](https://commons.wikimedia.org/wiki/File:Gapyeong_Railway_Bridge_May_19,_2018_sunset_19_36PM_Northward_Gapyeong-eup_(48669552487).jpg)과 [2019-10-15 남향](https://commons.wikimedia.org/wiki/File:Gapyeong_Railway_Bridge_October_15,_2019_Southward_Gyeonggi-do_Gangwon-do_(48902273341).jpg)에서 청록색 아치·수직재가 한 구간에 집중되고 양옆은 낮은 직선 상판이다. [웹 가평 +1670 m](../images/seoul/gapyeong.jpg)와 Metal 동일 지점은 모두 개방형이고 웹은 양측 개별 전차선주, Metal은 문형주다. 이 한 컷만으로 아치 누락을 판정하지 않았다. [웹 교량 반복부](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/seoul-bridges.ts#L200-L228)는 동작만 아치를 생성하고 [Metal](../../native/metal/src/scenery.rs#L1624)은 `Kf` 전용 아치가 없다. 두 계통 `Kf/KfG` 공통으로 아치 위치·길이를 측량해 반영할 대상이다. [웹 횡단 유지 범위](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/seoul/network.ts#L90-L94) 자체를 아치 길이로 쓰지 않는다.

## 읽는 법

[정차 목록](../../native/assets/data/seoul.json) 기준 `Kc` 53, `KcS` 22, `KcN` 3, `KcD` 2, `Kf` 24, `KfG` 22. 경의중앙 58역과 경춘 25역을 **83행**으로 나눴다. 기존 78행에서 합쳤던 청량리~망우는 노선별로 기록한다. 가좌와 상봉은 다른 승강장도 따로 보았다. 같은 역의 다른 계통·반대 방향까지 확인했다는 뜻은 아니다.

```sh
~/Applications/SeoulMetal.app/Contents/MacOS/seoul-metal --route Kc --station 운길산 --offset 576 --view front --time 12:00 --hide-hud --capture "$TMPDIR/ungilsan.png"
```

교량은 [저장된 웹 프리셋](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/scripts/seoul/readme-web.mjs#L48-L52), 아래 **웹** 비교가 없는 행은 기존 `2422d8c` Metal `front` 또는 `platform` 기록이다.

**2026-12-16 보완**: `6b6dd1e` 작업 트리의 웹과 `~/Applications/SeoulMetal.app` 설치본(1.1.0, 번들에 커밋 표기 없음)을 재빌드 없이 실행했다. Metal은 위 명령에서 해당 계통·역과 `--view platform --offset 0`을 사용했다. 웹은 [캡처 절차](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/scripts/seoul/readme-web.mjs#L73-L133)로 주간·맑음·정차 상태에서 브라우저 탭의 카메라만 옮겼다. `course.place` 기준 정차점 35 m 뒤, 출입문 쪽 2.85 m, 높이 2.8 m에서 24 m 앞을 봤다. 정방향 기준이나 지평·임진강·도라산 웹은 종점이라 역방향이다. 좌우 대신 처마 단면·홈 바깥 경계·표지를 비교했다.

링크는 Commons 파일 설명 또는 사진이 실린 글이다. 날짜는 사진 설명·답사일 기준이며 **게시**는 촬영일 미확정, **파일명**은 파일에 적힌 날짜다. 현행은 구선·이설 전이 아닌 전철 시설을 뜻하며 촬영 뒤 개수나 현재 운행을 보증하지 않는다. 옛 사진의 안전문 부재나 화면 밖 시설은 누락으로 판정하지 않는다.

### 문산~가좌 (`Kc`로 대조, `KcS` 공용, 문산은 `KcN`도 정차)

| 역 | 실사·시점 | 사진에서 확인 → Metal 비교·수정 후보 |
|---|---|---|
| K335 문산 | [2012](https://commons.wikimedia.org/wiki/File:K335_Munsan_Platform_1.JPG) | 녹색 둥근 지붕과 양쪽 원주열 → 넓지만 평평한 보와 각주로 바뀐다. |
| K334 파주 | [2018](https://commons.wikimedia.org/wiki/File:Paju-pf.jpg) | 3·4번 양쪽 안내판과 기둥 위 갈라지는 받침 → 수평 보, 작은 단일 표지. |
| K333 월롱 | [2025-04-07](https://commons.wikimedia.org/wiki/File:월롱역_승강장.png) | 안전문 반대편은 낮은 철망 너머 선로가 보이고 원주 옆에 전광판이 걸린다. Metal은 넓은 홈에 각주, 웹은 반대편도 유리문으로 이어져 철망과 구별되지 않는다. |
| K331 금촌 | [2014](https://commons.wikimedia.org/wiki/File:Q59875_Geumchon_A02-b.jpg) | 선로 위로 이어지는 반투명 아치와 바깥 곡면 벽 → 불투명 평지붕, 옆이 열림. 지붕 단면 우선. |
| K330 금릉 | [2018-01-02 게시](https://m.blog.naver.com/qkrtmdwns0x/221176102024) | 안전문 상단과 처마 사이로 건너편 상부 구조가 보인다. Metal은 청록 벽 쪽으로 홈이 닫히고 웹은 바깥 난간이 보인다. 실사는 문 쪽 근접 컷이라 외측 벽 유무는 보류. |
| K329 운정 | [2018](https://commons.wikimedia.org/wiki/File:Unjeong-pf.jpg) | 홈 중앙 상행 에스컬레이터 한 쌍과 유리 연결부 → 캡처는 열린 바닥과 반복 기둥. 동선 위치 확인 필요. |
| K328 야당 | [2015](https://commons.wikimedia.org/wiki/File:Yadang_Station_(1).JPG) | 야간, 외측 난간 너머가 트임 → 불투명 청록 벽으로 고정. |
| K327 탄현 | [2015-01-17 게시](https://m.blog.naver.com/stculture09/220243515731) | 문산 방향판 위 청록 채광판과 철골, 원주열. Metal은 어두운 평처마, 웹도 불투명한 지붕과 각주로 채광색이 다르다. 반대 방향·안전문 설치 전. |
| K326 일산 | [2023](https://commons.wikimedia.org/wiki/File:20231003_일산역_승강장.jpg) | 원기둥 옆 큰 전광판, 처마 밑 골판 → 각주·작은 검정 표지와 매끈한 처마. |
| K325 풍산 | [2026-07-04](https://commons.wikimedia.org/wiki/File:20260704_풍산역_승강장.jpg) | 흰 곡선 보 아래 유리 승강기와 외측 가림판, 문 위 채광부가 한 컷에 보인다. Metal은 평처마와 청록 벽, 웹은 직선 보와 열린 난간. 승강기 위치는 미확정. |
| K324 백마 | [2026](https://commons.wikimedia.org/wiki/File:20260704_백마역_승강장.jpg) | 양쪽 안전문 사이 넓은 홈, 중앙 격자 천장과 굵은 기둥 → 넓이는 읽히나 가는 각주와 단순 보. |
| K323 곡산 | [2026](https://commons.wikimedia.org/wiki/File:20260704_곡산역_승강장.jpg) | 중앙에서 양쪽으로 벌어지는 지붕, 나무가 보이는 난간 → 평지붕과 막힌 벽. |
| K322 대곡 | [2026](https://commons.wikimedia.org/wiki/File:20260703_경의중앙선,_서해선_대곡역_승강장.jpg) | 원주 두 줄 사이 둥근 천장, 홈 양측 다른 경계 → 일자 보와 사각 기둥. |
| K321 능곡 | [2021](https://commons.wikimedia.org/wiki/File:20210413_능곡역_승강장.jpg) | 곡선 채광판과 2번 방향판 → 평평한 어두운 처마. 서해선 개통 전 사진이라 배선 판단 제외. |
| K320 행신 | [2017](https://commons.wikimedia.org/wiki/File:행신역_경의중앙선_승강장_2.jpg) | 안전문 공사 중, 계단 하부 경사벽과 벤치 → 시야가 열린 반복 홈. 계단부 별도 확인. |
| K319 강매 | [2026](https://commons.wikimedia.org/wiki/File:20260704_강매역_승강장.jpg) | 4·3번 사이 노출 철골 삼각 보와 중앙 벤치 → 직선 보, 안내판 축소. |
| K318 한국항공대 | [2026](https://commons.wikimedia.org/wiki/File:20260703_한국항공대역_승강장.jpg) | 안전문 상부 사선 무늬·곡면 지붕 받침 → 평처마와 일정한 수직 프레임. |
| K317 수색 | [2023](https://commons.wikimedia.org/wiki/File:수색역_풍경.jpg) | 고시점에서 다수의 병렬 선로·주변 고층군 확인. 홈 시점으로 야드 폭 미대조. |
| K316 디지털미디어시티 | [2017](https://commons.wikimedia.org/wiki/File:디지털미디어시티역_경의중앙선_승강장.jpg) | 안전문 위 양방향 역명판이 처마에서 내려옴 → 작은 검정 안내판 위주. |
| K315 가좌 | [2019 지하](https://commons.wikimedia.org/wiki/File:Korail-K315-Gajwa-station-platform-3-20191021-104216.jpg) · [지상](https://commons.wikimedia.org/wiki/File:Korail-K315-Gajwa-station-platform-1-2-20191021-105516.jpg) | `Kc` 지하 3번은 벽면 역명판·벤치 대신 긴 띠와 각주열. `KcS` 지상 홈은 별도 확인, 지하와 같은 천장으로 통합하면 안 된다. |

### `Kc` 홍대입구~지평

청량리~망우는 이 표에서는 `Kc`, 아래 경춘 표에서는 `Kf`와 상봉·망우의 `KfG`를 따로 비교했다.

| 역 | 실사·시점 | 사진에서 확인 → Metal 비교·수정 후보 |
|---|---|---|
| K314 홍대입구 | [2026](https://commons.wikimedia.org/wiki/File:20260429_경의중앙선_홍대입구역_승강장.jpg) | 안전문 위 연속 조명과 기둥 마감 → 어두운 천장과 각주열, 띠 조명 대비 차이. |
| K313 서강대 | [2014](https://commons.wikimedia.org/wiki/File:Sogang_University_Station_20140317_105350.jpg) | 실내 승강장과 연속 안전문 → 실내 조건은 일치, 안내판과 천장 구획이 단순함. |
| K312 공덕 | [2013](https://commons.wikimedia.org/wiki/File:Q54272_Gongdeok_A03.JPG) | 실내 홈 참고. 환승 노선 식별이 어려워 세부 미대조. |
| K311 효창공원앞 | [2016](https://commons.wikimedia.org/wiki/File:Q487828_Hyochang_Park_B02.jpg) | 실내 조명과 유리 안전문 → 같은 실내지만 공통 기둥과 일자 조명으로 표현. |
| K110 용산 | [2009](https://commons.wikimedia.org/wiki/File:용산역_평면환승.jpg) | 양쪽 열차 평면환승 장면. Metal의 넓은 홈과 비교하되 현재 승차선 배치 미대조. |
| K111 이촌 | [2013](https://commons.wikimedia.org/wiki/File:Q58957_Ichon_A04.JPG) | 경의중앙 지상 처마와 안전문 → 지상 조건 일치, 표지·기둥 마감 단순화. |
| K112 서빙고 | [2024 1번](https://commons.wikimedia.org/wiki/File:202403_Platform_1_of_Seobinggo_Station.jpg) | 녹색 지붕 보·청색 띠 원주, 난간 너머 선로 → 각주와 높은 막힌 벽. 측면 시야 우선. |
| K113 한남 | [2008](https://commons.wikimedia.org/wiki/File:Korail_JungAng_line_K113_Hannam_station_platform.jpg) | 녹색 철골과 맞은편 독립 처마 → 회색 각주·일자 처마. 안전문 설치 전. |
| K114 옥수 | [2022](https://commons.wikimedia.org/wiki/File:Oksu_Station_(Gyeongui_Jungang_Line)_20220430_002.jpg) | 넓은 철골 격자 지붕과 유리 벽체 → 하늘이 열린 좁은 평처마. 3호선이 아닌 중앙선 홈을 수정할 것. |
| K115 응봉 | [2019-10-23 청량리 방면](https://commons.wikimedia.org/wiki/File:Korail-K115-Eungbong-station-platform-20191023-100414.jpg) | 파란 경사 철골과 지붕의 투명 띠, 바깥 유리벽 옆 벤치. Metal은 수평 보와 청록 벽, 웹은 파란 사재와 투명 벽을 재현하나 천장 채광 폭은 더 좁아 보인다. |
| K116 왕십리 | [2026](https://commons.wikimedia.org/wiki/File:20260719_경의중앙선_왕십리역_승강장.jpg) | 1·2번 사이 벤치와 양옆 큰 파란 방향판, 중앙 흰 보 → 넓은 홈은 유사, 동일한 작은 검정 안내판으로 반복. |
| K117 청량리 | [2014](https://commons.wikimedia.org/wiki/File:Q20417_Cheongnyangni_B02.JPG) | 중앙 밝은 천장과 두꺼운 원주, 계단 진입부 → 균일한 어두운 천장과 가는 각주열. |
| K118 회기 | [2026](https://commons.wikimedia.org/wiki/File:20260801_경의중앙선_회기역_승강장.jpg) | 녹색 둥근 철골 처마 양옆으로 채광 → 넓고 어두운 평지붕으로 덮임. |
| K119 중랑 | [2024](https://commons.wikimedia.org/wiki/File:20240825_중랑역_승강장.jpg) | 지붕의 긴 채광판과 계단 방향판 → 불투명한 평처마와 일자 조명. |
| K120 상봉 | [2026 중앙](https://commons.wikimedia.org/wiki/File:20260729_경의중앙선_상봉역_승강장.jpg) | 중앙선의 유리 칸막이 → 한쪽이 청록 벽. 경춘선과 투명 경계 분리. |
| K121 망우 | [2014](https://commons.wikimedia.org/wiki/File:Q49994_Mangu_A03.JPG) | 1번 홈 계단과 선로를 가로지르는 유리 통로 → 긴 평지붕과 넓은 공통 홈. 계단·통로 위치 재확인. |
| K122 양원 | [2019-07-18 파일명](https://m.blog.naver.com/j0508jh/222201676086) | `164946`의 반사되는 원주와 수목이 보이는 난간. Metal은 각주 뒤 청록 벽, 웹은 난간 너머가 트이나 원주 반사는 다르다. 봉화 양원역이 아니다. |
| K123 구리 | [2024](https://commons.wikimedia.org/wiki/File:20240810_경의중앙선_구리역_승강장.jpg) | 안전문 위 투명 경사 채광부 → 평평한 처마와 열린 틈. |
| K124 도농 | [2022](https://commons.wikimedia.org/wiki/File:Donong_Station_20221228_005.jpg) | 청록 철골에 파란 양방향 역명판 → 어두운 지붕과 검정 소형판. |
| K125 양정 | [2019-04-10 게시](https://m.blog.naver.com/stculture09/221510629496) | 도농역 사진 다음 양정역 홈의 경사 지주와 벽 쪽 벤치, 문 위 전광판. Metal은 직립 각주, 웹은 열린 난간과 수직 기둥. 부산 동명역 제외. |
| K126 덕소 | [2024](https://commons.wikimedia.org/wiki/File:20240921_덕소역_승강장.jpg) | 양측 안전문 사이 원형 백색 기둥 두 줄과 다열 조명 → 얇은 각주와 넓게 벌어진 조명선. |
| K127 도심 | [2015-11-14 게시](https://m.blog.naver.com/overroad89/220538585111) | `IMG_4204`는 계단 위 녹색 반원 채광부와 외측 유리창, 기울어진 은색 기둥. Metal은 청록 벽과 평지붕, 웹은 난간 위 개방형. 당시 펜스는 현재 비교 제외. |
| K128 팔당 | [2012](https://commons.wikimedia.org/wiki/File:K128_Paldang_02.jpg) | 3번 홈에서 본 곡선 선로 위 아치와 연속 채광띠 → 평지붕과 동일 간격 각주. 곡선 상부 구조 우선. |
| K129 운길산 | [2018-02-19 게시](https://m.blog.naver.com/sykongpocket/221211154875) | `DSCF4848·4850`에서 분리된 처마와 선로 쪽 낮은 난간. Metal은 넓은 홈 위 수평 보, 웹은 양쪽 유리문. 현행 안전문 범위는 이 사진으로 판정하지 않는다. 철교는 상단 참조. |
| K130 양수 | [2012](https://commons.wikimedia.org/wiki/File:Platform_of_Yangsu_station.jpg) | 두 줄 도착 전광판, 원주와 짧은 처마 끝에서 보이는 다선 구간 → 넓은 평천장·각주열, 작은 안내판. 안전문 유무는 제외. |
| K131 신원 | [2012-06-24](https://commons.wikimedia.org/wiki/File:K131_Sinwon_03.jpg) | 원주 너머 녹색 방음벽과 낮은 난간이 겹친다. Metal은 넓은 각주열, 웹은 벤치 건너편도 유리문이다. 차창으로 본 홈과 동일 승차면인지 불명이라 벽 위치는 보류. |
| K132 국수 | [2012](https://commons.wikimedia.org/wiki/File:K132_Guksu_04.jpg) | 홈 중앙 유리 승강기와 계단 난간 → 넓은 기둥열 위주, 승강기 위치 대조 필요. |
| K133 아신 | [2020-04-06 답사](https://m.blog.naver.com/stculture09/221893452970) | 원주에서 양쪽으로 갈라지는 곡선 보, 안전문 맞은편 녹색 난간과 벤치. Metal은 수평 보, 웹은 벤치가 있으나 양측 유리문으로 난간 너머 시야가 다르다. |
| K134 오빈 | [2012](https://commons.wikimedia.org/wiki/File:K134_Obin_04.jpg) | 벽 옆 투명 승강기와 꺾인 철골 받침 → 직선 벽과 평처마, 수직 동선 단순화. |
| K135 양평 | [2012](https://commons.wikimedia.org/wiki/File:K135_Yangpyeong_04.jpg) | 곡면 처마와 지도 게시판, 바깥 병렬 선로 → 평지붕과 청록 벽. |
| K136 원덕 | [2017-03-12 답사](https://m.blog.naver.com/stculture09/220970737098) | 원주 양쪽 노란 출구판과 선로를 가로지르는 유리 통로. Metal은 작은 검정 판, 웹은 평처마 아래 벤치와 양쪽 유리문. 통로 위치와 이후 안전문은 미판정. |
| K137 용문 | [2025-09-20 파일명](https://m.blog.naver.com/legodosa23/224024056524) | 전철 홈 양쪽 안전문 사이에 유리 계단실과 큰 노란 출구판이 있다. Metal은 넓은 각주열, 웹은 한쪽 난간 너머로 선로가 보인다. 시종착·지평행의 승차면이 달라 배선 변경 근거로 쓰지 않는다. |
| K138 지평 | [2025-04-18 파일명](https://m.blog.naver.com/gbus909/223840276594) · [2010 연장 전](https://commons.wikimedia.org/wiki/File:Les_quais_de_la_gare_de_Jipyeong.jpg) | `152328`에서 과선교와 계단 아래로 홈이 이어진다. Metal은 높은 측벽, 웹은 트인 난간 옆 벤치. 고상·저상 경계는 두 시점에서 특정 불가. |

### `KcS` 서울역 지선·`KcN` 임진강·`KcD` 도라산

| 역 | 실사·시점 | 사진에서 확인 → Metal 비교·수정 후보 |
|---|---|---|
| P314 신촌 | [2019 저녁](https://commons.wikimedia.org/wiki/File:Korail-P314-Sinchon-station-platform-20191022-182627.jpg) | 양쪽 안전문 사이 밝은 중앙 천장과 매달린 등 → 굵은 기둥과 어두운 평천장. |
| P313 서울역 | [2019](https://commons.wikimedia.org/wiki/File:Korail-P313-Seoul-station-sign-20191021-112136.jpg) | 파란 매달림판의 신촌 방향 노란 화살표 → 검정 소형판과 다름. 홈 구조 미대조. |
| K336 운천 | [2026-08-25 파주](https://commons.wikimedia.org/wiki/File:파주운천역_승강장.png) · [2006 구홈](https://commons.wikimedia.org/wiki/File:Korail_uncheon_station_platform.jpg) | 신설 전철 홈에는 흰 지붕 받침과 안전문 맞은편 벽돌색 건물, 유리 난간이 있다. Metal은 청록 벽, 웹은 난간으로 측면이 열린다. 건물 길이는 미판정. |
| K337 임진강 (`KcN/KcD`) | [2026-03-05 문산행](https://m.blog.naver.com/plmokmijn456/224205962043) · [2014 개량 전](https://commons.wikimedia.org/wiki/File:Korea_DMZ_Train_36_(14245204821).jpg) | `093306`의 검은 난간·긴 벤치 맞은편은 안전문. `KcN` Metal은 높은 청록 벽, 웹은 난간과 벤치 너머가 트인다. `KcD` 연결·분기는 미판정. |
| K338 도라산 | [2022-01-09 답사](https://m.blog.naver.com/mariokart01/224125902375) · [2014 전철화 전](https://commons.wikimedia.org/wiki/File:Korea_DMZ_Train_15_(14061863659).jpg) | `IMG_4248` 전철 홈은 1번 파란 판·원주·검은 외측 난간과 열차 옆 낮은 펜스. Metal은 청록 벽, 웹은 난간 너머가 열리나 둘 다 높은 유리문. 이후 문 설치 여부·종단 배선은 보류. |

### 경춘 `Kf` 청량리~춘천 (`KfG`는 상봉부터 공용) 및 광운대

| 역 | 실사·시점 | 사진에서 확인 → Metal 비교·수정 후보 |
|---|---|---|
| K117 청량리 | [2026-12-13 게시, 지상 1·2번](https://m.blog.naver.com/sindorimstation/224512616240) | 양측 안전문 사이 승강기와 하부가 갈색인 굵은 원주, 낮은 천장. Metal은 어두운 평천장에 각주, 웹은 흰 기둥과 벤치가 반복된다. 경춘 전철은 2번이며 4·5번 ITX 사진으로 대체하지 않았다. |
| K118 회기 | [2026-08-01](https://commons.wikimedia.org/wiki/File:20260801_경의중앙선_회기역_승강장.jpg) · [공용 근거](https://ko.wikipedia.org/wiki/회기역) | 3·4번 공용 섬의 녹색 곡선 철골과 처마 옆 채광. Metal은 넓고 어두운 수평 보, 웹은 양쪽 유리문 사이 평처마. 사진은 경의중앙선 명의라 경춘 열차·표시 내용은 미판정. |
| K119 중랑 | [2019-10-23 1번](https://commons.wikimedia.org/wiki/File:Korail-K119-Jungnang-station-platform-1-20191023-121426.jpg) · [공용 근거](https://ko.wikipedia.org/wiki/중랑역) | 춘천·용문 방면 공용 홈의 안전문과 외측 창 사이에 하행 에스컬레이터, 노란 출구판이 있다. Metal은 청록 벽, 웹은 열린 난간. 에스컬레이터 위치는 정차점 기준 거리 불명. |
| K120 상봉 | [2026-07-29 경춘](https://commons.wikimedia.org/wiki/File:20260729_경춘선_상봉역_승강장.jpg) | 경춘 홈의 주황 띠 유리벽 너머로 선로가 보인다. `Kf·KfG` 모두 Metal은 한쪽 청록 벽, 웹은 난간 위가 트여 유리벽과 다르다. 중앙선 홈과 분리했다. |
| K121 망우 | [2017-02-20 게시](https://m.blog.naver.com/sykongpocket/220940357274) · [홈 구분](https://ko.wikipedia.org/wiki/망우역) | 글 끝 춘천 방면 6·7번 쪽 `1487573110620`은 중앙 벤치 양쪽의 굵은 기둥, 낮은 난간과 안전문이 비대칭이다. `Kf·KfG` 모두 Metal은 가는 각주열, 웹은 벤치 양쪽 유리문. 현재 문 범위·계단 위치는 보류. 중앙선 1번 제외. |
| P122 신내 | [2013](https://commons.wikimedia.org/wiki/File:Sinnae_Station_20131228_104612.JPG) | 양쪽 처마 사이로 하늘이 열림. Metal도 열린 선로지만 철골 처마와 원주가 단순화됨. |
| P123 갈매 | [2013](https://commons.wikimedia.org/wiki/File:Galmae_Station_20131228_111558.JPG) | 파란 곡면 측벽·둥근 처마와 내려가는 계단 → 평지붕, 수직 청록 벽. 금촌과 함께 단면 우선. |
| P124 별내 | [2024](https://commons.wikimedia.org/wiki/File:20240921_경춘선_별내역_승강장.jpg) | 2번 홈 난간 옆 8호선 환승 표지 → 직선 벽과 작은 안내판, 환승 표지 가독성 차이. |
| P125 퇴계원 | [2024](https://commons.wikimedia.org/wiki/File:20240921_퇴계원역_승강장.jpg) | 벤치 뒤 높은 채광띠와 분리된 지붕 → 넓은 홈 위 일률적인 불투명 보. |
| P126 사릉 | [2017-12-29 게시](https://m.blog.naver.com/sykongpocket/221173738332) | 마지막 사진의 녹색 원주 양옆 1·2번 표지, 한쪽 난간과 다른 쪽 안전문. Metal은 넓은 각주열, 웹은 벤치 양옆 모두 유리문. 현재 부본선 쪽 문은 재확인 필요. |
| P127 금곡 | [2014](https://commons.wikimedia.org/wiki/File:금곡역_승강장.jpg) | 유리 외벽과 굵은 사선 버팀 → 낮고 불투명한 벽. 투과성과 버팀대 우선. |
| P128 평내호평 | [2010](https://commons.wikimedia.org/wiki/File:Pyeongnae-Hopyeong_Station_2.JPG) | 높은 철골 지붕·긴 측면 채광창 → 얕은 평지붕, 바깥이 열림. 개통 무렵 자료. |
| P129 천마산 | [2014](https://commons.wikimedia.org/wiki/File:천마산역_승강장.jpg) | 흰 벽에서 처마로 이어지는 판넬과 매입등 → 별도 각주와 낮은 외벽, 긴 조명선. |
| P130 마석 | [2024](https://commons.wikimedia.org/wiki/File:20240921_마석역_승강장.jpg) | 한편 난간·다른 쪽 안전문, 양방향 전광판 → 넓은 홈이지만 두 표시기와 철골 분기가 구별되지 않음. |
| P131 대성리 | [2021](https://commons.wikimedia.org/wiki/File:20211107_대성리역_승강장.jpg) | 처마 밑 선형 등·기둥 옆 벤치·청색 마감 → 일자 조명은 보이나 동일한 회색 기둥 반복. |
| P132 청평 | [2026-05-23 청량리 방면](https://commons.wikimedia.org/wiki/File:청평역_승강장.png) | 신선 홈 양쪽 안전문 사이에 청색 띠 기둥과 벤치, 한 쌍의 전광판이 있다. Metal은 수평 보와 소형판, 웹은 양쪽 유리문과 벤치가 유사하나 기둥 분기 형상이 다르다. 춘천행 쪽 배선은 미판정. |
| P133 상천 | [2026-05-23 청량리 방면](https://commons.wikimedia.org/wiki/File:상천역_승강장.png) | 녹색 처마 밑 청록 띠 원주와 낮은 바깥 난간 너머 산이 보인다. Metal은 높은 청록 벽, 웹은 낮은 난간이라 측면 개방감이 더 가깝다. 반대편 구조는 보류. |
| P134 가평 | [2026-05-23 청량리 방면](https://commons.wikimedia.org/wiki/File:가평역_승강장.png) | 청록 원주 옆 전광판, 한쪽은 안전문이고 반대쪽은 낮은 난간이다. Metal은 각주와 검은 소형판, 웹은 벤치 양쪽이 유리문이다. 춘천행 번호는 미판정. 철교는 상단 참조. |
| P135 굴봉산 | [2014 백양리 쪽](https://commons.wikimedia.org/wiki/File:굴봉산역_승강장과_터널_2.JPG) | 양측 노란 띠 벽이 갱구까지 이어짐. Metal 홈 측벽은 청록색. 갱구 거리 실측은 보류. |
| P136 백양리 | [2019-07-13 신선 답사](https://m.blog.naver.com/cho040705/221764486737) · [2009 구선](https://commons.wikimedia.org/wiki/File:KORAIL_Baegyang-ri_Station_03.JPG) | 글 후반 춘천행 홈은 물가 쪽으로 Y자 지주·곡선 트러스와 옅은 녹색 가림판이 이어진다. Metal은 높은 청록 벽, 웹은 난간 너머가 열리나 두 화면 모두 처마가 평평하다. 옛 저상홈 제외. |
| P137 강촌 | [2019-07-13 신선 답사](https://m.blog.naver.com/cho040705/221764486737) | 백양리로 이동하기 전 사진의 흰 원주와 아치형 가새, 한쪽 안전문·대피선 쪽 난간. Metal은 수평 보와 각주, 웹은 양쪽 유리문. 구 강촌역 피암터널과 구별하며 현재 대피선 문은 미확인. |
| P138 김유정 | [2011](https://commons.wikimedia.org/wiki/File:김유정역_승강장.JPG) | 맞은편 홈과 분리된 긴 지붕, 난간 → Metal도 넓은 개방 홈, 지붕의 갈색 테두리·보 단순화. |
| P139 남춘천 | [2011-05-10 게시](https://m.blog.naver.com/ferrovia/70108691765) | 신역사 `09승강장`은 높은 측창과 가로 트러스, 길게 난 채광부, 기둥 옆 좌석. Metal은 청록 측벽과 낮은 처마, 웹은 난간 너머 시가지와 평천장. 개통 초기라 안전문 제외. |
| P140 춘천 | [2014](https://commons.wikimedia.org/wiki/File:Q49994_Chuncheon_A02.JPG) | 2·3번 홈 양옆 열차, 흰 곡선 보 → Metal에는 한쪽 외벽과 각주. 동일 홈 번호 확인 전 배선 변경 보류. |
| 119 광운대 (`KfG`만) | [2016-12-25 경춘 홈](https://m.blog.naver.com/izoa0486/220894563766) · [승강장 구분](https://ko.wikipedia.org/wiki/광운대역) | 글 끝 `132254`의 황색 계열 처마와 양측 펜스, `132259`의 화물열차 쪽 시야. Metal은 한쪽 청록 벽, 웹은 난간 뒤 선로가 열린다. 5번은 승강장표 기준이며 사진만으로 현재 문 형식은 판정하지 않는다. |
