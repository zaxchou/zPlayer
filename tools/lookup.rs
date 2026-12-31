// Compile with rustc --edition=2024 -Copt-level=z -Cpanic=abort tools/lookup.rs.
// Use the same strings.tsv and driver for both revisions. Measures translation only.
mod settings {
    #[derive(Clone, Copy, PartialEq)]
    pub enum Language {
        Hans,
        Hant,
        English,
    }
}
#[path = "../src/i18n.rs"]
mod tr;
fn main() {
    let mut keys: Vec<_> = include_str!("../src/strings.tsv")
        .lines()
        .map(|l| l.split('\t').next().unwrap())
        .collect();
    keys.extend(["3:39", "song 001.flac", "example.mkv", "第9集", "Ctrl+G"].repeat(24));
    for _ in 0..3 {
        let t = std::time::Instant::now();
        for _ in 0..8000 {
            for &key in &keys {
                std::hint::black_box(settings::Language::English.tr(std::hint::black_box(key)));
            }
        }
        println!(
            "{}ns/lookup",
            t.elapsed().as_nanos() / (8000 * keys.len() as u128)
        );
    }
}
