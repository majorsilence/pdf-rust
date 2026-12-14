//! Tests against the real pdfnative library.
//!
//! `PDFNATIVE_LIB` must point at `pdfnative.so`; the tests fail without it.
//! `PDF_TEST_FONT` overrides the TrueType font used by the embedding test.

use flate2::read::ZlibDecoder;
use majorsilence_pdf::*;
use std::{io::Read, path::PathBuf, sync::OnceLock};

fn lib() -> PdfLibrary {
    static LIB: OnceLock<PdfLibrary> = OnceLock::new();
    LIB.get_or_init(|| {
        let path = std::env::var("PDFNATIVE_LIB").expect("PDFNATIVE_LIB must point at pdfnative.so");
        PdfLibrary::load(path).expect("failed to load pdfnative")
    })
    .clone()
}

fn out_path(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("majorsilence-pdf-{}-{name}", std::process::id()))
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// The PDF as text, followed by the inflated contents of its compressed streams.
fn dump(pdf: &[u8]) -> String {
    assert!(pdf.starts_with(b"%PDF-"), "not a PDF");
    let mut text = String::from_utf8_lossy(pdf).into_owned();
    let mut rest = pdf;
    while let Some(start) = find(rest, b"stream\n") {
        rest = &rest[start + 7..];
        let mut inflated = Vec::new();
        if ZlibDecoder::new(rest).read_to_end(&mut inflated).is_ok() {
            text.push_str(&String::from_utf8_lossy(&inflated));
        }
    }
    text
}

fn one_page(draw: impl FnOnce(&PdfCanvas)) -> String {
    let lib = lib();
    let mut doc = lib.document();
    let canvas = doc.add_page(PAGE_A4.0, PAGE_A4.1).unwrap();
    draw(&canvas);
    dump(&doc.save_to_memory().unwrap())
}

/// PDF text strings in the Info dictionary are written as UTF-16BE hex.
fn hex_string(s: &str) -> String {
    let units: String = s.encode_utf16().map(|u| format!("{u:04X}")).collect();
    format!("<FEFF{units}>")
}

#[test]
fn metadata_pages_and_save_to_file() {
    let lib = lib();
    let mut doc = lib.document();
    doc.set_title("Títle").unwrap();
    doc.set_author("Author").unwrap();
    doc.set_subject("Subject").unwrap();
    doc.set_creator("Creator").unwrap();
    doc.add_page(PAGE_A4.0, PAGE_A4.1).unwrap();
    doc.add_page(PAGE_LETTER.0, PAGE_LETTER.1).unwrap();

    let path = out_path("metadata.pdf");
    doc.save(&path).unwrap();
    let pdf = dump(&std::fs::read(&path).unwrap());
    std::fs::remove_file(path).unwrap();

    for (key, value) in [("Title", "Títle"), ("Author", "Author"), ("Subject", "Subject"), ("Creator", "Creator")] {
        assert!(pdf.contains(&format!("/{key} {}", hex_string(value))), "{key}");
    }
    assert!(pdf.contains("/Count 2"));
    assert!(pdf.contains("/MediaBox [0 0 595.28 841.89]"));
    assert!(pdf.contains("/MediaBox [0 0 612 792]"));
}

#[test]
fn shape_arguments_reach_the_engine() {
    let pdf = one_page(|c| {
        c.draw_line(10.0, 20.0, 110.0, 20.0, 255, 0, 0, 3.0).unwrap();
        c.draw_rect(30.0, 40.0, 100.0, 60.0, Some((0, 255, 0)), Some((0, 0, 255)), 2.0).unwrap();
        c.draw_ellipse(200.0, 40.0, 80.0, 50.0, Some((255, 255, 0)), None, 1.0).unwrap();
    });
    assert!(pdf.contains("1 0 0 RG\n3 w"), "line colour and width");
    assert!(pdf.contains("10 821.89 m 110 821.89 l S"), "line coordinates");
    assert!(pdf.contains("0 1 0 rg"), "rect fill");
    assert!(pdf.contains("0 0 1 RG\n2 w"), "rect stroke");
    assert!(pdf.contains("30 741.89 100 60 re"), "rect coordinates");
    assert!(pdf.contains("1 1 0 rg"), "ellipse fill");
}

#[test]
fn text_styles() {
    let lib = lib();
    let style = lib.style().unwrap();
    style.set_font_family("Courier").unwrap();
    style.set_size(17.0).unwrap();
    style.set_bold(true).unwrap();
    style.set_italic(true).unwrap();
    style.set_color(255, 0, 255).unwrap();
    style.set_alignment(ALIGN_LEFT).unwrap();
    style.set_decoration(DECOR_UNDERLINE).unwrap();

    let pdf = one_page(|c| c.draw_text("styled", 72.0, 100.0, Some(&style)).unwrap());
    assert!(pdf.contains("/BaseFont /Courier-BoldOblique"));
    assert!(pdf.contains(" 17 Tf\n72 741.89 Td\n(styled) Tj"));
    assert!(pdf.contains("1 0 1 rg"));
    assert!(pdf.contains("1 0 1 RG"), "underline");
}

#[test]
fn embedded_font_renders_non_latin_text() {
    let font = std::env::var("PDF_TEST_FONT")
        .unwrap_or_else(|_| "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf".into());
    assert!(std::path::Path::new(&font).is_file(), "test font {font} not found; set PDF_TEST_FONT");
    let lib = lib();
    let style = lib.style().unwrap();
    style.set_font_file(&font).unwrap();

    let pdf = one_page(|c| c.draw_text("Ελληνικά", 72.0, 100.0, Some(&style)).unwrap());
    assert!(pdf.contains("/FontFile2"));
}

#[test]
fn textbox_returns_a_byte_offset() {
    let ascii = "hello world ".repeat(40);
    // Same advance widths in Helvetica, but two bytes per accented letter.
    let accented = "héllo wörld ".repeat(40);
    one_page(|c| {
        let draw = |text: &str, height: f32| c.draw_textbox(text, 10.0, 20.0, 100.0, height, None, 0.0).unwrap();
        assert_eq!(draw(&accented, 10_000.0), accented.len(), "everything fits");
        assert_eq!(draw("", 100.0), 0);

        let ascii_end = draw(&ascii, 30.0);
        let accented_end = draw(&accented, 30.0);
        assert!(ascii_end > 0 && ascii_end < ascii.len());
        assert_eq!(accented[..accented_end].chars().count(), ascii_end);
        assert!(accented_end > ascii_end);
    });
}

#[test]
fn images() {
    let jpeg = include_bytes!("data/red-4x3.jpg");
    let pdf = one_page(|c| {
        c.draw_image(&[128; 2 * 5 * 3], 2, 5, false, 10.0, 10.0, 20.0, 50.0).unwrap();
        c.draw_image(jpeg, 4, 3, true, 50.0, 10.0, 40.0, 30.0).unwrap();

        assert!(c.draw_image(jpeg, 0, 0, true, 0.0, 0.0, 1.0, 1.0).is_err(), "zero size");
        assert!(c.draw_image(&[0; 5], 2, 5, false, 0.0, 0.0, 1.0, 1.0).is_err(), "short RGB data");
    });
    assert!(pdf.contains("/Width 2 /Height 5"));
    assert!(pdf.contains("/Width 4 /Height 3"));
    assert!(pdf.contains("/DCTDecode"));
    assert!(pdf.contains("20 0 0 50 10 781.89 cm"));
}

#[test]
fn table_and_link() {
    let lib = lib();
    let table = lib.table(&[100.0, 80.0]).unwrap();
    table.set_header_bg(255, 0, 0).unwrap();
    table.set_alternate_bg(0, 255, 0).unwrap();
    table.set_border(0, 0, 255, 0.5).unwrap();
    table.set_cell_padding(5.0).unwrap();
    for row in [["Name", "Qty"], ["Chai", "3"], ["Chang", "7"]] {
        table.add_row(&row).unwrap();
    }

    let pdf = one_page(|c| {
        c.draw_table(&table, 36.0, 100.0).unwrap();
        c.add_link(10.0, 10.0, 100.0, 20.0, "https://example.com/x").unwrap();
    });
    for cell in ["Name", "Qty", "Chai", "Chang"] {
        assert!(pdf.contains(&format!("({cell}) Tj")), "{cell}");
    }
    assert!(pdf.contains("1 0 0 rg"), "header background");
    assert!(pdf.contains("0 1 0 rg"), "alternate background");
    assert!(pdf.contains("0 0 1 RG"), "border");
    assert!(pdf.contains("/URI (https://example.com/x)"));
}

#[test]
fn encryption() {
    let lib = lib();
    for (aes256, method) in [(true, "/AESV3"), (false, "/AESV2")] {
        let mut doc = lib.document();
        doc.set_security("user", Some("owner"), PERM_PRINT, aes256).unwrap();
        doc.add_page(PAGE_A4.0, PAGE_A4.1).unwrap();
        let pdf = dump(&doc.save_to_memory().unwrap());
        assert!(pdf.contains("/Encrypt"));
        assert!(pdf.contains(method), "{method}");
    }
    let mut doc = lib.document();
    doc.set_security("user", None, PERM_ALL, true).unwrap();
    doc.add_page(PAGE_A4.0, PAGE_A4.1).unwrap();
    assert!(dump(&doc.save_to_memory().unwrap()).contains("/Encrypt"));
}

#[test]
fn merge() {
    let lib = lib();
    let mut doc = lib.document();
    doc.add_page(PAGE_A4.0, PAGE_A4.1).unwrap();
    let page = doc.save_to_memory().unwrap();

    let merger = lib.merger().unwrap();
    merger.add_bytes(&page).unwrap();
    merger.add_bytes(&page).unwrap();
    assert!(dump(&merger.save_to_memory().unwrap()).contains("/Count 2"));

    let path = out_path("merged.pdf");
    merger.save(&path).unwrap();
    assert!(dump(&std::fs::read(&path).unwrap()).contains("/Count 2"));
    std::fs::remove_file(path).unwrap();
}

// One test, because the library keeps a single process-wide error message.
#[test]
fn errors_are_reported() {
    let lib = lib();
    assert!(PdfLibrary::load("/nonexistent/pdfnative.so").is_err());
    assert!(lib.table(&[]).is_err());

    let mut doc = lib.document();
    assert!(doc.set_title("a\0b").is_err());
    let mut canvas = doc.add_page(PAGE_A4.0, PAGE_A4.1).unwrap();
    let err = canvas.draw_text("→", 0.0, 0.0, None).unwrap_err().to_string();
    assert!(err.contains("Windows-1252"), "{err}");
    canvas.close().unwrap();
    let err = canvas.draw_text("x", 0.0, 0.0, None).unwrap_err().to_string();
    assert!(err.contains("Invalid canvas handle"), "{err}");
}
