# 경의중앙·수인분당·경춘선 지상 승강장의 공용 부품

세 노선의 지상역이 함께 쓰는 지붕, 의자와 문 앞 점자블록의 규칙이다. 역마다 두세 장씩 승강장 사진을 모아 공통으로 보이는 것만 넣었다. 코드는 [openStation.ts](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/openStation.ts)와 [platform-finish.ts](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/platform-finish.ts)에 있다. 색은 [역별 자료](seoul-station-survey.md)와 [방향별 자료](seoul-platform-details.md)를 따른다.

치수는 모두 **사진 추정**이다. 안전문 문짝 높이와 기둥 간격을 기준으로 읽었다.

| 부분 | 적용 | 근거 사진 |
|---|---|---|
| 지붕 안쪽 | 골이 약 0.2 m 간격으로 비탈을 따라 내려가는 강판. 그 아래로 승강장을 따라 가는 중도리 여섯 줄이 지난다. | [야목](https://commons.wikimedia.org/wiki/File:Yamok_Station_20191124_162342.jpg), [신원](https://commons.wikimedia.org/wiki/File:K131_Sinwon_03.jpg), [청평](https://commons.wikimedia.org/wiki/File:%EC%B2%AD%ED%8F%89%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.png) |
| 보 | 기둥 위에서 만나 양쪽으로 낮아지는 H형강 두 개. 기둥 간격 약 7.3 m는 기존 공용 모형 값이다. | [아신](https://m.blog.naver.com/stculture09/221893452970), [퇴계원](https://commons.wikimedia.org/wiki/File:Toegyewon_Station%2C_Gyeonggi-do_Korea_5.jpg) |
| 의자 | 등받이 없는 두꺼운 나무판, 금속 받침 두 개와 낮은 팔걸이 한 쌍 | [야목](https://m.blog.naver.com/qkrtmdwns0x/222104119676), [신원](https://m.blog.naver.com/qkrtmdwns0x/222829222377) |
| 문 앞 점자블록 | 노란 줄 가운데 문 폭만큼 붉은 돌기판과 짙은 화살표 | [월곶](https://commons.wikimedia.org/wiki/File:Q547111_Wolgot_A02.jpg), [퇴계원](https://commons.wikimedia.org/wiki/File:Toegyewon_Station%2C_Gyeonggi-do_Korea_1.jpg) |
| 바닥 | 밝은 석재 무늬를 윤기 없이 쓴다. | [야목](https://commons.wikimedia.org/wiki/File:Yamok_Station_20191124_162342.jpg) |

청량리·왕십리·백마·덕소·도농·죽전은 위층 바닥 아래에 마감 천장이 있어 골판 지붕을 쓰지 않는다. 수인선의 휜 지붕과 응봉·옥수·갈매·천마산처럼 따로 만든 지붕도 바꾸지 않는다. 역마다 다른 지붕 곡선, 채광창의 자리와 기둥 줄 수는 아직 이 공용 모형에 들어 있지 않다.

## 열차가 서지 않는 쪽의 난간

섬식 승강장 두 개에 선로가 넷인 역 가운데 열세 곳은 전동차가 서는 쪽에만 안전문이 있다. 반대쪽 가장자리에는 출입문 자리마다 끊긴 스테인리스 난간이 선다. 안쪽과 바깥쪽 가운데 어느 선로에 서는지는 이 사진들만으로 정하지 않았다. 난간은 역의 선로 배치 값에 따라 서지 않는 쪽에 놓인다. 난간 높이 1.16 m와 가로대 간격은 옆의 안전문을 기준으로 한 사진 추정이다. 사진 한 장으로는 두 승강장을 다 볼 수 없어 반대쪽 승강장도 같은 모양으로 두었다.

자료는 [platform-finish.json](../native/metal/src/port/data/platform-finish.json)의 `through`이다. 사진으로 확인하지 못한 역은 양쪽 안전문을 그대로 둔다.

| 역 번호 | 역 | 서지 않는 쪽 가장자리 | 사진 |
|---|---|---|---|
| K129 | 운길산 | 관 난간 | [1](https://m.blog.naver.com/sykongpocket/221211154875) |
| K131 | 신원 | 관 난간 | [1](https://m.blog.naver.com/qkrtmdwns0x/222829222377) |
| K136 | 원덕 | 관 난간 | [1](https://m.blog.naver.com/qkrtmdwns0x/222829420816) |
| K333 | 월롱 | 관 난간 | [1](https://commons.wikimedia.org/wiki/File:%EC%9B%94%EB%A1%B1%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.png) |
| K334 | 파주 | 관 난간 | [1](https://commons.wikimedia.org/wiki/File:Paju-pf.jpg) |
| K130 | 양수 | 녹색 판을 끼운 난간 | [1](https://m.blog.naver.com/qkrtmdwns0x/222829171496) |
| K133 | 아신 | 녹색 판을 끼운 난간 | [1](https://m.blog.naver.com/stculture09/221893452970) |
| P126 | 사릉 | 불투명 유리를 끼운 난간 | [1](https://m.blog.naver.com/sykongpocket/221173738332) |
| P128 | 평내호평 | 관 난간 | [1](https://blog.hamatokotan.com/station/kr/pyeongnaehopyeong/) |
| P130 | 마석 | 관 난간 | [1](https://commons.wikimedia.org/wiki/File:20240921_%EB%A7%88%EC%84%9D%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| P131 | 대성리 | 관 난간 | [1](https://blog.hamatokotan.com/station/kr/daeseongri/) |
| P134 | 가평 | 관 난간 | [1](https://blog.hamatokotan.com/station/kr/gapyeong/) |
| P137 | 강촌 | 관 난간 | [1](https://m.blog.naver.com/cho040705/221764486737) |

## 낮 조명

경의중앙선과 경춘선의 낮 사진에서는 승강장 형광등이 꺼져 있거나 거의 보이지 않는다. 두 노선의 지상 승강장 조명은 낮에 어두운 관으로 보이고, 해 질 무렵과 밤에 켜진다. 켜지는 시각은 확인한 값이 아니다.

청량리 승강장 기둥은 알갱이를 뿌린 화강석 칠이다. 허리 아래는 연어색, 위는 연한 색이고 두 칠은 거의 같은 면에서 만난다([기둥](https://m.blog.naver.com/ianhan/223146018223), [승강장](https://m.blog.naver.com/correctgame/224279755597)). 경계 높이 1.4 m는 추정이다.

## 용산~청량리와 양원의 의자, 방면판

경의중앙선 승강장에 놓은 물건이다. 자리는 역의 기둥 칸을 따르며, 몇 번째 칸인지는 대부분 추정이다. 코드는 [rail_sites.rs](../native/metal/src/port/scene/props/rail_sites.rs)에 있다.

| 역 | 의자 | 사진 |
|---|---|---|
| 이촌, 서빙고, 한남, 응봉 | 두꺼운 나무판, 가운데 양쪽에 손잡이 하나씩 | [이촌](https://commons.wikimedia.org/wiki/File:Korail-K111-Ichon-station-platform-20191022-150948.jpg), [서빙고](https://m.blog.naver.com/qkrtmdwns0x/222639376720), [한남](https://m.blog.naver.com/qkrtmdwns0x/222639386325), [응봉](https://m.blog.naver.com/qkrtmdwns0x/222639445126) |
| 옥수 | 옅은 다리에 얹은 얇은 나무판 | [옥수](https://commons.wikimedia.org/wiki/File:Oksu_Station_%28Gyeongui_Jungang_Line%29_20220430_002.jpg) |
| 왕십리 | 폭 약 0.75 m(추정), 양쪽에서 앉는 의자 | [1](https://commons.wikimedia.org/wiki/File:20260719_%EA%B2%BD%EC%9D%98%EC%A4%91%EC%95%99%EC%84%A0_%EC%99%95%EC%8B%AD%EB%A6%AC%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [2](https://commons.wikimedia.org/wiki/File:Q17184_Wangsimni_A04.JPG) |
| 청량리 | 금속판 두 개에 얹은 나무판 하나 | [청량리](https://m.blog.naver.com/qkrtmdwns0x/222616703552) |
| 양원 | 손잡이 없는 무늬 나무판, 쇠 다리 두 개. 판에 뚫린 홈은 넣지 않음 | [양원](https://m.blog.naver.com/qkrtmdwns0x/222837119538) |
| 경춘선 신내, 별내, 퇴계원, 사릉, 금곡, 평내호평 | 두꺼운 나무판, 가운데 양쪽에 손잡이 하나씩 | [신내](https://blog.hamatokotan.com/station/kr/sinnae/), [별내](https://m.blog.naver.com/qkrtmdwns0x/223559869677), [퇴계원](https://commons.wikimedia.org/wiki/File:20240921_%ED%87%B4%EA%B3%84%EC%9B%90%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [사릉](https://m.blog.naver.com/qkrtmdwns0x/222945513293), [금곡](https://m.blog.naver.com/qkrtmdwns0x/222902753431), [평내호평](https://m.blog.naver.com/qkrtmdwns0x/221325037693) |
| 경춘선 마석, 대성리, 청평, 상천, 굴봉산 | 위와 같음 | [마석](https://m.blog.naver.com/qkrtmdwns0x/222657253477), [대성리](https://m.blog.naver.com/qkrtmdwns0x/222904282664), [청평](https://m.blog.naver.com/qkrtmdwns0x/222904294632), [상천](https://m.blog.naver.com/qkrtmdwns0x/222904306597), [굴봉산](https://m.blog.naver.com/qkrtmdwns0x/222879416828) |
| 경춘선 가평, 백양리, 강촌, 김유정, 남춘천, 춘천 | 같은 나무판에 손잡이 없음 | [가평](https://m.blog.naver.com/qkrtmdwns0x/222904320625), [백양리](https://m.blog.naver.com/qkrtmdwns0x/222879423214), [강촌](https://m.blog.naver.com/qkrtmdwns0x/222879431227), [김유정](https://m.blog.naver.com/qkrtmdwns0x/222879453554), [남춘천](https://m.blog.naver.com/qkrtmdwns0x/222879460897), [춘천](https://m.blog.naver.com/qkrtmdwns0x/221266955420) |

매다는 방면판은 용산, 이촌, 옥수, 왕십리에 있다. 행선은 사진에서 읽었다([용산](https://sta.nuttari.net/overseas/korea/gyeongbu/yongsan), [이촌](https://m.blog.naver.com/qkrtmdwns0x/222786939414), [옥수](https://sta.nuttari.net/overseas/korea/gyeongwon/oksu), [왕십리](https://commons.wikimedia.org/wiki/File:20260719_%EA%B2%BD%EC%9D%98%EC%A4%91%EC%95%99%EC%84%A0_%EC%99%95%EC%8B%AD%EB%A6%AC%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg)). 다만 용산 2번의 행선과 이촌 2번의 역 이름은 읽을 수 있는 사진이 없어 노선 순서로 정한 추정이다. 운영사 마크 대신 글자만 쓴다.

왕십리 자판기 세 대의 양끝에는 [보관함](https://m.blog.naver.com/qkrtmdwns0x/222624363301)이 하나씩 있다. 사진 한 장으로 정했다.

## 왕십리 계단 위의 대합실

경의중앙선과 수인분당선 두 섬의 계단 위로 천장, 들보와 건물 바닥을 뚫고, 건물 속에 대합실을 둔다. 치수는 [gyeongwon_station.rs](../native/metal/src/port/scene/gyeongwon_station.rs)의 `WANG_ROOM`, `WANG_SIDES`, `WANG_FLOOR`, `WANG_WELL`에 있다. 평면의 크기와 자리는 모두 **추정**이며 실측 자료는 없다.
