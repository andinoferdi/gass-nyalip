//! How the bones of a driver follow his joints: at the wheel, and from there into a crash.
use crate::chassis::{ID, M4, xp};
use crate::math::*;
use crate::mobil::{HATCH, MPV, Ukuran};
use crate::orang::{Gaya, TULANG, kedip, pose, tulang::*};
use crate::tubuh::{A, B, D, E, HL, K, N, SL, T, TITIK, W, duduk, ikut};

const MATA: V3 = [0.36, 0.05, 1.3];
fn apart(a: V3, b: V3) -> f64 {
    hypot(&sub(a, b))
}
/// Where a limb ends the next one begins. Gives the widest gap.
fn gap(u: &Ukuran, m: &[M4; TULANG]) -> f64 {
    let p = duduk(u, 0.0);
    let mut worst = 0.0f64;
    for k in 0..2 {
        for (a, b, j) in [
            (DADA, LENGAN + k, SL + k),
            (LENGAN + k, HASTA + k, E + k),
            (HASTA + k, TANGAN + k, W + k),
            (PINGGUL, PAHA + k, HL + k),
            (PAHA + k, BETIS + k, K + k),
            (BETIS + k, KAKI + k, A + k),
        ] {
            // the shoulder rides on the chest and gives a little
            let give = if a == DADA { 0.07 } else { 0.0 };
            worst = max(worst, apart(xp(&m[a], p[j]), xp(&m[b], p[j])) - give);
        }
    }
    max(worst, apart(xp(&m[DADA], p[N]), xp(&m[KEPALA], p[N])))
}

#[test]
fn with_the_wheel_straight_nothing_has_moved() {
    for u in [&MPV, &HATCH] {
        for (i, m) in pose(u, MATA, &Gaya::default(), None).iter().enumerate() {
            assert!(m.iter().zip(ID).all(|(a, b)| (a - b).abs() < 1e-6), "bone {i}: {m:.3?}");
        }
    }
}
#[test]
fn his_hands_stay_on_the_rim_and_his_arms_on_him() {
    for u in [&MPV, &HATCH] {
        let p = duduk(u, 0.0);
        for i in -10..=10 {
            let setir = i as f64 * 0.125;
            for (miring, condong) in [(0.0, 0.0), (0.08, 0.05), (-0.08, 0.05)] {
                let m = pose(u, MATA, &Gaya { setir, miring, condong, toleh: 0.6, ..Gaya::default() }, None);
                for k in 0..2 {
                    let hand = xp(&m[TANGAN + k], p[T + k]);
                    assert!(apart(hand, xp(&ikut(u, setir), p[T + k])) < 1e-9);
                    // as far from the hub as the rim is
                    assert!((apart(hand, u.stir) - 0.183).abs() < 0.001, "{hand:.3?}");
                }
                let g = gap(u, &m);
                assert!(g < 0.012, "wheel at {setir}, leaning {miring}: a gap of {:.1} mm", g * 1000.0);
            }
        }
    }
}
#[test]
fn a_crash_takes_over_from_where_he_was() {
    let gaya = Gaya { setir: 0.5, miring: 0.05, condong: 0.06, toleh: 0.5, teleng: 0.1, angguk: 0.1, pejam: 0.0 };
    for u in [&MPV, &HATCH] {
        let q = duduk(u, gaya.setir);
        let p = duduk(u, 0.0);
        let before = pose(u, MATA, &gaya, None);
        let after = pose(u, MATA, &gaya, Some((&q, 0.0)));
        for (b, j) in [
            (DADA, N),
            (KEPALA, D),
            (LENGAN, E),
            (LENGAN + 1, E + 1),
            (HASTA, W),
            (HASTA + 1, W + 1),
            (TANGAN, T),
            (TANGAN + 1, T + 1),
            (KAKI, B),
            (KAKI + 1, B + 1),
        ] {
            let far = apart(xp(&before[b], p[j]), xp(&after[b], p[j]));
            assert!(far < 0.02, "bone {b} jumps {:.0} mm", far * 1000.0);
        }
        // thrown forward and aside with one arm off the wheel, his limbs still hang together
        let mut thrown: [V3; TITIK] = q;
        for i in [N, D, SL, SL + 1, E, E + 1] {
            thrown[i] = add(thrown[i], [0.05, 0.22, -0.05]);
        }
        let lengan = [sub(q[E], q[SL]), sub(q[W], q[E]), sub(q[T], q[W])].map(|v| hypot(&v));
        for (i, d) in [[-0.3, 0.2, -0.9], [-0.1, 0.9, -0.3], [0.0, 1.0, 0.1]].into_iter().enumerate() {
            thrown[[E, W, T][i]] = add(thrown[[SL, E, W][i]], mul(nrm(d), lengan[i]));
        }
        thrown[E + 1] = mul(add(thrown[SL + 1], thrown[W + 1]), 0.5);
        let m = pose(u, MATA, &gaya, Some((&thrown, 0.6)));
        for (b, j) in [(LENGAN, SL), (LENGAN, E), (HASTA, W), (TANGAN, T), (DADA, N), (KEPALA, D)] {
            let far = apart(xp(&m[b], p[j]), thrown[j]);
            assert!(far < 0.004, "bone {b} is {:.0} mm from its joint", far * 1000.0);
        }
        // every bone only turns and shifts, it never stretches
        for m in &m {
            for i in 0..3 {
                assert!((hypot(&[m[i * 4], m[i * 4 + 1], m[i * 4 + 2]]) - 1.0).abs() < 1e-6);
            }
        }
    }
}
#[test]
fn he_blinks_now_and_then() {
    let shut: Vec<bool> = (0..60 * 120).map(|i| kedip(i as f64 / 60.0) > 0.9).collect();
    let times = shut.windows(2).filter(|w| w[1] && !w[0]).count();
    let part = shut.iter().filter(|q| **q).count() as f64 / shut.len() as f64;
    assert!((25..=40).contains(&times) && part < 0.03, "{times} times in two minutes, shut {part:.3} of them");
}
