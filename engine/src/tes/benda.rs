//! What is built from code: strips of road, the cars, and everything beside the road.
use crate::armada::ARMADA;
use crate::build::bentuk::ID;
use crate::build::hero::hero;
use crate::build::jalur::{jalur, rencana};
use crate::build::land::{Land, SEA};
use crate::build::model::daftar;
use crate::build::raise::{Lain, Titik};
use crate::car::wagon;
use crate::math::*;
use crate::run_coast::coast;
use crate::see::{See, Sheet};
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
            let n = sheet.draw(|_, _, _, _| true, start as f64, end as f64, &mut |count, first| {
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
}

fn numbers(b: &[u8], off: usize, n: usize) -> Vec<[u8; 4]> {
    b[off..off + n * 4].chunks_exact(4).map(|c| [c[0], c[1], c[2], c[3]]).collect()
}
#[test]
fn the_car_is_built_by_code_and_every_corner_of_it_is_sound() {
    let (h, b) = hero();
    assert_eq!(h.len(), 2);
    for [body, _] in &h {
        // 12 words a corner: place, direction, four values for the shader, and the parts it hangs on
        let v: Vec<f32> = numbers(&b, body.off, body.n * 12).into_iter().map(f32::from_le_bytes).collect();
        let index: Vec<u32> = numbers(&b, body.ioff, body.ni).into_iter().map(u32::from_le_bytes).collect();
        let roof = v.chunks_exact(12).filter(|c| c[6] == 0.0).map(|c| c[2]).fold(0.0, f32::max);
        assert!(roof > 1.4 && roof < 1.55, "closed hatch roof: {roof}");
        for (i, c) in v.chunks_exact(12).enumerate() {
            let len = |a: &[f32]| a.iter().map(|x| x * x).sum::<f32>().sqrt();
            let length = len(&c[3..6]);
            assert!(len(&c[..3]) < 3.0 && length > 0.5 && length < 1.5, "corner {i}: {:?}", &c[..6]);
        }
        assert!(index.iter().all(|&k| (k as usize) < body.n));
    }
    assert!(h[0][0].ni > 3 * h[1][0].ni);
}

#[test]
fn traffic_includes_both_a_full_height_mpv_and_a_cargo_bed() {
    for pickup in [true, false] {
        let (v, i) = wagon(pickup);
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
