use super::*;

#[test]
fn south_platforms_cover_every_bay_in_both_directions() {
    let mut runs = 0;
    for route in Route::catalog() {
        for stop in &route.stops {
            let (roof, bays) = match (route.code.as_str(), stop.code.as_str()) {
                ("Kd", "K250") => (0x827e7b, 26),
                ("Kd", "K253") => ((88 << 24) | 0x7abc83, 26),
                ("Kh", "K418") => (0x827d78, 18),
                _ => continue,
            };
            runs += 1;
            let mut m = Mesh::default();
            station(&mut m, &route, stop);
            let bubal = bubal::matches(&route, stop);
            let start = ((stop.d - stop.length * 0.5) / 5.).round() * 5.;
            // Inspect the actual mesh, not just the station's declared length.
            // Each header and roof panel must bridge both ends of its bay.
            let mut panels = Vec::new();
            for quad in m.vertices.chunks_exact(4) {
                let words: &[u32] = bytemuck::cast_slice(quad);
                let color = words[6];
                if color == roof || color == 0xc4c8c8 {
                    let p: [Vec3; 4] = std::array::from_fn(|i| {
                        Vec3::from_slice(bytemuck::cast_slice(std::slice::from_ref(&quad[i])))
                    });
                    panels.push((color, p));
                }
            }
            for i in 0..bays {
                let d = start + i as f32 * 5.;
                let f = route.sample(d);
                let g = route.sample(d + 5.);
                assert!(!f.tunnel && !g.tunnel);
                for k in 0..if bubal { 4 } else { 2 } {
                    let side = if k == 0 { -f.side } else { f.side };
                    let (edge, s) = if bubal {
                        let (x, s) = bubal::face(f, k);
                        let outer = bubal::outer(f, stop, d);
                        let rail = if k < 2 { f } else { outer };
                        let axis = rail.at(track_axis(rail, k % 2), 0., 0.);
                        assert!(axis.distance(f.at(x - s * 1.61, 0., 0.)) < 0.02);
                        let (y, t) = bubal::face(f, (k + 2) % 4);
                        assert!(
                            (x + s * bubal::HALF_DECK - y - t * bubal::HALF_DECK).abs() < 0.001
                        );
                        (x, s)
                    } else {
                        (track_axis(f, k) + side * 1.61, side)
                    };
                    for color in [roof, 0xc4c8c8] {
                        let covered = panels.iter().any(|(c, p)| {
                            if *c != color {
                                return false;
                            }
                            let reaches = |a: Frame| {
                                p.iter().any(|v| {
                                    let delta = *v - a.p;
                                    let inset = (delta.dot(a.r) - edge) * s;
                                    delta.dot(a.f).abs() < 0.02
                                        && if color == roof {
                                            (1.0..3.5).contains(&inset) && delta.dot(a.up) > 5.
                                        } else {
                                            // Both header skins sit 10 cm off the PSD axis.
                                            ((inset - 0.16).abs() - 0.10).abs() < 0.02
                                                && delta.dot(a.up) > 3.85
                                        }
                                })
                            };
                            reaches(f) && reaches(g)
                        });
                        assert!(
                            covered,
                            "{} dir {} bay {i} face {k} color {color:x}",
                            stop.code, route.dir
                        );
                    }
                }
            }
        }
    }
    assert_eq!(runs, 6);
}
