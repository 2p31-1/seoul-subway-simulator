use crate::{NETWORK, start, stop};
use seoul_port::seoul::brake_blend::BrakeBlend;
use seoul_port::seoul::changeover::changeover_sections;
use seoul_port::simulation::{Mode, Phase};
use seoul_port::train::fleet::get_train_spec;

fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-8, "{a} vs {b}");
}

#[test]
fn motor_cars_and_trailers_share_the_whole_service_brake() {
    for key in NETWORK.iter().map(|l| l.code.as_str()) {
        let train = get_train_spec(key, None);
        let count = train.count as usize;
        let mut blend = BrakeBlend::new(&train);
        assert_eq!(blend.cars.len(), count, "{key}");
        let motors = blend.cars.iter().filter(|c| c.motor).count();
        assert!(motors > 0 && (count <= 3 || motors < count), "{key}");
        for demand in [0.125, 0.5, 1., 0.] {
            for kmh in [42., 11., 7., 4., 0.] {
                blend.update(0.2, demand, kmh, false, true);
                near(blend.regen + blend.air, demand);
                let mean = |of: fn(&seoul_port::seoul::brake_blend::CarBrake) -> f64| {
                    blend.cars.iter().map(of).sum::<f64>() / count as f64
                };
                near(mean(|c| c.regen), blend.regen);
                near(mean(|c| c.bc) / 360., blend.air);
                for car in &blend.cars {
                    if !car.motor || kmh <= 4. {
                        assert_eq!(car.regen, 0.);
                    }
                    if car.motor && kmh >= 11. && demand > 0. {
                        assert!(car.regen > 0.);
                    }
                    assert!((810. ..=900.).contains(&car.mr));
                }
            }
        }
    }
}

#[test]
fn cutting_regeneration_out_lasts_until_it_is_restored() {
    let mut s = start("K2", 1., Some("시청"), Mode::Drive);
    macro_rules! brakes {
        () => {
            s.brakes.as_ref().unwrap()
        };
    }
    s.use_door();
    s.step(4.5);
    s.set_notch(5);
    s.step(13.);
    s.set_notch(-4);
    s.step(2.5);
    assert!(brakes!().regen > 0. && brakes!().air > 0.);
    assert!(brakes!().cars[1].motor && !brakes!().cars[0].motor);
    assert!(brakes!().cars[1].bc < brakes!().cars[0].bc);
    s.toggle_regen();
    assert_eq!(brakes!().regen, 0.);
    near(brakes!().air, 0.5);
    assert!(brakes!().cars.iter().all(|c| (c.bc - 180.).abs() < 1e-6 && c.regen == 0.));
    s.set_notch(0);
    s.step(0.3);
    s.set_notch(-5);
    s.step(1.);
    assert!(brakes!().cut_out && brakes!().regen == 0.);
    s.switch_mode();
    s.toggle_regen();
    s.switch_mode();
    assert!(brakes!().cut_out);
    s.set_notch(-4);
    s.toggle_regen();
    assert!(!brakes!().cut_out && brakes!().regen > 0.);
    s.set_notch(-9);
    s.step(1.5);
    near(brakes!().air, 440. / 360.);
    assert_eq!(brakes!().regen, 0.);
    assert!(brakes!().cars.iter().all(|c| (c.bc - 440.).abs() < 1e-6 && c.regen == 0.));
    s.set_notch(0);
    s.step(3.);
    assert!(brakes!().cars.iter().all(|c| c.bc < 1e-6));
}

#[test]
fn a_neutral_section_suspends_regeneration_without_cutting_it_out() {
    let mut s = start("K4", 1., Some("남태령"), Mode::Drive);
    let cut = changeover_sections(&s.course).into_iter().find(|c| c.power.is_some()).unwrap();
    s.use_door();
    s.step(4.5);
    s.set_notch(5);
    s.position = cut.start - 60.;
    s.speed = 18.;
    s.step(0.05);
    s.switch_power();
    s.set_notch(-2);
    s.step(2.);
    assert!(s.brakes.as_ref().unwrap().regen > 0.);
    s.step(1.6);
    let brakes = s.brakes.as_ref().unwrap();
    assert!(s.changeover.as_ref().unwrap().neutral && !brakes.cut_out);
    assert_eq!(brakes.regen, 0.);
    near(brakes.air, 0.25);
    s.step(5.);
    let brakes = s.brakes.as_ref().unwrap();
    assert!(!s.changeover.as_ref().unwrap().neutral && brakes.regen > 0. && !brakes.cut_out);
}

#[test]
fn ato_stops_at_the_same_place_with_and_without_regeneration() {
    let [with, without] = [false, true].map(|cut| {
        let mut s = crate::board("K5", stop("K5", "방화"), 1., None, Mode::Drive);
        if cut {
            s.toggle_regen();
        }
        s.use_door();
        s.step(4.5);
        s.operate_ato();
        let mut peak: f64 = 0.;
        while s.phase != Phase::Stopped && s.elapsed < 300. {
            s.step(0.2);
            peak = peak.max(s.brakes.as_ref().unwrap().regen);
        }
        assert_eq!(s.phase, Phase::Stopped);
        let brakes = s.brakes.as_ref().unwrap();
        assert_eq!(brakes.cut_out, cut);
        assert_eq!(peak > 0., !cut);
        assert!(brakes.air > 0. && brakes.regen == 0.);
        assert!(!s.results[0].corrected);
        s.results[0].clone()
    });
    assert_eq!(format!("{with:?}"), format!("{without:?}"));
}
