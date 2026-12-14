//! Runs in its own process so that nothing else holds the library.

use majorsilence_pdf::PdfLibrary;

#[test]
fn dropping_the_last_handle_leaves_the_library_loaded() {
    let path = std::env::var("PDFNATIVE_LIB").expect("PDFNATIVE_LIB must point at pdfnative.so");
    let path = std::fs::canonicalize(path).unwrap();
    for _ in 0..2 {
        let lib = PdfLibrary::load(&path).unwrap();
        let mut doc = lib.document();
        doc.add_page(100.0, 100.0).unwrap();
        doc.save_to_memory().unwrap();
        drop((doc, lib));

        #[cfg(target_os = "linux")]
        assert!(
            std::fs::read_to_string("/proc/self/maps").unwrap().contains(path.to_str().unwrap()),
            "pdfnative was unmapped while its runtime threads are alive"
        );
    }
}
