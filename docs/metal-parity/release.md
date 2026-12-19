# macOS Metal판 TestFlight 배포

`native/metal/scripts/testflight.sh`가 빌드, 앱 번들 구성, 샌드박스 검사, 서명, 설치 패키지 생성과 업로드를 차례로 처리합니다. Xcode 프로젝트는 쓰지 않습니다. Cargo 실행 파일로 `.xcarchive`를 직접 구성하고 `xcodebuild -exportArchive`에 서명과 업로드를 맡깁니다.

## 현재 상태 (2026-12-19)

앱은 iPhone·iPad판과 같은 App Store Connect 레코드(`kr.railnetwork.sim`, 서울 지하철 시뮬레이터)를 씁니다. 번들 ID가 같으므로 한 레코드에 iOS와 macOS 빌드를 함께 둡니다.

| 단계 | 결과 |
| --- | --- |
| arm64 빌드, 앱 번들, 아카이브 | 확인 |
| 샌드박스 안에서 오프스크린 렌더 | 확인 |
| 프로파일 발급, Apple Distribution 서명, 설치 패키지 서명 | 확인. Xcode 계정의 자동 서명 사용 |
| App Store Connect 업로드와 서버 처리 | 확인. JavaScript 없는 화면을 여는 첫 빌드는 macOS 0.1.0 (2612191013), 최근 빌드는 2612191231, 처리 상태 `VALID`, 내부 테스트 전용 |
| iOS 빌드의 내부 그룹 배정 | 확인. iOS 0.1.0 (6, 웹 장면판)까지 배포 중. 업로드, 안내문 등록, 배정이 스크립트 한 번으로 이어지는 것을 확인. 방법은 [iOS판 README](../../native/ios/README.md) |
| macOS 빌드의 그룹 배정, 설치와 실행 | 배정하지 않음. 설치 미확인 |
| API 키를 쓴 서명·업로드, Intel Mac용 통합 바이너리 | 스크립트에 경로만 있으며 미확인 |

기존 레코드에 iOS만 있어도 macOS 빌드는 그대로 접수됩니다. 업로드 전에 macOS 플랫폼을 추가할 필요는 없었습니다. App Store에 macOS판을 출시하려면 레코드에 macOS 버전을 따로 만들어야 합니다.

`release/ExportOptions.plist`의 `testFlightInternalTestingOnly` 때문에 업로드한 빌드는 내부 테스터에게만 배포할 수 있습니다. 외부 테스트나 App Store에 쓸 빌드는 이 항목을 `false`로 바꾸어 새로 올려야 합니다.

## 최초 한 번 할 일

1. Xcode 설정의 계정에 Apple Developer Program 팀의 Apple ID를 등록합니다.
2. macOS 빌드는 자동으로 배포하지 않습니다. 배포하려면 TestFlight의 내부 테스트 그룹에 빌드를 직접 추가합니다.

다른 번들 ID를 쓰려면 `release/Info.plist`를 바꾸고 App Store Connect에서 앱 레코드를 먼저 만들어야 합니다. 공개 API에는 앱 레코드 생성 기능이 없습니다.

빌드에는 [Metal판 README](../../native/metal/README.md)의 도구와 전체 Xcode가 필요합니다. 명령줄 도구만으로는 `xcodebuild -exportArchive`를 쓸 수 없습니다.

## 배포

```sh
# 빌드와 샌드박스 검사까지. 계정이 필요 없음
native/metal/scripts/testflight.sh archive

# 서명된 설치 패키지까지
TEAM_ID=<팀 ID> native/metal/scripts/testflight.sh export

# 업로드까지
TEAM_ID=<팀 ID> native/metal/scripts/testflight.sh upload

# 만들어 둔 아카이브를 다시 빌드하지 않고 업로드
TEAM_ID=<팀 ID> ARCHIVE=native/metal/target/testflight/<빌드 번호>/SeoulMetal.xcarchive \
    native/metal/scripts/testflight.sh upload
```

결과는 `native/metal/target/testflight/<빌드 번호>/`에 남습니다. 창은 열지 않습니다. 샌드박스 검사 화면은 같은 폴더의 `K3-*.png`, `K5-*.png`입니다.

- **버전**: `native/metal/Cargo.toml`의 `version`이 `CFBundleShortVersionString`이 됩니다.
- **빌드 번호**: 기본값은 UTC 기준 `yymmddHHMM`입니다. `BUILD_NUMBER`로 바꿀 수 있으나 같은 버전의 이전 업로드보다 커야 합니다.
- **아키텍처**: 기본은 arm64입니다. `ARCHS="arm64 x86_64"`를 쓰려면 `rustup target add x86_64-apple-darwin`이 먼저 필요합니다.

Xcode 계정 대신 App Store Connect API 키를 쓰려면 `ASC_KEY_ID`와 `ASC_ISSUER_ID`를 함께 지정합니다. 키 파일은 `~/.appstoreconnect/private_keys/AuthKey_<키 ID>.p8`에서 찾고 `ASC_KEY_PATH`로 바꿀 수 있습니다. Issuer ID는 App Store Connect의 사용자 및 액세스 > 통합에 있습니다. 키와 Issuer ID는 저장소에 넣지 않습니다.

처리 상태는 업로드 기록(`ContentDelivery.log`)의 `buildUploads` ID로 조회합니다. API 키가 필요합니다.

```sh
xcrun altool --build-status --delivery-id <업로드 ID> --api-key <키 ID> --api-issuer <Issuer ID>
```

## 요건과 처리 위치

| 요건 | 처리 |
| --- | --- |
| App Sandbox | `release/SeoulMetal.entitlements` |
| JavaScriptCore JIT | 같은 파일의 `com.apple.security.cs.allow-jit`. 운전을 웹 코드로 계산하므로 없으면 해석기로 돌아 느려짐. 개발용 실행(`run.sh`)과 로컬 패키지는 `jit.entitlements`로 서명. 스토어 심사 통과 여부는 확인하지 않음 |
| Hardened Runtime | `codesign --options runtime`. TestFlight 필수는 아니지만 적용 |
| 앱 서명과 설치 패키지 서명 | 자동 서명이 Apple Distribution과 Mac Installer Distribution 인증서를 선택. 로컬 키체인에 배포 인증서가 없으면 클라우드 관리 인증서 사용 |
| 프로비저닝 프로파일 | 자동 서명이 Mac App Store 프로파일을 받아 번들에 포함 |
| 번들 ID, 분류, 최소 macOS 13.0 | `release/Info.plist` |
| 아이콘 | `release/icon-1024.png`에서 16pt~512pt의 1배·2배 icns 생성 |
| 암호화 수출 규정 | 앱에 네트워크나 암호화 기능이 없어 `ITSAppUsesNonExemptEncryption`은 `false`. 통신 기능을 넣으면 재검토 |
| SDK·Xcode 정보 | 아카이브를 만들 때 `DTSDKName`, `DTXcode` 등을 기록 |
| 디버그 심볼 | `dsymutil`로 아카이브에 dSYM 포함. 경로 치환으로 빌드 컴퓨터의 폴더 이름은 제외 |

## 샌드박스에서의 동작

- 웹 장면의 코드(js/game, js/host)는 실행 파일에 들어 있고, 자료는 `Contents/Resources/` 아래에서 `public/`과 같은 경로로 읽습니다. `scripts/bundle.sh`가 재질, 그림, 위성 사진, 시각표와 `data/seoul*`을 복사하고 원본과 대조합니다. 자료가 빠진 번들은 옛 장면을 여므로 배포하면 안 됩니다.
- `testflight.sh archive`는 샌드박스 안에서 `release/scene-check.play`를 재생해 시작 화면, 3호선 지상역, 5호선 지하역을 그리고, 장면이 시작되지 않으면 실패합니다. 화면은 빌드 폴더의 `K3-*.png`, `K5-*.png`입니다. 2026-12-19에 번들과 저장소 자료로 찍은 4장이 바이트 단위로 같았습니다.
- 같은 검사에서 작업 스레드의 프레임 시간 중앙값은 3호선 기준 JIT 권한이 있으면 40 ms, 없으면 284 ms였습니다. 권한이 배포 서명에서도 동작한다는 확인일 뿐이며, 다른 작업과 함께 잰 값이라 성능 수치로 쓰지 않습니다.
- 앱을 처음 실행하면 셰이더를 준비하느라 첫 장면이 늦습니다. 빈 컨테이너로 시작하는 샌드박스 검사에서 3호선 장면의 한 프레임이 최대 41초 걸렸고, iOS 시뮬레이터에서는 새로 설치한 뒤 첫 장면까지 31~33초가 걸렸습니다. 모두 다른 작업으로 바쁜 기계에서 잰 값이며, 같은 설치본의 다음 실행에서는 이 지연이 없었습니다. 실기기와 한가한 기계에서는 재지 않았습니다.
- 노선, 안내 문안, 셰이더와 수목 이미지는 실행 파일에 들어 있습니다. 글꼴은 `/System/Library/Fonts`에서 읽으며 샌드박스가 허용합니다.
- AudioQueue 출력과 `/usr/bin/say`의 음성 목록·합성은 같은 엔타이틀먼트를 붙인 별도 시험 프로그램에서 확인했습니다. 무음 버퍼와 파일 출력으로 검사했으며, 배포된 앱에서 실제로 들리는지는 TestFlight 설치 후 확인해야 합니다.
- 사용자가 지정한 `--capture` 경로는 앱 컨테이너 밖이면 거부됩니다.

`testflight.sh archive`는 앱 사본에 `.check`를 붙인 번들 ID와 임시 서명을 적용해 이 환경에서 컨테이너 밖에 쓰기가 실패하는지 검사하고, 이어 시작 화면과 두 역의 장면을 그립니다. 만들어 둔 아카이브는 `ARCHIVE=<경로> testflight.sh check`로 다시 검사합니다. 별도 ID를 쓰는 것은 설치된 TestFlight 앱의 컨테이너와 섞이지 않게 하기 위해서입니다. 배포용으로 서명된 앱은 TestFlight나 App Store를 거쳐 설치해야 하므로 로컬에서 직접 실행하지 않고 서명만 검증합니다.

## 문제 해결

| 증상 | 조치 |
| --- | --- |
| `App record with bundle identifier ... not found` | `release/Info.plist`의 번들 ID가 기존 레코드와 같은지 확인 |
| `No Accounts` 또는 프로파일 오류 | Xcode 설정에서 계정 로그인과 `TEAM_ID` 확인 |
| 약관 관련 오류 | 계정 소유자가 Apple Developer 사이트에서 갱신된 약관에 동의 |
| 빌드 번호 중복 | 새 번호로 다시 아카이브. 아카이브 안의 번호는 바꾸지 않음 |
| 업로드했는데 보이지 않음 | App Store Connect에서 처리 상태와 내부 그룹 배포 설정 확인 |

자세한 서명·업로드 기록은 `xcodebuild`가 출력하는 `.xcdistributionlogs` 폴더에 있습니다.
