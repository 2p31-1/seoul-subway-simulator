//! `src/scene/infill.ts`: the building records of Seoul.
use super::seoul_facades::SeoulBlock;
use crate::seoul::city::unzip;

/// The numbers of a record without its outline.
pub fn parse_block(n: &[f64]) -> SeoulBlock {
    let n = |i: usize| n.get(i).copied().unwrap_or(0.);
    SeoulBlock { x: n(0), z: n(1), w: n(2), l: n(3), yaw: n(4), h: n(5), kind: n(6), floors: n(7), number: n(8), outline: None }
}
/// The files are JSON lists of lists of whole numbers, with one more list
/// for an outline. Reading just that takes a tenth of a general parser.
pub fn parse_blocks(json: &[u8]) -> Result<Vec<SeoulBlock>, String> {
    let mut rows = vec![];
    let (mut numbers, mut filled) = ([0f64; 9], 0);
    let mut outline: Option<Vec<f64>> = None;
    let mut depth = 0;
    let mut at = 0;
    let wrong = |at: usize| format!("building records: unexpected byte at {at}");
    while let Some(&byte) = json.get(at) {
        at += 1;
        match byte {
            b'[' => {
                depth += 1;
                match depth {
                    2 => (numbers, filled) = ([0.; 9], 0),
                    3 => outline = Some(Vec::with_capacity(12)),
                    _ => {}
                }
            }
            b']' => {
                if depth == 2 {
                    rows.push(SeoulBlock { outline: outline.take(), ..parse_block(&numbers) });
                }
                depth -= 1;
            }
            b',' | b' ' | b'\n' | b'\r' | b'\t' => {}
            b'-' | b'0'..=b'9' => {
                let negative = byte == b'-';
                let mut n = if negative { 0 } else { (byte - b'0') as i64 };
                while let Some(d @ b'0'..=b'9') = json.get(at) {
                    n = n * 10 + (d - b'0') as i64;
                    at += 1;
                }
                let n = if negative { -n } else { n } as f64;
                match &mut outline {
                    Some(list) if depth == 3 => list.push(n),
                    _ if depth == 2 && filled < 9 => {
                        numbers[filled] = n;
                        filled += 1;
                    }
                    _ => return Err(wrong(at)),
                }
            }
            _ => return Err(wrong(at)),
        }
    }
    if depth == 0 { Ok(rows) } else { Err("building records: cut short".into()) }
}

/// Both inputs have the same footprint schema. Keep one tile index so that
/// buildings follow the same track clearance, ground contact and LOD rules.
pub fn load_seoul_buildings() -> Result<Vec<SeoulBlock>, String> {
    let read = |file: &str| parse_blocks(&unzip(file)?);
    let (blocks, extra) = rayon::join(|| read("./data/seoul-buildings.bin"), || read("./data/seoul-infill.bin"));
    let mut blocks = blocks?;
    blocks.extend(extra?);
    Ok(blocks)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_record_reads_as_json() {
        let data = crate::scene::road_network::tests::data;
        let mut count = 0;
        for file in ["seoul-buildings.bin", "seoul-infill.bin"] {
            let text = data(file);
            let list: Vec<Vec<serde_json::Value>> = serde_json::from_slice(&text).unwrap();
            let blocks = parse_blocks(&text).unwrap();
            assert_eq!(blocks.len(), list.len());
            for (b, row) in blocks.iter().zip(&list) {
                let numbers: Vec<f64> = row.iter().take(9).map(|v| v.as_f64().unwrap()).collect();
                let outline = row.get(9).map(|v| v.as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect());
                assert_eq!(*b, SeoulBlock { outline, ..parse_block(&numbers) });
            }
            count += blocks.len();
        }
        assert_eq!(count, 306054);
        assert!(parse_blocks(b"[[1,2").is_err() && parse_blocks(b"[[1.5]]").is_err());
    }
}
