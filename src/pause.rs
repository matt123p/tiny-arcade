use winit::keyboard::KeyCode;

use crate::{
    Arcade, Screen,
    canvas::{Canvas, Fonts, rounded},
    launcher::{GOLD, INK, MINT, MUTED, PAPER, PINK},
    render::Scene,
    solitaire, vec2,
};

pub fn direction(code: KeyCode) -> Option<isize> {
    use KeyCode::*;
    match code {
        ArrowUp | ArrowLeft | KeyW | KeyA => Some(-1),
        ArrowDown | ArrowRight | KeyS | KeyD => Some(1),
        _ => None,
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Menu {
    Paused,
    Finished(&'static str),
}

impl Menu {
    // The heading describes the outcome. The caption below it belongs to
    // the current run, even when it didn't qualify for the table.
    pub fn draw(self, c: &mut Canvas, f: &Fonts, game: &str, summary: &str) {
        c.fill(&rounded(0., 0., 1200., 800., 0.), 0x070920, 187);
        let rect = rounded(296., 78., 608., 644., 29.);
        c.fill(&rect, 0x0c1531, 255);
        c.stroke(&rect, 2., MINT, 176);
        let title = match self {
            Self::Paused => "PAUSED",
            Self::Finished(title) => title,
        };
        c.text(&f.sans, &game.to_uppercase(), 600., 111., 15., MINT, 2.);
        c.text(&f.sans, title, 600., 153., 34., PAPER, 1.5);
        c.text(&f.sans, summary, 600., 193., 19., GOLD, 0.);
    }

    pub fn actions(self, c: &mut Canvas, f: &Fonts, hot: Option<bool>) {
        let primary = if self == Self::Paused {
            "Resume"
        } else {
            "Retry"
        };
        for ((x, y), label, quit) in [(RESUME, primary, false), (QUIT, "Quit Game", true)] {
            action(c, f, (x, y), label, quit, hot == Some(quit));
        }
    }
}

pub fn action(c: &mut Canvas, f: &Fonts, (x, y): (f32, f32), label: &str, quit: bool, hover: bool) {
    let rect = rounded(x - WIDTH / 2., y - HEIGHT / 2., WIDTH, HEIGHT, 14.);
    let bg = if hover {
        PAPER
    } else if quit {
        0x49243e
    } else {
        MINT
    };
    c.fill(&rect, bg, 255);
    if quit {
        c.stroke(&rect, 1.5, PINK, 210);
    }
    c.text(
        &f.sans,
        label,
        x,
        y,
        19.,
        if quit && !hover { PAPER } else { INK },
        0.,
    );
}

// Leave space for game-specific controls above the common action row.
pub fn table<const N: usize>(
    c: &mut Canvas,
    f: &Fonts,
    caption: &str,
    columns: [(f32, &str); N],
    rows: impl ExactSizeIterator<Item = [String; N]>,
    selected: Option<usize>,
    compact: bool,
) {
    c.text(&f.sans, caption, 600., 234., 16., MINT, 2.);
    for (a, b) in [(336., 454.), (746., 864.)] {
        c.line(&[(a, 234.), (b, 234.)], 1., MINT, 85);
    }
    for &(x, label) in &columns {
        c.text(&f.sans, label, x, 268., 13., MUTED, 1.);
    }
    let step = if compact { 28. } else { 34. };
    if rows.len() == 0 {
        let y = 294. + step * 4.5;
        c.star(600., y - 29., 17., GOLD);
        c.text(&f.sans, "No entries yet", 600., y + 14., 21., MUTED, 0.);
        return;
    }
    for (i, values) in rows.enumerate() {
        let y = 294. + step * i as f32;
        let hot = selected == Some(i);
        if hot || i % 2 == 0 {
            c.fill(
                &rounded(327., y - step / 2. + 1., 546., step - 2., 8.),
                if hot { 0x1a655f } else { 0x172648 },
                255,
            );
        }
        for ((x, _), value) in columns.iter().zip(values) {
            c.text(
                &f.sans,
                &value,
                *x,
                y,
                17.,
                if hot {
                    MINT
                } else if i < 3 {
                    GOLD
                } else {
                    PAPER
                },
                0.,
            );
        }
    }
}

impl Arcade {
    pub fn finished(&self) -> bool {
        match self.screen {
            Screen::Climb => self.climb.over(),
            Screen::Crossing => self.crossing.over(),
            Screen::Cabinet(k) => self.cabinets[k as usize].over(),
            Screen::Shooter => self.patrol.over(),
            Screen::Prism => self.prism.over(),
            Screen::Pinball => self.pinball.over(),
            Screen::Reef => self.reef.over(),
            Screen::Solitaire => self
                .cards
                .as_ref()
                .is_some_and(|p| p.modal == Some(solitaire::play::Modal::Won)),
            Screen::Golf => self.golf.over(),
            Screen::Launcher | Screen::Racing => false,
        }
    }
    pub fn quit_game(&mut self) {
        match self.screen {
            Screen::Solitaire => {
                let cards = self.cards.as_mut().unwrap();
                cards.command(solitaire::play::Button::Quit);
                cards.return_to_arcade = false;
            }
            Screen::Climb => self.climb.quit(),
            Screen::Crossing => self.crossing.quit(),
            Screen::Shooter => self.patrol.quit(),
            Screen::Pinball => self.pinball.quit(),
            Screen::Prism => self.prism.quit(),
            Screen::Golf => self.golf.quit(),
            Screen::Reef => self.reef.quit(),
            Screen::Cabinet(k) => self.cabinets[k as usize].quit(),
            Screen::Racing => return, // Rally has its own restart and garage menu.
            Screen::Launcher => return,
        }
        self.switch(Screen::Launcher);
    }

    pub fn draw_pause_focus(&self, scene: &mut Scene) {
        // Draw over the cached menu so changing focus needs no texture upload.
        let (x, y) = match self.layout() {
            "over" | "paused" | "board-paused" => {
                if self.pause_quit {
                    QUIT
                } else {
                    RESUME
                }
            }
            _ => return,
        };
        let a = vec2(x - 48., y + 18.);
        let b = vec2(x + 48., y + 18.);
        scene.beam(a, b, 7., 1000., 0x101f37);
        scene.beam(a, b, 3., 1001., 0xffda80);
    }
}

pub fn secondary(c: &mut Canvas, f: &Fonts, x: f32, label: &str, hot: bool) {
    let rect = rounded(x - WIDTH * 0.5, EXTRA - HEIGHT * 0.5, WIDTH, HEIGHT, 14.);
    c.fill(&rect, if hot { 0x27645f } else { 0x172648 }, 255);
    c.stroke(&rect, 1., MINT, 158);
    c.text(&f.sans, label, x, EXTRA, 17., PAPER, 0.);
}

pub const EXTRA: f32 = 596.;
pub const RESUME: (f32, f32) = (480., 669.);
pub const QUIT: (f32, f32) = (720., 669.);
pub const WIDTH: f32 = 210.;
pub const HEIGHT: f32 = 46.;

pub fn button<T>(p: glam::Vec2, resume: T, quit: T) -> Option<T> {
    for ((x, y), action) in [(RESUME, resume), (QUIT, quit)] {
        if crate::launcher::hit(p, x, y, WIDTH, HEIGHT) {
            return Some(action);
        }
    }
    None
}
