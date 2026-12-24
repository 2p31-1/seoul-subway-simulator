# 데이터팩: 배포 방식 조사와 형식

2026-12-23 조사. 아직 만들지 않았다. 앱의 자료가 1 GB를 넘을 무렵 처음 낸다. 앱과 모든 팩을 설치한 크기의 합은 8 GB를 넘지 않는다.

## 배포 방식

Apple이 맡아 주는 Background Assets(Apple-Hosted, Managed)를 쓴다. 이 방식을 쓸 수 없는 iOS 17~25와 직접 배포하는 Mac 앱은 팩 없이 기본 모습으로 달린다.

| | 확인한 것 | 근거 |
|---|---|---|
| 지원 OS | iOS·iPadOS·macOS 26 이상 | [개요](https://developer.apple.com/help/app-store-connect/manage-asset-packs/overview-of-apple-hosted-asset-packs) |
| 배포 경로 | TestFlight와 App Store의 앱만. 직접 배포하는 Mac 앱에서는 쓸 수 없다 | [내려받기](https://developer.apple.com/documentation/backgroundassets/downloading-apple-hosted-asset-packs) |
| 한도 | 앱 하나에 합계 200 GB, 팩 200개. 팩마다 심사·시험할 수 있는 판 가운데 가장 큰 것으로 센다. 팩 하나의 한도는 문서에 없다 | [크기 한도](https://developer.apple.com/help/app-store-connect/reference/apple-hosted-asset-pack-size-limits) |
| 비용 | Apple Developer Program 회원 자격에 들어 있다 | 내려받기 문서 |
| 심사 | 앱과 따로 올린다. TestFlight 외부 시험과 App Store에 내려면 팩도 심사를 받는다 | [만들기](https://developer.apple.com/documentation/backgroundassets/creating-managed-asset-packs) |
| 받기 | `onDemand`는 앱이 부를 때만 받는다. 진행률, 취소, 지우기(`remove`)가 있다 | 내려받기 문서, [AssetPackManager](https://developer.apple.com/documentation/backgroundassets/assetpackmanager) |
| 시험 | Xcode의 모의 서버로 올리지 않고 시험한다. 인증서를 만들어야 한다 | [시험](https://developer.apple.com/documentation/backgroundassets/testing-asset-packs-locally) |

확인하지 못한 것:

- 갱신할 때 바뀐 조각만 받는지는 문서에서 찾지 못했다. 팩 전체를 다시 받는다고 보고, 자주 바뀌는 자료와 드물게 바뀌는 자료를 다른 팩에 둔다.
- 멈춘 곳부터 이어받는지, 셀룰러에서 시스템이 막는지도 문서에 없다. 앱이 받기 전에 망의 종류와 크기를 보고 묻는다. 기기에서 확인해야 한다.
- 앱의 최소 버전은 iOS 17이다. 17~25에서는 이 방식의 팩을 받을 수 없다.

직접 배포하는 Mac 앱과 iOS 17~25에도 팩을 주려면 다른 자리가 필요하다. GitHub Releases는 [파일 하나가 2 GiB 미만, 릴리스 하나에 1,000개까지이고 전체 크기와 전송량에는 한도가 없다](https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases). 비용은 들지 않는다. 같은 팩을 압축해 올리고 앱이 해시를 확인하며 받는 방식이면 된다. 지금은 쓰지 않는다.

나중에 자리를 더할 수 있게, 받는 코드는 아래 네 가지만 하는 인터페이스 뒤에 둔다. 팩을 확인하고 여는 코드는 폴더의 경로만 받고 어디서 왔는지 모른다.

| 하는 일 | Apple 호스팅에서 |
|---|---|
| 있는 팩과 크기의 목록 | 앱에 든 목록과 `AssetPackManager` |
| 받기, 진행률, 취소 | `onDemand` 팩을 부르고 상태를 듣는다 |
| 받은 팩의 폴더 | 관리자가 주는 경로 |
| 지우기 | `remove` |

## 나누는 법

- `common`: 공용 재질의 고해상도 텍스처. 다른 팩이 모두 기댄다.
- `region-<이름>`: 바깥 자료(원경, 건물, 땅). 노선이 아니라 지역으로 나눠 여러 노선이 함께 쓴다.
- `line-<노선>`: 그 노선에만 있는 역의 상세 모델과 미리 계산한 빛.
- 환승역은 `hub-<역>` 하나에 두고, 그 역을 지나는 노선의 목록에서 함께 가리킨다. 같은 파일을 두 팩에 넣지 않는다. 한도 계산에서도 두 번 세기 때문이다.

사용자는 노선을 고르고, 앱이 필요한 팩의 합집합을 받는다.

## 팩 하나의 형식

팩은 폴더다. `pack.json`과 자료 파일들로 이루어진다.

```json
{
  "id": "line-2", "version": 3, "format": 1,
  "app": {"min": 45, "max": null},
  "needs": ["common"],
  "installed": 412000000,
  "files": [{"path": "light/K2/206.bin", "bytes": 1843200, "sha256": "…"}]
}
```

- `format`은 읽는 코드의 판이다. 앱이 모르는 판이거나 `app` 범위 밖이면 그 팩은 없는 것으로 본다.
- 앱은 다 받은 팩만 연다. 해시를 확인한 뒤 `ready` 표시를 쓰고, 그 표시가 없는 팩은 쓰지 않는다. 갱신은 새 폴더에 받아 확인한 뒤 바꾼다.
- 실행 코드는 넣지 않는다. 셰이더도 앱에 있는 것만 쓴다.

자료 파일은 칸(역 하나, 60 m 선로 칸, 지형 칸)마다 따로 읽을 수 있게 만든다. 파일 앞의 목차에 칸의 번호, 위치, 길이, 거리 단계가 있고, 각 칸은 4 KB 경계에서 시작해 파일을 메모리에 매핑한 채 필요한 쪽만 읽는다. 텍스처는 iPhone과 Apple 실리콘 Mac이 모두 읽는 ASTC로 밉 단계까지 담아 풀지 않고 GPU에 올린다. 작은 밉부터 차례로 둔다.

## 읽는 법

1. 찾는 순서는 팩, 앱에 든 기본 자료다. 어느 쪽에서 왔는지 장면 코드는 알지 못한다.
2. 먼저 기본 모습이나 작은 밉으로 그리고, 자세한 것은 작업 스레드가 읽어 바꿔 끼운다. 그리는 스레드는 파일을 기다리지 않는다.
3. 달리는 동안 다음 역의 칸을 미리 읽고, 지나온 칸은 GPU에서 내린다. GPU 메모리의 상한을 정해 넘으면 먼 칸의 큰 밉부터 버린다.
4. 선로, 승강장의 자리, 정차 위치, 충돌은 앱에 든 자료만 쓴다. 팩이 있고 없음에 따라 운전이 달라지지 않는다.

## 남은 일

| 할 일 | 맡을 곳 |
|---|---|
| 팩을 열고 확인하는 코드, 칸을 나눠 읽는 코드, 텍스처 압축과 스트리밍 | 렌더러 |
| 설정의 '데이터 관리' | 화면 |
| 팩을 만드는 스크립트와 목록, 내려받기 확장과 앱 그룹 설정, 올리기 | 배포 |
| 망의 종류, 이어받기, 갱신 때 받는 양 | 실기기 확인 |
