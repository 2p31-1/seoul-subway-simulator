# iOS·iPadOS 전기능 터치 접근 검증

macOS Metal판(`native/metal`)에서 키보드·마우스로 쓰는 모든 기능을 iPhone·iPad에서 터치로 쓸 수 있는지 검증하는 계획과 XCUITest 모음이다. iPad 하드웨어 키보드도 함께 검증한다.

## 0. 현재 상태: 실행 결과와 미검증 구분

| 항목 | 상태 |
|---|---|
| `SeoulMetalUITests/*.swift` | 파일 15개, 테스트 107개(현재 소스 기준. `ServiceSelectionTests.testInvalidPadEntryLeavesStartAvailable` 포함). 빌드7 실행 당시는 104개였고, 이후 `HardwareKeyboardTests`에 Return·Esc·F1 독립 시험 3개가 추가됨 |
| Swift 타입 검사 | 통과: iPhoneSimulator 27.2 SDK, `-swift-version 6`과 `5`, 오류·경고 0 (2026-12-17) |
| 식별자·탐침·실행 인자 | 앱 소스(`SeoulMetal/AccessibilityIDs.swift`, `GameViewController.swift`, `EngineState.swift`, `Settings.swift`)와 대조함 |
| 빌드7 실행(iPad 시뮬레이터, iOS 27.0, 가로 시작) | 당시 104개 중 통과 85·실패 5·건너뜀 14(과거 기록, 현재 107개 기준 아님). 상세는 6.1절 |
| 최신 단독 재실행(2026-12-17) | `AccessibilityTests.testAuditFlight` 실제 실행 통과. `FlightInputTests` 8개 중 통과 7·건너뜀 1(`testSimultaneousStickAscendAndLook`, 수동 F-SIM) |
| 빌드9 재검사 | 역 선택(`ServiceSelectionTests.testRouteDirectionStationAndStart`)과 회전 안전영역(`SafeAreaLayoutTests`, `SeoulUITestCase`의 회전 동기화·`safeFrame` 수정) 통과 |
| 빌드12 부분 실행(iPad) | 40개 중 통과 39·실패 1. 실패는 `AccessibilityTests.testAuditMenuMapPauseHelpSettings`: 도움말에서 돌아온 뒤 일시정지 메뉴가 아닌 운전 화면 설정 버튼(`AXID.Drive.settings`)을 찾은 테스트 동선 오류 |
| 빌드13 부분 재실행(iPad) | 일시정지 메뉴의 설정(`pause.settings`) 동선으로 `testAuditMenuMapPauseHelpSettings` 재실행: 운행 선택·노선도·일시정지·도움말·설정 5개 화면 감사 통과. `LifecycleTests` 5/5 통과. |
| 텍스트 잘림(“Text clipped”) | 빌드7의 두 감사 실패는 현재 재현되지 않음: 비행은 최신 단독 재실행, 메뉴·노선도·일시정지·도움말·설정은 빌드13에서 통과 |
| 전체 107개 재실행 | **아직 없음.** 위 결과는 모두 부분·단독 재실행이다 |
| 별도 미검증 | 외장 키 3개(Return·Esc·F1, 실기기 수동 K-RET·K-ESC·K-F1), iPhone 기기 열(iPhone 시뮬레이터가 없어 미실행, `CompactLandscapeTests` 9개는 iPad에서 건너뜀), 실기기 성능(6절 P-1·P-2 등) |

## 1. 실행 방법

전제:
- Xcode 27.2 이상, iOS 17 이상 런타임. VoiceOver 자동화 테스트는 iOS 27 이상에서만 돌고, 그 외에는 건너뛴다.
- 프로젝트: `native/ios/project.yml`. 수정했다면 `native/ios`에서 `xcodegen generate`를 다시 실행한다. `SeoulMetalUITests/` 폴더는 동기화 폴더라 새 파일이 자동으로 포함된다.
- **Debug 구성 필수.** `-UITest*` 인자, 상태 탐침, 초기화, 속도 프리셋은 `#if DEBUG`에서만 동작한다. 스킴 `SeoulMetal`의 test 구성은 Debug다.

기기 확인(설치·생성 없이 조회만):
```sh
xcrun simctl list devices available
```
목록에 있는 기기 이름을 아래 `<기기>`에 넣는다. 2026-12-17 작성 환경에는 iOS 27.0 iPad 시뮬레이터 1대뿐이었고, iPhone은 없었다.

```sh
cd native/ios
# 빌드만(시뮬레이터 부팅 없음)
xcodebuild build-for-testing -project SeoulMetal.xcodeproj -scheme SeoulMetal \
  -configuration Debug -destination 'platform=iOS Simulator,name=<기기>' -derivedDataPath build/ui
# 실행
xcodebuild test-without-building -project SeoulMetal.xcodeproj -scheme SeoulMetal \
  -destination 'platform=iOS Simulator,name=<기기>' -derivedDataPath build/ui \
  -resultBundlePath build/ui.xcresult
# 한 분류만: -only-testing:SeoulMetalUITests/SettingsTests
```

### 소리

시뮬레이터는 Mac 스피커로 소리를 낸다. 그래서 시뮬레이터에서는 앱이 오디오 장치·오디오 세션·안내방송 합성기를 열지 않는다. 화면의 음소거 상태와 스위치는 그대로 동작하므로 시험 결과에는 영향이 없다.

| 환경변수 | 동작 |
|---|---|
| (없음) | 시뮬레이터는 무음, 실기기와 macOS는 평소대로 재생 |
| `SEOUL_AUDIO=1` | 시뮬레이터에서도 재생. `simctl launch`에는 `SIMCTL_CHILD_SEOUL_AUDIO=1`로 넘긴다 |
| `SEOUL_MUTE=1` | 모든 플랫폼에서 무음. `SEOUL_AUDIO`보다 우선한다 |

VoiceOver 낭독은 앱이 끌 수 없으므로 `testVoiceOverReachesEmergency*` 2개는 시뮬레이터에서 기본으로 건너뛴다. 소리가 나도 되는 환경에서만 `TEST_RUNNER_SEOUL_AUDIO=1 xcodebuild test-without-building ...`으로 실행한다.

무음 여부는 시험 중 `pmset -g assertions`의 `audio-out` 항목에 시뮬레이터 앱이 없는지로 확인한다.

`HardwareKeyboardTests`는 시뮬레이터 메뉴 I/O > Keyboard > Connect Hardware Keyboard를 켜야 한다. 앱이 탐침에 `keyboard=0`을 보고하면 이 테스트는 실패로 표시된다.

Return·Esc·F1 시험(`testReturnKeyStartsTrip`, `testEscapeKeyPausesAndResumes`, `testF1KeyTogglesHelp`)은 **기본 실행에 항상 포함한다.** 코드 안에 기기·환경별 자동 제외는 없다. XCUITest가 합성한 이 키들을 앱에 전달하지 않는 것으로 확인된 시뮬레이터에서 실행할 때만, 실행 명령에서 직접 뺀다.
```sh
xcodebuild test-without-building ... \
  -skip-testing:SeoulMetalUITests/HardwareKeyboardTests/testReturnKeyStartsTrip \
  -skip-testing:SeoulMetalUITests/HardwareKeyboardTests/testEscapeKeyPausesAndResumes \
  -skip-testing:SeoulMetalUITests/HardwareKeyboardTests/testF1KeyTogglesHelp
```
뺀 시험은 통과로 세지 않는다. 그 실행에서는 6절 수동 점검 K-RET·K-ESC·K-F1을 실기기 하드웨어 키보드로 반드시 수행한다.

타입 검사만(앱·기기 불필요):
```sh
P=$(xcrun --sdk iphonesimulator --show-sdk-platform-path)
xcrun --sdk iphonesimulator swiftc -typecheck -swift-version 6 \
  -target arm64-apple-ios17.0-simulator -sdk "$(xcrun --sdk iphonesimulator --show-sdk-path)" \
  -F "$P/Developer/Library/Frameworks" -I "$P/Developer/usr/lib" native/ios/SeoulMetalUITests/*.swift
```

## 2. 앱과의 테스트 계약

Metal 장면의 픽셀은 XCUITest가 해석할 수 없다. 그래서 동작은 앱이 Debug의 UI 테스트 모드에서 내보내는 상태 탐침으로 판정한다. 노선도 테스트는 탐침 `mapZoom`이 비어 있는 이전 빌드에서만 노선도 화면이 변했는지를 비교한다.

### 2.1 실행 인자

| 인자 | 동작 |
|---|---|
| `-UITestMode 1` | 탐침 노출 |
| `-UITestReset 1` | 엔진 생성 전에 설정을 기본값으로 돌리고 저장된 운행을 지움 |
| `-UITestStart menu\|drive` | 운행 선택 화면으로 시작하거나, 지정 노선으로 바로 운전 시작 |
| `-UITestRoute`, `-UITestStation`, `-UITestTime HH:MM` | 엔진 `--route --station --time` |
| `-UITestDirection 0\|1` | 0은 기본 방향(`--direction 1`), 1은 반대 방향(`--direction -1`) |
| `-UITestSpeed km/h` | 문이 열려 있으면 먼저 닫은 뒤 속도를 적용한다. 15초 안에 적용되지 않으면 테스트 헬퍼 `reachSpeed`가 실제 레버로 가속한다 |
| `-UITestView 시점` | 시작 직후 해당 시점 키 전송 |
| `-UITestDisableAnimations 1` | UIKit 애니메이션 끔 |

### 2.2 상태 탐침 `seoul.debug.state`

`key=value;…` 형식. 파서와 키 목록은 `SeoulUITestCase.swift`의 `AppState`에 있다.

- 화면: `menu`(운행 선택 또는 노선도), `map`, `pause`, `help`, `settings`, `scene`(active/inactive/background)
- 운전: `view`, `notch`(−9 비상), `speed`, `dir`, `doors`(open/closed/moving, 일시정지 중에는 moving 없음), `doorPhase`(엔진 `door_phase` 0 닫힘…1 열림, 첫 프레임 전에는 빈 값. 반개 정지 판정용), `doorMode`, `ato`, `paused`, `ready`(역행 수락 가능, macOS `traction_ready`)
- 표시·소리: `hud lights fog night muted traction follow fps`
- 시점: `flight`, `flightSpeed`(자유·비행이 아니면 빈 값), `fov yaw pitch`(도 단위. 따라보기 목표는 yaw 약 ±66°, pitch 약 ±35.5°), `eye`(x,y,z). 테스트 임계값은 `Deg`에 모아 두었다: 움직임 2°, 작은 변화 1°, 같음 0.5°, 같은 점 절대 조준 1°
- 위치: `route dirIndex stop stopName time`. 운전 중 `stop`은 현재 위치에서 가장 가까운 출발역
- 노선도: `mapZoom`(상대값, 노선도가 닫혀 있으면 빈 값)
- 레이아웃: `overlayInsets`(조작부가 차지하는 가장자리 띠, top,left,bottom,right pt, 정수 올림. 엔진 HUD 영역은 창에서 가장자리마다 max(safeArea, overlayInsets)를 뺀 사각형. 레이아웃 변경 다음 프레임에 갱신), `engineTouch`(엔진 터치 HUD. iOS에서는 조작부 표시·키보드 연결과 무관하게 항상 1, 0이면 엔진 연결 결함), `safeArea`(top,left,bottom,right pt), `touch`(터치 조작부 표시), `keyboard`(하드웨어 키보드 연결)
- 설정: `quality frameRate maxFrameRate renderScale haptics hapticsSupported handedness controlSize lookSensitivity invertY`, `lowPower`(앱 설정 “저전력 모드 따르기”), `systemLowPower`(시스템 저전력 모드)

### 2.3 식별자

정본은 `SeoulMetalUITests/AXID.swift`이고, 앱의 `AccessibilityIDs.swift`·`Settings.swift`와 같아야 한다.

- 시선 회전 전용 요소는 없다. `seoul.metalView`에 한 손가락 드래그는 시선, 핀치는 화각(자유·비행에서는 이동 속도), 두 손가락 탭은 시점 초기화다.
- 제동: “제동 한 단” 버튼은 모든 차량에서 `seoul.drive.brake`이고 누르고 있으면 반복한다. 분리 핸들 차량의 제동 레버(0…EB, adjustable)는 `seoul.drive.brakeLever`다.
- 마스콘 `seoul.drive.power`: 단일 핸들은 P…N…B8…EB 전체, 분리 핸들은 역행(0…P)만 다룬다. 손가락을 댄 위치의 단으로 바로 이동하므로 테스트는 `setLever`로 두 번 눌러 보정한 뒤 목표 단에 맞춘다. 세로 레버는 위가 역행·아래가 제동, 가로 레버(iPhone 세로)는 왼쪽이 제동·오른쪽이 역행이다. VoiceOver 증가는 역행 쪽이다.
- 레버 입력 세션(touch-down부터 손을 뗄 때까지): 비상이 들어오면 그 손가락의 이후 이동은 무시되고, 부저 때문에 거절된 손가락은 부저가 끝나도 역행을 보내지 않는다. VoiceOver 증감은 한 번마다 새 세션이다. 비상·레버에는 독점 터치가 없어 두 손 동시 조작이 가능하다.
- 상단 독(조작부를 접어도 유지): 메뉴 `seoul.drive.pause`(Esc, 라벨 “메뉴”), 즉시 정지 `seoul.drive.freeze`(P, 메뉴 없이 정지·재개), 시점, 시점 순환, 서랍.
- 서랍 밖에 항상 있는 조작(폰 가로 제외): 일시정지, 즉시 정지, 시점 순환, 마스콘, 제동, 중립, 비상, 출입문, 문 방식, ATO, 역전기 3개, 완해, 제동 투입, 조작부 표시 토글.
- ATO 버튼은 사용할 수 없을 때도 활성이다(해제 경로 보장). 값은 “지금은 사용할 수 없음”, 제목은 “ATO 불가”이고, 누르면 이유를 안내한다.
- 하드웨어 키보드를 연결해도 터치 조작부는 자동으로 접히지 않는다(`touch=1`, 접힘은 조작부 토글로만).
- 서랍 `seoul.drive.more` 안: 조명 3종, 음소거, 구동음, 운전 안내, FPS, 따라보기, 노선도, 운행 선택, 도움말, 설정. 폭 640pt 미만에서는 시점 버튼 8개도 서랍 첫 두 줄에 들어간다. 서랍은 스크롤되며, 열렸는지는 `more` 버튼의 selected 특성으로 알 수 있다. 서랍과 보조는 동시에 열리지 않는다.
- 눈높이 줄(상단 중앙, 폰 가로에서는 서랍 안): `cameraReset`은 모든 시점, `eyeUp`·`eyeDown`·`eyeHeight`는 비행이 아닌 모든 시점에서 보인다(운전실 외 라벨은 가까이/멀리).
- **폰 가로(compact height) 배치**:
  - 바로 보이는 것: 세로 마스콘(분리 핸들은 제동 레버도), 비상, 중립, 제동 한 단, 출입문, ATO, 보조 `seoul.drive.assist`, 상단 독.
  - 보조(켜지면 selected)를 열어야 보이는 것: 역전기 3개, 문 방식, 완해, 제동 투입. 회전하거나 시점을 바꾸면 다시 접힌다.
  - 시점 8개와 운전실 눈높이 조작은 서랍 안에 있다.
  - `reveal()`은 보조 대상이면 보조를, 그 밖이면 서랍을 연다. iPad와 세로 배치는 그대로다.
- 비상 버튼은 운전 오버레이, 비행 오버레이, 일시정지 패널, 조작부 숨김 시의 단독 버튼 중 정확히 하나로 늘 보인다. 누르는 순간(touch-down) 적용된다.
- 조작부 토글로 접히는 것은 레버·문 묶음과 비행 묶음뿐이다.
- 운행 선택·노선도·일시정지 패널은 넘치면 세로로 스크롤된다. `reveal()`은 요소가 있지만 가려져 있으면 패널을 스와이프한다.
- 노선도: `seoul.map.selector`(Tab, 운행 선택으로), `seoul.map.mute`(M), `seoul.map.station.<i>`(지도 옆 출발역 목록). 운행 선택: `seoul.menu.mute`, `seoul.menu.close`(라벨 “운전 계속”, 첫 실행에는 없음).
- `ready=0`일 때 레버를 역행 쪽으로 움직이면 엔진에 보내지도, 예약되지도 않는다. 출발 테스트는 `ready=1`을 기다린 뒤 레버를 움직인다.
- 설정 시트 `seoul.settings`: 닫기는 내비게이션 바 버튼 `seoul.settings.done`이다. 식별자는 셀이 아니라 컨트롤에 붙는다. 선택 행은 분할 버튼과 `choice.<i>` 선택 목록 두 방식 모두 지원한다.
  - 분할 버튼: `frameRate`(“자동”, “30Hz”, “60Hz”, 120Hz 기기에서만 “120Hz”), `quality`, `handedness`, `controlSize`
  - 스위치: `haptics`(항상 있음. 진동 장치가 없는 기기와 시뮬레이터에서는 비활성·꺼짐이고, 이름에 “사용할 수 없습니다” 이유가 들어감), `invertY`, `mute`, `lowPower`, `thermal`, `hud`, `resume`
  - 접근성 큰 글씨, 또는 분할 버튼이 한 줄에 들어가지 않는 좁은 폭(SE 세로, iPad 1/3 분할, 재생률은 약 220pt 이하)에서는 선택지 3개 이상인 `frameRate`, `quality`, `controlSize`가 셀로 바뀌고 `choice.<i>` 목록을 연다. 폭이 바뀌면 다시 판단한다. `handedness`는 계속 분할 버튼이다(`testLargestTextUsesChoiceListsAndStillChanges`)
  - 슬라이더: `renderScale`, `lookSensitivity`, `volume`
  - 읽기 전용: `status`, `powerStatus`(시스템 저전력 상태)
  - 동작 셀: `reset`, `discardSession`
  - 엔진 옵션: `option.<id>`, 하위 선택 목록 `choice.<i>`
  - 운전 중 설정을 열면 일시정지 메뉴가 함께 열린다.

## 3. macOS 기능 → 터치 접근 매트릭스

macOS 입력의 출처: `native/metal/src/app.rs`(`keyboard`, `selector`, `click`, 마우스·휠), `app/navigation.rs`(시점·일시정지·비행), `app/map.rs`, `hud/pause.rs`(일시정지 버튼 15개), `hud.rs`(도움말), `main.rs`(실행 플래그).

### 3.1 운행 선택

| macOS | iOS 터치 | 식별자 | XCUITest |
|---|---|---|---|
| ← → 계통, V 방향, ↑ ↓·휠 정차역, 역 클릭 | 버튼, 역 행 탭 | `seoul.menu.route.*`, `direction`, `station.up/down`, `station.<i>` | `ServiceSelectionTests.testRouteDirectionStationAndStart` |
| H J K L(길게 반복) | 시각 4버튼, 길게 반복 | `seoul.menu.time.*` | `testDepartureTimeButtonsAndFollowToggle` |
| 숫자 4자리·Backspace | 숫자 패드 | `seoul.menu.time`, `seoul.menu.pad.0~9`, `pad.backspace`, `pad.done` | `testDepartureTimeNumberPad` |
| Y / G / Enter / Tab·Esc / M | 토글 / 노선도 / 시작 / 운전 계속 / 음소거 | `seoul.menu.follow`, `map`, `start`, `close`, `mute` | 같은 파일, `testMenuReopensFromDrivingAndPreservesChoice` |
| (없음) | 설정 | `seoul.menu.settings` | `SettingsTests.testSheetOpensFromDrivingMenuAndPause` |

### 3.2 노선도

| macOS | iOS 터치 | 식별자 | XCUITest |
|---|---|---|---|
| + − 0 R, 휠 | 버튼, 핀치 | `seoul.map.zoomIn/zoomOut/reset/locate`, `seoul.map` | `RouteMapTests.testMapFromMenuZoomLocateAndConfirm` (G4) |
| 방향키·V·Enter | 버튼 | `seoul.map.route.*`, `station.*`, `direction`, `confirm` | 같음 |
| G·Esc·Tab | 닫기 | `seoul.map.close` | `testMapCloseReturnsToMenuWithoutStarting` |
| 운행 중 G | 일시정지 → 노선도, 같은 운행 복귀 | `seoul.pause.map` | `testMapFromDrivingFreezesAndReturnsToSameTrip` |
| 역 클릭 / Tab / M | 역 목록 탭 / 운행 선택으로 / 음소거 | `seoul.map.station.<i>`, `selector`, `mute` | `testMapStationListSelectorAndMute` |
| 드래그 이동 | 한 손가락 이동(역 선택·확대가 아님, 상하 반전 무관) | `seoul.map` | `testMapDragPansWithoutPicking`(화면 변화, 역·노선·`mapZoom` 불변), `testMapDragIgnoresInvertY`(반전 켬·끔에서 전체 보기부터 같은 드래그 → 같은 화면, 64×64 회색 축소본 차이 2% 미만). **상대 회귀 검사일 뿐 절대 방향·거리 검증은 아니다.** 두 번 모두 같은 방향으로 잘못 움직이면 잡지 못한다. 시작·끝 원본 캡처 4장을 결과 번들에 첨부해, 실패하거나 결과가 흔들리면 지도 밖 동적 요소 때문인지 구분한다 |

### 3.3 운전

| macOS | iOS 터치 | XCUITest |
|---|---|---|
| W S Z A Q(길게 반복), 1 B / | 마스콘 레버, 레버 끝 EB | `DrivingControlTests.testSingleHandleLeverCoversPowerBrakeAndRepeatButton`, `testSingleHandleLeverBrakeEndIsEmergency` |
| S 길게 | 제동 한 단 버튼 길게 | 같음 |
| , / . | 완해 / 제동 투입 | 같음 |
| 분리 핸들 | 역행 레버 `power`, 제동 레버 `brakeLever`, 제동 한 단 `brake` | `testTwinHandleLevers` |
| (없음) | ATO 불가 안내 | `testUnavailableAtoExplainsAndDoesNotEngage` |
| 문 열림 중 역행 거부, 지연 출발 금지 | 같음 | `testTractionRejectedUntilDoorsCloseAndNotQueued` |
| N / [ \ ] / F | 중립 / 역전기 / ATO | `testReverserButtons`, `testOneStopATOEngagesAndReleases` |
| 비상(1·B·/) | 비상 버튼 | `testEmergencyBrakeStopsMovingTrain`, `testEmergencyReachableFromEveryCamera`, `testEmergencyWhilePausedLookAround`, `testEmergencyFromPauseMenu`, `testEmergencyOverridesLeverHeldInPower` |
| P | 즉시 정지 버튼 | `testFreezeButtonPausesWithoutMenu` |
| U O L M T H F3 | 서랍 버튼 | `testLightsSoundAndHudToggles` |
| (없음) | 조작부 숨김(상단 독 유지), 단독 비상 버튼 | `testHidingTouchControlsLeavesEmergencyAndRestore` |
| D·Space / X | 출입문 / 문 방식 | `DoorTests` 4개. 반쯤 열린 문은 `doorPhase`가 0과 1 사이에서 일시정지 2초 동안 그대로이고, 재개 후 1에 도달하는지로 판정(일시정지 중에는 엔진이 `moving`을 보고하지 않음) |

### 3.4 시점

| macOS | iOS 터치 | XCUITest |
|---|---|---|
| 2 3 4 8 6 7 9 0 | 시점 버튼 8개(좁으면 서랍) | `CameraViewTests.testEveryCameraButton` |
| C·V | 순환 | `testCycleVisitsAllEightViewsInMacOrder` |
| ← →·Shift+↑↓·드래그 / 휠 / R | 드래그 / 핀치 / 초기화 버튼·두 손가락 탭 | `testDragLooksPinchZoomsAndResetRestores`, `testTwoFingerTapResetsView` |
| 버튼에서 시작한 드래그 | 시선도 버튼도 반응하지 않음 | `testDragDoesNotStartOnControls` |
| PageUp/Down·Shift+휠 | 눈 위치 버튼 | `testCabEyeHeightButtons` |
| Y 따라보기 | 일반 시점: 누르고 움직이는 동안 손가락 위치를 따라감, 떼거나 취소하면 목표만 해제하고 시선 유지, R은 정면. 자유·비행: Y가 켜져 있어도 상대 드래그 | `testFollowTracksFingerKeepsGazeOnReleaseAndResetsFront`, `testFollowDoesNotApplyInFlight`, `testCursorFollowToggleFromPause` |
| Y + 감도·상하 반전 | 따라보기는 절대 위치라 감도와 상하 반전에 영향받지 않음(앱은 따라보기일 때 감도·반전 전 원본 좌표를 씀. 엔진 `Host::aim`은 같은 점이면 언제나 같은 목표이고, 화면 오른쪽은 yaw +, 위쪽은 pitch +) | `testFollowIsAbsoluteRegardlessOfSensitivity`, `testFollowIsAbsoluteRegardlessOfInvertY` |
| 일시정지 메뉴 시점 | 멈춘 채 전환 | `testPauseCameraButtonsSelectWhilePaused` |

### 3.5 비행(자유·비행)

| macOS | iOS 터치 | XCUITest |
|---|---|---|
| WASD | 가상 스틱 | `FlightInputTests.testStickMovesAndReleaseStops` |
| E·Space / Q·Shift, + − | 상승·하강·속도 버튼 | `testAscendDescendAndSpeed` |
| 휠 | 핀치(이동 속도) | `testPinchChangesFlightSpeed` |
| 마우스 시선, R | 드래그, 초기화 | `testLookDragWhileFlying`, `testCameraResetInFlightReturnsToStart` |
| **키 동시 입력** | 스틱·상승·시선 세 손가락 | `testSimultaneousStickAscendAndLook`는 **XCTSkip**(6절). 순차 입력 후 축 잔류 없음 `testSequentialInputsDoNotLeaveStuckAxes`. 수동 F-SIM |

### 3.6 일시정지 메뉴와 도움말

계속 운전, 멈춘 채 둘러보기(엔진 action 1, view=flight), 운행 선택, UI 숨기기, 노선도, 도움말, 따라보기, 시점 8개, 설정. `PauseMenuAndHelpTests` 4개와 `CameraViewTests.testPauseCameraButtonsSelectWhilePaused`가 다룬다. 둘러보기 중에는 비행 오버레이와 비상만 보이고 단은 바뀌지 않는다. 도움말의 터치 안내에는 비상·시점·비행·출입문 설명이 모두 있어야 한다.

### 3.7 설정 (macOS 실행 플래그 대체, 모바일 전용)

`SettingsTests` 10개. 햅틱 스위치는 항상 있다. 지원 여부(`hapticsSupported`, 없으면 시뮬레이터는 미지원)와 스위치 활성 상태가 같은지 대조한다. 지원 기기에서는 켜고 끄며, 미지원 기기에서는 꺼짐·이유 표시와 탭해도 값이 바뀌지 않는지 확인한다. 모든 컨트롤을 실제 시트에서 조작한다. 결과는 탐침 키로 확인하고, 탐침 키가 없는 발열·이어하기는 스위치 값으로 확인한다. 시스템 저전력 상태는 읽기 전용 행과 `systemLowPower`로 확인한다.
- 재생률: ProMotion에서만 120
- 왼손 배치: 비상·마스콘이 왼쪽으로
- 버튼 크기 3단계: 커지되 안전영역 안, 겹침 없음
- 상하 반전: 세로 드래그 방향 반전
- 터치 감도: 회전량 비교
- 기본값 되돌리기, 재실행 시 유지, `-UITestReset` 초기화

### 3.8 생명주기 · 3.9 하드웨어 키보드

- `LifecycleTests` 5개: 백그라운드에서 열차 정지, 복귀 시 일시정지 메뉴, 자동 재개 없음, 입력 잔류 없음, 운행 선택·노선도 유지, 재실행.
- `HardwareKeyboardTests` 7개: macOS 키 바인딩(운전·시점·비행), 오버레이 P/G/Tab과 운행 선택 →(계통)·↓(정차역) 실제 변경(`testOverlayKeys`), Return 운행 시작(`testReturnKeyStartsTrip`), Esc(`testEscapeKeyPausesAndResumes`), F1(`testF1KeyTogglesHelp`). 길게 누름 반복은 `typeKey`로 보낼 수 없어 터치 테스트가 다룬다. Return·Esc·F1의 시뮬레이터 제약과 수동 절차는 1절과 6절 K-RET·K-ESC·K-F1.

## 4. 접근성

| 항목 | 테스트 |
|---|---|
| 화면별 `performAccessibilityAudit(.all)`: 운전·운행 선택·노선도·일시정지·도움말·설정·비행. Metal 장면의 대비 문제와 탐침은 제외 | `AccessibilityTests.testAudit*` |
| 한국어 라벨, 식별자 낭독 금지, 상태는 value로 | `testControlsHaveKoreanLabelsAndButtonTraits` |
| 엔진 HUD가 조작부를 피함: 모든 방향, 조작부 숨김, 운전실 시점에서 HUD 영역과 보이는 조작부가 겹치지 않음 | `SafeAreaLayoutTests.testEngineHudAreaAvoidsTouchControls` |
| 버튼 대비: normal·primary·danger·비활성 스타일 모두 감사의 대비 검사 대상(제외는 Metal 장면뿐). 비활성은 notEnabled, 켜짐은 selected | `testAudit*`, `testPrimaryAndDangerControlsExposeState` |
| 탐침은 UI 테스트 모드에서만 | `testDebugProbeHiddenOutsideTestMode` |
| VoiceOver로 실제 이름 “비상제동” 버튼에 닿는지, 운전·비행 두 화면 (iOS 27 `voiceOverService`). 시작 직후 `currentSpeech()`는 시스템 안내(예: “포트가 오른쪽에 있음”)일 수 있어 첫 초점으로 쓰지 않고 기록만 한다. 첫 초점은 `moveForward()` 한 번 뒤 `moveBackward()`로 실측한다: 순서가 선형이면 첫 이동 대상의 바로 앞이 스와이프 전 초점이다. 그 초점을 0번, 이후 `moveForward()`마다 1씩 센다. 실제 낭독에 “비상제동”이 0~2번째로 나와야 통과한다(낭독 3개 이내, 이전 기준과 같음). 목록 끝에서 같은 낭독이 반복되면 멈춘다. 이동 낭독이 하나도 없으면 접근성 순서와 화면을 진단으로 첨부하고 실패한다. 스냅숏 순서는 진단용일 뿐 통과 근거가 아니다. 경로는 `voiceover-path`로 첨부하고, 낭독마다 라벨이 일치하는 식별자를 진단용으로 붙인다(VoiceOver 서비스는 요소를 돌려주지 않음). 시험 전부터 켜져 있던 VoiceOver는 끄지 않고 그 시험을 실패로 멈춘다. 시험이 켠 경우만 teardown에서 끈다 | `testVoiceOverReachesEmergencyAndAnnouncesState`, `testVoiceOverReachesEmergencyInFlight` (VoiceOver가 시작되지 않으면 Skip) |
| 가장 큰 Dynamic Type, 44pt, 겹침 | `SafeAreaLayoutTests` |
| 마스콘·설정 슬라이더의 VoiceOver 위·아래 쓸기, 동작 줄이기, 스위치 제어, 음성 제어 | 수동 A-1~A-6 |

## 5. 기기·안전영역 매트릭스

iPhone은 가로와 세로(레버가 하단에 가로로 배치)를, iPad는 네 방향을 모두 검사한다. 안전영역은 앱이 탐침으로 보고한 인셋을 창 프레임에서 빼서 계산한다. XCUITest에는 안전영역 API가 없기 때문이다.

| 분류 | 대표 기기(pt) | 확인할 점 |
|---|---|---|
| 소형 iPhone, 홈 버튼 | SE 3세대 375×667 | 가장 좁은 높이, 서랍 시점 |
| 소형 iPhone, 노치 | 13 mini 375×812 | 좌우 노치 인셋 |
| 표준·대형 iPhone, Dynamic Island | 402×874, 440×956 | 섬 쪽 인셋, 120 Hz |
| iPad mini | 744×1133 | 폭 640pt 경계 |
| iPad Pro 13 | 1032×1376, Split View·Stage Manager | 창 크기 변경, 120 Hz |

필요한 기기 시뮬레이터가 목록에 없으면 먼저 만들어야 한다. 지금까지는 iPad 열만 실행했다.

## 6. 남은 커버리지 결함과 자동화 한계

남은 결함 처리 방식:
- **앱에 기능은 있는데 탐침 값만 없으면**, 실제 조작은 그대로 하고 다른 실제 근거로 판정한다.
- **기능이나 브리지 기능이 아예 없으면**, 할 수 있는 조작을 끝낸 뒤 `XCTSkip("커버리지 결함 Gn: …")`으로 멈춘다(`SeoulUITestCase.gap`).
- 무조건 실패하도록 고정한 assertion은 없고, 탐침 값을 꾸며 넣지도 않는다.

현재 열린 커버리지 결함은 없다. 출입문 상태(G9)와 오디오·HUD 설정 행(G10)은 엔진·브리지에 반영되어 테스트가 필수로 검사한다.

해결된 항목: 정적 검수에서 나온 G12(비상·레버의 독점 터치), G13(비상 뒤·부저 거절 뒤에도 같은 손가락의 이동이 엔진에 전달됨), G14(VoiceOver 비행 이동이 전후뿐)는 앱에서 해결됐다. 독점 터치를 없앴고, 레버 입력 세션 잠금을 넣었고, 스틱에 좌우 사용자 지정 동작을, 상승·하강에 0.4초 누름을 추가했다. 노선도 확대 값(`mapZoom`)이 엔진에 추가되어 `RouteMapTests`가 수치로 판정한다. 스크린샷 비교는 `mapZoom`이 비어 있는 이전 빌드용 대체 경로로만 남겨 두었다.

**동시 터치 제약과 검증 방안.** XCUITest의 공개 제스처는 모두 동기식이고 한 번에 하나의 터치 경로만 만든다. 두 손가락 동작(`pinch`, `rotate`, `twoFingerTap`)도 한 요소 안에서만 된다. 그래서 “레버를 잡은 채 다른 손으로 비상, 이어서 원래 손가락을 움직임” 같은 경우는 만들 수 없다. 검증은 세 갈래로 한다.
1. 한 손가락으로 이어지는 동작은 `press(forDuration:thenDragTo:withVelocity:thenHoldForDuration:)` 하나로 자동화한다. 예: 부저 중 거절 → 같은 손가락 이동.
2. 두 손 동작과 터치 중 키 입력은 앱 코드의 터치 라우팅(독점 터치 없음, 레버 세션 잠금)을 정적으로 확인하고, 앱 쪽 단위 시험으로 검증한다.
3. 실기기에서 F-SIM-5·F-SIM-6을 확인한다.

원리상 XCUITest로 불가능한 것:
- **서로 다른 요소에 대한 동시 독립 터치.** 공개 제스처는 모두 동기식이다. `pinch`·`rotate`·`twoFingerTap`은 한 요소 위의 두 손가락 동작뿐이다. Xcode 27.2 XCUIAutomation에는 다중 경로 터치 합성 API가 없고, 비공개 API는 쓰지 않는다. → 터치 라우터의 단위 시험과 수동 F-SIM으로 검증한다.
- 레버를 누른 채 다른 버튼을 탭하는 동작. 테스트는 레버를 누르고 뗀 뒤 비상을 누르는 순서로 근사한다.
- 렌더 품질, 실제 fps·발열, 햅틱 체감, 오디오 출력, 전화 수신에 의한 중단.

수동 점검표(실기기):

| ID | 점검 |
|---|---|
| F-SIM-1 | 비행에서 왼손 스틱 대각 + 오른손 상승 길게 → 대각 상승이 끊기지 않음 |
| F-SIM-2 | 위 상태에서 세 번째 손가락으로 시선 드래그 → 이동이 멈추지 않음 |
| F-SIM-3 | 스틱이나 마스콘을 잡은 채 비상 탭 → 즉시 비상, 다른 입력 유지 |
| F-SIM-4 | 손가락 하나만 떼면 그 축만 0. 모두 떼면 표류 없음 |
| F-SIM-6 | 마스콘을 끄는 중 외장 키보드 1 · / · B → 즉시 비상. 이어서 그 손가락을 움직여도 비상 유지 |
| F-SIM-5 | 한 손으로 마스콘을 역행에 잡은 채 다른 손으로 비상 → 즉시 비상. 이어서 원래 손가락을 위아래로 움직여도 비상 유지. 손을 뗐다가 새로 잡아야만 풀림 |
| A-7 | VoiceOver로 비행 스틱 위·아래 쓸기(전후), 동작 메뉴 “왼쪽/오른쪽으로 이동”, 상승·하강 버튼(0.4초) → 여섯 방향 각각 실제 위치(`eye`)가 바뀜. XCUITest의 VoiceOver 서비스는 조정·사용자 지정 동작을 보낼 수 없어 수동 |
| A-1 | VoiceOver로 마스콘 위·아래 쓸기 → “역행 2단” 같은 낭독과 함께 단이 바뀜 |
| A-2~A-6 | 동작 줄이기, 굵은 텍스트, 스위치 제어로 비상 도달, 음성 제어 “비상제동 탭”, 대비 증가 |
| K-RET | **필수.** 실기기(iPad)에 하드웨어 키보드를 연결하고 실제 키로: 운행 선택에서 Return → 운행 시작(`menu=0`). 숫자 입력 중(HHMM 미완성)에는 Return이 운행을 시작하지 않음. 노선도에서 Return → 선택 확정 |
| K-ESC | **필수.** 실기기(iPad)에 하드웨어 키보드를 연결하고 시뮬레이터가 아닌 실제 키로: 운전 중 Esc → 일시정지 메뉴가 열림(`pause=1`). 다시 Esc → 닫히고 운행 재개. 운행 선택·노선도에서 Esc → 이전 화면으로. 설정 시트가 열린 상태에서 Esc → 시트만 닫히고 운행 상태는 그대로 |
| K-F1 | **필수.** 같은 환경에서 운전 중 F1 → 도움말 열림, 다시 F1 → 닫힘. Fn 키가 필요한 키보드는 Fn+F1로도 확인 |
| L-1 | 운전 중 전화 수신 → 자동 일시정지, 통화 후 오디오 복귀 |
| L-2 | 화면 가장자리 시스템 제스처가 시선 드래그와 충돌하지 않음 |
| L-3 | 저전력 모드·발열 변화 시 화질 자동 하향과 “현재 적용” 행 안내 |
| P-1 | ProMotion 120 Hz 설정 시 프레임 간격 8.3 ms 안정 |
| P-2 | iPad Split View 1/3 폭에서 서랍 밖 조작 노출, 겹침 없음 |

## 6.1 실행 기록과 재현

재현: 1절 명령으로 Debug 빌드 후 실행한다. 한 시험만 다시 볼 때는 `-only-testing:SeoulMetalUITests/<분류>/<시험>`을 붙인다. 실패 원인은 결과 번들 첨부로 본다(`xcrun xcresulttool export attachments --path <결과>.xcresult --output-path <폴더> --test-id '<분류>/<시험>()'`). 첨부 이름:
- `timeout-<단계>-screen`·`-tree`: `waitFor` 시간 초과 때 화면, 탐침, 접근성 트리
- `orientation-<n>-*`, `safe-frame-unsettled-*`: 회전 후 창이 멈추지 않음
- `audit-<화면>`(감사가 요소를 지정하지 않으면 같은 이름의 `-screen`·`-tree`도)
- `voiceover-path`: 시작 낭독, 첫 초점부터의 낭독 순서와 일치 식별자, VoiceOver 호출 기록
- 앱 로그의 `SeoulMetal AX <id> window=… ax=…`: 탭이 빗나가면 창 좌표와 XCUITest 프레임을 비교

### 빌드7 (iPad 시뮬레이터, iOS 27.0, 가로 시작, VoiceOver 꺼진 상태에서 시작)

당시 104개 중 통과 85, 실패 5, 건너뜀 14. 이후 추가된 Return·Esc·F1 독립 시험 3개는 이 집계에 없다.

건너뜀 14개:
- `CompactLandscapeTests` 9개: iPad는 폰 가로 배치 대상이 아님
- 동시 입력 3개: `testEmergencyHoldsWhileOtherFingerStillMovesLever`, `testKeyboardEmergencyHoldsWhileFingerStillMovesLever`, `testSimultaneousStickAscendAndLook`(수동 F-SIM)
- 부저 구간 2개: `testInputsDuringDepartureToneAreNotQueued`, `testRefusedTractionStaysRefusedForTheSameFinger`. 시작 시 이미 `ready=1`이라 부저 중 입력을 재현하지 못함

빌드7에서 통과로 확인된 주요 항목:
- VoiceOver(운전·비행): 시작 낭독 “서울 지하철 Metal 비상제동 버튼”, 앞→뒤 이동으로 잰 첫 초점 “비상제동 버튼”, 비상제동 위치 0
- `testHalfOpenDoorFreezesDuringPauseAndResumes`: `doorPhase`로 반개 정지와 재개 후 열림 판정
- `testEveryPauseItem`: 일시정지 메뉴에서 연 운행 선택·노선도를 닫으면 일시정지 메뉴로 돌아옴
- `testInvalidPadEntryLeavesStartAvailable`

실패 5개(빌드7 당시 기록. 현재 상태는 마지막 열과 0절):

| 시험 | 결과 | 원인 | 상태 |
|---|---|---|---|
| `AccessibilityTests.testAuditFlight` | 감사 “Text clipped” | 감사가 요소를 지정하지 않음. 첨부 화면·트리로 확인 필요 | 최신 단독 재실행(2026-12-17)에서 실제 실행 통과. 같은 재실행의 `FlightInputTests`는 통과 7·건너뜀 1. 전체 묶음 재실행 결과는 아직 없음 |
| `AccessibilityTests.testAuditMenuMapPauseHelpSettings` | 감사 “Text clipped” | 같음 | 빌드12에서는 테스트 동선 오류(도움말 복귀 뒤 `AXID.Drive.settings` 조회)로 실패. 빌드13에서 `pause.settings` 동선으로 재실행해 5개 화면 감사 통과 |
| `HardwareKeyboardTests.testOverlayKeys` | P 정지·재개는 통과, Esc 뒤 `pause=0` | **확인됨(2026-12-17 계측, 아래 Return·Esc·F1 기록).** 이 시뮬레이터는 XCUITest가 합성한 Return·Esc·F1을 앱에 전달하지 않음 | Return·Esc·F1을 독립 시험으로 분리. 이 시뮬레이터에서는 실패로 기록, 실기기 **미검증**(K-RET·K-ESC·K-F1) |
| `SafeAreaLayoutTests.testDrivingPrimaryControlsInsideSafeAreaInEveryOrientation` | 가로 왼쪽→오른쪽 직후 창을 (591, −317, 27.6×1449)로 읽음 | 확인됨(로그): 가로↔가로 회전은 비율이 같아 회전 시작 전에 동기화가 끝났고, 회전 애니메이션 중의 기울어진 외곽 상자를 창으로 읽음 | 테스트 수정, 빌드9 재검사 통과(아래) |
| `ServiceSelectionTests.testRouteDirectionStationAndStart` | `seoul.menu.station.27` 터치 불가 | 미분석 | 빌드9 재검사 통과 |

### Return·Esc·F1 미전달 계측 기록 (2026-12-17, iPad Native Test iOS 27.0, 하드웨어 키보드 배열 2SetHangul)

DEBUG 임시 계측(`pressesBegan/Ended`의 모든 키, Esc `UIKeyCommand` 동작, `keyCommands` 조회)으로 측정했고, 계측은 원복했다.

| 합성 키 | 앱 도착 | 비고 |
|---|---|---|
| P | 도착(usage 0x13, 문자 ‘ㅔ’) | 한글 배열이라 문자는 한글, 키 코드는 정상 |
| Tab, →, `[` | 도착(0x2B, 0x4F, 0x2F) | |
| Esc (`element.typeKey`, `app.typeKey` 5회) | **도착 안 함** | `pressesBegan`과 `wantsPriorityOverSystemBehavior` 키 명령 모두 호출 없음. `keyCommands`는 조회됨, 모달 없음 |
| Shift+Esc | Shift(0xE1)만 도착 | |
| F1 (2회) | **도착 안 함** | |
| Return (`XCUIKeyboardKey.return`, 0x28) | **도착 안 함** | 같은 시험에서 P 0x13, G 0x0A, Tab 0x2B, → 0x4F, ↓ 0x51은 도착. 엔진 `hid_key`(0x28→Enter)와 선택 화면 Enter 처리는 정상 |
| 키패드 ⌤ (`XCUIKeyboardKey.enter`) | Control+C(0xE0 + 0x06)로 도착 | 테스트 오류: Return(`XCUIKeyboardKey.return`, 0x28)으로 교체 |

배제한 가설: 키보드 포커스 시스템(`shouldUpdateFocus` → false에서도 포커스 갱신 0회, Esc 미도착), 한글 배열의 키 명령 현지화(`allowsAutomaticLocalization = false`에도 변화 없음).
결론: Return·Esc·F1 앱 처리는 이 시뮬레이터에서 **미검증**이다. 독립 시험은 이 시뮬레이터에서 실패로 남는다(기준 완화·예상 실패 표시 없음). 실기기 수동 K-RET·K-ESC·K-F1로 검증해야 하며, 결과가 나올 때까지 통과로 세지 않는다.

### 빌드7 이후 수정(빌드9 재검사 통과)

- `syncOrientation`: 방향이 실제로 바뀌면 0.6초 기다린 뒤, 창이 화면 안(스크린샷 긴 변 기준)에 있고, 요청 방향의 비율이고, 0.2초 간격 세 번 같은 값일 때만 진행한다. 아니면 진단을 첨부하고 실패한다.
- `safeFrame`: 같은 조건으로 멈춘 창에서만 계산하고, 아니면 진단을 첨부하고 실패한다. 안전영역 포함·44pt·겹침 판정 기준은 그대로다.
- 재현: `-only-testing:SeoulMetalUITests/SafeAreaLayoutTests`.

### 이전 실행에서 고친 테스트 쪽 오류

- **VoiceOver 상태 관리.** 단언이 테스트를 멈추면 Swift `defer`가 실행되지 않아 VoiceOver가 켜진 채 남을 수 있었다. 이 상태에서는 이후 탭이 포커스 이동이 되어 연쇄 실패가 난다(1차 실행에서 관찰, 원인은 가설). 지금은 다음처럼 한다.
  - 시험이 켠 VoiceOver만 `addTeardownBlock`과 단언 전 명시적 끄기로 복구한다.
  - 시험 전부터 켜져 있었거나 출처를 모르면 끄지 않는다. 진단을 남기고 그 시험을 실패로 멈춘다.
- **VoiceOver 첫 초점.** 시작 직후 낭독은 시스템 안내일 수 있다(빌드5: “포트가 오른쪽에 있음”). 그때 앞으로만 이동하면 첫 초점(비상제동)이 기록되지 않았다. 앞→뒤 이동으로 첫 초점을 재도록 바꾸었고, 빌드7에서 위치 0으로 확인했다.
- **반쯤 열린 문.** 일시정지 중에는 엔진이 `doors_moving=false`를 보고하므로 `doors=moving`으로는 구조상 판정할 수 없었다. `doorPhase`로 바꾸었다.
- **일시정지 메뉴 복귀.** 일시정지 메뉴에서 연 화면을 닫으면 일시정지 메뉴로 돌아오고, 운전 독의 메뉴 버튼은 숨는다. `openPause`는 이미 일시정지 메뉴면 누르지 않는다.
- **탭 지연.** `waitForExistence`는 요소가 이미 있어도 약 1초 걸린다. `reveal`은 먼저 현재 상태를 확인한다.
- **자유·비행 시점의 비상.** `testEmergencyReachableFromEveryCamera`가 자유·비행 시점에도 중립 버튼을 찾았다. 이 시점은 비행 조작부로 바뀌어 마스콘·중립이 없으므로 이를 반영해 고쳤다(빌드7 통과).
- **그 밖.** `testDebugProbeHiddenOutsideTestMode`는 일반 진입 화면 기준으로 본다. `testCabEyeHeightButtons`는 운전실 앞/뒤를 좌석 이동으로 판정한다.

## 7. UX 검토 의견 반영

검토 의견(P0 1~5, P1 제안 6·7)을 아래 테스트로 옮겼다. 배치를 한쪽으로 고정하는 검사보다 안전영역과 손가락 접근성 검증을 우선한다.

| 의견 | 테스트 |
|---|---|
| 비상: 모든 운행·둘러보기 시점에서 하단 엄지권, 다른 조작과 간격, 한 번에 하나, HUD를 꺼도 유지 | `SafeAreaLayoutTests.testEmergencyInBottomThumbZoneEverywhere`(모든 방향×시점 8개, HUD 꺼짐, 조작부 숨김, 둘러보기, 간격 8pt 이상), `testEmergencyFromPauseMenu`, `CompactLandscapeTests.testDrawerKeepsEmergencyReachable` |
| 비행 휠은 확대가 아니라 속도이므로 ± 버튼 필수 | `FlightInputTests.testAscendDescendAndSpeed`, `testPinchChangesFlightSpeed`, `CompactLandscapeTests.testCamerasAndEyeControlsThroughDrawer` |
| 스틱+상하+시선 동시 입력 | XCUITest로 불가, 수동 F-SIM-1~4 |
| 핀치 후 손을 떼도 탭이 되지 않음 | `CameraViewTests.testPinchReleaseIsNotATap`(운전실·비행) |
| 부저 중 W/Z/F 재예약 금지 | `DrivingControlTests.testInputsDuringDepartureToneAreNotQueued`(시작 시 이미 부저가 끝났으면 Skip) |
| 부저 중 거절된 같은 손가락이 다른 단으로 옮겨도 역행 금지 | `testRefusedTractionStaysRefusedForTheSameFinger` |
| 비상 뒤 원래 마스콘 손가락을 움직여도 비상 유지(터치·외장 키) | 앱 반영 확인. 자동화 불가(동시 입력): `testEmergencyHoldsWhileOtherFingerStillMovesLever`, `testKeyboardEmergencyHoldsWhileFingerStillMovesLever` Skip, F-SIM-5·6 |
| SE 667×375 큰 버튼 + 분리 핸들 + 서랍 열림에서 비상 중심 터치(좌우 배치 모두) | `CompactLandscapeTests.testEmergencyCentreHittableWithLargestButtonsTwinAndDrawer` |
| SE 667×375 큰 버튼, 운전실 서랍 끝(높이·R), 보조와 독·서랍 겹침, 투핸들·좌우 전환 | `CompactLandscapeTests` 3개 추가 |
| VoiceOver 비행 여섯 방향 이동 | 앱 반영 확인. 자동화 불가, A-7 |
| 비상·시점 변경·모달·취소·백그라운드에서 반복 해제 | 취소: `testBrakeRepeatStopsWhenFingerSlidesOff`. 비상: `testEmergencyOverridesLeverHeldInPower`. 백그라운드: `LifecycleTests`. 누른 채 다른 조작을 하는 경우는 수동 F-SIM-3, D-1 |
| 6·7(배치 제안, P1) | 좌우 고정 단언을 두지 않는다. 왼손 배치는 설정 기능 테스트로만 확인 |
| 667×375, 좁은 iPad 창, VoiceOver, 키보드를 연결해도 터치 경로 유지 | 5절 매트릭스(SE 가로 667×375, Split View 1/3), `AccessibilityTests`의 VoiceOver, `HardwareKeyboardTests`(키보드 연결 시 `touch=1`, `engineTouch=1`) |

## 8. 파일

| 파일 | 내용 |
|---|---|
| `AXID.swift` | 식별자 계약 |
| `SeoulUITestCase.swift` | 실행 인자, 탐침 파서, 대기, 서랍, 레버 보정, 설정 시트, 안전영역·겹침, `reachSpeed`, `gap` |
| `CompactLandscapeTests.swift` | 폰 가로(SE 667×375 포함): 바로 보이는 조작, 보조 패널 열기·조작·접힘(회전·시점), 서랍의 시점·눈높이, 아주 큰 버튼에서 서랍 끝(눈높이·R) 도달, 보조와 독·서랍 겹침, 투핸들·왼손 배치, 서랍과 비상 |
| `SafeAreaLayoutTests.swift` | 방향별 안전영역, 44pt, 겹침(상단 독과 조작부 토글 포함), 엄지 영역, Dynamic Type, 엔진 HUD 영역, 회전 |
| `ServiceSelectionTests.swift` | 운행 선택, 숫자 패드 |
| `RouteMapTests.swift` | 노선도 |
| `DrivingControlTests.swift` | 마스콘·제동·역전기·ATO·비상·조명·조작부 숨김 |
| `DoorTests.swift` | 출입문 |
| `CameraViewTests.swift` | 시점·시선·초기화·눈높이 |
| `FlightInputTests.swift` | 비행과 동시 입력 한계 |
| `PauseMenuAndHelpTests.swift` | 일시정지 메뉴·둘러보기·도움말 |
| `SettingsTests.swift` | 설정 시트 전 행 |
| `LifecycleTests.swift` | 백그라운드 복귀·재실행 |
| `AccessibilityTests.swift` | 감사·라벨·VoiceOver |
| `HardwareKeyboardTests.swift` | iPad 키보드 동등성 |
