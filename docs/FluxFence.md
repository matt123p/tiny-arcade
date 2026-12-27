# Flux Fence timing notes

A full-height cut used to take 1.7 seconds at speed. In that time the core could travel only about a quarter of the field height. Now the same cut takes 3.5 seconds, enough for the core to sweep across the field and turn back. Look for an opening or make a shorter cut.

![A double-point cut in progress in Flux Fence](FluxFence.png)

## Measuring Qix

The reference is [KAGE-008’s US arcade recording for World of Longplays](https://longplays.org/infusions/longplays/longplays.php?cat_id=1137&longplay_id=12413), also available [on YouTube](https://www.youtube.com/watch?v=R8t1DpLFThQ). Times below refer to the downloadable recording. Its 480 × 480 frames show a stationary playfield from about (17, 63) to (465, 463). That gives **448 × 400 pixels**, a width-to-height ratio of **1.12** and roughly **78% of the frame area**.

These are estimates from visible edges and motion in the recording. They describe the first round and the on-screen tutorial. Pixel sizes depend on the video scaling, and a visible outline does not establish a collision boundary.

| Element | Approximate size in the recording | Motion and timing |
| --- | --- | --- |
| Rider on the rim | 12–14 px diamond, about 3% of the field width | At [1:57](https://www.youtube.com/watch?v=R8t1DpLFThQ&t=117s), moves left about 72 px in half a second. Roughly 145–150 px/s. |
| Slow cut | Thin red line, about 2 px | At [1:54–1:55](https://www.youtube.com/watch?v=R8t1DpLFThQ&t=114s), moves from x ≈ 341 to 425. About 84 px/s horizontally and 75 px/s vertically, or 5.3 s for a full crossing. |
| Fast cut | Thin teal line, about 2 px | At [1:58–1:59](https://www.youtube.com/watch?v=R8t1DpLFThQ&t=118s), rises from y ≈ 325 to 215. About 110–112 px/s, or 3.6 s top to bottom. |
| Qix figure | Median longer span about 90 px, typically 78–106 px, roughly 17–24% of the width | In [1:52–2:00](https://www.youtube.com/watch?v=R8t1DpLFThQ&t=112s), half-second displacement of the coloured strokes’ centre gives a median near 105 px/s. The middle half of samples are roughly 72–145 px/s, with brief sweeps above 200 px/s. |
| Two rim sparks | Flickering groups of dots about 14–18 px across | The left spark travels from y ≈ 245 to 357 between [1:56.5 and 1:57.5](https://www.youtube.com/watch?v=R8t1DpLFThQ&t=116s), about 112 px/s. |
| Fuse | About 10–12 px across | In the [tutorial at 0:35–0:36](https://www.youtube.com/watch?v=R8t1DpLFThQ&t=35s), travels left from x ≈ 324 to 214 along the stopped line, about 110 px/s. |

For the shape estimate, I sampled at 10 frames per second, isolated bright coloured strokes away from the rim and rider, and took the larger of their horizontal and vertical spans. The figure contracts, changes colour and folds back on itself. Its apparent centre moves even when only its shape changes. The short pause during a fill also lowers the measured speed.

## Flux Fence on stage one

The game runs at 120 simulation steps per second. Speeds below are in grid cells per second. The new field is **672 × 588 logical pixels** on a 1200 × 800 canvas. The side space holds the goal dial and a working Draw button.

| Element | Previous | Current |
| --- | ---: | ---: |
| Field | 88 × 48 cells | 64 × 56 cells |
| Core diameter | 4.6 cells, 5.2% of width | 10 cells, 15.6% of width |
| Core speed | 7.2 | 6.5–17.55 at the start of stage 1 |
| Rider on rim | 24 | 20 |
| Gold cut, double points | 18 | 11.2 |
| Blue cut, normal points | 28 | 16 |
| Rim sparks | 1 at 5.55 | 1 at 8.45 at the start of stage 1 |
| Fuse | 10 | 15 |

Core and spark speeds increase over the first minute of each field. Stage 2 adds a second spark, stage 3 a third and stage 6 a fourth. Starting speeds increase through stage 11.

The core’s bright outer circle marks the danger area. Its fading wake is safe. The solid circle is deliberately a little smaller than the full span of the shifting lines in the reference. The rider is about 23 px across, spark centres are 18 px across with longer electrical arcs, and bonus stars are about 21 px across. The rim is 2.6 px thick and the unfinished line is 4 px thick, before glow.

In 60 simulated openings, varying the delay before Start in 0.173-second steps, a straight cut up the middle survived 31 times at double points and 40 times at normal points. A short cut up 14 cells and left to the rim survived 51 and 55 times respectively. For the normal-point route, Draw was released after 250 ms. These tests used fixed routes without evasive turns. Players can improve their odds by watching the core and changing course.

Use `--preview field.png flux 1 2` to see a fast cut or `--preview field.png flux 1 7` for a double-point cut. The deterministic demo clears the first stage in about 9.3 seconds.
