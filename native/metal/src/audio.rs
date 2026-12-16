//! Procedural 48 kHz stereo sound for the standalone app. The measured
//! bands and the approximations behind them are documented in docs/traction.md.
//! Only the audio queue owns the synthesis timeline. No files or samples are
//! loaded by the playback callback.
use crate::{Drive, Route, View};
use std::f32::consts::{PI, TAU};

const RATE: f32 = 48000.;
const DT: f32 = 1. / RATE;

pub struct Audio {
    #[cfg(target_os = "macos")]
    output: Option<device::Queue>,
}

impl Audio {
    pub fn new() -> Self {
        Self {
            #[cfg(target_os = "macos")]
            output: device::Queue::open(),
        }
    }

    pub fn update(&mut self, drive: &Drive, route: &Route) {
        #[cfg(target_os = "macos")]
        if let Some(output) = &self.output {
            output.set(Input::read(drive, route));
        }
        #[cfg(not(target_os = "macos"))]
        let _ = (drive, route);
    }
}

#[derive(Default, Clone, Copy)]
struct Input {
    speed: f32,
    notch: i32,
    fleet: u8,
    tunnel: bool,
    doors: bool,
    buzzer: f64,
    inside: bool,
    warning: bool,
    level: f32,
}

impl Input {
    fn read(drive: &Drive, route: &Route) -> Self {
        // The HUD uses the train centre. Reflections must instead follow
        // the camera through a portal, up to half a train length earlier.
        let limit = route.sample(drive.position as f32).limit;
        let nose = drive.lead(route) + 0.5 * route.car_length;
        let ear = nose
            + match drive.view {
                View::Cab => drive.seat - 1.55,
                View::Saloon => -(10. + crate::sim::SALOON_EYE.z) * route.car_length / 20.,
                View::Front => 0.15,
                View::Chase | View::Platform => 7.8,
                View::Drone => 5.2,
            };
        Self {
            fleet: fleet(&route.code),
            speed: (drive.speed as f32).abs().min(55.),
            notch: if drive.doors {
                0
            } else {
                drive.notch.clamp(-9, 5)
            },
            tunnel: route.sample(ear).tunnel,
            doors: drive.doors,
            buzzer: if drive.doors {
                0.
            } else {
                drive.buzzer.clamp(0., 0.8)
            },
            warning: drive.view == View::Cab && drive.speed * 3.6 > limit as f64 + 0.5,
            inside: matches!(drive.view, View::Cab | View::Saloon),
            level: if drive.paused || drive.muted || drive.help || drive.menu {
                0.
            } else {
                match drive.view {
                    View::Cab | View::Saloon => 0.65,
                    View::Drone => 0.28,
                    _ => 0.8,
                }
            },
        }
    }
}

// Line 2 branches use different fleets. The other branches retain the
// parent route's sound, including the four 312025 services on Line 1.
fn fleet(code: &str) -> u8 {
    match code {
        "K2D" => b'D',
        "K2S" => b'S',
        _ => code.as_bytes().get(1).copied().unwrap_or_default(),
    }
}

fn ramp(start: f32, end: f32, x: f32) -> f32 {
    let t = ((x - start) / (end - start)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn sine(turns: f32) -> f32 {
    (turns * TAU).sin()
}

// First and third carrier groups of a centred three-phase pulse train.
// Sample the projected Fourier coefficient at relative currents +½,+½,-1.
fn pulse(n: f32, depth: f32) -> f32 {
    let w = PI * n;
    8. / (3. * w) * ((w * (0.5 + 0.25 * depth)).sin() - (w * (0.5 - 0.5 * depth)).sin())
}

#[derive(Default)]
struct Osc {
    phase: f32,
    hz: f32,
}

impl Osc {
    fn step(&mut self, target: f32) -> f32 {
        if self.hz == 0. {
            self.hz = target;
        }
        self.hz += 0.0018 * (target - self.hz);
        self.phase = (self.phase + self.hz * DT).fract();
        self.phase
    }
}

struct Pattern {
    low: f32,
    upper: f32,
    brake: f32,
    gear: f32,
    handover: f32,
    next: f32,
}

impl Pattern {
    fn at(fleet: u8, v: f32) -> Self {
        let gear = match fleet {
            b'k' | b'p' => 0.,
            b'2' | b'D' | b'S' | b'5'..=b'8' => 7.07,
            b'3' | b'9' | b'b' | b'j'..=b'n' => 6.53,
            _ => 6.31,
        };
        // Representative lower and upper audible bands, in Hz. Speed
        // breakpoints and the high-speed continuation are estimates.
        let (low, upper) = match fleet {
            b'1' => (210. + 58. * v, 1300. + 74. * (v - 10.).max(0.)),
            b'D' => (120. + 101. * v, 1600.),
            b'S' => (130. + 124. * v, 1111.),
            b'2' | b'3' => (155. + 129. * v, 1112.),
            b'4' => (360. + 22. * v, 1216.),
            b'5' => (70. + 44.5 * v, 184. + 112. * v),
            b'6' => (
                350. - 5. * v.min(7.),
                (320. + 120. * v).min(800.) + 45. * (v - 7.).max(0.),
            ),
            b'7' => (350. + 24. * v + 145. * ramp(4.6, 6., v), 1126. + 35. * v),
            b'8' => (455. + 119. * ramp(0., 2.5, v), 1123. + 44. * v),
            b'9' | b'l' | b'm' => (124. + 124. * v, 1110. + 48. * (v - 6.).max(0.)),
            b'a' => (150. + 103. * v, 1130. + 34. * v),
            b'b' => (150. + 78. * v, 295. + 162. * v),
            b'c' => (672. + 27. * v, 1260. + 19. * v),
            b'd' => (180. + 22. * v, 732. - 18. * v.min(6.)),
            b'e' | b'g' => (106. + 95. * v, 1332. + 67. * (v - 7.).max(0.)),
            b'f' => (688. + 35. * v, 1252. + 27. * v),
            b'h' | b'i' => (565. - 4. * v, 730. + 24. * v),
            b'j' => (100. + 28. * v, 300. + 84. * v),
            b'k' => (200. + 48. * v, 1255. + 44. * (v - 8.).max(0.)),
            b'n' => (165. + 45. * v, 1400.),
            b'o' => (148. + 83. * v, 1100. + 22. * v),
            b'p' => (410. + 30. * v, 1140. - 7. * v),
            _ => (150. + 80. * v, 1110.),
        };
        let brake = if fleet == b'1' {
            1400. + 42. * (v - 10.).max(0.)
        } else {
            upper
        };
        // Trade levels between running oscillators at mode changes.
        // A single oscillator would glide through frequencies not present
        // in the recordings when a pulse pattern changes.
        let (handover, next) = match fleet {
            b'2' | b'S' | b'D' => (ramp(5.5, 7., v), 110. + 29. * v),
            b'4' => (ramp(4., 5.6, v), 270. + 36. * v),
            b'7' | b'8' => (ramp(5., 6., v), 606. + 28. * v),
            b'd' => (ramp(3.5, 4.6, v), 72. + 26. * v),
            b'f' => (ramp(5.5, 6.8, v), 172. + 31. * v),
            _ => (0., 0.),
        };
        Self {
            low,
            upper,
            brake,
            gear,
            handover,
            next,
        }
    }
}

// Unit-peak bandpass resonators colour both broadband contact noise and
// motor harmonics as the rotating orders cross a mechanical resonance.
#[derive(Default)]
struct Mode {
    a: f32,
    b: f32,
    c: f32,
    x: f32,
    xx: f32,
    y: f32,
    yy: f32,
}

impl Mode {
    fn new(hz: f32, q: f32) -> Self {
        let (s, c) = (TAU * hz * DT).sin_cos();
        let alpha = s / (2. * q);
        let scale = 1. / (1. + alpha);
        Self {
            a: 2. * c * scale,
            b: (alpha - 1.) * scale,
            c: alpha * scale,
            ..Self::default()
        }
    }
    fn tick(&mut self, x: f32) -> f32 {
        let y = self.c * (x - self.xx) + self.a * self.y + self.b * self.yy;
        self.xx = self.x;
        self.x = x;
        self.yy = self.y;
        self.y = y;
        y
    }
}

// Fixed-size, callback-local state. Delay memory is only mixed in a tunnel.
#[derive(Default)]
struct Synth {
    last: Input,
    master: f32,
    velocity: f32,
    traction: f32,
    regen: f32,
    air: f32,
    tunnel: f32,
    inside: f32,
    switch: f32,
    wheel: f32,
    noise: u32,
    floor: f32,
    roll: f32,
    treble: f32,
    impact: f32,
    valve: f32,
    jet: f32,
    warning: f32,
    alarm_age: f32,
    door_age: f32,
    buzzer_left: f64,
    buzzer_phase: f32,
    servo: Osc,
    low: Osc,
    power: Osc,
    brake: Osc,
    next: Osc,
    electrical: Osc,
    tooth: Osc,
    rub: Osc,
    body: Mode,
    cover: Mode,
    echo: Delay,
}

struct Delay {
    data: [f32; 1728],
    cursor: usize,
}

impl Default for Delay {
    fn default() -> Self {
        Self {
            data: [0.; 1728],
            cursor: 0,
        }
    }
}

impl Delay {
    fn tick(&mut self, input: f32, tunnel: f32) -> (f32, f32) {
        let i = self.cursor;
        let a = self.data[i];
        let b = self.data[(i + 653) % self.data.len()];
        self.data[i] = tunnel * (input + 0.34 * a);
        self.cursor = (i + 1) % self.data.len();
        (0.36 * tunnel * a, 0.32 * tunnel * b)
    }
}

fn door_tone(fleet: u8, t: f32) -> f32 {
    let gate = ramp(0., 0.02, t) * (1. - ramp(1.65, 1.80, t));
    let tone = match fleet {
        b'1' | b'c' | b'd' | b'f' | b'h' | b'i' => {
            let p = 541. * t + 0.077 * sine(3.8 * t);
            sine(p) + 0.41 * sine(3. * p) + 0.11 * sine(5. * p)
        }
        b'2'..=b'4' | b'S' | b'D' => {
            let age = t % 0.91;
            let (x, d, f) = if age < 0.495 {
                (age, 0.495, 823.)
            } else {
                (age - 0.495, 0.415, 671.)
            };
            ramp(0., 0.012, x)
                * (1. - ramp(d - 0.018, d, x))
                * (sine(f * x) + 0.16 * sine(2. * f * x))
        }
        _ => {
            let bell = |x: f32, f| {
                if x <= 0. {
                    return 0.;
                }
                ramp(0., 0.008, x) * (-4.1 * x).exp() * (sine(x * f) + 0.24 * sine(x * f * 2.008))
            };
            if matches!(fleet, b'5'..=b'8') {
                let age = t % 1.09;
                bell(age, 836.) + bell(age - 0.294, 698.)
            } else {
                bell(t, 532.) + bell(t - 0.69, 532.) + bell(t - 1.31, 799.) + bell(t - 1.53, 1066.)
            }
        }
    };
    0.105 * gate * tone
}

impl Synth {
    fn new() -> Self {
        Self {
            noise: 3569,
            door_age: 3.,
            body: Mode::new(173., 3.2),
            cover: Mode::new(684., 4.6),
            ..Self::default()
        }
    }

    fn random(&mut self) -> f32 {
        self.noise ^= self.noise << 13;
        self.noise ^= self.noise >> 17;
        self.noise ^= self.noise << 5;
        (self.noise as i32 as f32) / 2147483648.
    }

    fn doors(&mut self, input: Input, noise: f32) -> f32 {
        if self.door_age >= 2.3 {
            return 0.;
        }
        let t = self.door_age;
        self.door_age += DT;
        let (start, end) = if input.doors {
            (0.04, 1.52)
        } else {
            (0.49, 1.94)
        };
        let speed = ramp(start, start + 0.22, t) * (1. - ramp(end - 0.3, end, t));
        let p = self.servo.step(267. + 181. * speed);
        let slide = speed * (0.19 * self.roll + 0.025 * sine(p) + 0.012 * sine(2. * p));
        let hit = |x: f32, f| {
            if x < 0. {
                return 0.;
            }
            (0.11 * sine(x * f) + 0.09 * noise) * ramp(0., 0.003, x) * (-26. * x).exp()
        };
        let warn = if input.doors {
            0.
        } else {
            door_tone(input.fleet, t)
        };
        slide + hit(t - start, 206.) + hit(t - end, 112.) + hit(t - end - 0.066, 127.) + warn
    }

    fn render(&mut self, input: Input, samples: &mut [f32]) {
        if self.last.fleet != input.fleet {
            *self = Self::new();
        } else {
            if self.last.doors != input.doors {
                // The Metal simulation locks instantly. On that edge play
                // the two latch strikes, not a second pre-close warning.
                self.door_age = if input.buzzer > 0. { 1.94 } else { 0. };
            }
            if input.notch < 0 && self.last.notch >= 0 || input.notch <= -9 && self.last.notch > -9
            {
                self.valve = if input.notch <= -9 { 0.19 } else { 0.06 };
            } else if input.notch >= 0 && self.last.notch < 0 {
                self.valve = 0.042;
            }
        }
        if input.doors || input.buzzer <= 0. {
            self.buzzer_left = 0.;
        } else if input.buzzer != self.last.buzzer {
            if self.last.buzzer <= 0. {
                self.buzzer_phase = 0.;
            }
            self.buzzer_left = input.buzzer;
        }
        self.last = input;
        if input.level == 0. && self.master < 0.00001 {
            self.master = 0.;
            samples.fill(0.);
            return;
        }
        if input.speed == 0.
            && self.velocity < 0.001
            && self.door_age >= 2.3
            && self.buzzer_left <= 0.
            && self.valve < 0.00001
            && !input.warning
            && self.warning < 0.00001
            && self.traction + self.regen < 0.00001
            && self.impact < 0.00001
        {
            // The event loop can sleep at stations for minutes.
            samples.fill(0.);
            return;
        }
        let p = Pattern::at(input.fleet, input.speed);
        let power = (input.notch as f32 / 5.).clamp(0., 1.) * ramp(0.01, 0.45, input.speed);
        let brake = (-input.notch as f32 / 8.).clamp(0., 1.);
        let regen = if input.notch <= -9 {
            0.
        } else {
            brake * ramp(0.7, 2.2, input.speed)
        };
        let air = (brake - 0.89 * regen).max(0.);
        let slip = if input.fleet == b'5' {
            0.
        } else {
            2.25 * (power - regen)
        };
        let inside = if input.inside { 1. } else { 0. };
        let surfaces = match input.fleet {
            b'p' => 0.,
            b'j' | b'n' => 0.24,
            _ => 1.,
        };
        let electrics = if p.gear > 0. {
            2. * p.gear / (PI * 0.86)
        } else {
            6.8
        };
        let mesh = p.gear * 14. / (PI * 0.86);
        let depth = 0.23 + 0.71 * ramp(0., 14., input.speed);
        let (first, third) = (pulse(1., depth), pulse(3., depth));
        let odd = |carrier| first * sine(carrier) + third * sine(3. * carrier);
        for [left, right] in samples.as_chunks_mut::<2>().0 {
            // Smooth in sample time even after the UI stops sending frames.
            self.master += 0.0025 * (input.level - self.master);
            self.velocity += 0.001 * (input.speed - self.velocity);
            self.traction += 0.0004 * (power - self.traction);
            self.regen += 0.0006 * (regen - self.regen);
            self.air += 0.0008 * (air - self.air);
            self.tunnel += 0.0002 * (input.tunnel as u8 as f32 - self.tunnel);
            self.inside += 0.0006 * (inside - self.inside);
            self.switch += 0.0008 * (p.handover - self.switch);

            let speed = self.velocity;
            let movement = ramp(0.05, 3., speed);
            let pace = (speed / 23.).min(1.);
            let load = self.traction + self.regen;
            let noise = self.random();
            self.floor += 0.019 * (noise - self.floor);
            self.roll += 0.125 * (noise - self.roll);
            self.treble += 0.53 * (noise - self.treble);
            let hiss = noise - self.treble;

            let phase = self.electrical.step((speed * electrics + slip).max(0.));
            let (s, c) = (TAU * 2. * phase).sin_cos();
            // Sidebands track twice the electrical frequency. A separate
            // regenerative carrier avoids sweeping 1300 to 1400 Hz.
            let cp = self.power.step(0.5 * p.upper);
            let cb = self.brake.step(0.5 * p.brake);
            let (main, quad) = (2. * TAU * cp).sin_cos();
            let acc = self.traction * (main * (1. + 0.68 * c) + 0.26 * quad * s);
            let braking = self.regen * sine(2. * cb) * (1. + 1.08 * c);
            let pulses = (self.traction * odd(cp) + self.regen * odd(cb)) * sine(3. * phase);
            let lower = load * sine(self.low.step(p.low));
            let next = load * sine(self.next.step(p.next));
            let pitch = (0.026 * (acc + braking) + 0.017 * (lower + pulses)) * (1. - self.switch)
                + 0.032 * next * self.switch;
            let high = ramp(7., 20., speed);
            let motor = (1. - high) * pitch
                + load
                    * (0.013 * s
                        + (0.006 + 0.015 * high) * sine(6. * phase)
                        + 0.004 * sine(12. * phase));
            let tooth = self.tooth.step(speed * mesh);
            let gears = movement
                * (0.004 + 0.008 * load)
                * (sine(tooth) + 0.24 * sine(tooth * 2.))
                * (1. + 0.34 * self.roll);
            // Two axle impacts per 25 m rail joint; tyres and maglev skip them.
            if surfaces == 1. {
                let prev = self.wheel;
                self.wheel += speed * DT;
                if self.wheel >= 25. || (prev < 2.1 && self.wheel >= 2.1) {
                    self.wheel %= 25.;
                    self.impact = (0.04 + 0.39 * noise * noise) * pace;
                }
            }
            self.impact *= 0.99932;
            let rails = movement
                * (0.15 + 0.39 * pace)
                * (0.45 + 0.55 * surfaces)
                * (self.floor + 0.24 * (self.roll - self.floor))
                + self.impact * self.roll;
            let wind = pace * pace * (0.046 - 0.025 * self.inside);
            self.valve *= 0.99979;
            self.jet += 0.009 * (self.valve - self.jet);
            // Friction comes forward only as the electric brake fades out.
            let rub = self.rub.step(1655. + 46. * speed + 18. * self.roll);
            let pad = ramp(0.1, 0.75, speed)
                * (1. - ramp(2.4, 7., speed))
                * (0.014 * sine(rub) + 0.003 * sine(2. * rub));
            let brakes = self.jet * hiss
                + self.air
                    * (pad
                        + movement
                            * (0.10 * self.treble + 0.04 * hiss)
                            * (1. - 0.65 * ramp(2., 10., speed)))
                    * surfaces;
            let door = self.doors(input, noise);
            // Gameplay overspeed reminder, with a soft attack and release.
            let warn = if input.warning { 1. } else { 0. };
            self.warning += 0.002 * (warn - self.warning);
            let chirp = if self.warning > 0.00001 {
                let x = self.alarm_age;
                self.alarm_age = (x + DT).fract();
                let pulse = |t| ramp(0., 0.008, t) * (1. - ramp(0.115, 0.13, t));
                self.warning * 0.062 * (pulse(x) + pulse(x - 0.2)) * sine(880. * x)
            } else {
                self.alarm_age = 0.;
                0.
            };
            let vibration = motor + gears + 0.08 * load * self.roll;
            let frame_mode = self.body.tick(vibration + 0.42 * rails);
            let cover = self.cover.tick(vibration);
            // Run on the sample clock between simulation updates. A frame
            // held on pause must neither restart nor consume the buzzer.
            let buzzer = if self.buzzer_left > 0. {
                let t = (0.8 - self.buzzer_left) as f32;
                let p = self.buzzer_phase;
                self.buzzer_phase = (p + 420. * DT) % 10.;
                if input.level > 0. {
                    self.buzzer_left -= 1. / RATE as f64;
                }
                0.105
                    * ramp(0., 0.012, t)
                    * ramp(0., 0.016, 0.8 - t)
                    * (sine(p) + 0.34 * sine(3. * p) + 0.16 * sine(5. * p))
                    * (1. + 0.13 * sine(p / 10.))
            } else {
                0.
            };
            let center =
                rails + motor + gears + brakes + door + chirp + 0.46 * frame_mode + 0.24 * cover;
            let (l, r) = self.echo.tick(center, self.tunnel);
            let other = self.random();
            *left = 0.85 * (self.master * (center + buzzer + l + wind * noise)).tanh();
            *right = 0.85
                * (self.master
                    * (center + 0.94 * buzzer + r + wind * other - 0.08 * motor - 0.18 * cover))
                    .tanh();
        }
    }
}

#[cfg(target_os = "macos")]
mod device {
    use super::{Input, RATE, Synth};
    use std::{
        ffi::c_void,
        ptr,
        sync::{
            Arc, Mutex,
            atomic::{AtomicBool, Ordering},
        },
        time::{Duration, Instant},
    };

    const FRAMES: usize = 512;
    const BYTES: u32 = (FRAMES * 2 * size_of::<f32>()) as u32;
    type Handle = *mut c_void;

    #[repr(C)]
    struct Format {
        rate: f64,
        id: u32,
        flags: u32,
        packet_bytes: u32,
        packet_frames: u32,
        frame_bytes: u32,
        channels: u32,
        bits: u32,
        reserved: u32,
    }

    // AudioQueueBuffer prefix. The packet-description fields are not
    // used by constant-width LPCM. The queue allocates and frees buffers.
    #[repr(C)]
    struct Buffer {
        capacity: u32,
        data: *mut f32,
        size: u32,
    }

    #[link(name = "AudioToolbox", kind = "framework")]
    unsafe extern "C" {
        fn AudioQueueNewOutput(
            format: *const Format,
            callback: unsafe extern "C" fn(Handle, Handle, *mut Buffer),
            context: Handle,
            run_loop: Handle,
            mode: Handle,
            flags: u32,
            out: *mut Handle,
        ) -> i32;
        fn AudioQueueAllocateBuffer(queue: Handle, size: u32, buffer: *mut *mut Buffer) -> i32;
        fn AudioQueueEnqueueBuffer(
            queue: Handle,
            buffer: *mut Buffer,
            packets: u32,
            descriptions: *const c_void,
        ) -> i32;
        fn AudioQueueStart(queue: Handle, time: *const c_void) -> i32;
        fn AudioQueueStop(queue: Handle, immediate: u8) -> i32;
        fn AudioQueueDispose(queue: Handle, immediate: u8) -> i32;
    }

    struct State {
        input: Mutex<(Input, Instant)>,
        synth: Mutex<Synth>,
        closed: AtomicBool,
    }

    pub(super) struct Queue {
        raw: Handle,
        state: Arc<State>,
    }

    impl Queue {
        pub(super) fn open() -> Option<Self> {
            let state = Arc::new(State {
                input: Mutex::new((Input::default(), Instant::now())),
                synth: Mutex::new(Synth::new()),
                closed: AtomicBool::new(false),
            });
            let format = Format {
                rate: RATE as f64,
                id: u32::from_be_bytes(*b"lpcm"),
                flags: 1 | 8, // kAudioFormatFlagIsFloat | kAudioFormatFlagIsPacked
                packet_bytes: 8,
                packet_frames: 1,
                frame_bytes: 8,
                channels: 2,
                bits: 32,
                reserved: 0,
            };
            let mut raw = ptr::null_mut();
            // SAFETY: context has a stable address through synchronous disposal.
            // A null run loop gives AudioToolbox its own playback thread.
            unsafe {
                let status = AudioQueueNewOutput(
                    &format,
                    refill,
                    Arc::as_ptr(&state).cast_mut().cast(),
                    ptr::null_mut(),
                    ptr::null_mut(),
                    0,
                    &mut raw,
                );
                if status != 0 || raw.is_null() {
                    return None;
                }
                let queue = Self { raw, state };
                for _ in 0..3 {
                    let mut buffer = ptr::null_mut();
                    if AudioQueueAllocateBuffer(raw, BYTES, &mut buffer) != 0 || buffer.is_null() {
                        return None;
                    }
                    let data = (*buffer).data;
                    if (*buffer).capacity < BYTES || data.is_null() || !data.is_aligned() {
                        return None;
                    }
                    // Prime with initialized silence. Each subsequent callback
                    // can safely build a slice of floats of the same length.
                    data.write_bytes(0, FRAMES * 2);
                    (*buffer).size = BYTES;
                    if AudioQueueEnqueueBuffer(raw, buffer, 0, ptr::null()) != 0 {
                        return None;
                    }
                }
                if AudioQueueStart(raw, ptr::null()) != 0 {
                    return None;
                }
                Some(queue)
            }
        }

        pub(super) fn set(&self, input: Input) {
            // Only the UI thread may wait. The audio side takes a snapshot
            // without blocking or keeps using its previous one.
            if let Ok(mut frame) = self.state.input.lock() {
                *frame = (input, Instant::now());
            }
        }
    }

    unsafe extern "C" fn refill(ctx: Handle, queue: Handle, buffer: *mut Buffer) {
        // SAFETY: Only our primed buffers can be returned here. AudioToolbox
        // hands the client exclusive access until the buffer is re-enqueued.
        // Queue::drop synchronously drains callbacks before releasing State.
        let state = unsafe { &*ctx.cast::<State>() };
        if state.closed.load(Ordering::Acquire) {
            return;
        }
        let samples = unsafe { std::slice::from_raw_parts_mut((*buffer).data, FRAMES * 2) };
        if let Ok(mut synth) = state.synth.try_lock() {
            // If macOS stops scheduling the hidden window, do not leave
            // propulsion or a warning playing indefinitely. A stationary
            // door cycle can finish while the renderer sleeps.
            let input = state.input.try_lock().map_or(synth.last, |v| {
                let (mut input, stamp) = *v;
                if input.speed > 0. && stamp.elapsed() > Duration::from_millis(950) {
                    input.level = 0.;
                }
                input
            });
            synth.render(input, samples);
        } else {
            samples.fill(0.);
        }
        if !state.closed.load(Ordering::Acquire) {
            // SAFETY: exclusive ownership ends at the enqueue call.
            unsafe {
                (*buffer).size = BYTES;
                if AudioQueueEnqueueBuffer(queue, buffer, 0, ptr::null()) != 0 {
                    state.closed.store(true, Ordering::Release);
                }
            }
        }
    }

    impl Drop for Queue {
        fn drop(&mut self) {
            self.state.closed.store(true, Ordering::Release);
            // SAFETY: The queue is uniquely owned here. Synchronous stop
            // can call refill; closed prevents re-enqueuing during shutdown.
            unsafe {
                AudioQueueStop(self.raw, 1);
                if AudioQueueDispose(self.raw, 1) != 0 {
                    // A device failure must never make a late callback use a
                    // dangling context if teardown could not be confirmed.
                    std::mem::forget(self.state.clone());
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // No output device or mixer initialization in sample tests.
    fn frame(code: &str) -> Input {
        Input {
            fleet: fleet(code),
            speed: 5.,
            notch: 5,
            inside: true,
            level: 0.65,
            ..Input::default()
        }
    }
    fn listen(engine: &mut Synth, frame: Input, frames: usize) -> Vec<f32> {
        let mut stereo = vec![0.; frames * 2];
        for block in stereo.chunks_mut(1024) {
            engine.render(frame, block);
        }
        assert!(stereo.iter().all(|x| x.is_finite() && x.abs() < 0.85));
        stereo.into_iter().step_by(2).collect()
    }
    fn tone(samples: &[f32], hz: f32) -> f32 {
        let (mut x, mut y) = (0., 0.);
        for (i, &v) in samples.iter().enumerate() {
            let (s, c) = (i as f32 * DT * TAU * hz).sin_cos();
            x += v * s;
            y += v * c;
        }
        2. * x.hypot(y) / samples.len() as f32
    }
    fn rms(samples: &[f32]) -> f32 {
        (samples.iter().map(|x| x * x).sum::<f32>() / samples.len() as f32).sqrt()
    }

    #[test]
    fn power_regeneration_and_emergency_use_distinct_sounds() {
        let mut synth = Synth::new();
        let mut f = frame("K1S");
        let power = listen(&mut synth, f, 48000);
        assert!(tone(&power[24000..], 1300.) > 0.009);
        assert!(tone(&power[24000..], 1400.) < 0.002);
        let electrical = f.speed * 6.31 * 2. / (0.86 * PI) + 2.25;
        assert!(tone(&power[24000..], 1300. + 2. * electrical) > 0.003);
        for center in [650., 1950.] {
            assert!(tone(&power[24000..], center + 3. * electrical) > 0.00035);
        }
        f.notch = -8;
        let regen = listen(&mut synth, f, 48000);
        assert!(tone(&regen[24000..], 1400.) > 0.009);
        assert!(tone(&regen[24000..], 1300.) < 0.002);
        f.notch = -9;
        let air = listen(&mut synth, f, 48000);
        assert!(tone(&air[24000..], 1400.) < 0.002);
        assert!(rms(&air[..4800]) > 0.01 && synth.regen < 0.001 && synth.air > 0.99);
    }

    #[test]
    fn brake_friction_takes_over_at_walking_speed() {
        let mut f = frame("K1");
        let mut s = Synth::new();
        f.speed = 1.;
        f.notch = -7;
        let brake = listen(&mut s, f, 48000);
        assert!(s.air > 0.7 && s.regen < 0.12);
        assert!(tone(&brake[24000..], 1701.) > 0.003);
        f.notch = 0;
        let coast = listen(&mut s, f, 48000);
        assert!(tone(&coast[24000..], 1701.) < 0.001);
    }

    #[test]
    fn branch_and_fleet_specific_departure_bands() {
        for (code, hz) in [("K2D", 1600.), ("K2S", 1111.), ("K7", 1266.), ("K8", 1299.)] {
            let mut f = frame(code);
            f.speed = 4.;
            let audio = listen(&mut Synth::new(), f, 36000);
            assert!(tone(&audio[12000..], hz) > 0.009, "{code} {hz}");
        }
        assert_eq!(fleet("K5M"), fleet("K5"));
        assert_eq!(fleet("KcS"), fleet("Kc"));
        assert_eq!(Pattern::at(fleet("Kk"), 5.).gear, 0.);
        assert_eq!(Pattern::at(fleet("Kp"), 5.).gear, 0.);
    }

    #[test]
    fn overspeed_reminder_follows_cab_and_clears() {
        let mut f = frame("K3");
        f.notch = 0;
        f.warning = true;
        let mut s = Synth::new();
        let cab = listen(&mut s, f, 24000);
        assert!(tone(&cab[500..4800], 880.) > 0.02);
        assert!(tone(&cab[17000..23000], 880.) < 0.003);
        f.warning = false;
        let clear = listen(&mut s, f, 48000);
        assert!(tone(&clear[24500..28800], 880.) < 0.003);
    }

    #[test]
    fn departure_buzzer_lasts_800_ms_once_and_stops_on_reopening() {
        let mut s = Synth::new();
        let mut f = frame("K1");
        f.speed = 0.;
        f.notch = 0;
        f.doors = true;
        listen(&mut s, f, 1024);
        f.doors = false;
        f.buzzer = 0.8;
        let locked = listen(&mut s, f, 48000);
        assert!(tone(&locked[4800..36000], 420.) > 0.035);
        assert!(tone(&locked[4800..36000], 541.) < 0.001);
        assert!(rms(&locked[36000..37440]) > 0.02);
        assert!(locked[38400..].iter().all(|x| *x == 0.));
        f.buzzer = 0.;
        listen(&mut s, f, 1024);
        f.buzzer = 0.8;
        listen(&mut s, f, 4800);
        f.level = 0.;
        listen(&mut s, f, 48000);
        assert!((s.buzzer_left - 0.7).abs() < 0.0001);
        f.level = 0.65;
        f.doors = true;
        f.buzzer = 0.;
        let opened = listen(&mut s, f, 12000);
        assert_eq!(s.buzzer_left, 0.);
        assert!(tone(&opened, 420.) < 0.003);
    }

    #[test]
    fn door_warnings_only_on_closing_and_do_not_retrigger() {
        for (code, hz) in [("K1", 541.), ("K2D", 823.), ("K7", 836.), ("Ke", 532.)] {
            let mut f = frame(code);
            f.speed = 0.;
            f.notch = 0;
            let mut s = Synth::new();
            assert!(listen(&mut s, f, 2048).iter().all(|x| *x == 0.));
            f.doors = true;
            let open = listen(&mut s, f, 24000);
            f.doors = false;
            let close = listen(&mut s, f, 120000);
            let a = tone(&open[2400..12000], hz);
            let b = tone(&close[2400..12000], hz);
            assert!(b > 0.01 && b > 5. * a, "{code}: {a} vs {b}");
            assert!(close[116000..].iter().all(|x| *x == 0.));
        }
    }

    #[test]
    fn no_callback_seam_and_pause_fades_without_extra_ui_events() {
        let mut s = Synth::new();
        let mut f = frame("KoS");
        f.speed = 50.;
        f.tunnel = true;
        let mut whole = vec![0.; 96000];
        s.render(f, &mut whole);
        let mut split = vec![0.; whole.len()];
        let mut other = Synth::new();
        for block in split.as_chunks_mut::<256>().0 {
            other.render(f, block);
        }
        assert_eq!(split.iter().zip(&whole).position(|(a, b)| a != b), None);
        assert!(rms(&split) > 0.01 && rms(&split) < 0.2);
        assert!(split.iter().all(|x| x.abs() < 0.85));
        assert!(split.iter().sum::<f32>().abs() / (split.len() as f32) < 0.005);
        f.level = 0.;
        let paused = listen(&mut s, f, 9600);
        assert!(rms(&paused[..300]) > 0.001);
        assert!(paused[6000..].iter().all(|x| *x == 0.));
    }

    #[test]
    fn tunnel_reflections_do_not_leak_onto_surface_tracks() {
        let mut delay = Delay::default();
        for _ in 0..2000 {
            assert_eq!(delay.tick(1., 0.), (0., 0.));
        }
        assert_eq!(delay.tick(0., 1.), (0., 0.));
        for _ in 0..2000 {
            delay.tick(1., 1.);
        }
        let (l, r) = delay.tick(0., 1.);
        assert!(l > 0. && r > 0.);
        assert_eq!(delay.tick(0., 0.), (0., 0.));
    }

    #[test]
    fn cab_leaves_a_line_one_tunnel_before_the_train_centre() {
        let route = Route::catalog()
            .into_iter()
            .find(|r| r.code == "K1" && r.dir == 1)
            .unwrap();
        let mut d = Drive::new(&route.stops[0]);
        let exit = (0..route.length as usize)
            .step_by(4)
            .find(|&m| route.sample(m as f32).tunnel && !route.sample(m as f32 + 4.).tunnel)
            .expect("Line 1 has a tunnel exit");
        d.position = exit as f64 - 40.;
        let center = route.sample(d.position as f32);
        assert!(center.tunnel);
        d.speed = (center.limit as f64 + 1.) / 3.6;
        let f = Input::read(&d, &route);
        assert!(f.inside && !f.tunnel && f.warning);
        d.view(View::Saloon);
        let saloon = Input::read(&d, &route);
        assert!(saloon.inside && !saloon.tunnel && !saloon.warning);
        d.view(View::Front);
        let outside = Input::read(&d, &route);
        assert!(!outside.inside && !outside.warning);
        d.view(View::Cab);
        d.speed = center.limit as f64 / 3.6;
        assert!(!Input::read(&d, &route).warning);
        d.menu = true;
        assert_eq!(Input::read(&d, &route).level, 0.);
    }
}
