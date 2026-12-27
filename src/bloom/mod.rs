//! Bloom Blocks, an untimed puzzle with separate free and daily gardens.
mod art;
mod game;
use crate::{
    audio::Audio,
    launcher::{HOME, hit},
    leaderboard::Board,
    pause,
    prompts::Prompts,
    storage,
};
pub use art::marquee;
use game::{DAILY_MOVES, Garden, Harvest, SIDE};
use glam::{Vec2, vec2};
use winit::keyboard::{Key, KeyCode};

const SAVES: [&str; 2] = ["bloom-free.txt", "bloom-daily.txt"];
const TABLES: [&str; 2] = ["bloom-scores.txt", "bloom-daily-scores.txt"];
const MODE: &str = "bloom-mode.txt";
const FX: &str = "bloom-mute.txt";
const GRID: Vec2 = vec2(60., 124.);
const CELL: f32 = 64.;
const PANEL: f32 = 906.;
fn today() -> u64 {
    #[cfg(not(target_arch = "wasm32"))]
    use std::time::SystemTime;
    #[cfg(target_arch = "wasm32")]
    use web_time::SystemTime;
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        / 86400
}
#[derive(Clone, Copy, PartialEq)]
enum Action {
    Home,
    Free,
    Daily,
    New,
    Undo,
    Pause,
    Sound,
    Scores,
    Piece(usize),
    Place(usize),
    Cancel,
    Confirm,
    Resume,
}
const BUTTONS: [(Action, f32, f32, f32); 8] = [
    (Action::Free, 789., 151., 222.),
    (Action::Daily, 1023., 151., 222.),
    (Action::Undo, 789., 676., 222.),
    (Action::New, 1023., 676., 222.),
    (Action::Pause, 1080., 48., 108.),
    (Action::Sound, 954., 48., 108.),
    (Action::Scores, 791., 48., 176.),
    (Action::Home, 36., 48., 44.),
];
fn tray_x(i: usize) -> f32 {
    PANEL + 154. * (i as f32 - 1.)
}
fn center(i: usize) -> Vec2 {
    GRID + CELL * vec2((i % SIDE) as f32 + 0.5, (i / SIDE) as f32 + 0.5)
}

pub struct Bloom {
    gardens: [Garden; 2],
    mode: usize,
    tables: [Board; 2],
    slot: usize,
    mouse: Vec2,
    cursor: Option<usize>,
    pressed: Option<Action>,
    preview_hidden: bool,
    confirm: bool,
    pub paused: bool,
    dirty: bool,
    muted: bool,
    failed: bool,
    prompts: Prompts,
    harvest: Harvest,
    age: f32,
    tone: Option<(f32, f32, f32)>,
}
impl Bloom {
    fn new(seed: u64, day: u64) -> Self {
        Self {
            gardens: [Garden::new(seed, false), Garden::new(day, true)],
            mode: 0,
            tables: Default::default(),
            slot: 0,
            mouse: Vec2::splat(-1.),
            cursor: None,
            pressed: None,
            preview_hidden: false,
            confirm: false,
            paused: false,
            dirty: true,
            muted: false,
            failed: false,
            prompts: Default::default(),
            harvest: Harvest::default(),
            age: 1.,
            tone: None,
        }
    }
    pub fn load() -> Self {
        let day = today();
        let mut b = Self::new(fastrand::u64(..), day);
        for (mode, file) in SAVES.iter().enumerate() {
            if let Some(g) = storage::load(file).and_then(|s| Garden::decode(&s, mode == 1))
                && (mode == 0 || g.seed == day)
            {
                b.gardens[mode] = g;
            }
        }
        b.mode = usize::from(storage::load(MODE).as_deref() == Some("daily"));
        b.tables = TABLES.map(Board::untimed);
        b.muted = storage::load_mute(FX);
        b.select_first();
        b
    }
    fn garden(&self) -> &Garden {
        &self.gardens[self.mode]
    }
    #[cfg(any(windows, target_os = "linux"))]
    pub fn mode_name(&self) -> &'static str {
        if self.garden().daily {
            "Daily"
        } else {
            "Free Play"
        }
    }
    pub fn table(&self) -> &Board {
        &self.tables[self.mode]
    }
    fn save(&mut self) {
        self.failed = storage::save(SAVES[self.mode], &self.garden().encode())
            .and_then(|()| storage::save(MODE, if self.mode == 0 { "free" } else { "daily" }))
            .is_err();
    }
    fn refresh(&mut self, day: u64) {
        if self.gardens[1].seed != day {
            self.gardens[1] = Garden::new(day, true);
            if self.mode == 1 {
                self.select_first();
            }
        }
    }
    pub fn show(&mut self, p: Vec2) {
        self.refresh(today());
        self.mouse = p;
        self.preview_hidden = false;
        self.cursor = None;
        self.pressed = None;
        self.confirm = false;
        self.paused = false;
        self.dirty = true;
    }
    pub fn pause(&mut self) {
        self.pressed = None;
        self.confirm = false;
        self.paused = true;
        self.dirty = true;
    }
    fn select_first(&mut self) {
        self.slot = (0..3)
            .find(|&i| self.garden().tray[i].is_some_and(|p| self.garden().available(p)))
            .unwrap_or(0);
        self.harvest = Harvest::default();
        self.dirty = true;
    }
    fn enabled(&self, a: Action) -> bool {
        match a {
            Action::Undo => !self.garden().over && self.garden().turns() > 0,
            Action::Piece(i) => {
                !self.garden().over
                    && self.garden().tray[i].is_some_and(|p| self.garden().available(p))
            }
            _ => true,
        }
    }
    fn target(&self) -> Option<Action> {
        let p = self.mouse;
        if self.table().visible() {
            return None;
        }
        if self.paused {
            return pause::button(p, Action::Resume, Action::Home);
        }
        if self.confirm {
            return [(Action::Cancel, 496.), (Action::Confirm, 704.)]
                .into_iter()
                .find(|&(_, x)| hit(p, x, 450., 184., 50.))
                .map(|v| v.0);
        }
        for (a, x, y, w) in BUTTONS {
            if self.enabled(a)
                && if a == Action::Home {
                    HOME.hit(p)
                } else {
                    hit(p, x, y, w, 46.)
                }
            {
                return Some(a);
            }
        }
        for i in 0..3 {
            if self.enabled(Action::Piece(i)) && hit(p, tray_x(i), 371., 144., 144.) {
                return Some(Action::Piece(i));
            }
        }
        let local = (p - GRID) / CELL;
        if !self.garden().over && local.min_element() >= 0. && local.max_element() < SIDE as f32 {
            let (w, h) = self.garden().tray[self.slot]?.size();
            let x = (local.x as usize).saturating_sub((w - 1) / 2).min(SIDE - w);
            let y = (local.y as usize).saturating_sub((h - 1) / 2).min(SIDE - h);
            return Some(Action::Place(y * SIDE + x));
        }
        None
    }
    fn aim(&self) -> Option<usize> {
        self.cursor.or_else(|| match self.target() {
            Some(Action::Place(i)) => Some(i),
            _ => None,
        })
    }
    pub fn pointer(&mut self, p: Vec2) {
        let old = self.target();
        self.mouse = p;
        let changed = old != self.target();
        if changed {
            self.preview_hidden = false;
        }
        self.dirty |= self.cursor.take().is_some() || changed;
    }
    pub fn interactive(&self) -> bool {
        if self.table().visible() {
            return self.table().interactive(self.mouse);
        }
        match self.target() {
            Some(Action::Place(at)) => {
                self.garden().tray[self.slot].is_some_and(|p| self.garden().fits(p, at))
            }
            other => other.is_some(),
        }
    }
    pub fn click(&mut self, down: bool) -> bool {
        if self.table().visible() {
            if down {
                self.tables[self.mode].click(self.mouse);
                self.persist_scores();
            }
            self.pressed = None;
            return false;
        }
        let target = self.target();
        if down {
            self.preview_hidden = false;
            self.dirty = true;
            self.pressed = target;
            if let Some(Action::Piece(i)) = target {
                self.act(Action::Piece(i));
            }
        } else if let (Some(from), Some(to)) = (self.pressed.take(), target)
            && (from == to
                || matches!(
                    (from, to),
                    (Action::Piece(_) | Action::Place(_), Action::Place(_))
                ))
        {
            return self.act(to);
        }
        false
    }
    fn persist_scores(&mut self) {
        self.tables[self.mode].persist(TABLES[self.mode]);
        self.dirty = true;
    }
    fn act(&mut self, a: Action) -> bool {
        if !self.enabled(a) {
            return false;
        }
        self.dirty = true;
        match a {
            Action::Home => return true,
            Action::Pause => self.pause(),
            Action::Resume => self.paused = false,
            Action::Scores => {
                self.pause();
                self.tables[self.mode].open();
            }
            Action::Sound => storage::toggle_mute(FX, &mut self.muted),
            Action::New if self.garden().turns() > 0 && !self.garden().over => self.confirm = true,
            Action::Cancel => self.confirm = false,
            Action::New | Action::Confirm => {
                self.confirm = false;
                self.gardens[self.mode] = if self.mode == 1 {
                    Garden::new(today(), true)
                } else {
                    Garden::new(fastrand::u64(..), false)
                };
                self.select_first();
                self.save();
            }
            Action::Daily | Action::Free => {
                self.mode = usize::from(a == Action::Daily);
                self.refresh(today());
                self.select_first();
                self.save();
            }
            Action::Undo => {
                self.gardens[self.mode].undo();
                self.select_first();
                self.save();
            }
            Action::Piece(i) => self.slot = i,
            Action::Place(at) => {
                if let Some(result) = self.gardens[self.mode].place(self.slot, at) {
                    self.preview_hidden = self.cursor.is_none();
                    self.select_first();
                    self.tone = Some(if result.groups > 0 {
                        (520., 1040., 0.23)
                    } else {
                        (340., 460., 0.075)
                    });
                    self.harvest = result;
                    self.age = 0.;
                    self.save();
                    let g = &self.gardens[self.mode];
                    if g.over {
                        self.tables[self.mode].finish(g.score, g.turns() as u32);
                    }
                } else {
                    self.tone = Some((160., 120., 0.06));
                }
            }
        }
        if let Some(at) = self.cursor
            && let Some(p) = self.garden().tray[self.slot]
        {
            let (w, h) = p.size();
            self.cursor = Some((at / SIDE).min(SIDE - h) * SIDE + (at % SIDE).min(SIDE - w));
        }
        false
    }
    pub fn key(&mut self, k: KeyCode, logical: &Key) -> bool {
        use KeyCode::*;
        if self.table().visible() {
            self.tables[self.mode].key(k, logical);
            self.persist_scores();
            return false;
        }
        let accept = matches!(k, Enter | NumpadEnter | Space);
        if self.confirm {
            return self.act(if accept {
                Action::Confirm
            } else {
                Action::Cancel
            });
        }
        if self.paused {
            if accept || k == KeyP {
                return self.act(Action::Resume);
            }
            return matches!(k, Escape | F1);
        }
        let a = match k {
            F1 => Action::Home,
            Escape | KeyP => Action::Pause,
            KeyL => Action::Scores,
            KeyM => Action::Sound,
            KeyZ => Action::Undo,
            KeyN => Action::New,
            KeyD if self.mode == 0 => Action::Daily,
            KeyD => Action::Free,
            Digit1 => Action::Piece(0),
            Digit2 => Action::Piece(1),
            Digit3 => Action::Piece(2),
            KeyX | Tab => Action::Piece(
                (1..=3)
                    .map(|n| (self.slot + n) % 3)
                    .find(|&i| self.enabled(Action::Piece(i)))
                    .unwrap_or(self.slot),
            ),
            _ if accept && self.garden().over => Action::New,
            _ if accept => Action::Place(self.aim().unwrap_or(0)),
            ArrowUp | ArrowDown | ArrowLeft | ArrowRight if !self.garden().over => {
                let at = self.aim().unwrap_or(0);
                let (w, h) = self.garden().tray[self.slot].unwrap().size();
                let x = (at % SIDE) as i32 + i32::from(k == ArrowRight) - i32::from(k == ArrowLeft);
                let y = (at / SIDE) as i32 + i32::from(k == ArrowDown) - i32::from(k == ArrowUp);
                self.cursor = Some(
                    y.clamp(0, (SIDE - h) as i32) as usize * SIDE
                        + x.clamp(0, (SIDE - w) as i32) as usize,
                );
                self.dirty = true;
                return false;
            }
            _ => return false,
        };
        if matches!(a, Action::Piece(_)) && !self.garden().over {
            self.cursor = Some(self.aim().unwrap_or(0));
        }
        self.act(a)
    }
    pub fn tick(&mut self, dt: f32, audio: Option<&Audio>) -> bool {
        if let Some((a, b, t)) = self.tone.take()
            && !self.muted
            && let Some(audio) = audio
        {
            audio.sweep(a, b, t);
        }
        let animate = !self.paused
            && !self.table().visible()
            && !self.harvest.cleared.is_empty()
            && self.age < 0.55;
        if animate {
            self.age += dt;
        }
        self.dirty || animate
    }
    pub fn demo() -> Self {
        let mut b = Self::new(42, 0);
        b.tables[0] = Board::untimed(TABLES[0]);
        b
    }
    pub fn demo_scores(&mut self) {
        self.tables[0].open();
        self.dirty = true;
    }
    pub fn demo_step(&mut self, tick: u32) {
        // Demos only modify the isolated garden. Never enter the player's save path.
        match tick % 180 {
            0 => {
                self.cursor = (0..game::CELLS)
                    .filter_map(|at| {
                        self.garden()
                            .preview(self.slot, at)
                            .map(|(_, h)| (at, h.points))
                    })
                    .max_by_key(|v| v.1)
                    .map(|v| v.0);
                self.dirty = true;
            }
            110 => {
                if let Some(at) = self.cursor.take()
                    && let Some(result) = self.gardens[0].place(self.slot, at)
                {
                    self.select_first();
                    self.harvest = result;
                    self.age = 0.;
                }
            }
            _ => {}
        }
        self.tick(1. / 120., None);
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub fn preview(mode: Option<&str>) -> Self {
        let mut b = Self::new(42, today());
        b.mode = usize::from(mode == Some("daily"));
        if mode == Some("hint") {
            b.cursor = Some(66);
        }
        if mode == Some("clear") {
            for i in 0..135 {
                b.demo_step(i);
            }
        }
        b
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn press(b: &mut Bloom, k: KeyCode) {
        b.key(k, &Key::Character("".into()));
    }
    #[test]
    fn demo_never_overwrites_saved_games() {
        let mut player = Bloom::new(21, 42);
        player.act(Action::Place(66));
        let saved = storage::load(SAVES[0]).unwrap();
        let mut demo = Bloom::demo();
        for i in 0..1200 {
            demo.demo_step(i);
        }
        assert!(demo.garden().turns() > 1);
        assert_eq!(storage::load(SAVES[0]).unwrap(), saved);
    }
    #[test]
    fn tap_drag_cancel_and_resume_are_independent() {
        let mut b = Bloom::new(15, today());
        b.pointer(vec2(tray_x(0), 371.));
        b.click(true);
        b.pointer(center(67));
        b.click(false);
        assert_eq!(b.garden().turns(), 1);
        assert_eq!(b.harvest.groups, 1);
        let free = b.garden().encode();
        b.pointer(vec2(tray_x(2), 371.));
        b.click(true);
        b.pointer(Vec2::splat(-100.));
        b.click(false);
        assert_eq!(b.garden().encode(), free);
        press(&mut b, KeyCode::KeyD);
        b.pointer(center(67));
        b.click(true);
        b.click(false);
        let mut loaded = Bloom::load();
        assert_eq!(loaded.mode, 1);
        assert_eq!(loaded.gardens, b.gardens);
        press(&mut loaded, KeyCode::KeyZ);
        assert_eq!(loaded.garden().turns(), 0);
        press(&mut loaded, KeyCode::KeyD);
        assert_eq!(loaded.garden().encode(), free);
        assert_eq!(Bloom::load().gardens, loaded.gardens);
    }
    #[test]
    fn modal_input_does_not_place_and_time_never_expires() {
        let mut b = Bloom::new(123, 123);
        b.pointer(center(67));
        press(&mut b, KeyCode::Space);
        let saved = b.garden().encode();
        press(&mut b, KeyCode::KeyN);
        press(&mut b, KeyCode::Escape);
        press(&mut b, KeyCode::KeyL);
        press(&mut b, KeyCode::Space);
        press(&mut b, KeyCode::Escape);
        assert!(b.paused);
        press(&mut b, KeyCode::Enter);
        b.tick(999999., None);
        assert_eq!(b.garden().encode(), saved);
        b.refresh(124);
        assert_eq!(b.gardens[1], Garden::new(124, true));
        assert_eq!(b.garden().encode(), saved);
    }
    #[test]
    fn daily_ends_once_and_retry_repeats_the_deal() {
        let mut b = Bloom::new(123, today());
        b.act(Action::Daily);
        let initial = b.garden().tray;
        for _ in 0..DAILY_MOVES {
            let g = b.garden();
            let Some(piece) = g.tray[b.slot] else { break };
            let Some(at) = (0..game::CELLS).find(|&i| g.fits(piece, i)) else {
                break;
            };
            b.act(Action::Place(at));
        }
        assert!(b.garden().over);
        assert!(b.table().visible());
        let score = b.garden().score;
        press(&mut b, KeyCode::Enter);
        assert_eq!(b.table().best(), score);
        press(&mut b, KeyCode::Escape);
        press(&mut b, KeyCode::Enter);
        assert_eq!(b.garden().turns(), 0);
        assert_eq!(b.garden().tray, initial);
    }
}
