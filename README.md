# Tiny Arcade

**16 games · Windows, Linux, macOS & Android · Web browsers · Seated VR on Windows & Linux**

Tiny Arcade is a free, open-source collection of 16 games. Race up to three friends, chase a high score or settle in for a hand of [Solitaire](#tiny-arcade-solitaire).

**[New in v1.1.0](changelog.md#v110)** — Race toy cars in [Pocket Rally](#pocket-rally), play 90 holes of [Mini-Golf](#mini-golf) or try ten [Pinball](#pinball) tables. Steer a tank in [Vector Siege](#vector-siege), roll through 36 courses in [Marble Drift](#marble-drift) or claim territory in [Flux Fence](#flux-fence).

**[Play now in your browser](https://matt123p.github.io/tiny-arcade/)** · [Touchscreen guide](#playing-on-a-touchscreen) · [Android app](#android) · [Build the desktop app](#build-and-run) · [Set up VR](#seated-vr-on-windows-and-linux)

[![Tiny Arcade launcher with all 16 games and the Enter VR button](docs/Launcher.png)](docs/Launcher.png)

- **Play anywhere.** Jump straight in on a phone, tablet or computer with no install. The desktop and Android apps work offline, soundtrack included.
- **Step inside the arcade.** In VR, play Solitaire at a desk overlooking the water or climb through eight changing landscapes in Acorn Ascent. Use motion controllers or stick with your gamepad.
- **Make the top ten.** Chase a new personal best across twelve arcade games, then put your three initials on the local high-score table.
- **Play your way.** Grab a controller, use a keyboard and mouse or tap the on-screen joystick. Switch games mid-deal and Solitaire will keep your place.

## Getting started

Click or tap a game to play. On a keyboard, use the arrow keys and press **Enter**. With a controller, choose a game and press **A**.

Leave the launcher idle for 30 seconds to watch all 16 games in turn. Each game plays for 10 seconds. Games with a high-score table then show it for 6 seconds. Any input returns you to the launcher. Demos leave your saves and scores untouched.

When you launch a game or return home, the screen fades to black and the music fades out. In VR, a puff of smoke clears the board before the fade. The next track starts while the view is black. Play resumes when the new screen has faded in.

Choose **Fullscreen** beside **About** on the launcher, then **Exit fullscreen** to return to a window. In the desktop app, **F11** also toggles fullscreen during a game. The browser version shows the button when the browser allows fullscreen.

Click the GitHub icon on the home screen to open the [source repository](https://github.com/matt123p/tiny-arcade).

Scores, initials and saved games stay on your device. Read the [privacy policy](https://matt123p.github.io/tiny-arcade/privacy.html) for details and instructions on clearing your data.

Press **Esc** during play to pause. Pause and result screens show your current score and local high scores. Reef Sweep shows fastest clears, Mini-Golf shows your scorecard and course best, and Pocket Rally shows the race standings. Choose **Resume** on the left to keep playing or **Quit Game** on the right to end the run and return to the launcher.

Click the **four gold squares** at the top left to return to the launcher and keep your game. Select the same game again to pick up where you left off.

When you lose a life in an arcade game, the action pauses briefly to show what happened. The last hit stays visible a little longer before the game shows your result or asks for initials. On the result screen, choose **Retry** to play again or **Quit Game** to return to the launcher.

In the desktop build, press **F3** anywhere to show or hide the FPS counter and its rolling 30-second chart. The overlay starts off and samples rendered frames every quarter second.

The build label below the GitHub icon shows GitVersion’s full version for `main` builds. Store releases and GitHub Pages use the release version configured in `Cargo.toml`. Local development builds use `gitversion` when available, otherwise they show the local commit or package version. See the [changelog](changelog.md) for release notes.

## Playing on a touchscreen

You can play all 16 games in your browser on **any iOS or Android phone or tablet**, including iPhones and iPads. [Open Tiny Arcade](https://matt123p.github.io/tiny-arcade/) and tap a game to start. There’s nothing to install. Use an up-to-date browser with WebGL 2 enabled.

Play in portrait or turn your device sideways for a wider view. The controls change with each game. In [Ember Ferry](#ember-ferry) and [Comet Quarry](#comet-quarry), steer with the joystick on the left and use **Boost** and **Fire** on the right. You can turn and shoot at the same time.

[![Ember Ferry in landscape with the joystick on the left and Boost above Fire on the right](docs/EmberFerryTouch.png)](docs/EmberFerryTouch.png)

- Drag cards directly on the board in **[Solitaire](#tiny-arcade-solitaire)**. In **[Reef Sweep](#reef-sweep)**, tap a tile to reveal it or switch to **Flag mode** to mark a mine.
- **[Mini-Golf](#mini-golf)** lets you [pull back to aim](docs/GolfTouch.png) anywhere on the playfield. Pull farther for more power, then lift your finger to putt.
- **[Prism Break](#prism-break)** uses a short slider on the left to move the paddle. Tap **Serve** to launch the ball.
- **[Pinball](#pinball)** gives each thumb a flipper. Hold **Launch** above the right flipper and release when the power bar reaches the green mark.

Tap **Pause** during play, then choose **Resume** or **Quit Game**. To switch games and keep your place, tap the **four gold squares** at the top left.

Tap the **sliders** icon to open **Controller settings**. Turn off **On-screen joystick** to hide the touch controls. The browser remembers your choice, and the sliders stay at the lower left so you can turn the controls back on.

The [Android app](#android) has the same touch controls and lets you play offline.

## Seated VR on Windows and Linux

Lean over the garden table to follow six toy cars, line up a shot through a tank sight or play Solitaire by the lake. These single-eye views come from the VR renderer. Select a picture to see it at full size.

| Pocket Rally · Desktop Dash | Vector Siege · Tank sight |
|:---:|:---:|
| [![Six toy cars racing around a keyboard on a table in the garden](docs/VRRally.png)](docs/VRRally.png) | [![Sparks fly as a shot hits a wireframe tank in the circular sight](docs/VRGuardian.png)](docs/VRGuardian.png) |
| **Pinball · Sunset Speedway** | **Mini-Golf · Coral Keys** |
| [![The inclined Sunset Speedway table with its illuminated backglass and amber score display](docs/VRPinballSpeedway.png)](docs/VRPinballSpeedway.png) | [![Looking downhill from the tee towards two ducks between waterfalls](docs/VRDownhill.png)](docs/VRDownhill.png) |
| **Solitaire · Lakeside desk** | **Marble Drift · Lava Rift** |
| [![A tilted Solitaire board and a coffee cup on a wooden desk overlooking the lake](docs/VRSolitaire.png)](docs/VRSolitaire.png) | [![A blue marble crossing a narrow floating bridge beside an erupting volcano](docs/VRMarbleDrift.png)](docs/VRMarbleDrift.png) |

Start your headset and choose its headphones as the default audio output. You need a Vulkan GPU, an active OpenXR runtime with `XR_KHR_vulkan_enable2`, and the OpenXR loader (`openxr_loader.dll` on Windows or `libopenxr_loader.so.1` on Linux). The home screen checks for a compatible headset in the background. Select **Enter VR** when it appears. If you connect your headset later, allow up to 15 seconds on the active home screen for detection.

To return to desktop mode, go home and point at **Exit VR** with either controller, then squeeze the trigger. You can also click it in the desktop mirror. If the runtime ends the session, play continues on the desktop.

To start directly in VR, use the command line flag `--vr`

```sh
cargo run --release --locked -- --vr
```

Sit facing forward. Press **F8** to recenter at any time. Keep the desktop mirror in focus. You can use motion controllers, a mouse, a keyboard or a gamepad. If OpenXR setup fails, the console explains why and the game opens in desktop mode.

- **Marble Drift** places a floating 3D course in front of your seat. Lean to judge the edges of a bridge. Point and pull the right trigger to select a level, steer with the left stick and hold **A** to brake. The route strip sits above the track.
- **Vector Siege** puts the battlefield behind a circular tank sight. Lean to look through the scope. Turn the hull with the two thumbsticks to aim and squeeze the right trigger to fire.
- **Mini-Golf** puts you on a full nine-hole course. Follow the paths between numbered tees, scout a bank shot or teleport back to the ball. The desktop mirror shows the current hole from above.
- **Pocket Rally** sets up a toy racetrack in the garden. Lean over the table or move around it. Flick the right motion-controller stick left or right to switch sides, or forward and back to step closer or farther away. Press the stick or **F8** to return to the starting view.
- **Nova Patrol, Volt Vixen, Prism Break, Comet Quarry and Ember Ferry** float in themed environments. In Nova Patrol, the playfield hangs [beside a ringed planet](docs/VRNovaPatrol.png). The music pans as you turn your head, and its volume drives the glow around the playfield.
- **Pinball** puts an inclined cabinet in front of you with metal rails, a spring plunger and solid flippers. Each table has its own [illustrated backglass](docs/Pinball.md#vr-backbox). Look between the speakers for the amber score, ball count and active bonus. With headphones, the music comes from those speakers and each impact comes from its position on the table as you lean or turn. Select a table with the right trigger. Hold A to pull the plunger and release it to launch. Use each trigger for its own flipper.
- **Solitaire and Reef Sweep** sit on a tilted board on a wooden desk overlooking a lake. Watch clouds drift and birds fly past the windows as the water ripples below. A brief shower passes through about every 20 minutes.
- **Orchard Coil** floats in a [summer garden](docs/VROrchardCoil.png). Only the fenced playing grid appears on the board, with the trees and flowers around you.
- **Acorn Ascent** changes the surrounding landscape with each of its eight levels, from Pine Switchbacks through [Moonlit Steps](docs/VRAcornAscent.png) to Canopy Crown.

In Orchard Coil, the caterpillar’s rounded segments and the bevelled stones rise from the same grid, so you can judge collisions even when you lean to the side. Menus open in front of the playfield. Point at the floating controls and squeeze the right trigger to select one. Look for the four gold squares at the top left to return to the launcher. The desktop mirror keeps the original mouse layout.

Add a game flag such as `--vr --reef` to start directly. To inspect a single view without a headset, use `cargo run --locked -- --preview room.png --vr patrol`. Replace `patrol` with `solo 1 2.6`, `marble 31 2.5`, `flux 1 10.7`, `siege 3 9.8`, `golf 2 1`, `volt`, `prism`, `pinball 1 12.2`, `quarry`, `ferry`, `solitaire`, `reef`, `climb` or `coil`.

To preview a specific Acorn Ascent level, run `cargo run --locked -- --preview falls.png --vr ascent 3`. Use `--vr-left` or `--vr-right` in place of `--vr` in preview commands to inspect the two eye views.

### VR high scores

Turn around in the launcher to see fourteen local score tables in two rows, in launcher order. Mini-Golf keeps a separate record on each course card. Point either controller at a table and squeeze and release its trigger. The table moves closer and the others dim. Click it again to put it back, or select another visible table. Solitaire shows the current draw mode once opened, and Reef Sweep shows the selected difficulty. Pinball shows the selected table. Looking at scores does not pause play.

### VR motion controllers

On the home screen, point **either controller** at a game. Squeeze and release that controller's trigger over the same tile to launch it. Move off the tile before releasing to cancel.

During play, point the right controller at a menu, Solitaire or Reef Sweep. The gold ring shows where the trigger will click. Hold the trigger to drag a card and release to drop it. In Reef Sweep, point at a tile and use the right trigger to reveal it or the left trigger to flag it. For stick navigation, use the left stick and confirm with right A. Aim away from the board and back to resume pointing.

| Action | Valve Index | Oculus / Meta Touch |
| --- | --- | --- |
| Move or navigate | Left stick | Left stick |
| Point and click, or fire during play | Right trigger | Right trigger |
| Confirm or primary action | Right A | Right A |
| Pause or back | Right B | Right B |
| Secondary action, including flagging a Reef Sweep tile | Left trigger or left A | Left trigger or X |
| Volt Vixen special or Solitaire undo | Left B | Y |
| Scores where available | Click left stick | Click left stick |
| Recenter | Click right stick | Click right stick |

Other devices exposing the OpenXR Simple Controller profile have basic right-hand pointing and selection, left-hand secondary selection and left menu for back. Use a gamepad or keyboard for movement if that profile has no stick.

## Keyboard, touch and controllers

Use a keyboard on any device, including phones and iPads. In the browser, click or tap the game if it needs keyboard focus.

Phones and tablets show [touch controls](#playing-on-a-touchscreen) automatically. Touchscreen laptops keep the full playfield.

Connect a USB joystick or pair a Bluetooth controller, then press a button. Windows, macOS and Linux support controllers in the desktop app and in the [browser arcade](https://matt123p.github.io/tiny-arcade/). In a browser, including on mobile, the device must be available through the Gamepad API. A green dot on the sliders shows the browser has detected it. Controllers work with the on-screen joystick hidden.

- On the desktop home screen, use the **right stick** to move the cursor and press **A** or the **right trigger** to click a game. The left stick or D-pad resumes tile navigation.
- Use the **left stick** or **D-pad** to move. In Solitaire, move the cursor and press **A** to select a card.
- **A** performs the main action. **X** and **Y** perform secondary actions. In Volt Vixen, **A** fires right, **X** fires left and **Y** pulses.
- In any pause menu, move with the **arrow keys**, **WASD**, **left stick** or **D-pad**. Confirm with **Enter**, **Space** or **A**.
- **Start** pauses or resumes play. **B** goes back. In the browser, Controller settings show the current button assignments.

## Build and run

The [desktop build guide](docs/DesktopBuilds.md) covers GitHub Actions downloads for Windows, Linux and macOS, including Microsoft Store, Snap and Mac App Store packages.

[Install stable Rust with rustup](https://rust-lang.org/tools/install/). Download or clone the [source repository](https://github.com/matt123p/tiny-arcade), then open a terminal in the directory containing `Cargo.toml`. The first build downloads dependencies and can take several minutes.

Desktop builds need a GPU supported by wgpu. They include the fonts and soundtrack, generate sound effects locally and work offline. Audio output is optional.

### Windows (PC)

Use the default MSVC Rust toolchain. If the installer prompts for Visual Studio Build Tools, select **Desktop development with C++** and the Windows SDK. In PowerShell, build and launch the arcade.

```powershell
cargo run --release --locked
```

Native Windows builds use PowerShell to download the [OpenXR loader](https://www.nuget.org/packages/OpenXR/1.1.47) from NuGet, verify its SHA-512 checksum and place `openxr_loader.dll` beside the executable. The first build of each profile needs internet access. Cargo keeps the package in its build directory for reuse until you clean it.

To play again, double-click `target\release\tinyarcade.exe`. When copying the game to another PC, include `openxr_loader.dll` from the same folder for VR. The player still needs an active OpenXR runtime and a compatible headset.

### macOS (Mac)

If you need the Xcode Command Line Tools, run `xcode-select --install` and finish the installation. Run `cargo run --release --locked` in Terminal to play directly, or build and open the app bundle.

```sh
./package-macos.sh
open "Tiny Arcade.app"
```

The script builds for your Mac’s processor, generates the icon and signs the app for local use. It skips notarization.

### Linux

Install a C compiler, pkg-config and the development packages for ALSA and udev. On Debian or Ubuntu, run the following commands to install them and launch the arcade.

```sh
sudo apt update
sudo apt install build-essential pkg-config libasound2-dev libudev-dev
cargo run --release --locked
```

To play again, run `./target/release/tinyarcade` from the repository root.

### Android

Tiny Arcade runs on Android 8.0 or later with an up-to-date Android System WebView and WebGL 2. The APK bundles the same Rust and WebAssembly game as the browser edition, including all 16 games and their audio. It needs no internet permission. Scores, settings and Solitaire saves stay in the app, separate from your browser.

Tap a tile to play. Rotate for a wider playfield with controls on either side. In Pinball, hold **Launch** and release to shoot, then use one thumb per flipper. Android **Back** closes settings, pauses or backs out of a game, or sends the launcher to the background.

[Android Build](https://github.com/matt123p/tiny-arcade/actions/workflows/android.yml) runs automatically only on pushes to `production`. You can also run it manually from GitHub Actions on a branch of your choice.

For a test APK, download and extract the **TinyArcade-Android** artifact and open `TinyArcade-debug.apk` on the device. Each hosted build uses a fresh debug signing key. To keep saves across updates, build locally with the same key each time.

To build from source, install Rust, JDK 17 or 21, Android SDK Platform 36 and Build Tools 35.0.0. Set `JAVA_HOME` and `ANDROID_HOME` to the JDK and SDK directories. The build uses Bash, supplied by Git for Windows on Windows. From the repository root, run the following commands.

```sh
rustup target add wasm32-unknown-unknown
cd android
sh gradlew assembleDebug
```

In PowerShell use `.\gradlew.bat assembleDebug` for the last command. Gradle calls `build-web.sh` and writes `android/build/outputs/apk/debug/TinyArcade-debug.apk`. You can also open the `android` directory in Android Studio.

- **Install locally** with `sh gradlew installDebug` on a connected device or emulator.
- **Test** with `sh gradlew connectedDebugAndroidTest` on a test emulator with WebGL 2. The test taps every game tile and checks the Pinball pause menu. Use a disposable emulator because the Android test runner can remove the app and its saves.
- **Build a release** with `sh gradlew bundleRelease -PversionCode=1`. Increase the code for each release. The bundle under `android/build/outputs/bundle/release/` needs signing with your upload key before distribution.

### Web

Use a terminal on Linux or macOS. On Windows, use Windows Subsystem for Linux (WSL) and install Rust inside WSL. You’ll also need a C compiler for the build tools and Python 3 for the local server.

```sh
rustup target add wasm32-unknown-unknown
./build-web.sh
python3 -m http.server 8080 --bind 127.0.0.1 --directory target/web
```

Open [Tiny Arcade](http://127.0.0.1:8080/) in a browser with WebGL 2. Click the arcade or press a game key to start audio. Press **Ctrl+C** in the terminal to stop the server.

Browser shortcuts such as **Ctrl+F5** remain available. Function keys go to the browser. The browser keeps settings, high scores and the Solitaire deal in local storage for this site and port, independently of desktop saves.

The build script uses the matching `wasm-bindgen` CLI on your PATH or installs it
locally in `target/web-tools` on first use.
Run `./build-web.sh` again after code or asset changes and refresh the page.

To host the game, serve the contents of `target/web/` together over HTTP or HTTPS
with `.wasm` served as `application/wasm`. Opening the HTML file directly will
prevent the browser from loading the module. The initial download includes the
full soundtrack. No external asset server is required.

## About and credits

Copyright © 2026 Matt Pyne. The game and generator code are licensed under the [GNU GPL version 3 or later](COPYING).

**The TinyARCADE name, wordmark and smiling cabinet logo are reserved.** Use your own branding for independent releases. See the [licence and brand policy](LICENSE) for permitted uses and the terms for artwork and promotional screenshots.

**Store assets are separately copyrighted © 2026 Matt Pyne. All rights reserved.** The software licence excludes official posters, box art, tiles, trailers, thumbnails and captions. See the [Store copyright notice](packaging/COPYRIGHT.txt). Third-party material retains its own terms.

Open **About** on the home screen for the [recording credits](CREDITS.md),
[third-party software notices](THIRD-PARTY.txt), font licences and GPL. Use Tab to change
sections, the arrow keys to turn pages, Page Up or Page Down to skip ten pages and Esc to return.
Choose **Privacy policy** in any section, press **P** or use **Y** on a gamepad to open the policy in your browser.

## Music

Click **Music** in the launcher or press **0** anywhere to mute or restore the music. Use **−** and **+** to change the volume in 10% steps. **M** toggles the current game’s effects independently. The arcade remembers the music setting in `music.txt` alongside your saved games.

Tracks crossfade as you switch games and resume where you left them. Music gets quieter when you pause an action game and fades out when you switch to another app.

In **Vector Siege**, **Volt Vixen**, **Comet Quarry**, **Ember Ferry** and **Orchard Coil**, click the music arrows at the bottom right or press **[** and **]**. Each game remembers its own choice of 19 tracks or **No music**. You can change the track before starting, while playing or during a pause.

Each game credits its music at the bottom of its start screen. Solitaire, Prism Break and Reef Sweep show the credit for five seconds the first time you open them in a session. Open **About** on the launcher to see all the credits and licences at any time.

The [soundtrack guide](docs/music.md) links to the recordings and explains the music for each game, lap and wave.

## Mini-Golf

Choose **Mini-Golf** on the launcher, pick a course and select **Tee off**. You have **45 balls and 4 minutes 30 seconds** to finish nine holes. Each putt uses one ball, including a shot into water. Pause stops the clock. A putt already in motion can still count when time runs out. Finish in as few strokes as possible. The scorecard shows par and strokes for each hole, and each course card shows your best completed round. Desktop records are stored in `golf-best.txt`.

To start directly from a source checkout, run `cargo run --release --locked -- --golf`. For [seated VR](#seated-vr-on-windows-and-linux), use `cargo run --release --locked -- --vr --golf`.

| Pine Hollow · desktop | Frost Fjord · VR |
|---|---|
| [![A putt approaching the spinning windmill on the first green](docs/MiniGolf.png)](docs/MiniGolf.png) | [![Two penguins crossing the green in the snow](docs/VRMiniGolf.png)](docs/VRMiniGolf.png) |

Outside VR, you play one hole at a time. The 3D side view flies alongside your shot and moves closer as you approach the cup. Select **Top view** to see the whole hole from above. Select **Side view** to follow the ball again. You can switch at any time during a shot with **V** or the **X** button on a gamepad.

Try **Pine Hollow** for a tour of the obstacles. Time a shot through the spinning windmill on hole 1, putt under a hopping rabbit on 2 and aim through the cottage on 3. On 4, aim up the [striped ramp](docs/GolfJump.png). A shot just over the water can stop in the sand on the far bank. Add power to carry the sand and climb the hill. On 5, the tapered barriers guide your ball into the middle of the loop. Aim slightly left or right to steer the exit. Hit firmly to stay on the rails. A slow ball rolls back down the first incline or falls off the upper curve. On 6, the [curved tunnel](docs/GolfTunnel.png) carries the ball across the green. The last three holes add moving animals to the landing zone.

You can aim straight from the tee at each windmill, cottage, tunnel, ramp or loop. If a stream crosses the approach to a windmill or cottage, line up the wider bridge with the doorway. Time your shot so the ball reaches the windmill between sails.

In side view, the camera flies around obstacles that block your view of the ball. While the ball is under a tunnel, cottage or windmill roof, follow the white dot on the elevation profile. The camera heads for the exit once the ball passes the halfway point. A gold band tracks the ball along the curved tunnel. The cottage and windmill arches light up while the ball is inside. The floor slopes down toward the far opening. A weak shot into the low end can roll back out the way it came in.

The side camera stays steady when an animal walks in front of the ball. On Moonlit Ruins and Star Carnival, the pink warp ring pulls the ball into a shaft. Once the trap door closes, the camera flies to the [star hatch](docs/GolfPortal.png). The hatch slides open and launches the ball along its incoming line.

The arrows point uphill. Check the elevation profile in the bottom left to see where the next crest or drop lies. A fast ball can leave the ground at a sharp crest. Watch its shadow to judge the landing. A weak putt can roll back. Deep sand on the outside of an obstacle can stop even a full-power drive and leave you a recovery shot. The ball cuts a [shallow track through the sand](docs/GolfSand.png) that stays visible until you leave the hole.

Look for the dashed contours on a raised green. A gentle putt curves downhill, while a firmer shot holds its line longer. Bank around the rock gardens or cross the stream on a wooden bridge. On [Coral Keys hole 4](docs/GolfCrossing.png), watch for the green lights on the striped gate or aim for the wider bridge, which stays open.

### Putting and movement

A glancing hit on a rail or bumper puts sidespin on the ball. That spin can change the angle of the next bank. Ice lets the ball skid, while sand slows both its motion and its spin.

Ease off near the flag to let the ball roll over the rim and drop into the cup. A fast ball can roll straight over the cup, and a putt that catches the edge needs to arrive more slowly than one down the middle. Hard banks can come off the rail a little faster or slower each time. A soft bank gives you a more predictable rebound.

- **Touch** — Start anywhere on the playfield and [pull back to aim](docs/GolfTouch.png). The ball travels opposite your pull. Pull farther for more power, then lift your finger to putt. Slide back to your starting point to cancel. On the first tee, a hand shows how to pull back from the ball, opposite the dotted aiming line. The hint returns after 30 seconds of inactivity while the ball is ready.
- **Mouse** — Drag from the ball toward your target. Drag farther for more power. Release to putt, or drag back to the ball to cancel.
- **Keyboard or gamepad** — Choose a course with left or right and press Enter or A. Aim with left and right, adjust power with up and down, then press Space or A to putt. The yellow dots and power bar grow with shot strength.
- **VR** — Use the left stick to aim and adjust power. The dotted guide follows the ramp and the bar beside the putter shows shot strength. Squeeze the right trigger to putt. Once the ball settles, the view briefly fades and you land beside it in a ring of sparks. Hold the left trigger, point at the ground and release to teleport to the cyan marker. Hold X and use the stick to walk. Press Y to return to the ball. On Index, use left A and left B for walking and returning. The red flag marks your current hole.
- **Scorecard** — Press Esc, Start or right B to pause. Choose Resume, restart the round with R, or return to the course picker with C. M toggles effects.

### Course guide

| Course | Shot to try |
|---|---|
| Pine Hollow | Wait for a clear path through the [windmill](docs/VRWindmill.png). |
| Coral Keys | From the [raised tee](docs/VRDownhill.png), roll downhill between the ducks. A splash costs the stroke and returns the ball to its previous position. |
| Copper Canyon | Launch over the stream and bank off the red spring bumper. |
| Frost Fjord | Watch the penguins cross before judging the speed of the ice. |
| Clockwork Pier | Time the rotating sails and sliding gates. |
| Rocket Ridge | Try a [full loop](docs/GolfLoop.png) on the first tee to fly over the sand. |
| Moonlit Ruins | Use the glowing tunnel to switch lanes. |
| Cyclone Bay | Bend the ball through a whirlpool. |
| Cinder Keep | Jump the lava with a firm putt up the ramp. |
| Star Carnival | Clear the loop and dodge the rabbits on the final green. |

## Reef Sweep

![Reef Sweep in the Shallows](docs/ReefSweep.png)

Reveal every safe tile to clear the reef. The first reveal and its immediate neighbors are always safe. Each number counts mines in the eight surrounding positions, including diagonals.

| Key | Board | Size | Mines |
| --- | --- | --- | --- |
| **1** | Shallows | 9 × 9 | 10 |
| **2** | Lagoon | 16 × 16 | 40 |
| **3** | Trench | 30 × 16 | 99 |

- Click to reveal a tile. Right-click to place or remove a flag, or click **Reveal mode** to switch to **Flag mode**. With the keyboard, use the arrows, **Space** to reveal and **F** to flag.
- Click an open number when its flag count matches to reveal the other neighbors. A misplaced flag can expose a mine.
- **P** pauses and hides the board. **Esc** pauses during play. Press it again to return to the arcade. **R** or **New board** starts fresh.
- The timer starts on the first reveal. Shallows, Lagoon and Trench each have a separate top ten for the fastest clears. Click **Best** or press **L** to see the current table. Earlier entries win ties. Choose **View board** after a win or loss to inspect the tiles, then **Results** to return to the table. Your personal best in `reef-times.txt` is kept even if you skip entering initials.

## Comet Quarry

![Comet Quarry with glowing rock outlines and loose diamond-shaped gems](docs/CometQuarry.png)

On touchscreens, move the left joystick sideways to turn. Hold **Boost** on the right to thrust and **Fire** to shoot. You can turn while firing or boosting.

Press **Space** to launch. Turn with **← / →**, thrust with **↑**, brake with **↓** and hold **Space** to fire. WASD works too. You keep drifting after you release thrust. The ship, shots and rocks wrap around the edges.

Break every rock to clear the belt. The jagged outlines mark solid rocks. Large rocks split in two for 40 points, medium rocks for 70. Small rocks release diamond-shaped gems and earn 120. Fly through a loose gem within seven seconds for 275 more. The dotted circle protects you for two seconds after launch or a crash.

## Ember Ferry

![Ember Ferry flying between the orange edges of a wireframe cavern](docs/EmberFerry.png)

On touchscreens, move the left joystick sideways to tilt the ferry. Tap **Boost** on the right to lift or soften a landing. Hold **Fire** to shoot.

Press **Space** to start. Tilt with **← / →**, then tap **↑** to thrust in that direction. Release the tilt control to level out. Hold **↓** to brake. WASD also works. Hold **Space** to fire downwards and steer to angle the shots.

- Rescue the green pods for 300 points each. They refill the fuel bar above your ship. Thrust and braking use fuel.
- Avoid the bright orange edges of the cavern and the red sentries. You can fly across the faint mountain outlines in the distance. Destroy a sentry for 200 points.
- Once everyone is aboard, follow the green arrows. Brake and level out until both landing lights are green. Touch down on the striped pad for 500 points plus up to 500 more for spare fuel. Landing early refuels the ship.

## Orchard Coil

![A centipede gathering fruit in Orchard Coil](docs/OrchardCoil.png)

Press **Space** to start. Steer the centipede with the **arrow keys**, **WASD** or a click in the direction you want to turn. Hold **Space** for a burst of speed. You can queue two turns. The centipede cannot reverse into its own body.

Eat eight fruits to clear the garden. Each fruit earns 100 points and grows the centipede by one segment. A golden pear appears for five seconds after the third and sixth fruits. Catch it for 400 bonus points and an extra segment. Avoid the fence, rocks and your own tail. Five garden layouts cycle as you speed up.

All three games start with three lives and pay 500 points per remaining life for clearing a stage. **P** pauses or resumes, **R** restarts while paused, **L** opens the scores, and **Esc** pauses during play. Press it again to return to the launcher.

## Flux Fence

![A gold rider drawing a double-point line with 58% of the field claimed](docs/FluxFence.png)

Steer the gold diamond along the glowing rim. Hold **Draw** and steer into the open grid to start a line. Rejoin the rim to claim the side without the pink core. Fill the dial by claiming **75%** of the field.

| Device | Move | Draw |
| --- | --- | --- |
| Keyboard and mouse | Arrows or WASD | Hold **Space** or hold the gold **Draw** button |
| Controller | Left stick or D-pad | Hold **A** or **RT** |
| Touch | On-screen joystick | Hold **Draw** |

**Try a short cut first.** Wait for the core to move away. Hold Draw, move up from the bottom rim, turn left, then head back down. Keep holding for a gold line worth 10 points per square. Release Draw mid-cut to speed up. The line stays blue for the rest of that cut and earns 5 points per square. Each captured star adds 500 points, as does each remaining life at stage clear.

The first field starts with one orange spark. The spark and pink core speed up over the first minute. Later fields start faster and add more sparks. You lose a life if the pink core touches your unfinished line, you cross it, or a fuse catches you after you stop for a second. A lost life erases the line and preserves your territory.

Launch with `--flux`. Press **P** to pause or **L** to check the local top ten. See the [field and movement measurements](docs/FluxFence.md) for the arcade comparison.

## Marble Drift

![A blue marble crossing the ice above a narrow bridge on Glacier](docs/MarbleDrift.png)

Race through **36 courses in six levels**. Travel from Dawn Peaks through Jade Forest, Polar Lights, Storm Spires and Moon Orbit to Lava Rift. Each level adds longer routes, faster sentries or trickier combinations of narrow bridges and ice. Follow the arrows to the checkered tile. The gold marker below the track shows your last checkpoint. The arrows beside it show the turns ahead.

- Choose any starting level with **← / →**, the D-pad or a tap on its number. Press **Space** or **Enter** to start. Each level leads straight into the next. Restart returns to your chosen level.
- Steer with **arrows** or **WASD**. Tap **↓ + →** for the first stretch of Daybreak, brake with **Space** before the bend, then tap **↓ + ←**. Short taps let you adjust your line while the marble coasts.
- With a controller, use the stick or D-pad and hold **A** to brake. On touchscreens use the joystick and **Brake**.
- Brake before reaching the pale blue tiles. The brakes have no effect on ice and start working again as soon as the marble reaches dry ground. Watch the red patrol lines and cross when the sentry moves away.
- Daybreak starts with **26 seconds**. Each course adds its own time allowance. Keep all spare time within a level and carry up to **10 seconds** into the next level. A fall costs two seconds and returns you to the last checkpoint. A gold clock adds three seconds and 250 points.
- With **5 seconds** left, the marble turns gold and the timer flashes once a second. Collect a clock to turn the marble blue again if you get back above five seconds.
- Each new turn checkpoint earns 100 points. A finish earns 1,000 points plus 25 per second showing on the clock. Finish Zenith, course 36, to win.

Launch directly with `--marble`. See the [design notes and reference links](docs/MarbleDrift.md) for the arcade research behind the game.

## Pocket Rally

Race six toys over three laps on ten tabletop circuits. Start with the Roadster on Desktop Dash, then try the Buggy on sand or the Tank on sticky roads. Two drivers can share a keyboard. Add controllers for up to four players in split screen. A chequered **FINAL LAP** banner appears in your view when you start lap three.

In [VR](#seated-vr-on-windows-and-linux), the whole circuit sits on a table. Red and cream rails mark both sides of the road. Look for the raised sand banks, tipped mugs and trails of spilled coffee. The Roadster stays 30 mm long on every course. [Lean in to watch the cars](docs/VRRallyClose.png) or use the right motion-controller stick to change sides and distance. Look for the coloured marker above your car and the timing board across the track. The monitor keeps the usual chase cameras for local players.

Press **C** or click the map to [compare all ten circuits](docs/RallyCourses.png). Use **[ / ]** to cycle through them. Choose a car with **Left / Right**, press **R** to change the rivals and **Enter** to get ready. On a controller, use Select for the course picker and the shoulders to cycle.

Your car accelerates automatically. Steer with **Left / Right**, hold **Up** for extra speed, use **Down** to brake or reverse and tap **Space** to jump. Press **Esc** to pause.

On [Dinner Dash](docs/RallyBreakfast.png), weave between the breakfast plates and jump the fallen fork. Watch for [spilled coffee](docs/RallyCoffee.png) on Desktop Dash and [tipped paint pots](docs/RallyPaint.png) on Bedroom Floor.

**Look for white arrows on orange tape.** Ramps made from rulers, planks and folded packaging launch you automatically. Line up before take-off and carry enough speed to clear the striped landing edge. If you fall short, your car returns just beyond the obstacle.

**Try the five jumps on [Bedroom Floor](docs/RallyBooks.png).** Leap from one storybook to the next, clear a toy train, a wall of building bricks and a bundle of pencils, then jump between the last two books. Look for the orange dots on the course map to plan your approach.

On a controller, tilt the **left stick** left or right. A small tilt gives a gentle turn. Moving the stick up or down has no effect on speed. Hold **RT** or **RB** for extra gas, **LT** or **LB** to brake or reverse, and tap **X** or **Y** to jump. In a solo race you can pick up the controller even if you started with the keyboard.

**Try a drift on Backseat Rally.** Approach a bend at speed, steer into it and hold the brake briefly. Release the brake when the sparks turn mint to boost out of the bend. On a controller use the left stick and **LT**. On touch, point the stick and hold **Brake**. A wall hit spoils the drift.

Four gates per lap offer a choice of two powers. Take Turbo for a straight or Grip for a tight turn. Ram gives you a harder shove in traffic and Shield protects against spills and knocks. Each driver can take one side of each gate per lap.

| Choose a car | Race on Desktop Dash |
| --- | --- |
| [![Pocket Rally garage](docs/Garage.png)](docs/Garage.png) | [![Six cars on Desktop Dash](docs/Racing.png)](docs/Racing.png) |
| [![Track layouts and lap estimates](docs/RallyCourses.png)](docs/RallyCourses.png) | [![Split-screen driving on Beach Break](docs/RallyDune.png)](docs/RallyDune.png) |

## Pinball

| Choose a table | Sunset Speedway · Desktop |
|:---:|:---:|
| [![The ten Pinball tables with Sunset Speedway selected](docs/PinballTables.png)](docs/PinballTables.png) | [![Sunset Speedway in play with the pit ramp and multiball instructions](docs/PinballSpeedway.png)](docs/PinballSpeedway.png) |

Watch the [animated tables](docs/Pinball.md#animated-tables) react to your shots. Break the ice to start an avalanche or catch a ball on Sunset Speedway to light the brakes.

Choose one of [ten tables](docs/Pinball.md#the-lineup) with the arrow keys and Enter, a controller or a tap. Each table keeps its own top ten. Play three balls and aim for the unlit bumpers. Completing the set pays 5,000 points and triples bumper and portal points for 12 seconds. Shoot through the glowing star at the top for another 10,000. Chain hits less than 1.6 seconds apart for up to 5×.

- Each table has one special feature. **Sunset Speedway** starts three-ball multiball when you finish two pit ramps or shoot the lit star lane. **Pearl Diver** gives you a third flipper, operated with the left control. Check the instructions below the flippers for each table’s trick.
- Look for highlights and shadows on raised bumpers, flippers and walls. The illustrated scenery lies flat under the ball. Hit both star posts for a seven-second ball save.
- On touchscreens, tap a table to play. Each flipper has a button on its own side of the screen. Hold **Launch** above the right flipper and release to shoot.
- **Hold Space until the power bar reaches the green mark, then release.** A quick tap leaves the ball in place. A weak shot rolls back for another try. The green mark takes 0.6 seconds and full power takes one second. Controller A and the on-screen Launch button send the same Space input. A ball saved in the first four seconds returns to the plunger for another shot.
- Flip with the **left and right Shift keys**, **arrow keys**, **controller triggers** or the corresponding side of the screen. Hold a flipper up to cradle a slow ball, then lower it. The first quarter of the flipper gives no extra push. Let the ball roll to the middle and flip to shoot up that side, or wait for the tip to send a harder shot across the table.
- A freshly launched ball skids before it rolls. Rubber grips a spinning ball more than a metal rail does, so two balls arriving at the same point can rebound at different angles.
- On **Sunset Speedway**, **High Noon**, **Spellbound** and **Thunder Lab**, the green dots mark lanes that return the ball to a flipper. Red arrows mark the outlanes that drain behind it.
- **P** pauses, **L** shows scores and **M** toggles effects. Press **T** before a launch or while paused to choose a different table and end the current run. Scores are stored in `pinball-1-scores.txt` through `pinball-10-scores.txt`.
- Launch straight into the selector with `cargo run --release --locked -- --pinball`. Add `--vr` for the seated cabinet.

![Lantern Grove from the side in VR](docs/PinballVR.png)

## Prism Break

![Prism Break on the Aurora court](docs/PrismBreak.png)

On touchscreens, use the short slider below the left side of the court to move the paddle from wall to wall. Tap **Serve** to launch. Touches inside the court leave the paddle and ball alone.

Move the paddle with the **mouse**, **← / →** or **A / D**. Follow the dotted guide and **click** or press **Space** to serve. Hit near the middle of the paddle for a steep return or use either end to send the ball across the court.

- Each run starts with a random choice of [ten neon backgrounds](docs/PrismCourts.jpg) and five colour palettes. Clear a court to change both, or press **B** to cycle through the scenery while keeping your colours.
- MintoDog’s **Darkness Road** speeds up from 120 to 135 BPM when the ball reaches 600 units per second. The music returns to its regular tempo on the next serve.
- Break bricks without touching the paddle to raise the multiplier up to **×8**. Silver bands take an extra hit.
- Catch the capsules from diamond bricks. **Pink** adds two balls, up to five. **Blue** widens your paddle for 14 seconds. The blue ends wobble faster over the last three seconds, and you keep the full width until the timer hits zero.
- **Gold** puts a [single-use force field](docs/PrismShield.png) across the bottom of the court. It flickers when a ball looks likely to miss and steadies if you move to catch it. A miss bounces the ball back and [shatters the field](docs/PrismShatter.png).
- You start with three lives. You lose a life when the last ball drops. Clearing a court earns 1,000 points for each life left. Eight different layouts cycle with faster serves.
- **P** pauses or resumes. Press **R** while paused to restart. **Esc** pauses during play. Press it again to return to the arcade.
- **L** shows the local top ten. Enter three initials after a qualifying run and press **Return** to save them in `prism-scores.txt`.

## Vector Siege

| Desktop | VR scope, left eye |
| --- | --- |
| [![Wireframe tanks in the mountain arena](docs/VectorSiege.png)](docs/VectorSiege.png) | [![The tank sight and radar in VR](docs/VRVectorSiege.png)](docs/VRVectorSiege.png) |

Destroy the patrol, then take out the armored guardian. Watch the tracks, hull and guns fly into place. Shells pass through a tank until it finishes forming. A direct hit shatters a patrol tank into spinning lines.

The arena is 144 meters across. The lead tank closes in while the others circle farther out. Head for either flank to find extra supplies and slip behind a tower when you see a red muzzle flash.

On the radar, red crosses mark patrol tanks, a gold cross marks the guardian and small hexagons show nearby cover. The wedge points along your cannon. The outer ring compresses distance so you can still track enemies across the arena.

Choose **Twin treads** or **Single stick** before starting or retrying. Click or tap the option, press **C** on the keyboard, or press **Y** on a controller (left **B** on Valve Index). The game remembers your choice.

**Single stick** uses **↑ / ↓** to drive forward and reverse and **← / →** to turn. Use the left stick, D-pad or on-screen joystick the same way. Move diagonally to turn while driving. Fire with Space, A, the right trigger or the on-screen Fire button.

**Twin treads** is the default. On a touchscreen, slide the **L** lever on the left and **R** lever on the right independently. **Fire** sits above the right tread.

| Action | Keyboard | Gamepad or VR controllers |
| --- | --- | --- |
| Left tread forward / reverse | W / S | Left stick up / down |
| Right tread forward / reverse | I / K | Right stick up / down |
| Start or fire | Space | Right trigger or A |

Push both sticks forward to drive. Leave one centered for a wide turn or push them in opposite directions to spin in place. The cannon fires straight ahead. Hold fire to shoot as soon as it reloads.

Drive over a **cyan shield** to absorb one hit or a **gold bolt** for nine seconds of rapid fire. The cyan arc shows your shield and the shrinking gold bar tracks rapid fire. The red marks below the radar show the guardian’s remaining armor. Each guardian fires a spread of three or five shells. Defeat it for 1,500 points plus 500 per remaining life.

Launch directly with `--siege` or `--vr --siege`. In VR, face forward and recenter before starting. The sight stays aligned with the tank as you move your head. The gold number to the left of the radar shows the stage and the green digits on the right show your score.

[Read how classic vector tank games influenced the arena and combat.](docs/VectorSiege.md)

## Volt Vixen

![Volt Vixen facing the Tidal guardian](docs/VoltVixen.png)

Press **Space** to launch. Fly with the **arrow keys** or **WASD**. Hold **Z** to shoot left and **X** or **Space** to shoot right. Hold **Z** and **X** together to cover both sides at a slower rate. Gold chevrons warn of drones approaching from behind.

The [five wave enemies](docs/VoltFleet.png) appear above the Start button. Blue darts fly straight. Pink wasps weave and aim single shots. Purple squids fire pairs with a gap down the middle. Orange tanks take five hits and fire three-shot fans. Teal cruisers take 14 hits and fire four shots at once.

| Level | First challenge | Second challenge |
| --- | --- | --- |
| 1 | Line up straight-flying darts. | Dodge return fire after a kill. |
| 2 | Track weaving wasps. | Slip between the guardian’s paired shots. |
| 3 | Dodge squids firing from moving lanes. | Find gaps in expanding rings of bombs. |
| 4 | Take down one armored cruiser. | Target the guardian’s orbiting [escort](docs/VoltEscorts.png). |
| 5 | Dodge the tank’s three-shot fan. | Handle formations of up to three aliens. |
| 6 | Watch for an aimed fan after every two rings. | Destroy the bouncing [reactor fragments](docs/VoltFragments.png). |
| 7 | Clear replacement escorts. | Dodge fire from the fragments. |
| 8 | Hold **Z** to shoot the first wasp arriving from the left. | Fight two escorts orbiting the guardian. |

Level nine sends a pair from the left. From level ten, three waves approach from behind and each district has its own guardian attack pattern.

Each level limits the combined threat from incoming drones, guardians and live bombs. When the sky gets crowded, fewer drones enter and enemies delay their volleys.

Watch for return fire. Every other distant enemy you shoot down before it fires sends a bomb at your last position. Move up or down to dodge it. Close-range kills and pulses are safe from return fire. The [fireballs from destroyed drones](docs/VoltBlast.png) are harmless.

- Start with a single shot in each firing direction. Collect a [glowing hexagon](docs/VoltPowerups.png) for twin shots. Collect another while powered up for a narrow four-shot fan. Green adds spread and gold increases firing speed. The second pickup always adds the missing upgrade. With both active, pickups refresh the matching effect.
- Every eighth on-screen kill drops a pickup. Once you reach eight kills, guardians also drop one at half health. Each upgrade lasts nine seconds. The bars at the top show the remaining time. Kill progress, uncollected pickups and active upgrades carry over between districts.
- Both upgrades together make your jet 40% larger. A bomb strips all active upgrades and spares your life. A direct collision with an alien still costs a life.
- Destroy six drones to light up **C READY**. Press **C** to clear hostile shots and destroy drones. A pulse also deals 18 damage to a guardian or three damage to each surviving fragment.
- Every level starts with a **3–2–1** countdown. After losing a life, you get the same countdown before flying again. Once the guardian or its last fragment explodes, the sky clears and the next countdown begins automatically. Your jet keeps its position and facing.
- The strip across the sky fills as you fly. At the end of each district, aim at the guardian’s central reactor. The fox, manta and horned skull give way to a crab, moth, jellyfish, solar rotor, raptor and spider. From level ten, rotating stations vary their solar arrays and orbit each level.
- Guardian health starts at 66 and rises by 22 per level through level four, then by 6 per level through level ten. The stage display shows current and maximum guardian HP. As the guardian takes damage, parts break off and tumble away harmlessly.
- Each escort takes eight hits. From level seven, the reactor checks for missing escorts after 12 seconds and every eight seconds thereafter. It can launch one replacement at a time.
- The reactor splits into two fragments at level six, three at level eight and four at level ten. Each takes six hits. Destroy them all to finish the district.
- A basic drone earns 150 points, a tank, escort or fragment 350, a cruiser 600 and a guardian 3,000. Clearing a district adds 500 points per remaining life and restores one life, up to three. The districts repeat with tougher enemies.
- **P** pauses or resumes. Press **R** while paused to restart. **Esc** pauses during play. Press it again to return to the arcade. **L** opens the local top ten. Scores include active flight time across all districts. Pauses, crash animations and stage transitions stop the clock. Older scores show a dash for time.

## Puddle Dash

Guide three frogs home through seven kinds of weather. Cross the road, wait on the verge while the railway lights flash red, then ride moving logs and rafts across the river. Hop up between the arrows at an empty lily pad to claim it. Each frog needs a different pad.

![Spring Showers with a passing train and a crocodile in the middle current](docs/PuddleDash.png)

**Watch for yellow eyes and teeth.** One of the logs is a crocodile. You can ride its back, but landing on its head costs a life, even when the jaws are closed.

| Stage | What to watch for |
| --- | --- |
| 1 · Spring Showers | The middle current speeds up and slows down. |
| 2 · Summer Heat | Open-top cars travel in pairs. Wait for the gap after the second car. |
| 3 · Autumn Gusts | Blowing leaves show which way the wind will push a forward or backward hop. |
| 4 · Cold Snap | A second train follows the first through the mist. Wait for green. |
| 5 · Snow Day | Snow piles up on your hat and slows your next hop. Hop again to shake it off. |
| 6 · Frozen Crossing | Sideways hops end in a skid. Leave room to stop on the log. |
| 7 · Thunder Bay | Yellow stripes warn of a lightning strike. Leave that stretch of water before it turns blue. |

The frog changes clothes for each stage. Watch it tap a foot, yawn, shiver, wipe away sweat or flinch when danger gets close.

- Press **Space** to start. Tap an arrow key or **WASD** to hop one space. Hold to keep hopping, or click in the direction you want to go.
- A vehicle hit, a missed log or drifting off the river costs a life. You have three lives. The pads you already filled stay occupied after a miss.
- Earn 25 points for each new row on the way to a pad, 500 for arriving and up to 500 more for speed. Fill all three pads for another 1,000 points. The weather cycles after stage 7. Traffic spacing keeps changing and speeds increase through stage 10.
- **P** pauses or resumes. Press **R** while paused to restart. **M** toggles effects, **L** shows scores and **Esc** pauses during play. Press it again to return to the arcade.

## Acorn Ascent

Rescue the chick at the red flag across eight woodland stages. The route changes from the branching ladders of Pine Switchbacks to the spring jumps of Mushroom Falls and the broken platforms of Canopy Crown. You start with three lives and get a short spell of protection after each hit.

![A rabbit jumping above a rolling acorn](docs/AcornAscent.png)

- Press **Space** to start and jump. Use **← / →** to run and **↑ / ↓** to climb. **WASD** also works.
- Jump across gaps marked with gold stripes. On a red mushroom, press **Space** or **↑** to bounce to the branch above.
- Watch the squirrel lift an acorn and swing its paw. The acorn arcs down to the top branch before it rolls. Brown acorns fall through gaps and can land on you. From stage 2, faster golden acorns hop across the gaps.
- Earn 75 points for jumping over an acorn, 100 for reaching a new platform and 200 for each themed collectible. Look for carrots, peaches, blueberries, stars, amber, snowflakes, flowers and apples across the eight stages. A rescue earns 500 points plus a speed bonus that starts at 1,000 and drops by 20 each second.
- Look for gold-ringed power-ups on higher branches, sometimes beyond the next ladder. Each lasts six seconds. A bouncing star counts down the final three. The umbrella swings toward incoming acorns and bounces them away. A cookie speeds up running and climbing. A balloon protects you from acorns but makes you jump automatically each time you land. Steer in the air and hold **↑** or **↓** as you land at a ladder to climb.
- Jump over red pipes to avoid a trip back to the start. You keep your points and lives. Fast red beetles cost a life even during a power-up. Watch your ears when passing under acorns!
- Each rescue starts a new stage. After stage 8 the layouts repeat. Acorns get faster and the time between throws gets shorter up to stage 11.
- **P** pauses or resumes. **R** restarts a paused run, **M** toggles effects and **Esc** pauses during play. Press it again to return to the arcade.

![Mushrooms and broken branches in Firefly Hollow](docs/FireflyHollow.png)

## Arcade high scores

Nova Patrol, Acorn Ascent, Puddle Dash, Volt Vixen, Prism Break, Comet Quarry, Ember Ferry, Vector Siege, Marble Drift, Flux Fence and Orchard Coil each keep a local top ten. Pinball keeps a separate table for each playfield. Press **L** to open the table, or click **Best** where available. Opening it during play pauses the run. Press **Esc** to close the table, then **P** to resume.

At game over, a qualifying score brings up the last initials you saved in any arcade game. Press **Return** to reuse them or type three letters to replace them. To edit one letter, use **← / →** to select it and **↑ / ↓** to cycle through A–Z. You can also click the arrows. Press **Return** to save or **Esc** to skip without changing the default. Saving or skipping returns you to the result screen. The table highlights your saved entry. Earlier scores win ties.

High-score tables show game time in minutes and seconds. Action games count active play across all stages and lives, excluding pauses, countdowns and life-loss animations. Older scores without a recorded time show a dash and keep their rank.

The browser stores scores, settings and initials in `localStorage` under keys starting with `tinyarcade:`. Desktop builds keep `initials.txt` alongside the score files. The arcade also remembers each game's sound effects setting and Reef Sweep difficulty.

Desktop saves are in the following folders.

| Platform | Save folder |
| --- | --- |
| Windows | `%USERPROFILE%\AppData\Local\tinyarcade` |
| macOS | `~/Library/Application Support/tinyarcade` |
| Linux | `~/.local/share/tinyarcade` |

![Three-letter arcade initials entry](docs/Initials.png)

The tables start empty. Tiny Arcade stores confirmed entries in `nova-scores.txt`, `acorn-scores.txt`, `puddle-scores.txt`, `volt-scores.txt`, `siege-scores.txt`, `marble-scores.txt`, `flux-scores.txt`, `prism-scores.txt`, `quarry-scores.txt`, `ferry-scores.txt` and `coil-scores.txt` in the same folder as the Solitaire saves. Nova Patrol keeps its existing personal best separately.

## Nova Patrol

Defend the pink line with three ships. The robots sweep across the sky, drop at each turn and speed up as their numbers dwindle. Keep moving to dodge aimed shots. Both sides can chip away at the four blue barricades. Clear the fleet to rebuild them and start a faster wave.

![Nova Patrol in play with a gold triple-shot pickup](docs/NovaPatrol.png)

- Press **Space** to launch. Steer with **← / →** or **A / D** and hold **Space** to fire. With a mouse, click **Launch**, then hold the left button and drag to steer and fire.
- Each run starts with a random sky and colour palette. Both change when the next wave arrives. Press **B** to cycle through [all ten skies](docs/NovaWaves.jpg) while keeping your colours.
- Catch a gold diamond for six seconds of triple fire and 150 points. The robots are worth 25, 50, 75 and 100 points from bottom to top. Clearing a wave adds 500 times the wave number.
- **M** toggles effects. **P** pauses or resumes. Press **R** while paused to restart. **Esc** pauses during play. Press it again to return to the launcher. Switching to another app pauses the run too.

A run ends when the fleet reaches the line or you lose your last ship. Press **Space** to play again. Tiny Arcade saves your personal best locally in `nova-best.txt` beside the Solitaire saves.

## Tiny Arcade Solitaire

Play Klondike with configurable rules and animated decks. Click the four squares at the top left of the table or press **F1** on desktop to return to the arcade. Your deal and clock stay paused while you play another game.

![Tiny Arcade Solitaire opening deal](docs/TinyArcade.png)

### Card Designs

Click **Card Designs** at the bottom left of the table, press **D**, or open the **Card Designs** tab in Settings. Choose a pair of cards and press **Apply changes**. Switching decks keeps your cards, clock, score and undo history. If you also change the game rules, the button tells you that applying them starts a new deal.

![The twelve illustrated card designs](docs/Modes.png)

The selected card back animates in the gallery. On the table, watch the stock at the top left. Night is the default.

![Winter snowfall, rippling waves in Boats and twinkling Xmas lights](docs/Card-backs.gif)

- **Winter** has falling snow at two depths. **Xmas** has tree lights that twinkle at different rates.
- **Boats**, **Night**, **Evening** and **Holiday** have ripples shaped to the sea, lake, river and beach.
- In **Easter**, the rabbit blinks. In **Summer**, a bee hovers above the sunflowers.
- **Morning** has birds in flight. In **Day**, a hot-air balloon drifts over the hills.
- In **Cars**, a reflection crosses the side window. In **Planes**, the clouds drift and the wing light flashes.

The same setting controls the faint stars and drifting lights over the forest. Click **Animation on** to switch the effects off, or **Animation off** to turn them back on. The setting leaves dealing and flipping intact. Motion pauses while another window has focus.

### Game settings

Click the sliders between sound and help, or press **S**. The clock pauses while you choose the rules. **Apply & start new deal** replaces the current game. **Cancel** or **Esc** keeps it. **Reset defaults** selects the original rules for review.

| Setting | Choices | Default |
| --- | --- | --- |
| Cards per draw | Turn over one or three cards, or all remaining cards if fewer are left. | One |
| Stock passes | One pass, three passes, or unlimited. The first pass counts, so three passes allow two recycles. | Unlimited |
| Empty columns | Start with a king or allow any card, including the first card of a run. | Kings only |
| Foundation moves | Allow cards to return to columns or lock them in their foundations. Undo still works. | Allowed |

![Game settings](docs/Settings.png)

### Play

Build each foundation from ace to king in the suit shown. In the seven columns, build downward in alternating colors. Drag any face-up card with the run beneath it, or click the card and then its destination.

- Double-click or right-click an exposed card to send it to its foundation.
- Click the stock to draw. Only the top waste card is playable. Click the empty stock to recycle the waste if another pass is available.
- Every new shuffle is played through before it is offered. You can still reach a dead end. Undo or restart to try a different route.
- Hints mark the source in gold and the destination in mint. When drawing is suggested, the stock lights up.
- Finish becomes available when the stock and waste are empty and all remaining cards are face up. Music fades out while the cards move automatically and returns at your chosen volume when the last card lands or you cancel. Card sounds still follow your effects setting.

| Key | Action |
| --- | --- |
| Space | Draw or recycle |
| Z / Y | Undo / redo |
| H | Hint |
| F | Finish |
| R / N | Restart / new deal |
| M | Toggle effects |
| D | Card Designs |
| S | Game settings |
| L | High scores |
| ? | Show rules |
| Esc | Pause or resume the deal, or dismiss an open dialog |
| Return | Confirm a dialog |

The clock starts on your first move and pauses while a dialog is open or the window loses focus.

On normal exit, the game saves the rules, deal, moves, elapsed seconds, deck, animation and effects settings. Desktop builds store the deal in `last-game.txt` in the [save folder](#arcade-high-scores). The web version uses browser storage. Reopening a completed game starts a fresh deal with the same rules and appearance. Older saves use Night with animation enabled.

### High scores

Click the trophy beside the score or press **L** to see your ten best wins for **Draw One** and **Draw Three**. The other rule settings share those tables. After a win, the results highlight your qualifying entry. Choose **All scores** to compare both draw modes. **Back** or **Esc** returns to the win screen or your paused deal.

Each revealed card adds 5 points and each card in a foundation is worth 10. A win earns 625 points plus 1 point for every full second left on a ten-minute target. For example, a win in 4 minutes earns 985 points. Higher scores rank first, followed by fewer moves and then faster times.

Tiny Arcade saves qualifying wins locally in `high-scores.txt` beside the saved game. The table starts empty.

![Example high scores with the latest win highlighted](docs/Scores.png)

## Development

After [building the arcade](#build-and-run), use these commands to run tests, launch individual games or generate screenshots.

```sh
cargo test --locked
cargo test --locked check_full_soundtrack -- --ignored
cargo test --locked only_card_backs_shimmer -- --ignored
cargo clippy --locked --all-targets -- -D warnings
cargo run --release --locked -- --solitaire
cargo run --release --locked -- --shooter
cargo run --release --locked -- --climb
cargo run --release --locked -- --crossing
cargo run --release --locked -- --siege
cargo run --release --locked -- --volt
cargo run --release --locked -- --golf
cargo run --release --locked -- --vr --golf
cargo run --release --locked -- --flux
cargo run --release --locked -- --reef
cargo run --release --locked -- --rally
cargo run --release --locked -- --preview target/courses.png courses 10
cargo run --release --locked -- --preview target/rally.png solo 1 2.6
cargo run --release --locked -- --preview target/breakfast.png tabletop 2 4.2
cargo run --release --locked -- --preview target/golf.png golf 1 1 0.4
cargo run --release --locked -- --preview target/top.png golf 2 4 top
cargo run --release --locked -- --preview target/course.png --vr golf 4 1
cargo run --release --locked -- --preview target/reef.png reef 1
cargo run --release --locked -- --prism
cargo run --release --locked -- --quarry
cargo run --release --locked -- --ferry
cargo run --release --locked -- --coil
cargo run --release --locked -- --preview target/quarry.png quarry 1 5.5
cargo run --release --locked -- --preview target/ferry.png ferry 1 3.53
cargo run --release --locked -- --preview target/coil.png coil 1 2.82
cargo run --release --locked -- --preview target/siege.png siege 1 1.15
cargo run --release --locked -- --preview target/prism.png breakout 8 3.5
cargo run --release --locked -- --preview target/volt.png volt 2 29.25
cargo run --release --locked -- --preview target/puddle.png crossing
cargo run --release --locked -- --preview target/ascent.png ascent 7
cargo run --release --locked -- --preview target/battle.png battle 5 3.35
cargo run --release --locked -- --preview target/launcher.png launcher
cargo run --release --locked -- --preview target/about.png about
cargo run --release --locked -- --preview target/boats.png boats
```

The [Tiny Arcade skill](skills/tinyarcade/SKILL.md) covers controls, menus, animation, life loss, scoring, sound and integration for new and existing games. Invoke it in Codex with `$tinyarcade`.

- `src/main.rs` manages the window, input and game switching. `src/launcher.rs` draws the game chooser.
- `src/cabinets/` contains Vector Siege, Marble Drift, Volt Vixen, Comet Quarry, Ember Ferry and Orchard Coil. They share stage controls, the music picker, scoring and life-loss timing.
- `src/neon.rs` and `src/neon.wgsl` animate the backgrounds for Nova Patrol and Prism Break.
- `src/golf/` contains course layouts, shot simulation and the geometry shared by desktop and VR. `src/vr/golf.rs` renders the course for each eye.
- `src/reef/` contains Reef Sweep board generation, clue logic, controls and underwater artwork.
- `src/racing/` contains Pocket Rally courses, handling, rivals, split-screen views and garage controls.
- `src/prism/` contains Prism Break physics, court layouts, paddle controls and graphics.
- `src/music/` contains the soundtrack cues, streaming Vorbis decoder and playback controls.
- `src/crossing/` contains Puddle Dash movement, traffic, river currents and animated models. It shares the stage controls and score display in `src/stage_ui.rs` with Acorn Ascent.
- `src/climb/` contains Acorn Ascent movement, collisions, stage layouts, character models and interface.
- `src/leaderboard.rs` handles the shared initials editor and top-ten tables.
- `src/shooter/` contains the Nova Patrol simulation, controls, robot and ship models, and interface.
- `src/solitaire/` contains the Klondike rules, save replay, high scores, card art, animated themes and interface.
- `src/render.rs`, `src/model.rs`, `src/canvas.rs`, `src/audio.rs` and `src/storage.rs` provide shared rendering, geometry, typography, sound and local saves. Font licences are in `assets/`.

The preview command renders an isolated scene without updating saved games. For `flux`, `marble`, `siege`, `volt`, `quarry`, `ferry` and `coil`, pass a stage number and optionally elapsed seconds. Omit seconds to see the start panel. For `battle`, `patrol`, `prism` and `breakout`, add a wave or court number and elapsed seconds (up to 30) to preview the animated scenery. Previews keep a fixed order so you can reproduce a screenshot. Levels 1–10 use the original colours, followed by ten each in Sunset, Lagoon, Electric Violet and Citrus. Try `battle 5 3.35` for the black hole or `breakout 8 3.5` for the mirrorball.

Use `launcher` for the arcade, `patrol` for the Nova Patrol title screen or `battle` for a wave in progress. Use `initials` or `patrol-scores` for a sample score entry and table, and `climb` or `ascent` with an optional stage number from 1 to 8 for Acorn Ascent. Add elapsed seconds after the stage to capture a throw, as in `ascent 1 1.12`. Use `puddle` for the Puddle Dash start screen or `crossing` with an optional stage and elapsed seconds. Try `crossing 5 4.5` for snow or `crossing 7 4.75` for lightning. Try `volt 2 29.25` for the Tidal guardian. Use `prism` for a ready serve or `breakout` for a rally in progress. Try `shield 1 0.50` to see the wide paddle and a threatened force field, then `shield 1 0.86` to see it break. With no scene name it shows the opening Solitaire deal. Solitaire previews also accept a card design and actions such as `boats draw draw hint`, `modes`, `settings`, `scores` or `help`.
