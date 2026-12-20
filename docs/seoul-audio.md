# 수도권 전철 구동음, 차내 방송과 출입문 효과음

차내 방송은 기기의 한국어·영어 음성 합성기를 사용한다. 환승곡 두 편은 이 프로젝트를 위해 별도로 작곡했다. 문 경고음과 기계음은 `public/audio/rail.js`가 생성한다. 아래 영상에서 측정한 음역과 시간 간격을 설계에 참고했다. 영상의 음원, 성우 녹음, 운영사의 실제 환승곡은 포함하지 않았다. 주행 및 주변 소리에는 기존 공용 녹음도 사용한다.

## 구동음과 제동음

[편성별 구동음 상세와 한계](traction.md)에서 합성 방식과 차량별 관찰 기록을 확인할 수 있다.

공개 영상의 오디오를 모노로 변환해 0.2~0.5초 Hann 창을 씌운 뒤 주파수 분석으로 시간에 따라 이어지는 대역을 찾았다. 아래 수치는 녹음에서 관찰한 대략적인 주파수(Hz)다. 주위 열차, 방송과 차체 공진이 함께 잡히므로 인버터의 실제 전기적 스위칭 주파수는 이 값만으로 알 수 없다. 게임에서는 가속 시점을 기준으로 대역별 높이와 세기를 속도에 맞춰 보간한다. 영상의 속도계와 동기화하지 못한 속도 대응, 자료가 없는 구간의 음색과 각 차량 안에서의 음량 차이는 추정이다.

회생제동 중에는 `BrakeBlend`가 계산한 회생량에 따라 전동기음이 커진다. 회생제동 개방, 비상제동, 절연구간에서는 회생량이 0으로 내려가고, 공기제동 분담량과 현재 차량의 제동 실린더 압력에 맞춰 마찰음과 밸브음을 낸다. 회생제동 개방 후에도 역행음은 유지된다. 동력차와 부수차의 전동기음 크기를 구분하며, 내리막에서 타행으로 속도가 오를 때는 역행음을 내지 않는다.

### 1호선 선택 편성

| 차량 | 주파수 관찰 구간 |
|---|---|
| 312025 | [월계→녹천 15~21초](https://www.youtube.com/watch?v=_A2dYG-_MAU&t=15s) 가속 중 1,300 유지. [역곡→온수 40~46초](https://www.youtube.com/watch?v=D0440HnGK-0&t=40s) 감속 중 1,400 주변의 두 대역이 중심 쪽으로 접근 |
| 312014 | [당정→군포 4~16초](https://www.youtube.com/watch?v=wrWZNZO3qjs&t=4s) 1,332 유지 후 1,520·1,762·1,998로 상승. [90~108초](https://www.youtube.com/watch?v=wrWZNZO3qjs&t=90s) 감속 중 약 1,615에서 1,332로 하강 |
| 311047 | [가속 4~15초](https://www.youtube.com/watch?v=x7xT7VoMLSU&t=4s) 665·735에서 535→962로 바뀌고 저역 228→375 동반. [동일 형식 66~75초](https://www.youtube.com/watch?v=0hNRov7VOpA&t=66s)에서도 550~850 부근의 계단식 변화 |
| 5111 | [개번 후 311×11 영상 23~38초](https://www.youtube.com/watch?v=GQymQRqkTwk&t=23s) 552→830, 600→795, 590→768로 여러 차례 반복 상승. [중속 이상](https://www.youtube.com/watch?v=n_KKL-cUmZo&t=28s) 약 768→1,185. 옛 차호 사용 당시의 원음은 미확인 |

### 도시철도와 공항철도

| 대표 차량·노선 | 주파수 관찰 구간 |
|---|---|
| [2호선 219편성 17~25초](https://www.youtube.com/watch?v=fF3vKXwWXqU&t=17s) | 1,112 부근의 넓은 띠와 560→1,064의 상승음 |
| [3호선 26~37초](https://www.youtube.com/watch?v=Jmeg19EdSvY&t=26s) | 1,112 유지, 476→1,340 상승 |
| [4호선 GTO 0~14초](https://www.youtube.com/watch?v=JPjfbAt0c78) | 1,216 유지 후 약화, 444→700과 배음 |
| [5호선 PMSM 62~73초](https://www.youtube.com/watch?v=6iCiYBEDZuw&t=62s) | 저역 104→476, 66~68초에 632→792 동반 |
| [6호선 6~16초](https://www.youtube.com/watch?v=NgvugFtRDKw&t=6s) | 522→800 부근에서 잠시 유지한 뒤 1,078까지 상승 |
| [7호선 762편성 군자 32~40초](https://www.youtube.com/watch?v=vMgdQW6E8pU&t=32s) | 1,133→1,358 뒤 780→866 |
| [8호선 817편성 잠실 18~26초](https://www.youtube.com/watch?v=RimyA8kvEVk&t=18s) | 1,123→1,310 뒤 749→828 |
| [9호선 2~18초](https://www.youtube.com/watch?v=b-e82yPt1I0&t=2s) | 1,110 유지 후 522→1,722로 높아지는 다른 대역이 두드러짐 |
| [인천 1호선 103편성 13~23초](https://www.youtube.com/watch?v=oL5Xs7P2fck&t=13s) | 1,130→1,890과 335→1,185 |
| [인천 2호선 9~17초](https://www.youtube.com/watch?v=xMnbJoCk38c&t=9s) | 295→1,505의 연속 상승 |
| [공항철도 일반 7~27초](https://www.youtube.com/watch?v=k5YLUEJ-tRk&t=7s) | 1,332 고정 뒤 상승, 370→720 동반 |
| [공항철도 직통 55~67초](https://www.youtube.com/watch?v=UpVs7D8hZao&t=55s) | 1,332 부근보다 450→624→1,126의 상승음이 강함 |

### 광역철도와 경전철

| 대표 차량·노선 | 주파수 관찰 구간 |
|---|---|
| [경의중앙 321×21 가속](https://www.youtube.com/watch?v=eXiD_WQRWuA&t=12s)·[321×17 감속](https://www.youtube.com/watch?v=knVxwUI9Aog&t=252s) | 738→862와 1,312→1,400 동반. 감속 때 912→615, 865→752 반복 |
| [수인분당 351×17](https://www.youtube.com/watch?v=ff5xeLlYD3A&t=29s)·[351×27](https://www.youtube.com/watch?v=QNUwGJLblfA&t=6s) | 외부 발차음 약 728→630→790, 객실에서 저역 188→355와 555→738 동반 |
| [경춘 361×07 가속](https://www.youtube.com/watch?v=n84eNp-LxII&t=244s)·[감속](https://www.youtube.com/watch?v=n84eNp-LxII&t=184s) | 688→838과 1,252→1,345, 감속 중 638→465 뒤 790→655 |
| [신분당 10~26초](https://www.youtube.com/watch?v=iI9-XYkNZlM&t=10s) | 가속 초반 1,332 유지, 516→696→1,110→1,646 상승 |
| [경강 371×11 102~107초](https://www.youtube.com/watch?v=aQAVxss_lfk&t=102s) | 상단 785→860과 하단 558→538이 반대로 이동 |
| [서해 391×06](https://www.youtube.com/watch?v=mhwfiKG4uJg&t=26s)·[391×14](https://www.youtube.com/watch?v=YxDQCiU3qY0&t=70s) | 저속 758→852와 560→542, 다른 편성의 중속 602→670 및 배음 참고 |
| [의정부 8~25초](https://www.youtube.com/watch?v=jGDl5g0b_QI&t=8s) | 520→1,375 및 약 1/3 높이의 대역 |
| [용인 6~26초](https://www.youtube.com/watch?v=RGNV_s4NI4w&t=6s) | 1,255 유지 후 넓은 띠가 1,895까지 상승 |
| [우이신설 3~16초](https://www.youtube.com/watch?v=dfmCLWDogXw&t=3s) | 1,110 유지 후 445→1,030 상승 |
| [김포골드 10~17초](https://www.youtube.com/watch?v=UJDtBEDJi1w&t=10s) | 1,110→1,292→1,350 |
| [신림 15~23초](https://www.youtube.com/watch?v=Ctd6M3Kx5Kc&t=15s)·[다른 편성 참고](https://www.youtube.com/watch?v=Y55kDL-YimM&t=10s) | 1,400 주변에 퍼진 띠와 430→570의 상승음 |
| [GTX-A 가속](https://www.youtube.com/watch?v=0fekeFGYmqE&t=19s)·[고속 주행](https://www.youtube.com/watch?v=0fekeFGYmqE&t=78s) | 564→720→882, 고속에서 718→752→784로 올라간 뒤 736→656→578로 낮아짐 |
| [공항 자기부상 12~23초](https://www.youtube.com/watch?v=9qrZtTwCGKo&t=12s) | 1,140→1,064 부근의 약한 하강음. 다른 소리가 섞여 동력과의 연관성은 불확실 |

의정부·신림선 고무차륜에는 타이어 구름 소리를 합성하고 금속성 레일 이음매 충격과 플랜지음을 제외했다. 용인경전철과 공항 자기부상은 선형 전동기로 처리해 감속기 맞물림음을 내지 않는다. 자기부상은 철제 차륜의 구름음도 제외한다.

## 출입문

[코레일과 서울교통공사 출입문 안내 비교 영상](https://www.youtube.com/watch?v=VTFsOpIKvrQ)의 구분 자막과 소리를 대조했다. 모노 16 kHz로 변환한 뒤 100 ms씩 한 창으로 묶고 Hann 창과 푸리에 변환을 적용했다. 표의 주파수는 녹음에서 강하게 나타난 성분의 근삿값이다. 차량별 스피커와 녹음 환경, 개정 시기 등에 따라 달라질 수 있다.

| 영상 구간 | 관찰한 소리 | 시뮬레이터의 대표 차량 |
|---|---|---|
| [5.8~9.9초](https://www.youtube.com/watch?v=VTFsOpIKvrQ&t=5s) | 540 Hz 부근의 지속음과 1.63 kHz 부근의 배음 | 1호선과 코레일 광역전철 |
| [18.4~21.3초](https://www.youtube.com/watch?v=VTFsOpIKvrQ&t=18s) | 약 823 Hz와 671 Hz를 0.9초 주기로 교대 | 서울교통공사 2~4호선 |
| [30.4~33.4초](https://www.youtube.com/watch?v=VTFsOpIKvrQ&t=30s) | 약 836 Hz와 698 Hz의 감쇠음이 한 쌍으로 반복 | 서울교통공사 5~8호선 |

[2호선 강변역 차내 영상](https://www.youtube.com/watch?v=if3b6rBrPjs&t=5s)에서도 약 670 Hz와 820 Hz의 성분이 들린다. [9호선 952편성 영상](https://www.youtube.com/watch?v=xGricLpdqUU&t=4s)의 약 532 Hz와 그 배음은 9호선의 짧은 알림음 설계에 참고했다. 개별 차량의 자료가 없는 기타 운영사에는 이 알림음을 공통으로 사용한다. [경춘선 361×07편성 영상](https://www.youtube.com/watch?v=bXHVGtBukLc&t=9s)에서도 두 주파수가 교대하는 사례가 있어 운영사별 패턴에는 예외가 있다. 승강장과 차내 녹음이 겹친 영상만으로 설비별 원음을 분리하기는 어렵다.

기본 배속에서 닫힘 명령 직후 음성 안내를 시작하고, 0.92초부터 경고음을 겹친다. 시뮬레이션의 문짝 이동 구간인 1.48~3.38초에 맞춰 구동음과 레일 마찰음을 합성하고 3.6초에 잠금 충격음을 낸다. 열릴 때는 0.15~1.97초 구간의 이동음과 정지음만 사용한다. 이 시간은 게임의 동작에 맞춰 압축한 값이다.

2배속과 4배속에서는 문 동작과 같은 비율로 경고음 간격과 길이를 줄인다. 예를 들어 4배속에서는 닫힘 명령 후 약 0.23초에 경고음이 시작되고 0.9초에 잠금음이 난다. 경고음이 높은 음으로 변하지 않도록 발진 주파수를 유지한 채 배속별로 따로 합성한다. 도중에 배속을 바꿀 때는 문이 움직인 만큼 다음 음원의 재생 위치를 옮긴다.

## 환승 음악과 사용 범위

[국립국악원의 2026년 개정 안내](https://www.gugak.go.kr/site/program/board/basicboard/view?boardid=47953&boardtypeid=60&currentpage=1&lang=ko&menuid=001005006001&pagesize=10)는 서울 지하철의 기존 가야금 중심 환승음을 대금 등 여러 악기로 바꾼 배경을 설명한다. 이를 참고해 게임의 도시철도용 창작곡에서는 대금의 지속음을 키우고 긴 음에는 소금 소리를 겹쳤다. 코레일용 창작곡은 자진모리 장단과 피리 소리를 사용한다. 다른 운영사에는 도시철도용 곡을 공통으로 적용한다.

[국악아카이브의 ‘풍년’ 음원 자료](https://archive.gugak.go.kr/portal/detail/searchAudioDetail?clipid=48039&recording_type_code=A&system_id=AA)와 [국립국악원 저작권 정책](https://www.gugak.go.kr/site/homepage/menu/viewMenu?menuid=001007002)을 확인했다. 게임용 편집과 재배포를 허용하는 조건을 확인하지 못해 실제 음원은 넣지 않았다. 위 보도자료의 공공누리 표시는 해당 보도자료에 대한 것이다.

### 옛 환승 음악 (설정의 '옛 환승 음악')

설정에서 '옛 환승 음악'을 켜면 2000년대 운영사가 쓰던 클래식 환승곡을 우리 합성기로 직접 연주한다. 기본값은 꺼짐이며 위의 창작곡을 그대로 쓴다. 녹음 음원은 쓰지 않았다. 음표는 Mutopia Project에서 퍼블릭 도메인으로 공개한 LilyPond 판본에서 옮겼다.

| 게임에서 쓰는 노선 | 곡과 사용 구간 | 작곡가 사망 연도 | 옛 사용처(자료) | 악보 판본 |
|---|---|---|---|---|
| 5~8호선, 인천 1호선 | 비발디 「조화의 영감」 Op. 3 제6번 가단조 RV 356, 1악장 Allegro, 못갖춘마디와 1~4마디 첫 부분 | 1741 | 서울도시철도공사 5~8호선(약 1999~2012), 인천지하철공사(1999~2004 무렵) | [Mutopia 2048](https://www.mutopiaproject.org/cgibin/piece-info.cgi?id=2048), Public Domain. 판본 머리말의 작품 번호는 RV 519로 적혀 있으나 6번 폴더의 가단조 곡이 RV 356이다 |
| 그 밖의 노선 | 모차르트 「아이네 클라이네 나흐트무지크」 K. 525, 3악장 Menuetto, 못갖춘마디와 1~6마디 | 1791 | 서울메트로·코레일 공동 운행 1·3·4호선(2009년 이전), 한국철도공사(2002~2010 무렵) | [Mutopia 2230](https://www.mutopiaproject.org/cgibin/piece-info.cgi?id=2230), Public Domain(원본 Breitkopf & Härtel 1883) |

사용처 근거:
- [객석, 2016-02-01 「지하철 환승 시 들려오는 국악곡, 어떤 음악인가요?」](https://auditorium.kr/2016/02/%EC%A7%80%ED%95%98%EC%B2%A0-%ED%99%98%EC%8A%B9-%EC%8B%9C-%EB%93%A4%EB%A0%A4%EC%98%A4%EB%8A%94-%EA%B5%AD%EC%95%85%EA%B3%A1-%EC%96%B4%EB%96%A4-%EC%9D%8C%EC%95%85%EC%9D%B8%EA%B0%80%EC%9A%94/): 2009년 이전 1·3·4호선은 모차르트 세레나데 13번 3악장 미뉴에트, 5~8호선은 비발디 「조화의 영감」 6번 가단조, 2호선은 휘파람새 소리.
- [일요신문, 2017-12-13 「지하철 환승음악의 모든 것」](https://www.ilyo.co.kr/?ac=article_view&entry_id=283914): 당시 5~8호선은 비발디 「조화의 영감」 제6번 1악장.
- [세계일보, 2025-02-27 「지하철 환승 음악의 추억」](https://www.segye.com/newsView/20250227515071): 2000년대 서울 환승 음악은 비발디 「조화의 영감」 6번 1악장.
- 운영사별 사용 연도(인천지하철공사, 한국철도공사의 모차르트 '소야곡' 2002~2010)는 [환승 음악 모음 게시글](https://m.cafe.daum.net/subdued20club/ReHf/4916016)의 목록뿐이라 확인 정도가 낮다.

넣지 않은 곡:
- 「얼씨구야」(김백찬, 2009)와 「풍년」(박경훈, 2023)은 작곡가가 생존한 현대 창작곡이라 저작권이 남아 있다. 녹음은 물론 채보해 연주하는 것도 작곡 저작물의 복제이므로 넣지 않았다. 위의 창작곡은 이 곡들의 선율을 쓰지 않는다.
- 인천지하철의 헨델 하프 협주곡(2004~2009 무렵)은 출처가 게시글 하나뿐이고 악보 판본을 찾지 못해 넣지 않았다. 2호선의 휘파람새 소리는 실제 녹음이었으므로 넣지 않았다.
- 2호선, 9호선, 공항철도 등 이 곡들을 쓰지 않았던 노선에는 모차르트 곡을 공통으로 쓴다. 이 대응은 게임의 선택이며 역사 기록이 아니다.

연주 방식: 바이올린(두 겹, 6센트 차이), 비올라, 첼로, 한 옥타브 아래 저음을 배음표 합성으로 낸다. 비발디는 4분음표 약 100, 모차르트는 4분음표 144로 연주한다. 스타카토와 분리 활은 음 길이를 줄여 나타냈다. 전주 길이, 음성 전 음량 감소, 마지막 8박의 사라짐, 실내 반사와 방송 스피커 대역 제한은 창작곡과 같아서 안내 방송의 시작 시각이 바뀌지 않는다. 원곡의 템포와 실제 차내 녹음의 편곡(악기 구성, 잘라 쓴 길이)은 확인하지 못했다.

## 역 안내

[나무위키 도시철도 안내방송 문서의 미러](https://www.namu.moe/w/안내방송/열차/대한민국/도시철도)에서 운영사별 순서를 확인하고, [충무로](https://www.youtube.com/watch?v=W9y8k-sH--8&t=14s), [천호](https://www.youtube.com/watch?v=9uSMD-8j2wE&t=20s), [당산](https://www.youtube.com/watch?v=q1swYL7S_g4&t=2s), [고색 종착](https://www.youtube.com/watch?v=Tjtx7o0xOv0&t=12s), [별내](https://www.youtube.com/watch?v=v3Qw3pJjHSM&t=6s) 차내 영상과 대조했다. [게임용 안내 문안](../src/seoul/announcement-scripts.ts)은 한국어와 영어를 각각 구성한다. 1·3·4호선은 운행표의 K·S 열차번호를 우선 참조하고, 5~8호선은 환승역을 미리 알린다. 9호선은 일반·급행에 따라 다음 정차역과 환승 문안을 달리한다. 부역명과 부가 안내는 일부 사례만 적용했고 GTX-A는 공통 문안을 사용한다.

[용산역 차내 영상](https://www.youtube.com/watch?v=TJTMMTs16fM&t=4s)에서 한국어 역명은 약 4.7초부터, 영어 역명은 [약 18초부터](https://www.youtube.com/watch?v=TJTMMTs16fM&t=18s) 나온다. [노량진역 과거 안내 영상](https://www.youtube.com/watch?v=RoCI8fz_qEY&t=40s)의 영어 안내는 문 방향을 먼저 말한 뒤 9호선 환승을 알린다. 시뮬레이터에서는 오래된 영상의 행선지를 그대로 읽지 않고 이번 운행의 정차역, 출입문 방향, 환승 연결과 분기 방향을 조회한다.

환승역 안내는 기본 배속에서 3.4초간 전주를 들려준다. 한국어가 시작될 때 배경 음악의 음량을 줄이고 8초에 끝낸다. 영어는 한국어 종료 이벤트로부터 180 ms 뒤에 요청한다. 구로·금천구청·병점·가좌·강동에서는 분기 전 진행 방향에서 다른 방면을 알린다.

2배속과 4배속에서는 전주를 각각 약 1.42초와 0.90초로 줄이고 배경 음악도 그 시점에 맞춰 낮춘다. 역명 반복과 역번호 낭독을 생략하고 정차역, 종착 여부, 문 방향, 환승과 분기 안내를 우선한다. 환승 음악의 음량은 재생 중에도 설정을 따르며, 기기 음성 합성기의 음량은 다음 발화부터 변경된다.

### 음성 선택과 자막

역명, 행선지, 환승 안내를 포함한 영어 문장은 기기의 영어 음성으로 읽는다. 영문 역명의 `Nat'l`, `Int'l`, `Univ.`는 각각 National, International, University로 풀어 쓴다. 영어 문장을 읽기 직전에 브라우저의 [음성 목록](https://developer.mozilla.org/en-US/docs/Web/API/SpeechSynthesis/getVoices)을 다시 조회한다. 기기에 설치된 음성을 우선하고, 미국 영어 외에도 영국·호주 영어 등 제공되는 영어 음성을 사용할 수 있다. 선택한 [음성](https://developer.mozilla.org/en-US/docs/Web/API/SpeechSynthesisUtterance/voice)과 해당 음성의 [언어 태그](https://developer.mozilla.org/en-US/docs/Web/API/SpeechSynthesisUtterance/lang)를 함께 지정한다.

브라우저가 처음에 빈 목록을 반환하면 최대 900 ms, 목록에 해당 언어가 빠져 있으면 최대 250 ms 동안 [목록 갱신](https://developer.mozilla.org/en-US/docs/Web/API/SpeechSynthesis/voiceschanged_event)을 기다린다. 발화 전에 오류가 나면 같은 언어의 다른 음성으로 한 번만 재시도한다. 시스템 기본 음성에 맡기면 한국어 음성으로 영어 문장을 읽을 수 있어 음성 지정을 생략하지 않는다.

음성이 없거나 재시도가 실패하면 해당 언어를 자막으로 표시한다. 시작 응답이 없으면 최대 1.8초 뒤에 자막으로 전환한다. 한국어를 사용할 수 없을 때는 영어 음성이 있으면 문 닫힘도 영어로 알린다. 음성 합성 자체가 없으면 역 안내 두 언어를 함께 표시한다. 각 자막에는 화면 낭독기가 언어를 구분할 수 있도록 `lang`을 지정한다. 음소거, 일시 정지 또는 운행 종료 시 자막과 대기하던 언어 전환, 재시도를 취소한다. 기기별 발화 시간과 재생 중 배속 전환에 따라 다음 방송이 앞 방송을 중단할 수 있다.

## 확인 방법

`node --test tests/traction-audio.test.mjs`로 1호선 편성별 주파수, 회생제동 개방 전후의 출력 파형과 밸브음, 객실별 압력 전달 및 다른 노선의 합성 출력을 검사한다.

Chrome에서 `RailAudio`에 18km/h, 두 번째 객차, 지상 직선, 음량 1 조건을 입력하고 48kHz 출력에 8,192점 주파수 분석을 적용했다. 312025의 P5에서는 약 1,301Hz, B4에서는 약 1,400Hz가 두드러졌다. 같은 B4에서 회생제동을 개방하면 1,400Hz 부근이 약 26dB 줄었다. 같은 조건의 P5에서 312014는 1,330Hz, 311047은 926Hz, 5111은 621Hz 부근이 두드러졌다. 이 값은 합성 출력의 비교치이며 실제 객실의 음압은 측정하지 않았다.

`node --test tests/audio.test.mjs tests/seoul-audio.test.mjs tests/seoul-operation.test.mjs tests/seoul-verge-pa.test.mjs tests/pa-playback.test.mjs tests/announcement-scripts.test.mjs`로 배속별 경고음 주파수, 음성 선택·취소와 대체 자막, 분기 방향, 환승곡 감쇠와 공용 믹서 동작을 확인한다. 38개 운행 계통의 기본·2배·4배속 역 안내와 행선 안내에 한글이 섞이지 않는지 영문 문안을 검사한다.

한국어·영어 음성이 설치된 기기에서 `npm run dev` 실행 후 `node tests/pa-playback.browser.mjs`로 용산 출발 인천행과 노량진 환승 안내를 시험한다. 브라우저 실행 파일은 `CHROME` 환경 변수로 지정할 수 있다. 이 검사는 3D 렌더링을 끄고 운행 데이터와 오디오 모듈을 실행한다. 실제 브라우저 음성 합성기의 언어, 음성 이름과 발화 시작·종료 이벤트를 기록하며 스피커에서 나온 발음의 자연스러움은 평가하지 않는다.

macOS Chrome에서 이 검사를 실행했을 때 인천행 출발 안내는 유나(`ko-KR`)가 끝난 약 189 ms 뒤에 Samantha(`en-US`)가 시작했다. 노량진 접근 안내는 두 음성 사이의 간격이 약 183 ms였다. 영어 음성으로 역명, 역번호, 왼쪽 출입문과 9호선 환승을 한 문단으로 전달했다.

macOS Chrome에서 용산 출발 인천행 1호선을 기본 배속으로 실행하고 문 닫기와 노량진 접근 이벤트를 발생시켜 측정했다. 한국어 음성은 유나, 영어는 Samantha였다. 출입문 방송은 명령 후 약 0.02~1.81초, 노량진 한국어는 접근 이벤트 후 약 3.44~12.96초, 영어는 약 13.15~21.75초에 재생됐다. AudioWorklet 출력의 4096점 분석에서 경고음 피크는 538 Hz 부근에 나타났다. 음성 엔진과 기기 상태에 따라 실측 시간은 달라진다.
