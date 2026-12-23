# iOS·iPadOS 앱 시험

시험은 실제 앱을 시뮬레이터에서 손가락으로 조작하는 XCUITest다. 화면의 단추와 글자는 화면 낭독기 요소로 찾는다. 기본 화면의 요소는 엔진이, 이전 화면(Debug 빌드의 `-SceneWeb 1`, 웹 페이지와 Metal)의 요소는 WebKit이 만든다. 화면의 구조는 [docs/metal-parity/ios-scene.md](../../docs/metal-parity/ios-scene.md)에 있다.

| 파일 | 확인하는 것 |
|---|---|
| `WebSceneTests` | 이전 화면: 출발, 문 닫기, 가속, 시점, 일시정지, 회전, 앱 전환 |
| `NativeGameTests` | 기본 화면: 같은 조작과 레버 끌기, 탑승, 설정, 목록, 역 검색, 장면을 여는 중의 앱 전환, 가로 iPhone에서 일시정지 메뉴를 손가락으로 내리기, 대화상자 바깥과 큰 단추 사이를 눌러도 아무 일이 없는지, 장면을 두 번 두드리면 시점이 돌아오는지, 지도를 두 손가락으로 벌려도 역이 바뀌지 않는지(오므리기는 시험 도구의 손가락 하나가 저작권 링크에 닿아 시험하지 못함), 시간표에서 고른 급행(1호선 동인천 → 용산), 노선 여덟 번 바꾸기(메모리는 기록만 하고 합격 기준은 없음), 통화 중단(Debug), 달리는 중에 강제 종료한 앱을 다시 열어 계속하기, 키보드와 시간 휠에 가리지 않는 입력란, 휠로 정한 시각이 설정에 남는지, 외장 키보드 |
| `RotationTests` | 두 화면을 시작·주행·일시정지·설정에서 양쪽으로 돌리고 그림의 가로세로비를 검사 |
| `WindowTests` | iPad에서 창의 모서리를 끌어 크기를 바꾸며 시작 화면, 주행, 회전, 설정, 역 검색을 확인. 시스템의 창 단추와 겹치는 단추가 없는지 검사. 끝나면 전체 화면으로 되돌린다. iPhone에서는 건너뛴다 |
| `AccessTests` | Apple의 접근성 검사로 시작 화면, 역 검색, 설정, 주행, 메뉴, 일시정지를 살핌. 설정의 스위치가 켬·끔을 알리는지도 봄. 누르는 크기는 웹과 같은 값이라 검사하지 않는다 |
| `PictureTests` | 웹 화면과 비교할 그림([방법](../../docs/metal-parity/ios-scene.md#웹-화면과-비교)). 조작이 되는지만 검사 |
| `SoundTests` | 다른 앱에 5초·60초 다녀온 뒤 정차 중·주행 중·방송 중·통화 중(Debug)에 구동음과 다음 방송이 다시 나는지, 메모리 합성이 늦거나 되지 않을 때 시스템이 방송을 한 번만 직접 읽는지. 소리는 나지 않는다(아래 `quiet`). 앱이 알려 주는 믹서의 출력 크기와 끝까지 나온 방송 줄 수로 판정한다 |
| `SoundTests`의 `testComesBackFromTheReportOfAProblem` | 가로 화면에서 설정을 끝까지 내려 문제 신고를 누르고 Safari에 다녀온 뒤 `계속 운행`과 소리, 다음 방송이 정상인지. 주소는 `-NativeLinks`로 없는 곳에 돌려 놓는다(Debug) |
| `PortalTests` | 1호선 서울역에서 남영까지 달리며 늦게 나온 그림을 파일에 기록(합격 기준은 없음) |

```sh
cd native/ios
xcodebuild test -project SeoulMetal.xcodeproj -scheme SeoulMetal -destination 'platform=iOS Simulator,name=<기기>' \
  -derivedDataPath build/scene -resultBundlePath build/result.xcresult RUST_PROFILE=release \
  -only-testing:SeoulMetalUITests/RotationTests
xcrun xcresulttool export attachments --path build/result.xcresult --output-path build/pictures   # 단계마다 남긴 그림
```

`WebSceneTests`와 `PortalTests`의 일부는 이전 화면을, `RotationTests`는 앱이 알려 주는 그림 크기(`-PictureProbe 1`)를, `testGoesOnDuringACall`은 시험이 알리는 가짜 통화를 쓰므로 Debug에서만 된다. Release에서는 건너뛴다. 나머지는 `-configuration Release`로 배포본과 같은 앱을 시험할 수 있다.

`RUST_PROFILE=release`를 주지 않으면 엔진이 매우 느려 시험이 시간을 넘긴다. 실행 인자는 `SceneWebViewController.swift`와 `NativeGameViewController.swift`의 첫머리에 있다.

### 소리

시뮬레이터는 Mac 스피커로 소리를 낸다. 그래서 시뮬레이터에서는 앱이 오디오 장치·오디오 세션·안내방송 합성기를 열지 않는다.

| 환경변수 | 동작 |
|---|---|
| (없음) | 시뮬레이터는 무음, 실기기와 macOS는 평소대로 재생 |
| `SEOUL_AUDIO=1` | 시뮬레이터에서도 재생. `simctl launch`에는 `SIMCTL_CHILD_SEOUL_AUDIO=1`로 넘긴다 |
| `SEOUL_AUDIO=quiet` | 시뮬레이터에서도 장치·세션·합성기를 실제로 열되 장치에는 0만 보낸다. 소리 없이 재생 과정을 시험할 때 쓴다. 화면 왼쪽 위와 로그에 소리 상태를 1초마다 적는다 |
| `SEOUL_SPEECH=direct` | 안내방송을 메모리에 합성하지 않고 시스템이 바로 재생하게 한다. 대체 경로를 시험할 때 쓴다 |
| `SEOUL_SPEECH=late:3` | 모든 줄의 메모리 합성이 3초 늦게 나오는 것처럼 한다. 큰 값을 주면 응답이 없는 경우가 된다 |
| `SEOUL_MUTE=1` | 모든 플랫폼에서 무음. `SEOUL_AUDIO`보다 우선한다 |

소리 상태는 설정의 'FPS 표시'를 켜도 나온다. 차례로 세션의 마지막 요청과 출력 장치, 장치가 표본을 가져간 횟수와 그동안의 최대 크기(1000이 최대), 음성 수, 미리 합성한 줄 수, 방송한 줄·끝난 줄·실패한 줄, 마지막 줄의 결과다. 소리가 안 난다는 제보에는 이 화면을 함께 받는다.

통화와 전경 복귀 때의 상태 순서는 시뮬레이터 없이 `native/ios/checks/audio-state.sh`로 검사한다.

### 사람이 확인할 것

외장 키보드의 Esc(시험 도구가 앱에 보내지 않는다), 화면 낭독기로 조작, 진동, 실제 통화로 끊긴 소리가 돌아오는지, 실기기에서 홈으로 갔다 온 뒤의 소리와 실기기 음성의 합성 시간, 실기기의 프레임·발열·메모리는 자동 시험에 없다.
