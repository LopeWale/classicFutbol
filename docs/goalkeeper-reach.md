# Goalkeeper reach: how far and how fast a keeper gets across his goal

## What was wrong

From 12-16.5 m the keepers saved 91-94% of shots on target, and from beyond the box every one
(`shotdiag`, Professional to Legendary pooled). Real keepers save about 69% of shots on target:
about 60-62% inside the box and 85-87% outside it
(`research_notes/FIFA 10-12 passing shooting and difficulty/shooting_and_goalkeeping.md`, top-five
leagues 2022/23 and the 2022 World Cup). In FIFA 10-12 a keeper is beaten by placement: manual
shooting lets you "hit the far corners out of the keepers reach", assisted shooting pulls shots "to
the middle" where they are saved (FIFA 11 and FIFA 12 community guides, same notes).

The sim's keeper could reach almost the whole goal against any shot:

- **Reach.** A dive could move the keeper's centre of mass up to 1.85 m + 12 mm per Goalkeeping
  point (2.8 m at 82), at a lateral burst of about 4.8 m/s, whatever the time the ball took to get
  there. On top of that, the glove capsule (0.44 m + 2 mm per point, about 0.6 m) let a fully
  stretched keeper touch a ball 1.65 m from his centre. Together he covered about 3.4 m of the
  3.55 m half-goal.
- **Reaction.** Every keeper rated 60 or more reacted in 10 ticks (0.17 s), faster than the mean of
  any measured keeper.

## What FIFA and the measurements say

EA never published FIFA 10-12's save formula. What it did describe are the inputs (FIFA 11 feature
list): "Keepers with better diving attributes will be able to reach farther for shots. Reaction
times based on reflex attribute", and the keeper's position and momentum when the shot is struck
(FIFA 10, FIFA 11). So the reach and the reaction come from the keeper's attributes and his
body, and the shooter beats him by placing the ball where he cannot get in time. EA gives no
distances, so the numbers come from biomechanics
(`research_notes/FIFA PES keeper dives and contact/goalkeeper_dive_lifecycle.md`):

- **Reaction:** 211 ± 25 ms from the cue to dive onset (Ibrahim et al. 2019, 10 elite Ajax keepers,
  force plates), with no effect of posture or height.
- **Push-off:** the contralateral leg is on the ground 480 ms and the ipsilateral 400 ms,
  overlapping; together they give the centre of mass about 2.7 + 1.2 m/s of horizontal speed
  (Ibrahim et al. 2019). Peak horizontal momentum of 276-340 kg·m/s is about 3.2-4.0 m/s for an
  85 kg keeper.
- **Dive time:** about 0.5-0.7 s from dive onset to hand contact when the keeper knows the side
  (Spratford et al. 2009), about 1.0 s when he must read it and sidestep first (Ibrahim 2019).
- **What cannot be covered:** against a 21 m/s shot from 11 m, 28% of the goal cannot be protected
  by a keeper (Kerwin and Bray).

## The change

All in `sim/psfc-sim/src/ai.rs` and `sim.rs`; nothing branches on format or controller.

1. **Reaction from Goalkeeping** (`gk_reaction_ticks`): 13 ticks (the measured mean of 211 ms) at
   Goalkeeping 70, a tick faster per 15 points above it, down to 11 ticks (0.18 s, one standard
   deviation below the mean) at 100, and a tick slower per 15 points below 70, at most 15 ticks.
   It replaces the flat 10 ticks. The same delay holds the keeper's hands before the reaction in
   `resolve_ball_contacts` (`pre_reaction`), so a shot that arrives inside it goes past him.
2. **Reach from time** (`dive_peak_speed_mm_s`, `dive_max_travel_mm`): the centre of mass speeds up
   linearly over a 0.4 s push-off (`DIVE_PUSH_OFF_TICKS`) to a peak of 3.2 m/s at Goalkeeping 50,
   rising to 4.0 m/s at 100, then holds it. At Goalkeeping 80 that is about 0.3 m in 0.25 s, 1.1 m in
   0.5 s and 2.0 m in 0.75 s. `schedule_dive` caps the dive's lateral travel at what fits in the time
   the ball takes to arrive, so a keeper on the line between ball and goal centre cannot reach a
   fast shot placed near a post. A keeper who dives again from the ground (the chained re-dive in
   `gk_live_ball_branch`) gets half of a standing dive's travel in the same time.
3. **Fingertip reach** (`dive_glove_radius_mm`): the glove capsule is 0.25 m + 1 mm per point (about
   0.33 m at 82), so a fully stretched keeper touches a ball about 1.3-1.4 m from his centre of
   mass: the glove point 1.0-1.05 m along the dive plus the hand and the ball.
4. **Gather reach unchanged:** a lying keeper still scoops a loose ball within 0.44 m + 2 mm per
   point plus a 0.6 m arm sweep (`gk_gather_reach_mm`, about 1.2 m at 82). It no longer shares the
   dive's glove constant, so the smaller fingertip capsule does not shrink it.

## Before and after

Share of on-target shots saved, by distance from goal, Professional to Legendary pooled, seeds 1-12
(`psfc-replay/examples/shotdiag.rs`; "main" is the branch point, "now" this change):

MEASURED_SAVE_TABLE

Real football: about 60-62% saved inside the box and 85-87% outside it, about 25% from the central
six-yard box, and about 70-75% from 12-16.5 m (estimate from the same sources).

## Still open

- **Close range is now too easy.** CLOSE_RANGE_NOTE The keeper's position before the shot (coming
  off his line to narrow the angle, `docs/goalkeeper-ai.md`) is the next thing to check: a real
  keeper narrows the angle so that a close shot needs to be placed, and the sim's keeper loses
  more of these than a real one.
- **Outside the box is still saved too often** when the numbers above say so: long shots in the sim
  are struck from 16-22 m at chance qualities of 60-100 permille and mostly at the keeper.

## Tests

`sim/psfc-sim/tests/goalkeeper_dive_lifecycle.rs`, `dive_lifecycle_does_not_reduce_saves`: the
216-shot battery saves 192 and concedes 24 (it was 204 and 12); the extra goals are shots placed
near a post that a keeper on the bisector cannot reach in time. Hand contact is within 2 ticks of
the ball's arrival on at least 90% of saving dives and never more than 3 off; the rest are late
reflex lunges after a sidestep. The 5v5 save test in `sim.rs` shoots from 18 m (it was 10 m): from 10 m an assisted tap placed
2 m from the keeper arrives 0.2 s after his reaction, beyond any keeper's reach in that time.
