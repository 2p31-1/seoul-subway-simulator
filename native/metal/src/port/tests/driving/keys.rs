use seoul_port::seoul::driving_keys::NotchAction::{self, *};
use seoul_port::seoul::driving_keys::{NotchHold, next_notch};
use seoul_port::train::handle_layout::HandleLayout::{Single, Twin};

#[test]
fn center_moves_one_detent_and_never_crosses_coasting() {
    for layout in [Single, Twin] {
        for n in -9..=5_i32 {
            assert_eq!(next_notch(n, Center, layout), n - n.signum());
            assert_eq!((0..11).fold(n, |n, _| next_notch(n, Center, layout)), 0);
        }
    }
}

#[test]
fn twin_handles_interlock_and_full_service_never_becomes_emergency() {
    assert_eq!(next_notch(-2, MasterUp, Twin), -2);
    assert_eq!(next_notch(-2, MasterUp, Single), -1);
    assert_eq!(next_notch(0, MasterDown, Twin), 0);
    assert_eq!(next_notch(0, MasterDown, Single), -1);
    for layout in [Single, Twin] {
        assert_eq!(next_notch(3, ApplyBrake, layout), -1);
        assert_eq!(next_notch(-1, ReleaseBrake, layout), 0);
        assert_eq!(next_notch(0, ReleaseBrake, layout), 0);
        for action in [ApplyBrake, Brake, MasterDown] {
            assert_eq!(next_notch(-8, action, layout), -8);
            assert_eq!(next_notch(-9, action, layout), -9);
        }
    }
}

#[test]
fn quick_taps_repeats_competing_holds_and_a_lost_focus() {
    let mut hold = NotchHold::default();
    let (mut n, mut now) = (0, 0.);
    let take = |n: &mut i32, action: Option<NotchAction>| {
        if let Some(action) = action {
            *n = next_notch(*n, action, Single);
        }
    };
    // In steps of 1 ms, as timers fire.
    let wait = |hold: &mut NotchHold<&str>, n: &mut i32, now: &mut f64, ms: i32| {
        for _ in 0..ms {
            *now += 1.;
            if let Some(action) = hold.due(*now) {
                *n = next_notch(*n, action, Single);
            }
        }
    };
    take(&mut n, hold.press("z", MasterUp, now));
    wait(&mut hold, &mut n, &mut now, 90);
    take(&mut n, hold.press("z", MasterUp, now));
    hold.release_key(&"z");
    wait(&mut hold, &mut n, &mut now, 700);
    assert_eq!(n, 1);
    take(&mut n, hold.press("z", MasterUp, now));
    wait(&mut hold, &mut n, &mut now, 309);
    assert_eq!(n, 2);
    wait(&mut hold, &mut n, &mut now, 1);
    assert_eq!(n, 3);
    wait(&mut hold, &mut n, &mut now, 135);
    assert_eq!(n, 4);
    take(&mut n, hold.press("a", Center, now));
    hold.release_key(&"z");
    assert_eq!(n, 3);
    wait(&mut hold, &mut n, &mut now, 310 + 135 * 3);
    assert_eq!(n, 0);
    take(&mut n, hold.press("pointer3", Brake, now));
    hold.release();
    wait(&mut hold, &mut n, &mut now, 1000);
    assert_eq!(n, -1);
}
