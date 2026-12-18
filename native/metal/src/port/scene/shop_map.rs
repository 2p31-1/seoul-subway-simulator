//! src/scene/shop-map.ts
use serde::Deserialize;
use std::collections::HashMap;
use std::io::Read;
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ShopKind {
    Cafe,
    Bakery,
    Restaurant,
    Fastfood,
    Bar,
    Market,
    Pharmacy,
    Clinic,
    Bank,
    Beauty,
    Fashion,
    Estate,
    Laundry,
    Retail,
    Service,
}
// Building anchor + storefront_site edge convention. Floor 0 means unreported,
// not a basement. Edge, lateral offset and density are inferred, not surveyed.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct ShopSite {
    pub x: f64,
    pub z: f64,
    pub edge: f64,
    pub offset: f64,
    pub floor: f64,
    pub name: String,
    pub kind: ShopKind,
    pub density: f64,
}
static BY_BLOCK: OnceLock<HashMap<i64, Vec<ShopSite>>> = OnceLock::new();
/// Reads `data/seoul-shops.bin`, which is gzipped JSON. Once it has
/// succeeded, further calls do nothing.
pub fn load_shop_map(file: &[u8]) -> Result<(), String> {
    if BY_BLOCK.get().is_some() {
        return Ok(());
    }
    let mut text = String::new();
    flate2::read::GzDecoder::new(file).read_to_string(&mut text).map_err(|e| e.to_string())?;
    let data: Vec<ShopSite> = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let mut blocks = HashMap::<i64, Vec<ShopSite>>::new();
    for row in data {
        blocks.entry(id(row.x, row.z)).or_default().push(row);
    }
    BY_BLOCK.set(blocks).ok();
    Ok(())
}
fn id(x: f64, z: f64) -> i64 {
    (x * 262144. + z) as i64
}
pub fn shops_at(x: f64, z: f64) -> &'static [ShopSite] {
    BY_BLOCK.get().and_then(|b| b.get(&id(x, z))).map_or(&[], Vec::as_slice)
}
