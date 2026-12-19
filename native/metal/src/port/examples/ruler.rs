//! Widths of text as the app measures them, for scripts/port/ruler.mjs.
//! Each line of the input is `[font, text, align, baseline, spacing]`, each
//! line of the output the seven numbers of `context::measure` or null.
use seoul_canvas::context::measure;
use std::io::{BufRead, Write};

fn main() {
    let mut out = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines() {
        let (font, text, align, baseline, spacing): (String, String, u8, u8, f64) = serde_json::from_str(&line.unwrap()).unwrap();
        writeln!(out, "{}", serde_json::json!(measure(&font, &text, align, baseline, spacing))).unwrap();
        out.flush().unwrap();
    }
}
