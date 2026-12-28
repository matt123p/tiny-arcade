# Tiny Arcade changelog

## v1.1.0

Tiny Arcade grows from 10 to 16 games with Pocket Rally, Mini-Golf, Pinball, Vector Siege, Marble Drift and Flux Fence. [Play in your browser](https://matt123p.github.io/tiny-arcade/) or choose a desktop download for offline play.

Leave the launcher idle for 30 seconds to see all 16 games in turn. The demos leave your scores and saves untouched.

### Choose your download

| Platform | File in Assets | Getting started |
| --- | --- | --- |
| Windows on Intel or AMD | `tinyarcade-1.1.0-windows-x64-setup.exe` | Run Setup, then open Tiny Arcade from Start. |
| Windows on Arm | `tinyarcade-1.1.0-windows-arm64-setup.exe` | Use this installer on Arm-based PCs. |
| Ubuntu or Debian on Intel or AMD | `tinyarcade_1.1.0_amd64.deb` | Run `sudo apt install ./tinyarcade_1.1.0_amd64.deb` in the download directory. |
| Ubuntu or Debian on Arm | `tinyarcade_1.1.0_arm64.deb` | Run `sudo apt install ./tinyarcade_1.1.0_arm64.deb` in the download directory. |
| Mac with Apple silicon | `tinyarcade-1.1.0-mac-arm64.zip` | Unzip and move Tiny Arcade to Applications. |

Windows may show a publisher warning for the unsigned installer. Linux packages require glibc 2.39 or newer. The Mac ZIP is signed locally and may be blocked by macOS. On an Intel Mac, use the browser version.

### Touch controls and game menus

- **Pause** no longer exits a game. The touch button appears only when you can pause. Choose **Resume** to keep playing or **Quit Game** to return to the launcher.
- Pause and result screens show your high scores, fastest clears, golf scorecard or race standings. **Resume** or **Retry** is on the left and **Quit Game** is on the right. In Pinball, **Retry** keeps you on the same table.
- Use the four gold squares at the top left to return to the launcher and keep your game. Pocket Rally now lets you leave a race and resume it later.
- Saving initials highlights your score on the result screen. In Reef Sweep, choose **View board** to inspect the finished puzzle.
- Comet Quarry and Ember Ferry put one turn button on each side of the screen. **Boost** and **Fire** sit beside the right turn button.
- In Prism Break, the slider now takes half the thumb travel to move the paddle across the court. Tap **Serve** to launch. Touches inside the court leave the paddle and ball alone.

### Android

- Play all 16 games offline on Android phones and tablets. Rotate between portrait and landscape, and use Android Back to pause or return to a menu.

### Seated VR

- Play all 16 games with an OpenXR headset on Windows or Linux. For Linux VR, use the Debian package. The Snap and Mac builds support desktop play only.
- Pinball hardware now renders in 3D beyond the deck edges, keeping raised parts visible from a low seat.
- Lean to see the skyline shift behind Volt Vixen. The other floating playfields now have subtle depth between scenery, moving pieces and effects.

### Pinball

- Tap a table to play. On touchscreens, each flipper has a button on its own side. Hold **Launch** above the right flipper and release to shoot.
- Choose from ten animated tables. Trigger three-ball multiball on Sunset Speedway or use the third flipper on Pearl Diver. Each table keeps its own local top ten.
- In VR, lean over the inclined cabinet and look up at the illustrated backglass for your score. With headphones, you can hear the ball strike bumpers on either side of the table.

### Pocket Rally

- Fixed a crash that could happen when quitting a paused race on a touchscreen.
- The countdown and **GO!** now appear in the race clock so you can see your car on the starting grid.
- Race six toy cars over three laps with up to four local players. Two drivers can share a keyboard. Add controllers for three or four players in split screen.
- All ten circuits now look like places cleared for a toy race. Follow hand-drawn arrows and sticky notes past the [breakfast plates](docs/RallyBreakfast.png), across the snooker felt and around the bedroom rug.
- Jump from ramps made of rulers, planks and folded packaging. A wooden boardwalk now carries the cars over the surf between the two jumps on Beach Break.
- Follow raised rails around each VR circuit. The tabletop now includes solid scenery, open cups with handles, glossy spills and textured dunes.
- Race on a [scale model in VR](docs/VRRally.png). Move around the table or use the right motion-controller stick to change sides and distance from your seat. The monitor still shows each driver's chase view.
- Each driver sees a chequered **FINAL LAP** banner for 2.5 seconds at the start of lap three.
- Bedroom Floor has five jumps per lap. Leap between storybooks and clear a toy train, building bricks and pencils.
- Jump a fallen fork on Dinner Dash, a loose seat belt on Backseat Rally, a tidal inlet and spade on Beach Break, and a chocolate bar on Candy Curl. The course picker shows the ramp count.
- Tabletop objects now use a 30 mm Roadster as their scale reference. On Desktop Dash a 175 mm pencil is nearly six cars long.

### Flux Fence

- Claim 75% of the grid in [Flux Fence](README.md#flux-fence). Dodge sparks along the rim and keep the plasma core away from your unfinished line.
- The first field starts with one slower spark and a slower core. Both accelerate during play, and later stages add more sparks.
- Hold the gold **Draw** button, **Space**, **A** or **RT** while moving off the rim. Keep holding for double points or release to finish a cut faster. Enclose stars for bonus points.

### Marble Drift

- Choose any of six starting levels and race through 36 courses. Later levels feature faster sentries, longer routes and icy bridges.
- Explore six landscapes from Dawn Peaks to Lava Rift. In VR, the course floats in front of you with solid bridges, marbles and clocks.
- A short tap rolls the marble farther. Brake before reaching the pale blue tiles. The brakes have no effect on ice.
- Collect clocks to carry up to ten spare seconds into the next level.
- Play with a keyboard, gamepad or touch joystick. [Marble Drift](README.md#marble-drift) has a local top ten and a score table on the VR wall.

### Controller fixes

- Fixed a desktop gamepad bug that reversed button presses and releases. In Pinball, each flipper now drops when you release its button.
- In Pocket Rally, steer with the left stick without accidentally accelerating or braking on diagonals. Use RT or RB for gas and LT or LB to brake. You can also pick up a controller after starting a solo race with the keyboard.

### Vector Siege

- With **Twin treads** on a touchscreen, control each tread on its own side of the screen. **Fire** sits above the right tread.
- Drive a wireframe tank with twin treads or a single stick. In VR, lean into the circular sight to line up a shot.
- Flank the patrol in a 144-meter arena with more cover and supplies. The radar marks nearby towers and keeps distant enemies in view.
- Watch the patrol and guardian assemble line by line. A destroyed tank bursts into spinning pieces of its own wireframe. Lose a life and the gunsight breaks apart, then reforms for your next tank.

### Mini-Golf

- Pull and release replaces the on-screen joystick. Drag back anywhere on the green and lift your finger to putt. Pull farther for more power.
- On the first tee, an animated hand pulls back from your ball, opposite the dotted aiming line. The hint follows the ball in both camera views and returns after 30 seconds of inactivity while the ball is ready.
- Finish nine holes with 45 balls in 4 minutes 30 seconds. A putt in motion can still finish when the clock reaches zero.
- Scenery now hides the ball in both desktop and VR views. The side camera flies around obstacles and heads for the exit halfway through a covered passage. Watch the ball drop into a recessed cup. In VR, a quick fade takes you to the ball once it stops.
- The side camera ignores passing animals. Warp rings pull the ball below a sliding door, then the camera flies to the exit to catch the launch.
- A gold band follows the ball along the curved tunnel. Aim dots climb the jump ramp and a separate VR power bar shows shot strength beside the putter.
- Pick any of ten themed nine-hole courses from the new Mini-Golf cabinet. The scorecard shows par and strokes for each hole, and your best round on each course stays on your device.
- Time a putt through spinning windmill sails, dodge penguins or slip a shot under a hopping rabbit. Take a shortcut through a cottage or a curved tunnel, jump a moat or build enough speed to complete a loop-the-loop. Tapered barriers guide off-centre shots onto the track. Lose too much speed near the top and the ball falls off.
- Play uphill and downhill on all 90 holes. Arrows point uphill and the overhead view shows the elevation profile. Deep sand slows shots that skirt the main obstacle. The ball now leaves a narrow groove in the rippled sand as it rolls.
- Bank off curved stone borders, read the slope of raised greens and pick a route around rock gardens. Cross waterfall streams on twin bridges, time a gate or jump the water.
- Play one hole at a time in 3D. Press V or select Top view to switch between the flying side camera and an overhead view. In seated VR on Windows and Linux, explore all nine holes together, teleport to scout a shot and return to your ball with one button.

See the [Mini-Golf guide](README.md#mini-golf) for controls, screenshots and course tips.

## v1.0.0

[Play in your browser](https://matt123p.github.io/tiny-arcade/) or download the desktop app below to play offline. Tiny Arcade’s first release brings together eight arcade games, a minesweeping puzzle and Klondike Solitaire. All ten games and their soundtracks are included in every desktop download.

### Choose your download

| Platform | File in Assets | Getting started |
| --- | --- | --- |
| Windows on Intel or AMD | `tinyarcade-1.0.0-windows-x64-setup.exe` | Run Setup, then open Tiny Arcade from Start. |
| Windows on Arm | `tinyarcade-1.0.0-windows-arm64-setup.exe` | Use this installer on Arm-based PCs. |
| Ubuntu or Debian on Intel or AMD | `tinyarcade_1.0.0_amd64.deb` | In the download directory, run `sudo apt install ./tinyarcade_1.0.0_amd64.deb`. |
| Ubuntu or Debian on Arm | `tinyarcade_1.0.0_arm64.deb` | Run `sudo apt install ./tinyarcade_1.0.0_arm64.deb`. |
| Mac with Apple silicon | `tinyarcade-1.0.0-mac-arm64.zip` | Unzip and move Tiny Arcade to Applications. |

Windows Setup installs for the current user without administrator access. The installers are unsigned, so Windows may show a publisher warning. Linux packages target Ubuntu 24.04 and require glibc 2.39 or newer. The Mac ZIP is signed locally but is not notarized, so macOS may block it. On an Intel Mac, use the browser version.

### Pick your first game

- **Nova Patrol** and **Volt Vixen** put you on defence. Hold off waves of robots or fire in both directions above a neon city.
- **Comet Quarry** and **Ember Ferry** reward careful flying. Shatter asteroids to collect gems or steer through narrow caverns.
- **Prism Break** and **Orchard Coil** test your next move. Bank shots into bricks or gather fruit while avoiding your growing tail.
- **Puddle Dash** and **Acorn Ascent** are all about timing. Dodge trains and ride logs, or climb past rolling acorns across eight landscapes.
- **Reef Sweep** offers three minefield sizes. Follow the numbered clues to flag hidden mines.
- **Klondike Solitaire** has Draw One and Draw Three modes, separate best-win tables and animated card backs. Switch games mid-deal and return to the same cards.

### Controls and local saves

Click a cabinet, use the arrow keys and **Enter**, or select a game with the D-pad and **A**. The browser also has touch controls. Leave the launcher idle for 30 seconds to watch demos without affecting your scores or saves.

Press **Esc** to pause or the four gold squares to return to the launcher. Each arcade game keeps a local top ten. Scores, settings and saved games stay on your device. Browser and desktop saves are separate. [Read the privacy policy](https://matt123p.github.io/tiny-arcade/privacy.html).

### Optional seated VR on Windows and Linux

Play at a lakeside desk, in a summer garden or among the stars. Start your headset and OpenXR runtime, then choose **Enter VR** on the launcher. You need a Vulkan-capable GPU. Windows includes the OpenXR loader. On Linux, install `libopenxr-loader1` if needed.

Use either motion controller to select a game. Press **F8** to recenter, or choose **Exit VR** to continue on the desktop. [See controls, game guides and VR setup](https://github.com/matt123p/tiny-arcade/blob/v1.0.0/README.md).
