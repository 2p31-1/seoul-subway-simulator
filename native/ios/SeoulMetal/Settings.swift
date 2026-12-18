// Settings.swift — SeoulMetal iOS 설정
//
// 보이는 항목은 모두 실제로 동작한다.
// - 화면 재생률·해상도·발열/저전력 대응: Swift에서 CADisplayLink와 CAMetalLayer.drawableSize에
//   적용한다. 해상도는 wgpu가 surface.configure 때 drawableSize를 덮어쓰므로 layer에 직접 쓰지 않고
//   스케일된 물리 픽셀과 scale_factor를 엔진 resize(w,h,scale_factor)에 넘긴다(renderTarget).
// - 렌더 옵션(msaa 1|4, shadow 0|1024|2048, reflections, crowd, traffic, frame_latency 1–2):
//   렌더 담당 Renderer::render_options()와 같은 id·범위로 브리지(seoul_metal_* ABI 어댑터)에 넘긴다.
// - 오디오·HUD·세션 복원: 브리지가 지원을 알릴 때만 화면에 나온다(가짜 토글은 두지 않는다).
// - 터치 감도·좌우 배치·햅틱: 운전 UI가 읽어 쓰는 값이고, 햅틱은 SeoulHaptics에서 실제로 울린다.

import UIKit
import QuartzCore
import CoreHaptics

// MARK: - 값 종류

/// 화면 재생률 선택. 120은 기기가 지원할 때만 고를 수 있다.
public enum SeoulFrameRate: String, Codable, CaseIterable, Sendable {
    case automatic, fps30, fps60, fps120

    public var fps: Int? {
        switch self {
        case .automatic: return nil
        case .fps30: return 30
        case .fps60: return 60
        case .fps120: return 120
        }
    }

    var title: String {
        switch self {
        case .automatic: return "자동"
        case .fps30: return "30Hz"
        case .fps60: return "60Hz"
        case .fps120: return "120Hz"
        }
    }

    var accessibilityTitle: String {
        switch self {
        case .automatic: return "자동"
        case .fps30: return "초당 30프레임"
        case .fps60: return "초당 60프레임"
        case .fps120: return "초당 120프레임"
        }
    }
}

/// 렌더 담당이 정한 iOS 품질 단계. 직접 바꾸면 `custom`이 된다.
public enum SeoulQualityPreset: String, Codable, CaseIterable, Sendable {
    case high, medium, low, custom

    var title: String {
        switch self {
        case .high: return "고급"
        case .medium: return "중급"
        case .low: return "저급"
        case .custom: return "사용자 지정"
        }
    }
}

/// 엔진이 받는 MSAA 표본 수(1 또는 4).
public enum SeoulMSAA: Int32, Codable, CaseIterable, Sendable {
    case off = 1, x4 = 4
    var title: String { self == .off ? "끔" : "4배" }
}

/// 그림자맵 해상도. 0은 그림자 끔.
public enum SeoulShadowMap: Int32, Codable, CaseIterable, Sendable {
    case off = 0, medium = 1024, high = 2048
    var title: String {
        switch self {
        case .off: return "끔"
        case .medium: return "1024"
        case .high: return "2048"
        }
    }
    var accessibilityTitle: String {
        switch self {
        case .off: return "끔"
        case .medium: return "1024 픽셀"
        case .high: return "2048 픽셀"
        }
    }
}

/// 운전 조작부(마스콘)를 둘 쪽.
public enum SeoulControlsSide: String, Codable, CaseIterable, Sendable {
    case right, left
    var title: String { self == .right ? "오른쪽" : "왼쪽" }
}

/// 화면 조작 버튼 크기. 운전 UI가 버튼 최소 크기에 `scale`을 곱한다.
public enum SeoulControlSize: String, Codable, CaseIterable, Sendable {
    case regular, large, xlarge
    public var scale: CGFloat {
        switch self {
        case .regular: return 1.0
        case .large: return 1.25
        case .xlarge: return 1.5
        }
    }
    var title: String {
        switch self {
        case .regular: return "보통"
        case .large: return "크게"
        case .xlarge: return "아주 크게"
        }
    }
}

// MARK: - 저장되는 설정

public struct SeoulSettings: Codable, Equatable, Sendable {
    public static let currentVersion = 1
    public var version = SeoulSettings.currentVersion

    // 화면
    public var frameRate: SeoulFrameRate = .automatic
    public var preset: SeoulQualityPreset = .high
    /// 사용자 지정일 때의 렌더 배율(0.5–1.0). 프리셋일 때는 프리셋 값이 쓰인다.
    public var renderScale: Float = 0.85
    public var msaa: SeoulMSAA = .x4
    public var shadowMap: SeoulShadowMap = .high
    public var reflections = true
    /// 승강장 군중·도로 교통 그리기(끄면 GPU만 절감, 시뮬레이션은 유지).
    public var crowd = true
    public var traffic = true
    /// iOS Fifo 표시 대기열 길이(1–2). 1은 입력 지연이 짧고 2는 프레임이 고르다.
    public var frameLatency: Int32 = 2

    // 발열·전력
    public var adaptToThermal = true
    public var followLowPowerMode = true

    // 조작
    public var touchSensitivity: Float = 1.0
    public var controlsSide: SeoulControlsSide = .right
    public var controlSize: SeoulControlSize = .regular
    /// 시점 드래그의 세로 방향을 뒤집는다(운전 UI가 seoul_metal_look의 dy 부호에 반영).
    public var invertY = false
    public var hapticsEnabled = true

    // 오디오·HUD (브리지 지원 시)
    public var masterVolume: Float = 1.0
    public var muted = false
    public var hudVisible = true

    // 세션 (브리지 지원 시)
    public var resumeLastSession = true

    /// 엔진 JSON에만 있고 Swift가 의미를 모르는 렌더 옵션의 실제값(id → values 중 하나, toggle은 0/1).
    public var extraRenderOptions: [String: Int32] = [:]

    public init() {}

    private enum CodingKeys: String, CodingKey {
        case version, frameRate, preset, renderScale, msaa, shadowMap, reflections, crowd, traffic, frameLatency
        case adaptToThermal, followLowPowerMode, touchSensitivity, controlsSide, controlSize, invertY, hapticsEnabled
        case masterVolume, muted, hudVisible, resumeLastSession, extraRenderOptions
    }

    /// 항목이 빠졌거나 모르는 값이어도 그 항목만 기본값으로 두고 나머지 저장값은 살린다.
    public init(from decoder: Decoder) throws {
        self.init()
        let c = try decoder.container(keyedBy: CodingKeys.self)
        func read<T: Decodable>(_ key: CodingKeys, _ target: inout T) {
            if let v = try? c.decodeIfPresent(T.self, forKey: key) { target = v }
        }
        read(.version, &version); read(.frameRate, &frameRate); read(.preset, &preset)
        read(.renderScale, &renderScale); read(.msaa, &msaa); read(.shadowMap, &shadowMap)
        read(.reflections, &reflections); read(.crowd, &crowd); read(.traffic, &traffic)
        read(.frameLatency, &frameLatency); read(.adaptToThermal, &adaptToThermal)
        read(.followLowPowerMode, &followLowPowerMode); read(.touchSensitivity, &touchSensitivity)
        read(.controlsSide, &controlsSide); read(.controlSize, &controlSize); read(.invertY, &invertY)
        read(.hapticsEnabled, &hapticsEnabled)
        read(.masterVolume, &masterVolume); read(.muted, &muted); read(.hudVisible, &hudVisible)
        read(.resumeLastSession, &resumeLastSession); read(.extraRenderOptions, &extraRenderOptions)
    }

    static let renderScaleRange: ClosedRange<Float> = 0.5...1.0
    static let touchSensitivityRange: ClosedRange<Float> = 0.5...2.0
    static let frameLatencyRange: ClosedRange<Int32> = 1...2

    /// 첫 실행 기본값: Renderer::recommended_settings(physical_memory)와 같은 기준(≥6GB 고급, ≥4GB 중급).
    static func recommended(physicalMemory: UInt64, nativePixels: Double) -> SeoulSettings {
        var s = SeoulSettings()
        let gb: UInt64 = 1 << 30
        let preset: SeoulQualityPreset = physicalMemory >= 6 * gb ? .high : physicalMemory >= 4 * gb ? .medium : .low
        s.apply(preset: preset, nativePixels: nativePixels)
        return s
    }

    /// 저장본이 손상되었거나 범위를 벗어나도 엔진에 엉뚱한 값이 가지 않게 한다.
    mutating func clamp() {
        version = Self.currentVersion
        renderScale = renderScale.clamped(to: Self.renderScaleRange)
        touchSensitivity = touchSensitivity.clamped(to: Self.touchSensitivityRange)
        frameLatency = min(max(frameLatency, Self.frameLatencyRange.lowerBound), Self.frameLatencyRange.upperBound)
        masterVolume = masterVolume.clamped(to: 0...1)
    }

    /// 프리셋을 고르면 개별 렌더 값도 그 프리셋으로 맞춘다.
    mutating func apply(preset p: SeoulQualityPreset, nativePixels: Double) {
        preset = p
        guard let values = SeoulRenderPresetValues(preset: p, nativePixels: nativePixels) else { return }
        renderScale = values.renderScale
        msaa = values.msaa
        shadowMap = values.shadowMap
        reflections = values.reflections
    }
}

/// 렌더 담당 확정값: 고급 0.85(≥3MP 0.75)/4x/2048/on, 중급 0.7/4x/1024/on, 저급 0.6/1x/1024/off.
struct SeoulRenderPresetValues: Equatable {
    var renderScale: Float
    var msaa: SeoulMSAA
    var shadowMap: SeoulShadowMap
    var reflections: Bool

    static let largeDisplayPixels: Double = 3_000_000

    init?(preset: SeoulQualityPreset, nativePixels: Double) {
        switch preset {
        case .high:
            self.init(renderScale: nativePixels >= Self.largeDisplayPixels ? 0.75 : 0.85,
                      msaa: .x4, shadowMap: .high, reflections: true)
        case .medium:
            self.init(renderScale: 0.7, msaa: .x4, shadowMap: .medium, reflections: true)
        case .low:
            self.init(renderScale: 0.6, msaa: .off, shadowMap: .medium, reflections: false)
        case .custom:
            return nil
        }
    }

    init(renderScale: Float, msaa: SeoulMSAA, shadowMap: SeoulShadowMap, reflections: Bool) {
        self.renderScale = renderScale
        self.msaa = msaa
        self.shadowMap = shadowMap
        self.reflections = reflections
    }
}

// MARK: - 실제로 적용되는 값

/// 설정·기기·발열·저전력을 합쳐 이번에 엔진과 화면에 넘길 값.
public struct SeoulEffectiveRender: Equatable, Sendable {
    public var renderScale: Float
    public var msaa: SeoulMSAA
    public var shadowMap: SeoulShadowMap
    public var reflections: Bool
    public var crowd: Bool
    public var traffic: Bool
    /// Swift가 의미를 모르는 엔진 옵션은 사용자가 고른 값 그대로 넘긴다.
    public var extraRenderOptions: [String: Int32]
    public var frameLatency: Int32
    /// CADisplayLink.preferredFrameRateRange에 넣을 값.
    public var minimumFPS: Float
    public var maximumFPS: Float
    public var preferredFPS: Float
    /// 사용자가 고른 값보다 낮춘 이유(없으면 nil).
    public var limitReason: String?

    /// 옵션 id의 실제값(msaa 1|4, shadow 0|1024|2048, frame_latency 1|2, toggle 0/1). 정한 적 없으면 nil.
    public func value(for id: String) -> Int32? {
        switch SeoulRenderOptionID(rawValue: id) {
        case .msaa: return msaa.rawValue
        case .shadow: return shadowMap.rawValue
        case .frameLatency: return frameLatency
        case .reflections: return reflections ? 1 : 0
        case .crowd: return crowd ? 1 : 0
        case .traffic: return traffic ? 1 : 0
        case nil: return extraRenderOptions[id]
        }
    }
}

// MARK: - 엔진 브리지

public struct SeoulBridgeCapabilities: OptionSet, Sendable {
    public let rawValue: UInt32
    public init(rawValue: UInt32) { self.rawValue = rawValue }
    public static let audio = SeoulBridgeCapabilities(rawValue: 1 << 0)
    public static let hud = SeoulBridgeCapabilities(rawValue: 1 << 1)
    public static let renderOptions = SeoulBridgeCapabilities(rawValue: 1 << 2)
    public static let session = SeoulBridgeCapabilities(rawValue: 1 << 3)
    /// 음량 값까지 반영한다(없으면 음소거만).
    public static let audioVolume = SeoulBridgeCapabilities(rawValue: 1 << 4)
}

/// Swift가 프리셋·발열 하향에 쓰는, 의미를 아는 렌더 옵션 id. 표시 순서·제목·선택지는 엔진 JSON을 따른다.
public enum SeoulRenderOptionID: String, CaseIterable, Sendable {
    case msaa, shadow, reflections, crowd, traffic, frameLatency = "frame_latency"
}

/// seoul_metal_render_options_json 한 항목. 엔진이 실제로 적용하는 옵션만 온다.
public struct SeoulRenderOption: Equatable, Sendable {
    public enum Kind: Equatable, Sendable { case toggle, choice }
    public var id: String
    public var title: String
    public var kind: Kind
    /// choice의 표시 이름(엔진 순서 그대로).
    public var choices: [String]
    /// choice의 실제값(choices와 같은 순서). toggle은 [0, 1].
    public var values: [Int32]
    /// 엔진의 현재 실제값.
    public var current: Int32

    public init(id: String, title: String, kind: Kind, choices: [String], values: [Int32], current: Int32) {
        self.id = id; self.title = title; self.kind = kind
        self.choices = choices; self.values = values; self.current = current
    }

    /// 실제값 → 엔진에 보낼 인덱스(toggle은 0/1). 목록에 없으면 가장 가까운 값.
    public func index(of value: Int32) -> Int32 {
        if kind == .toggle { return value != 0 ? 1 : 0 }
        if let i = values.firstIndex(of: value) { return Int32(i) }
        let nearest = values.indices.min { abs(Int(values[$0]) - Int(value)) < abs(Int(values[$1]) - Int(value)) }
        return Int32(nearest ?? 0)
    }

    /// 실제값의 표시 이름.
    public func label(for value: Int32) -> String {
        if kind == .toggle { return value != 0 ? "켬" : "끔" }
        let i = Int(index(of: value))
        return choices.indices.contains(i) ? choices[i] : "\(value)"
    }

    /// JSON 항목 하나를 읽는다. choice에 values가 없거나 개수가 맞지 않으면 nil(추측해서 보내지 않는다).
    public init?(json item: [String: Any]) {
        guard let id = item["id"] as? String, !id.isEmpty else { return nil }
        let title = (item["title"] as? String) ?? id
        let raw = (item["value"] as? NSNumber)?.int32Value ?? 0
        switch item["kind"] as? String {
        case "toggle":
            self.init(id: id, title: title, kind: .toggle, choices: [], values: [0, 1], current: raw != 0 ? 1 : 0)
        case "choice":
            guard let choices = item["choices"] as? [String],
                  let values = (item["values"] as? [NSNumber])?.map(\.int32Value),
                  !choices.isEmpty, choices.count == values.count else { return nil }
            let current = values.indices.contains(Int(raw)) ? values[Int(raw)] : values[0]
            self.init(id: id, title: title, kind: .choice, choices: choices, values: values, current: current)
        default:
            return nil
        }
    }
}

/// seoul_metal_* C ABI를 감싼 어댑터가 따른다. 설정 화면은 `capabilities`에 없는 항목을 숨긴다.
@MainActor
public protocol SeoulSettingsBridge: AnyObject {
    var capabilities: SeoulBridgeCapabilities { get }
    /// 엔진이 실제로 적용하는 렌더 옵션(JSON 순서 그대로, capabilities에 .renderOptions가 있을 때).
    var renderOptions: [SeoulRenderOption] { get }
    /// 각 옵션의 실제값은 render.value(for: id)로 얻어 인덱스로 바꿔 보낸다.
    /// renderScale은 엔진이 곱하지 않는다. 바뀌면 SeoulSettingsStore가 .seoulSettingsDidChange를 보내므로
    /// 렌더 뷰가 renderTarget(...)으로 다시 resize한다.
    func applyRender(_ render: SeoulEffectiveRender)
    func setAudio(masterVolume: Float, muted: Bool)
    func setHUDVisible(_ visible: Bool)
    /// 엔진의 실제 음소거·HUD 상태(seoul_metal_state_json의 muted, hud). 모르면 nil.
    /// M·H 키로도 바뀌므로 설정 화면은 이 값을 기준으로 표시한다.
    func engineToggles() -> (muted: Bool?, hudVisible: Bool?)
    /// 현재 운행 상태를 직렬화한다. 운행 중이 아니면 nil.
    func snapshotSession() -> Data?
    /// 성공하면 true. 형식이 맞지 않으면 false를 돌려주고 상태를 바꾸지 않는다.
    func restoreSession(_ data: Data) -> Bool
}

public extension Notification.Name {
    /// 설정이나 실제 적용값이 바뀌었다. object는 SeoulSettingsStore.
    static let seoulSettingsDidChange = Notification.Name("SeoulSettingsDidChange")
}

// MARK: - 저장소

@MainActor
public final class SeoulSettingsStore {
    public static let shared = SeoulSettingsStore()

    public private(set) var settings: SeoulSettings
    public private(set) var effective: SeoulEffectiveRender
    public weak var bridge: SeoulSettingsBridge? {
        didSet { pushAll() }
    }

    private let defaults: UserDefaults
    private let key = "SeoulMetal.settings.v1"
    private let sessionURL: URL?
    private var observers: [NSObjectProtocol] = []
    /// 마지막으로 그린 화면의 최대 재생률과 물리 픽셀 수.
    private var screenMaximumFPS: Int = 60
    private var nativePixels: Double = 0

    public init(defaults: UserDefaults = .standard, sessionDirectory: URL? = nil) {
        self.defaults = defaults
        let dir = sessionDirectory ?? FileManager.default
            .urls(for: .applicationSupportDirectory, in: .userDomainMask).first?
            .appendingPathComponent("SeoulMetal", isDirectory: true)
        sessionURL = dir?.appendingPathComponent("session.bin")

        let screen = UIScreen.main
        nativePixels = Double(screen.nativeBounds.width * screen.nativeBounds.height)
        screenMaximumFPS = screen.maximumFramesPerSecond
        var loaded = SeoulSettings.recommended(physicalMemory: ProcessInfo.processInfo.physicalMemory,
                                               nativePixels: nativePixels)
        if let data = defaults.data(forKey: key),
           let decoded = try? JSONDecoder().decode(SeoulSettings.self, from: data) {
            loaded = decoded
        }
        loaded.clamp()
        settings = loaded
        effective = SeoulEffectiveRender(renderScale: loaded.renderScale, msaa: loaded.msaa,
                                         shadowMap: loaded.shadowMap, reflections: loaded.reflections,
                                         crowd: loaded.crowd, traffic: loaded.traffic,
                                         extraRenderOptions: loaded.extraRenderOptions, frameLatency: loaded.frameLatency, minimumFPS: 30,
                                         maximumFPS: 60, preferredFPS: 60, limitReason: nil)
        effective = resolve()

        let center = NotificationCenter.default
        let names: [Notification.Name] = [
            ProcessInfo.thermalStateDidChangeNotification,
            .NSProcessInfoPowerStateDidChange,
        ]
        for name in names {
            observers.append(center.addObserver(forName: name, object: nil, queue: .main) { [weak self] _ in
                MainActor.assumeIsolated { self?.environmentChanged() }
            })
        }
    }

    // MARK: 기기 정보

    /// 120Hz를 실제로 쓸 수 있는지. iPhone은 Info.plist의 CADisableMinimumFrameDurationOnPhone이 있어야 한다.
    public var supports120: Bool {
        guard screenMaximumFPS >= 120 else { return false }
        if UIDevice.current.userInterfaceIdiom == .phone {
            return Bundle.main.object(forInfoDictionaryKey: "CADisableMinimumFrameDurationOnPhone") as? Bool == true
        }
        return true
    }

    /// 시스템 저전력 모드(읽기 전용, iPhone·iPad 설정에서 바뀐다).
    public var systemLowPowerMode: Bool { ProcessInfo.processInfo.isLowPowerModeEnabled }

    /// 기기 온도 때문에 지금 화질을 낮추고 있는지.
    public var isThermallyLimited: Bool {
        settings.adaptToThermal && ProcessInfo.processInfo.thermalState.rawValue >= ProcessInfo.ThermalState.fair.rawValue
    }

    /// 시스템 열 상태의 한국어 표시(읽기 전용).
    public var thermalDescription: String {
        switch ProcessInfo.processInfo.thermalState {
        case .nominal: return "정상"
        case .fair: return "약간 높음"
        case .serious: return "높음"
        case .critical: return "매우 높음"
        @unknown default: return "알 수 없음"
        }
    }

    public var availableFrameRates: [SeoulFrameRate] {
        SeoulFrameRate.allCases.filter { $0 != .fps120 || supports120 }
    }

    /// 렌더 화면이 놓인 스크린을 알려 준다(창 이동·외부 화면 연결 때 다시 부른다).
    public func updateScreen(_ screen: UIScreen) {
        let fps = screen.maximumFramesPerSecond
        let pixels = Double(screen.nativeBounds.width * screen.nativeBounds.height)
        guard fps != screenMaximumFPS || pixels != nativePixels else { return }
        screenMaximumFPS = fps
        nativePixels = pixels
        if settings.preset != .custom {
            settings.apply(preset: settings.preset, nativePixels: nativePixels)
        }
        if settings.frameRate == .fps120 && !supports120 {
            settings.frameRate = .automatic
        }
        commit(save: true)
    }

    // MARK: 렌더 루프 헬퍼

    public func applyFrameRate(to link: CADisplayLink) {
        link.preferredFrameRateRange = CAFrameRateRange(minimum: effective.minimumFPS,
                                                        maximum: effective.maximumFPS,
                                                        preferred: effective.preferredFPS)
    }

    /// 엔진 resize(width, height, scale_factor)에 넘길 값. contentsScale은 CAMetalLayer.contentsScale.
    /// scale_factor도 같은 배율로 줄여 HUD 글자 배치 비율을 유지한다.
    public func renderTarget(bounds: CGSize, contentsScale: CGFloat) -> (width: UInt32, height: UInt32, scaleFactor: Double) {
        let s = Double(contentsScale) * Double(effective.renderScale)
        let w = UInt32(max(1, (Double(bounds.width) * s).rounded()))
        let h = UInt32(max(1, (Double(bounds.height) * s).rounded()))
        return (w, h, s)
    }

    // MARK: 변경

    public func update(_ change: (inout SeoulSettings) -> Void) {
        var next = settings
        change(&next)
        next.clamp()
        guard next != settings else { return }
        settings = next
        commit(save: true)
    }

    public func selectPreset(_ preset: SeoulQualityPreset) {
        update { $0.apply(preset: preset, nativePixels: nativePixels) }
    }

    /// 개별 렌더 값을 바꾸면 사용자 지정으로 넘어간다.
    public func updateRender(_ change: (inout SeoulSettings) -> Void) {
        update {
            change(&$0)
            if let values = SeoulRenderPresetValues(preset: $0.preset, nativePixels: nativePixels),
               values != SeoulRenderPresetValues(renderScale: $0.renderScale, msaa: $0.msaa,
                                                 shadowMap: $0.shadowMap, reflections: $0.reflections) {
                $0.preset = .custom
            }
        }
    }

    /// 엔진의 실제 음소거·HUD 상태를 설정에 맞춘다(엔진에 다시 보내지 않는다).
    /// 설정 화면이 열릴 때 스스로 부르고, UI는 M·H 키 처리 뒤에 불러도 된다.
    public func refreshFromEngine() {
        guard let bridge else { return }
        let t = bridge.engineToggles()
        syncEngineToggles(muted: bridge.capabilities.contains(.audio) ? t.muted : nil,
                          hudVisible: bridge.capabilities.contains(.hud) ? t.hudVisible : nil)
    }

    /// UI가 이미 4Hz로 읽는 state_json 사전을 그대로 넘길 수 있다(JSON을 두 번 읽지 않게).
    public func applyEngineState(_ state: [String: Any]) {
        guard let bridge else { return }
        syncEngineToggles(muted: bridge.capabilities.contains(.audio) ? state["muted"] as? Bool : nil,
                          hudVisible: bridge.capabilities.contains(.hud) ? state["hud"] as? Bool : nil)
    }

    private func syncEngineToggles(muted: Bool?, hudVisible: Bool?) {
        var next = settings
        if let muted { next.muted = muted }
        if let hudVisible { next.hudVisible = hudVisible }
        guard next != settings else { return }
        settings = next
        if let data = try? JSONEncoder().encode(settings) { defaults.set(data, forKey: key) }
        NotificationCenter.default.post(name: .seoulSettingsDidChange, object: self)
    }

    /// 엔진 렌더 옵션 목록(지원하지 않으면 빈 배열).
    public var renderOptions: [SeoulRenderOption] {
        guard let bridge, bridge.capabilities.contains(.renderOptions) else { return [] }
        return bridge.renderOptions
    }

    /// 프리셋은 msaa·shadow·reflections를 엔진이 모두 받을 때만 의미가 있다.
    public var supportsPresets: Bool {
        let ids = Set(renderOptions.map(\.id))
        return ids.isSuperset(of: [SeoulRenderOptionID.msaa, .shadow, .reflections].map(\.rawValue))
    }

    /// 사용자가 고른 실제값(발열 하향 전).
    public func chosenRenderValue(_ option: SeoulRenderOption) -> Int32 {
        let s = settings
        switch SeoulRenderOptionID(rawValue: option.id) {
        case .msaa: return s.msaa.rawValue
        case .shadow: return s.shadowMap.rawValue
        case .frameLatency: return s.frameLatency
        case .reflections: return s.reflections ? 1 : 0
        case .crowd: return s.crowd ? 1 : 0
        case .traffic: return s.traffic ? 1 : 0
        case nil: return s.extraRenderOptions[option.id] ?? option.current
        }
    }

    public func setRenderValue(_ option: SeoulRenderOption, _ value: Int32) {
        switch SeoulRenderOptionID(rawValue: option.id) {
        case .msaa: if let m = SeoulMSAA(rawValue: value) { updateRender { $0.msaa = m } }
        case .shadow: if let m = SeoulShadowMap(rawValue: value) { updateRender { $0.shadowMap = m } }
        case .reflections: updateRender { $0.reflections = value != 0 }
        case .frameLatency: update { $0.frameLatency = value }
        case .crowd: update { $0.crowd = value != 0 }
        case .traffic: update { $0.traffic = value != 0 }
        case nil: update { $0.extraRenderOptions[option.id] = value }
        }
    }

    public func resetToDefaults() {
        settings = SeoulSettings.recommended(physicalMemory: ProcessInfo.processInfo.physicalMemory,
                                             nativePixels: nativePixels)
        commit(save: true)
    }

    // MARK: 세션 저장·복원

    /// 앱이 백그라운드로 갈 때 부른다. 저장했으면 true.
    @discardableResult
    public func saveSession() -> Bool {
        guard let bridge, bridge.capabilities.contains(.session), let url = sessionURL else { return false }
        guard let data = bridge.snapshotSession() else {
            try? FileManager.default.removeItem(at: url)
            return false
        }
        do {
            try FileManager.default.createDirectory(at: url.deletingLastPathComponent(),
                                                    withIntermediateDirectories: true)
            try data.write(to: url, options: [.atomic, .completeFileProtectionUntilFirstUserAuthentication])
            return true
        } catch {
            return false
        }
    }

    /// 시작할 때 부른다. 설정이 꺼져 있거나 저장본이 없거나 복원에 실패하면 false.
    @discardableResult
    public func restoreSessionIfEnabled() -> Bool {
        guard settings.resumeLastSession, let bridge, bridge.capabilities.contains(.session),
              let url = sessionURL, let data = try? Data(contentsOf: url) else { return false }
        if bridge.restoreSession(data) { return true }
        try? FileManager.default.removeItem(at: url) // 형식이 바뀐 저장본은 버린다
        return false
    }

    public var hasSavedSession: Bool {
        guard let url = sessionURL else { return false }
        return FileManager.default.fileExists(atPath: url.path)
    }

    public func discardSavedSession() {
        if let url = sessionURL { try? FileManager.default.removeItem(at: url) }
        NotificationCenter.default.post(name: .seoulSettingsDidChange, object: self)
    }

    // MARK: 내부

    /// 발열·저전력 변화 알림. 실제 적용값과 원인이 바뀐 경우에만 VoiceOver로 알린다.
    private func environmentChanged() {
        let before = effective
        commit(save: false)
        guard UIAccessibility.isVoiceOverRunning,
              let message = Self.limitAnnouncement(from: before, to: effective) else { return }
        UIAccessibility.post(notification: .announcement, argument: message)
    }

    /// 제한 상태 변화의 안내 문구. 원인이 그대로면 nil.
    static func limitAnnouncement(from old: SeoulEffectiveRender, to new: SeoulEffectiveRender) -> String? {
        guard old.limitReason != new.limitReason else { return nil }
        switch (old.limitReason, new.limitReason) {
        case (_, let reason?):
            return "\(reason) 때문에 화질을 낮췄습니다."
        case (let reason?, nil):
            return "\(reason) 상태가 끝나 화질 제한을 해제했습니다."
        case (nil, nil):
            return nil
        }
    }

    private func commit(save: Bool) {
        if save, let data = try? JSONEncoder().encode(settings) {
            defaults.set(data, forKey: key)
        }
        let next = resolve()
        let renderChanged = next != effective
        effective = next
        if renderChanged { bridge?.applyRender(next) }
        pushAudioAndHUD()
        NotificationCenter.default.post(name: .seoulSettingsDidChange, object: self)
    }

    private func pushAll() {
        bridge?.applyRender(effective)
        pushAudioAndHUD()
    }

    private func pushAudioAndHUD() {
        guard let bridge else { return }
        if bridge.capabilities.contains(.audio) {
            bridge.setAudio(masterVolume: settings.masterVolume, muted: settings.muted)
        }
        if bridge.capabilities.contains(.hud) {
            bridge.setHUDVisible(settings.hudVisible)
        }
    }

    /// 설정을 기기 상태에 맞춰 실제 값으로 푼다.
    func resolve() -> SeoulEffectiveRender {
        let info = ProcessInfo.processInfo
        return resolve(thermal: info.thermalState, lowPower: info.isLowPowerModeEnabled)
    }

    /// 시험을 위해 기기 상태를 받는다. 하향 단계는 실제 값(해상도·MSAA·그림자·반사·재생률)을
    /// 바꿨을 때만 원인으로 기록한다(이미 낮은 값이면 원인도 공지도 없다).
    func resolve(thermal: ProcessInfo.ThermalState, lowPower: Bool) -> SeoulEffectiveRender {
        let s = settings
        let maxFPS = supports120 ? 120 : min(screenMaximumFPS, 60)
        let chosenFPS = s.frameRate.fps.map { min($0, maxFPS) } ?? maxFPS

        struct Stage: Equatable {
            var scale: Float
            var msaa: SeoulMSAA
            var shadow: SeoulShadowMap
            var reflections: Bool
            var cap: Int
        }
        var v = Stage(scale: s.renderScale, msaa: s.msaa, shadow: s.shadowMap, reflections: s.reflections, cap: maxFPS)
        var reasons: [String] = []
        /// 실제로 화면에 영향을 주는 값으로 비교한다(재생률은 사용자가 고른 값과 상한 중 작은 쪽).
        func visible(_ x: Stage) -> Stage {
            var y = x
            y.scale = x.scale.clamped(to: SeoulSettings.renderScaleRange)
            y.cap = min(chosenFPS, x.cap)
            return y
        }
        func stage(_ reason: String, _ apply: (inout Stage) -> Void) {
            let before = visible(v)
            apply(&v)
            if visible(v) != before { reasons.append(reason) }
        }

        if s.followLowPowerMode && lowPower,
           let low = SeoulRenderPresetValues(preset: .low, nativePixels: nativePixels) {
            stage("저전력 모드") {
                $0.scale = min($0.scale, low.renderScale)
                if $0.msaa.rawValue > low.msaa.rawValue { $0.msaa = low.msaa }
                if $0.shadow.rawValue > low.shadowMap.rawValue { $0.shadow = low.shadowMap }
                $0.reflections = $0.reflections && low.reflections
                $0.cap = min($0.cap, 30)
            }
        }
        if s.adaptToThermal {
            // 렌더 담당 권장 순서: shadow 2048→1024 → reflections off → msaa 4→1 → shadow 0.
            switch thermal {
            case .fair:
                stage("기기 온도 상승") { if $0.shadow == .high { $0.shadow = .medium } }
            case .serious:
                stage("기기 온도 높음") {
                    $0.scale *= 0.85
                    $0.cap = min($0.cap, 60)
                    if $0.shadow == .high { $0.shadow = .medium }
                    $0.reflections = false
                }
            case .critical:
                stage("기기 온도 매우 높음") {
                    $0.scale *= 0.7
                    $0.cap = min($0.cap, 30)
                    $0.reflections = false
                    $0.msaa = .off
                    $0.shadow = .off
                }
            default:
                break
            }
        }
        let scale = v.scale.clamped(to: SeoulSettings.renderScaleRange)

        let minimum: Float
        let preferred: Float
        let maximum: Float
        if let fixed = s.frameRate.fps {
            let f = Float(min(fixed, v.cap))
            (minimum, preferred, maximum) = (f, f, f)
        } else {
            // 자동: 기기 최대치를 바라되 시스템이 30까지 내릴 수 있게 둔다.
            (minimum, preferred, maximum) = (min(30, Float(v.cap)), Float(v.cap), Float(v.cap))
        }
        return SeoulEffectiveRender(renderScale: scale, msaa: v.msaa, shadowMap: v.shadow,
                                    reflections: v.reflections, crowd: s.crowd, traffic: s.traffic,
                                    extraRenderOptions: s.extraRenderOptions, frameLatency: s.frameLatency,
                                    minimumFPS: minimum, maximumFPS: maximum, preferredFPS: preferred,
                                    limitReason: reasons.isEmpty ? nil : reasons.joined(separator: ", "))
    }
}

// MARK: - 햅틱

/// 운전 UI는 이것만 부른다. 설정에서 끄거나 기기가 지원하지 않으면 아무 일도 하지 않는다.
@MainActor
public final class SeoulHaptics {
    public static let shared = SeoulHaptics()
    private let notchGenerator = UISelectionFeedbackGenerator()
    private let impactGenerator = UIImpactFeedbackGenerator(style: .medium)
    private let notificationGenerator = UINotificationFeedbackGenerator()
    private let store: SeoulSettingsStore

    public init(store: SeoulSettingsStore? = nil) { self.store = store ?? .shared }

    /// 이 기기에 진동 장치가 있는지(대부분의 iPad와 시뮬레이터는 없음). 없으면 설정 행도 숨긴다.
    public static let isSupported: Bool = CHHapticEngine.capabilitiesForHardware().supportsHaptics

    private var enabled: Bool { Self.isSupported && store.settings.hapticsEnabled }

    /// 조작 전에 불러 지연을 줄인다.
    public func prepare() {
        guard enabled else { return }
        notchGenerator.prepare()
        impactGenerator.prepare()
    }

    /// 마스콘 한 단 이동.
    public func notch() {
        guard enabled else { return }
        notchGenerator.selectionChanged()
    }

    /// 출입문 개폐·정차 위치 맞춤.
    public func doorChime() {
        guard enabled else { return }
        impactGenerator.impactOccurred()
    }

    /// 비상제동·ATS 경고.
    public func warning() {
        guard enabled else { return }
        notificationGenerator.notificationOccurred(.warning)
    }
}

// MARK: - 설정 화면

/// UI 시험 계약(SeoulMetalUITests/AXID.swift의 AXID.Settings)과 같은 문자열.
/// 식별자는 셀이 아니라 실제 조작 요소(스위치·슬라이더·분할 버튼)에 붙는다.
public enum SeoulSettingsAXID {
    public static let root = "seoul.settings"
    /// 내비게이션 바의 닫기 버튼(부모·테스트 최종본 AXID.Settings.done).
    public static let done = "seoul.settings.done"
    public static let quality = "seoul.settings.quality"
    public static let frameRate = "seoul.settings.frameRate"
    public static let renderScale = "seoul.settings.renderScale"
    public static let haptics = "seoul.settings.haptics"
    public static let handedness = "seoul.settings.handedness"
    public static let controlSize = "seoul.settings.controlSize"
    public static let lookSensitivity = "seoul.settings.lookSensitivity"
    public static let invertY = "seoul.settings.invertY"
    public static let mute = "seoul.settings.mute"
    /// 앱 설정 "저전력 모드일 때 화질 낮추기"(실제로 동작하는 스위치).
    public static let lowPower = "seoul.settings.lowPower"
    // 아래는 계약 밖의 추가 항목.
    public static let thermal = "seoul.settings.thermal"
    /// 시스템 저전력 모드·기기 온도(읽기 전용 표시).
    public static let powerStatus = "seoul.settings.powerStatus"
    public static let status = "seoul.settings.status"
    public static let volume = "seoul.settings.volume"
    public static let hud = "seoul.settings.hud"
    public static let resume = "seoul.settings.resume"
    public static let discardSession = "seoul.settings.discardSession"
    public static let reset = "seoul.settings.reset"
    public static func option(_ id: String) -> String { "seoul.settings.option.\(id)" }
    public static func choice(_ index: Int) -> String { "seoul.settings.choice.\(index)" }
}

@MainActor
public final class SeoulSettingsViewController: UITableViewController {
    private let store: SeoulSettingsStore
    private var observer: NSObjectProtocol?

    private enum Row: Hashable {
        case frameRate, preset, renderScale, renderOption(String), effectiveStatus
        case thermal, lowPower, powerStatus
        case touchSensitivity, invertY, controlsSide, controlSize, haptics
        case volume, mute
        case hud
        case resume, discardSession
        case reset

        var axid: String {
            switch self {
            case .frameRate: return SeoulSettingsAXID.frameRate
            case .preset: return SeoulSettingsAXID.quality
            case .renderScale: return SeoulSettingsAXID.renderScale
            case .renderOption(let id): return SeoulSettingsAXID.option(id)
            case .effectiveStatus: return SeoulSettingsAXID.status
            case .thermal: return SeoulSettingsAXID.thermal
            case .lowPower: return SeoulSettingsAXID.lowPower
            case .powerStatus: return SeoulSettingsAXID.powerStatus
            case .touchSensitivity: return SeoulSettingsAXID.lookSensitivity
            case .invertY: return SeoulSettingsAXID.invertY
            case .controlsSide: return SeoulSettingsAXID.handedness
            case .controlSize: return SeoulSettingsAXID.controlSize
            case .haptics: return SeoulSettingsAXID.haptics
            case .volume: return SeoulSettingsAXID.volume
            case .mute: return SeoulSettingsAXID.mute
            case .hud: return SeoulSettingsAXID.hud
            case .resume: return SeoulSettingsAXID.resume
            case .discardSession: return SeoulSettingsAXID.discardSession
            case .reset: return SeoulSettingsAXID.reset
            }
        }
    }

    private struct Section: Equatable {
        var title: String
        var footer: String?
        var rows: [Row]
    }

    private var sections: [Section] = []
    /// 분할 버튼으로 보여 줄 최대 선택지 수. 넘으면 목록 화면으로 연다.
    private static let maxSegments = 4

    public init(store: SeoulSettingsStore? = nil) {
        self.store = store ?? .shared
        super.init(style: .insetGrouped)
        title = "설정"
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { fatalError("init(coder:) is not supported") }

    /// iPhone은 시트, iPad는 폼 시트로 띄울 수 있게 감싸 준다.
    public static func makeNavigation(store: SeoulSettingsStore? = nil) -> UINavigationController {
        let nav = UINavigationController(rootViewController: SeoulSettingsViewController(store: store))
        nav.modalPresentationStyle = UIDevice.current.userInterfaceIdiom == .pad ? .formSheet : .pageSheet
        if let sheet = nav.sheetPresentationController {
            // With accessibility text sizes a half-height sheet shows only a
            // row or two (and a downward scroll collapses it there): large only.
            let largeText = UIApplication.shared.preferredContentSizeCategory.isAccessibilityCategory
            sheet.detents = largeText ? [.large()] : [.medium(), .large()]
            sheet.prefersGrabberVisible = true
            sheet.prefersScrollingExpandsWhenScrolledToEdge = true
        }
        return nav
    }

    public override func viewDidLoad() {
        super.viewDidLoad()
        tableView.register(UITableViewCell.self, forCellReuseIdentifier: "cell")
        tableView.register(SliderCell.self, forCellReuseIdentifier: SliderCell.id)
        tableView.register(ToggleCell.self, forCellReuseIdentifier: ToggleCell.id)
        tableView.register(SegmentCell.self, forCellReuseIdentifier: SegmentCell.id)
        // 안전 영역(노치·홈 인디케이터·iPad 멀티태스킹 여백)은 표가 알아서 피한다.
        tableView.contentInsetAdjustmentBehavior = .automatic
        tableView.cellLayoutMarginsFollowReadableWidth = true
        tableView.estimatedRowHeight = 56
        tableView.rowHeight = UITableView.automaticDimension
        tableView.accessibilityIdentifier = SeoulSettingsAXID.root
        let close = UIBarButtonItem(systemItem: .close, primaryAction: UIAction { [weak self] _ in
            self?.dismiss(animated: true)
        })
        close.accessibilityIdentifier = SeoulSettingsAXID.done
        close.accessibilityLabel = "설정 닫기"
        navigationItem.rightBarButtonItem = close
        observer = NotificationCenter.default.addObserver(forName: .seoulSettingsDidChange, object: store,
                                                          queue: .main) { [weak self] _ in
            MainActor.assumeIsolated { self?.refresh() }
        }
        registerForTraitChanges([UITraitPreferredContentSizeCategory.self]) { (self: Self, _) in
            self.tableView.reloadData() // 분할 버튼 글꼴·배치를 큰 글씨에 맞춘다
        }
        sections = makeSections()
    }

    public override func viewWillAppear(_ animated: Bool) {
        super.viewWillAppear(animated)
        if let screen = view.window?.windowScene?.screen { store.updateScreen(screen) }
        store.refreshFromEngine()
        refresh()
    }

    public override func viewDidAppear(_ animated: Bool) {
        super.viewDidAppear(animated)
        if let screen = view.window?.windowScene?.screen { store.updateScreen(screen) }
        // Back from a choice list: keep the row just changed fully on screen
        // (with the largest text a row can be taller than what was left visible).
        if let row = returnRow {
            returnRow = nil
            for (s, section) in sections.enumerated() {
                if let r = section.rows.firstIndex(of: row) {
                    // Settle self-sizing heights first: with estimated heights
                    // the row may look visible while it is not.
                    tableView.layoutIfNeeded()
                    let path = IndexPath(row: r, section: s)
                    let rowRect = tableView.rectForRow(at: path)
                    let visible = tableView.bounds.inset(by: tableView.adjustedContentInset)
                    // Centre it unless it already sits well inside (not at an
                    // edge under the bar), so the whole row is easy to reach.
                    if !visible.insetBy(dx: 0, dy: 8).contains(rowRect) {
                        tableView.scrollToRow(at: path, at: rowRect.height < visible.height ? .middle : .top, animated: false)
                        tableView.layoutIfNeeded()
                    }
                    break
                }
            }
        }
    }

    /// Row whose choice list is open; scrolled back into view on return.
    private var returnRow: Row?

    isolated deinit {
        if let observer { NotificationCenter.default.removeObserver(observer) }
    }

    private func makeSections() -> [Section] {
        let caps = store.bridge?.capabilities ?? []
        var list: [Section] = []
        var display: [Row] = [.frameRate]
        if store.supportsPresets { display.append(.preset) }
        // 해상도는 Swift가 resize 크기로 직접 줄이므로 엔진 지원과 무관하게 동작한다.
        display.append(.renderScale)
        display += store.renderOptions.map { .renderOption($0.id) }
        display.append(.effectiveStatus)
        list.append(Section(title: "화면", footer: "자동은 기기 최대 재생률을 쓰되 부하가 크면 시스템이 낮춥니다.", rows: display))
        list.append(Section(title: "발열·배터리",
                            footer: "기기가 뜨거워지거나 시스템 저전력 모드가 켜지면 해상도·재생률·그림자를 일시적으로 낮춥니다. 시스템 상태는 iPhone·iPad 설정에서 바꿉니다.",
                            rows: [.powerStatus, .thermal, .lowPower]))
        list.append(Section(title: "조작", footer: nil,
                            rows: [.controlsSide, .controlSize, .touchSensitivity, .invertY]
                                + [.haptics]))
        if caps.contains(.audio) {
            list.append(Section(title: "소리", footer: nil,
                                rows: caps.contains(.audioVolume) ? [.mute, .volume] : [.mute]))
        }
        if caps.contains(.hud) {
            list.append(Section(title: "운전 정보 표시", footer: "속도·신호·다음 역 표시를 화면에 겹쳐 그립니다.", rows: [.hud]))
        }
        if caps.contains(.session) {
            list.append(Section(title: "이어하기", footer: "앱을 닫았다 열면 마지막 운행 위치에서 이어 갑니다.",
                                rows: store.hasSavedSession ? [.resume, .discardSession] : [.resume]))
        }
        list.append(Section(title: "", footer: nil, rows: [.reset]))
        return list
    }

    /// 행 구성이 그대로면 보이는 셀만 제자리에서 다시 채워 VoiceOver 초점과 조작 중인 컨트롤을 지킨다.
    private func refresh() {
        guard isViewLoaded else { return }
        let next = makeSections()
        if next != sections {
            sections = next
            tableView.reloadData()
        } else if let visible = tableView.indexPathsForVisibleRows, !visible.isEmpty {
            tableView.reconfigureRows(at: visible)
        }
    }

    // MARK: 표 데이터

    public override func numberOfSections(in tableView: UITableView) -> Int { sections.count }

    public override func tableView(_ tableView: UITableView, numberOfRowsInSection section: Int) -> Int {
        sections[section].rows.count
    }

    public override func tableView(_ tableView: UITableView, titleForHeaderInSection section: Int) -> String? {
        sections[section].title.isEmpty ? nil : sections[section].title
    }

    public override func tableView(_ tableView: UITableView, titleForFooterInSection section: Int) -> String? {
        sections[section].footer
    }

    public override func tableView(_ tableView: UITableView, cellForRowAt indexPath: IndexPath) -> UITableViewCell {
        let row = sections[indexPath.section].rows[indexPath.row]
        let s = store.settings
        let id = row.axid
        switch row {
        case .frameRate, .preset, .controlsSide, .controlSize:
            return choiceCell(indexPath, id: id, spec: choiceSpec(row)!)
        case .renderScale:
            return slider(indexPath, title: "해상도", id: id, value: s.renderScale, range: SeoulSettings.renderScaleRange,
                          step: 0.05, format: { "\(Int(($0 * 100).rounded()))%" }) { [weak self] v in
                self?.store.updateRender { $0.renderScale = v }
            }
        case .renderOption(let optionID):
            guard let option = option(optionID) else { return plainCell(indexPath) }
            let value = store.chosenRenderValue(option)
            switch option.kind {
            case .toggle:
                return toggle(indexPath, title: option.title, id: id, on: value != 0) { [weak self] on in
                    self?.store.setRenderValue(option, on ? 1 : 0)
                }
            case .choice:
                return choiceCell(indexPath, id: id, spec: choiceSpec(row)!)
            }
        case .effectiveStatus:
            let e = store.effective
            var detail = "\(Int(e.preferredFPS))Hz · 해상도 \(Int((e.renderScale * 100).rounded()))%"
            for option in store.renderOptions {
                if let v = e.value(for: option.id) { detail += " · \(option.title) \(option.label(for: v))" }
            }
            if let reason = e.limitReason { detail += "\n\(reason)으로 낮춤" }
            return statusCell(indexPath, title: "현재 적용", id: id, detail: detail, warning: e.limitReason != nil)
        case .powerStatus:
            let power = store.systemLowPowerMode ? "켜짐" : "꺼짐"
            return statusCell(indexPath, title: "시스템 상태", id: id,
                              detail: "저전력 모드 \(power) · 기기 온도 \(store.thermalDescription)",
                              warning: store.systemLowPowerMode || store.isThermallyLimited)
        case .thermal:
            return toggle(indexPath, title: "발열 시 화질 자동 조절", id: id, on: s.adaptToThermal) { [weak self] on in
                self?.store.update { $0.adaptToThermal = on }
            }
        case .lowPower:
            return toggle(indexPath, title: "저전력 모드일 때 화질 낮추기", id: id, on: s.followLowPowerMode,
                          detail: "저급 화질과 30Hz로 배터리를 아낍니다") { [weak self] on in
                self?.store.update { $0.followLowPowerMode = on }
            }
        case .touchSensitivity:
            return slider(indexPath, title: "시점 감도", id: id, value: s.touchSensitivity,
                          range: SeoulSettings.touchSensitivityRange, step: 0.1,
                          format: { String(format: "%.1f배", $0) }) { [weak self] v in
                self?.store.update { $0.touchSensitivity = v }
            }
        case .invertY:
            return toggle(indexPath, title: "시점 상하 반전", id: id, on: s.invertY) { [weak self] on in
                self?.store.update { $0.invertY = on }
            }
        case .haptics:
            // 진동 장치가 없는 기기(대부분의 iPad·시뮬레이터)에서는 끈 채로 비활성화하고 이유를 보인다.
            guard SeoulHaptics.isSupported else {
                return toggle(indexPath, title: "햅틱", id: id, on: false,
                              detail: "이 기기에는 진동 장치가 없어 사용할 수 없습니다", enabled: false) { _ in }
            }
            return toggle(indexPath, title: "햅틱", id: id, on: s.hapticsEnabled,
                          detail: "마스콘 한 단·출입문·경고를 진동으로 알립니다") { [weak self] on in
                self?.store.update { $0.hapticsEnabled = on }
                if on { SeoulHaptics.shared.notch() }
            }
        case .volume:
            return slider(indexPath, title: "음량", id: id, value: s.masterVolume, range: 0...1, step: 0.05,
                          format: { "\(Int(($0 * 100).rounded()))%" }) { [weak self] v in
                self?.store.update { $0.masterVolume = v }
            }
        case .mute:
            return toggle(indexPath, title: "음소거", id: id, on: s.muted) { [weak self] on in
                self?.store.update { $0.muted = on }
            }
        case .hud:
            return toggle(indexPath, title: "운전 정보 표시", id: id, on: s.hudVisible) { [weak self] on in
                self?.store.update { $0.hudVisible = on }
            }
        case .resume:
            return toggle(indexPath, title: "마지막 운행 이어하기", id: id, on: s.resumeLastSession) { [weak self] on in
                self?.store.update { $0.resumeLastSession = on }
            }
        case .discardSession:
            return actionCell(indexPath, title: "저장된 운행 지우기", id: id)
        case .reset:
            return actionCell(indexPath, title: "기본값으로 되돌리기", id: id)
        }
    }

    public override func tableView(_ tableView: UITableView, shouldHighlightRowAt indexPath: IndexPath) -> Bool {
        let row = sections[indexPath.section].rows[indexPath.row]
        switch row {
        case .discardSession, .reset: return true
        default: return choiceSpec(row).map(usesList) ?? false
        }
    }

    // MARK: 선택 항목

    /// 선택지 행 하나의 내용. 분할 버튼과 목록 화면이 같은 내용을 쓴다.
    private struct ChoiceSpec {
        var title: String
        /// 화면 글자(분할 버튼·목록의 접근성 이름도 이것).
        var labels: [String]
        /// 더 자세한 설명(이름과 다를 때만 힌트로 덧붙인다. 힌트를 꺼도 이름만으로 뜻이 통한다).
        var voices: [String]
        var selected: Int?
        var detail: String?
        var changed: (Int) -> Void
    }

    private func choiceSpec(_ row: Row) -> ChoiceSpec? {
        let s = store.settings
        switch row {
        case .frameRate:
            let rates = store.availableFrameRates
            return ChoiceSpec(title: "재생률", labels: rates.map(\.title), voices: rates.map(\.accessibilityTitle),
                              selected: rates.firstIndex(of: s.frameRate), detail: nil) { [weak self] i in
                self?.store.update { $0.frameRate = rates[i] }
            }
        case .preset:
            let presets: [SeoulQualityPreset] = [.high, .medium, .low]
            return ChoiceSpec(title: "화질", labels: presets.map(\.title), voices: presets.map(\.title),
                              selected: presets.firstIndex(of: s.preset),
                              detail: s.preset == .custom ? "사용자 지정(아래 항목을 직접 바꿈)" : nil) { [weak self] i in
                self?.store.selectPreset(presets[i])
            }
        case .controlsSide:
            let sides: [SeoulControlsSide] = [.right, .left]
            return ChoiceSpec(title: "운전 조작부 위치", labels: sides.map(\.title), voices: ["오른손 배치", "왼손 배치"],
                              selected: sides.firstIndex(of: s.controlsSide), detail: nil) { [weak self] i in
                self?.store.update { $0.controlsSide = sides[i] }
            }
        case .controlSize:
            let sizes = SeoulControlSize.allCases
            return ChoiceSpec(title: "버튼 크기", labels: sizes.map(\.title), voices: sizes.map(\.title),
                              selected: sizes.firstIndex(of: s.controlSize), detail: nil) { [weak self] i in
                self?.store.update { $0.controlSize = sizes[i] }
            }
        case .renderOption(let id):
            guard let option = option(id), option.kind == .choice else { return nil }
            return ChoiceSpec(title: option.title, labels: option.choices, voices: option.choices,
                              selected: Int(option.index(of: store.chosenRenderValue(option))), detail: nil) { [weak self] i in
                self?.store.setRenderValue(option, option.values[i])
            }
        default:
            return nil
        }
    }

    /// 선택지가 많거나, 큰 접근성 글씨에서 셋 이상이거나, 좁은 화면(iPhone SE 세로, iPad 분할 화면 1/3 등)에서
    /// 한 줄에 다 들어가지 않으면 분할 버튼 대신 목록 화면으로 고른다.
    private func usesList(_ spec: ChoiceSpec) -> Bool {
        spec.labels.count > Self.maxSegments
            || (traitCollection.preferredContentSizeCategory.isAccessibilityCategory && spec.labels.count > 2)
            || !segmentsFit(spec.labels)
    }

    /// 글자가 잘리지 않고 한 줄에 들어가는지. 아직 폭을 모르면 들어간다고 본다(배치 후 다시 판단).
    private func segmentsFit(_ labels: [String]) -> Bool {
        let width = tableView.bounds.width
        guard width > 0 else { return true }
        // insetGrouped 셀 바깥 여백 + 셀 안 여백.
        let available = width - tableView.layoutMargins.left - tableView.layoutMargins.right - 40
        let font = UIFont.preferredFont(forTextStyle: .subheadline, compatibleWith: traitCollection)
        let widest = labels.map { ($0 as NSString).size(withAttributes: [.font: font]).width }.max() ?? 0
        // UISegmentedControl은 같은 폭으로 나누므로 가장 긴 글자 기준(좌우 여백 약 24pt).
        return (widest + 24) * CGFloat(labels.count) <= available
    }

    private var laidOutWidth: CGFloat = 0

    public override func viewDidLayoutSubviews() {
        super.viewDidLayoutSubviews()
        // 회전·분할 화면·시트 높이 변경으로 폭이 바뀌면 분할 버튼/목록 선택을 다시 한다.
        let width = tableView.bounds.width
        if width != laidOutWidth {
            laidOutWidth = width
            tableView.reloadData()
        }
    }

    private func choiceCell(_ indexPath: IndexPath, id: String, spec: ChoiceSpec) -> UITableViewCell {
        if usesList(spec) {
            let value = spec.selected.map { spec.labels[$0] } ?? (spec.detail ?? "선택 안 됨")
            return valueCell(indexPath, title: spec.title, id: id, value: value)
        }
        return segments(indexPath, title: spec.title, id: id, labels: spec.labels, voices: spec.voices,
                        selected: spec.selected, detail: spec.detail, changed: spec.changed)
    }

    public override func tableView(_ tableView: UITableView, didSelectRowAt indexPath: IndexPath) {
        tableView.deselectRow(at: indexPath, animated: true)
        let row = sections[indexPath.section].rows[indexPath.row]
        if let spec = choiceSpec(row), usesList(spec) {
            let vc = ChoiceViewController(options: Array(zip(spec.labels, spec.voices)), selectedIndex: spec.selected,
                                          chosen: spec.changed)
            vc.title = spec.title
            returnRow = row
            navigationController?.pushViewController(vc, animated: true)
            return
        }
        switch row {
        case .discardSession:
            store.discardSavedSession()
            UIAccessibility.post(notification: .announcement, argument: "저장된 운행을 지웠습니다.")
        case .reset:
            confirmReset(from: tableView.cellForRow(at: indexPath))
        default:
            break
        }
    }

    private func option(_ id: String) -> SeoulRenderOption? {
        store.renderOptions.first { $0.id == id }
    }

    // MARK: 셀 만들기

    private func plainCell(_ indexPath: IndexPath) -> UITableViewCell {
        let cell = tableView.dequeueReusableCell(withIdentifier: "cell", for: indexPath)
        cell.accessoryView = nil
        cell.accessoryType = .none
        cell.selectionStyle = .default
        cell.isAccessibilityElement = true
        cell.accessibilityTraits = .button
        cell.accessibilityLabel = nil
        cell.accessibilityValue = nil
        cell.accessibilityIdentifier = nil
        return cell
    }

    private func valueCell(_ indexPath: IndexPath, title: String, id: String, value: String) -> UITableViewCell {
        let cell = plainCell(indexPath)
        var c = UIListContentConfiguration.valueCell()
        c.text = title
        c.secondaryText = value
        // 큰 글씨에서는 값이 아래로 내려가도록 한다.
        c.prefersSideBySideTextAndSecondaryText = !traitCollection.preferredContentSizeCategory.isAccessibilityCategory
        cell.contentConfiguration = c
        cell.accessoryType = .disclosureIndicator
        cell.accessibilityLabel = title
        cell.accessibilityValue = value
        cell.accessibilityIdentifier = id
        return cell
    }

    private func statusCell(_ indexPath: IndexPath, title: String, id: String, detail: String, warning: Bool) -> UITableViewCell {
        let cell = plainCell(indexPath)
        var c = UIListContentConfiguration.subtitleCell()
        c.text = title
        c.secondaryText = detail
        c.secondaryTextProperties.numberOfLines = 0
        c.secondaryTextProperties.color = warning ? .systemOrange : .secondaryLabel
        cell.contentConfiguration = c
        cell.selectionStyle = .none
        // 읽기 전용: 버튼 특성을 주지 않는다.
        cell.accessibilityTraits = .staticText
        cell.accessibilityLabel = title
        cell.accessibilityValue = detail
        cell.accessibilityIdentifier = id
        return cell
    }

    private func actionCell(_ indexPath: IndexPath, title: String, id: String) -> UITableViewCell {
        let cell = plainCell(indexPath)
        var c = cell.defaultContentConfiguration()
        c.text = title
        c.textProperties.color = .systemRed
        c.textProperties.alignment = .center
        c.textProperties.numberOfLines = 0
        cell.contentConfiguration = c
        cell.accessibilityLabel = title
        cell.accessibilityIdentifier = id
        return cell
    }

    private func toggle(_ indexPath: IndexPath, title: String, id: String, on: Bool, detail: String? = nil,
                        enabled: Bool = true, changed: @escaping (Bool) -> Void) -> UITableViewCell {
        let cell = tableView.dequeueReusableCell(withIdentifier: ToggleCell.id, for: indexPath) as! ToggleCell
        cell.configure(title: title, detail: detail, on: on, enabled: enabled, identifier: id, changed: changed)
        return cell
    }

    private func segments(_ indexPath: IndexPath, title: String, id: String, labels: [String], voices: [String],
                          selected: Int?, detail: String? = nil, changed: @escaping (Int) -> Void) -> UITableViewCell {
        let cell = tableView.dequeueReusableCell(withIdentifier: SegmentCell.id, for: indexPath) as! SegmentCell
        cell.configure(title: title, detail: detail, labels: labels, voices: voices, selected: selected,
                       identifier: id, changed: changed)
        return cell
    }

    private func slider(_ indexPath: IndexPath, title: String, id: String, value: Float, range: ClosedRange<Float>,
                        step: Float, format: @escaping (Float) -> String,
                        changed: @escaping (Float) -> Void) -> UITableViewCell {
        let cell = tableView.dequeueReusableCell(withIdentifier: SliderCell.id, for: indexPath) as! SliderCell
        cell.configure(title: title, value: value, range: range, step: step, identifier: id, format: format,
                       changed: changed)
        return cell
    }

    private func confirmReset(from cell: UITableViewCell?) {
        let alert = UIAlertController(title: "기본값으로 되돌릴까요?",
                                      message: "화면·조작·소리 설정이 처음 상태로 돌아갑니다. 저장된 운행은 지우지 않습니다.",
                                      preferredStyle: .actionSheet)
        alert.addAction(UIAlertAction(title: "되돌리기", style: .destructive) { [weak self] _ in
            self?.store.resetToDefaults()
            UIAccessibility.post(notification: .announcement, argument: "기본값으로 되돌렸습니다.")
        })
        alert.addAction(UIAlertAction(title: "취소", style: .cancel))
        // iPad는 팝오버 기준점이 있어야 한다.
        if let pop = alert.popoverPresentationController {
            pop.sourceView = cell ?? view
            pop.sourceRect = (cell ?? view).bounds
        }
        present(alert, animated: true)
    }
}

// MARK: - 동작을 스스로 가진 컨트롤
// 셀이 다시 채워지거나 해제되어도 컨트롤이 받은 조작은 마지막으로 설정된 동작으로 간다.

@MainActor
private final class ClosureSwitch: UISwitch {
    var onChange: (Bool) -> Void = { _ in }
    override init(frame: CGRect) {
        super.init(frame: frame)
        addAction(UIAction { [unowned self] _ in self.onChange(self.isOn) }, for: .valueChanged)
    }
    @available(*, unavailable)
    required init?(coder: NSCoder) { fatalError("init(coder:) is not supported") }
}

@MainActor
private final class ClosureSegments: UISegmentedControl {
    var onChange: (Int) -> Void = { _ in }
    override init(frame: CGRect) {
        super.init(frame: frame)
        addAction(UIAction { [unowned self] _ in
            guard self.selectedSegmentIndex != UISegmentedControl.noSegment else { return }
            self.onChange(self.selectedSegmentIndex)
        }, for: .valueChanged)
    }
    @available(*, unavailable)
    required init?(coder: NSCoder) { fatalError("init(coder:) is not supported") }
}

// MARK: - 스위치 셀

/// 스위치 자체가 접근성 요소다(이름·식별자를 가짐). 같은 셀을 다시 채울 때 스위치를 새로 만들지 않는다.
@MainActor
private final class ToggleCell: UITableViewCell {
    static let id = "toggle"
    let toggle = ClosureSwitch(frame: .zero)

    override init(style: UITableViewCell.CellStyle, reuseIdentifier: String?) {
        super.init(style: style, reuseIdentifier: reuseIdentifier)
        selectionStyle = .none
        accessoryView = toggle
        // 글자는 스위치의 이름으로 읽히므로 따로 읽지 않는다.
        isAccessibilityElement = false
        contentView.accessibilityElementsHidden = true
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { fatalError("init(coder:) is not supported") }

    func configure(title: String, detail: String?, on: Bool, enabled: Bool, identifier: String,
                   changed: @escaping (Bool) -> Void) {
        toggle.onChange = changed
        toggle.isEnabled = enabled
        var c = detail == nil ? defaultContentConfiguration() : UIListContentConfiguration.subtitleCell()
        c.text = title
        c.secondaryText = detail
        c.textProperties.numberOfLines = 0
        c.secondaryTextProperties.numberOfLines = 0
        c.secondaryTextProperties.color = .secondaryLabel
        contentConfiguration = c
        if toggle.isOn != on { toggle.setOn(on, animated: window != nil) }
        // 쓸 수 없는 이유는 힌트를 꺼도 들리도록 이름에 넣는다.
        toggle.accessibilityLabel = enabled ? title : [title, detail].compactMap { $0 }.joined(separator: ", ")
        toggle.accessibilityHint = enabled ? detail : nil
        toggle.accessibilityIdentifier = identifier
    }
}

// MARK: - 분할 버튼 셀

/// 제목 아래에 선택지를 나란히 둔다. 분할 버튼이 식별자를 갖고, 각 선택지는 버튼으로 읽힌다.
@MainActor
private final class SegmentCell: UITableViewCell {
    static let id = "segment"
    private let titleLabel = UILabel()
    private let detailLabel = UILabel()
    private let control = ClosureSegments(frame: .zero)
    private var labels: [String] = []

    override init(style: UITableViewCell.CellStyle, reuseIdentifier: String?) {
        super.init(style: style, reuseIdentifier: reuseIdentifier)
        selectionStyle = .none
        titleLabel.font = .preferredFont(forTextStyle: .body)
        detailLabel.font = .preferredFont(forTextStyle: .footnote)
        detailLabel.textColor = .secondaryLabel
        for label in [titleLabel, detailLabel] {
            label.adjustsFontForContentSizeCategory = true
            label.numberOfLines = 0
        }
        titleLabel.accessibilityTraits = .header
        let stack = UIStackView(arrangedSubviews: [titleLabel, detailLabel, control])
        stack.axis = .vertical
        stack.spacing = 8
        stack.translatesAutoresizingMaskIntoConstraints = false
        contentView.addSubview(stack)
        let margins = contentView.layoutMarginsGuide
        NSLayoutConstraint.activate([
            stack.leadingAnchor.constraint(equalTo: margins.leadingAnchor),
            stack.trailingAnchor.constraint(equalTo: margins.trailingAnchor),
            stack.topAnchor.constraint(equalTo: margins.topAnchor),
            stack.bottomAnchor.constraint(equalTo: margins.bottomAnchor),
            control.heightAnchor.constraint(greaterThanOrEqualToConstant: 44),
        ])
        isAccessibilityElement = false
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { fatalError("init(coder:) is not supported") }

    func configure(title: String, detail: String?, labels: [String], voices: [String], selected: Int?,
                   identifier: String, changed: @escaping (Int) -> Void) {
        control.onChange = changed
        titleLabel.text = title
        detailLabel.text = detail
        detailLabel.isHidden = detail == nil
        if labels != self.labels {
            self.labels = labels
            control.removeAllSegments()
            for (i, label) in labels.enumerated() {
                control.insertSegment(action: UIAction(title: label) { _ in }, at: i, animated: false)
            }
        }
        control.selectedSegmentIndex = selected ?? UISegmentedControl.noSegment
        let large = traitCollection.preferredContentSizeCategory.isAccessibilityCategory
        let font = UIFont.preferredFont(forTextStyle: large ? .footnote : .subheadline)
        control.setTitleTextAttributes([.font: font], for: .normal)
        control.apportionsSegmentWidthsByContent = large
        control.accessibilityLabel = title
        control.accessibilityIdentifier = identifier
        // 각 선택지 버튼에 자세한 이름을 준다(예: "30Hz" → "초당 30프레임"). 버튼 표시 글자는 그대로다.
        control.layoutIfNeeded()
        let buttons = control.subviews.filter { $0.isAccessibilityElement }.sorted { $0.frame.minX < $1.frame.minX }
        if buttons.count == voices.count {
            for (button, (label, voice)) in zip(buttons, zip(labels, voices)) {
                button.accessibilityHint = voice == label ? nil : voice
            }
        }
    }
}

// MARK: - 슬라이더 셀

/// VoiceOver에서 위·아래로 쓸면 정한 간격만큼 바뀌는 슬라이더.
@MainActor
private final class StepSlider: UISlider {
    var step: Float = 0.1
    var format: (Float) -> String = { "\($0)" }
    /// 값이 확정될 때(손을 뗄 때, VoiceOver 조절, 프로그램 변경).
    var onCommit: (Float) -> Void = { _ in }
    /// 끄는 동안 표시만 바꿀 때.
    var onDisplay: (Float) -> Void = { _ in }

    override init(frame: CGRect) {
        super.init(frame: frame)
        addAction(UIAction { [unowned self] _ in
            self.value = self.snapped(self.value)
            self.onDisplay(self.value)
            if !self.isTracking { self.onCommit(self.value) }
        }, for: .valueChanged)
        addAction(UIAction { [unowned self] _ in self.onCommit(self.value) },
                  for: [.touchUpInside, .touchUpOutside, .touchCancel])
    }
    @available(*, unavailable)
    required init?(coder: NSCoder) { fatalError("init(coder:) is not supported") }

    override var accessibilityValue: String? {
        get { format(value) }
        set {}
    }

    override func accessibilityIncrement() { nudge(+1) }
    override func accessibilityDecrement() { nudge(-1) }

    func snapped(_ v: Float) -> Float {
        ((v / step).rounded() * step).clamped(to: minimumValue...maximumValue)
    }

    private func nudge(_ direction: Float) {
        value = snapped(value + direction * step)
        onDisplay(value)
        onCommit(value)
    }
}

@MainActor
private final class SliderCell: UITableViewCell {
    static let id = "slider"

    private let titleLabel = UILabel()
    private let valueLabel = UILabel()
    private let slider = StepSlider(frame: .zero)

    override init(style: UITableViewCell.CellStyle, reuseIdentifier: String?) {
        super.init(style: style, reuseIdentifier: reuseIdentifier)
        selectionStyle = .none
        for label in [titleLabel, valueLabel] {
            label.font = .preferredFont(forTextStyle: .body)
            label.adjustsFontForContentSizeCategory = true
            label.numberOfLines = 0
            // 이름과 값은 슬라이더가 읽는다.
            label.isAccessibilityElement = false
        }
        valueLabel.textColor = .secondaryLabel
        valueLabel.textAlignment = .right
        valueLabel.setContentHuggingPriority(.required, for: .horizontal)
        valueLabel.setContentCompressionResistancePriority(.required, for: .horizontal)

        let header = UIStackView(arrangedSubviews: [titleLabel, valueLabel])
        header.spacing = 8
        let stack = UIStackView(arrangedSubviews: [header, slider])
        stack.axis = .vertical
        stack.spacing = 8
        stack.translatesAutoresizingMaskIntoConstraints = false
        contentView.addSubview(stack)
        let margins = contentView.layoutMarginsGuide
        NSLayoutConstraint.activate([
            stack.leadingAnchor.constraint(equalTo: margins.leadingAnchor),
            stack.trailingAnchor.constraint(equalTo: margins.trailingAnchor),
            stack.topAnchor.constraint(equalTo: margins.topAnchor),
            stack.bottomAnchor.constraint(equalTo: margins.bottomAnchor),
            slider.heightAnchor.constraint(greaterThanOrEqualToConstant: 44),
        ])
        slider.onDisplay = { [weak self] v in
            guard let self else { return }
            self.valueLabel.text = self.slider.format(v)
        }
        isAccessibilityElement = false
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { fatalError("init(coder:) is not supported") }

    func configure(title: String, value: Float, range: ClosedRange<Float>, step: Float, identifier: String,
                   format: @escaping (Float) -> String, changed: @escaping (Float) -> Void) {
        slider.onCommit = changed
        titleLabel.text = title
        slider.step = step
        slider.format = format
        slider.minimumValue = range.lowerBound
        slider.maximumValue = range.upperBound
        slider.accessibilityLabel = title
        slider.accessibilityIdentifier = identifier
        // 끌고 있는 중에는 저장소 갱신으로 손가락 위치를 덮어쓰지 않는다.
        if !slider.isTracking { slider.value = value }
        valueLabel.text = format(slider.value)
    }
}

// MARK: - 선택 목록 화면 (선택지가 많은 엔진 옵션용)

@MainActor
private final class ChoiceViewController: UITableViewController {
    private let options: [(text: String, voice: String)]
    private var selectedIndex: Int?
    private let chosen: (Int) -> Void

    init(options: [(String, String)], selectedIndex: Int?, chosen: @escaping (Int) -> Void) {
        self.options = options.map { (text: $0.0, voice: $0.1) }
        self.selectedIndex = selectedIndex
        self.chosen = chosen
        super.init(style: .insetGrouped)
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { fatalError("init(coder:) is not supported") }

    override func viewDidLoad() {
        super.viewDidLoad()
        tableView.register(UITableViewCell.self, forCellReuseIdentifier: "cell")
        tableView.cellLayoutMarginsFollowReadableWidth = true
    }

    override func tableView(_ tableView: UITableView, numberOfRowsInSection section: Int) -> Int { options.count }

    override func tableView(_ tableView: UITableView, cellForRowAt indexPath: IndexPath) -> UITableViewCell {
        let cell = tableView.dequeueReusableCell(withIdentifier: "cell", for: indexPath)
        var c = cell.defaultContentConfiguration()
        c.text = options[indexPath.row].text
        c.textProperties.numberOfLines = 0
        cell.contentConfiguration = c
        let isSelected = indexPath.row == selectedIndex
        cell.accessoryType = isSelected ? .checkmark : .none
        cell.accessibilityLabel = options[indexPath.row].text
        cell.accessibilityHint = options[indexPath.row].voice == options[indexPath.row].text ? nil : options[indexPath.row].voice
        cell.accessibilityIdentifier = SeoulSettingsAXID.choice(indexPath.row)
        cell.accessibilityTraits = isSelected ? [.button, .selected] : .button
        return cell
    }

    override func tableView(_ tableView: UITableView, didSelectRowAt indexPath: IndexPath) {
        tableView.deselectRow(at: indexPath, animated: true)
        selectedIndex = indexPath.row
        chosen(indexPath.row)
        tableView.reloadData()
        navigationController?.popViewController(animated: true)
    }
}

// MARK: - seoul_metal.h 어댑터

#if canImport(SeoulMetalCore)
import SeoulMetalCore

/// seoul_metal.h v1 설정 함수를 SeoulSettingsBridge로 감싼다. 엔진 핸들 수명은 소유자가 보장한다.
@MainActor
public final class SeoulMetalSettingsBridge: SeoulSettingsBridge {
    private let engine: OpaquePointer
    public let capabilities: SeoulBridgeCapabilities
    public let renderOptions: [SeoulRenderOption]
    /// 마지막으로 엔진이 받아들인 인덱스. msaa 전환은 파이프라인 재생성이므로 바뀐 것만 보낸다.
    private var sent: [String: Int32] = [:]

    public init(engine: OpaquePointer) {
        self.engine = engine
        capabilities = SeoulBridgeCapabilities(rawValue: seoul_metal_capabilities(engine))
        var options: [SeoulRenderOption] = []
        if capabilities.contains(.renderOptions),
           let json = Self.readString({ seoul_metal_render_options_json(engine, $0, $1) }),
           let list = try? JSONSerialization.jsonObject(with: Data(json.utf8)) as? [[String: Any]] {
            options = list.compactMap(SeoulRenderOption.init(json:))
        }
        renderOptions = options
        for o in options { sent[o.id] = o.index(of: o.current) }
    }

    public func applyRender(_ render: SeoulEffectiveRender) {
        for option in renderOptions {
            guard let value = render.value(for: option.id) else { continue }
            let index = option.index(of: value)
            guard sent[option.id] != index else { continue }
            let applied = option.id.withCString { seoul_metal_set_render_option(engine, $0, index) }
            sent[option.id] = applied >= 0 ? applied : nil
        }
    }

    public func setAudio(masterVolume: Float, muted: Bool) {
        seoul_metal_set_audio(engine, masterVolume, muted)
    }

    public func setHUDVisible(_ visible: Bool) {
        seoul_metal_set_hud_visible(engine, visible)
    }

    public func engineToggles() -> (muted: Bool?, hudVisible: Bool?) {
        guard let json = Self.readString({ seoul_metal_state_json(engine, $0, $1) }),
              let state = try? JSONSerialization.jsonObject(with: Data(json.utf8)) as? [String: Any] else {
            return (nil, nil)
        }
        return (state["muted"] as? Bool, state["hud"] as? Bool)
    }

    public func snapshotSession() -> Data? {
        var cap = 64 * 1024
        for _ in 0..<4 {
            var buf = [UInt8](repeating: 0, count: cap)
            let need = buf.withUnsafeMutableBufferPointer { seoul_metal_session_snapshot(engine, $0.baseAddress, cap) }
            if need == 0 { return nil }
            if need < cap { return Data(buf[0..<need]) }
            cap = need + 1
        }
        return nil
    }

    public func restoreSession(_ data: Data) -> Bool {
        data.withUnsafeBytes { raw in
            seoul_metal_session_restore(engine, raw.bindMemory(to: UInt8.self).baseAddress, raw.count)
        }
    }

    /// 버퍼 규칙: 반환값(NUL 제외 길이)이 cap 이상이면 아무것도 쓰지 않았으므로 늘려서 다시 부른다.
    private static func readString(_ call: (UnsafeMutablePointer<CChar>?, Int) -> Int) -> String? {
        var cap = 4096
        for _ in 0..<4 {
            var buf = [CChar](repeating: 0, count: cap)
            let need = buf.withUnsafeMutableBufferPointer { call($0.baseAddress, cap) }
            if need < cap {
                return buf.withUnsafeBufferPointer { String(validatingCString: $0.baseAddress!) }
            }
            cap = need + 1
        }
        return nil
    }
}
#endif

// MARK: - 보조

private extension Comparable {
    func clamped(to r: ClosedRange<Self>) -> Self { min(max(self, r.lowerBound), r.upperBound) }
}
