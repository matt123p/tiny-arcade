# Marble Drift design notes

## Arcade research

Atari’s [operator manual, gameplay section](https://r.mprd.se/MAME/manuals/arcade/marble.pdf#page=31) describes trackball steering, two players bumping each other, alternate routes and automatic recovery after a fall. Recovery eats into a countdown. The [Museum of the Game cabinet entry](https://www.arcade-museum.com/Videogame/marble-madness) also describes ice, funnels, catapults and occasional bonus time.

The [six race descriptions](https://wiki-origin.giantbomb.com/wiki/Games/Marble_Madness) show how a practice run gives way to airborne sections, moving obstacles and an uphill course. The [arcade screenshot gallery](https://www.mobygames.com/game/466/marble-madness/screenshots/arcade/661858/) includes a narrow passage where judging the edge is part of the challenge. For moving examples, see [World of Longplays’ arcade run](https://www.youtube.com/watch?v=XzlA1JTPMto) and [Video Games 101’s NES run](https://www.youtube.com/watch?v=62-1ewqQiIg).

Two reviews cover the NES conversion. [Classic Games](https://classic-games.net/nes/marble-madness/) discusses momentum, the difference between digital controls and a trackball, and how unused time helps on later courses. [HonestGamers](https://www.honestgamers.com/2307/nes/marble-madness/review.html) describes completing the game with the directional pad alone. That made digital steering a useful starting point for Tiny Arcade.

## Design decisions

Marble Drift is a single-player race. Directional input applies acceleration at 120 simulation steps per second. Steering diagonally follows the tile axes. Slopes pull along the lane, ice reduces traction and braking increases drag. The camera follows the marble while a strip of arrows shows turns beyond the screen.

The six layouts, timing and scoring are original. The player can take a shorter inside line at the first bend on Twin Falls and Skyhook. A collision with a sentry pushes the marble away, so the same hit can cost a little speed or send it over an edge. Visible clocks let players decide whether a detour is worth three seconds.

| Course | Time added | Challenge |
| --- | ---: | --- |
| Daybreak | 26 s | Wide bends and two optional clocks |
| Twin Falls | 13 s | Inside line, moving sentry and narrow bridge |
| Glacier | 13 s | Ice leading into a turn and a clock on the bridge |
| Switchback | 15 s | Uphill crossing between patrols |
| Skyhook | 16 s | Two bridges and two ice sections |
| Afterglow | 17 s | Seven stretches with three sentries |

See the [player guide](../README.md#marble-drift) for controls and scoring.
