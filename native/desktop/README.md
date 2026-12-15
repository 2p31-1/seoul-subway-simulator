# macOS용 서울 지하철 시뮬레이터

`SeoulSubway.app`을 열면 노선도에서 출발역을 선택하고 웹 버전과 같은 시뮬레이션을 운전할 수 있습니다. 앱 안에 서울 모드의 지도, 차량, 선로, 소리와 게임 코드를 담습니다. 실행할 때 Node.js나 별도의 웹 서버를 설치할 필요가 없습니다.

## 빌드와 실행

macOS에서 Rust와 Cargo, Xcode Command Line Tools가 필요합니다. 현재 Mac의 CPU용 앱을 만듭니다. 앱의 최소 버전은 macOS 13으로 설정했으며 Apple Silicon에서 실행을 확인했습니다. Intel Mac과 macOS 13에서의 동작은 별도 검증이 필요합니다.

저장소 루트에서 다음 명령을 실행합니다. 최신 `dist/client`가 있으면 첫 줄을 생략할 수 있습니다.

```sh
npm run build
native/desktop/build-app.sh dist/client
open native/desktop/build/release/SeoulSubway.app
```

인자를 생략하면 `dist/client`를 사용합니다. 다른 빌드를 확인하려면 해당 `dist` 또는 `dist/client` 경로를 지정합니다. 앱은 웹 빌드 시점의 복사본을 사용합니다. 내용을 갱신하려면 앱을 닫고 웹 빌드와 패키지 생성을 다시 실행하세요.

빌드 스크립트는 외부 Rust 패키지 없이 오프라인으로 컴파일하고 앱을 로컬용 임시 서명으로 검증합니다. 다른 Mac에 배포하기 위한 Developer ID 서명과 공증은 포함하지 않습니다. 도쿄 모드에 필요한 별도 서버도 포함하지 않습니다.

## 조작

- **직접 운전**을 선택한 뒤 정차 중 스페이스바로 문을 닫고 W로 가속합니다. 화면의 제동·중립·가속 버튼도 사용할 수 있습니다.
- ⌃⌘F로 전체 화면을 전환합니다. ⌘R은 주행을 끝내고 홈 화면을 다시 엽니다.
- ⌘[로 이전 화면에 돌아갑니다. ⌘W로 창을 닫거나 ⌘Q로 앱을 종료합니다.

## 실행 구조

Rust 실행 파일이 매번 새 `127.0.0.1` 포트에서 앱에 담긴 정적 파일을 제공합니다. HTTP 서버는 앱과 함께 종료됩니다. 로컬 경로에서 모듈, 한글 파일명, 오디오 구간 요청과 `application/wasm`을 처리합니다.

AppKit 창과 [WKWebView](https://developer.apple.com/documentation/webkit/wkwebview)는 macOS SDK를 통해 연결합니다. 게임의 3D 장면은 기존 WebGL 2 렌더러를 사용합니다. GPU 가속 방식은 macOS와 WebKit이 결정합니다. 이 실행 파일에는 Metal을 직접 호출하는 렌더러나 DLSS가 없습니다.

앱은 [임시 WebKit 데이터 저장소](https://developer.apple.com/documentation/webkit/wkwebsitedatastore/nonpersistent%28%29)를 사용하고 게임 설정 `ts:prefs:v1`만 앱 환경설정에 보관합니다. 자동 주행 검사는 이 환경설정을 읽거나 바꾸지 않습니다.

## 실행 검사

```sh
cargo test --manifest-path native/desktop/Cargo.toml --offline --locked
native/desktop/smoke.sh dist/client
```

첫 명령은 로컬 서버의 파일 경로, 요청 방식, MIME 유형과 오디오 구간 응답을 검사합니다. 둘째 명령은 화면을 표시할 수 있는 macOS 로그인 세션에서 디버그 앱을 빌드하고 실행합니다. 검사 중에는 앱 창을 열어 두세요. 창이 가려져 WebKit이 화면 갱신을 중단하면 디버그 검사에서만 타이머로 프레임을 진행하고 `FRAME hidden WebKit`을 출력합니다. 이 경우 주행과 캡처는 검사하지만 실제 표시 주기를 검증할 수 없습니다.

경의중앙선 서빙고역에서 지평 방면을 선택한 뒤 낮, 맑음, 낮은 화질, 음소거로 운전실을 엽니다. 스크립트가 게임에 스페이스바와 W 키 입력을 전달합니다. WebGL 2 상태, 시계 진행, 정지 상태에서 8 km/h 이상 가속, 다음 역 한남 표시와 두 화면의 중앙부 명암 차이를 검사합니다. `wasm/rail_core.wasm`이 있는 빌드는 WebKit의 스트리밍 컴파일도 확인합니다.

성공하면 터미널에 `PASS`를 출력하고 앱을 닫습니다. 노선도와 운전실 캡처는 `native/desktop/build/debug/menu.png`와 `native/desktop/build/debug/smoke.png`에 저장합니다. 스크립트 오류나 제한 시간 초과 시 종료 코드는 0이 아닙니다.
