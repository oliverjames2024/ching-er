//! Writes the sample PDFs: `cargo run -p ching-pdf --release --example samples -- target/pdf-samples`.

use ching_pdf::{Paper, reading_pdf, samples};
use iching::{Library, Translation};

fn main() {
    let dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/pdf-samples".into());
    std::fs::create_dir_all(&dir).unwrap();
    let lib = Library::bundled();
    for (name, values, q, notes) in samples::all() {
        let r = samples::reading(values, q, notes);
        for (tr, suffix) in [(Translation::Wilhelm, ""), (Translation::Legge, "-legge")] {
            if tr == Translation::Legge && !matches!(name, "k1-one" | "k4-four") {
                continue;
            }
            let pdf = reading_pdf(&r, lib, tr, 0, Paper::A4).expect("pdf");
            let path = format!("{dir}/{name}{suffix}.pdf");
            std::fs::write(&path, &pdf).unwrap();
            println!("{path} {} bytes", pdf.len());
        }
    }
    let r = samples::reading([7, 8, 8, 6, 7, 8], samples::SHORT, "");
    let pdf = reading_pdf(&r, lib, Translation::Wilhelm, 0, Paper::Letter).unwrap();
    std::fs::write(format!("{dir}/k1-letter.pdf"), pdf).unwrap();
}
