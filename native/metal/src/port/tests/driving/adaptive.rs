//! 화면 해상도를 저절로 낮추고 되돌리는 규칙.
use seoul_port::scene::adaptive::ResolutionPolicy;

struct Clock {
    policy: ResolutionPolicy,
    time: f64,
    changes: Vec<f64>,
}
impl Clock {
    fn new() -> Self {
        let mut policy = ResolutionPolicy::new();
        policy.sample(1.);
        Self { policy, time: 1., changes: vec![] }
    }
    fn render(&mut self, duration: f64, dt: f64) {
        let end = self.time + duration;
        while self.time < end {
            self.time += dt;
            if self.policy.sample(self.time) {
                self.changes.push(self.policy.scale);
            }
        }
    }
}

#[test]
fn one_hitch_or_a_hidden_window_does_not_lower_the_resolution() {
    let mut c = Clock::new();
    for _ in 0..5 {
        for (duration, dt) in [(1200., 16.67), (1., 148.), (700., 8.33), (1., 500.)] {
            c.render(duration, dt);
        }
    }
    assert_eq!(c.policy.scale, 1.);
    assert!(c.changes.is_empty());
}

#[test]
fn quality_recovers_gradually_after_a_long_overload() {
    let mut c = Clock::new();
    c.render(9200., 41.66);
    assert_eq!(c.changes, [0.88, 0.76, 0.64]);
    c.render(9500., 25.);
    assert_eq!(c.policy.scale, 0.64);
    c.render(920., 16.67);
    assert_eq!(c.policy.scale, 0.64);
    c.render(17000., 16.67);
    assert_eq!(c.changes, [0.88, 0.76, 0.64, 0.76, 0.88, 1.]);
    c.render(2000., 40.);
    c.policy.reset();
    assert_eq!(c.policy.scale, 1.);
}

#[test]
fn a_slow_scene_with_short_light_intervals_does_not_oscillate() {
    let mut c = Clock::new();
    for _ in 0..4 {
        c.render(3000., 42.);
        c.render(2100., 12.);
    }
    assert_eq!(c.changes, [0.88, 0.76, 0.64]);
}
