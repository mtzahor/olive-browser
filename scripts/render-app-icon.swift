import CoreGraphics
import Foundation
import ImageIO
import UniformTypeIdentifiers

let size = 1024
let output = CommandLine.arguments.dropFirst().first ?? "assets/olive-browser.png"
let colorSpace = CGColorSpaceCreateDeviceRGB()
let bytesPerRow = size * 4
var pixels = [UInt8](repeating: 0, count: size * bytesPerRow)
guard let context = CGContext(
    data: &pixels,
    width: size,
    height: size,
    bitsPerComponent: 8,
    bytesPerRow: bytesPerRow,
    space: colorSpace,
    bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue
) else {
    fatalError("Could not create icon drawing context")
}

// Use a top-left origin to keep the drawing coordinates identical to the SVG source.
context.translateBy(x: 0, y: CGFloat(size))
context.scaleBy(x: 1, y: -1)
context.setShouldAntialias(true)
context.setAllowsAntialiasing(true)

func rgba(_ value: UInt32, alpha: CGFloat = 1) -> CGColor {
    let red = CGFloat((value >> 16) & 0xff) / 255
    let green = CGFloat((value >> 8) & 0xff) / 255
    let blue = CGFloat(value & 0xff) / 255
    return CGColor(colorSpace: colorSpace, components: [red, green, blue, alpha])!
}

let paper = rgba(0xF4F2E8)
let page = rgba(0xF8F7F0)
let ink = rgba(0x2F3927)
let olive = rgba(0x5C7137)
let paleOlive = rgba(0xE4EBCD)
let grid = rgba(0xB7C992)
let chromeLight = rgba(0xDCE6C9)
let accent = rgba(0xD79A57)

func fillRounded(_ rect: CGRect, radius: CGFloat, color: CGColor) {
    context.setFillColor(color)
    context.addPath(CGPath(roundedRect: rect, cornerWidth: radius, cornerHeight: radius, transform: nil))
    context.fillPath()
}

func fillEllipse(_ rect: CGRect, color: CGColor) {
    context.setFillColor(color)
    context.fillEllipse(in: rect)
}

func stroke(_ path: CGPath, color: CGColor, width: CGFloat, cap: CGLineCap = .butt) {
    context.setStrokeColor(color)
    context.setLineWidth(width)
    context.setLineCap(cap)
    context.addPath(path)
    context.strokePath()
}

// A quiet forest field and one oversized leaf keep the silhouette clear at dock size.
let background = CGMutablePath()
background.addPath(CGPath(roundedRect: CGRect(x: 0, y: 0, width: 1024, height: 1024), cornerWidth: 224, cornerHeight: 224, transform: nil))
context.addPath(background)
context.clip()
let colors = [rgba(0x314534), rgba(0x14291F)] as CFArray
let gradient = CGGradient(colorsSpace: colorSpace, colors: colors, locations: [0, 1])!
context.drawLinearGradient(gradient, start: CGPoint(x: 130, y: 100), end: CGPoint(x: 900, y: 930), options: [])
context.resetClip()
stroke(CGPath(ellipseIn: CGRect(x: 124, y: 124, width: 776, height: 776), transform: nil), color: rgba(0xFFFFFF, alpha: 0.07), width: 2)

let leaf = CGMutablePath()
leaf.move(to: CGPoint(x: 250, y: 779))
leaf.addCurve(to: CGPoint(x: 791, y: 220), control1: CGPoint(x: 290, y: 493), control2: CGPoint(x: 455, y: 270))
leaf.addCurve(to: CGPoint(x: 250, y: 779), control1: CGPoint(x: 775, y: 505), control2: CGPoint(x: 617, y: 723))
leaf.closeSubpath()
let leafGradient = CGGradient(colorsSpace: colorSpace, colors: [rgba(0xC6D89A), rgba(0xF1EBCB)] as CFArray, locations: [0, 1])!
context.saveGState(); context.addPath(leaf); context.clip()
context.drawLinearGradient(leafGradient, start: CGPoint(x: 250, y: 779), end: CGPoint(x: 791, y: 220), options: [])
context.restoreGState()

let vein = CGMutablePath()
vein.move(to: CGPoint(x: 252, y: 778)); vein.addCurve(to: CGPoint(x: 763, y: 242), control1: CGPoint(x: 432, y: 565), control2: CGPoint(x: 589, y: 399))
stroke(vein, color: rgba(0x71864D), width: 19, cap: .round)
let branches = CGMutablePath()
branches.move(to: CGPoint(x: 390, y: 616)); branches.addCurve(to: CGPoint(x: 420, y: 387), control1: CGPoint(x: 379, y: 526), control2: CGPoint(x: 388, y: 454))
branches.move(to: CGPoint(x: 493, y: 511)); branches.addCurve(to: CGPoint(x: 533, y: 327), control1: CGPoint(x: 489, y: 436), control2: CGPoint(x: 505, y: 375))
branches.move(to: CGPoint(x: 576, y: 433)); branches.addCurve(to: CGPoint(x: 713, y: 425), control1: CGPoint(x: 624, y: 450), control2: CGPoint(x: 670, y: 448))
branches.move(to: CGPoint(x: 478, y: 522)); branches.addCurve(to: CGPoint(x: 319, y: 465), control1: CGPoint(x: 399, y: 520), control2: CGPoint(x: 354, y: 501))
branches.move(to: CGPoint(x: 397, y: 616)); branches.addCurve(to: CGPoint(x: 244, y: 602), control1: CGPoint(x: 337, y: 624), control2: CGPoint(x: 287, y: 620))
stroke(branches, color: rgba(0x91A86A), width: 13, cap: .round)
let stem = CGMutablePath()
stem.move(to: CGPoint(x: 250, y: 779)); stem.addCurve(to: CGPoint(x: 134, y: 887), control1: CGPoint(x: 214, y: 825), control2: CGPoint(x: 174, y: 864))
stroke(stem, color: rgba(0xD9B56E), width: 20, cap: .round)
fillEllipse(CGRect(x: 756, y: 746, width: 62, height: 62), color: rgba(0xD9A55F))

guard let image = context.makeImage(),
      let destination = CGImageDestinationCreateWithURL(
          URL(fileURLWithPath: output) as CFURL,
          UTType.png.identifier as CFString,
          1,
          nil
      ) else {
    fatalError("Could not create PNG destination")
}
CGImageDestinationAddImage(destination, image, nil)
guard CGImageDestinationFinalize(destination) else {
    fatalError("Could not write (output)")
}
