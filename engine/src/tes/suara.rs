//! What is heard, without a browser: which recordings of the engine play, when tyres sing, what of a crash comes through.
use crate::game::Ride;
use crate::kendali::{Badan, KELUARGA, MERAH};
use crate::suara::mesin::{Knalpot, LAJU, SIKLUS, campur};
use crate::suara::rekaman::{BERKAS, Cara};
use crate::suara::telinga::{Apa, Ban, Bunyi, Telinga, akhir, ban, letak, marks};
use crate::tes::balapan::{berdua, kejar, road, tabrak};
use crate::tes::celaka::tiang;
use crate::world::run;

#[test]
fn every_sound_is_there_and_none_is_left_over() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../public");
    let mut ada = vec![];
    for dir in ["drive", "soundboard"] {
        ada.extend(
            std::fs::read_dir(format!("{root}/{dir}"))
                .unwrap()
                .filter_map(|f| f.unwrap().file_name().into_string().unwrap().strip_suffix(".mp3").map(String::from)),
        );
    }
    let mut perlu: Vec<String> = BERKAS.iter().map(|b| b.0.into()).collect();
    ada.sort();
    perlu.sort();
    assert_eq!(ada, perlu);
    for (name, kind, db) in BERKAS {
        let file = kind.file(name);
        let path = if file.starts_with("soundboard/") { file } else { format!("drive/{file}") };
        let size = std::fs::metadata(format!("{root}/{path}")).unwrap_or_else(|e| panic!("{path}: {e}")).len();
        assert!(size > 0 && db.is_finite(), "{path}: {size} bytes, {db} dB");
        if let Cara::Driver(expected) = kind {
            assert_eq!(size, expected as u64, "{name}");
        }
    }
}
#[test]
fn the_engine_climbs_without_a_hole_between_two_recordings() {
    for beban in [0.0, 0.3, 0.7, 1.0] {
        for rpm in (500..=6800).step_by(20) {
            let w = campur(rpm as f64, beban);
            let kuat = w.iter().map(|x| x * x).sum::<f64>().sqrt();
            assert!((0.79..1.16).contains(&kuat) && w.iter().filter(|x| **x > 0.0).count() <= 4, "{rpm} {beban}: {w:?}");
            // the pitch of what carries is never bent further than by half
            for (w, r) in w.iter().zip(LAJU) {
                assert!(*w < 0.71 || rpm < 820 || (0.7..1.64).contains(&(rpm as f64 / r)), "{rpm} played from {r}");
            }
        }
    }
    // the red line under load, and what is left of it once the pedal is let go
    assert!(campur(MERAH, 1.0)[10] > 0.99 && campur(MERAH, 0.0)[4] > 0.99);
}
#[test]
fn the_recordings_of_an_engine_run_in_step() {
    for k in [Knalpot::Keluarga, Knalpot::Supri] {
        let l: Vec<_> = k.nama().collect();
        assert_eq!(l.len(), LAJU.len());
        for ((nama, siklus), laju) in l.into_iter().zip(SIKLUS).zip(LAJU) {
            let Some((_, Cara::Putar(n), _)) = BERKAS.iter().find(|b| b.0 == nama) else { panic!("{nama} is no loop") };
            let rpm = siklus * 120.0 * 48000.0 / *n as f64;
            assert!((rpm / laju - 1.0).abs() < 1e-3, "{nama}: {rpm} instead of {laju}");
        }
    }
}
#[test]
fn the_road_has_joints_to_its_end() {
    let l = marks();
    let jauh = run().finish;
    for s in (0..jauh as usize - 100).step_by(100) {
        let ada = l.iter().filter(|q| q[0] >= s as f64 && q[0] < s as f64 + 100.0 && q[3] > 0.2).count();
        assert!((1..=30).contains(&ada), "{ada} between {s} and {}", s + 100);
    }
}
fn pada(v: f64, ubah: impl Fn(&mut Ride)) -> Ban {
    let mut g = Ride::alone(road(), false);
    g.reset(1000.0, v, -2.0, 0.0);
    g.b = Badan::melaju(v, &KELUARGA);
    ubah(&mut g);
    ban(&g)
}
#[test]
fn tyres_sing_when_they_slide_and_only_then() {
    let lurus = pada(25.0, |_| {});
    assert!(lurus.decit == [0.0; 2] && lurus.kerikil == 0.0 && lurus.aspal > 0.5, "{lurus:?}");
    assert_eq!(pada(0.0, |_| {}), Ban::default());
    let rem_tangan = pada(20.0, |g| g.b.kunci = 1.0);
    assert!(rem_tangan.decit[1] > 0.9 && rem_tangan.decit[0] == 0.0, "{rem_tangan:?}");
    let melebar = pada(25.0, |g| g.b.pakai = [1.5, 1.5, 0.8, 0.8]);
    assert!(melebar.decit[0] > 0.9 && melebar.decit[1] == 0.0, "{melebar:?}");
    // on the verge they plough instead
    let bahu = pada(20.0, |g| (g.grit, g.b.kunci) = (1.0, 1.0));
    assert!(bahu.kerikil > 0.9 && bahu.decit[1] == 0.0 && bahu.aspal == 0.0, "{bahu:?}");
}
fn cerita(l: &[(f64, Bunyi)]) -> String {
    l.iter().map(|(t, b)| format!("{t:.2} {:?} {:.2}/{:.2}", b.apa, b.k, b.vol)).collect::<Vec<_>>().join(", ")
}
#[test]
fn a_crash_is_a_few_blows_and_not_a_rattle() {
    for v in [10.0, 24.0, 34.0] {
        let mut e = Telinga::default();
        let mut l: Vec<(f64, Bunyi)> = vec![];
        let g = tiang(v, 0.1, 4.0, &mut |g, t| {
            if let Some(f) = &g.fall
                && l.is_empty()
                && akhir(f).is_none()
            {
                panic!("a pole is heard");
            }
            let Some(x) = g.fall.as_ref().and_then(|f| f.p) else { return };
            for b in e.dengar(g, t, [x[0], x[1] - 5.0], [0.0, 1.0]) {
                l.push((t, b));
            }
        });
        println!("{:.0} km/h: {}", v * 3.6, cerita(&l));
        assert!(l.iter().any(|q| q.1.apa == Apa::Bodi) || v < 12.0);
        assert!(l.len() < 40, "{} sounds in four seconds", l.len());
        assert!(l.iter().all(|q| (0.0..=1.0).contains(&q.1.k) && (0.0..=1.0).contains(&q.1.vol) && q.1.pan.abs() <= 0.8));
        for a in [Apa::Bodi, Apa::Roda, Apa::Tanah, Apa::Kaca, Apa::Lepas, Apa::Orang] {
            let q: Vec<_> = l.iter().filter(|q| q.1.apa == a).collect();
            assert!(q.windows(2).all(|w| w[1].0 - w[0].0 > 0.06 || w[1].1.vol > w[0].1.vol), "{a:?} rattles");
        }
        if v > 30.0 {
            assert!(l.iter().any(|q| q.1.apa == Apa::Kaca) && l.iter().any(|q| q.1.apa == Apa::Orang) && l.iter().any(|q| q.1.apa == Apa::Lepas));
        }
        // all that was struck has been taken
        assert!(
            g.fall.as_ref().and_then(|f| f.sim.as_ref()).is_none_or(|s| s.blows.is_empty() && s.tubuh.ketuk.is_empty() && s.rusak.lepas.is_empty())
        );
    }
}
#[test]
fn supri_is_heard_from_where_he_is() {
    let mut g = berdua(30.0, 44.0, 14.0);
    kejar(&mut g, 4.0, 1.0);
    let r = &mut g.mate.as_mut().unwrap().r;
    let x = r.fall.as_ref().and_then(|f| f.p).unwrap();
    let mut dekat = Telinga::default();
    let l = dekat.dengar(r, 0.0, [x[0], x[1] - 5.0], [0.0, 1.0]);
    println!("supri: {}", cerita(&l.iter().map(|b| (0.0, *b)).collect::<Vec<_>>()));
    assert!(!l.is_empty(), "his crash is silent");
    let [a, b] = [5.0, 60.0].map(|d| letak([0.0; 2], [0.0, 1.0], [0.0, d])[0]);
    assert!(a > 0.8 && b < 0.06, "{a} {b}");
    // looking north, what lies east is on the right
    assert!(letak([0.0; 2], [0.0, 1.0], [6.0, 2.0])[1] > 0.3);
}
#[test]
fn the_first_blow_sounds_as_hard_as_it_was() {
    let sepeda = tabrak(34.0, 14.0, -1.0);
    let ringan = akhir(sepeda.fall.as_ref().unwrap()).unwrap();
    let keras = akhir(tiang(30.0, 0.1, 1.0, &mut |_, _| {}).fall.as_ref().unwrap()).unwrap();
    println!("a motorbike {ringan:.2}, a pole {keras:.2}");
    assert!(ringan < 0.6 && keras > 0.95);
    // over the edge it goes without a blow
    let mut g = Ride::alone(road(), false);
    g.reset(1000.0, 20.0, -2.0, 0.0);
    g.u = -40.0;
    g.step(1.0 / 120.0, Default::default());
    assert!(g.fall.as_ref().is_some_and(|f| akhir(f).is_none()));
}
