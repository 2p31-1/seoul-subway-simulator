#!/bin/bash
# Run after building target/release/seoul-metal. Keep the PNGs for visual review.
set -eu
cd "$(dirname "$0")/.."
out=target/realism
mkdir -p "$out"
files=()

capture() {
    file="$out/$1.png"
    shift
    rm -f "$file"
    target/release/seoul-metal --hide-hud --capture "$file" "$@"
    test -s "$file"
    files+=("$file")
}

hanyang() {
    name=$1
    shift
    capture "hanyang-$name" --route K2 --station 한양대 "$@"
}

for dir in 1 -1; do
    hanyang "eye-$dir" --direction "$dir" --view platform --time 09:52
    # Position tracks the train centre; bring the nose back to mid-platform.
    hanyang "platform-$dir" --direction "$dir" --view front --offset -100 --yaw 55 --time 12:00
    hanyang "front-$dir" --direction "$dir" --view front --time 12:00
done
hanyang broadside --direction -1 --view platform --yaw 90 --time 09:52
hanyang north --direction -1 --view platform --yaw 180 --time 09:52
hanyang exterior-day --direction 1 --view drone --time 12:00
hanyang exterior-dusk --direction 1 --view drone --time 18:00
hanyang exterior-night --direction 1 --view drone --time 22:00
hanyang cab --direction 1 --view cab --time 12:00
capture oksu --route K3 --station 옥수 --offset 417 --view front --time 12:00

# Compare decoded thumbnails, not PNG bytes. Ignore small GPU/encoding differences.
swift - "${files[@]}" <<'SWIFT'
import Foundation
import ImageIO

func fail(_ message: String) -> Never {
    print(message)
    exit(1)
}

let width = 160, height = 90
let area = CGRect(x: 0, y: 0, width: width, height: height)
var frames = [String: [UInt8]]()
for file in CommandLine.arguments.dropFirst() {
    guard let source = CGImageSourceCreateWithURL(URL(fileURLWithPath: file) as CFURL, nil),
          CGImageSourceGetType(source) as String? == "public.png",
          let image = CGImageSourceCreateImageAtIndex(source, 0, nil),
          image.width == 1440, image.height == 810 else { fail("Expected 1440×810 PNG: \(file)") }
    var pixels = [UInt8](repeating: 0, count: width * height)
    pixels.withUnsafeMutableBytes { buffer in
        let context = CGContext(data: buffer.baseAddress, width: width, height: height,
            bitsPerComponent: 8, bytesPerRow: width, space: CGColorSpaceCreateDeviceGray(),
            bitmapInfo: CGImageAlphaInfo.none.rawValue)!
        context.interpolationQuality = .high
        context.draw(image, in: area)
    }
    let n = Double(pixels.count)
    let mean = pixels.reduce(0.0) { $0 + Double($1) } / n
    let contrast = sqrt(pixels.reduce(0.0) { $0 + pow(Double($1) - mean, 2) } / n)
    print("\(file): mean \(Int(mean)), contrast \(Int(contrast))")
    guard contrast > 4 else { fail("Nearly blank: \(file)") }
    for (other, previous) in frames {
        let delta = zip(pixels, previous).reduce(0.0) { $0 + abs(Double($1.0) - Double($1.1)) } / n
        guard delta > 1 else { fail("Nearly identical: \(file) and \(other)") }
    }
    frames[file] = pixels
}
SWIFT
