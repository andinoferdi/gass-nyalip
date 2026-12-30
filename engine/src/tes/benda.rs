//! What is built from code: strips of road, the cars, and everything beside the road.
use crate::armada::ARMADA;
use crate::build::bentuk::ID;
use crate::build::jalur::{jalur, rencana};
use crate::build::jembatan::water;
use crate::build::land::{Land, SEA};
use crate::build::model::daftar;
use crate::build::raise::{Lain, Titik};
use crate::car::wagon;
use crate::ground::natural;
use crate::math::*;
use crate::mobil::{BAGIAN, HATCH, MPV, SKALA, SUDUT, bagian, kepala};
use crate::mutu::{Mutu, PENUH, PONSEL, RINGAN};
use crate::orang;
use crate::run_coast::coast;
use crate::see::{Jarak, See, Sheet, versi};
use crate::tubuh;
use crate::world::{Path, RHW, profile, use_run};
use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::rc::Rc;

#[test]
fn distant_road_strips_share_seam_vertices_and_include_the_final_partial_row() {
    let (rows, cols) = (63, 19);
    let mut v = vec![0f32; rows * cols * 12];
    for i in 0..rows * cols {
        v[i * 12] = (i % cols) as f32;
        v[i * 12 + 1] = (i / cols) as f32;
    }
    for flip in [false, true] {
        let full = Sheet::new(rows, cols, flip, &v, 1);
        let far = Sheet::new(rows, cols, flip, &v, 6);
        let collect = |sheet: &Sheet, start: usize, end: usize| {
            let mut used = HashSet::new();
            let n = sheet.draw(|_, _, _, _| true, start, end, &mut |count, first| {
                used.extend(&sheet.index[first as usize..(first + count) as usize]);
            });
            assert_eq!(n, (end - start) * (cols - 1) * 2);
            used
        };
        let (near, beyond) = (collect(&full, 0, 48), collect(&far, 8, far.rows));
        for x in 0..cols {
            let has = |l: &HashSet<u32>, row: usize| l.contains(&((row * cols + x) as u32));
            assert!(has(&near, 48) && has(&beyond, 48));
            assert!(has(&beyond, rows - 1));
        }
        assert_eq!(beyond.len(), 4 * cols);
    }
    let mut see = See::default();
    see.camera([0.0; 3], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0], 1.0, 1.0, 1080.0);
    assert!(see.ball(104.0, 100.0, 0.0, 0.1));
    assert!(!see.ball(124.0, 100.0, 0.0, 0.1));
    for vehicle in ARMADA {
        let radius = vehicle.radius_gambar();
        // Keep the rider or load visible even after the centre leaves the screen.
        assert!(see.ball(109., 100., 0., radius));
        assert!(!see.ball(0., -6., 0., radius));
    }
}

/// The file the two drivers come in is what the engine takes it for: whole, and laid on the very points the crash moves (tubuh.rs), or arms and legs would tear away from them.
#[test]
fn the_two_drivers_sit_where_their_joints_are() {
    let b = include_bytes!("../../../public/drive/orang.bin");
    let isi = orang::kepala(b).expect("the drivers can be read");
    assert!(orang::kepala(&b[..b.len() / 2]).is_none(), "half a file is not taken for a whole one");
    for (i, u) in [&MPV, &HATCH].into_iter().enumerate() {
        let joints = tubuh::duduk(u, 0.0);
        for (k, (a, b)) in isi.titik[i].iter().zip(joints).enumerate() {
            assert!(hypot(&sub(*a, b)) < 0.002, "joint {k}: {a:.3?}, not {b:.3?}");
        }
        let [l, r]: [V3; 2] = [isi.titik[i][tubuh::TITIK], isi.titik[i][tubuh::TITIK + 1]];
        assert!((hypot(&sub(l, r)) - 0.063).abs() < 0.008 && hypot(&sub(mul(add(l, r), 0.5), joints[tubuh::D])) < 0.12, "eyes {l:.3?} {r:.3?}");
        for q in isi.bentuk[i] {
            let index: Vec<usize> = b[q.ioff..q.ioff + q.ni * 2].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]]) as usize).collect();
            assert!(q.ni % 3 == 0 && index.iter().all(|&k| k < q.n));
            let (mut kinds, mut bones) = (BTreeSet::new(), BTreeSet::new());
            for c in b[q.off..q.off + q.n * orang::SUDUT].chunks_exact(orang::SUDUT) {
                let p = [0, 1, 2].map(|i| i16::from_le_bytes([c[i * 2], c[i * 2 + 1]]) as f64 / 32767.0 * SKALA);
                // he keeps inside the car, but for nothing
                assert!(p[0].abs() < u.setengah[0] - 0.06 && p[2] < u.atap - 0.03 && p[2] > 0.15, "{p:.3?}");
                assert_eq!(c[20..24].iter().map(|&w| w as u32).sum::<u32>(), 255);
                bones.extend(c[16..20].iter().zip(&c[20..24]).filter(|q| *q.1 > 0).map(|q| *q.0));
                kinds.insert(c[24]);
            }
            assert_eq!(bones.len(), orang::TULANG, "every bone carries something");
            // skin, shirt, trousers, hair, eyes, shoes, belt, brows, and one of them a moustache
            assert_eq!(kinds.len(), 8 + i);
        }
        assert!(isi.bentuk[i][0].ni > 3 * isi.bentuk[i][1].ni, "the plain form is plainer");
    }
}

/// The file the three cars come in is what the engine takes it for: its meshes are whole, and as big as the numbers the ride, the wheels and the shade under the car go by.
#[test]
fn the_three_cars_are_as_big_as_the_ride_believes() {
    let b = include_bytes!("../../../public/drive/mobil.bin");
    let isi = kepala(b).expect("the cars can be read");
    assert!(kepala(&b[..b.len() / 2]).is_none(), "half a file is not taken for a whole one");
    for (u, bentuk) in crate::mobil::MOBIL.into_iter().zip(isi) {
        for (tingkat, [body, glass]) in bentuk.into_iter().enumerate() {
            let mut lo = [9.0f64; 3];
            let mut hi = [-9.0f64; 3];
            let mut wheel = [[9.0f64, -9.0]; 2];
            let mut parts = BTreeSet::new();
            let mut kotak = [[[9.0f64; 3], [-9.0f64; 3]]; BAGIAN];
            for q in [body, glass] {
                let index: Vec<usize> = b[q.ioff..q.ioff + q.ni * 2].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]]) as usize).collect();
                assert!(index.iter().all(|&k| k < q.n) && q.ni % 3 == 0);
                let place = |k: usize| {
                    [0, 1, 2].map(|i| i16::from_le_bytes([b[q.off + k * SUDUT + i * 2], b[q.off + k * SUDUT + i * 2 + 1]]) as f64 / 32767.0 * SKALA)
                };
                for k in 0..q.n {
                    let p = place(k);
                    let [kind, part] = [12, 13].map(|i| b[q.off + k * SUDUT + i] as usize);
                    assert!(part < BAGIAN);
                    parts.insert(part);
                    kotak[part] = [[0, 1, 2].map(|i| min(kotak[part][0][i], p[i])), [0, 1, 2].map(|i| max(kotak[part][1][i], p[i]))];
                    // the mirrors and the aerial stand out from the body
                    if part < 14 && p[2] < u.atap + 0.02 {
                        lo = [0, 1, 2].map(|i| min(lo[i], p[i]));
                        hi = [0, 1, 2].map(|i| max(hi[i], p[i]));
                    }
                    if kind == 1 {
                        // a corner of a tyre
                        let i = (part - bagian::FL) / 2;
                        let r = hypot(&[p[1] - [u.sumbu, -u.sumbu][i], p[2] - u.roda]);
                        assert!(r < u.roda + 0.004 && r > u.velg - 0.02, "{r}");
                        wheel[i] = [min(wheel[i][0], p[0].abs()), max(wheel[i][1], p[0].abs())];
                    }
                }
                // nothing thinner than a hair: the middle of each triangle is where its corners are
                assert!(index.chunks_exact(3).all(|t| t[0] != t[1] && t[1] != t[2] && t[0] != t[2]));
            }
            assert_eq!(parts.len(), BAGIAN, "every part is there in form {tingkat}");
            // what can come off is as big as rusak.rs takes it for
            for b in (1..BAGIAN).filter(|&b| b != bagian::STIR && tingkat == 0) {
                for (a, c) in kotak[b].iter().flatten().zip(u.kotak[b].iter().flatten()) {
                    assert!((a - c).abs() < 0.02, "part {b}: {:.3?}, not {:.3?}", kotak[b], u.kotak[b]);
                }
            }
            let [w, l] = u.setengah;
            assert!((hi[0] - w).abs() < 0.03 && (lo[0] + w).abs() < 0.03, "width {} {}", lo[0], hi[0]);
            assert!(((hi[1] - lo[1]) / 2.0 - l).abs() < 0.03, "length {} {}", lo[1], hi[1]);
            assert!((hi[2] - u.atap).abs() < 0.03, "roof {}", hi[2]);
            for [a, b] in wheel {
                assert!(((a + b) / 2.0 - u.jejak).abs() < 0.01, "track {a} {b}");
            }
            assert!(lo[2] > -0.005 && lo[2] < 0.02, "it stands on the road: {}", lo[2]);
        }
        assert!(bentuk[0][0].ni > 3 * bentuk[1][0].ni, "the plain form is plainer");
    }
}

#[test]
fn traffic_includes_both_a_full_height_mpv_and_a_cargo_bed() {
    for pickup in [true, false] {
        let (v, i) = wagon(pickup, 0);
        assert!(v.iter().all(|x| x.is_finite()) && i.iter().all(|&n| 10 * (n as usize) < v.len()));
        let (mut rear, mut cab) = (0f32, 0f32);
        for c in v.chunks_exact(10) {
            if c[1] < -0.75 {
                rear = rear.max(c[2]);
            }
            if c[1].abs() < 0.31 {
                cab = cab.max(c[2]);
            }
        }
        assert!(cab > 1.6 && if pickup { rear < 1.54 } else { rear > 1.6 }, "cab {cab}, rear {rear}");
    }
}

#[test]
fn family_car_keeps_its_wheels_and_outline_as_distance_increases() {
    let mut previous = usize::MAX;
    for l in 0..=2 {
        let (v, i) = wagon(false, l);
        assert!(i.len() < previous && !i.is_empty() && i.iter().all(|&n| 10 * (n as usize) < v.len()));
        previous = i.len();
        assert!(v.iter().all(|x| x.is_finite()));
        let radius = ARMADA[0].radius_gambar() as f32;
        assert!(v.chunks_exact(10).all(|p| p[0] * p[0] + p[1] * p[1] + p[2] * p[2] <= radius * radius));
        for axle in [1.36f32, -1.32] {
            for side in [-1., 1.] {
                assert!(v.chunks_exact(10).any(|p| p[6] == 1. && p[0] * side > 0.6 && (p[1] - axle).abs() < 0.11 && p[2] < 0.02));
            }
        }
    }
    assert!(previous / 3 < 2000);
}

/// Names of things that may reach over the road, or are looked at elsewhere.
fn near_road(key: &str) -> bool {
    ["rumah", "rumahB", "rumahC", "limas", "warung", "ronda", "ikan", "gang", "jukungD", "motor5", "patok", "akses", "selokan", "tpi", "ekska"]
        .contains(&key)
        || key.len() > 4 && key.starts_with("arah")
}
#[test]
fn the_roadside_has_valid_near_and_far_meshes_clear_shoulders_and_boats_in_water() {
    use_run(coast());
    let path = Rc::new(Path::new());
    let land = Land::new(path.clone());
    let plan = rencana(&path, &land);
    let near = |s: f64, u: f64, k: f64, t: Option<f64>, dz: f64, _: Lain| Titik {
        s,
        u,
        k,
        t: t.unwrap_or(f64::NAN),
        z: path.at(s).z + profile(s, u, None) + dz,
        ..Titik::default()
    };
    let groups = RefCell::new(HashMap::<String, Vec<Titik>>::new());
    jalur(&near, &mut |key, rows, _| drop(groups.borrow_mut().insert(key.into(), rows)), &path, &land, &plan);
    let groups = groups.into_inner();
    let models: HashMap<_, _> = daftar().into_iter().map(|m| (m.nama.clone(), m)).collect();
    // Moving traffic uses the same library as the vehicles parked on the verge.
    let traffic: BTreeSet<&str> = ARMADA.iter().map(|a| a.nama).filter(|n| !n.is_empty()).collect();
    for key in groups.keys().map(String::as_str).chain(traffic.iter().copied()).collect::<BTreeSet<_>>() {
        let model = models.get(key).unwrap_or_else(|| panic!("no model {key}"));
        let mesh = (model.f)(0);
        let mesh_n = mesh.i.borrow().len();
        for l in 0..=model.sifat.lod.len() {
            let m = (model.f)(l);
            let (v, i) = (m.v.borrow(), m.i.borrow());
            assert!(m.n() > 0 && v.len() == m.n() * 10 && v.iter().all(|x| x.is_finite()), "{key}");
            assert!(!i.is_empty() && i.len() % 3 == 0 && i.iter().all(|&q| (q as usize) < m.n()), "{key}");
            if traffic.contains(key) {
                let has: HashSet<i64> = v.chunks_exact(10).map(|c| (c[8] + 0.002).floor() as i64 % 100).collect();
                for id in [ID.otomotif, ID.ban, ID.lensa] {
                    assert!(has.contains(&(id as i64)), "{key} material {id}");
                }
                assert!(l == 0 || i.len() < mesh_n, "{key}");
                let radius = ARMADA.iter().find(|a| a.nama == key).unwrap().radius_gambar();
                assert!(
                    v.chunks_exact(10).all(|p| p[0] * p[0] + p[1] * p[1] + p[2] * p[2] <= radius * radius),
                    "{key} LOD {l} outside camera bounds"
                );
                if l == 2 {
                    assert!(i.len() * 6 < mesh_n, "{key} distant geometry too heavy");
                }
            }
        }
        let v = mesh.v.borrow();
        for q in groups.get(key).into_iter().flatten() {
            assert!(q.z.is_finite(), "{key}");
            if key.starts_with("jukung") && key.as_bytes().get(6).is_some_and(u8::is_ascii_digit) {
                assert!(land.wide(q.x, q.y) < SEA && q.z > SEA);
                continue;
            }
            if key == "gapura" {
                assert!(v.chunks_exact(10).all(|c| c[2] > 5.0 || c[0].abs() > RHW));
                continue;
            }
            assert!(q.u.abs() > RHW, "{key}");
            // Check the entire footprint, even for the overhanging eaves.
            if !traffic.contains(key) && !near_road(key) {
                continue;
            }
            let yaw = q.t + path.at(q.s).h;
            for c in v.chunks_exact(10) {
                let u = q.u + q.k * (c[0] * cos(yaw) - c[1] * sin(yaw));
                assert!(u.abs() > RHW, "{key} at {}", q.s);
            }
        }
    }
    // Use the scooter's oriented footprint. A person can stand closer to the side than to the front wheel without touching it.
    let [half_width, half_length] = ARMADA.iter().find(|a| a.nama == "motor0").unwrap().half;
    for role in ["pembeli", "nelayan"] {
        for person in &groups[role] {
            for bike in &groups["motor5"] {
                let (c, s) = (cos(bike.turn), sin(bike.turn));
                let (du, ds) = (person.u - bike.u, person.s - bike.s);
                let x = (du * c + ds * s).abs() - bike.k * half_width;
                let y = (ds * c - du * s).abs() - bike.k * half_length;
                assert!(hypot(&[max(0.0, x), max(0.0, y)]) > 0.35, "{role}");
            }
        }
    }
    for hall in &groups["tpi"] {
        assert!(groups["nelayan"].iter().any(|p| hypot(&[p.s - hall.s, p.u - hall.u]) < 1.0));
    }
    for key in ["jukung0", "jukung1", "jukung2", "jukung3"] {
        assert!(groups[key].len() >= 6, "{key}");
    }
    for key in ["tpi", "jukungD", "nelayan", "mbok", "pembeli", "cemara", "ilalang", "arahkota", "arahpantai", "tebing", "ronda", "warung"] {
        assert!(!groups[key].is_empty(), "{key}");
    }
}

#[test]
fn coastal_traffic_matches_its_axles_and_bumpers_at_every_distance() {
    for name in ["kapsul", "pikapIkan", "pikapA", "pikapB"] {
        let car = ARMADA.iter().find(|a| a.nama == name).unwrap();
        let model = daftar().into_iter().find(|m| m.nama == name).unwrap();
        let [front, rear, radius, track, rubber] = car.roda;
        for lod in 0..=model.sifat.lod.len() {
            let mesh = crate::build::bentuk::tanpa_gelap(|| (model.f)(lod));
            let v = mesh.v.borrow();
            let mut wheels = [false; 4];
            let mut ends = [0.0; 2];
            for p in v.chunks_exact(10) {
                // The mesh faces -y, the traffic rig faces +y. Only rolling parts have 100 added to the material.
                let [x, y, z] = [p[0], -p[1], p[2]];
                let axle = (y < 0.0) as usize;
                ends[axle] = max(ends[axle], y.abs());
                if p[8] == 100.0 + ID.ban {
                    let r = hypot(&[y - [front, rear][axle], z - radius]);
                    assert!(r <= radius + 0.001 && (x.abs() - track).abs() <= rubber + 0.004, "{name} lod {lod}");
                    wheels[2 * axle + (x > 0.0) as usize] |= (r - radius).abs() < 0.001;
                }
            }
            assert!(wheels.iter().all(|&present| present), "{name} lod {lod}");
            assert!(ends.iter().all(|&end| (end - car.half[1]).abs() < 0.05), "{name} lod {lod}: {ends:?}");
        }
    }
}

/// How much of each version of a thing shows from a distance.
fn tampak(j: &Jarak, d: f64, dice: f64, m: &Mutu) -> [f64; 4] {
    let mut o = [0.0; 4];
    for (v, f) in versi(j, d, dice, m).into_iter().flatten() {
        // below zero it fills the pixels that the other version leaves
        o[v] += if f < 0.0 { 1.0 + f as f64 } else { f as f64 };
    }
    o
}
#[test]
fn nothing_changes_its_detail_or_goes_away_at_a_stroke() {
    for q in daftar() {
        let mut to = q.sifat.lod.to_vec();
        to.push(q.sifat.jauh);
        let last = to.len() - 1;
        let j = Jarak { to, thin: 0.5 };
        for (dice, m) in [0.0, 0.3, 1.0].into_iter().flat_map(|d| [PENUH, RINGAN, PONSEL].map(|m| (d, m))) {
            let mut was = tampak(&j, 0.0, dice, &m);
            assert_eq!(was[0], 1.0, "{} close by is not in its finest version", q.nama);
            // at 40 m/s and 60 pictures a second a thing comes two thirds of a metre closer from one to the next
            for i in 1..(j.to[last] * 1.6) as usize {
                let d = i as f64 * 2.0 / 3.0;
                let now = tampak(&j, d, dice, &m);
                let step = now.iter().zip(&was).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
                assert!(step < 0.2, "{} jumps by {step:.2} at {d:.0} m", q.nama);
                let all: f64 = now.iter().sum();
                assert!(all > 0.995 || now[..last].iter().all(|&f| f < 1e-6), "{} has a hole at {d:.0} m: {now:?}", q.nama);
                was = now;
            }
            assert_eq!(was, [0.0; 4]);
        }
    }
}
#[test]
fn the_switches_that_the_renderer_sets_stand_in_the_shader() {
    // layar.rs swaps these lines for others, and would not notice if they were gone
    let common = include_str!("../shader/common.wgsl");
    for line in ["const GLOOM=.084;", "const HEMAT=false;"] {
        assert_eq!(common.matches(line).count(), 1, "{line}");
    }
}
#[test]
fn a_phone_and_a_weak_laptop_are_told_from_a_strong_one() {
    assert_eq!(Mutu::pilih(None, false, "nvidia", "ampere"), PENUH);
    assert_eq!(Mutu::pilih(None, false, "intel", "gen-12lp"), RINGAN);
    assert_eq!(Mutu::pilih(None, false, "intel", "xe-hpg"), PENUH);
    assert_eq!(Mutu::pilih(None, true, "qualcomm", "adreno-7xx"), PONSEL);
    assert_eq!(Mutu::pilih(Some("penuh"), true, "arm", "valhall"), PENUH);
    assert_eq!(PENUH.turun(), RINGAN);
    assert_eq!(PONSEL.turun(), PONSEL);
}
/// River water lies a hand above the sea. Past the shore it would show from the hills as a flat strip on the waves.
#[test]
fn river_water_sinks_into_the_sea_at_the_shore() {
    let m = water();
    let v = m.v.borrow();
    let land = |x: f64, y: f64| (0..16).any(|i| natural(x + 30.0 * cos(i as f64 * TAU / 16.0), y + 30.0 * sin(i as f64 * TAU / 16.0)).z > SEA);
    for p in v.chunks_exact(10).filter(|p| p[2] > SEA) {
        assert!(land(p[0], p[1]), "river water {:.2} m over the open sea at {:.0} {:.0}", p[2] - SEA, p[0], p[1]);
    }
    // and it does reach down below the sea, at both mouths
    assert!(v.chunks_exact(10).filter(|p| p[2] < SEA).count() >= 10);
}

#[test]
fn fodder_is_strapped_above_the_wheel_and_free_at_the_tips() {
    let model = daftar().into_iter().find(|m| m.nama == "motor2").unwrap();
    for lod in 0..=model.sifat.lod.len() {
        let mesh = crate::build::bentuk::tanpa_gelap(|| (model.f)(lod));
        let mut tips = [0; 3];
        let mut bound = 0;
        for v in mesh.v.borrow().chunks_exact(10) {
            if v[8].floor() != ID.daun {
                continue;
            }
            let [x, y, z] = [v[0], v[1], v[2]];
            // Even with the tips moving in the slipstream there is room
            // over the road and around the wheel and rear lighting.
            assert!(z > 0.15 && (z > 0.79 || x.abs() > 0.088), "lod {lod} at {x:.3} {y:.3} {z:.3}");
            let weight = (v[8] - ID.daun) / 0.375;
            assert!((0.0..=1.0).contains(&weight));
            if weight == 0. {
                bound += 1;
            }
            if weight > 0.99 {
                let group = if y < 0.89 && z > 0.8 { 2 } else { usize::from(x > 0.) };
                tips[group] += 1;
            }
        }
        assert!(tips.iter().all(|&n| n > 0) && bound > tips.iter().sum::<usize>());
    }
}
