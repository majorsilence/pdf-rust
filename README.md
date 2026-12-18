# Majorsilence PDF — Rust Wrapper

Create PDF documents in-process with the Majorsilence PDF `pdfnative` library: text and fonts, shapes, images, tables, links, encryption and merging. No .NET runtime is needed.

```toml
[dependencies]
majorsilence-pdf = { git = "https://github.com/majorsilence/pdf-rust" }
```

```rust
use majorsilence_pdf::{PdfLibrary, PAGE_A4};

let lib = PdfLibrary::load_bundled()?; // once per process

let mut doc = lib.document();
let style = lib.style()?;
style.set_size(24.0)?;

let mut canvas = doc.add_page(PAGE_A4.0, PAGE_A4.1)?;
canvas.draw_text("Hello, PDF!", 72.0, 80.0, Some(&style))?;
canvas.close()?;

doc.save("hello.pdf")?;
```

More in [`examples`](examples).

## The native library

The `pdfnative` library is downloaded when the crate is built, from the matching [Reporting release](https://github.com/majorsilence/Reporting/releases), and checked against a checksum in the crate. `PdfLibrary::load_bundled` finds it. There are libraries for Linux (x64 and arm64, glibc), macOS (Intel and Apple silicon) and Windows (x64 and arm64).

To build without the download, set `PDFNATIVE_LIB` to your own copy, or turn the feature off with `default-features = false` and use `PdfLibrary::load` with a path.

**Shipping your program:** the downloaded library stays in Cargo's target directory. Copy the directory `PdfLibrary::bundled_dir()` returns next to your executable, as `native`; `load_bundled` looks there first.

On Linux the library needs glibc 2.34 or later (Ubuntu 22.04, Debian 12, RHEL 9) and ICU: `apt-get install libicu-dev`. Without ICU the process is terminated on first use; if you cannot install it, set `DOTNET_SYSTEM_GLOBALIZATION_INVARIANT=1` in the environment before starting it.

## License

Your choice of MIT, Apache 2.0 or BSD-3-Clause; see the `LICENSE-*` files.
