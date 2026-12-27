//! Headphone rendering for the seated pinball cabinet. Both channels of
//! music and each impact travel independently from fixed points in the room.
use crate::pinball::{ORIGIN, SPEAKERS, UNITS_PER_METRE};
use glam::{Quat, Vec2, Vec3, vec2};
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy)]
pub(crate) struct Cabinet {
    pub head: Vec3,
    pub rotation: Quat,
    pub center: Vec3,
    pub normal: Vec3,
}
impl Cabinet {
    fn deck(self, at: Vec2) -> Vec3 {
        let offset = (ORIGIN + at - vec2(600., 400.)) / UNITS_PER_METRE;
        self.center + Vec3::X * offset.x + Vec3::X.cross(self.normal) * offset.y
    }
    fn speakers(self) -> [Vec3; 2] {
        // Invert upright() and pinballHead() in room.wgsl. The speaker
        // panel stands vertically at y=10 in upright cabinet coordinates.
        SPEAKERS.map(|p| {
            self.center
                + Vec3::new(
                    p.x - 270.,
                    426. - p.y + 400. * self.normal.z,
                    10. - 400. * self.normal.y,
                ) / UNITS_PER_METRE
        })
    }
    fn path(self, source: Vec3, rate: u32) -> Path {
        let local = self.rotation.inverse() * (source - self.head);
        let distance = local.length();
        let direction = local.normalize_or_zero();
        let pan = direction.x;
        // Level difference and arrival time at each ear. Cap close-up gain
        // so leaning over a coil cannot spike the level of its attack.
        let gain = (1.14 / (0.65 + 0.58 * distance)).min(1.);
        let delay = pan * (0.18 / 343.) * rate as f32;
        Path {
            gain: [
                gain * (1. - 0.72 * pan.max(0.)),
                gain * (1. + 0.72 * pan.min(0.)),
            ],
            delay: [delay.max(0.), (-delay).max(0.)],
            // Soften sources behind the listener, and the far ear.
            shade: [
                0.45 * direction.z.max(0.) + 0.4 * pan.max(0.),
                0.45 * direction.z.max(0.) + 0.4 * (-pan).max(0.),
            ],
        }
    }
}

#[derive(Clone, Default)]
pub(crate) struct Tracking(Arc<Mutex<Option<Cabinet>>>);
impl Tracking {
    pub fn set(&self, pose: Option<Cabinet>) {
        *self.0.lock().unwrap() = pose;
    }
    // The mixer never waits for the OpenXR thread. A missed update leaves
    // the previous path intact for the next 64 frames.
    fn snapshot(&self) -> Option<Cabinet> {
        *self.0.try_lock().ok()?
    }
    pub fn effect(&self, cabinet: Cabinet, at: Vec2, rate: u32, samples: Vec<f32>) -> Voice {
        let source = cabinet.deck(at);
        Voice {
            tracking: self.clone(),
            source,
            rate,
            samples: samples.into_iter(),
            ear: Emitter::new(cabinet.path(source, rate)),
            right: None,
            tail: 32,
        }
    }
    pub fn current(&self) -> Option<Cabinet> {
        *self.0.lock().unwrap()
    }
}

#[derive(Default, Clone, Copy)]
struct Path {
    gain: [f32; 2],
    delay: [f32; 2],
    shade: [f32; 2],
}
#[derive(Default)]
struct Emitter {
    current: Path,
    target: Path,
    // Max interaural delay at 44.1 kHz is less than 24 frames.
    history: [f32; 32],
    previous: [f32; 2],
    tick: usize,
}
impl Emitter {
    fn new(path: Path) -> Self {
        Self {
            current: path,
            target: path,
            ..Default::default()
        }
    }
    fn frame(&mut self, sample: f32) -> [f32; 2] {
        let index = self.tick;
        self.history[index % 32] = sample;
        self.tick = self.tick.wrapping_add(1);
        let smooth = |v: &mut f32, goal: f32| {
            *v += (goal - *v) * 0.01;
            *v
        };
        std::array::from_fn(|i| {
            let gain = smooth(&mut self.current.gain[i], self.target.gain[i]);
            let delay = smooth(&mut self.current.delay[i], self.target.delay[i]);
            let shade = smooth(&mut self.current.shade[i], self.target.shade[i]);
            let j = index.wrapping_sub(delay as usize) % 32;
            let a = self.history[j];
            let value = a + (self.history[(j + 31) % 32] - a) * delay.fract();
            let out = value + (self.previous[i] - value) * shade;
            self.previous[i] = out;
            gain * out
        })
    }
}

#[derive(Default)]
pub(crate) struct Speakers([Emitter; 2]);
impl Speakers {
    pub fn frame(&mut self, tracking: &Tracking, input: [f32; 2], rate: u32) -> [f32; 2] {
        if self.0[0].tick.is_multiple_of(64)
            && let Some(pose) = tracking.snapshot()
        {
            for (ear, source) in self.0.iter_mut().zip(pose.speakers()) {
                ear.target = pose.path(source, rate);
            }
        }
        let [left, right] = &mut self.0;
        let l = left.frame(input[0]);
        let r = right.frame(input[1]);
        [(l[0] + r[0]) * 0.5, (l[1] + r[1]) * 0.5]
    }
}

pub(crate) struct Voice {
    tracking: Tracking,
    source: Vec3,
    rate: u32,
    ear: Emitter,
    samples: std::vec::IntoIter<f32>,
    tail: usize,
    right: Option<f32>,
}
impl Iterator for Voice {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        if let Some(r) = self.right.take() {
            return Some(r);
        }
        if self.ear.tick.is_multiple_of(64)
            && let Some(pose) = self.tracking.snapshot()
        {
            self.ear.target = pose.path(self.source, self.rate);
        }
        let sample = match self.samples.next() {
            Some(sample) => sample,
            None if self.tail > 0 => {
                self.tail -= 1;
                0.
            }
            None => return None,
        };
        let [l, r] = self.ear.frame(sample);
        self.right = Some(r);
        Some(l)
    }
}
impl rodio::Source for Voice {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> u16 {
        2
    }
    fn sample_rate(&self) -> u32 {
        self.rate
    }
    fn total_duration(&self) -> Option<std::time::Duration> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn seated() -> Cabinet {
        let (sin, cos) = crate::pinball::PITCH.sin_cos();
        Cabinet {
            head: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            center: Vec3::new(0., -0.405, -0.88),
            normal: Vec3::new(0., cos, sin),
        }
    }
    #[test]
    fn leaving_the_cabinet_clears_head_tracking_for_effects() {
        let control = crate::music::Control::default();
        let pose = seated();
        control.spatialize(Vec3::X, Some(pose));
        assert!(control.cabinet.current().is_some());
        control.spatialize(Vec3::X, None);
        assert!(control.cabinet.current().is_none());
        control.spatialize(Vec3::X, Some(pose));
        control.stereo();
        assert!(control.cabinet.current().is_none());
    }

    #[test]
    fn equipment_follows_slope_and_speakers_stay_on_upright_panel() {
        let pose = seated();
        let front = pose.deck(vec2(90., 644.));
        let back = pose.deck(vec2(90., 125.));
        let [l, r] = pose.speakers();
        assert!(l.y > back.y && back.y > front.y);
        assert!(l.z < back.z && back.z < front.z);
        assert_eq!(l.x, -r.x);
        assert_eq!(front.x, back.x);
        assert!((l.distance(r) * UNITS_PER_METRE - 432.).abs() < 0.001);
    }
    #[test]
    fn nearer_ear_hears_an_earlier_louder_impact_at_both_sample_rates() {
        let tracking = Tracking::default();
        let pose = seated();
        tracking.set(Some(pose));
        for rate in [24000, 44100] {
            for (x, near) in [(55., 0), (385., 1)] {
                let samples: Vec<_> = tracking
                    .effect(pose, vec2(x, 410.), rate, vec![1.])
                    .collect();
                let far = 1 - near;
                assert!(samples[near] > 0.75 && samples[far] == 0.);
                let peak = samples
                    .iter()
                    .skip(far)
                    .step_by(2)
                    .copied()
                    .fold(0., f32::max);
                assert!(peak > 0.1 && peak < samples[near]);
            }
        }
    }
    #[test]
    fn moving_head_updates_an_already_playing_sound() {
        let mut pose = seated();
        let tracking = Tracking::default();
        tracking.set(Some(pose));
        let mut voice = tracking.effect(pose, vec2(90., 644.), 24000, vec![1.; 4096]);
        let mut read = || {
            let mut out = [0.; 2];
            for _ in 0..1000 {
                out = [voice.next().unwrap(), voice.next().unwrap()];
            }
            out
        };
        let [l, r] = read();
        assert!(l > r);
        pose.head.x = -0.38;
        tracking.set(Some(pose));
        let [l, r] = read();
        assert!(r > l);
        pose.head = Vec3::ZERO;
        pose.rotation = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2);
        tracking.set(Some(pose));
        let [l, r] = read();
        assert!(r > 2. * l);
    }
    #[test]
    fn music_channels_follow_separate_speakers_and_turn_with_the_listener() {
        let tracking = Tracking::default();
        let mut speakers = Speakers::default();
        let mut pose = seated();
        let mut render = |pose, input| {
            tracking.set(Some(pose));
            for _ in 0..1700 {
                speakers.frame(&tracking, input, 44100);
            }
            speakers.frame(&tracking, input, 44100)
        };
        let [l, r] = render(pose, [1., 0.]);
        assert!(l > r);
        let [l, r] = render(pose, [0., 1.]);
        assert!(r > l);
        let centered = render(pose, [1., 1.]);
        assert!((centered[0] - centered[1]).abs() < 0.0001);
        pose.head.z = -0.4;
        assert!(render(pose, [1., 1.])[0] > centered[0]);
        pose.rotation = Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2);
        let [l, r] = render(pose, [1., 1.]);
        assert!(l > 2. * r);
    }
}
