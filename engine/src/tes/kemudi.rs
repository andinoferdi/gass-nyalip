//! How the cars drive, on a flat plane without a road: pulling away, stopping, turning, sliding, coming back.
use crate::kendali::{ASPAL, Alas, Badan, G, KELUARGA, Lembar, MUNGIL, Pedal};
use crate::math::*;

const DT: f64 = 1.0 / 120.0;
/// Drives for t seconds and gives back where it got to: right, ahead, heading.
fn jalan(b: &mut Badan, k: &Lembar, alas: &Alas, t: f64, mut p: impl FnMut(f64, &Badan) -> Pedal) -> [f64; 3] {
    let mut o = [0.0; 3];
    for i in 0..round(t / DT) as usize {
        let q = p(i as f64 * DT, b);
        b.step(k, &q, alas, DT);
        assert!([b.vx, b.vy, b.r, b.ax, b.ay, b.rpm].iter().all(|x| x.is_finite()));
        o[2] += b.r * DT;
        let (s, c) = (sin(o[2]), cos(o[2]));
        o[0] += (b.vx * s + b.vy * c) * DT;
        o[1] += (b.vx * c - b.vy * s) * DT;
    }
    o
}
const GAS: Pedal = Pedal { steer: 0.0, gas: 1.0, rem: 0.0, tangan: 0.0 };
const REM: Pedal = Pedal { steer: 0.0, gas: 0.0, rem: 1.0, tangan: 0.0 };
const MOBIL: [(&str, Lembar); 2] = [("keluarga", KELUARGA), ("mungil", MUNGIL)];

#[test]
fn it_pulls_away_and_stops_as_a_lively_car_does() {
    for (nama, k) in MOBIL {
        let mut b = Badan::default();
        let mut t100 = 0.0;
        jalan(&mut b, &k, &ASPAL, 40.0, |t, b| {
            if b.vx < 100.0 / 3.6 {
                t100 = t;
            }
            GAS
        });
        println!("{nama}: 0-100 {t100:.1} s, top {:.0} km/h, gear {}, {:.0} rpm", b.vx * 3.6, b.gigi, b.rpm);
        assert!((5.0..8.5).contains(&t100), "{nama}: {t100:.1} s to 100 km/h");
        assert!((150.0..180.0).contains(&(b.vx * 3.6)), "{nama}: top {:.0} km/h", b.vx * 3.6);
        let mut b = Badan::melaju(100.0 / 3.6, &k);
        let o = jalan(&mut b, &k, &ASPAL, 6.0, |_, b| if b.vx > 0.7 { REM } else { Pedal::default() });
        println!("{nama}: 100-0 in {:.1} m", o[1]);
        assert!((26.0..40.0).contains(&o[1]), "{nama}: {:.1} m to stop", o[1]);
        assert!(o[0].abs() < 0.2 && b.laju() < 0.1);
    }
}

#[test]
fn a_key_turns_it_at_once_at_every_speed_and_it_does_not_spin() {
    for (nama, k) in MOBIL {
        for kmh in [30.0, 60.0, 90.0, 120.0, 160.0] {
            let v = kmh / 3.6;
            let mut b = Badan::melaju(v, &k);
            let (mut react, mut most, mut out) = (9.0, 0.0f64, 0.0f64);
            let o = jalan(&mut b, &k, &ASPAL, 1.6, |t, b| {
                let a = b.r * b.vx;
                if a > 6.0 {
                    react = min(react, t);
                }
                most = max(most, b.ay);
                out = max(out, b.miring().abs());
                Pedal { steer: 1.0, gas: 0.6, ..Pedal::default() }
            });
            println!(
                "{nama} {kmh} km/h: 6 m/s2 after {react:.2} s, most {:.2} g, slides {:.1} deg, {:.1} m aside, turned {:.0} deg",
                most / G,
                out.to_degrees(),
                o[0],
                o[2].to_degrees()
            );
            assert!(react < 0.32, "{nama} at {kmh} km/h answers after {react:.2} s");
            assert!(out < 0.2, "{nama} at {kmh} km/h slides {:.0} degrees", out.to_degrees());
            if kmh >= 60.0 {
                assert!(most / G > 1.0 && most / G < 1.6, "{nama} at {kmh} km/h: {:.2} g", most / G);
            }
            // let go: it runs straight again within a second
            jalan(&mut b, &k, &ASPAL, 1.0, |_, _| Pedal { gas: 0.6, ..Pedal::default() });
            assert!(b.r.abs() < 0.03 && b.miring().abs() < 0.03, "{nama} at {kmh} km/h still turns {:.3}", b.r);
        }
    }
}

#[test]
fn braking_and_turning_work_together() {
    for (nama, k) in MOBIL {
        let mut b = Badan::melaju(28.0, &k);
        let mut out = 0.0f64;
        let o = jalan(&mut b, &k, &ASPAL, 1.5, |_, b| {
            out = max(out, b.miring().abs());
            Pedal { steer: 0.8, rem: 1.0, ..Pedal::default() }
        });
        println!("{nama}: {:.1} m/s left, {:.1} m aside, slides {:.1} deg", b.vx, o[0], out.to_degrees());
        assert!(b.vx < 16.0, "{nama} still does {:.1} m/s", b.vx);
        assert!(o[0] > 5.0, "{nama} only got {:.1} m aside", o[0]);
        assert!(out < 0.35);
    }
}

#[test]
fn the_handbrake_throws_the_tail_out_and_it_can_be_caught() {
    for (nama, k) in MOBIL {
        let mut b = Badan::melaju(22.0, &k);
        let mut out = 0.0f64;
        jalan(&mut b, &k, &ASPAL, 0.55, |_, b| {
            out = max(out, b.miring().abs());
            Pedal { steer: 1.0, gas: 0.0, rem: 0.0, tangan: 1.0 }
        });
        println!("{nama}: tail out {:.0} deg", out.to_degrees());
        assert!(out > 0.3, "{nama}: only {:.0} degrees", out.to_degrees());
        jalan(&mut b, &k, &ASPAL, 1.5, |_, _| Pedal { gas: 1.0, ..Pedal::default() });
        println!("{nama}: after letting go {:.1} deg at {:.1} m/s", b.miring().to_degrees(), b.vx);
        assert!(b.miring().abs() < 0.08 && b.vx > 8.0, "{nama} did not catch itself");
    }
}

#[test]
fn gravel_holds_less_than_asphalt_and_standing_on_the_brake_backs_up() {
    let k = KELUARGA;
    let gravel = Alas { cengkeram: [0.62; 4], seret: [1.5; 4], tarik: [0.0; 2] };
    let stop = |alas: &Alas| {
        let mut b = Badan::melaju(25.0, &k);
        jalan(&mut b, &k, alas, 8.0, |_, b| if b.vx > 0.7 { REM } else { Pedal::default() })[1]
    };
    let (a, b) = (stop(&ASPAL), stop(&gravel));
    assert!(b > a * 1.25, "{a:.1} m on asphalt, {b:.1} m on gravel");
    let mut b = Badan::default();
    jalan(&mut b, &k, &ASPAL, 2.5, |_, _| REM);
    assert!(b.vx < -3.0 && b.gigi < 0, "backs up at {:.1} m/s", b.vx);
    jalan(&mut b, &k, &ASPAL, 3.0, |_, _| GAS);
    assert!(b.vx > 6.0 && b.gigi > 0);
}
