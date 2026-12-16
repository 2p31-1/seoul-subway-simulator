# 승강장 사진 대조 — 수인분당·신분당·경강·서해·GTX-A

기준은 `2422d8c`의 `public/data/seoul.json` 121개 정차 항목이다. 환승역은 노선별로 따로 세고 GTX-A는 설치본의 `Ko`와 `KoS`로 나눴다. **121개 모두 설치본에서 캡처했다. 실사와 직접 대조한 범위는 링크가 있는 행뿐**이다. 벽·표지 사진은 해당 부위만 비교했다. 미대조는 일치 판정이 아니다.

실사 대조 **93/121**(Kd 51, Kg 7, Kh 6, Ki 20, Ko 5, KoS 4), 실사 미대조 **28**. 대조 사진 중 신갈·영통·호구포·삼동 4건은 촬영 연도 미확인이다.

```sh
~/Applications/SeoulMetal.app/Contents/MacOS/seoul-metal --route KoS --station 수서 \
  --direction 1 --time 12:00 --view platform --mute --hide-hud --capture X108.png
```

- 각 표 제목의 노선과 행의 역명·코드로 치환한다. 표 순방향 `1`, 각 표 마지막 역만 `-1`. 1440×810 PNG와 로그 첫 줄의 노선·역명을 확인하고, 공개 사진과 축소 화면을 나란히 봤다. 사진은 승강장 길이 방향 기준이며 별도 표기가 있으면 그 부위만 봤다. 좌우가 뒤집힌 것 자체는 차이에서 제외했다. 날짜는 Commons 파일명 또는 설명의 연월일이다. 구사진은 촬영 당시의 근거이며 현재 시설의 존폐를 뜻하지 않는다.
- **웹은 화면 미대조**. 빌드 없이 `src/seoul/network.ts`의 `departure`와 `src/course.ts`의 `Course.stations`를 실행해 `outside`, `layout`을 읽었다. 내/외는 실내/외기, 상/섬은 상대식/섬식 모델이다. 복수 승강장도 해당 정차면 기준이며 실제 배선 판정이 아니다. ○/□는 `src/scene/station.ts`의 실내 기둥 생성 규칙(원주/각주). 기둥은 역 순번 기반이어서 실사와 다른 행은 역별 단면 지정 대상이다. 실내 기본 천장은 패널·가로보·선형등, 실외는 `src/scene/openStation.ts` 기준이다.
- **Metal은 실제 화면**. ‘안 보임’은 해당 구도에 한정한다. 특히 양면 안전문, 계단·승강기 등은 반대편과 종단부를 확인하기 전 삭제·신설하지 않는다. 미대조 행에도 설치본에서 보인 특징을 남겼다. PSD는 승강장 안전문이다.

## Kd 수인분당선 · 63

|코드·역|실사·시점과 보이는 구조|웹 모델|Metal 관찰 → 수정·확인 대상|
|---|---|---|---|
|K209 청량리|[2020-10-17](https://commons.wikimedia.org/wiki/File:20201017_수인분당선_청량리역_승강장.jpg) 문 위 검은 틈과 두 줄 조명|외섬|평평한 덮개와 각주, 문 위 단차 추가|
|K210 왕십리|[2024-03](https://commons.wikimedia.org/wiki/File:202403_Bundang_Line_Platform_of_Wangsimni_Station.jpg) 높은 격자 천장과 벤치|외섬|낮은 평지붕처럼 보임, 홀 높이·격자 재현|
|K211 서울숲|[2026-05-05](https://commons.wikimedia.org/wiki/File:20260505_서울숲역_승강장.jpg) 문 정면, 회색 상부 패널·환기구|내상○|상부가 얇고 어두움, 패널·환기구 보완|
|K212 압구정로데오|[2026-08-13](https://commons.wikimedia.org/wiki/File:20260813_압구정로데오역_승강장.jpg) 좁은 통로, 유리 녹색 띠와 천장 카메라|내상□|열주 쪽이 넓고 유리가 밝음, 폭·유리 농도 확인|
|K213 강남구청|[2025-07-09](https://commons.wikimedia.org/wiki/File:20250709_수인분당선_강남구청역_승강장.jpg) 큰 원주·7호선 환승판|내상□|가는 각주와 작은 표지, 양쪽 모두 원주화|
|K214 선정릉|[2026-05-05](https://commons.wikimedia.org/wiki/File:20260505_수인분당선_선정릉역_승강장.jpg) 에스컬레이터·노란 출구판·줄무늬 바닥|내상□|일자 점자선과 회색 바닥, 진입부 재확인|
|K215 선릉|[2026-07-30](https://commons.wikimedia.org/wiki/File:20260730_수인분당선_선릉역_승강장.jpg) 노출 배관·매달린 전광판|내상□|규칙적 보와 등만 보임, 공사 시기 여부 먼저 확인|
|K216 한티|[2018-11-21](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K216-Hanti-station-platform-20181121-153334.jpg) 붉은 원주·횡무늬 바닥|내상○|흰 각주·황색 띠, 웹 단면 유지하고 적색 마감 검증|
|K217 도곡|[2009 벽면](https://commons.wikimedia.org/wiki/File:Dogok_Station_3.JPG) 세로 타일과 띠 역명판|내섬□|건너편 가려짐, 현재 벽면 미대조|
|K218 구룡|미대조|내상□|황색 띠 열주|
|K219 개포동|[2018-11-24](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K219-Gaepo-dong-station-platform-20181124-114118.jpg) 황색 띠 각주·출구판|내상□|각주 유사, 흰 벽 패널과 출구판 보완|
|K220 대모산입구|[2018-11-24](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K220-Daemosan-station-platform-20181124-121638.jpg) 벽 벤치·넓은 빈 통로|내상□|기둥이 통로를 나눔, 벤치 앞 간격 확인|
|K221 수서|미대조 · GTX 사진 제외|내상○|황색 띠 각주|
|K222 복정|[2025-07-13](https://commons.wikimedia.org/wiki/File:20250713_수인분당선_복정역_승강장.jpg) 붉은 원주·녹색 문·벤치|내섬□|각주 사이가 열림, 양쪽 단면·설비실 확인|
|K223 가천대|[2018-11-24](https://commons.wikimedia.org/wiki/File:Korail-Bundang-line-K223-Gachon-university-station-platform-20181124-152922.jpg) 황갈색 타일과 벽 벤치|내상□|옅은 벽과 띠뿐, 벽 재질·벤치 보완|
|K224 태평|[2016 벽면](https://commons.wikimedia.org/wiki/File:Q46180_Taepyeong_B03.jpg) 벽돌 무늬와 캡슐형 표지|내상□|밝은 벽에 가로띠, 벽돌 패턴 확인|
|K225 모란|[2024-09-02](https://commons.wikimedia.org/wiki/File:20240902_수인분당선_모란역_승강장.jpg) 문을 따르는 넓은 매입등|내상□|가는 등 한 줄, 광원 폭 확대|
|K226 야탑|미대조 · 출입구 사진 제외|내상○|황색 띠 각주|
|K227 이매|[2024-04-29](https://commons.wikimedia.org/wiki/File:20240429_수인분당선_이매역_승강장.jpg) 흰 원주가 PSD 가까이 위치|내상□|사각 열주와 넓은 통로, 양쪽 단면·이격 확인|
|K228 서현|[2010-12-07](https://commons.wikimedia.org/wiki/File:서현역_승강장.jpg) 원형 타일 기둥·광고광원|내상□|각주와 균일한 조명, 현행 마감 재확인|
|K229 수내|[2026-07-07](https://commons.wikimedia.org/wiki/File:20260707_수내역_승강장.jpg) 동색 원주와 검은 수평 줄눈|내상□|황색 띠 각주, 양쪽 원주·금속 마감 대상|
|K230 정자|[2008-04-23 벽면](https://commons.wikimedia.org/wiki/File:K230Jeongjastation02.JPG) 작은 정방 타일과 캡슐 표지|내상□|가로띠 위주, 현행 표지 별도 확인|
|K231 미금|[2012-05-24](https://commons.wikimedia.org/wiki/File:K231_Migeum_02.jpg) 계단 측벽과 좁은 통로|내상○|넓은 열주 구간, 계단 옆 폭 확인|
|K232 오리|[2025-07-13](https://commons.wikimedia.org/wiki/File:20250713_오리역_승강장.jpg) 분홍 타일 기둥과 벤치|내섬□|회색 기둥과 넓은 빈 바닥, 마감·좌석 보완|
|K233 죽전|[2025-07-13](https://commons.wikimedia.org/wiki/File:20250713_죽전역_승강장.jpg) 양면 문·철골·채광창|외섬|반대면이 열림, 양면 문과 지붕 트러스 확인|
|K234 보정|미대조 · 2007 구역사 제외|내상□|황색 띠 열주|
|K235 구성|미대조 · GTX 사진 제외|내상□|황색 띠 열주|
|K236 신갈|[연도 미확인](https://commons.wikimedia.org/wiki/File:K236_신갈역_승강장.JPG) 녹색 유리띠와 연속 반사광|내상○|밝은 유리와 어두운 바닥, 반사 차이|
|K237 기흥|[2011-12-28 기둥](https://commons.wikimedia.org/wiki/File:K237_gihung_05.jpg) 백색 원주·파란 세로 표지|내섬□|각주와 황색 띠, 기둥 위치부터 재확인|
|K238 상갈|미대조|내상□|황색 띠 열주|
|K239 청명|[2012-11-30](https://commons.wikimedia.org/wiki/File:K239_Cheongmyeong02.jpg) 큰 흰 원주·검은 하단|내상□|각주와 회청색 하단, 양쪽 단면 확인|
|K240 영통|[연도 미확인](https://commons.wikimedia.org/wiki/File:분당선_영통역_승강장.JPG) 백색 원주열·벤치|내상□|가는 각주, 원주와 좌석 배치 보완|
|K241 망포|미대조 · 출입구 제외|내섬○|넓은 중앙부와 열주|
|K242 매탄권선|미대조 · 출입구 제외|내상□|황색 띠 열주|
|K243 수원시청|미대조 · 출입구 제외|내상□|벽 띠와 일자 유도선|
|K244 매교|[2013-11-30](https://commons.wikimedia.org/wiki/File:Maegyo_Station_20131130_081025.jpg) 굵은 흰 원주와 연속등|내상□|각주, 양쪽 원주·검은 하단 확인|
|K245 수원|[2026-07-07](https://commons.wikimedia.org/wiki/File:20260707_수인분당선_수원역_승강장.jpg) 원주·사각등·검은 바닥선|내상□|각주와 황색 유도선, 웹 전용 표지와 별개로 단면 수정|
|K246 고색|[2020-09-12](https://commons.wikimedia.org/wiki/File:20200912_고색역_승강장.jpg) 둥근 기둥·사각등·벤치|내섬○|사각 열주와 선형등, 원주·벤치 보완|
|K247 오목천|[2020-09-17](https://commons.wikimedia.org/wiki/File:20200917_오목천역_승강장.jpg) 사각 매입등·벽체·계단|내상□|노란 띠 기둥과 가는 직선등 반복|
|K248 어천|[2020-10-02](https://commons.wikimedia.org/wiki/File:20201002_어천역_승강장.jpg) 녹색 곡선 보·고창|외상|평지붕·청색 차폐벽, 창과 보 복원|
|K249 야목|[2020-10-07](https://commons.wikimedia.org/wiki/File:20201007_야목역_승강장.jpg) 양쪽 안전문과 녹색 지붕골|외섬|한쪽만 문, 반대편 확인|
|K250 사리|[2020-09-17](https://commons.wikimedia.org/wiki/File:20200917_사리역_승강장.jpg) 녹색 원주·빗살 보호대·굴곡 보|외상·기본 지붕|녹색 원주와 보 일치, 배수관은 반대 시점 필요|
|K251 한대앞|[2026-07-27](https://commons.wikimedia.org/wiki/File:20260727_한대앞역_승강장.jpg) 양면 안전문·중앙 강재 기둥|외섬·전용 승강장|먼 쪽에 열린 바닥, 양면 처리 확인|
|K252 중앙|[2026-07-08](https://commons.wikimedia.org/wiki/File:20260708_중앙역_승강장.jpg) 계단 개구부·곡면 채광부|외상|직선 지붕과 사각 열주, 계단 위치 확인|
|K253 고잔|[2023-09-09](https://commons.wikimedia.org/wiki/File:230909_고잔역_승강장.jpg) 녹색 반투명 아치·측창|외상·아치|회색 평지붕과 불투명 벽, 웹 아치 유지|
|K254 초지|[2026-04-29](https://commons.wikimedia.org/wiki/File:20260429_4호선_수인분당선_초지역_승강장.jpg) 녹색 가로보·백색 계단벽|외상|회색 보와 청색 가림벽으로 단순화|
|K255 안산|[2020-09-11](https://commons.wikimedia.org/wiki/File:20200911_안산역_승강장.jpg) 트러스와 청록 원주·패턴 바닥|외섬|회색 각주와 무늬 없는 바닥|
|K256 신길온천|[2024-07-19](https://commons.wikimedia.org/wiki/File:Singiloncheon_Station_Platform_20240719.jpg) 녹색 유리 사이 하행 계단|외섬|넓은 평면, 계단부 별도 시점 필요|
|K257 정왕|[2020-09-25](https://commons.wikimedia.org/wiki/File:20200925_정왕역_승강장.jpg) 분홍 원주와 적색 철골|외상|황색 띠 각주, 색과 단면 교체|
|K258 오이도|[2026-07-08](https://commons.wikimedia.org/wiki/File:20260708_오이도역_승강장.jpg) 양쪽 안전문·중앙 계단·청색 지붕|외섬|먼 쪽 개방, 계단·지붕색 재검토|
|K259 달월|[2024-07-28](https://commons.wikimedia.org/wiki/File:Darwol_Station_Platform_20240728.jpg) 흰 원주에서 갈라지는 보와 전광판|외상·수인형|황색 띠 각주와 평지붕, 보 접합부 수정|
|K260 월곶|미대조|외섬·수인형|넓은 평면과 열주|
|K261 소래포구|[2021-08-03](https://commons.wikimedia.org/wiki/File:20210803_소래포구역_승강장.jpg) 흰 곡면 트러스·측창·계단 난간|외상·수인형|각주·막힌 측벽, 아치와 유리 복원|
|K262 인천논현|[2013](https://commons.wikimedia.org/wiki/File:Incheon_Nonhyeon_Station_platform.JPG) 양측 지붕 사이 긴 채광 틈·난간|외섬·수인형|평평한 덮개와 문, 구사진이라 문 철거 근거 아님|
|K263 호구포|[연도 미확인](https://commons.wikimedia.org/wiki/File:Hogupo_Station_platform.jpg) 중앙 채광대·노출 철골과 난간|외상·수인형|한쪽만 덮는 평지붕, 채광대 재확인|
|K264 남동인더스파크|미대조|외섬·수인형|넓은 지붕 아래 열주|
|K265 원인재|[2023-07-08](https://commons.wikimedia.org/wiki/File:20230708_수인분당선_원인재역_승강장.jpg) 측창과 가는 격자 보|외상·수인형|불투명 벽·큰 각주, 창 모듈 추가|
|K266 연수|[2026-07-08](https://commons.wikimedia.org/wiki/File:20260708_연수역_승강장.jpg) 유리 승강기와 외측 난간|외상|차폐벽이 연속, 개방부 확보|
|K267 송도|[2026-07-08](https://commons.wikimedia.org/wiki/File:20260708_송도역_승강장.jpg) 한쪽 문·반대 난간과 중앙 기둥|외섬|반대편 개방은 유사, 중앙 지붕골 약함|
|K269 인하대|미대조|내상□|황색 띠 열주|
|K270 숭의|[2016-02-28 표지](https://commons.wikimedia.org/wiki/File:Sungui_station_name_plate.jpg) 황색 세로 역명판(구 번호)|내상□|벽 가로띠만 판독, 현행 번호로 재촬영 필요|
|K271 신포|[2019-11-23](https://commons.wikimedia.org/wiki/File:Sinpo_station,_Platform_1.jpg) 광택 바닥·에스컬레이터 측판|내상□|거친 바닥과 벽띠, 진입부 확인|
|K272 인천|[2026-07-08](https://commons.wikimedia.org/wiki/File:20260708_수인분당선_인천역_승강장.jpg) 밝은 천장·벽으로 좁아지는 통로|내섬○|개방된 열주, 벽 구간 위치 확인|

## Kg 신분당선 · 16

|코드·역|실사·시점과 보이는 구조|웹 모델|Metal 관찰 → 수정·확인 대상|
|---|---|---|---|
|D04 신사|[2022-06-06](https://commons.wikimedia.org/wiki/File:20220606_신분당선_신사역_승강장.jpg) 백색 문 상부와 원형 매입등|내상□|어두운 보·선형등, 문 위 마감 보완|
|D05 논현|[2022-06-06](https://commons.wikimedia.org/wiki/File:20220606_신분당선_논현역_승강장.jpg) 유광 백색 천장·문 위 작은 등|내상□|큰 적색 띠와 어두운 바닥, 마감·반사 보완|
|D06 신논현|[2022-06-06](https://commons.wikimedia.org/wiki/File:20220606_신분당선_신논현역_승강장.jpg) 어두운 유리·문별 노란 발판 표시|내상○|열차가 선명하고 유도선 연속, 문별 표시 추가|
|D07 강남|[2024-09-07](https://commons.wikimedia.org/wiki/File:20240907_신분당선_강남역_승강장.jpg) 굵은 흰 원주·줄눈·가로등|내상○·전용 표지|흰 원주와 줄눈 유사, 전광판과 바닥 반사 부족|
|D08 양재|[2026-08-14](https://commons.wikimedia.org/wiki/File:20260814_신분당선_양재역_승강장.jpg) 굵은 백색 원주·금속 하단·양측 화면|내상□|적색 띠 각주, 양쪽 D07 단면 참고|
|D09 양재시민의숲|[2011 벽면](https://commons.wikimedia.org/wiki/File:D09YangjaeCitizen'sForest.jpg) 자주색 전고 패널과 흰 역명|내상□|적색 수평띠만 보임, 표지 위치 확인|
|D10 청계산입구|미대조|내상□|기둥이 전경을 가림|
|D11 판교|[2024-09-07](https://commons.wikimedia.org/wiki/File:20240907_신분당선_판교역_승강장.jpg) 원주와 큰 이중 전광판|내상○|각주와 작은 흑색 표지, 원주·화면 보완|
|D12 정자|미대조 · K230 제외|내상□|적색 띠 열주|
|D13 미금|미대조 · K231 제외|내상□|회색 문틀과 적색 띠|
|D14 동천|미대조|내상□|각주와 선형등|
|D15 수지구청|미대조|내상□|문 열이 굽고 근경 기둥이 큼|
|D16 성복|미대조|내상○|각주·적색 띠, 웹 단면과 다름|
|D17 상현|미대조|내상□|각주와 벽띠|
|D18 광교중앙|미대조|내섬□|넓은 중앙부와 먼 쪽 열주|
|D19 광교|미대조|외상|하늘·전차선과 평지붕|

## Kh 경강선 · 12

|코드·역|실사·시점과 보이는 구조|웹 모델|Metal 관찰 → 수정·확인 대상|
|---|---|---|---|
|K409 판교|[2026-07-07](https://commons.wikimedia.org/wiki/File:20260707_경강선_판교역_승강장.jpg) 매입등과 계단 유리 난간|내상□|돌출 역명판·선형등, 난간 시야 부족|
|K410 성남|[2024-03-30](https://commons.wikimedia.org/wiki/File:20240330_경강선_성남역_승강장.jpg) 둥근 백색 벽체·긴 천장등|내상□|각주와 번호판이 돌출, 모서리 곡률 복원|
|K411 이매|[2024-04-29](https://commons.wikimedia.org/wiki/File:20240429_경강선_이매역_승강장.jpg) 평활한 벽과 사각등·선형등 병용|내상○|기둥과 번호판 반복, 조명 분리|
|K412 삼동|[연도 미확인](https://commons.wikimedia.org/wiki/File:Samdong_stn_3.jpg) 유리 계단실·아치형 상부|외상·중앙 홀 분리|평지붕과 차폐벽, 중앙 홀 재현 확인|
|K413 경기광주|미대조|외상|근접 표지판 일부 잘림|
|K414 초월|미대조|내상□|닫힌 천장과 잘린 표지판|
|K415 곤지암|[2020-07-25](https://commons.wikimedia.org/wiki/File:20200725_곤지암역_승강장.jpg) 지붕 하단 배관·건너편 선로|외상·inner|두꺼운 역명판이 시야 점유, 배관 보완|
|K416 신둔도예촌|미대조|외상|평지붕·청색 벽|
|K417 이천|미대조|외상|기둥 표지와 햇빛이 드는 통로|
|K418 부발|[2026-10-12](https://commons.wikimedia.org/wiki/File:부발역_승강장.png) 양면 안전문·중앙 원주와 적색 보|외상·inner|후면 벽과 한쪽 문, 웹도 실제 승차면 재검증|
|K419 세종대왕릉|미대조|외상|청색 띠 열주·가림벽|
|K420 여주|미대조 · 역사 외관 제외|외섬|왼쪽 열차와 오른쪽 열린 승강장|

## Ki 서해선 · 21

|코드·역|실사·시점과 보이는 구조|웹 모델|Metal 관찰 → 수정·확인 대상|
|---|---|---|---|
|S07 일산|[2023-10-03](https://commons.wikimedia.org/wiki/File:20231003_일산역_승강장.jpg) 원주·골진 지붕·다색 전광판|외상|각주와 근접 역명판, 지붕 보 보완|
|S08 풍산|미대조|외상|왼쪽 역명판이 시야 점유|
|S09 백마|[2026-07-04](https://commons.wikimedia.org/wiki/File:20260704_백마역_승강장.jpg) 양면 안전문과 굵은 기둥|외섬|먼 면이 개방되어 보임, 반대편 문 확인|
|S10 곡산|[2026-07-04](https://commons.wikimedia.org/wiki/File:20260704_곡산역_승강장.jpg) 지붕골 중앙 기둥과 외측 난간|외상|외측이 벽과 대형 표지로 막힘|
|S11 대곡|[2026-07-03](https://commons.wikimedia.org/wiki/File:20260703_경의중앙선,_서해선_대곡역_승강장.jpg) 기둥에서 갈라지는 아치 보|외섬|직선 보와 각주, 아치 접합부 필요|
|S12 능곡|[2023-07-01](https://commons.wikimedia.org/wiki/File:20230701_서해선_능곡역_승강장.jpg) 천창과 노출 보·양면 문|외섬|단색 지붕과 열린 먼 면, 천창 복원|
|S13 김포공항|[2026-08-15](https://commons.wikimedia.org/wiki/File:20260815_서해선_김포공항역_승강장.jpg) 둥근 벽 모서리와 모니터|내상□|각주·돌출 역명판, 곡면 처리|
|S14 원종|[2026-07-03](https://commons.wikimedia.org/wiki/File:20260703_원종역_승강장.jpg) 양면 문·중앙 벤치·천장 단차|내섬○|넓이는 유사하나 열주 반복, 단차와 벤치 보완|
|S15 부천종합운동장|[2026-08-22](https://commons.wikimedia.org/wiki/File:20260822_서해선_부천종합운동장역_승강장.jpg) 문 위 돌출 방향판·환기구|내상□|기둥 역명판이 전경 점유, 방향판 시야 확보|
|S16 소사|[2026-07-03](https://commons.wikimedia.org/wiki/File:20260703_서해선_소사역_승강장.jpg) 벽면 녹색 역명판과 원형 매입등|내상□|벽 띠·선형등, 벽면 사인 보완|
|S17 소새울|[2018-06-17](https://commons.wikimedia.org/wiki/File:서해선_소새울역_승강장.jpg) 벽 벤치와 황색 출구판·반사 바닥|내상□|각주와 어두운 바닥, 반사·출구판 보완|
|S18 시흥대야|[2018-06-27](https://commons.wikimedia.org/wiki/File:Siheung_Daeya_Stn._Platform.jpg) 계단과 에스컬레이터 병렬|내상□|기둥 반복, 접근부 별도 시점 필요|
|S19 신천|[2018-07-03](https://commons.wikimedia.org/wiki/File:Sincheon_Stn._Platform.jpg) 전광판·나란한 경사 이동통로|내상○|기둥 표지와 선형등 위주, 동선 재확인|
|S20 신현|[2018-06-25](https://commons.wikimedia.org/wiki/File:Sinhyeon_Stn._Platform.jpg) 벽이 꺾이는 좁은 통로·검은 바닥선|내상□|넓은 통로와 돌출 번호판, 벽 후퇴부 확인|
|S22 시흥시청|[2018-06-23](https://commons.wikimedia.org/wiki/File:Siheung_City_Hall_Stn._Platform.jpg) 원주와 황색 횡단 유도선|내상□|각주·종방향 점자선, 단면·분기 보완|
|S23 시흥능곡|[2018-06-25](https://commons.wikimedia.org/wiki/File:SIheung_Neunggok_Stn._Platform.jpg) 검은 유리와 녹색 가는 상단선|내상□|열차와 회색 문틀이 강조됨, 유리 농도 조정|
|S24 달미|[2018-06-28](https://commons.wikimedia.org/wiki/File:Dalmi_Stn._Platform.jpg) 큰 원주·방향판과 바닥 횡선|내상□|각주와 일자 유도선, 단면 보완|
|S25 선부|[2025-01-01](https://commons.wikimedia.org/wiki/File:Seonbu_Station_Seohae_Line_Platform_20250101.jpg) 좁은 통로·녹색 벽 역명판|내상○|넓고 띠만 보임, 벽 간격 확인|
|S26 초지|[2026-07-27](https://commons.wikimedia.org/wiki/File:20260727_서해선_초지역_승강장.jpg) 벽면 벤치·낮은 차단부|내상□|높은 문틀, 동일 지점·문 형식 재확인|
|S27 시우|[2021-11-23](https://commons.wikimedia.org/wiki/File:20211123_시우역_승강장.jpg) 큰 노란 출구판과 계단·밝은 광고|내상□|근접 역명판이 가림, 출구 시야 확보|
|S28 원시|[2018-06-25](https://commons.wikimedia.org/wiki/File:Wonsi_Stn._Platform.jpg) 밝은 바닥과 검은 횡단선·연속 조명|내상□|어두운 바닥과 기둥, 횡단선 보완|

## Ko GTX-A 북부 · 5

|코드·역|실사·시점과 보이는 구조|웹 모델|Metal 관찰 → 수정·확인 대상|
|---|---|---|---|
|X101 운정중앙|[2024-12-30](https://commons.wikimedia.org/wiki/File:20241230_운정중앙역_승강장.jpg) 분홍 문틀·밝은 천장·대형 화면|내상□|회색 문틀에 보라 기둥띠, 문틀색·화면 크기 수정|
|X102 킨텍스|[2024-12-30](https://commons.wikimedia.org/wiki/File:20241230_킨텍스역_승강장.jpg) 넓은 바닥과 문 위 연속등·원형 환기구|내상□|열주와 짧은 등, 통로 폭·천장 마감 확인|
|X103 대곡|[2024-12-30](https://commons.wikimedia.org/wiki/File:20241230_GTX-A_대곡역_승강장.jpg) 목재색 루버·주황 패널·녹색 계단|내상○|회색 보와 각주, 천장 재료 구역 분리|
|X105 연신내|[2024-12-30](https://commons.wikimedia.org/wiki/File:20241230_GTX-A_연신내역_승강장.jpg) 루버 아래 계단과 꺾이는 점자선|내상□|일자 점자선과 열주, 계단 진입 유도선 보완|
|X106 서울역|[2026-06-27](https://commons.wikimedia.org/wiki/File:20260627_GTX_A_서울역_승강장.jpg) 흰 상부 패널·이중 전광판과 바닥 반사|내상□·전용 표지|작은 흑색 표지·거친 바닥, 전광판과 반사 보완|

## KoS GTX-A 남부 · 4

|코드·역|실사·시점과 보이는 구조|웹 모델|Metal 관찰 → 수정·확인 대상|
|---|---|---|---|
|X108 수서|[2024-03-30](https://commons.wikimedia.org/wiki/File:20240330_gtx_수서역_승강장.jpg) 양면 분홍 문틀·흰 원주·중앙 벤치|내섬□|양면 문과 흰 기둥 유사, 벤치와 반사 부족. 웹 원주화|
|X109 성남|[2024-03-30](https://commons.wikimedia.org/wiki/File:20240330_성남역_승강장.jpg) 굵은 원주·개방부·발 위치 원형 표식|내상□|각주·연속 점자선, 단면과 승차 위치 보완|
|X110 구성|[2024-07-04](https://commons.wikimedia.org/wiki/File:20240704_GTX_구성역_승강장.jpg) 짙은 격자 바닥·사각 매입등·분홍 문틀|내상○|회색 문틀과 긴 등, 바닥 줄눈·등 모듈 변경|
|X111 동탄|[2026-03-07](https://commons.wikimedia.org/wiki/File:20260307GTX_A_동탄역_승강장.jpg) 벽체 돌출·광택 바닥·발 위치 표시|내상□|열주와 일자 유도선, 벽체와 승차 표시 확인|

## 수정 우선순위

1. **먼저 승차면 확인** — K418은 `src/seoul/network.ts`의 `inner`·상대식과 실사의 양면 문이 다르다. 2·3번 승차면 각각에서 확인한 뒤 `src/scene/openStation.ts`와 `native/metal/src/scenery.rs`의 반대면 생성을 검토한다. K249·K251·S09·S12는 섬식 모델이므로 화면 밖 문인지 먼저 확인한다.
2. **지붕과 기둥** — K253은 웹 아치를 Metal에, K250은 Metal `scenery/sari.rs`의 녹색 원주·보를 웹에 반영할 후보. K213·K229·D08·S22·S24는 양쪽 각주 대신 원주가 보인다. D07 `scenery/gangnam_dx.rs`와 X108 `scenery/suseo.rs`는 전용 처리를 유지한다.
3. **표지와 조명** — Ki의 돌출 표지와 GTX-A 북부 회색 문틀을 우선 조정한다. 웹 `src/scene/station-plaques.ts`의 K245·D07·X106 전용 표지와 `station.ts`의 기본 조명은 별개다. 웹 화면과 실사를 같은 구도로 보기 전까지 최종 색·밝기 판정은 유보한다.
