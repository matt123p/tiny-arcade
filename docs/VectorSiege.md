# Vector Siege

[Controls and screenshots](../README.md#vector-siege)

The best reason to leave the starting position is to get a better shot. Try taking the lead tank head-on, then turn right for the shield on the flank. Watch the radar as you reverse behind a tower. Can you get the tower between you and one gun while keeping the other tank in your sights?

## What reviewers enjoyed

**Setting up a hit.** In [Obsolete Gamer’s review of the original arcade Battlezone](https://obsoletegamer.com/battlezone/), Matt McKee remembers how the periscope and twin sticks made him feel like a gunner. He describes steering around obstacles, using them as shields, lining up a shot and seeing the target burst into green segments. The payoff starts with the manoeuvre.

**Knowing what’s coming from behind.** [Howard H. Wen’s 1988 review of the Atari computer version of Battlezone](https://www.atarimagazines.com/analog/issue66/battlezone.php) praises the way different sounds identify approaching threats. He also points out how hard it can be to pick out a wireframe enemy through a transparent obstacle. A tower can save your life and still spoil a shot if you can’t tell which side the tank is on.

**Tanks that demand different tactics.** [CRASH’s retrospective on 3D Tank Duel](https://crashonline.org.uk/17/crshback.htm) describes opponents with different characteristics that call for different strategies. Its reviewers liked the distinctive coloured vectors but sometimes lost enemies in the scenery.

**A tank with weight.** [TouchArcade’s Vector Tanks review](https://toucharcade.com/2009/02/16/a-look-at-retro-3d-shooter-vector-tanks/) highlights the warm glow, the sway of the vehicle and the jolt from a nearby blast. [Pocket Gamer’s reviewer](https://www.pocketgamer.com/vector-tanks/review/) had a different experience with the touch controls. Lifting a thumb to fire repeatedly interrupted the chase. Being able to steer and shoot together matters.

**Making decisions on the move.** In [Vector Tanks Extreme](https://toucharcade.com/2010/03/01/a-closer-look-at-vector-tanks-extreme/), TouchArcade enjoyed the pressure of checking the map, dodging incoming fire and ducking behind cover while attacking.

## How the arena changed

The battlefield grew from 84 to 144 metres across. The lead tank starts 20 metres ahead so the first shot still comes quickly. The other pairs circle at successively longer ranges. Eight new towers and two extra pickups give the outer lanes a purpose. Nearby towers appear on the radar at the same scale as incoming shells. More distant contacts share the outer ring.

The tracks settle first, then the turret and guns. A tank can neither fire nor take damage until the last pieces arrive. On destruction, each edge spins away from its own midpoint. The last patrol wreck gets a 0.4-second head start on the guardian’s arrival. The victory message waits half a second so the player can see the final hit.

## What to check in play

- Compare a stationary run with a run along the flanks. If staying put wins just as reliably, the next thing to test is how enemies approach from the sides.
- Listen for an off-screen shot while watching the target in front. Can you tell which way to turn before checking the radar? Distinct patrol and guardian firing sounds would be worth trying here.
- To compare the animation timings, use the [preview command](../README.md#development) with `siege 1 0.4` for the opening patrol, `siege 1 1.15` for the first kill, `siege 1 6.67` for the guardian coming together and `siege 1 8.8` for its destruction.
