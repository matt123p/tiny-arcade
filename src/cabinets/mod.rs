//! Games with shared arcade controls and separate runs.
mod art;
mod orchard;
pub use orchard::marquee as orchard_marquee;
mod ferry;
mod flight;
mod flux;
mod marble;
mod quarry;
mod siege;
pub mod volt;

use crate::{
    audio::Audio,
    canvas::Canvas,
    impact::Impact,
    leaderboard::Board,
    music::Theme,
    render::{Gpu, Scene},
    stage_ui::{self, Button, Hud, Phase},
    storage,
};
use glam::Vec2;
use winit::keyboard::{Key, KeyCode};

const TICKS_PER_SECOND: u32 = 120;
const STEP: f32 = 1. / TICKS_PER_SECOND as f32;
const TRACKS: &[Theme] = &[
    Theme::Heroes,
    Theme::Stars,
    Theme::Fear,
    Theme::Lasers,
    Theme::Epic,
    Theme::Techno,
    Theme::Raceway,
    Theme::Roadway,
    Theme::RoadwayClimax,
    Theme::Garage,
    Theme::Puddle,
    Theme::Acorn,
    Theme::Solitaire,
    Theme::Launcher,
    Theme::Bossa,
    Theme::NeonUnderworld,
    Theme::Adrift,
    Theme::Hitman,
    Theme::ColdFunk,
    Theme::Silent,
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Quarry,
    Ferry,
    Coil,
    Volt,
    Siege,
    Marble,
    Flux,
}

impl Kind {
    fn burst_duration(self) -> f32 {
        if self == Self::Volt { 0.62 } else { 0.36 }
    }

    pub const ALL: [Self; 7] = [
        Self::Quarry,
        Self::Ferry,
        Self::Coil,
        Self::Volt,
        Self::Siege,
        Self::Marble,
        Self::Flux,
    ];
    pub fn title(self) -> &'static str {
        match self {
            Self::Quarry => "Comet Quarry",
            Self::Ferry => "Ember Ferry",
            Self::Coil => "Orchard Coil",
            Self::Volt => "Volt Vixen",
            Self::Siege => "Vector Siege",
            Self::Marble => "Marble Drift",
            Self::Flux => "Flux Fence",
        }
    }
    // Orchard Coil keeps the original coil storage keys for existing saves.
    fn table(self) -> &'static str {
        match self {
            Self::Quarry => "quarry-scores.txt",
            Self::Ferry => "ferry-scores.txt",
            Self::Coil => "coil-scores.txt",
            Self::Volt => "volt-scores.txt",
            Self::Siege => "siege-scores.txt",
            Self::Marble => "marble-scores.txt",
            Self::Flux => "flux-scores.txt",
        }
    }
    fn mute_file(self) -> &'static str {
        match self {
            Self::Quarry => "quarry-mute.txt",
            Self::Ferry => "ferry-mute.txt",
            Self::Coil => "coil-mute.txt",
            Self::Volt => "volt-mute.txt",
            Self::Siege => "siege-mute.txt",
            Self::Marble => "marble-mute.txt",
            Self::Flux => "flux-mute.txt",
        }
    }
    fn playlist(self) -> &'static str {
        match self {
            Self::Quarry => "quarry-music.txt",
            Self::Ferry => "ferry-music.txt",
            Self::Coil => "coil-music.txt",
            Self::Volt => "volt-music.txt",
            Self::Siege => "siege-music.txt",
            Self::Marble => "marble-music.txt",
            Self::Flux => "flux-music.txt",
        }
    }
    fn default_track(self) -> Theme {
        match self {
            Self::Quarry => Theme::Adrift,
            Self::Ferry => Theme::Hitman,
            Self::Coil => Theme::ColdFunk,
            Self::Volt => Theme::NeonUnderworld,
            Self::Siege => Theme::Lasers,
            Self::Marble => Theme::Techno,
            Self::Flux => Theme::Stars,
        }
    }
    fn track(self, saved: Option<&str>) -> usize {
        TRACKS
            .iter()
            .position(|theme| Some(theme.title()) == saved.map(str::trim))
            .unwrap_or_else(|| {
                TRACKS
                    .iter()
                    .position(|&theme| theme == self.default_track())
                    .unwrap()
            })
    }
}

enum World {
    Quarry(quarry::Quarry),
    Ferry(ferry::Ferry),
    Coil(orchard::Garden),
    Volt(volt::Flight),
    Siege(siege::Arena),
    Marble(marble::Race),
    Flux(flux::Field),
}
impl World {
    fn new(k: Kind, stage: u32) -> Self {
        match k {
            Kind::Quarry => Self::Quarry(quarry::Quarry::new(stage)),
            Kind::Ferry => Self::Ferry(ferry::Ferry::new(stage)),
            Kind::Flux => Self::Flux(flux::Field::new(stage)),
            Kind::Marble => Self::Marble(marble::Race::new(stage)),
            Kind::Siege => Self::Siege(siege::Arena::new(stage)),
            Kind::Volt => Self::Volt(volt::Flight::new(stage)),
            Kind::Coil => Self::Coil(orchard::Garden::new(stage)),
        }
    }
    fn backdrop(
        &self,
        c: &mut Canvas,
        stage: u32,
        fonts: &crate::canvas::Fonts,
        prompts: crate::prompts::Prompts,
        layered: bool,
    ) {
        match self {
            Self::Quarry(_) => quarry::backdrop(c, stage),
            Self::Ferry(f) => f.backdrop(c, stage),
            Self::Siege(_) => c.poly(
                &[(0., 0.), (1200., 0.), (1200., 800.), (0., 800.)],
                siege::SKY,
            ),
            Self::Volt(v) => v.backdrop(c, fonts, layered),
            Self::Flux(_) => flux::backdrop(c, stage, fonts, prompts),
            Self::Marble(_) => marble::backdrop(c, stage),
            Self::Coil(g) => g.backdrop(c, stage),
        }
    }
    fn draw(&self, s: &mut Scene, t: f32, hit: Option<Impact<Vec2>>, ready: bool) {
        match self {
            Self::Quarry(q) => q.draw(s, t, hit.is_some()),
            Self::Ferry(f) => f.draw(s, t, hit.is_some()),
            Self::Siege(_) => return,
            Self::Volt(v) => v.draw(s, t, hit.is_some()),
            Self::Flux(g) => g.draw(s, t, hit),
            Self::Marble(r) => return r.draw(s, t, hit),
            Self::Coil(g) => g.draw(s, t, hit, ready),
        }
        if let Some(i) = hit {
            art::impact(s, i);
        }
    }
    fn respawn(&mut self) {
        match self {
            Self::Quarry(q) => q.respawn(),
            Self::Ferry(f) => f.respawn(),
            Self::Siege(a) => a.respawn(),
            Self::Volt(v) => v.respawn(),
            Self::Flux(g) => g.respawn(),
            Self::Marble(r) => r.respawn(),
            Self::Coil(g) => g.respawn(),
        }
    }
}

#[derive(Default)]
struct Input {
    left: bool,
    right: bool,
    up: bool,
    down: bool,
    fire: bool,
    draw_button: bool,
    reverse: bool,
    pulse: bool,
    tracks: [bool; 4],
}
#[derive(Default)]
struct Events {
    points: u32,
    bursts: Vec<(Vec2, f32)>,
    tones: Vec<(f32, f32, f32)>,
}
impl Events {
    fn award(&mut self, points: u32, p: Vec2) {
        self.bursts.push((p, 0.));
        self.points += points;
        self.tones.push((550., 1080., 0.13));
    }
}
enum Outcome {
    Play,
    Crash(Vec2),
    Clear,
}

#[derive(PartialEq)]
struct Display {
    choice: Option<stage_ui::Choice>,
    timer_flash: bool,
    flight_seconds: Option<u32>,
    boss_status: Option<stage_ui::BossStatus>,
    hud: Hud,
    count: usize,
    track: usize,
    selector: i8,
}

pub struct Cabinet {
    kind: Kind,
    single_stick: bool,
    start_stage: u32,
    world: World,
    phase: Phase,
    stage: u32,
    lives: u8,
    events: Events,
    hit: Option<Impact<Vec2>>,
    clear: f32,
    countdown: u32,
    input: Input,
    elapsed: f32,
    time: f32,
    played_ticks: u32,
    pub(crate) board: Board,
    mouse: Vec2,
    muted: bool,
    track: usize,
    track_dirty: bool,
    upload: bool,
    layered: bool,
    display: Option<Display>,
}
impl Cabinet {
    fn new(kind: Kind, stage: u32) -> Self {
        Self {
            kind,
            single_stick: false,
            start_stage: if kind == Kind::Marble {
                (marble::level(stage) - 1) * marble::PER_LEVEL + 1
            } else {
                1
            },
            world: World::new(kind, stage),
            stage,
            lives: 3,
            phase: Phase::Ready,
            hit: None,
            clear: 0.,
            countdown: 0,
            input: Input::default(),
            events: Events::default(),
            elapsed: 0.,
            time: 0.,
            played_ticks: 0,
            board: Board::default(),
            mouse: Vec2::splat(-100.),
            muted: false,
            track: kind.track(None),
            track_dirty: false,
            upload: true,
            layered: false,
            display: None,
        }
    }
    pub fn load(kind: Kind) -> Self {
        let mut c = Self::new(kind, 1);
        if kind == Kind::Siege {
            c.single_stick = storage::load("siege-controls.txt").as_deref() == Some("single");
        }
        c.board = Board::load(kind.table());
        c.muted = storage::load_mute(kind.mute_file());
        c.track = kind.track(storage::load(kind.playlist()).as_deref());
        c
    }
    pub fn persist(&mut self) {
        self.board.persist(self.kind.table());
        if std::mem::take(&mut self.track_dirty)
            && let Err(e) = storage::save(self.kind.playlist(), TRACKS[self.track].title())
        {
            eprintln!("Could not save track for {}: {e}", self.kind.title());
        }
    }
    pub fn music(&self) -> Theme {
        TRACKS[self.track]
    }
    fn change_track(&mut self, dir: i8) {
        self.track = (self.track as i32 + dir as i32).rem_euclid(TRACKS.len() as i32) as usize;
        self.track_dirty = true;
    }
    pub fn show(&mut self, p: Vec2) {
        self.mouse = p;
        self.upload = true;
        self.display = None;
    }
    pub fn scores_visible(&self) -> bool {
        self.board.visible()
    }
    pub(crate) fn quit(&mut self) {
        self.restart();
    }
    pub fn playing(&self) -> bool {
        self.phase == Phase::Playing
    }
    pub fn over(&self) -> bool {
        self.phase == Phase::Over
    }
    pub fn paused(&self) -> bool {
        self.phase == Phase::Paused
    }
    pub fn pause(&mut self) {
        self.input = Input::default();
        if let World::Coil(g) = &mut self.world {
            g.clear_input();
        }
        if self.playing() {
            self.phase = Phase::Paused;
        }
    }
    fn restart(&mut self) {
        self.stage = self.start_stage;
        self.lives = 3;
        self.hit = None;
        self.clear = 0.;
        self.countdown = 0;
        self.time = 0.;
        self.played_ticks = 0;
        self.elapsed = 0.;
        self.input = Input::default();
        self.events = Events::default();
        self.world = World::new(self.kind, self.stage);
        self.phase = Phase::Ready;
        self.upload = true;
    }
    fn start(&mut self) {
        if self.phase == Phase::Over {
            self.restart();
        }
        if self.phase == Phase::Ready && self.kind == Kind::Volt {
            self.countdown = volt::COUNTDOWN;
        }
        if self.phase == Phase::Ready
            && let World::Flux(g) = &mut self.world
        {
            g.launch(self.time);
        }
        self.phase = Phase::Playing;
    }
    pub fn pointer(&mut self, p: Vec2) {
        self.mouse = p;
    }
    pub fn siege_layout(&self) -> &'static str {
        if self.single_stick {
            "siege-steer"
        } else {
            "siege"
        }
    }
    fn choosing_level(&self) -> bool {
        self.kind == Kind::Marble
            && matches!(self.phase, Phase::Ready | Phase::Over)
            && !self.board.visible()
    }
    fn choose_level(&mut self, index: usize) {
        self.start_stage = 1 + index as u32 * marble::PER_LEVEL;
        self.restart();
    }
    fn choice_at_pointer(&self) -> Option<usize> {
        if self.choosing_level() {
            stage_ui::Choice::at(self.mouse, marble::LEVELS.len(), self.over())
        } else if self.choosing_controls() {
            stage_ui::Choice::at(self.mouse, 2, self.over())
        } else {
            None
        }
    }
    fn choosing_controls(&self) -> bool {
        self.kind == Kind::Siege
            && matches!(self.phase, Phase::Ready | Phase::Over)
            && !self.board.visible()
    }
    fn choose_controls(&mut self, single: bool) {
        self.single_stick = single;
        self.input = Input::default();
        if let Err(err) =
            storage::save("siege-controls.txt", if single { "single" } else { "twin" })
        {
            eprintln!("Could not save tank controls: {err}");
        }
    }
    fn selector(&self) -> i8 {
        if self.paused() || self.over() {
            0
        } else {
            stage_ui::track_button(self.mouse)
        }
    }
    pub fn interactive(&self) -> bool {
        if self.board.visible() && !crate::launcher::HOME.hit(self.mouse) {
            return self.board.interactive(self.mouse);
        }
        self.over_draw_button()
            || self.choice_at_pointer().is_some()
            || self.selector() != 0
            || stage_ui::button(self.mouse, self.phase).is_some()
    }
    fn over_draw_button(&self) -> bool {
        self.kind == Kind::Flux
            && self.phase == Phase::Playing
            && !self.board.visible()
            && self.clear <= 0.
            && self.hit.is_none()
            && flux::draw_button(self.mouse)
    }
    pub fn mouse(&mut self, down: bool) -> bool {
        // Release a captured Draw even if the pointer has left the button.
        if !down {
            self.input.draw_button = false;
            return false;
        }
        if self.over_draw_button() {
            self.input.draw_button = true;
            return false;
        }
        self.click()
    }
    pub fn click(&mut self) -> bool {
        if self.board.visible() && !crate::launcher::HOME.hit(self.mouse) {
            self.board.click(self.mouse);
            return false;
        }
        if let Some(index) = self.choice_at_pointer() {
            if self.choosing_level() {
                self.choose_level(index);
            } else {
                self.choose_controls(index == 1);
            }
            return false;
        }
        if self.selector() != 0 {
            self.change_track(self.selector());
            return false;
        }
        match stage_ui::button(self.mouse, self.phase) {
            Some(Button::Arcade) => {
                self.pause();
                return true;
            }
            Some(Button::Quit) => {
                self.quit();
                return true;
            }
            Some(Button::Pause) => self.pause(),
            Some(Button::Start) => self.start(),
            Some(Button::Scores) => {
                self.pause();
                self.board.open();
            }
            Some(Button::Sound) => {
                crate::storage::toggle_mute(self.kind.mute_file(), &mut self.muted)
            }
            None => {
                if self.phase == Phase::Playing
                    && self.hit.is_none()
                    && self.clear <= 0.
                    && let World::Coil(g) = &mut self.world
                {
                    g.click(self.mouse);
                }
            }
        }
        false
    }
    pub fn key(&mut self, code: KeyCode, logical: &Key, down: bool) -> bool {
        use KeyCode::*;
        if self.board.visible() {
            if down {
                self.board.key(code, logical);
            }
            return false;
        }
        match code {
            Escape if down && self.phase == Phase::Playing => self.pause(),
            Escape | F1 if down => {
                self.pause();
                return true;
            }
            ArrowLeft | KeyA | ArrowRight | KeyD if down && self.choosing_level() => {
                let delta = if matches!(code, ArrowLeft | KeyA) {
                    -1
                } else {
                    1
                };
                let index = marble::level(self.start_stage) as i32 - 1;
                self.choose_level((index + delta).rem_euclid(marble::LEVELS.len() as i32) as usize);
            }
            KeyC if down && self.choosing_controls() => self.choose_controls(!self.single_stick),
            KeyM if down => crate::storage::toggle_mute(self.kind.mute_file(), &mut self.muted),
            KeyL if down => {
                self.pause();
                self.board.open();
            }
            BracketLeft if down => self.change_track(-1),
            BracketRight if down => self.change_track(1),
            KeyR if down && self.paused() => self.restart(),
            KeyP if down && self.paused() => self.start(),
            KeyP if down => self.pause(),
            Enter | NumpadEnter | Space if down && self.phase != Phase::Playing => {
                self.start();
                self.input.fire = code == Space && self.kind != Kind::Coil;
            }
            _ if self.phase == Phase::Playing
                && (self.kind == Kind::Siege || (self.clear <= 0. && self.hit.is_none())) =>
            {
                if let World::Coil(g) = &mut self.world
                    && down
                {
                    g.key(code);
                }
                match code {
                    ArrowLeft | ArrowRight | ArrowUp | ArrowDown | KeyA | KeyD
                        if self.kind == Kind::Siege && !self.single_stick => {}
                    KeyW | KeyS | KeyI | KeyK if self.kind == Kind::Siege && !self.single_stick => {
                        let index = match code {
                            KeyW => 0,
                            KeyS => 1,
                            KeyI => 2,
                            _ => 3,
                        };
                        self.input.tracks[index] = down;
                    }
                    KeyA | ArrowLeft => self.input.left = down,
                    KeyD | ArrowRight => self.input.right = down,
                    KeyW | ArrowUp => self.input.up = down,
                    KeyS | ArrowDown => self.input.down = down,
                    Space => self.input.fire = down,
                    KeyX if self.kind == Kind::Volt => self.input.fire = down,
                    KeyZ => self.input.reverse = down,
                    KeyC => self.input.pulse = down,
                    _ => {}
                }
            }
            _ => {}
        }
        false
    }
    fn flight_seconds(&self) -> Option<u32> {
        (self.kind == Kind::Volt).then_some(self.played_ticks / TICKS_PER_SECOND)
    }
    fn finish(&mut self) {
        self.phase = Phase::Over;
        self.board.finish_with_time(
            self.events.points,
            self.stage,
            Some(self.played_ticks / TICKS_PER_SECOND),
        );
    }
    fn step(&mut self) {
        if self.paused() || self.board.visible() {
            return;
        }
        self.time += STEP;
        self.events.bursts.retain_mut(|(_, age)| {
            *age += STEP;
            *age < self.kind.burst_duration()
        });
        if self.phase != Phase::Playing {
            return;
        }
        if let Some(hit) = &mut self.hit {
            if let World::Siege(a) = &mut self.world {
                a.advance_debris();
            }
            if hit.advance(STEP) {
                let terminal = hit.terminal;
                self.hit = None;
                if terminal {
                    self.finish();
                } else {
                    self.world.respawn();
                    if self.kind == Kind::Volt {
                        self.countdown = volt::COUNTDOWN;
                    }
                }
            }
            return;
        }
        if self.clear > 0. {
            // Let debris and outgoing shots leave the screen during the blast.
            if let World::Siege(a) = &mut self.world {
                a.advance_debris();
            } else if let World::Volt(v) = &mut self.world {
                v.advance_clear();
            }
            self.clear -= STEP;
            if self.clear <= 0. {
                if self.kind == Kind::Marble && self.stage == marble::COURSES {
                    self.finish();
                    return;
                }
                self.stage += 1;
                self.world = match &mut self.world {
                    World::Marble(r) => World::Marble(r.next(self.stage)),
                    World::Volt(v) => {
                        self.lives = (self.lives + 1).min(3);
                        self.countdown = volt::COUNTDOWN;
                        World::Volt(v.next_stage(self.stage))
                    }
                    _ => World::new(self.kind, self.stage),
                };
                self.upload = true;
            }
            return;
        }
        if self.countdown > 0 {
            if self.countdown.is_multiple_of(TICKS_PER_SECOND) {
                self.events.tones.push((660., 660., 0.12));
            }
            self.countdown -= 1;
            if self.countdown == 0 {
                self.events.tones.push((990., 1320., 0.22));
            }
            return;
        }
        self.played_ticks += 1;
        let outcome = match &mut self.world {
            World::Quarry(q) => q.step(&self.input, &mut self.events),
            World::Ferry(f) => f.step(&self.input, &mut self.events),
            World::Siege(a) => a.step(&self.input, &mut self.events),
            World::Volt(v) => v.step(&self.input, &mut self.events),
            World::Flux(g) => g.step(&self.input, &mut self.events),
            World::Marble(r) => r.step(&self.input, &mut self.events),
            World::Coil(g) => g.step(&self.input, &mut self.events),
        };
        match outcome {
            Outcome::Play => return,
            Outcome::Crash(p) => {
                let terminal = match &self.world {
                    World::Marble(r) => r.seconds() == 0,
                    _ => {
                        self.lives -= 1;
                        self.lives == 0
                    }
                };
                self.hit = Some(Impact::new(p, terminal));
                self.events.tones.push((290., 52., 0.48));
            }
            Outcome::Clear => {
                if self.kind == Kind::Volt {
                    self.clear = volt::CLEAR_TIME;
                    self.events.tones.push((160., 22., 1.25));
                } else {
                    self.clear = 1.15;
                    self.events.tones.push((523., 1976., 0.45));
                }
                self.events.points += match &self.world {
                    World::Marble(r) => 1000 + 25 * r.seconds(),
                    _ => 500 * self.lives as u32,
                };
            }
        }
        // The tank resumes with the actual stick positions after a hit or stage clear.
        if self.kind != Kind::Siege {
            self.input = Input::default();
        }
    }
    pub fn tick(&mut self, dt: f32, audio: Option<&Audio>) -> bool {
        let active = !self.paused() && !self.board.visible();
        self.elapsed += dt;
        while self.elapsed >= STEP {
            self.elapsed -= STEP;
            self.step();
        }
        for (a, b, len) in self.events.tones.drain(..) {
            if !self.muted
                && let Some(sound) = audio
            {
                sound.sweep(a, b, len);
            }
        }
        active
    }

    #[cfg(test)]
    pub fn render(&mut self, gpu: &Gpu, w: u32, h: u32) -> Scene {
        self.render_view(gpu, w, h, false)
    }
    pub fn render_view(&mut self, gpu: &Gpu, w: u32, h: u32, vr: bool) -> Scene {
        let prompts = if vr && matches!(self.kind, Kind::Marble | Kind::Flux) {
            crate::prompts::Prompts::Gamepad
        } else {
            gpu.prompts
        };
        let layered = vr && self.kind == Kind::Volt;
        if std::mem::take(&mut self.upload)
            || self.layered != layered
            || (self.kind == Kind::Flux
                && self
                    .display
                    .as_ref()
                    .is_some_and(|old| old.hud.prompts != prompts))
        {
            let mut c = Canvas::new(1200, 800, 2);
            self.layered = layered;
            self.world
                .backdrop(&mut c, self.stage, &gpu.fonts, prompts, layered);
            gpu.circuit(&c.img);
        }
        let (bg, desc, tip, controls, stat, count, notice) = match &self.world {
            World::Quarry(q) => (
                0x161d42,
                "Split the spinning rocks and collect their glowing gems.",
                "Fly through the edges to slip past a rock.",
                gpu.prompts.choose(
                    "← → Turn    ↑ Thrust    ↓ Brake    Space Fire",
                    "Stick to turn, thrust and brake    ·    A to fire",
                    "Turn with the joystick    ·    Hold Boost to thrust    ·    Hold Fire to shoot",
                ),
                "ROCKS",
                q.rocks.len(),
                Some("Belt cleared!"),
            ),
            World::Ferry(f) => (
                0x351e3a,
                "Collect every rescue pod, then land on the striped pad.",
                gpu.prompts.choose(
                    "Brake to land slowly. Shoot the sentries or dodge their fire.",
                    "Brake to land slowly. Shoot the sentries or dodge their fire.",
                    "Tap Boost to soften your landing. Fire at the sentries.",
                ),
                gpu.prompts.choose(
                    "← → Tilt    ↑ Lift    ↓ Brake    Space Fire",
                    "Stick to tilt, lift and brake    ·    A to fire",
                    "Tilt with the joystick    ·    Tap Boost to lift    ·    Hold Fire to shoot",
                ),
                "PODS",
                f.pods.len(),
                Some("Crew rescued!"),
            ),
            World::Siege(a) => {
                (
                    siege::SKY,
                    "Destroy the patrol, then break the guardian’s armor.",
                    "Cyan shields block a hit. Gold bolts give nine seconds of rapid fire.",
                    if self.single_stick {
                        gpu.prompts.choose("↑ ↓ Drive    ← → Turn    Space Fire","Left stick or D-pad to drive and turn    ·    RT or A fires","Joystick up/down to drive, left/right to turn    ·    Hold Fire to shoot")
                    } else if vr {
                        "Both sticks drive the tracks    ·    Right trigger fires"
                    } else {
                        gpu.prompts.choose(
                            "W/S Left track    I/K Right track    Space Fire",
                            "Both sticks drive the tracks    ·    RT or A fires",
                            "Slide each tread up or down    ·    Hold Fire to shoot",
                        )
                    },
                    if a.guardian() { "ARMOR" } else { "TANKS" },
                    a.remaining(),
                    // Give the guardian time to shatter before covering the sight.
                    (self.clear <= 0.65).then_some("Guardian destroyed!"),
                )
            }
            World::Volt(v) => {
                let (stat, count) = v.meter(gpu.prompts);
                (
                    0x1b103c,
                    "Dodge return fire. Every eight kills drop a gun upgrade.",
                    gpu.prompts.choose(
                        "Six kills charge a pulse. Press C to wipe out enemy fire.",
                        "Six kills charge a pulse. Press Y to clear enemy fire.",
                        "Six kills charge a pulse. Tap Pulse to clear enemy fire.",
                    ),
                    gpu.prompts.choose(
                        "Arrows Move    Z Left    X Right    C Pulse",
                        "Stick Move    X Left    A Right    Y Pulse",
                        "Joystick to move    ·    Left and Right to fire    ·    Pulse to clear shots",
                    ),
                    stat,
                    count,
                    None,
                )
            }
            World::Flux(g) => (
                0x111935,
                "Rejoin the rim to claim the side without the pink core.",
                prompts.choose(
                    "Hold Space and move off the rim. Release Space for speed.",
                    "Hold A and move off the rim. Release A for speed.",
                    "Hold Draw and move off the rim. Release Draw for speed.",
                ),
                prompts.choose(
                    "Arrows / WASD Move    Space Draw    Hold for 2×",
                    "Stick Move    ·    A / RT Draw    ·    Hold for 2×",
                    "Joystick Move    ·    Hold Draw for 2×    ·    Release to speed up",
                ),
                "AREA %",
                g.percent(),
                Some("Field secured!"),
            ),
            World::Marble(r) => (
                0x171938,
                "Race six courses per level. Bank time at each finish.",
                "Brakes don’t work on ice. Gold clocks add 3 seconds.",
                prompts.choose(
                    "Arrows / WASD Roll    Space Brake",
                    "Stick to roll    ·    A to brake",
                    "Joystick to roll    ·    Hold Brake to slow",
                ),
                "TIME",
                r.seconds() as usize,
                Some(if self.stage == marble::COURSES {
                    "All courses clear!"
                } else if self.stage.is_multiple_of(marble::PER_LEVEL) {
                    "Level clear!"
                } else {
                    "Course clear!"
                }),
            ),
            World::Coil(g) => (
                0x133e38,
                "Eat eight fruits. Avoid the fence, rocks and your own tail.",
                "Catch the golden pear within five seconds for 400 bonus points.",
                gpu.prompts.choose(
                    "Arrows / WASD / click    Space Boost",
                    "D-pad to turn    ·    A to boost",
                    "Tap to turn or use the joystick    ·    Hold Boost to speed up",
                ),
                "FRUIT",
                g.eaten,
                Some("Harvest complete!"),
            ),
        };
        let hud = Hud {
            prompts,
            phase: self.phase,
            stage: self.stage,
            score: self.events.points,
            lives: self.lives,
            notice: notice.filter(|_| self.clear > 0.),
            muted: self.muted,
            hover: stage_ui::button(self.mouse, self.phase),
        };
        let choice = if self.choosing_level() {
            Some(stage_ui::Choice {
                labels: marble::LEVELS,
                selected: marble::level(self.start_stage) as usize - 1,
                hover: self.choice_at_pointer(),
                shortcut: if vr {
                    "Point and pull the trigger to choose a level"
                } else {
                    gpu.prompts.choose(
                        "←  Choose starting level  →",
                        "D-pad left / right to choose starting level",
                        "Tap a starting level",
                    )
                },
            })
        } else {
            self.choosing_controls().then(|| stage_ui::Choice {
                labels: &["Twin treads", "Single stick"],
                selected: usize::from(self.single_stick),
                hover: self.choice_at_pointer(),
                shortcut: if vr {
                    "Left Y / B to change controls"
                } else {
                    gpu.prompts.choose(
                        "C to change controls",
                        "Y to change controls",
                        "Tap to choose controls",
                    )
                },
            })
        };
        let display = Display {
            choice,
            timer_flash: matches!(&self.world,World::Marble(r) if r.timer_flash()),
            flight_seconds: self.flight_seconds(),
            boss_status: match &self.world {
                World::Volt(v) => v.boss_status(),
                _ => None,
            },
            hud,
            count,
            track: self.track,
            selector: self.selector(),
        };
        let board_changed = std::mem::take(&mut self.board.dirty);
        if board_changed || self.display.as_ref() != Some(&display) {
            // Frequent score and charge changes leave the playfield and footer intact.
            let header_only = !board_changed
                && !self.board.visible()
                && display.hud.phase == Phase::Playing
                && self.display.as_ref().is_some_and(|old| {
                    old.hud.phase == Phase::Playing
                        && old.hud.prompts == display.hud.prompts
                        && old.hud.notice == display.hud.notice
                        && old.track == display.track
                        && old.selector == display.selector
                });
            let style = stage_ui::Style::Cabinet {
                choice,
                course: match &self.world {
                    World::Marble(r) => Some((r.name(), marble::level(self.stage), r.theme.name)),
                    _ => None,
                },
                boss_status: display.boss_status,
                timer_flash: display.timer_flash,
                flight_seconds: display.flight_seconds,
                bg,
                name: self.kind.title(),
                desc,
                tip,
                controls,
                stat,
                count,
                track: self.music(),
                selector: display.selector,
                header_only,
            };
            gpu.overlay(&stage_ui::overlay(
                &gpu.fonts,
                &display.hud,
                &self.board,
                style,
            ));
            self.display = Some(display);
        }
        let mut s = if layered {
            Scene::layered_arcade(w, h, [-220., -176., -144., -116.])
        } else if self.kind == Kind::Flux {
            Scene::level_arcade(w, h)
        } else {
            Scene::arcade(w, h, true)
        };
        if layered {
            s.stereo_plane(26.);
        }
        // Draw behind the jet and pickups before their transparent glows write depth.
        if let World::Volt(v) = &self.world {
            if self.clear > 0. {
                v.draw_finale(&mut s, self.clear);
            }
            for &(p, age) in &self.events.bursts {
                if age >= 0. {
                    volt::explosion(&mut s, p, age / self.kind.burst_duration());
                }
            }
        }
        if let World::Siege(a) = &self.world {
            a.draw(
                &mut s,
                self.time,
                self.hit,
                self.lives,
                self.events.points,
                vr && self.phase == Phase::Playing && !self.board.visible(),
            );
        } else {
            self.world
                .draw(&mut s, self.time, self.hit, self.phase == Phase::Ready);
        }
        if let World::Flux(g) = &self.world {
            s.stereo_plane(0.);
            g.draw_controls(
                &mut s,
                self.input.fire || self.input.draw_button,
                self.over_draw_button(),
            );
        }
        if self.kind == Kind::Volt {
            if self.phase == Phase::Ready {
                volt::lineup(&mut s, self.time);
            } else if self.countdown > 0 && self.phase == Phase::Playing && !self.board.visible() {
                volt::countdown(&mut s, self.countdown);
            }
        } else {
            for &(p, age) in &self.events.bursts {
                art::sparkle(&mut s, p, age / self.kind.burst_duration());
            }
        }
        #[cfg(any(target_os = "linux", target_os = "windows"))]
        if vr && let World::Marble(r) = &self.world {
            s.layers.marble = Some(r.mesh(self.time, self.hit));
        }
        s.mask_sides();
        s.layers.popup = if self.board.visible() || self.paused() || self.over() {
            Some(crate::leaderboard::PANEL)
        } else if self.phase != Phase::Playing {
            Some([306., 299., 588., if choice.is_some() { 316. } else { 215. }])
        } else {
            None
        };
        s.controls(true);
        s
    }
    pub(crate) fn demo(kind: Kind, stage: u32) -> Self {
        let mut game = Self::new(kind, stage);
        game.board = Board::load(kind.table());
        game.start();
        game
    }
    pub(crate) fn demo_scores(&mut self) {
        self.board.open();
    }
    pub(crate) fn demo_step(&mut self, i: u32) {
        match &mut self.world {
            World::Quarry(_) => {
                self.input.fire = true;
                self.input.right = i % 480 < 100;
                self.input.left = (180..330).contains(&(i % 480));
                self.input.up = (66..123).contains(&(i % 480));
            }
            World::Ferry(f) => self.input = f.demo(),
            World::Siege(a) => self.input = a.demo(),
            World::Volt(v) => self.input = v.demo(),
            World::Flux(g) => self.input = g.demo(),
            World::Marble(r) => self.input = r.demo(),
            World::Coil(g) => g.chase_fruit(),
        }
        self.tick(STEP, None);
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub fn preview(kind: Kind, stage: u32, seconds: Option<f32>) -> Self {
        let mut c = Self::new(
            kind,
            stage.clamp(
                1,
                if kind == Kind::Marble {
                    marble::COURSES
                } else {
                    99
                },
            ),
        );
        if let Some(sec) = seconds {
            c.start();
            for i in 0..(sec.clamp(0., 60.) / STEP) as u32 {
                match &mut c.world {
                    World::Quarry(_) => {
                        c.input.fire = true;
                        c.input.right = i < 90;
                        c.input.up = i > 65 && i < 123;
                    }
                    World::Ferry(f) => c.input = f.demo(),
                    World::Siege(a) => c.input = a.demo(),
                    World::Volt(v) => c.input = v.demo(),
                    World::Flux(g) => c.input = g.demo(),
                    World::Marble(r) => c.input = r.demo(),
                    World::Coil(g) => g.demo(i),
                }
                c.tick(STEP, None);
            }
        }
        c
    }
}
pub fn attract(s: &mut Scene, k: Kind, x: f32, t: f32) {
    match k {
        Kind::Quarry => quarry::attract(s, x, t),
        Kind::Ferry => ferry::attract(s, x, t),
        Kind::Siege => siege::attract(s, x, t),
        Kind::Volt => volt::attract(s, x, t),
        Kind::Flux => flux::attract(s, x, t),
        Kind::Marble => marble::attract(s, x, t),
        Kind::Coil => orchard::attract(s, x, t),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec2;
    use winit::keyboard::{KeyCode::*, NamedKey};
    fn press(c: &mut Cabinet, k: KeyCode) {
        c.key(k, &Key::Named(NamedKey::Enter), true);
        c.key(k, &Key::Named(NamedKey::Enter), false);
    }
    #[test]
    fn orchard_coil_uses_the_existing_score_and_music_files() {
        assert_eq!(Kind::Coil.table(), "coil-scores.txt");
        assert_eq!(Kind::Coil.playlist(), "coil-music.txt");
    }

    #[test]
    fn default_tracks_and_saved_choices_have_matching_credits() {
        let credits = include_str!("../../CREDITS.md");
        for (kind, theme) in [
            (Kind::Volt, Theme::NeonUnderworld),
            (Kind::Quarry, Theme::Adrift),
            (Kind::Ferry, Theme::Hitman),
            (Kind::Coil, Theme::ColdFunk),
        ] {
            assert_eq!(TRACKS[kind.track(None)], theme);
            assert_eq!(TRACKS[kind.track(Some("Rain of Lasers"))], Theme::Lasers);
            assert_eq!(TRACKS[kind.track(Some("No music"))], Theme::Silent);
        }
        for theme in [
            Theme::Bossa,
            Theme::NeonUnderworld,
            Theme::Adrift,
            Theme::Hitman,
            Theme::ColdFunk,
        ] {
            assert!(credits.contains(&format!("{} — {}", theme.title(), theme.artist())));
        }
    }

    #[test]
    fn each_music_option_plays_or_explicitly_fades_to_silence() {
        let control = crate::music::Control::default();
        let mut stream = crate::music::Stream::new(control.clone());
        for &theme in TRACKS {
            let name = theme.title();
            control.set(theme, 70);
            // Leave room for the crossfade from the previous selection.
            stream.by_ref().take(44100).for_each(drop);
            let peak = stream.by_ref().take(88200).map(f32::abs).fold(0., f32::max);
            assert_eq!(peak > 0.0001, theme != Theme::Silent, "{name}");
        }
    }
    #[test]
    fn tracks_wrap_restore_and_stay_separate() {
        let mut cabinets = Kind::ALL.map(|k| Cabinet::new(k, 1));
        let untouched = cabinets[1].music();
        let c = &mut cabinets[0];
        let initial = c.music();
        for _ in 0..TRACKS.len() {
            press(c, BracketRight);
            assert_eq!(c.kind.track(Some(c.music().title())), c.track);
        }
        assert_eq!(c.music(), initial);
        c.pointer(vec2(866., 775.));
        assert!(c.interactive() && !c.click());
        let chosen = c.music();
        assert_ne!(chosen, initial);
        assert!(c.track_dirty);
        c.restart();
        assert_eq!(c.music(), chosen);
        assert_eq!(c.kind.track(Some("bad data")), c.kind.track(None));
        assert_eq!(cabinets[1].music(), untouched);
        for k in Kind::ALL {
            for other in Kind::ALL {
                assert_eq!(k == other, k.playlist() == other.playlist());
                assert_eq!(k == other, k.table() == other.table());
            }
        }
    }
    #[test]
    fn every_cabinet_has_separate_retry_and_quit_targets() {
        for kind in Kind::ALL {
            let mut c = Cabinet::new(kind, 1);
            c.phase = Phase::Over;
            c.events.points = 50;
            c.pointer(vec2(600., 462.));
            assert!(!c.click());
            assert_eq!(c.phase, Phase::Over);
            c.pointer(vec2(480., 669.));
            assert!(c.interactive() && !c.click());
            assert_eq!((c.phase, c.events.points), (Phase::Playing, 0));
            c.phase = Phase::Over;
            c.pointer(vec2(720., 669.));
            assert!(c.interactive() && c.click());
            assert_eq!(c.phase, Phase::Ready);
        }
    }

    #[test]
    fn quit_discards_the_run_and_keeps_the_music_selection() {
        for kind in Kind::ALL {
            let mut c = Cabinet::new(kind, 3);
            c.start();
            c.change_track(1);
            let music = c.music();
            c.events.points = 500;
            c.pause();
            c.pointer(vec2(720., 669.));
            assert!(c.interactive() && c.click());
            assert_eq!(
                (c.phase, c.stage, c.events.points, c.lives),
                (Phase::Ready, 1, 0, 3)
            );
            assert_eq!(c.music(), music);
            assert!(!c.interactive());
        }
    }

    #[test]
    fn escape_pauses_before_returning_to_the_arcade() {
        for kind in Kind::ALL {
            let mut c = Cabinet::new(kind, 1);
            c.start();
            let key = Key::Named(NamedKey::Escape);
            assert!(!c.key(Escape, &key, true));
            assert!(c.paused());
            assert!(c.key(Escape, &key, true));
        }
    }

    #[test]
    fn flight_clock_counts_only_active_play_across_stages() {
        let mut c = Cabinet::new(Kind::Volt, 1);
        c.tick(1., None);
        assert_eq!(c.flight_seconds(), Some(0));
        c.start();
        for digit in (1..=3).rev() {
            assert_eq!(c.countdown, digit * TICKS_PER_SECOND);
            for _ in 0..TICKS_PER_SECOND {
                c.step();
            }
        }
        assert_eq!(c.played_ticks, 0);
        for _ in 0..TICKS_PER_SECOND {
            c.step();
        }
        c.clear = STEP;
        c.step();
        assert_eq!(c.stage, 2);
        assert!(!c.paused());
        for _ in 0..TICKS_PER_SECOND {
            c.step();
        }
        c.pause();
        c.tick(2., None);
        assert_eq!(c.countdown, 2 * TICKS_PER_SECOND);
        press(&mut c, KeyP);
        for _ in 0..2 * TICKS_PER_SECOND {
            c.step();
        }
        assert_eq!(c.played_ticks, TICKS_PER_SECOND);
        for _ in 0..TICKS_PER_SECOND {
            c.step();
        }
        assert_eq!(c.flight_seconds(), Some(2));
        c.restart();
        assert_eq!(c.flight_seconds(), Some(0));
    }

    #[test]
    fn focus_home_and_scoreboards_preserve_each_run() {
        for k in Kind::ALL {
            let mut c = Cabinet::new(k, 1);
            c.pointer(vec2(600., 462.));
            assert!(c.interactive() && !c.click());
            c.key(ArrowUp, &Key::Named(NamedKey::ArrowUp), true);
            c.tick(0.1, None);
            c.pause();
            let time = c.time;
            assert!(!c.input.up);
            press(&mut c, KeyL);
            let track = c.track;
            press(&mut c, BracketLeft);
            assert_eq!(c.track, track);
            let home = crate::launcher::HOME.0;
            c.pointer(home);
            assert!(c.interactive() && c.click());
            c.show(home);
            assert!(c.paused() && c.board.visible());
            press(&mut c, Escape);
            assert!(c.paused() && !c.board.visible());
            c.tick(1., None);
            assert_eq!(c.time, time);
            press(&mut c, KeyP);
            assert!(c.click() && c.paused());
            c.show(Vec2::ZERO);
            press(&mut c, KeyR);
            assert_eq!(c.phase, Phase::Ready);
        }
    }
    #[test]
    fn rescue_stage_transitions_preserve_points_and_the_chosen_track() {
        let mut c = Cabinet::new(Kind::Ferry, 1);
        c.change_track(1);
        let theme = c.music();
        c.start();
        for _ in 0..3600 {
            let World::Ferry(f) = &c.world else {
                unreachable!()
            };
            c.input = f.demo();
            c.step();
            if c.clear > 0. {
                break;
            }
        }
        assert!(c.clear > 0.);
        let points = c.events.points;
        assert!(points >= 3 * 300 + 500 + 3 * 500);
        c.pause();
        c.tick(2., None);
        assert_eq!(c.stage, 1);
        c.start();
        c.tick(1.2, None);
        assert_eq!((c.stage, c.lives, c.events.points), (2, 3, points));
        assert_eq!(c.music(), theme);
    }

    #[test]
    fn terminal_impact_freezes_then_offers_initials_once() {
        let mut c = Cabinet::new(Kind::Coil, 1);
        c.start();
        c.lives = 1;
        for _ in 0..650 {
            c.step();
            if c.hit.is_some() {
                break;
            }
        }
        assert!(c.hit.unwrap().terminal && !c.board.visible());
        assert_eq!(c.events.points, 100);
        let played = c.played_ticks / TICKS_PER_SECOND;
        c.pause();
        c.tick(2., None);
        assert_eq!(c.hit.unwrap().progress, 0.);
        c.start();
        c.tick(1.3, None);
        assert_eq!(c.phase, Phase::Over);
        assert!(c.board.visible());
        for letter in ["S", "U", "N"] {
            c.key(KeyS, &Key::Character(letter.into()), true);
        }
        press(&mut c, Enter);
        press(&mut c, Escape);
        c.tick(2., None);
        assert!(!c.board.visible());
        press(&mut c, Space);
        assert_eq!(c.board.best(), 100);
        assert_eq!(c.board.best_seconds(), Some(played));
        assert_eq!((c.events.points, c.lives), (0, 3));
    }
}
