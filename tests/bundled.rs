//! Makes a PDF with the library `load_bundled` finds.

use majorsilence_pdf::{PdfLibrary, PAGE_A4};

#[test]
fn bundled_library_makes_a_pdf() {
    let lib = PdfLibrary::load_bundled().unwrap();
    let mut doc = lib.document();
    doc.add_page(PAGE_A4.0, PAGE_A4.1).unwrap().close().unwrap();
    let path = std::env::temp_dir().join(format!("majorsilence-pdf-bundled-{}.pdf", std::process::id()));
    doc.save(&path).unwrap();
    assert!(std::fs::read(&path).unwrap().starts_with(b"%PDF-"));
    std::fs::remove_file(path).unwrap();
}
