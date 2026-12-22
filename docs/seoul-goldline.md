# 김포골드라인 지하역

구래(G101)부터 김포공항(G109)까지 아홉 역의 천장, 벽, 바닥, 조명을 역마다 따로 적는다. 값은 [`goldline.ts`](../src/scene/stations/goldline.ts), 그리는 코드는 [`fitout.ts`](../src/scene/stations/fitout.ts)에 있다. 양촌(G100)은 지상역이라 아래에 따로 적는다. 사진은 저장소에 두지 않고 출처만 적는다.

아래는 모두 **사진 추정**이다. 안전문 구조, 전광판의 글, 계단의 치수는 **공용 모델**이다. 도면으로 잰 값은 없다.

| 역 | 승강장 | 천장과 조명 | 벽과 바닥 |
|---|---|---|---|
| 구래 | 섬식, 양 끝에 개표기 | 물결 모양으로 솟은 가운데와 간접등, 매달린 타원 | 짙은 회색 안내 기둥, 세로로 놓인 짙은 바닥 띠 |
| 마산 | 상대식 | 평천장, 정사각 등 두 줄 | 좁고 긴 세로 판, 엇갈린 짙은 바닥 띠 |
| 장기 | 상대식 | 움푹한 가운데의 가로등, 접힌 벽 윗단 | 큰 판, 엇갈린 짙은 바닥 띠 |
| 운양 | 상대식 | 볼트 천장, 양옆 정사각 등 | 검은 세로 골판, 엇갈린 짙은 바닥 띠 |
| 걸포북변 | 상대식 | 안전문 앞 검은 루버 속 가로등과 둥근 등 | 엇갈려 쌓은 판, 나무 벽감 |
| 사우 | 상대식 | 끊기지 않는 한 줄 등, 안전문 앞 둥근 등 | 엇갈려 쌓은 판, 나무 벽감 |
| 풍무 | 상대식 | 안전문 위 간접등, 벽 쪽 밝은 루버 | 베이지 판, 짙은 정사각 타일 |
| 고촌 | 상대식 | 가운데 정사각 등, 양옆 둥근 등, 벽 위 간접등 | 엇갈려 쌓은 판, 가로지르는 짙은 띠 |
| 김포공항 | 상대식 | 고촌과 같은 짜임 | 회갈색 바닥, 가로지르는 짙은 띠 |

공통으로 안전문은 흰 틀과 짙은 녹색 유리이고, 문 위에 금색 선과 역명이 있다. 문 위의 골 진 흰 판은 천장까지 기울어 올라간다. 벽에는 점선 노선이 있는 밝은 역명판이 붙고, 검은 양 끝에 나무 좌판을 얹은 의자가 놓인다.

구래와 김포공항의 승강장 형식은 예전 자료에서 서로 바뀌어 있었다. 구래는 안전문이 양쪽에 있는 사진과 역사 점자 안내도로, 김포공항은 한쪽이 벽인 사진으로 바로잡았다.

## 역 사이의 굴

[`goldline-tunnel.ts`](../src/scene/goldline-tunnel.ts)가 그린다. 근거는 [운전실 뒤쪽 영상](https://www.youtube.com/watch?v=ptJN14apaVc)의 549~2,463초이다. 뒤를 보고 찍은 영상이라 좌우가 진행 방향과 반대다.

- 양촌에서 구래까지는 기둥 없는 상자 굴이다. 구래부터 김포공항까지는 두 선로가 한 아치 안에 들어간다. 역 앞뒤에서만 기둥이 선 상자로 바뀐다(영상 확인).
- 두 선로 사이에는 높은 점검 통로와 세로 살 난간이 이어진다. 도상에는 침목이 없고, 벽에는 케이블 선반이 두 줄 있다(영상 확인).
- 아치 높이 5.65 m, 통로 높이 0.83 m, 난간 1.2 m, 등 간격 9 m(영상에서는 자리마다 7~20 m), 역 가운데에서 잰 상자의 길이 52 m(구래는 양촌 쪽 240 m, 마산 쪽 165 m)는 화면에서 어림한 값이다.
- 풍무 앞과 김포공항 앞의 건넘선에서는 통로와 난간이 끊긴다(영상 확인, 자리는 약 50 m까지 어긋날 수 있음). 건넘선은 하나씩이고, 양촌 쪽에서 볼 때 김포공항행 선로에서 양촌행 선로로 넘어간다. 두 곳 다 뒤를 찍은 영상에서 방향을 읽었다. 길이 48 m와 침목 간격은 추정이다.
- 덮개를 씌운 제3궤조는 본선 굴에서 벽 쪽에 있고, 상대식 승강장 앞뒤에서 두 선로 사이로 옮겨 간다(영상 확인). 옮겨 가는 자리는 굴 모양이 바뀌는 곳으로 두었다.
- 영상에서는 벽 등이 굴 전체를 고르게 밝힌다. 실제 광원 수를 늘리지 않고 콘크리트 바로 안쪽에 더하기 합성 면을 한 겹 두어 등빛을 나타낸다.

## 양촌(G100)

하나뿐인 지상역이다. 낮은 금속판 건물이 승강장마다 하나씩 서고 두 선로 위는 하늘로 열려 있다. 모델은 [`yangchon.ts`](../src/scene/stations/yangchon.ts)이며 치수는 모두 **사진 추정**이다.

- 천장: 골판 지붕 아래 흰 보와 전선받이, 매달린 줄등 두 줄. 안전문 위 흰 판이 천장까지 기울어 올라간다.
- 벽: 절반은 바닥부터 창, 절반은 흰 판. 흰 판 쪽에 개표기와 녹색 유리 출입칸이 있다.
- 양 끝: 위에 작은 창이 있는 유리벽. 기둥은 흰 네모 기둥이고 발치에 검정·노랑 띠를 둘렀다.
- 역명판: 금색 틀의 밝은 상자를 벽 앞에 매달았다.
- 만들지 않은 것: 두 승강장을 잇는 지하 통로와 그 계단, 2번 출구의 검은 지붕.

사진: [승강장](https://commons.wikimedia.org/wiki/File:%EC%96%91%EC%B4%8C%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.png), [역명판](https://commons.wikimedia.org/wiki/File:Yangchon_Station3.JPG), [창가와 출입구](https://m.blog.naver.com/digmon2001/221762249365), [선로 쪽 외관](https://m.blog.naver.com/jihwan090428/221662291652), [눈 온 날의 주행 영상](https://www.youtube.com/watch?v=ptJN14apaVc&t=552s)

## 바닥 표시와 공기청정기

마산과 장기는 문마다 파란 대기 표시 두 장, 운양은 옅은 파란 표시, 풍무는 남색 줄을 둔다. 사진의 글자는 옮기지 않고 화살표만 그렸다. 마산, 장기, 운양, 걸포북변의 벽 앞에는 흰 공기청정기가 있다. 표시의 길이와 청정기의 자리는 사진에서 어림했다. 모두 떼거나 옮길 수 있는 물건이라 지금과 다를 수 있다.

## 알고 있는 차이

- 승강장 폭은 자료가 없어 상대식 5.8 m, 섬식 9 m를 쓴다. 구래와 김포공항은 사진에서 더 넓어 보인다.
- 에스컬레이터가 있는 끝은 사진의 방향으로 정했다. 정확한 시작 위치와 대수는 확인하지 못했다.
- 구래의 개찰구 너머 계단은 유리 칸막이 뒤로 생략했다.

## 사진

- 구래: [승강장](https://commons.wikimedia.org/wiki/File:%EA%B5%AC%EB%9E%98%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.png), [승강장과 점자 안내도](https://m.blog.naver.com/digmon2001/221762268236)
- 마산: [승강장](https://commons.wikimedia.org/wiki/File:%EA%B9%80%ED%8F%AC%EB%A7%88%EC%82%B0%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.png), [승강장과 안전문](https://m.blog.naver.com/qkrtmdwns0x/221682821581)
- 장기: [승강장](https://commons.wikimedia.org/wiki/File:%EC%9E%A5%EA%B8%B0%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.png), [승강장과 안전문](https://m.blog.naver.com/qkrtmdwns0x/221682779655)
- 운양: [승강장](https://commons.wikimedia.org/wiki/File:%EC%9A%B4%EC%96%91%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.png), [역명판](https://commons.wikimedia.org/wiki/File:Unyang_Station3.JPG), [승강장과 안전문](https://m.blog.naver.com/qkrtmdwns0x/221682774921)
- 걸포북변: [승강장](https://commons.wikimedia.org/wiki/File:%EA%B1%B8%ED%8F%AC%EB%B6%81%EB%B3%80%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.png), [승강장과 벽감](https://m.blog.naver.com/digmon2001/221762231401)
- 사우: [승강장](https://commons.wikimedia.org/wiki/File:GimpoGoldline-Sau_Station-Platform.jpg), [벽감과 역명판](https://commons.wikimedia.org/wiki/File:Sau_Station3.JPG), [안전문 앞 조명](https://m.blog.naver.com/qkrtmdwns0x/221682762136)
- 풍무: [승강장](https://commons.wikimedia.org/wiki/File:%ED%92%8D%EB%AC%B4%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.png), [역명판](https://commons.wikimedia.org/wiki/File:Pungmu_Station.jpg), [승강장 양쪽](https://m.blog.naver.com/digmon2001/221761036233)
- 고촌: [승강장](https://commons.wikimedia.org/wiki/File:%EA%B9%80%ED%8F%AC%EA%B3%A0%EC%B4%8C%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.png), [승강장과 안전문](https://m.blog.naver.com/digmon2001/221761026422)
- 김포공항: [역명판 2026-06](https://commons.wikimedia.org/wiki/File:20260618_%EA%B9%80%ED%8F%AC_%EB%8F%84%EC%8B%9C%EC%B2%A0%EB%8F%84_%EA%B9%80%ED%8F%AC%EA%B3%B5%ED%95%AD%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg), [승강장과 안전문](https://m.blog.naver.com/digmon2001/221761026422)
