//! Offline Store trailer director. All shots run the actual 120 Hz game demos.
#[path = "store_media.rs"]
mod store_media;
#[cfg(any(windows, target_os = "linux"))]
use crate::vr;
use crate::{
    Arcade, Screen,
    brand::*,
    cabinets::Kind,
    canvas::*,
    demo::{Demo, View},
    launcher,
    render::{Gpu, Scene},
};
use std::{
    io::Write,
    path::Path,
    process::{Command, Stdio},
};
use tiny_skia::{PixmapPaint, Transform};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

// The Windows build script puts the standalone generator in the repo's target folder.
// Allow Explorer launches with an arbitrary working directory.
fn project_root() -> Result<()> {
    let exe = std::env::current_exe()?;
    if let Some(root) = exe
        .ancestors()
        .find(|p| p.join("assets/music").is_dir() && p.join("Cargo.toml").is_file())
    {
        std::env::set_current_dir(root)?;
    }
    Ok(())
}

fn encoder_path() -> std::ffi::OsString {
    if let Some(path) = std::env::var_os("FFMPEG") {
        return path;
    }
    #[cfg(windows)]
    if let Ok(entries) = std::fs::read_dir("target/ffmpeg") {
        for entry in entries.flatten() {
            let path = entry.path().join("bin/ffmpeg.exe");
            if path.is_file() {
                return path.into_os_string();
            }
        }
    }
    "ffmpeg".into()
}
const FPS: u32 = 30;
const W: u32 = 1920;
const H: u32 = 1080;
const BOARD: [u32; 2] = [1500, 1000];

struct Shot {
    game: Screen,
    title: &'static str,
    desktop: &'static str,
    vr: &'static str,
}
use Screen::*;
const MARBLE: Screen = Cabinet(Kind::Marble);
const SIEGE: Screen = Cabinet(Kind::Siege);
const FLUX: Screen = Cabinet(Kind::Flux);
const VOLT: Screen = Cabinet(Kind::Volt);

const fn shot(game: Screen, title: &'static str, desktop: &'static str, vr: &'static str) -> Shot {
    Shot {
        game,
        title,
        desktop,
        vr,
    }
}

// Every cut shows the entire catalogue. Only the longer cuts include the launcher.
const INTRO: Shot = shot(
    Launcher,
    "Tiny Arcade",
    "Pick your\nfirst game",
    "games in seated VR",
);
const OUTRO: Shot = shot(
    Launcher,
    "Play offline",
    "Keyboard or\ncontroller",
    "Seated VR requires an OpenXR headset",
);
const GAMES: &[Shot] = &[
    shot(
        Racing,
        "Pocket Rally",
        "Race friends\non 10 tracks",
        "Lean over a tabletop race in the garden",
    ),
    shot(
        Pinball,
        "Pinball",
        "Chase bonuses\non 10 tables",
        "Look up from the flippers to the backglass",
    ),
    shot(
        Golf,
        "Mini-Golf",
        "Putt across\n90 holes",
        "Scout your shot on a full nine-hole course",
    ),
    shot(
        SIEGE,
        "Vector Siege",
        "Hunt tanks in\nwireframe",
        "Line up a shot through the tank sight",
    ),
    shot(
        MARBLE,
        "Marble Drift",
        "Balance on\n36 courses",
        "Lean in to judge the edges of a floating track",
    ),
    shot(
        VOLT,
        "Volt Vixen",
        "Fire left\nand right",
        "Dodge drones above the neon skyline",
    ),
    shot(
        FLUX,
        "Flux Fence",
        "Claim 75%\nof the grid",
        "Claim territory while avoiding the core",
    ),
    shot(
        Crossing,
        "Puddle Dash",
        "Dodge traffic\nand ride logs",
        "Cross the river one log at a time",
    ),
    shot(
        Shooter,
        "Nova Patrol",
        "Hold the line\nagainst robots",
        "Defend a floating playfield in orbit",
    ),
    shot(
        Solitaire,
        "Solitaire",
        "Play a hand\nof Klondike",
        "Play a hand as the rain rolls in",
    ),
    shot(
        Prism,
        "Prism Break",
        "Bank a shot\ninto the bricks",
        "Send a shot across the court",
    ),
    shot(
        Cabinet(Kind::Quarry),
        "Comet Quarry",
        "Shatter rocks\nand grab gems",
        "Pilot a ship through an asteroid field",
    ),
    shot(
        Cabinet(Kind::Ferry),
        "Ember Ferry",
        "Steer through\nthe caverns",
        "Collect rescue pods in the caverns",
    ),
    shot(
        Cabinet(Kind::Coil),
        "Orchard Coil",
        "Eat fruit\nand grow",
        "Chase fruit in a summer garden",
    ),
    shot(
        Climb,
        "Acorn Ascent",
        "Climb to\nthe rescue",
        "Climb through the treetops",
    ),
    shot(
        Reef,
        "Reef Sweep",
        "Read clues and\nflag mines",
        "Look down at a puzzle by the lake",
    ),
];
const MAC: &[Screen] = &[
    Launcher, Racing, Pinball, Golf, MARBLE, SIEGE, FLUX, VOLT, Crossing, Solitaire,
];
const SNAP: &[Screen] = &[Launcher, Solitaire, Racing, Pinball, Golf];

fn featured(game: Screen) -> &'static Shot {
    if game == Launcher {
        &INTRO
    } else {
        GAMES.iter().find(|s| s.game == game).unwrap()
    }
}

enum Playback {
    Menu,
    Demo(Box<Demo>),
}

impl Playback {
    fn start(shot: &Shot, cut: Cut) -> Self {
        // Each take can be reproduced independently of the export order.
        fastrand::seed(2026);
        match shot.game {
            Launcher => Self::Menu,
            _ => Self::Demo(Box::new(Demo::named(
                shot.title,
                View {
                    split_screen: cut == Cut::Gameplay,
                    vr: cut == Cut::Vr,
                },
            ))),
        }
    }

    fn advance(&mut self, ticks: u32) {
        for _ in 0..ticks {
            match self {
                Self::Menu => return,
                Self::Demo(g) => g.play(),
            }
        }
    }

    fn scene(&mut self, gpu: &mut Gpu, [w, h]: [u32; 2], vr: bool, t: f32) -> Scene {
        match self {
            Self::Menu => {
                let selected = (t * Arcade::GAMES.len() as f32 / SECONDS as f32) as usize;
                launcher::scene(w, h, t + 1., selected)
            }
            Self::Demo(g) => g.gameplay(gpu, w, h, vr),
        }
    }
}

const SECONDS: u32 = 3;
const PREVIEW_SECONDS: u32 = 30;

fn caption(gpu: &Gpu, shot: &Shot, index: usize, cut: Cut, description: &str) -> Canvas {
    let mut c = Canvas::new(W, H, 1);
    let f = &gpu.fonts.sans;
    if cut == Cut::Vr {
        c.fill(&rounded(0., 954., 1920., 126., 0.), 0x0b0b25, 241);
        c.fill(&rounded(80., 988., 6., 54., 2.), MINT, 255);
        c.label(f, shot.title, 110., 1029., 42., MINT);
        c.label(f, description, 535., 1029., 39., PAPER);
    } else {
        c.gradient(
            &rounded(0., 0., 1920., 1080., 0.),
            0.,
            1080.,
            &[(0., 0x201547), (0.5, 0x100e26), (1., 0x27204b)],
        );
        for i in 0..100 {
            c.dot(
                (i * 131 % 394) as f32,
                (i * 337 % 1080) as f32,
                1.8,
                VIOLET,
                92,
            );
        }
        for (letters, y, center, scale) in [(0..4, 120., 459.25, 1.25), (4..10, 211., 697.25, 1.20)]
        {
            c.t = Transform::from_translate(210., y)
                .pre_scale(scale, 1.22)
                .pre_translate(-center, -41.);
            marquee(&mut c, letters);
        }
        c.t = Transform::identity();
        let count = Arcade::GAMES.len();
        let tag = if shot.game != Launcher {
            let number = index + usize::from(cut == Cut::Listing);
            format!("GAME  {number:02} / {count}")
        } else if index == 0 {
            format!("{count} GAMES")
        } else {
            "YOUR TURN".to_string()
        };
        c.text(f, &tag, 210., 411., 24., GOLD, 3.);
        c.text(f, shot.title, 210., 485., 45., MINT, 0.);
        for (i, s) in description.lines().enumerate() {
            c.text(f, s, 210., 584. + i as f32 * 53., 40., PAPER, 0.);
        }
        let icon = icon(2);
        c.img.draw_pixmap(
            0,
            0,
            icon.as_ref(),
            &PixmapPaint::default(),
            Transform::from_translate(130., 777.).pre_scale(0.625, 0.625),
            None,
        );
        c.fill(&rounded(408., 40., 4., 1000., 0.), MINT, 200);
    }
    c
}

// Ease between physical viewpoints. Render fresh room geometry and relief for every frame.
#[cfg(any(windows, target_os = "linux"))]
fn viewpoint(game: Screen, index: usize, t: f32, u: f32) -> vr::View {
    use glam::{Quat, vec3};
    let ease = 0.5 - 0.5 * (u * std::f32::consts::PI).cos();
    let side = if index.is_multiple_of(2) { 1. } else { -1. };
    let sweep = side * (1. - 2. * ease);
    // Keep the eye inside the sight, above the table or at the tee as appropriate.
    let (eye, pitch, yaw, half_height) = match game {
        Racing => (vec3(0.18 * sweep, 0.14, 0.32), -0.51, 0.11 * sweep, 0.74),
        Golf => (vec3(0.12 * sweep, 0., 0.), -0.35, 0.05 * sweep, 0.75),
        Pinball => (
            vec3(0.09 * sweep, 0., 0.06),
            -0.62 + 0.37 * ease,
            0.08 * sweep,
            0.8,
        ),
        SIEGE => (vec3(0.017 * sweep, 0., 0.), -0.10, 0.02 * sweep, 0.96),
        MARBLE => (vec3(0.15 * sweep, 0., 0.), -0.17, 0.09 * sweep, 0.88),
        Reef | Solitaire => (
            vec3(0.12 * sweep, 0., 0.06 * (1. - ease)),
            -0.28 - 0.31 * ease,
            0.096 * sweep,
            0.69,
        ),
        _ => (
            vec3(0.23 * sweep, 0.02 * (t * 1.25).sin(), 0.06 * (1. - ease)),
            -0.136,
            0.094 * sweep + side * 0.14 * (1. - ease),
            0.72 - 0.08 * ease,
        ),
    };
    vr::View {
        eye,
        rotation: Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch),
        half_height,
        time: if game == Solitaire {
            1145. + t * 2.
        } else {
            8. + t + index as f32 * 4.
        },
        level: 0.32 + 0.13 * (t * std::f32::consts::TAU * 2.).cos(),
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Cut {
    Gameplay,
    Vr,
    Listing,
}

impl Cut {
    // Divide the preview at frame boundaries. Rounding each clip independently
    // would lose frames and put the final captions out of sync.
    fn boundary(self, index: usize) -> u32 {
        match self {
            Self::Listing => index as u32 * PREVIEW_SECONDS * FPS / GAMES.len() as u32,
            Self::Gameplay | Self::Vr => index as u32 * SECONDS * FPS,
        }
    }

    fn shots(self) -> Vec<&'static Shot> {
        if self == Self::Listing {
            GAMES.iter().collect()
        } else {
            std::iter::once(&INTRO)
                .chain(GAMES)
                .chain([&OUTRO])
                .collect()
        }
    }
}

fn export(gpu: &mut Gpu, out: &Path, cut: Cut, proof: bool) -> Result<()> {
    let is_vr = cut == Cut::Vr;
    let listing = cut == Cut::Listing;
    let shots = cut.shots();
    let name = match cut {
        Cut::Vr => "TinyARCADE-VR",
        Cut::Gameplay => "TinyARCADE-Gameplay",
        Cut::Listing => "TinyARCADE-Preview",
    };
    let (song, credit) = if is_vr {
        ("vintage", "Vintage Menu by iamoneabe")
    } else {
        ("darkness_road", "Darkness Road by MintoDog")
    };
    let total = cut.boundary(shots.len()) / FPS;
    let [w, h] = BOARD;
    #[cfg(any(windows, target_os = "linux"))]
    let [w, h] = if is_vr { vr::BOARD } else { [w, h] };
    gpu.resize_targets(w, h);
    #[cfg(any(windows, target_os = "linux"))]
    let camera = is_vr.then(|| vr::Preview::new(gpu, W, H));
    let stills = out.join(if is_vr { "vr" } else { "desktop" });
    if !listing {
        store_media::prepare(&stills)?;
    }
    let mut showcase = is_vr.then(|| Canvas::new(W, H, 1));
    let mut encoder = if proof {
        None
    } else {
        Some(
            Command::new(encoder_path())
                .args([
                    "-hide_banner",
                    "-loglevel",
                    "error",
                    "-y",
                    "-f",
                    "rawvideo",
                    "-pixel_format",
                    "rgba",
                    "-video_size",
                    &format!("{W}x{H}"),
                    "-framerate",
                    &FPS.to_string(),
                    "-i",
                    "pipe:0",
                    "-i",
                ])
                .arg(format!("assets/music/{song}.ogg"))
                .args([
                    "-t",
                    &total.to_string(),
                    "-map",
                    "0:v",
                    "-map",
                    "1:a",
                    "-map_metadata",
                    "-1",
                    "-c:v",
                    "libx264",
                    "-preset",
                    "veryfast",
                ])
                .args(if listing {
                    &[
                        "-profile:v",
                        "high",
                        "-level:v",
                        "4.0",
                        "-b:v",
                        "11M",
                        "-minrate",
                        "11M",
                        "-maxrate",
                        "11M",
                        "-bufsize",
                        "11M",
                        "-x264-params",
                        "nal-hrd=cbr",
                    ][..]
                } else {
                    &["-crf", "16"]
                })
                .args([
                    "-pix_fmt",
                    "yuv420p",
                    "-vf",
                    &format!("fade=in:d=0.25,fade=out:st={}:d=0.5", total as f32 - 0.5),
                    "-af",
                    // Start the Ogg samples at zero so the listing ends at exactly 30 s.
                    &format!(
                        "asetpts=N/SR/TB,afade=in:d=0.2,afade=out:st={}:d=1.5",
                        total as f32 - 1.5
                    ),
                    "-c:a",
                    "aac",
                    "-ar",
                    "48000",
                    "-b:a",
                    if listing { "256k" } else { "192k" },
                    "-movflags",
                    "+faststart",
                    "-metadata",
                    &format!("title={name}"),
                    "-metadata",
                    &format!("copyright={}", store_media::COPYRIGHT),
                    "-metadata",
                    &format!("comment=Music: {credit} (CC0). Excerpt with fades."),
                ])
                .arg(out.join(format!("{name}.partial.mp4")))
                .stdin(Stdio::piped())
                .spawn()?,
        )
    };
    let timestamp = |frame: u32| {
        let millis = (frame * 1000 + FPS / 2) / FPS;
        let seconds = millis / 1000;
        format!(
            "{:02}:{:02}:{:02}.{:03}",
            seconds / 3600,
            seconds / 60 % 60,
            seconds % 60,
            millis % 1000
        )
    };
    let mut vtt = format!("WEBVTT\n\nNOTE {}\n\n", store_media::COPYRIGHT);
    for (index, shot) in shots.iter().enumerate() {
        println!("{name}   {}/{}   {}", index + 1, shots.len(), shot.title);
        let start = cut.boundary(index);
        let end = cut.boundary(index + 1);
        let frames = end - start;
        let note = if index == 0 {
            format!("[Instrumental music: {credit}]\n")
        } else {
            String::new()
        };
        let description = match cut {
            Cut::Vr if index == 0 => format!("{} {}", Arcade::GAMES.len(), shot.vr),
            Cut::Vr => shot.vr.to_string(),
            _ => shot.desktop.to_string(),
        };
        vtt.push_str(&format!(
            "{} --> {}\n{note}{} — {}\n\n",
            timestamp(start),
            timestamp(end),
            shot.title,
            description.replace('\n', " ")
        ));
        let mut game = Playback::start(shot, cut);
        if shot.game == Launcher {
            launcher::draw(gpu, Default::default(), Some(false), Some(is_vr));
        }
        let overlay = caption(gpu, shot, index, cut, &description);
        let first = if proof { frames / 2 } else { 0 };
        game.advance(first * (120 / FPS));
        for n in first..frames {
            game.advance(120 / FPS);
            let t = n as f32 / FPS as f32;
            let u = n as f32 / (frames - 1) as f32;
            let scene = game.scene(gpu, [w, h], is_vr, t);
            let play = match cut {
                #[cfg(any(windows, target_os = "linux"))]
                Cut::Vr => camera.as_ref().unwrap().frame(
                    gpu,
                    scene,
                    shot.game,
                    viewpoint(shot.game, index, t, u),
                ),
                _ => gpu.screenshot(scene, w, h),
            };
            if !listing && n == frames / 2 && index + 1 < shots.len() {
                screenshot(&play, &stills, index + 1, shot, false)?;
                if let Some(c) = &mut showcase {
                    showcase_panel(c, shot.game, &play);
                }
            }
            let mut frame = if is_vr {
                let mut p = play;
                p.draw_pixmap(
                    0,
                    0,
                    overlay.img.as_ref(),
                    &PixmapPaint::default(),
                    Transform::identity(),
                    None,
                );
                p
            } else {
                let mut p = overlay.img.clone();
                for (line, row) in play.data().chunks_exact(w as usize * 4).zip(
                    p.data_mut()
                        .as_chunks_mut::<{ W as usize * 4 }>()
                        .0
                        .iter_mut()
                        .skip(40),
                ) {
                    row[420 * 4..].copy_from_slice(line);
                }
                p
            };
            let progress = (index as f32 + u) / shots.len() as f32;
            let bar = (progress * W as f32) as usize;
            for row in frame.pixels_mut().rchunks_exact_mut(W as usize).take(6) {
                row[..bar].fill(color(MINT, 255).to_color_u8().premultiply());
            }
            let thumbnail = if is_vr {
                shot.game == Pinball
            } else {
                index == 0
            };
            if proof || (thumbnail && n == frames / 2) {
                let file = if proof {
                    format!("{name}-{index:02}.png")
                } else {
                    format!("{name}.png")
                };
                std::fs::write(out.join(file), store_media::png(&frame)?)?;
                if proof {
                    break;
                }
            }
            if let Some(child) = &mut encoder
                && let Err(err) = child.stdin.as_mut().unwrap().write_all(frame.data())
            {
                let _ = child.wait();
                return Err(err.into());
            }
        }
    }
    if let Some(mut c) = showcase {
        showcase_banner(&mut c, &gpu.fonts);
        save_rgb(&c.img, &stills.join("00-VR-Support.png"), false)?;
    }
    if let Some(mut child) = encoder {
        if !child.wait()?.success() {
            return Err("FFmpeg failed".into());
        }
        std::fs::rename(
            out.join(format!("{name}.partial.mp4")),
            out.join(format!("{name}.mp4")),
        )?;
        std::fs::write(out.join(format!("{name}.vtt")), vtt)?;
    }
    Ok(())
}

// Composite the uncaptioned single-eye frames before painting the central band.
// Each half-size frame extends behind the band to keep the action in view.
fn showcase_panel(c: &mut Canvas, game: Screen, play: &tiny_skia::Pixmap) {
    let (x, y) = match game {
        Racing => (0., -48.),
        VOLT => (960., -50.),
        Solitaire => (0., 590.),
        Golf => (960., 635.),
        _ => return,
    };
    c.img.draw_pixmap(
        0,
        0,
        play.as_ref(),
        &PixmapPaint {
            quality: tiny_skia::FilterQuality::Bilinear,
            ..Default::default()
        },
        Transform::from_translate(x, y).pre_scale(0.5, 0.5),
        None,
    );
}

fn showcase_banner(c: &mut Canvas, fonts: &Fonts) {
    c.fill(&rounded(956., 0., 8., H as f32, 0.), NIGHT, 255);
    c.gradient(
        &rounded(0., 430., W as f32, 220., 0.),
        430.,
        650.,
        &[(0., 0x271753), (0.58, NIGHT), (1., 0x201547)],
    );
    for (y, colour) in [(430., MINT), (644., VIOLET)] {
        c.fill(&rounded(0., y, W as f32, 6., 0.), colour, 255);
    }
    for side in [-1., 1.] {
        for (i, colour) in [GOLD, 0xff8968, PINK].into_iter().enumerate() {
            let width = 310. - 58. * i as f32;
            let x = if side < 0. { 0. } else { W as f32 - width };
            c.fill(
                &rounded(x, 504. + 19. * i as f32, width, 10., 0.),
                colour,
                255,
            );
        }
        for (x, y, r, colour) in [
            (360., 480., 13., MINT),
            (421., 552., 19., PAPER),
            (307., 602., 10., GOLD),
        ] {
            c.star(960. + side * (960. - x), y, r, colour);
        }
    }
    // VR SUPPORT in the launcher's two-tone arcade lettering.
    const R: [u8; 7] = [126, 99, 99, 126, 120, 108, 102];
    const P: [u8; 7] = [126, 99, 99, 126, 96, 96, 96];
    let title = [
        [99, 99, 99, 99, 54, 28, 8],
        R,
        [63, 96, 96, 62, 3, 3, 126],
        [99, 99, 99, 99, 99, 99, 62],
        P,
        P,
        [62, 99, 99, 99, 99, 99, 62],
        R,
        [127, 127, 28, 28, 28, 28, 28],
    ];
    c.t = Transform::from_translate(543., 462.).pre_scale(2., 1.625);
    for (i, glyph) in title.into_iter().enumerate() {
        let x = i as f32 * 44. + if i < 2 { 0. } else { 26. };
        marquee_glyph(c, glyph, x, 0., i < 2);
    }
    c.t = Transform::identity();
    c.text(
        &fonts.sans,
        &format!(
            "All {} games in seated VR   •   OpenXR headset required",
            Arcade::GAMES.len()
        ),
        960.,
        603.,
        36.,
        PAPER,
        0.5,
    );
}

// Render the desktop scenes directly, without window chrome or a VR control.
fn screenshots(gpu: &mut Gpu, dir: &Path, snap: bool) -> Result<()> {
    let (w, h) = if snap { (1500, 1000) } else { (2560, 1600) };
    gpu.resize_targets(w, h);
    let order = if snap { SNAP } else { MAC };
    for (position, &id) in order.iter().enumerate() {
        let shot = featured(id);
        let mut game = Playback::start(shot, Cut::Listing);
        if id == Launcher {
            launcher::draw(gpu, Default::default(), Some(false), None);
        }
        // Show Flux Fence just after the first cut fills part of the grid.
        game.advance(if id == FLUX { 336 } else { 180 });
        let scene = game.scene(gpu, [w, h], false, 0.);
        let frame = gpu.screenshot(scene, w, h);
        screenshot(&frame, dir, position + 1, shot, snap)?;
    }
    Ok(())
}

fn screenshot_name(number: usize, shot: &Shot) -> String {
    format!("{number:02}-{}", shot.title.replace(' ', "-"))
}

fn screenshot(
    frame: &tiny_skia::Pixmap,
    dir: &Path,
    number: usize,
    shot: &Shot,
    snap: bool,
) -> Result<()> {
    let file = dir.join(format!("{}.png", screenshot_name(number, shot)));
    save_rgb(frame, &file, snap)
}

fn save_rgb(frame: &tiny_skia::Pixmap, file: &Path, snap: bool) -> Result<()> {
    // Store screenshots are opaque RGB, without an alpha channel.
    let rgb: Vec<_> = frame
        .data()
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|p| &p[..3])
        .copied()
        .collect();
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, frame.width(), frame.height());
    encoder.set_color(png::ColorType::Rgb);
    encoder.add_text_chunk("Copyright".into(), store_media::COPYRIGHT.into())?;
    encoder.write_header()?.write_image_data(&rgb)?;
    if snap && bytes.len() >= 2_000_000 {
        return Err(format!("{} exceeds the Snap Store limit", file.display()).into());
    }
    std::fs::write(file, bytes)?;
    Ok(())
}

pub fn run(args: &[String]) -> Result<()> {
    project_root()?;
    let proof = match args {
        [] => false,
        [mode] if mode == "--proof" => true,
        [mode] if mode == "--listings" || mode == "--snap" => false,
        _ => return Err("Usage: --trailers [--proof | --listings | --snap]".into()),
    };
    let out = Path::new(if proof {
        "target/trailer-proof"
    } else {
        "target/packages/trailers"
    });
    let mut gpu = crate::block_on(Gpu::new(
        &wgpu::Instance::default(),
        None,
        BOARD[0],
        BOARD[1],
    ));
    if args
        .first()
        .is_some_and(|a| a == "--snap" || a == "--listings")
    {
        let snap = Path::new("store/snap");
        store_media::prepare(snap)?;
        screenshots(&mut gpu, snap, true)?;
        if args[0] == "--snap" {
            return Ok(());
        }
        let mac = Path::new("store/mac");
        store_media::prepare(mac)?;
        screenshots(&mut gpu, mac, false)?;
        export(&mut gpu, mac, Cut::Listing, false)?;
        for ext in ["mp4", "vtt", "png"] {
            let file = format!("TinyARCADE-Preview.{ext}");
            std::fs::copy(mac.join(&file), snap.join(&file))?;
        }
    } else {
        store_media::prepare(out)?;
        export(&mut gpu, out, Cut::Gameplay, proof)?;
        #[cfg(any(windows, target_os = "linux"))]
        export(&mut gpu, out, Cut::Vr, proof)?;
        if proof {
            export(&mut gpu, out, Cut::Listing, true)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vr_showcase_fills_four_panels_from_gameplay() {
        let mut image = Canvas::new(W, H, 1);
        let mut frame = tiny_skia::Pixmap::new(W, H).unwrap();
        for shot in Cut::Vr.shots() {
            let tint = match shot.game {
                Racing => GOLD,
                VOLT => PINK,
                Solitaire => MINT,
                Golf => VIOLET,
                _ => continue,
            };
            frame.fill(color(tint, 255));
            showcase_panel(&mut image, shot.game, &frame);
        }
        showcase_banner(&mut image, &Fonts::new());
        for (x, y, tint) in [
            (480, 215, GOLD),
            (1440, 215, PINK),
            (480, 865, MINT),
            (1440, 865, VIOLET),
        ] {
            assert_eq!(
                image.img.pixel(x, y).unwrap(),
                color(tint, 255).to_color_u8().premultiply()
            );
        }
        assert!(image.img.pixels().iter().all(|pixel| pixel.alpha() == 255));
    }

    #[test]
    fn every_launcher_game_has_a_playable_desktop_and_vr_shot() {
        assert_eq!(GAMES.len(), Arcade::GAMES.len());
        for game in Arcade::GAMES {
            let shot = featured(game);
            assert!(!shot.desktop.is_empty() && !shot.vr.is_empty());
            for cut in [Cut::Gameplay, Cut::Vr] {
                // Also catch stale titles used to select the launcher demos.
                let mut take = Playback::start(shot, cut);
                take.advance(SECONDS * 120);
            }
        }
    }

    #[test]
    fn every_cut_shows_each_launcher_game_once() {
        for cut in [Cut::Gameplay, Cut::Vr, Cut::Listing] {
            let shots = cut.shots();
            for game in Arcade::GAMES {
                assert_eq!(shots.iter().filter(|s| s.game == game).count(), 1);
            }
            assert_eq!(cut.boundary(0), 0);
            let total = cut.boundary(shots.len());
            if cut == Cut::Listing {
                assert_eq!(total, 30 * FPS);
                assert!(shots.iter().all(|s| s.game != Launcher));
            }
            for i in 0..shots.len() {
                let frames = cut.boundary(i + 1) - cut.boundary(i);
                assert!(frames > 1);
                assert!(frames.abs_diff(total / shots.len() as u32) <= 1);
            }
        }
    }

    #[test]
    fn listings_fit_the_screenshot_slots() {
        for (order, count) in [(SNAP, 5), (MAC, 10)] {
            assert_eq!(order.len(), count);
            assert!(order[0] == Launcher);
            for (i, &game) in order.iter().enumerate() {
                assert!(!order[..i].contains(&game));
                assert!(featured(game).game == game);
            }
        }
    }

    #[test]
    fn snap_packages_the_current_screenshots() {
        let names = SNAP
            .iter()
            .enumerate()
            .map(|(i, &game)| screenshot_name(i + 1, featured(game)))
            .collect::<Vec<_>>();
        let inputs = format!("store/snap/{{{}}}.png", names.join(","));
        assert!(include_str!("../packaging/linux.sh").contains(&inputs));
    }
}
