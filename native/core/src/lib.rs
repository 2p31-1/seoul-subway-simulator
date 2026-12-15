//! Longitudinal dynamics shared by the web and desktop clients.
//! Train ratings are in km/h/s. Other measurements are SI.
#[no_mangle]
pub extern "C" fn traction(speed: f64, rating: f64) -> f64 {
    rating / 3.6 * (11.0 / speed.max(1.0)).min(1.0)
}

#[no_mangle]
pub extern "C" fn resistance(speed: f64) -> f64 {
    0.014 + 0.000086 * speed * speed
}

#[no_mangle]
pub extern "C" fn rolling(speed: f64, grade: f64) -> f64 {
    -resistance(speed) - grade * 9.806
}

#[no_mangle]
pub extern "C" fn acceleration(speed: f64, grade: f64, accel: f64, brake: f64, notch: i32) -> f64 {
    let force = match notch {
        -9 => -1.31,
        1.. => traction(speed, accel) * notch as f64 / 5.0,
        _ => notch as f64 * (brake / 3.6) / 8.0,
    };
    force + rolling(speed, grade)
}

#[no_mangle]
pub extern "C" fn slew(current: f64, target: f64, dt: f64, jerk: f64) -> f64 {
    current + (target - current).max(-jerk * dt).min(jerk * dt)
}

#[no_mangle]
pub extern "C" fn velocity(speed: f64, accel: f64, dt: f64, limit: f64) -> f64 {
    (speed + accel * dt).max(0.0).min(limit)
}

#[no_mangle]
pub extern "C" fn travel(start: f64, end: f64, dt: f64) -> f64 {
    (start + end) * 0.5 * dt
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn coasting_and_slope() {
        assert_eq!(acceleration(12., 0., 3., 3.5, 0), -resistance(12.));
        assert!(rolling(12., -0.01) > 0.);
        assert!(traction(22., 3.) < traction(11., 3.));
    }
    #[test]
    fn brakes_and_rest() {
        assert!(acceleration(14., -0.035, 3., 3.5, -9) < acceleration(14., -0.035, 3., 3.5, -8));
        assert_eq!(velocity(0.001, -1., 0.02, 20.), 0.);
        assert_eq!(travel(5., 7., 2.), 12.);
        assert_eq!(slew(0., 1., 0.25, 2.), 0.5);
    }
}
