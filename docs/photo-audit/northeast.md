# 경의중앙·경춘 실사 대조 — 2422d8c

## 교량부터 고칠 곳

1. **운길산 → 양수: 현역 복선에서만 녹색 트러스를 제거한다.** [프림커피 사진 묶음](https://m.blog.naver.com/bl85219/222268269896)(2021-06-10 게시, 파일명 2021-02-26)에서 `093927`은 수면 쪽에서 본 두 교량이다. 가까운 구교는 세로 보강판이 있는 강재 거더와 짧은 간격의 교각, 뒤쪽 신교는 교각 쪽으로 하연이 내려가는 콘크리트 거더와 전차선 문형주다. `100933`의 목재 바닥·백색 구획선·난간, `101226`의 녹슨 문형 트러스와 상부 X 가새는 **자전거길**이다. 옆 현역선에는 이 골조가 없다.
   - [웹 운길산 +576 m](../images/seoul/ungilsan.jpg)는 선로 위가 열려 있다. 우측은 교행 차량에 가려 구교 판정 불가. Metal 동일 위치는 복선 양옆과 머리 위로 녹색 사재·횡보가 연속되고 우측에 갈색 구교가 또 있다. `drone +770 --yaw 75`로 갈색 3연과 녹색 연속 골조를 동시에 확인했다. 양수 역방향 `drone +900`에서는 물과 땅 경계도 직각으로 꺾인다.
   - 이후 Metal은 [현역 복선](../../native/metal/src/scenery/yangsu.rs#L39)과 [구교](../../native/metal/src/scenery/yangsu.rs#L130)를 분리했다. [수정 후 화면](../images/seoul/metal/yangsu.jpg)에서 복선 위가 열려 있다. [웹](../../src/scene/jungang.ts#L12)은 구교 단경간을 서쪽 6·동쪽 6, 당시 Metal은 7·5로 배분했다. 사진으로 양안 전체 경간을 세지 못했으므로 어느 쪽도 확정값으로 쓰지 않는다. 팔당 → 운길산 서쪽 고가도 별도 실사 미대조.
2. **가평 → 굴봉산: 중앙 아치 구간을 특정한다.** [2018-05-19 북향](https://commons.wikimedia.org/wiki/File:Gapyeong_Railway_Bridge_May_19,_2018_sunset_19_36PM_Northward_Gapyeong-eup_(48669552487).jpg)과 [2019-10-15 남향](https://commons.wikimedia.org/wiki/File:Gapyeong_Railway_Bridge_October_15,_2019_Southward_Gyeonggi-do_Gangwon-do_(48902273341).jpg)에서 청록색 아치·수직재가 한 구간에 집중되고 양옆은 낮은 직선 상판이다. [웹 가평 +1670 m](../images/seoul/gapyeong.jpg)와 Metal 동일 지점은 모두 개방형이고 웹은 양측 개별 전차선주, Metal은 문형주다. 이 한 컷만으로 아치 누락을 판정하지 않았다. [웹 교량 반복부](../../src/scene/seoul-bridges.ts#L200-L228)는 동작만 아치를 생성하고 [Metal](../../native/metal/src/scenery.rs#L1624)은 `Kf` 전용 아치가 없다. 두 계통 `Kf/KfG` 공통으로 아치 위치·길이를 측량해 반영할 대상이다. [웹 횡단 유지 범위](../../src/seoul/network.ts#L90-L94) 자체를 아치 길이로 쓰지 않는다.

## 읽는 법

[정차 목록](../../public/data/seoul.json) 기준 `Kc` 53, `KcS` 22, `KcN` 3, `KcD` 2, `Kf` 24, `KfG` 22. 경의중앙 58역과 경춘 25역을 **83행**으로 나눴다. 기존 78행에서 합쳤던 청량리~망우는 노선별로 기록한다. 가좌와 상봉은 다른 승강장도 따로 보았다. 같은 역의 다른 계통·반대 방향까지 확인했다는 뜻은 아니다.

```sh
~/Applications/SeoulMetal.app/Contents/MacOS/seoul-metal --route Kc --station 운길산 --offset 576 --view front --time 12:00 --hide-hud --capture "$TMPDIR/ungilsan.png"
```

설치본을 재빌드하지 않고 역별 `front`(정방향, 0 m), 승강장 비교에는 `platform`을 사용했다. 교량 웹 화면은 [저장된 프리셋](../../scripts/seoul/readme-web.mjs#L48-L52)이며 새 웹 실행은 하지 않았다. **아래 역 표의 웹 화면은 전부 미대조**다. 웹 수정 후보는 코드상 [옥외 홈·실내 천장](../../src/scene/station.ts#L690), [서빙고·응봉·왕십리 전용부](../../src/scene/gyeongwon-station.ts#L22), Metal은 [공통 역사](../../native/metal/src/scenery.rs#L2160)다. 사진과 Metal의 차이를 웹에도 있다고 가정하지 않는다.

연도 링크는 직접 본 사진의 Commons 파일 페이지다. 사진 설명의 날짜 또는 파일명 날짜를 사용했다. **미대조**는 사진이 없거나 외관·구역사 등으로 동일 구조를 비교하지 못한 경우다. 옛 사진의 안전문 부재는 현재 오류로 세지 않았다. 사진과 카메라 위치가 다르므로 화면 밖 시설은 누락으로 단정하지 않는다.

### 문산~가좌 (`Kc`로 대조, `KcS` 공용, 문산은 `KcN`도 정차)

| 역 | 실사·시점 | 사진에서 확인 → Metal 비교·수정 후보 |
|---|---|---|
| K335 문산 | [2012](https://commons.wikimedia.org/wiki/File:K335_Munsan_Platform_1.JPG) | 녹색 둥근 지붕과 양쪽 원주열 → 넓지만 평평한 보와 각주로 바뀐다. |
| K334 파주 | [2018](https://commons.wikimedia.org/wiki/File:Paju-pf.jpg) | 3·4번 양쪽 안내판과 기둥 위 갈라지는 받침 → 수평 보, 작은 단일 표지. |
| K333 월롱 | — | 미대조. 승강장 실사 미확보. |
| K331 금촌 | [2014](https://commons.wikimedia.org/wiki/File:Q59875_Geumchon_A02-b.jpg) | 선로 위로 이어지는 반투명 아치와 바깥 곡면 벽 → 불투명 평지붕, 옆이 열림. 지붕 단면 우선. |
| K330 금릉 | [2021](https://commons.wikimedia.org/wiki/File:Geumneung_Station_in_2021.jpg) | 역사 외관만 확인. 홈 미대조. |
| K329 운정 | [2018](https://commons.wikimedia.org/wiki/File:Unjeong-pf.jpg) | 홈 중앙 상행 에스컬레이터 한 쌍과 유리 연결부 → 캡처는 열린 바닥과 반복 기둥. 동선 위치 확인 필요. |
| K328 야당 | [2015](https://commons.wikimedia.org/wiki/File:Yadang_Station_(1).JPG) | 야간, 외측 난간 너머가 트임 → 불투명 청록 벽으로 고정. |
| K327 탄현 | [2018](https://commons.wikimedia.org/wiki/File:Tanhyeon_stn.jpg) | 신역사 외관. 홈 미대조. |
| K326 일산 | [2023](https://commons.wikimedia.org/wiki/File:20231003_일산역_승강장.jpg) | 원기둥 옆 큰 전광판, 처마 밑 골판 → 각주·작은 검정 표지와 매끈한 처마. |
| K325 풍산 | — | 미대조. 승강장 실사 미확보. |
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

청량리~망우는 `Kf`, 상봉~망우는 `KfG`도 정차한다. 상봉 외에는 `Kc` 화면만 비교했다.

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
| K115 응봉 | [2019](https://commons.wikimedia.org/wiki/File:Korail-K115-Eungbong-station-entrance-1-20191023-100928.jpg) | 1번 출입구 청색 반원 덮개만 확인. `front` 곡선 홈과 미대조. |
| K116 왕십리 | [2026](https://commons.wikimedia.org/wiki/File:20260719_경의중앙선_왕십리역_승강장.jpg) | 1·2번 사이 벤치와 양옆 큰 파란 방향판, 중앙 흰 보 → 넓은 홈은 유사, 동일한 작은 검정 안내판으로 반복. |
| K117 청량리 | [2014](https://commons.wikimedia.org/wiki/File:Q20417_Cheongnyangni_B02.JPG) | 중앙 밝은 천장과 두꺼운 원주, 계단 진입부 → 균일한 어두운 천장과 가는 각주열. |
| K118 회기 | [2026](https://commons.wikimedia.org/wiki/File:20260801_경의중앙선_회기역_승강장.jpg) | 녹색 둥근 철골 처마 양옆으로 채광 → 넓고 어두운 평지붕으로 덮임. |
| K119 중랑 | [2024](https://commons.wikimedia.org/wiki/File:20240825_중랑역_승강장.jpg) | 지붕의 긴 채광판과 계단 방향판 → 불투명한 평처마와 일자 조명. |
| K120 상봉 | [2026 중앙](https://commons.wikimedia.org/wiki/File:20260729_경의중앙선_상봉역_승강장.jpg) | 중앙선의 유리 칸막이 → 한쪽이 청록 벽. 경춘선과 투명 경계 분리. |
| K121 망우 | [2014](https://commons.wikimedia.org/wiki/File:Q49994_Mangu_A03.JPG) | 1번 홈 계단과 선로를 가로지르는 유리 통로 → 긴 평지붕과 넓은 공통 홈. 계단·통로 위치 재확인. |
| K122 양원 | [연도 불명](https://commons.wikimedia.org/wiki/File:Yangwon.jpg) | 삼각 박공이 반복되는 정면. 홈 미대조. |
| K123 구리 | [2024](https://commons.wikimedia.org/wiki/File:20240810_경의중앙선_구리역_승강장.jpg) | 안전문 위 투명 경사 채광부 → 평평한 처마와 열린 틈. |
| K124 도농 | [2022](https://commons.wikimedia.org/wiki/File:Donong_Station_20221228_005.jpg) | 청록 철골에 파란 양방향 역명판 → 어두운 지붕과 검정 소형판. |
| K125 양정 | [2020](https://commons.wikimedia.org/wiki/File:Yangjeong_Station,_Gyeonggi-do.jpg) | 중앙 원호 출입구와 광장. 홈 미대조. |
| K126 덕소 | [2024](https://commons.wikimedia.org/wiki/File:20240921_덕소역_승강장.jpg) | 양측 안전문 사이 원형 백색 기둥 두 줄과 다열 조명 → 얇은 각주와 넓게 벌어진 조명선. |
| K127 도심 | [2007](https://commons.wikimedia.org/wiki/File:DosimSta.jpg) | 유리 전면과 수평 루버, 하부 기둥. 홈 미대조. |
| K128 팔당 | [2012](https://commons.wikimedia.org/wiki/File:K128_Paldang_02.jpg) | 3번 홈에서 본 곡선 선로 위 아치와 연속 채광띠 → 평지붕과 동일 간격 각주. 곡선 상부 구조 우선. |
| K129 운길산 | [2009](https://commons.wikimedia.org/wiki/File:Ungilsan_Station_in_Jungang_Line.jpg) | 유리 상층부 위 넓은 곡면 처마. 역사 미대조. 양수 방향 신·구교는 상단 실사 대조. |
| K130 양수 | [2012](https://commons.wikimedia.org/wiki/File:Platform_of_Yangsu_station.jpg) | 두 줄 도착 전광판, 원주와 짧은 처마 끝에서 보이는 다선 구간 → 넓은 평천장·각주열, 작은 안내판. 안전문 유무는 제외. |
| K131 신원 | [2012](https://commons.wikimedia.org/wiki/File:K131_Sinwon_01.jpg) | 낮고 좌우 대칭인 정면 출입구. 홈 미대조. |
| K132 국수 | [2012](https://commons.wikimedia.org/wiki/File:K132_Guksu_04.jpg) | 홈 중앙 유리 승강기와 계단 난간 → 넓은 기둥열 위주, 승강기 위치 대조 필요. |
| K133 아신 | [2010 EXIF](https://commons.wikimedia.org/wiki/File:Asin_Station.jpg) | 넓은 청색 유리 상층부. 홈 미대조. |
| K134 오빈 | [2012](https://commons.wikimedia.org/wiki/File:K134_Obin_04.jpg) | 벽 옆 투명 승강기와 꺾인 철골 받침 → 직선 벽과 평처마, 수직 동선 단순화. |
| K135 양평 | [2012](https://commons.wikimedia.org/wiki/File:K135_Yangpyeong_04.jpg) | 곡면 처마와 지도 게시판, 바깥 병렬 선로 → 평지붕과 청록 벽. |
| K136 원덕 | [2010](https://commons.wikimedia.org/wiki/File:Gare_de_Wondeok.jpg) | 눈 쌓인 역사 정면 돌출 캐노피. 홈 미대조. |
| K137 용문 | [2010](https://commons.wikimedia.org/wiki/File:YongmunSta.jpg) | 중앙 누각형 지붕과 아치형 입면. 홈 미대조. |
| K138 지평 | [2010 야간](https://commons.wikimedia.org/wiki/File:Les_quais_de_la_gare_de_Jipyeong.jpg) | 여러 선로와 밝은 독립 지붕. 전철 연장 전이라 현 전철 홈 미대조. |

### `KcS` 서울역 지선·`KcN` 임진강·`KcD` 도라산

| 역 | 실사·시점 | 사진에서 확인 → Metal 비교·수정 후보 |
|---|---|---|
| P314 신촌 | [2019 저녁](https://commons.wikimedia.org/wiki/File:Korail-P314-Sinchon-station-platform-20191022-182627.jpg) | 양쪽 안전문 사이 밝은 중앙 천장과 매달린 등 → 굵은 기둥과 어두운 평천장. |
| P313 서울역 | [2019](https://commons.wikimedia.org/wiki/File:Korail-P313-Seoul-station-sign-20191021-112136.jpg) | 파란 매달림판의 신촌 방향 노란 화살표 → 검정 소형판과 다름. 홈 구조 미대조. |
| K336 운천 | [2006](https://commons.wikimedia.org/wiki/File:Korail_uncheon_station_platform.jpg) | 철망과 작은 대기소만 있는 구홈. 전철화 이후 미대조. |
| K337 임진강 (`KcN/KcD`) | [2014](https://commons.wikimedia.org/wiki/File:Korea_DMZ_Train_36_(14245204821).jpg) | DMZ 열차 옆 낮은 홈과 노란 띠. 개량 전이므로 `KcN` 종단부와 현행 연결 미대조. |
| K338 도라산 | [2014](https://commons.wikimedia.org/wiki/File:Korea_DMZ_Train_15_(14061863659).jpg) | 분기군 뒤 흰 지주와 청색 곡면 처마. `KcD`는 평처마와 종단 표지. 전철화 전 사진이라 현재 분기·종단 미대조. |

### 경춘 `Kf` 청량리~춘천 (`KfG`는 상봉부터 공용) 및 광운대

| 역 | 실사·시점 | 사진에서 확인 → Metal 비교·수정 후보 |
|---|---|---|
| K117 청량리 | 미대조 | 경의중앙선 화면만 확인. 경춘선 승차면 확인 필요. |
| K118 회기 | 미대조 | 경의중앙선 사진의 처마를 경춘선 근거로 쓰지 않음. |
| K119 중랑 | 미대조 | 경춘선 시점의 채광판·계단 위치 미확인. |
| K120 상봉 | [2026 경춘](https://commons.wikimedia.org/wiki/File:20260729_경춘선_상봉역_승강장.jpg) | 주황 띠 유리벽과 바깥 선로 시야 → 한쪽이 청록 벽. KfG 별도 판정 없음. |
| K121 망우 | 미대조 | 경의중앙선 화면만 확인. Kf·KfG의 계단·통로 미확인. |
| P122 신내 | [2013](https://commons.wikimedia.org/wiki/File:Sinnae_Station_20131228_104612.JPG) | 양쪽 처마 사이로 하늘이 열림. Metal도 열린 선로지만 철골 처마와 원주가 단순화됨. |
| P123 갈매 | [2013](https://commons.wikimedia.org/wiki/File:Galmae_Station_20131228_111558.JPG) | 파란 곡면 측벽·둥근 처마와 내려가는 계단 → 평지붕, 수직 청록 벽. 금촌과 함께 단면 우선. |
| P124 별내 | [2024](https://commons.wikimedia.org/wiki/File:20240921_경춘선_별내역_승강장.jpg) | 2번 홈 난간 옆 8호선 환승 표지 → 직선 벽과 작은 안내판, 환승 표지 가독성 차이. |
| P125 퇴계원 | [2024](https://commons.wikimedia.org/wiki/File:20240921_퇴계원역_승강장.jpg) | 벤치 뒤 높은 채광띠와 분리된 지붕 → 넓은 홈 위 일률적인 불투명 보. |
| P126 사릉 | [2014](https://commons.wikimedia.org/wiki/File:Q49986_Sareung_A01.JPG) | 파란 매달림 역명판만 확인. 홈 구조 미대조. |
| P127 금곡 | [2014](https://commons.wikimedia.org/wiki/File:금곡역_승강장.jpg) | 유리 외벽과 굵은 사선 버팀 → 낮고 불투명한 벽. 투과성과 버팀대 우선. |
| P128 평내호평 | [2010](https://commons.wikimedia.org/wiki/File:Pyeongnae-Hopyeong_Station_2.JPG) | 높은 철골 지붕·긴 측면 채광창 → 얕은 평지붕, 바깥이 열림. 개통 무렵 자료. |
| P129 천마산 | [2014](https://commons.wikimedia.org/wiki/File:천마산역_승강장.jpg) | 흰 벽에서 처마로 이어지는 판넬과 매입등 → 별도 각주와 낮은 외벽, 긴 조명선. |
| P130 마석 | [2024](https://commons.wikimedia.org/wiki/File:20240921_마석역_승강장.jpg) | 한편 난간·다른 쪽 안전문, 양방향 전광판 → 넓은 홈이지만 두 표시기와 철골 분기가 구별되지 않음. |
| P131 대성리 | [2021](https://commons.wikimedia.org/wiki/File:20211107_대성리역_승강장.jpg) | 처마 밑 선형 등·기둥 옆 벤치·청색 마감 → 일자 조명은 보이나 동일한 회색 기둥 반복. |
| P132 청평 | [2009](https://commons.wikimedia.org/wiki/File:New_Cheongpyeong_Station.JPG) | 광장 쪽 돌출된 지붕 뼈대. 전철 개통 전 외관이라 미대조. |
| P133 상천 | [2014](https://commons.wikimedia.org/wiki/File:Q49968_Sangcheon_A01.JPG) | 산을 배경으로 한 구 역명판. 현재 홈 미대조. |
| P134 가평 | [2011](https://commons.wikimedia.org/wiki/File:GapyeongSta.jpg) | 전면 유리 위로 갈라진 두 처마. 홈 미대조, 철교는 상단 참조. |
| P135 굴봉산 | [2014 백양리 쪽](https://commons.wikimedia.org/wiki/File:굴봉산역_승강장과_터널_2.JPG) | 양측 노란 띠 벽이 갱구까지 이어짐. Metal 홈 측벽은 청록색. 갱구 거리 실측은 보류. |
| P136 백양리 | [2009](https://commons.wikimedia.org/wiki/File:KORAIL_Baegyang-ri_Station_03.JPG) | 옛 곡선 선로·낮은 홈. 신선과 미대조, 현역 홈 수정 근거로 사용 금지. |
| P137 강촌 | [2014 업로드](https://commons.wikimedia.org/wiki/File:Gangchon_station.JPG) | 원통형 유리 출입부. 촬영연도 불명, 외관만 있어 홈 미대조. |
| P138 김유정 | [2011](https://commons.wikimedia.org/wiki/File:김유정역_승강장.JPG) | 맞은편 홈과 분리된 긴 지붕, 난간 → Metal도 넓은 개방 홈, 지붕의 갈색 테두리·보 단순화. |
| P139 남춘천 | [2014](https://commons.wikimedia.org/wiki/File:Namchuncheon_Station.JPG) | 역사 앞 아치형 연결 보도교. 선로 정면으로는 미대조. |
| P140 춘천 | [2014](https://commons.wikimedia.org/wiki/File:Q49994_Chuncheon_A02.JPG) | 2·3번 홈 양옆 열차, 흰 곡선 보 → Metal에는 한쪽 외벽과 각주. 동일 홈 번호 확인 전 배선 변경 보류. |
| 119 광운대 (`KfG`만) | [2018](https://commons.wikimedia.org/wiki/File:Korail-119-Kwangwoon-university-station-platform-20181122-123400.jpg) | 양쪽 안전문과 녹색 철골, 매달린 전광판. `KfG` 캡처는 한쪽 벽이지만 사진 속 승차선 특정 불가, 경춘 홈 미대조. |
