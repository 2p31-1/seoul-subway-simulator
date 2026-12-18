# 서울 지하철 Metal · iPhone/iPad

[macOS Metal 클라이언트](../metal)의 Rust 엔진을 정적 라이브러리(`libseoul_metal.a`)로 빌드한 뒤 UIKit 앱에서 실행하는 iPhone·iPad 겸용 Xcode 프로젝트입니다. 최소 iOS 17.0이며 arm64 실기기와 Apple 실리콘 Mac의 시뮬레이터만 지원합니다. Intel 시뮬레이터는 지원하지 않습니다.

## 준비물

- Xcode 26 이상. 동기화 폴더를 사용합니다. Xcode 27.2와 iOS 27.0 시뮬레이터에서 확인했습니다.
- rustup의 `stable` 도구 모음과 `aarch64-apple-ios`, `aarch64-apple-ios-sim` 타깃. 빌드 단계는 타깃을 설치하지 않으며, 빠져 있으면 설치 명령을 안내하고 중단합니다. 저장소 기본 도구 모음이 오래된 버전이어도 `RUSTUP_TOOLCHAIN=stable`로 빌드합니다.
- 엔진 `build.rs`가 쓰는 Node.js와 저장소 npm 의존성(`npm ci`)

앱을 열면 웹 게임이 나옵니다. 화면과 운전은 투명한 WKWebView의 웹 페이지가 맡고, 3D 장면은 그 아래에 Metal로 그립니다. 방법과 측정은 [docs/metal-parity/ios-scene.md](../../docs/metal-parity/ios-scene.md)에 있습니다. 아래의 노선 선택기와 UIKit 컨트롤 설명은 실행 인자 `-SceneWeb 0`으로 여는 이전 네이티브 화면에 해당합니다.

## 구성

| 경로 | 내용 |
| --- | --- |
| `project.yml` | XcodeGen 원본. 수정한 뒤 `xcodegen generate`로 `SeoulMetal.xcodeproj`를 다시 만듭니다. |
| `SeoulMetal/` | 앱 Swift 소스. 동기화 폴더라서 새 `.swift` 파일이 자동으로 포함됩니다. |
| `SeoulMetalUITests/` | XCUITest 번들(`SeoulMetalUITests`). 이 폴더도 자동으로 포함됩니다. 기능별 터치 접근 매트릭스와 실행 방법은 [TESTING.md](TESTING.md)에 있습니다. |
| `Scene/` | 앱에 넣는 웹 페이지의 시작점과 빌드. `scripts/copy-scene.sh`가 자료와 함께 앱에 넣습니다. |
| `Resources/` | `Info.plist`, 앱 아이콘 자산, `PrivacyInfo.xcprivacy` |
| `Config/` | 공통 xcconfig와 서명 설정 |
| `scripts/build-rust.sh` | 빌드 단계 ① `cargo build --lib`로 SDK에 맞는 `libseoul_metal.a`를 만들고 Mach-O 플랫폼을 검사합니다. |
| `scripts/copy-assets.sh` | 빌드 단계 ② 풍경 자료 10개와 노선 선택기 지도 `seoul-map.json`을 `<App>.app/data/`에, Pretendard 3종과 OFL을 `<App>.app/fonts/`에, 노선 선택기 열차 미리보기(`public/art/seoul/*.webp` 전부)를 `<App>.app/art/seoul/`에, 라이선스를 `<App>.app/licenses/`에 복사하고 대조합니다. 서울남산체·코레일체 파일이 들어가면 실패합니다. |
| `scripts/make-app-icon.sh` | `public/icons/seoul.svg`에서 1024px 불투명 앱 아이콘을 다시 만듭니다. |

엔진이 Metal로 그리는 메뉴와 운전대 글자는 앱에 포함한 [Pretendard](../fonts/README.md) Regular·Medium·Bold(v1.3.9, SIL OFL 1.1)를 `<App>.app/fonts/`에서 읽고, 없으면 CoreText의 Apple SD Gothic Neo로 대체합니다. 서울남산체·코레일체 원본 파일은 배포하지 않으며, 빌드하는 Mac에 설치돼 있으면 해당 역의 역명 표기만 빌드 시 생성해 넣고 없으면 Pretendard Bold로 대체합니다. UIKit 컨트롤은 지금처럼 시스템 서체와 Dynamic Type을 따릅니다.

## 노선 선택기와 에셋

노선 선택기는 서울 웹 PC UI(`src/seoul/main.ts`)와 같은 지도와 열차 미리보기를 보여 줍니다.

지도는 웹과 같은 `public/data/seoul-map.json`을 `<App>.app/data/seoul-map.json`으로 복사합니다. `scripts/seoul/map.py`가 OpenStreetMap 도로·하천을 단순화해 만든 파일입니다. 풍경 자료와 달리 gzip이 아닌 일반 JSON이므로 `gzip -t` 대신 원본과 대조한 뒤 `plutil`로 JSON 구문을 확인합니다. 출처와 ODbL 1.0 조건은 [public/licenses/seoul.md](../../public/licenses/seoul.md)에 있으며 이 문서도 `<App>.app/licenses/`에 들어갑니다.

열차 미리보기는 새로 만들지 않습니다. 웹이 쓰는 `public/art/seoul/*.webp`를 모두 순회해 같은 이름으로 `<App>.app/art/seoul/`에 복사합니다. 현재 36장이며 이름은 웹과 같은 규칙으로 정합니다.

- 노선 기호 `1`~`9`, 광역 `a`~`p`, 2호선 지선 `2S`·`2D`, 9호선 급행 `9X`, 직통 `eX`
- 1호선 차량 `311047`·`5111`·`312014`(기본 `312025`는 `1`), 광명 셔틀(`K1G`) `1G-<차량>`

미리보기는 `scripts/seoul/previews.mjs`가 게임의 3D 차량을 직접 렌더링한 자작 이미지입니다. 실차 사진은 들어 있지 않으며, 코드의 MIT 라이선스가 아닌 [public/licenses/art.md](../../public/licenses/art.md)의 조건을 따릅니다. 이 문서는 `<App>.app/licenses/`에 함께 들어갑니다. `copy-assets.sh`에는 파일 목록이 따로 없습니다. 복사한 파일은 원본과 대조합니다. 이어서 `dd`로 0바이트의 `RIFF`와 8바이트의 `WEBP` 머리글을 읽어 확인하며, 파이프를 쓰지 않으므로 `pipefail`에 걸리지 않습니다. 원본 폴더가 비었거나, 빈 파일 또는 WebP가 아닌 파일이 있으면 빌드가 실패합니다. 차량을 추가할 때는 `previews.mjs`의 `choices`에 넣고 렌더링하세요. 다른 그림을 추측해 대신 넣지 마세요.

엔진 C 헤더와 모듈 맵은 `native/metal/include/`(`seoul_metal.h`, 모듈 `SeoulMetalCore`)에 둡니다. `SWIFT_INCLUDE_PATHS`와 `HEADER_SEARCH_PATHS`가 이 폴더를 가리키므로 Swift에서는 `import SeoulMetalCore`로 사용합니다. Rust 산출물은 `native/metal/target/<triple>/<debug|release>/`에 생기며 Debug 구성은 `debug`, Release 구성은 `release` 프로필을 사용합니다. `RUST_PROFILE=release`처럼 지정해 바꿀 수 있습니다.

## 빌드

저장소 루트에서 실행합니다.

```sh
# 시뮬레이터(서명 없이 로컬 실행용 임시 서명)
xcodebuild -project native/ios/SeoulMetal.xcodeproj -scheme SeoulMetal \
  -destination 'generic/platform=iOS Simulator' build

# 시뮬레이터 UI 시험
xcodebuild -project native/ios/SeoulMetal.xcodeproj -scheme SeoulMetal \
  -destination 'platform=iOS Simulator,name=<기기 이름>,OS=27.0' test

# 실기기용 컴파일 확인(서명 안 함)
xcodebuild -project native/ios/SeoulMetal.xcodeproj -scheme SeoulMetal \
  -configuration Release -destination 'generic/platform=iOS' CODE_SIGNING_ALLOWED=NO build
```

Rust 단계만 따로 실행할 수도 있습니다: `PLATFORM_NAME=iphonesimulator CONFIGURATION=Debug native/ios/scripts/build-rust.sh`. 병렬 작업 수는 `CARGO_BUILD_JOBS`로 정하며 기본값은 3입니다.

## 서명과 번들 ID

자동 서명을 사용합니다. 저장소 기본값은 `DEVELOPMENT_TEAM`이 비어 있고 번들 ID가 `kr.railnetwork.sim`입니다. 따라서 시뮬레이터 빌드는 Apple 계정 없이 동작하며 Apple에 아무것도 등록하지 않습니다. UI 시험 번들의 ID는 `<번들 ID>.uitests`입니다.

실기기에 서명하려면 팀과 번들 ID를 외부에서 지정합니다.

```sh
cp native/ios/Config/Signing.local.xcconfig.example native/ios/Config/Signing.local.xcconfig  # git 제외 파일
# 또는 명령줄에서
xcodebuild ... SEOUL_DEVELOPMENT_TEAM=<팀 ID> SEOUL_BUNDLE_ID=<등록한 번들 ID>
```

팀을 지정한 상태에서 Xcode로 실기기를 실행하거나 `-allowProvisioningUpdates`로 빌드하면, 그 팀에 App ID가 없을 경우 자동으로 생성됩니다. 계정 소유자가 확정한 번들 ID에서만 사용하세요.

## 배포 관련 설정

- `ITSAppUsesNonExemptEncryption = NO`로 설정해 수출 규정 질문 없이 TestFlight에 올라갑니다.
- `PrivacyInfo.xcprivacy`: 추적과 데이터 수집은 없습니다. 필수 사유 API는 UserDefaults(CA92.1), 시스템 부팅 시각(35F9.1, 경과 시간 측정), 파일 타임스탬프(C617.1, 앱 안의 자료)입니다. 엔진이나 UI가 다른 필수 사유 API를 쓰게 되면 이 파일도 갱신하세요.
- 앱 아이콘은 PWA 아이콘 원본(`public/icons/seoul.svg`)에서 둥근 모서리만 각지게 바꾼 것입니다(`scripts/make-app-icon.sh`). iOS가 자체 마스크를 적용합니다.
- 버전은 `Config/SeoulMetal.xcconfig`의 `MARKETING_VERSION`과 `CURRENT_PROJECT_VERSION`에서 관리합니다. 업로드할 때는 `CURRENT_PROJECT_VERSION=<빌드 번호>`로 덮어씁니다.

### TestFlight 내부 테스트 전용 업로드

`Config/TestFlightInternal.plist`는 본인 테스트용 내보내기 설정입니다. App Store Connect에 업로드하되 `testFlightInternalTestingOnly`가 켜져 있어 외부 TestFlight와 App Store에는 배포할 수 없습니다. 서명은 자동 서명이며, Xcode가 빌드 번호를 바꾸지 않습니다(`manageAppVersionAndBuildNumber = false`). 팀 ID는 파일에 넣지 않고 아카이브에 사용한 팀을 그대로 씁니다. 개인 ID나 API 키도 저장하지 않습니다.

`scripts/testflight.sh`가 아카이브, 서명, 업로드, 테스트 그룹 배정을 차례로 처리합니다. 빌드 번호는 App Store Connect에 이미 올라간 iOS 빌드보다 커야 합니다. 산출물은 git에서 제외된 `native/ios/build/testflight/<빌드 번호>/`에 둡니다.

```sh
TEAM_ID=<팀 ID> BUILD_NUMBER=<번호> \
  TESTFLIGHT_GROUP="<내부 그룹 이름>" ASC_KEY_ID=<키 ID> ASC_ISSUER_ID=<Issuer ID> \
  native/ios/scripts/testflight.sh upload

# 이미 올린 빌드의 상태만 조회(변경 없음). --check를 빼면 그룹에 배정
TESTFLIGHT_GROUP="<내부 그룹 이름>" ASC_KEY_ID=<키 ID> ASC_ISSUER_ID=<Issuer ID> \
  node native/ios/scripts/testflight-group.mjs kr.railnetwork.sim 0.1.0 <번호> --check
```

`TESTFLIGHT_GROUP`을 주면 처리가 끝나기를 최대 60분 기다렸다가 그 iOS 빌드 하나만 내부 그룹에 넣으며, 곧바로 테스터에게 배포됩니다. 주지 않으면 배정하지 않습니다. `TESTFLIGHT_NOTES`에 적은 글은 배정 전에 "테스트할 내용"으로 등록합니다. 서명과 업로드에는 Xcode에 로그인한 계정을 쓰고, API 키는 배정에만 씁니다.

그룹의 자동 배포 설정(`hasAccessToAllBuilds`)은 쓰지 않습니다. 앱 레코드에 macOS 빌드도 함께 있는데 이 설정은 플랫폼을 가릴 수 있다는 근거가 없고, 공개 API에서는 그룹을 만들 때만 지정할 수 있습니다. 그룹 생성과 테스터 추가는 App Store Connect에서 합니다.
