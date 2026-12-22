# GTX-A 지하 승강장

아홉 역은 [역별 값](../src/scene/stations/gtx.ts)과 [공용 지하 승강장 모듈](../src/scene/stations/fitout.ts)로 만든다. 안전문은 흰 머리판 아래에 분홍빛 자주색 띠를 두르고 문 양옆 기둥도 같은 색으로 칠했다. 문 아래쪽에는 노란 경고 띠가 있다.

| 역 | 사진에서 확인한 모습 | 근거 |
|---|---|---|
| 운정중앙 | 문 위의 끊김 없는 조명, 계단 앞 나무색 살 천장. 벽 아래쪽 판은 한 단 어둡다. | [승강장](https://commons.wikimedia.org/wiki/File:20241230_%EC%9A%B4%EC%A0%95%EC%A4%91%EC%95%99%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [역명판](https://commons.wikimedia.org/wiki/File:20241230_%EC%9A%B4%EC%A0%95%EC%A4%91%EC%95%99%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) |
| 킨텍스 | 같은 형식. | [승강장](https://commons.wikimedia.org/wiki/File:20241230_%ED%82%A8%ED%85%8D%EC%8A%A4%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [역명판](https://commons.wikimedia.org/wiki/File:20241230_%ED%82%A8%ED%85%8D%EC%8A%A4%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) |
| 대곡 | 계단 옆에 주황색 소화 장비함과 노란 안내판이 있다. | [승강장](https://commons.wikimedia.org/wiki/File:20241230_GTX-A_%EB%8C%80%EA%B3%A1%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [역명판](https://commons.wikimedia.org/wiki/File:20241230_GTX-A_%EB%8C%80%EA%B3%A1%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) |
| 연신내 | 같은 형식. 살 천장이 더 굵다. | [승강장](https://commons.wikimedia.org/wiki/File:20241230_GTX-A_%EC%97%B0%EC%8B%A0%EB%82%B4%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [역명판](https://commons.wikimedia.org/wiki/File:20241230_GTX-A_%EC%97%B0%EC%8B%A0%EB%82%B4%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) |
| 서울역 | 윤이 나는 바닥에 천장 등이 비친다. 역명판은 먼저 만든 것을 쓴다. | [승강장](https://commons.wikimedia.org/wiki/File:20260627_GTX_A_%EC%84%9C%EC%9A%B8%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 수서 | 가운데 승강장 하나에 굵은 밝은 기둥이 있다. | [역명판](https://commons.wikimedia.org/wiki/File:20240330_gtx_%EC%88%98%EC%84%9C%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) |
| 성남 | 베이지색 벽판 위쪽이 천장으로 휘어진다. | [승강장](https://commons.wikimedia.org/wiki/File:20240330_%EC%84%B1%EB%82%A8%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [역명판](https://commons.wikimedia.org/wiki/File:20240330_%EC%84%B1%EB%82%A8%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) |
| 구성 | 세로로 골이 진 금속 벽과 검은 바닥. | [승강장](https://commons.wikimedia.org/wiki/File:20240704_GTX_%EA%B5%AC%EC%84%B1%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [벽과 바닥](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=4128), [역명판](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=4128) |
| 동탄 | 긴 줄 조명과 밝은 석재 바닥. | [승강장](https://commons.wikimedia.org/wiki/File:20260307GTX_A_%EB%8F%99%ED%83%84%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [역명판](https://commons.wikimedia.org/wiki/File:20260307_GTX_A_%EB%8F%99%ED%83%84%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) |

역명판은 구간마다 다르다. 운정중앙~서울역은 말풍선 모양이고 수서~동탄은 자주색 테를 두른 긴 알약 모양이다. 두 형식 모두 다음 역은 밝게, 지나온 역은 흐리게 적는다. [역명판 모듈](../src/scene/stations/express-plaques.ts)에서 그린다.

천장 높이, 벽판 크기, 계단 자리는 안전문과 견주어 추정했다. 계단은 모든 역에서 가운데 양쪽에 둔다. 살 천장은 계단 앞 8 m에만 두었다. 성남의 휘어진 벽 윗부분과 연신내의 더 굵은 살은 아직 만들지 않았다.

## 본선 터널

[동탄→성남 운전실 영상](https://www.youtube.com/watch?v=SkpbnbSmwIE)을 5초 간격으로 130장 보고 나눴다. 동탄에서 구성을 지나 성남 쪽 4분의 3까지는 두 선로가 한 아치를 쓰고, 성남에 가까워지면 단선 원형 터널로 갈라진다. 갈라지는 자리에는 구멍 두 개가 난 막음벽을 세웠다. 옆 구멍은 검은 면으로만 막았다. 도상은 레일 밑 블록이 박힌 평평한 콘크리트다.

벽 등의 높이 1.9 m와 간격 16 m는 화면에서 어림한 값이고 원형 터널의 반지름은 공용 값이다. 수서~성남과 운정중앙~서울역은 앞을 찍은 영상을 확보하지 못해 단면은 공용 상자형을 유지했다. 운정중앙~서울역의 도상은 수서~동탄과 같다고 보고 맞춘 추정이다.
