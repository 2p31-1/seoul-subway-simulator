# 성인 얼굴과 소매 밖의 손

## 출처와 범위

[MakeHuman 기본 자료](https://github.com/makehumancommunity/makehuman/tree/a8bc2d54ff0ac92e78ff71431b1023eda42bf482/makehuman/data)의 [라이선스 C절](https://github.com/makehumancommunity/makehuman/blob/a8bc2d54ff0ac92e78ff71431b1023eda42bf482/LICENSE.md)과 개별 입력 파일의 [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) 표시를 확인한다. 로컬 허용 목록에 있는 자료만 변환한다.

- `3dobjs/base.obj`는 hm08의 얼굴, 목, 손과 아래팔 표면 및 관절 기준점에 쓴다. 2020년 Data Collection AB, Joel Palmius, Jonas Hauquier가 CC0로 공개했다.
- `targets/macrodetails/asian-{female,male}-{young,old}.target`과 머리, 이마, 눈, 광대, 턱, 코, 입의 변형 자료를 조합했다. 변형 파일은 2014년 Manuel Bastioni가 제작했으며 2016년에 권리가 이전되어 2020년에 위 세 권리자가 CC0로 공개했다.
- `rigs/default_weights.mhw`의 손과 팔에 속한 정점 목록을 참고했다. 2021년 Data Collection AB, Joel Palmius, Jonas Hauquier의 CC0 자료다. 게임의 관절과 새 가중치는 아래 23관절 기준에 맞춘다.

자료 이름의 `asian`은 원본 변형의 표기다. 각 조합은 가상의 성인이다. 얼굴 모양을 국적이나 출신의 근거로 해석할 수 없다. 유사도 기반 얼굴 복원, 인물 사진, 원본 재질, 프로그램 코드는 사용하지 않는다. 파일별 입력·결과 해시와 정확한 데이터 버전은 [목록](../../native/metal/src/port/scene/props/people/portraits/sources.json)에 기록한다.

## 형태와 비율

이마와 얼굴의 폭·길이, 광대, 턱, 콧대, 눈꼬리와 눈꺼풀, 입을 각기 조절한다. 안구, 홍채, 동공, 눈썹과 속눈썹은 독립적인 기하로 만든다. 단발과 짧은 머리는 두피 위에 가르마를 따라 휘어지는 면과 끝이 가늘어지는 가닥 묶음을 겹쳐 만든다. 피부색은 승객별 색을 곱하고, 입술과 눈 주위는 정점의 색으로 명암을 준다. 머리카락, 안경, 마스크는 게임의 별개 조각이다.

키는 [사이즈코리아 제8차 조사](https://sizekorea.kr/support/pds/view?bbsCntntsSeq=1326&currentPageNo=1)의 직접측정 표 002를 참고한다. [2020~2021년 성인 자료](https://sizekorea.kr/support/file/f9928e0e3f704ea69795d3fb2b790f1f#page=17)에서 아래 두 구간을 대표 비교점으로 택했다. 단위는 mm이고 숫자는 평균 ± 표준편차다.

| 형태 | 비교 연령 | 여자 | 남자 |
|---|---:|---:|---:|
| a01 여성 | 25–29세 | 1614 ± 52.76 | 1741 ± 57.73 |
| a07 남성 | 45–49세 | 1598 ± 52.65 | 1725 ± 50.68 |

형태의 나이 보간은 미술적 선택이다. 이 표는 승객 전체의 키 분포를 점검하는 데만 쓴다. 파일에는 신발을 신은 키 1.72m 기준 자세를 유지한다. 신장과 체형은 장면 쪽에서 신발 높이와 개인차를 고려해 같은 사람의 옷과 몸에 함께 적용한다. 해당 키 통계에서 얼굴 형태나 신체 너비를 유추하지 않는다.

## 재생성 및 검사

Python 3 표준 라이브러리만 사용한다. 작업 경로를 저장소 루트로 두고 `MH`에 승인된 데이터 폴더를 지정한다. 원본 데이터는 저장소 밖에 둔다.

```sh
out=$(mktemp -d)
python3 -B scripts/people/portrait.py "$MH" all --out "$out"
python3 -B scripts/people/check_portrait.py "$out"
diff -rq "$out" native/metal/src/port/scene/props/people/portraits
```

`all` 대신 예를 들어 `a01`을 지정하면 성인 얼굴 1개를 만든다. 두상에 맞춘 머리카락은 `--part hair`로 만든다. `--part hands` 또는 `--part forearms`로 소매에 따라 한 쌍의 손을 만들 수 있다. 단일 변환은 개별 기록을 따로 쓰므로 전체 세트와 다른 출력 경로를 쓴다. 원본 전체 인체를 내보내는 모드는 없다.

## 게임 연결 범위

얼굴과 머리카락에는 정면 평면 투영 UV를, 손에는 측면 평면 투영 UV를 계산해 넣는다. 상의에 UV가 없으면 상의와 합친 메시의 UV 플래그도 꺼 둔다. 이 좌표는 국소적인 색·거칠기 처리에 쓸 수 있다. 측면, 뒤통수와 앞면이 겹쳐 전신 텍스처에 쓰기에는 한계가 있다. 현재 재질은 정점 색과 구역 번호로 식별한다. 외부 이미지나 텍스처 파일 참조는 없으며 렌더러의 텍스처 이름 바인딩은 별도 연동 대상이다.

[portrait.rs](../../native/metal/src/port/scene/props/people/portrait.rs)는 근거리용 조각을 선택적으로 불러온다. `face(slot)`은 목을 포함하며 1번은 20대 여성 a01, 3번은 중년 남성 a07이다. `haircut(slot)`은 같은 얼굴 번호에 맞는 독립 머리카락을 반환한다. 다른 번호에서는 두 함수 모두 `None`을 반환한다. 화면 연결 쪽에서 슬롯 수, 기존 형상의 대체 경로, 거리별 단순화를 함께 관리한다.

`with_hands(top, cuff, shape)`은 이미 옷과 양손이 있는 근거리 상의에서 양손만 교체한다. 손 형태는 0과 1, 긴소매는 `Cuff::Wrist`, 팔꿈치 아래로 걷은 소매는 `Cuff::BelowElbow`를 쓴다. 어깨나 몸통 피부를 만들지 않는다. 반소매에는 연결하지 않는다. 소매·주머니를 유지하고 피부와 의복 삼각형을 분리할 수 없으면 기존 상의를 유지한다. 움직임, 의자나 소품과의 접촉, 액세서리 간섭과 실제 장면 품질은 게임에서 별도로 확인해야 한다.

`CCP1`은 리틀엔디언 9바이트 헤더와 18바이트 정점, 6바이트 삼각형으로 구성된다. 헤더는 매직 4바이트, 종류 1바이트, 정점과 삼각형 수 각 2바이트다. 종류 1은 얼굴, 2는 긴소매용 손, 3은 팔꿈치 아래까지 포함한다. 4는 머리카락이다. 정점은 0.1mm 단위 i16 좌표 세 값, 127로 나누는 i8 법선 세 값, 192로 나누는 u8 선형 RGB, u8 관절 번호 세 값과 가중치 두 값, 색 구역 한 값 순이다. 남은 가중치는 255에서 앞의 두 값을 뺀다. 삼각형은 u16 인덱스 세 개다. `riderBones`에는 23개 중 관절 번호 세 개와 색 구역 0(고정색), 1(피부), 2(머리카락), `riderWeights`에는 합이 1인 가중치 세 개가 들어간다.
