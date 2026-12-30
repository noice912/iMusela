// Draws the Mac icon: the app's orange in the shape Mac icons have, with the
// disc and the ring its menu bar icon shows. Run: swift scripts/mac-icon.swift <folder.iconset>
import AppKit

let folder = URL(fileURLWithPath: CommandLine.arguments[1])
try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
for points in [16, 32, 128, 256, 512] {
    for scale in [1, 2] {
        let side = CGFloat(points * scale)
        let map = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: Int(side), pixelsHigh: Int(side), bitsPerSample: 8,
                                   samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB,
                                   bytesPerRow: 0, bitsPerPixel: 0)!
        NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: map)
        let unit = side / 1024
        NSColor(srgbRed: 1, green: 0x8c / 255, blue: 0x22 / 255, alpha: 1).setFill()
        NSBezierPath(roundedRect: NSRect(x: 100 * unit, y: 100 * unit, width: 824 * unit, height: 824 * unit),
                     xRadius: 186 * unit, yRadius: 186 * unit).fill()
        func circle(_ radius: CGFloat) -> NSBezierPath {
            NSBezierPath(ovalIn: NSRect(x: (512 - radius) * unit, y: (512 - radius) * unit, width: 2 * radius * unit, height: 2 * radius * unit))
        }
        NSColor.white.setFill()
        NSColor.white.setStroke()
        circle(170).fill()
        let ring = circle(262)
        ring.lineWidth = 44 * unit
        ring.stroke()
        let name = "icon_\(points)x\(points)\(scale == 2 ? "@2x" : "").png"
        try map.representation(using: .png, properties: [:])!.write(to: folder.appendingPathComponent(name))
    }
}
