// Store images from raw screenshots: a headline over the screenshot on the
// app icon's gradient, and Google Play's feature graphic. AppKit draws the
// text, so every script works (CJK, Arabic and Hebrew right to left, Thai,
// Devanagari) with the system's fonts.
//
//     swiftc -O store/tools/compose.swift -o target/store/compose
//     target/store/compose jobs.json
//
// jobs.json is a list of jobs:
//   {"kind": "shot", "input": raw.png, "output": out.png, "width": W, "height": H,
//    "caption": "…", "dark": false}
//   {"kind": "feature", "input": raw.png, "icon": icon.png, "output": out.png,
//    "width": 1024, "height": 500, "title": "Washi", "tagline": "…", "points": "…"}

import AppKit
import Foundation

struct Job: Decodable {
    let kind: String
    let input: String
    let output: String
    let width: Int
    let height: Int
    let caption: String?
    let dark: Bool?
    let icon: String?
    let title: String?
    let tagline: String?
    let points: String?
}

let top = NSColor(srgbRed: 0x64 / 255.0, green: 0x76 / 255.0, blue: 0xFF / 255.0, alpha: 1)
let bottom = NSColor(srgbRed: 0x3B / 255.0, green: 0x2D / 255.0, blue: 0xB5 / 255.0, alpha: 1)
let darkTop = NSColor(srgbRed: 0x2C / 255.0, green: 0x2A / 255.0, blue: 0x4A / 255.0, alpha: 1)
let darkBottom = NSColor(srgbRed: 0x14 / 255.0, green: 0x12 / 255.0, blue: 0x26 / 255.0, alpha: 1)

func canvas(_ width: Int, _ height: Int, _ draw: (CGRect) -> Void) -> NSBitmapImageRep {
    let rep = NSBitmapImageRep(
        bitmapDataPlanes: nil, pixelsWide: width, pixelsHigh: height, bitsPerSample: 8,
        samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB,
        bytesPerRow: 0, bitsPerPixel: 0)!
    rep.size = NSSize(width: width, height: height)
    NSGraphicsContext.saveGraphicsState()
    NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)
    NSGraphicsContext.current?.imageInterpolation = .high
    draw(CGRect(x: 0, y: 0, width: width, height: height))
    NSGraphicsContext.restoreGraphicsState()
    return rep
}

func background(_ rect: CGRect, dark: Bool) {
    let gradient = NSGradient(starting: dark ? darkTop : top, ending: dark ? darkBottom : bottom)!
    gradient.draw(in: rect, angle: -70)
}

/// Text centered in `rect`'s width, top-aligned, shrunk until it fits `rect`.
/// Returns the height used.
@discardableResult
func text(_ string: String, in rect: CGRect, size: CGFloat, weight: NSFont.Weight,
          color: NSColor, maxLines: Int, align: NSTextAlignment = .center) -> CGFloat {
    // One line at up to 20 % smaller beats a second line with a word or two
    // (or, in Japanese, a single character) on it.
    let start = size
    var lines = 1
    var size = size
    while true {
        if lines == 1 && size < start * 0.8 && maxLines > 1 {
            lines = maxLines
            size = start
        }
        let font = NSFont.systemFont(ofSize: size, weight: weight)
        let style = NSMutableParagraphStyle()
        style.alignment = align
        style.lineBreakMode = .byWordWrapping
        style.lineHeightMultiple = 1.05
        style.baseWritingDirection = .natural
        let attributed = NSAttributedString(string: string, attributes: [
            .font: font, .foregroundColor: color, .paragraphStyle: style,
        ])
        let bounds = attributed.boundingRect(
            with: NSSize(width: rect.width, height: 10_000),
            options: [.usesLineFragmentOrigin, .usesFontLeading])
        let used = (bounds.height / (font.ascender - font.descender + font.leading) / 1.05).rounded()
        if (Int(used) <= lines && bounds.height <= rect.height) || size < 8 {
            // AppKit's y axis goes up: the top of `rect` is its maxY.
            let box = CGRect(x: rect.minX, y: rect.maxY - bounds.height, width: rect.width, height: bounds.height)
            attributed.draw(with: box, options: [.usesLineFragmentOrigin, .usesFontLeading])
            return bounds.height
        }
        size *= 0.94
    }
}

/// The screenshot with rounded corners and a soft shadow; `frame` in canvas points.
func screenshot(_ image: NSImage, in frame: CGRect, radius: CGFloat) {
    let path = NSBezierPath(roundedRect: frame, xRadius: radius, yRadius: radius)
    NSGraphicsContext.saveGraphicsState()
    let shadow = NSShadow()
    shadow.shadowColor = NSColor.black.withAlphaComponent(0.35)
    shadow.shadowBlurRadius = frame.width * 0.04
    shadow.shadowOffset = NSSize(width: 0, height: -frame.width * 0.012)
    shadow.set()
    NSColor.black.setFill()
    path.fill()
    NSGraphicsContext.restoreGraphicsState()
    NSGraphicsContext.saveGraphicsState()
    path.addClip()
    image.draw(in: frame, from: .zero, operation: .sourceOver, fraction: 1)
    NSGraphicsContext.restoreGraphicsState()
    // A hairline edge keeps light screenshots apart from the background.
    NSColor.white.withAlphaComponent(0.25).setStroke()
    path.lineWidth = max(2, frame.width * 0.003)
    path.stroke()
}

func shot(_ job: Job) -> NSBitmapImageRep {
    let image = NSImage(contentsOfFile: job.input)!
    let pixel = image.representations.first!
    let ratio = CGFloat(pixel.pixelsHigh) / CGFloat(pixel.pixelsWide)
    return canvas(job.width, job.height) { rect in
        background(rect, dark: job.dark ?? false)
        let w = rect.width, h = rect.height
        let landscape = w > h
        let side = min(w, h)
        let captionTop = h - (landscape ? h * 0.06 : h * 0.055)
        let captionBox = CGRect(x: w * 0.07, y: captionTop - side * 0.24, width: w * 0.86, height: side * 0.24)
        let used = text(job.caption ?? "", in: captionBox, size: side * (landscape ? 0.065 : 0.082),
                        weight: .bold, color: .white, maxLines: 2)
        let shotWidth = landscape ? w * 0.74 : w * 0.80
        let shotHeight = shotWidth * ratio
        let shotTop = captionTop - used - side * (landscape ? 0.05 : 0.065)
        let frame = CGRect(x: (w - shotWidth) / 2, y: shotTop - shotHeight, width: shotWidth, height: shotHeight)
        screenshot(image, in: frame, radius: shotWidth * (landscape ? 0.018 : 0.07))
    }
}

func feature(_ job: Job) -> NSBitmapImageRep {
    let image = NSImage(contentsOfFile: job.input)!
    let icon = NSImage(contentsOfFile: job.icon!)!
    let pixel = image.representations.first!
    let ratio = CGFloat(pixel.pixelsHigh) / CGFloat(pixel.pixelsWide)
    return canvas(job.width, job.height) { rect in
        background(rect, dark: false)
        let w = rect.width, h = rect.height
        // The phone on the right, cut off at the bottom.
        let shotWidth = w * 0.30
        let shotHeight = shotWidth * ratio
        let frame = CGRect(x: w * 0.64, y: h * 0.88 - shotHeight, width: shotWidth, height: shotHeight)
        screenshot(image, in: frame, radius: shotWidth * 0.08)
        // Icon, name, tagline and points on the left.
        let iconSize = h * 0.26
        let left = w * 0.06
        let textWidth = w * 0.54
        let iconFrame = CGRect(x: left, y: h * 0.62, width: iconSize, height: iconSize)
        NSGraphicsContext.saveGraphicsState()
        NSBezierPath(roundedRect: iconFrame, xRadius: iconSize * 0.225, yRadius: iconSize * 0.225).addClip()
        icon.draw(in: iconFrame)
        NSGraphicsContext.restoreGraphicsState()
        text(job.title ?? "Washi", in: CGRect(x: left + iconSize + w * 0.025, y: h * 0.62, width: textWidth - iconSize, height: iconSize * 0.9),
             size: h * 0.15, weight: .heavy, color: .white, maxLines: 1, align: .natural)
        let used = text(job.tagline ?? "", in: CGRect(x: left, y: h * 0.22, width: textWidth, height: h * 0.34),
                        size: h * 0.085, weight: .bold, color: .white, maxLines: 2, align: .natural)
        text(job.points ?? "", in: CGRect(x: left, y: h * 0.06, width: textWidth, height: h * 0.56 - used - h * 0.06 - h * 0.04),
             size: h * 0.05, weight: .medium, color: NSColor.white.withAlphaComponent(0.85), maxLines: 2, align: .natural)
    }
}

let data = try! Data(contentsOf: URL(fileURLWithPath: CommandLine.arguments[1]))
let jobs = try! JSONDecoder().decode([Job].self, from: data)
for job in jobs {
    autoreleasepool {
        let rep = job.kind == "feature" ? feature(job) : shot(job)
        // The stores want no alpha channel: flatten onto opaque RGB.
        let png = rep.representation(using: .png, properties: [:])!
        let opaque = NSBitmapImageRep(data: png)!
        let flat = canvas(job.width, job.height) { rect in
            NSColor.black.setFill()
            rect.fill()
            opaque.draw(in: rect)
        }
        let url = URL(fileURLWithPath: job.output)
        try? FileManager.default.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
        let out = NSBitmapImageRep(cgImage: flat.cgImage!.copy(colorSpace: CGColorSpace(name: CGColorSpace.sRGB)!)!)
        try! out.representation(using: .jpeg, properties: [.compressionFactor: 0.92])!
            .write(to: url.deletingPathExtension().appendingPathExtension("jpg"))
        print(url.deletingPathExtension().appendingPathExtension("jpg").path)
    }
}
