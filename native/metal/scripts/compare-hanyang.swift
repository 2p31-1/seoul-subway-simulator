#!/usr/bin/env swift
import Foundation
import CoreGraphics
import ImageIO

func fail(_ message: String) -> Never {
    FileHandle.standardError.write(Data((message + "\n").utf8))
    exit(1)
}

// Top-left screen coordinates, with exclusive right and bottom edges.
let width = 1120, height = 630
let regions = [
    ("scene", 0, 0, width, height),
    ("wall", 0, 300, 280, 410),
    ("seat/bench", 96, 425, 324, 521),
    ("ceiling", 500, 0, 819, 118),
    ("sign", 0, 145, 253, 280),
    ("floor", 405, 485, 728, 630),
    ("glass", 920, 160, 1120, 460),
]

func load(_ path: String) -> [UInt8] {
    let url = URL(fileURLWithPath: path)
    guard let source = CGImageSourceCreateWithURL(url as CFURL, nil),
          let image = CGImageSourceCreateImageAtIndex(source, 0, nil) else {
        fail("Cannot read image: \(path)")
    }
    guard image.width * height == image.height * width else {
        fail("Expected 16:9, got \(image.width)x\(image.height): \(path)")
    }
    let format = CGBitmapInfo.byteOrder32Big.rawValue | CGImageAlphaInfo.noneSkipLast.rawValue
    guard let space = CGColorSpace(name: CGColorSpace.sRGB),
          let context = CGContext(data: nil, width: width, height: height,
                                  bitsPerComponent: 8, bytesPerRow: width * 4,
                                  space: space, bitmapInfo: format),
          let data = context.data else {
        fail("Cannot allocate sRGB bitmap")
    }
    context.interpolationQuality = .high
    context.draw(image, in: CGRect(x: 0, y: 0, width: width, height: height))
    return withExtendedLifetime(context) {
        Array(UnsafeRawBufferPointer(start: data, count: width * height * 4))
    }
}

typealias RGB = SIMD3<Double>

func rgb(_ pixels: [UInt8], _ i: Int) -> RGB {
    RGB(Double(pixels[i]), Double(pixels[i + 1]), Double(pixels[i + 2]))
}

func triple(_ v: RGB) -> String {
    String(format: "(%6.2f %6.2f %6.2f)", v.x, v.y, v.z)
}

struct Stats {
    var sum = RGB.zero
    var lumaSum = 0.0, squaredSum = 0.0

    mutating func add(_ color: RGB) {
        sum += color
        let y = 0.2126 * color.x + 0.7152 * color.y + 0.0722 * color.z
        lumaSum += y
        squaredSum += y * y
    }

    func report(_ n: Double) -> String {
        let mean = lumaSum / n
        let contrast = sqrt(max(0, squaredSum / n - mean * mean))
        return triple(sum / n) + String(format: " %6.2f", contrast)
    }
}

let args = CommandLine.arguments
guard args.count == 3 else {
    fail("Usage: swift compare-hanyang.swift REFERENCE CANDIDATE")
}
let a = load(args[1]), b = load(args[2])
guard stride(from: 0, to: a.count, by: 4).contains(where: { rgb(a, $0) != rgb(b, $0) }) else {
    fail("Same image: both inputs have identical normalized RGB pixels")
}

print("A: \(args[1])\nB: \(args[2])")
print("1120x630 sRGB (0..255). Luminance contrast = standard deviation of Rec. 709 luma.")
print("These metrics do not prove a visual match. Inspect both images side by side.")
print("Region     MAE (R G B)            A mean RGB + contrast        B mean RGB + contrast")
for (name, left, top, right, bottom) in regions {
    var first = Stats(), second = Stats()
    var error = RGB.zero
    for y in top..<bottom {
        for x in left..<right {
            let i = (y * width + x) * 4
            let p = rgb(a, i), q = rgb(b, i)
            first.add(p)
            second.add(q)
            let d = p - q
            error += RGB(abs(d.x), abs(d.y), abs(d.z))
        }
    }
    let n = Double((right - left) * (bottom - top))
    print(name.padding(toLength: 10, withPad: " ", startingAt: 0),
          triple(error / n), first.report(n), second.report(n))
}
