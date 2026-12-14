use majorsilence_pdf::PdfLibrary;
use std::{env, fs, path::Path};

fn main() {
    let lib_path = env::var("PDFNATIVE_LIB").expect("Set PDFNATIVE_LIB");
    let uni_font = env::var("UNICODE_FONT_PATH").unwrap_or_default();
    let out_dir  = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/output");
    fs::create_dir_all(&out_dir).unwrap();

    let lib    = PdfLibrary::load(&lib_path).expect("load library");
    let (w, h) = (595.28_f32, 841.89_f32);

    let samples: &[(&str, &str)] = &[
        ("Latin (basic)",   "Hello, World! 0 1 2 3 4 5 6 7 8 9"),
        ("Latin extended",  "Héllo Wörld — café, naïve, résumé, façade"),
        ("Greek",           "Ελληνικά — Αλφάβητο Αβγδεζηθ"),
        ("Cyrillic",        "Привет мир — кириллица"),
        ("Symbols",         "© ® ™ € £ ¥ § ¶ † ‡ • … ‰"),
        ("Arrows & math",   "← → ↑ ↓ ↔ ∑ ∏ √ ∞ ≠ ≤ ≥ ∈"),
        ("Box drawing",     "┌─┬─┐  │ │ │  ├─┼─┤  └─┴─┘"),
    ];

    let mut doc = lib.document();
    doc.set_title("Unicode Text").unwrap();
    let canvas = doc.add_page(w, h).unwrap();

    let heading = lib.style().unwrap(); heading.set_size(18.0).unwrap().set_bold(true).unwrap();
    canvas.draw_text("Unicode Text Rendering", 72.0, 50.0, Some(&heading)).unwrap(); drop(heading);

    let use_font = !uni_font.is_empty() && Path::new(&uni_font).exists();
    if use_font {
        let info = lib.style().unwrap(); info.set_size(9.0).unwrap().set_color(80, 80, 80).unwrap();
        let name = Path::new(&uni_font).file_name().unwrap().to_string_lossy();
        canvas.draw_text(&format!("Using font: {}", name), 72.0, 72.0, Some(&info)).unwrap(); drop(info);
    }

    let mut y = 90.0_f32;
    let lbl_s  = lib.style().unwrap(); lbl_s.set_size(8.0).unwrap().set_color(100, 100, 100).unwrap();
    let smp_s  = lib.style().unwrap(); smp_s.set_size(12.0).unwrap();
    if use_font { smp_s.set_font_file(&uni_font).unwrap(); }

    for &(script, text) in samples {
        // The built-in Helvetica only covers Windows-1252; the rest needs an embedded font.
        if !use_font && !script.starts_with("Latin") { continue; }
        canvas.draw_text(script, 72.0, y, Some(&lbl_s)).unwrap(); y += 12.0;
        canvas.draw_text(text,   72.0, y, Some(&smp_s)).unwrap(); y += 20.0;
        canvas.draw_line(72.0, y, w - 72.0, y, 220, 220, 220, 0.3).unwrap(); y += 6.0;
    }
    drop(lbl_s); drop(smp_s);

    let note = lib.style().unwrap(); note.set_size(8.0).unwrap().set_color(130, 130, 130).unwrap();
    canvas.draw_text(
        "Tip: set UNICODE_FONT_PATH to a wide-coverage font (e.g. Noto Sans) for full glyph rendering.",
        72.0, y + 10.0, Some(&note),
    ).unwrap(); drop(note);

    drop(canvas);
    let out = out_dir.join("example_12_unicode.pdf");
    doc.save(out.to_str().unwrap()).unwrap();
    println!("Written to {}", out.display());
}
