# 운영사의 이름과 마크

앱과 저장소에는 운영사의 실제 이름과 마크를 넣지 않는다. 처음에는 "서울지하철", "수도권 전철"과 노선 이름을 쓰고, 마크 자리는 비워 차체의 도장이나 표지의 바탕이 이어지게 한다. 사용자는 설정의 "이름과 마크"에서 이름을 고치고 자기 그림을 넣는다. 노선의 색과 번호, 역 이름, 행선지, 차량 번호, KTX·무궁화호 같은 열차 종별은 그대로 쓴다.

## 코드

이름과 마크는 `native/metal/src/port/operators.rs`에서만 받는다.

| 이름 | 하는 일 |
|---|---|
| `Operator` | 운영사 또는 도장의 종류. 처음 이름(`plain`)과 설정에 보일 설명(`what`)이 함께 있다 |
| `Slot` | 그림 자리 넷: 마크, 글자 마크와 각각의 어두운 바탕용. 비어 있으면 가까운 자리의 그림을 쓴다 |
| `ko`, `en`, `with_object` | 지금의 이름. 안내방송은 조사를 맞춘 `with_object`를 쓴다 |
| `symbol`, `word`, `names` | 표지, 화면처럼 `Pen`으로 그리는 자리. 그림이 없으면 `symbol`은 아무것도 그리지 않고 `word`는 이름을 보통 글꼴로 적는다 |
| `paint` | 차체의 면에 붙는 자리. 그림이 없으면 아무것도 그리지 않는다 |
| `sign` | 거리의 간판. 지어낸 글을 주면 지금 쓸 글과, 프리셋이 정했는지를 돌려준다. 글이 여럿이면 `\|`로 나눈다 |
| `install`, `edition` | 프리셋을 바꾸고, 바뀐 횟수를 알린다. 그려 둔 표지를 다시 쓰는 곳은 `edition`을 견준다 |

새 표지나 차량에 운영사의 이름이 필요하면 글자를 직접 적지 말고 이 함수를 부른다.

편의점, 카페, 상가처럼 거리에 있는 큰 상호도 앱에는 지어낸 이름만 둔다. 카페와 빵집 열네 곳은 `scene/korean_cafes.rs`의 `FINISHES`에, 가게 자료에서 이름을 바꾸는 표는 `scripts/seoul/shopfronts.py`의 `HOUSES`에 있다. 다른 전국 체인 382곳은 같은 폴더의 `shop-chains.tsv`에 있고, 동네 가게의 이름은 공개 자료 그대로 쓴다. 회사의 도안(별 모양 배지, 줄무늬 띠)은 프리셋이 그 간판의 글을 정했을 때만 그린다.

## 프리셋 파일

확장자는 `.railmarks`이고 내용은 UTF-8 JSON이다. 그림은 PNG를 base64로 담는다. 모든 항목은 빼도 되며, 빠진 이름은 처음 이름이 된다.

```json
{
  "format": "railmarks", "version": 1, "name": "프리셋 이름",
  "operators": {
    "city": { "ko": "한빛도시철도", "en": "Hanbit City Rail", "marks": { "symbol": "iVBORw0…" } }
  },
  "signs": { "골목커피": "가온커피|GAON COFFEE|G" }
}
```

`signs`의 왼쪽은 앱에 든 지어낸 간판의 글 그대로, 오른쪽은 그 자리에 쓸 글이다. 카페는 이름, 작은 글, 배지의 차례다.

운영사의 이름표(`city`, `rail`, `nine` …)는 `operators.rs`의 표에, 자리의 이름표는 `symbol`, `symbolOnDark`, `word`, `wordOnDark`에 있다. 보기 파일은 [example.railmarks](../../native/metal/scripts/example.railmarks)이며 회사도 마크도 지어낸 것이다. `native/metal/scripts/example-names.py`로 다시 만든다.

밖에서 온 파일은 믿지 않는다.

- 파일 24 MB, 그림 하나 2 MB, 한 변 4096픽셀, 이름 40자까지다. 크기는 압축을 풀기 전에 머리에서 읽는다.
- 그림 하나라도 읽을 수 없으면 파일 전체를 받지 않고 쓰던 이름을 그대로 둔다.
- 간판은 500개, 글은 40자까지다.
- 모르는 운영사와 자리는 지나간다. 파일에 경로를 적는 자리는 없고, 적혀 있어도 읽지 않는다.

앱은 설정 파일 옆 `names` 폴더에 프리셋을 40개까지 둔다. 그림은 이 폴더와 사용자가 내보낸 파일에만 있고 문제 신고에는 붙지 않는다. `.gitignore`는 보기 파일을 뺀 모든 `.railmarks`를 막는다.

그림을 비교할 때는 환경 변수 `SEOUL_NAMES`에 프리셋 파일의 경로를 준다.

## 검사

```sh
native/metal/scripts/check-names.py                      # 저장소의 자료
native/metal/scripts/check-names.py '서울 지하철.app'    # 만든 앱
```

실행 파일은 기호를 뗀 뒤 UTF-8과 UTF-16으로 찾고, 묶인 gzip은 풀어서 본다. 남은 이름이 있으면 실패한다. 출처와 이용 조건을 적은 문서는 회사 이름을 밝혀야 하므로 보지 않는다.

## 출발 화면의 열차 그림

`native/assets/art/seoul/*.webp`에도 차체가 나온다. 도장이나 마크의 자리를 바꾸면 `render/web/examples/portraits.rs`로 36장을 다시 그린다. 이 그림들은 프리셋을 따라 바뀌지 않고 늘 마크 없는 차체를 보인다.
