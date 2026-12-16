//! Named apartment complexes along Lines 1 and 2, with the brand read
//! from their mapped name. scripts/seoul/apartment-sites.py exports every
//! named OSM `landuse=residential` area within 750 m of the K1/K2 tracks,
//! and the `building=apartments` footprints named with a dong number
//! inside each one. `lookup` answers only for a point inside a mapped
//! complex: it never falls back to the nearest one, and a name without a
//! recognised brand stays `None`. Coordinates are those of
//! seoul-buildings.bin: x = (lon - 126.978) * 88400,
//! z = (37.566 - lat) * 110990.
use std::{collections::HashMap, sync::OnceLock};

#[rustfmt::skip]
mod data;

/// A brand or, for older complexes, the builder's company name, as it is
/// written in the complex name. Modern brands win over the legacy company
/// name of the same builder (삼성래미안 is `Raemian`, LG자이 is `Xi`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Brand {
    // Premium lines.
    Acro,
    TheH,
    Summit,
    Lel,
    Trimage,
    // Brands introduced from the late 1990s.
    Raemian,
    Xi,
    Hillstate,
    Prugio,
    EPyeonhan,
    IPark,
    LotteCastle,
    TheSharp,
    Centreville,
    Weve,
    Kkumegreen,
    Forena,
    SkView,
    Desian,
    Harrington,
    Yubora,
    Richeville,
    Brownstone,
    Woonam,
    Hoban,
    Vivaldi,
    Haneulchae,
    Eoullim,
    Starhills,
    SClass,
    Sujain,
    Hometown,
    // Public housing.
    Humansia,
    Jugong,
    // Company names used before brands.
    Booyoung,
    Shindongah,
    Byucksan,
    Keukdong,
    Ssangyong,
    Hanyang,
    Misung,
    Lucky,
    Hanshin,
    Woosung,
    Kyungnam,
    Poonglim,
    Woobang,
    Sunkyung,
    Kolon,
    Hanjin,
    Samik,
    Chunggu,
    Kunyoung,
    Jinro,
    Hyundai,
    Samsung,
    Daewoo,
    Daelim,
    Lg,
    Sk,
    Lotte,
    Taeyoung,
    Hyosung,
    Bando,
    Gyeryong,
    Dongah,
    Doosan,
}

/// How the complex is named. This classifies the name, not a build year.
#[allow(dead_code)] // reported to design work; not read by the renderer yet
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Generation {
    /// A company name such as 현대아파트 or 우성아파트.
    Legacy,
    /// A brand name such as 래미안 or 푸르지오.
    Modern,
    /// A builder's premium line such as 아크로 or 디에이치.
    Premium,
    /// 주공 (Korea National Housing Corporation) and LH 휴먼시아.
    Public,
}

#[allow(dead_code)]
impl Brand {
    pub(super) fn label(self) -> &'static str {
        use Brand::*;
        match self {
            Acro => "아크로",
            TheH => "디에이치",
            Summit => "푸르지오 써밋",
            Lel => "르엘",
            Trimage => "트리마제",
            Raemian => "래미안",
            Xi => "자이",
            Hillstate => "힐스테이트",
            Prugio => "푸르지오",
            EPyeonhan => "e편한세상",
            IPark => "아이파크",
            LotteCastle => "롯데캐슬",
            TheSharp => "더샵",
            Centreville => "센트레빌",
            Weve => "위브",
            Kkumegreen => "꿈에그린",
            Forena => "포레나",
            SkView => "SK VIEW",
            Desian => "데시앙",
            Harrington => "해링턴플레이스",
            Yubora => "유보라",
            Richeville => "리슈빌",
            Brownstone => "브라운스톤",
            Woonam => "우남",
            Hoban => "호반",
            Vivaldi => "비발디",
            Haneulchae => "하늘채",
            Eoullim => "어울림",
            Starhills => "스타힐스",
            SClass => "S-클래스",
            Sujain => "수자인",
            Hometown => "홈타운",
            Humansia => "휴먼시아",
            Jugong => "주공",
            Booyoung => "부영",
            Shindongah => "신동아",
            Byucksan => "벽산",
            Keukdong => "극동",
            Ssangyong => "쌍용",
            Hanyang => "한양",
            Misung => "미성",
            Lucky => "럭키",
            Hanshin => "한신",
            Woosung => "우성",
            Kyungnam => "경남",
            Poonglim => "풍림",
            Woobang => "우방",
            Sunkyung => "선경",
            Kolon => "코오롱",
            Hanjin => "한진",
            Samik => "삼익",
            Chunggu => "청구",
            Kunyoung => "건영",
            Jinro => "진로",
            Hyundai => "현대",
            Samsung => "삼성",
            Daewoo => "대우",
            Daelim => "대림",
            Lg => "LG",
            Sk => "SK",
            Lotte => "롯데",
            Taeyoung => "태영",
            Hyosung => "효성",
            Bando => "반도",
            Gyeryong => "계룡",
            Dongah => "동아",
            Doosan => "두산",
        }
    }
    pub(super) fn generation(self) -> Generation {
        use Brand::*;
        match self {
            Acro | TheH | Summit | Lel | Trimage => Generation::Premium,
            Humansia | Jugong => Generation::Public,
            Raemian | Xi | Hillstate | Prugio | EPyeonhan | IPark | LotteCastle | TheSharp
            | Centreville | Weve | Kkumegreen | Forena | SkView | Desian | Harrington | Yubora
            | Richeville | Brownstone | Woonam | Hoban | Vivaldi | Haneulchae | Eoullim
            | Starhills | SClass | Sujain | Hometown => Generation::Modern,
            _ => Generation::Legacy,
        }
    }
}

type Rings = &'static [&'static [[i16; 2]]];

#[allow(dead_code)] // name, brand, partner and year describe the match
/// One mapped complex. `rings` (outer and inner, even-odd) and dong
/// footprints are whole metres from `centre`.
#[derive(Debug)]
pub(super) struct Site {
    /// The OSM `name:ko`, or `name`.
    pub name: &'static str,
    /// The OSM area, "w<way id>" or "r<relation id>".
    pub osm: &'static str,
    pub brand: Option<Brand>,
    /// A second brand of a joint development (래미안위브, 자이더샵).
    pub partner: Option<Brand>,
    /// Only an OSM `start_date` or `opening_date`.
    pub year: Option<u16>,
    pub centre: [f32; 2],
    /// Square metres.
    pub area: f32,
    rings: Rings,
    dongs: &'static [Dong],
}

/// A `building=apartments` footprint named with a number unique in its complex.
#[derive(Debug)]
pub(super) struct Dong(u16, Rings);

#[derive(Clone, Copy, Debug)]
pub(super) struct Hit {
    pub site: &'static Site,
    /// The 동 number of the footprint containing the point, if mapped.
    pub dong: Option<u16>,
}

impl Site {
    fn contains(&self, x: f32, z: f32) -> bool {
        inside(self.rings, x - self.centre[0], z - self.centre[1])
    }
    fn dong(&self, x: f32, z: f32) -> Option<u16> {
        let (u, v) = (x - self.centre[0], z - self.centre[1]);
        self.dongs.iter().find(|d| inside(d.1, u, v)).map(|d| d.0)
    }
    fn bounds(&self) -> [f32; 4] {
        let mut b = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
        for p in self.rings.iter().flat_map(|r| r.iter()) {
            let (x, z) = (self.centre[0] + p[0] as f32, self.centre[1] + p[1] as f32);
            b = [b[0].min(x), b[1].min(z), b[2].max(x), b[3].max(z)];
        }
        b
    }
}

fn inside(rings: Rings, x: f32, z: f32) -> bool {
    let mut odd = false;
    for ring in rings {
        let mut j = ring.len() - 1;
        for i in 0..ring.len() {
            let (a, b) = (ring[i], ring[j]);
            let (ax, az, bx, bz) = (a[0] as f32, a[1] as f32, b[0] as f32, b[1] as f32);
            if (az > z) != (bz > z) && x < ax + (z - az) * (bx - ax) / (bz - az) {
                odd = !odd;
            }
            j = i;
        }
    }
    odd
}

const CELL: f32 = 128.;

fn grid() -> &'static HashMap<(i32, i32), Vec<u16>> {
    static GRID: OnceLock<HashMap<(i32, i32), Vec<u16>>> = OnceLock::new();
    GRID.get_or_init(|| {
        let mut g: HashMap<(i32, i32), Vec<u16>> = HashMap::new();
        for (n, site) in data::SITES.iter().enumerate() {
            let b = site.bounds();
            let cell = |v: f32| (v / CELL).floor() as i32;
            for i in cell(b[0])..=cell(b[2]) {
                for j in cell(b[1])..=cell(b[3]) {
                    g.entry((i, j)).or_default().push(n as u16);
                }
            }
        }
        g
    })
}

/// The mapped complex containing (x, z), the smallest one where complexes
/// nest, and the dong footprint containing it. `None` outside every
/// mapped complex.
pub(super) fn lookup(x: f32, z: f32) -> Option<Hit> {
    let key = ((x / CELL).floor() as i32, (z / CELL).floor() as i32);
    let site = grid()
        .get(&key)?
        .iter()
        .map(|&n| &data::SITES[n as usize])
        .filter(|s| s.contains(x, z))
        .min_by(|a, b| a.area.total_cmp(&b.area))?;
    Some(Hit {
        site,
        dong: site.dong(x, z),
    })
}

/// Every exported complex, south to north.
#[allow(dead_code)]
pub(super) fn sites() -> &'static [Site] {
    data::SITES
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(name: &str) -> &'static Site {
        sites()
            .iter()
            .find(|s| s.name == name)
            .unwrap_or_else(|| panic!("{name} is not exported"))
    }
    fn mean(ring: &[[i16; 2]], s: &Site) -> (f32, f32) {
        let n = ring.len() as f32;
        let (u, v) = ring
            .iter()
            .fold((0., 0.), |(u, v), p| (u + p[0] as f32, v + p[1] as f32));
        (s.centre[0] + u / n, s.centre[1] + v / n)
    }

    #[test]
    fn complexes_are_unique() {
        assert!(sites().len() > 1000 && sites().len() < u16::MAX as usize);
        let mut ids = std::collections::HashSet::new();
        for s in sites() {
            assert!(ids.insert(s.osm), "{} exported twice", s.osm);
            assert!(s.area >= 2000. && !s.rings.is_empty(), "{}", s.name);
            let mut numbers: Vec<u16> = s.dongs.iter().map(|d| d.0).collect();
            numbers.sort();
            numbers.dedup();
            assert_eq!(numbers.len(), s.dongs.len(), "{} repeats a dong", s.name);
            assert!(s.partner.is_none() || s.brand.is_some() && s.partner != s.brand);
        }
    }

    #[test]
    fn dongs_resolve_to_their_own_complex() {
        let (mut total, mut wrong) = (0, 0);
        for s in sites() {
            for d in s.dongs {
                let (x, z) = mean(d.1[0], s);
                if !inside(d.1, x - s.centre[0], z - s.centre[1]) {
                    continue; // an L-shaped block whose vertex mean is outside
                }
                total += 1;
                match lookup(x, z) {
                    Some(h) if std::ptr::eq(h.site, s) && h.dong == Some(d.0) => {}
                    _ => wrong += 1,
                }
            }
        }
        assert!(total > 5000, "{total}");
        assert!(
            wrong * 200 < total,
            "{wrong} of {total} dongs resolve elsewhere"
        );
    }

    #[test]
    fn known_complexes() {
        for (name, brand, partner) in [
            ("삼성래미안아파트", Some(Brand::Raemian), None),
            ("LG한강자이아파트", Some(Brand::Xi), None),
            ("서초푸르지오써밋 2단지", Some(Brand::Summit), None),
            (
                "쌍용두산위브아파트",
                Some(Brand::Ssangyong),
                Some(Brand::Weve),
            ),
            ("신촌태영데시앙 아파트", Some(Brand::Desian), None),
            ("롯데캐슬엠파이어", Some(Brand::LotteCastle), None),
            // Place names, not brands: 목동 아파트, 대동 아파트.
            ("신목동아파트2단지", None, None),
            ("창동 대동아파트", None, None),
            ("새천년미주아파트", None, None),
            // 호반써밋 is Hoban's line, not 대우 푸르지오 써밋.
            ("호반써밋개봉아파트", Some(Brand::Hoban), None),
            ("구의현대2단지아파트", Some(Brand::Hyundai), None),
            ("당산 삼성래미안", Some(Brand::Raemian), None),
            ("잠실 파크리오", None, None),
        ] {
            let s = named(name);
            assert_eq!((s.brand, s.partner), (brand, partner), "{name}");
        }
        assert_eq!(Brand::Acro.generation(), Generation::Premium);
        assert_eq!(Brand::Hyundai.generation(), Generation::Legacy);
        assert_eq!(Brand::Jugong.generation(), Generation::Public);
    }

    #[test]
    fn nothing_outside_mapped_complexes() {
        // Mid-Han off Yeouido, Seoul Station's tracks and far outside the corridor.
        for (x, z) in [(-4200., 2900.), (-150., 590.), (1.0e6, -1.0e6), (0., 0.)] {
            assert!(lookup(x, z).is_none(), "{x},{z}");
        }
        // A complex edge is not widened toward its neighbours.
        for s in sites().iter().take(400) {
            let b = s.bounds();
            assert!(lookup(b[2] + 0.5, b[3] + 0.5).is_none_or(|h| !std::ptr::eq(h.site, s)));
        }
    }

    #[test]
    fn lookup_is_fast() {
        let t = std::time::Instant::now();
        grid();
        let built = t.elapsed();
        let t = std::time::Instant::now();
        let mut hits = 0;
        for i in 0..200_000 {
            let s = &sites()[i % sites().len()];
            let k = (i / sites().len()) as f32;
            hits += lookup(s.centre[0] + k, s.centre[1] - k).is_some() as usize;
        }
        let spent = t.elapsed();
        assert!(hits > 100_000, "{hits}");
        assert!(built.as_millis() < 500, "{built:?}");
        assert!(spent.as_millis() < 2000, "{spent:?} for 200k lookups");
    }
}
