// see shot f.jpg | ocr | click x y | tap "text" [nth] | key name [ms] | type text | wait "text" secs | trusted | windows
import AppKit
import Vision
let a = CommandLine.arguments
func grab() -> CGImage {
  let f = NSTemporaryDirectory() + "see.png"
  let p = Process(); p.executableURL = URL(fileURLWithPath: "/usr/sbin/screencapture"); p.arguments = ["-x", f]
  try! p.run(); p.waitUntilExit()
  let s = CGImageSourceCreateWithURL(URL(fileURLWithPath: f) as CFURL, nil)!
  return CGImageSourceCreateImageAtIndex(s, 0, nil)!
}
struct Word { let text: String; let at: CGPoint }
func words() -> [Word] {
  let im = grab(), size = CGDisplayBounds(CGMainDisplayID()).size
  let r = VNRecognizeTextRequest(); r.recognitionLevel = .accurate; r.usesLanguageCorrection = false
  try! VNImageRequestHandler(cgImage: im).perform([r])
  return (r.results ?? []).compactMap { o in
    guard let t = o.topCandidates(1).first else { return nil }
    let b = o.boundingBox
    return Word(text: t.string, at: CGPoint(x: b.midX * size.width, y: (1 - b.midY) * size.height))
  }.sorted { ($0.at.y, $0.at.x) < ($1.at.y, $1.at.x) }
}
func click(_ p: CGPoint) {
  let s = CGEventSource(stateID: .hidSystemState)
  for (t, w) in [(CGEventType.mouseMoved, 150_000), (.leftMouseDown, 80_000), (.leftMouseUp, 100_000)] {
    CGEvent(mouseEventSource: s, mouseType: t, mouseCursorPosition: p, mouseButton: .left)!.post(tap: .cghidEventTap); usleep(UInt32(w))
  }
  print("clicked \(Int(p.x)),\(Int(p.y))")
}
func find(_ t: String) -> [Word] {
  let all = words(), l = t.lowercased()
  let same = all.filter { $0.text.lowercased() == l }
  return same.isEmpty ? all.filter { $0.text.lowercased().contains(l) } : same
}
let keys: [String: CGKeyCode] = ["return":36,"escape":53,"space":49,"tab":48,"up":126,"down":125,"left":123,"right":124,"a":0,"s":1,"d":2,"f":3,"e":14,"q":12,"w":13,"r":15,"g":5,"c":8,"j":38,"k":40,"1":18,"2":19,"3":20,"4":21,"shift":56,"backspace":51,"f11":103]
switch a[1] {
case "shot":
  let im = grab()
  let r = NSBitmapImageRep(cgImage: im)
  try! r.representation(using: .jpeg, properties: [.compressionFactor: 0.6])!.write(to: URL(fileURLWithPath: a[2]))
case "ocr": for w in words() { print("\(Int(w.at.x)),\(Int(w.at.y))\t\(w.text)") }
case "click": click(CGPoint(x: Double(a[2])!, y: Double(a[3])!))
case "tap":
  let f = find(a[2]), n = a.count > 3 ? Int(a[3])! : 0
  if n < f.count { click(f[n].at) } else { print("no \(a[2])"); exit(1) }
case "wait":
  let until = Date().addingTimeInterval(Double(a[3])!)
  while Date() < until { if !find(a[2]).isEmpty { print("saw \(a[2])"); exit(0) }; sleep(2) }
  print("never saw \(a[2])"); exit(1)
case "key":
  let s = CGEventSource(stateID: .hidSystemState), k = keys[a[2]]!
  CGEvent(keyboardEventSource: s, virtualKey: k, keyDown: true)!.post(tap: .cghidEventTap)
  usleep(UInt32((a.count > 3 ? Int(a[3])! : 100) * 1000))
  CGEvent(keyboardEventSource: s, virtualKey: k, keyDown: false)!.post(tap: .cghidEventTap)
case "type":
  for c in a[2].utf16 { for d in [true, false] { let e = CGEvent(keyboardEventSource: nil, virtualKey: 0, keyDown: d)!; var u = c; e.keyboardSetUnicodeString(stringLength: 1, unicodeString: &u); e.post(tap: .cghidEventTap); usleep(20000) } }
case "trusted": print("trusted", AXIsProcessTrusted(), "post", CGPreflightPostEventAccess(), "screen", CGPreflightScreenCaptureAccess())
case "windows":
  for w in CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as! [[String: Any]] { print(w["kCGWindowOwnerName"] ?? "", w["kCGWindowName"] ?? "", w["kCGWindowLayer"] ?? "", w["kCGWindowBounds"] ?? "") }
default: print("?")
}
