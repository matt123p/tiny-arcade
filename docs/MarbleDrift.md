# Marble Drift design notes

## Arcade research

Atari’s [operator manual, gameplay section](https://r.mprd.se/MAME/manuals/arcade/marble.pdf#page=31) describes trackball steering, two players bumping each other, alternate routes and automatic recovery after a fall. Recovery eats into a countdown. The [Museum of the Game cabinet entry](https://www.arcade-museum.com/Videogame/marble-madness) also describes ice, funnels, catapults and occasional bonus time.

The [six race descriptions](https://wiki-origin.giantbomb.com/wiki/Games/Marble_Madness) show how a practice run gives way to airborne sections, moving obstacles and an uphill course. The [arcade screenshot gallery](https://www.mobygames.com/game/466/marble-madness/screenshots/arcade/661858/) includes a narrow passage where judging the edge is part of the challenge. For moving examples, see [World of Longplays’ arcade run](https://www.youtube.com/watch?v=XzlA1JTPMto) and [Video Games 101’s NES run](https://www.youtube.com/watch?v=62-1ewqQiIg).

Two reviews cover the NES conversion. [Classic Games](https://classic-games.net/nes/marble-madness/) discusses momentum, the difference between digital controls and a trackball, and how unused time helps on later courses. [HonestGamers](https://www.honestgamers.com/2307/nes/marble-madness/review.html) describes completing the game with the directional pad alone. That made digital steering a useful starting point for Tiny Arcade.

## Design decisions

Marble Drift is a single-player race. Directional input applies acceleration at 120 simulation steps per second. Steering diagonally follows the tile axes. Slopes pull along the lane, ice reduces traction and braking increases drag. The camera follows the marble while a strip of arrows shows turns beyond the screen.

The 36 layouts, timing and scoring are original. The player can take a shorter inside line at the first bend on Twin Falls and Skyhook. A collision with a sentry pushes the marble away, so the same hit can cost a little speed or send it over an edge. Visible clocks let players decide whether a detour is worth three seconds.

## Starting levels

![Marble Drift level selector with level 6 selected](MarbleLevels.png)

| Level | Courses | First and last course | Seconds added per course | What to watch for |
| --- | --- | --- | --- | --- |
| 1 · Dawn Peaks | 1–6 | Daybreak to Afterglow | 26, 16, 16, 18, 19, 23 | Learn to brake and spot shortcuts. |
| 2 · Jade Forest | 7–12 | Ridgeway to High Tide | 25, 22, 25, 23, 23, 24 | Line up before consecutive bridges. |
| 3 · Polar Lights | 13–18 | Snowline to Whiteout | 31, 24, 24, 24, 24, 26 | Brake before sliding onto a single tile of ice. |
| 4 · Storm Spires | 19–24 | Updraft to Skywire | 35, 31, 30, 32, 30, 33 | Check the route strip for uphill turns between patrols. |
| 5 · Moon Orbit | 25–30 | Moonrise to Black Ice | 37, 32, 32, 34, 35, 35 | Time your approach to fast sentries on ice. |
| 6 · Lava Rift | 31–36 | Solar Flare to Zenith | 39, 34, 35, 37, 40, 41 | Alternate short steering taps and braking on long chains of bridges. |

## Seated VR

![The suspended track and sentries above Lava Rift](VRMarbleDrift.png)

Launch with `--vr --marble` and press **F8** to recenter. Point at a level and squeeze the right trigger, then press **A** to start. Roll with the left thumbstick and hold **A** to brake. The track moves beneath the marble while the viewpoint follows your head. Lean to see the sides of the tiles and the gaps between bridges. The route and controls float above the course. The desktop mirror keeps its regular layout.

## First level

| Course | Time added | Challenge |
| --- | ---: | --- |
| Daybreak | 26 s | Wide bends and two optional clocks |
| Twin Falls | 16 s | Inside line, moving sentry and narrow bridge |
| Glacier | 16 s | Ice leading into a turn and a clock on the bridge |
| Switchback | 18 s | Uphill crossing between patrols |
| Skyhook | 19 s | Two bridges and two ice sections |
| Afterglow | 23 s | Seven stretches with three sentries |

See the [player guide](../README.md#marble-drift) for controls and scoring.
