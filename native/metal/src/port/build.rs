//! Packs the map around the lines into the program. The files of
//! `public/data` are gzipped JSON, whose reading would take most of the
//! loading time. `seoul/pack.rs` is the reader and describes each layout.
use std::io::Read;
use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let out = std::env::var("OUT_DIR").unwrap();
    let write = |name: &str, bytes: Vec<u8>| std::fs::write(Path::new(&out).join(name), bytes).unwrap();
    let (streets, towers) = streets(&source("streets"));
    write("streets.pack", streets);
    write("towers.pack", towers);
    write("yards.pack", yards(&source("yards")));
    write("dem.pack", heights(&source("dem")));
    write("cover.pack", cover(&source("cover")));
}
fn source(name: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../../../public/data/seoul-{name}.bin"));
    println!("cargo:rerun-if-changed={}", path.display());
    let file = std::fs::File::open(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut out = vec![];
    flate2::read::MultiGzDecoder::new(file).read_to_end(&mut out).unwrap();
    out
}

/// The JSON the scripts in scripts/seoul write: no spaces that matter, no
/// escapes but `\u`, no exponents and at most one decimal. Anything else stops the
/// build rather than changing a value.
struct Json<'a>(&'a [u8], usize);
impl Json<'_> {
    fn peek(&mut self) -> u8 {
        while self.0[self.1].is_ascii_whitespace() {
            self.1 += 1;
        }
        self.0[self.1]
    }
    fn eat(&mut self, byte: u8) -> bool {
        let found = self.peek() == byte;
        self.1 += usize::from(found);
        found
    }
    fn expect(&mut self, byte: u8) {
        assert!(self.eat(byte), "{:?} expected at byte {}", byte as char, self.1);
    }
    /// The items of a list or object, up to its closing bracket.
    fn each(&mut self, open: u8, close: u8, mut item: impl FnMut(&mut Self)) {
        self.expect(open);
        if self.eat(close) {
            return;
        }
        loop {
            item(self);
            if self.eat(close) {
                return;
            }
            self.expect(b',');
        }
    }
    fn list(&mut self, item: impl FnMut(&mut Self)) {
        self.each(b'[', b']', item);
    }
    /// Values by `"i,j"`.
    fn tiles(&mut self, mut item: impl FnMut(&mut Self, [i16; 2])) {
        self.each(b'{', b'}', |s| {
            let key = cell(&s.text());
            s.expect(b':');
            item(s, key);
        });
    }
    /// ASCII with other letters as `\uXXXX`.
    fn text(&mut self) -> String {
        self.expect(b'"');
        let mut out = String::new();
        loop {
            let byte = self.0[self.1];
            self.1 += 1;
            match byte {
                b'"' => return out,
                b'\\' => {
                    assert!(self.0[self.1] == b'u', "escape at byte {}", self.1);
                    let code = std::str::from_utf8(&self.0[self.1 + 1..self.1 + 5]).unwrap();
                    out.push(char::from_u32(u32::from_str_radix(code, 16).unwrap()).expect("no surrogates"));
                    self.1 += 5;
                }
                _ => {
                    assert!(byte.is_ascii(), "byte {byte} in a text");
                    out.push(byte.into());
                }
            }
        }
    }
    /// A number in tenths.
    fn tenths(&mut self) -> i32 {
        let negative = self.eat(b'-');
        let (start, mut value) = (self.1, 0i32);
        let digits = |s: &mut Self, value: &mut i32| {
            while s.0[s.1].is_ascii_digit() {
                *value = value.checked_mul(10).unwrap() + i32::from(s.0[s.1] - b'0');
                s.1 += 1;
            }
        };
        digits(self, &mut value);
        assert!(self.1 > start, "number expected at byte {start}");
        if self.0[self.1] == b'.' {
            let point = self.1;
            self.1 += 1;
            digits(self, &mut value);
            assert!(self.1 == point + 2, "one decimal expected at byte {point}");
        } else {
            value = value.checked_mul(10).unwrap();
        }
        assert!(!matches!(self.0[self.1], b'e' | b'E'), "exponent at byte {}", self.1);
        // A road end at -0 would differ from the one at 0.
        assert!(!(negative && value == 0), "negative zero at byte {start}");
        if negative { -value } else { value }
    }
    fn whole<T: TryFrom<i32>>(&mut self) -> T {
        let v = self.tenths();
        assert!(v % 10 == 0, "whole number expected before byte {}", self.1);
        fit(v / 10)
    }
    fn end(&mut self) {
        assert!(self.0[self.1..].iter().all(u8::is_ascii_whitespace), "text after the end");
    }
}
fn fit<T: TryFrom<i32>>(v: i32) -> T {
    T::try_from(v).unwrap_or_else(|_| panic!("{v} does not fit"))
}
fn cell(name: &str) -> [i16; 2] {
    let (i, j) = name.split_once(',').unwrap_or_else(|| panic!("tile {name}"));
    [i.parse().unwrap(), j.parse().unwrap()]
}
fn put<const N: usize>(out: &mut Vec<u8>, bytes: [u8; N]) {
    out.extend_from_slice(&bytes);
}
fn put_cell(out: &mut Vec<u8>, [i, j]: [i16; 2]) {
    put(out, i.to_le_bytes());
    put(out, j.to_le_bytes());
}
fn put_count(out: &mut Vec<u8>, n: usize) {
    put(out, u32::try_from(n).unwrap().to_le_bytes());
}

const BLOCK: usize = 64;
/// The number of a name, 0 for none.
fn name(names: &mut Vec<String>, known: &mut std::collections::HashMap<String, u16>, text: &str) -> u16 {
    if text.is_empty() {
        return 0;
    }
    *known.entry(text.to_string()).or_insert_with(|| {
        names.push(text.to_string());
        u16::try_from(names.len()).unwrap()
    })
}
fn streets(text: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let (mut cells, mut starts, mut rows) = (vec![], vec![], vec![]);
    let (mut names, mut known) = (vec![], std::collections::HashMap::new());
    let (mut count, mut tiles) = (0usize, 0);
    let mut json = Json(text, 0);
    json.expect(b'[');
    json.tiles(|s, key| {
        let first = count;
        s.list(|s| {
            if count.is_multiple_of(BLOCK) {
                starts.push(rows.len());
            }
            count += 1;
            road(s, &mut rows, &mut |text| name(&mut names, &mut known, text));
        });
        put_cell(&mut cells, key);
        put_count(&mut cells, count - first);
        tiles += 1;
    });
    let mut out = vec![];
    for n in [tiles, count, names.len()] {
        put_count(&mut out, n);
    }
    out.extend(cells);
    for start in starts {
        put_count(&mut out, start);
    }
    for name in &names {
        out.push(u8::try_from(name.len()).unwrap());
        out.extend(name.as_bytes());
    }
    out.extend(rows);

    json.expect(b',');
    let towers = grid(&mut json, |s, out| {
        s.expect(b'[');
        for k in 0..6 {
            if k > 0 {
                s.expect(b',');
            }
            match k {
                0 | 1 => put(out, s.whole::<i32>().to_le_bytes()),
                4 => put(out, s.whole::<i16>().to_le_bytes()),
                _ => out.push(s.whole()),
            }
        }
        s.expect(b']');
    });
    json.expect(b']');
    json.end();
    (out, towers)
}
/// One row of roads.py, of 9, 14, 16, 22, 24 or 25 columns.
fn road(s: &mut Json, out: &mut Vec<u8>, name: &mut dyn FnMut(&str) -> u16) {
    let mut n = [0i32; 22];
    let (mut columns, mut names, mut divided) = (0, [0u16; 2], false);
    s.list(|s| {
        match columns {
            0..4 => n[columns] = s.tenths(),
            4..22 => n[columns] = s.whole(),
            22 | 23 => names[columns - 22] = name(&s.text()),
            24 => divided = s.whole::<i32>() != 0,
            _ => panic!("column {columns} of a road"),
        }
        columns += 1;
    });
    let detail = match columns {
        9 => 0,
        14 => 1,
        16 => 2,
        22 => 3,
        24 | 25 => 4,
        _ => panic!("road with {columns} columns"),
    };
    let flag = |v: i32| -> u8 {
        assert!(v == 0 || v == 1, "flag {v}");
        v as u8
    };
    let small = |v: i32| -> u8 {
        assert!((0..16).contains(&v), "{v} lanes");
        v as u8
    };
    assert!((0..4).contains(&n[11]), "crossing {}", n[11]);
    put(out, n[0].to_le_bytes());
    put(out, n[1].to_le_bytes());
    put(out, fit::<i16>(n[2] - n[0]).to_le_bytes());
    put(out, fit::<i16>(n[3] - n[1]).to_le_bytes());
    out.push(fit(n[4]));
    out.push(detail);
    out.push(flag(n[5]) | flag(n[8]) << 1 | u8::from(divided) << 2 | flag(n[21]) << 3 | (n[11] as u8) << 4);
    out.push(small(n[6]) | small(n[7]) << 4);
    if detail >= 1 {
        put(out, fit::<u16>(n[9]).to_le_bytes());
        put(out, n[10].to_le_bytes());
        put(out, fit::<i8>(n[12]).to_le_bytes());
        put(out, fit::<i8>(n[13]).to_le_bytes());
    }
    if detail >= 2 {
        out.extend([fit::<u8>(n[14]), fit(n[15])]);
    }
    if detail >= 3 {
        out.extend([fit::<u8>(n[16]), fit(n[17])]);
        put(out, fit::<u16>(n[18]).to_le_bytes());
        out.push(fit(n[19]));
        put(out, n[20].to_le_bytes());
    }
    if detail >= 4 {
        put(out, names[0].to_le_bytes());
        put(out, names[1].to_le_bytes());
    }
}
/// Rows by cell: the number of cells, then each cell with its rows.
fn grid(s: &mut Json, mut row: impl FnMut(&mut Json, &mut Vec<u8>)) -> Vec<u8> {
    let (mut out, mut tiles) = (vec![0; 4], 0u32);
    s.tiles(|s, key| {
        let (mut rows, mut count) = (vec![], 0);
        s.list(|s| {
            row(s, &mut rows);
            count += 1;
        });
        put_cell(&mut out, key);
        put_count(&mut out, count);
        out.extend(rows);
        tiles += 1;
    });
    out[..4].copy_from_slice(&tiles.to_le_bytes());
    out
}
fn yards(text: &[u8]) -> Vec<u8> {
    let mut json = Json(text, 0);
    let out = grid(&mut json, |s, out| {
        let (mut n, mut columns) = ([0i32; 4], 0);
        s.list(|s| {
            n[columns] = s.tenths();
            columns += 1;
        });
        assert!(columns == 4, "side track with {columns} columns");
        put(out, n[0].to_le_bytes());
        put(out, n[1].to_le_bytes());
        put(out, fit::<i16>(n[2] - n[0]).to_le_bytes());
        put(out, fit::<i16>(n[3] - n[1]).to_le_bytes());
    });
    json.end();
    out
}
/// 65 × 65 heights in metres for every tile.
fn heights(text: &[u8]) -> Vec<u8> {
    let (mut json, mut out) = (Json(text, 0), vec![]);
    json.tiles(|s, key| {
        put_cell(&mut out, key);
        let mut count = 0;
        s.list(|s| {
            put(&mut out, s.whole::<i16>().to_le_bytes());
            count += 1;
        });
        assert!(count == 65 * 65, "{count} heights");
    });
    json.end();
    out
}
/// The land cover as runs, so that a tile unpacks on its own.
fn cover(data: &[u8]) -> Vec<u8> {
    let n = u32::from_le_bytes(data[..4].try_into().unwrap()) as usize;
    let (mut names, mut json) = (vec![], Json(&data[4..4 + n], 0));
    json.list(|s| names.push(cell(&s.text())));
    json.end();
    let cells = &data[4 + n..];
    assert!(cells.len() == names.len() * 65536, "land cover size");
    let mut out = vec![];
    for (name, tile) in names.iter().zip(cells.chunks_exact(65536)) {
        let (mut runs, mut at) = (vec![], 0);
        while at < tile.len() {
            let class = tile[at];
            assert!(class < 8, "class {class}");
            // 1 to 31 cells in one byte, up to 287 in two.
            let run = tile[at..].iter().take(287).take_while(|c| **c == class).count();
            if run < 32 {
                runs.push(class << 5 | (run - 1) as u8);
            } else {
                runs.extend([class << 5 | 31, (run - 32) as u8]);
            }
            at += run;
        }
        put_cell(&mut out, *name);
        put_count(&mut out, runs.len());
        out.extend(runs);
    }
    out
}
