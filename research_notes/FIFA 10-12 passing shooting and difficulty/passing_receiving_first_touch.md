# FIFA 10-12 passing, receiving and first touch (FIFA 10-12 first; later games labelled)

Labels: [F10]/[F11]/[F12] = the game a fact belongs to; [F13+], [F16] etc. = later games, used only where they explain an older mechanic; [F10 PC] = the FIFA 10 PC build, which ran an older engine than PS3/360. [official] = EA text, EA staff interviews, EA press copy, EA game database values; [review] = press reviews and previews; [community] = forums, fan sites, slider testers, modders; [inference] = my reasoning, not stated by a source; [real-world] = football data, not FIFA.

Already established in earlier notes and not repeated here (only referenced): the FIFA 11 control list and assistance settings, Pro Passing's "99.9 times out of 100" example, the FIFA 12 slider definitions, the FIFPlay difficulty table and the FIFA 12 "gap between difficulties" thread (`research_notes/Football laws and FIFA engine design/fifa_controls_and_difficulty.md`); FIFA 13 First Touch Control tips and lock-outs (`research_notes/FIFA keeper recovery contact and flow/movement_responsiveness.md`); runs, support, the EA Voronoi patent and Custom Tactics text (`research_notes/FIFA PES off-ball teammate intelligence/attacking_support_ai.md`); ping-pong passing, CPU "laser passing" and the absence of FIFA 10-12 pass counts (`research_notes/FIFA keeper recovery contact and flow/match_flow_and_shot_selection.md`).

## Summary: what FIFA 10-12 do, as rules a sim can follow

1. **Receiver position depends on one threat test.** EA rewrote trapping for FIFA 10 from "earliest" to "easiest". When a defender can threaten the ball, the receiver goes to the earliest point where he can touch it. When no defender threatens it, he moves to the position where the ball can be controlled most easily, on his feet, and he may "back off" along the line of the ball to get it there [F10, official]. The sim's current receive rule (settle on the ball's path when uncontested, attack the earliest point when contested) is the same split.
2. **A moving receiver takes the ball in his stride.** FIFA 11 reviewers describe receivers who "take the ball into their stride" according to skill and the angle and speed of the pass [F11, review]. A through-ball runner keeps running onto the ball. EA's later tip is "Never Sprint 'Into' The Ball ... Sprinting onto the ball is fine though" [F13, official]. Rule: an uncontested receiver who is already running into space keeps his line and meets the ball moving the same way. He should not stop dead unless the pass was played to feet and he was standing. Never accelerate head-on into the ball.
3. **Everyone else gets out of the way.** FIFA 10 added logic so that players step out of the way of teammates' passes and shots, AI players "actively avoid the ball when necessary", and a player "will stick his leg out if the ball's running behind him" ("reflex traps") [F10, official].
4. **On a normal pass, first touch has essentially no error in FIFA 10-12.** EA said so when it sold FIFA 13: "There was no downside last year to controlling the ball. There were no errors" (McHardy). Players "of all abilities could control the ball with little difficulty" (Rutter), and they had "the uncanny ability to control the ball to a dead stop, regardless of the type of ball coming into them" (GameSpot) [F13, official/review, describing F12]. The ball got away in FIFA 10-12 only in these cases:
   - an over-hit pass, which was "a difficult ball to trap" [F11];
   - an aerial ball to a player with poor Ball Control ("how quickly they can control it from the air") [F11];
   - a receiver sprinting into the ball [F13 tip; F12 community];
   - a challenge or collision at the moment of arrival (360 Fight for Possession [F11], Impact Engine [F12]);
   - a first-time pass, which carries extra error [F11].
   No source gives a level-dependent trap error for FIFA 10-12. The First Touch Control Error slider (0-100, default 50) only appears in FIFA 13 and later.
5. **There is no "driven ground pass" type in FIFA 10-12.** The ground pass (A/X), through ball (Y/Triangle) and lob (X/Square) set their pace from button hold (power). Assisted passing picks the receiver from power. The passer's Short Passing and Long Passing set speed and accuracy: Long Pass "determines how quickly the ball gets to them – the higher the score, the faster and more accurate the pass will be" [F12, official]. The Driven Ground Pass input first appears in FIFA 16's control list [F16, community]. FIFA 11 added swerve passes, driven *lobs* and backspin on lofted through balls [F11, official]. Rule: one ground-pass family whose speed is a function of distance, attribute and power, not a separate driven type.
6. **Power maps to distance; under-power still arrives, just slower.** "Say the pass is 20 yards and you only power up enough for 15 yards – it's still going to go to the player, but it's going to be a little softer, which will potentially allow defenders in to intercept it" (Paterson) [F11, official]. Over-power "might either sail past your target or be a difficult ball to trap" [F11, review]. An "ideal" power line was shown only after the kick. Rule: pass speed is solved for the receiver's distance. Weighting error changes arrival time and arrival speed, not the target.
7. **Pass error (Pro Passing, FIFA 11-12) grows with:**
   - low passing skill;
   - the weak foot;
   - defensive pressure;
   - the angle between body and pass ("a 180 ... very hard");
   - hurry and first-time passing ("String together a number of hurried passes and the move will likely break down");
   - the passer's running speed and balance;
   - wrong power;
   - spin and bounce context.
   It is near zero for a good passer unpressured over 30 yards [F11, official]. FIFA 10 had almost none ("ping-pong") [F10]. The Pass Error and Pass Speed sliders act on ground passes only [F12, official text].
8. **CPU build-up style is a per-team tactic, not a per-level one.** EA's database gives each CPU team Build Up Speed and Passing values, for example in FIFA 12:
   - Barcelona: Speed 24, Passing 25 (short);
   - Arsenal: 25 and 32;
   - Manchester United: 46 and 54;
   - Real Madrid: 50 and 35, Chance Creation Passing 71 ("Risky");
   - Stoke City: 75 and 75, Crossing 72 [F12, official database values via fan sites].
   Teams lob from the back only with a high Build Up Passing value ("at least 80 or above ... something other teams won't even try") [F12, community]. Level changes how well the CPU executes (pass, tackle and shot percentages) and how actively it intercepts, not its style. Players describe World Class and Legendary CPU passing as near-perfect.
9. **Long balls and switches are rare and opportunistic.** On Professional and above, "the long balls go from never to whenever you leave yourself open for one" [F12, community]. High levels "keep passing till they have a chance to score" [F12, community]. Rule: no lofted switch or long ball unless the target is free beyond the line. Otherwise recycle short, sideways or back. A FIFA 16 tuning curve rates back passes as "safer" than forward ones [F16, community].
10. **Interceptions come from defender positioning plus an attribute, with no published radius.** The Interceptions attribute "applies more to AI controlled team-mates", who "stick out legs" [F12, official]. Contain places the defender "in a good position to intercept potential passes" [F12, official]. A slow (under-hit) pass gives defenders time [F11, official]. In FIFA 11, "any defender that comes anywhere near the line of the ball will always intercept it" [F11, community]. FIFA 12 players sometimes let passes roll past them, which EA fixed in FIFA 13 ("players will always make a valiant effort at balls that pass by close to them", plus sliding interceptions) [F13, official].
    By level: "The computer actually starts to move players to intercept for Pro, whereas leaves them walking about for Semi"; World Class adds "a small increase in CPU interceptions" [F12, community, from the existing difficulty note].
11. **Numbers that do not exist publicly** for FIFA 10-12: pass speeds in m/s or km/h, power-bar fill time, any auto-intercept radius, first-touch error magnitudes, and pass counts or completion percentages per match. The only quantified anchors are real-world: build-up passes average about 10-10.5 m/s (length divided by time) and the final pass of an attack about 15.5-16.4 m/s [real-world]. FIFA 17 CPU-v-CPU match facts show 86-93% pass accuracy [F17, community, existing note].

### Where the current sim (docs/passing-and-shooting.md) differs from FIFA 10-12

| Area | Sim now | FIFA 10-12 evidence | Implication [inference] |
|---|---|---|---|
| Receive position | Uncontested: settle on the ball's path 12 ticks early, slow inside 2.5 m. Contested: attack the earliest reachable point. | Same threat split ("earliest" vs "easiest" trapping) [F10]. | Keep. Add: a receiver already running into space (through ball, run) keeps running and takes it in stride instead of settling. Allow "backing off" along the ball line when that gives a cleaner touch. |
| Bystanders | Not documented in the doc. | Teammates step out of the pass's way; reflex leg-out traps [F10]. | Make non-receivers clear the lane, and let a player stick out a leg for a ball passing just behind him. |
| First touch on intended passes | `soft_trap_limit` ≈ 11.2 m/s + 0.052·Dribbling + facing (≤2.2) + 7.6 team-pass bonus − 1.5 if sprinting. Amateur −7 m/s, Semi-Pro −5.5. | No errors on normal passes in FIFA 10-12 (EA). Errors come only from over-hit, aerial, sprinting-into, contact and first-time situations. No source ties trap error to difficulty. | The large team-pass bonus already reproduces "no errors". The Amateur/Semi-Pro trap penalty has no FIFA 10-12 basis. FIFA's low levels look weak through walking defenders and few interception attempts, not mis-traps. If kept, label it a sim choice. |
| Driven passes | Separate driven type (arrival 15.2-19.6 m/s, launch ≥18.2 m/s) when ≥18 m and normal pace is unsafe. | No driven ground-pass input before FIFA 16. Pace comes from power, distance and Long/Short Passing. | Replace the type switch with one ground-pass speed curve: distance → speed, raised by the passer's passing attribute and capped. Or keep driven but tie it to the attribute and make it rare. |
| Pass pace | Planning average `PASS_AVG_MM_S` 15.4 m/s; driven 18.4 m/s; ordinary arrival 5.2-10 m/s. | No FIFA m/s figures. FIFA 12 players found default ground passes slow ("Passing is extremely sloooow"; raise Pass Speed "so your attacking players won't have to wait"). Real build-up passes average ~10-10.5 m/s. | The 15.4 m/s planning average sits near a real final-pass speed, not a build-up pass. Check that the race model is not assuming faster balls than the kick solver produces. |
| Lofted switches | Only to a receiver free at the landing point. | Rare. "From never to whenever you leave yourself open" (Pro+). Long-ball teams lob from the back by tactic. | Consistent. Gate further by a team Build Up Passing value (high = long-ball team). |
| Level differences | Pass safety weight 54 → 278 Amateur → Legendary. | Levels change interception effort, marking, finishing and execution percentages. Players perceive top-level CPU passing as "100%". | Consistent in direction. FIFA's visible level cue is defenders moving to intercept (from Pro up), not passers becoming timid. |

## Key question 1: How receivers meet a pass; Improved Trapping Intelligence; Pro Passing; first touch; when the ball gets away

### Takeaway
FIFA 10 replaced "earliest" trapping (the receiver went to the first point he could touch the ball, often taking it on the chest) with "easiest" trapping. In non-threatening situations he moves, even backwards, to take the ball on his feet. Under threat he still goes to the earliest point. FIFA 11 receivers take passes in stride and first-time passing became error-prone. In FIFA 10-12 the first touch itself had essentially no error on a normal pass; EA introduced first-touch error only in FIFA 13. The ball got away on over-hit passes, aerial balls (Ball Control), sprinting into the ball, contact at arrival and first-time play.

### Cited findings
- [F10, official] Rutter, EA producer blog: "Trapping: Trapping is how the player gets into a position to control the ball, and how they control it. This year we wanted to get away from inappropriate 'earliest' trapping, where a player might move to a position where they would get the ball to touch them as soon as possible, to an 'easiest' trapping system, where players move to a position to get the ball under control as easily as possible. Essentially we gave the players more intelligence and awareness of where the most 'natural' trapping position is. The net result – a more responsive ball control mechanic to get the ball on the ground, and under control." — [TheSixthAxis, EA Talk FIFA 10](https://www.thesixthaxis.com/2009/06/16/ea-talk-fifa-10/)
- [F10, official] Rutter: "an all-new trapping system, which shows that players will recognize when they're not being immediately threatened by a defender. 'What was happening was the ball was coming in, and the player would get into the first possible position to intercept the ball ... The ball usually bounced on his chest and then he would get it under control. In nonthreatening situations, you'll actually see players back off to take the ball on their feet.'" — [GameSpot, FIFA 10 Impressions](https://www.gamespot.com/articles/fifa-10-impressions/1100-6211111)
- [F10, official] Feature list in full: "Improved Trapping Intelligence: Players now have a better awareness of where the easiest, most natural trapping position is so they can get the ball on the ground and under control easier and earlier" — [GameSpy FIFA Soccer 10 (EA copy)](http://xbox360.gamespy.com/xbox-360/fifa-soccer-2010)
- [F10, official via preview] "the AI players now actively avoid the ball when necessary–for example, if it's going out of bounds after having been kicked by an opponent. Players will also perform what the team calls 'reflex traps,' which means a player will stick his leg out if the ball's running behind him." — [GameSpot, FIFA 10 Updated Hands-On](https://www.gamespot.com/articles/fifa-10-updated-hands-on/1100-6213378)
- [F10, review] "Players now adjust their bodies more realistically, making it easier and quicker to trap passes." — [GamesRadar, E3 09 FIFA 10](https://www.gamesradar.com/e3-09-everything-you-need-to-know-about-fifa-10)
- [F10 PC, official, older engine] "We have now added new intelligence to team mate which will see them step out of the way of passes to make bypassing them and picking the pass more easy." — [FIFA Infinity, FIFA 10 PC Core Gameplay Blog](https://www.fifa-infinity.com/fifa-10/fifa-10-pc-core-gameplay-blog). The console version's "Face Ball" logic, including "players getting out of the way of teammates passes and shots", is already quoted in the off-ball note.
- [F10] Paterson credits FIFA 10's fluidity to "our trapping system which is the system that controls how the player moves and controls the ball" (already in `movement_responsiveness.md`) — [Kotaku](https://kotaku.com/turning-the-beautiful-game-into-a-video-game-5413650)
- [F11, review] "You can't ping-pong pass anymore – players no longer ricochet one-touch passes off their instep to their team-mates. Depending on their skill level and the angle/speed of the pass, players now convincingly take the ball into their stride before getting another pass away." — [Footy-Boots FIFA 11 review](http://www.footy-boots.com/fifa-11-review)
- [F11, official] "first-time passes that demand a high degree of skill will be more challenging" and an over-powered pass "might either sail past your target or be a difficult ball to trap for your teammate" (already in existing notes) — [GameSpot FIFA 11 Hands-On](https://www.gamespot.com/articles/fifa-soccer-11-hands-on/1100-6265051). EA's press summary: "String together a number of hurried passes and the move will likely break down. Take a touch to bring things under control, however, and the chances of building up to a goal scoring opportunity increase." — [MCV, FIFA 11 reinvents player authenticity](https://mcvuk.com/business-news/fifa-11-reinvents-player-authenticity)
- [F11, review] Personality+ is "a system of attributes that affect players' skills, from how accurately they pass the ball to how quickly they can control it from the air." — [GameSpot FIFA 11 review](https://www.gamespot.com/reviews/fifa-11-review/1900-6280381)
- [F11, community] Advice: "04 - Try not to control the player who is receiving a pass"; "10 - Stop the player (briefly get off the LS) before a pass or shot"; "20 - Quick/short one-touch passes - very light touch". The AI trap is better than a human steering the receiver. — [GameFAQs FIFA 11 tips thread](https://gamefaqs.gamespot.com/boards/610190-fifa-11-by-ea-sports/57742121)
- [F11, official] Receiving controls: First Touch = right stick ("hold for more distance"); Dummy (receiving ball) = RB; Stop Ball and Face Goal = LB — [FIFA Encyclopedia FIFA 11 controls](http://www.fifaencyclopedia.com/11basiccontrols.php). FIFA 13 adds "First touch to stop LT + LS" — [GameFAQs FIFA 13 guide (manual transcription)](https://gamefaqs.gamespot.com/xbox360/664911-fifa-soccer-13/faqs/67215)
- [F12, official] Ball Control "determines two things; how well a player initially controls the ball, then how good they are at keeping it under control" — [EA Backpage FIFA 12 Attributes Guide](https://www.ea.com/news/fifa-12-attributes-guide-01)
- [F12, community] Receiving complaints:
  - a running receiver misses the pass: "your player doesn't realise a pass to him was made. He's not looking at the ball. And by the time he realises and stops running, it's too late";
  - "Often you'll lose your ball because your player randomly controls it five meter away from his feet";
  - and the reverse for the CPU: "The pass seems to magically go right towards their feet."
  — [GameFAQs FIFA 12 "WOW... this game is terrible"](https://gamefaqs.gamespot.com/boards/631378-fifa-soccer-12/61153211)
- [F12, community] Slider tester: "Pass speed does seem to affect player control, which is brilliant. I can now really notice the difference between players." — [Evo-Web FIFA 12 sliders p.19](https://evoweb.uk/threads/fifa-12-slider-settings-discussion.65048/page-19)
- [F13, official, describing F12] McHardy: "We had to fundamentally change first-touch control ... There was no downside last year to controlling the ball. There were no errors. Even the best players mis-control the ball every now and then" — [ESPN, FIFA 13 five things](https://www.espn.com/blog/playbook/tech/post/_/id/570/fifa-13-five-things-you-need-to-know)
- [F13, official, describing F10-12] "Whereas in previous games, players of all abilities could control the ball with little difficulty. It didn't matter if you were Lionel Messi or Titus Bramble." Rutter: "This year we wanted to remove that near perfect control". The FIFA 13 factors are the pace of the ball, "whether it's dropping or rising", "Which way they're facing and if they're in mid-stride or simply standing still", and the player's rating. — [Extratime, FIFA 13 producers interview](https://www.extratime.com/articles/8893/fifa-13-the-producers-interview)
- [F13, review, describing F12] FIFA players "have the uncanny ability to control the ball to a dead stop, regardless of the type of ball coming into them". The new system weighs "how fast the ball is travelling, the height, and the angle, as well as player attributes". — [GameSpot, Five Fundamentals of FIFA 13](https://www.gamespot.com/articles/the-five-fundamentals-of-fifa-13/1100-6376559)
- [F13, official] McHardy: "Players no longer take unrealistic near-perfect touches all over the pitch. Now we understand the context of every situation much like we have done for the past 5 years in our kicking system, and as a result this year there is an appropriate touch played for the difficulty of the pass." — [Just Push Start, FIFA 13 interview](https://www.justpushstart.com/blog/2012/07/12/fifa-13-interview/)
- [F13, review] Mis-control magnitudes described: "The ball could hop up few feet as he tries to control it, or spring a couple of feet away from his boot." — [PC Gamer, FIFA 13 first look](https://www.pcgamer.com/fifa-13-first-look-player-error-close-control-and-cat-and-mouse-free-kicks/). Factors listed at EA's presentation: "defensive pressure, trajectory of a pass, the height of a ball, a players skill, running speed and timing, and even the weather"; "A 50 rated player will respond and control the ball much differently then a 80 rated player" — [COGconnected, FIFA 13 first look](https://cogconnected.com/preview/fifa-13-first-look-preview)
- [F13+, official] Slider: "First Touch Control Error – Adjust to increase/decrease the amount of error applied to a user team's first touch control. It has a value range of 0 to 100. The default is set to 50." Set separately for the CPU — [EA Accessibility, FIFA 22 PS4 Game Settings](https://www.ea.com/able/resources/fifa/fifa-22/ps4/game-settings); same text for FIFA 20 — [EA Accessibility FIFA 20 PC](https://www.ea.com/able/resources/fifa/fifa-20/pc/game-settings)

### Inferences
- [inference] FIFA 10's "easiest" trap is a position choice, not a touch-quality choice. The receiver picks the point where the ball meets his feet at a comfortable speed and height. For ground passes that is a point on the ball's line he can reach early and stand or jog through; for bouncing or dropping balls it can be behind where he would first touch it. A sim can choose, among reachable points on the ball path, the one that minimises ball height at contact and closing speed, subject to arriving before the ball, unless threatened.
- [inference] Because EA says first touch had "no errors" through FIFA 12, almost every FIFA 10-12 receiving failure seen by players was positional: the receiver not reacting ("not looking at the ball"), an over-hit pass, a defender stepping across, or contact. A FIFA 10-12-faithful sim loses passes to interceptions and weight, not to bad touches on clean passes.
- [inference] The "take it in stride" behaviour (FIFA 11) and the FIFA 13 "sprinting onto the ball is fine" tip imply the touch is judged on the *relative* speed and direction between ball and foot. Running with the ball's direction is safe; running against it is not. The sim's `rel_speed` test already does this.

### Gaps
- No FIFA 10-12 number for a reaction delay before a receiver starts moving, for the trap point's lead time, or for any first-touch error magnitude.
- No source says whether FIFA 10-12 difficulty changes receiving or trapping quality.

## Key question 2: Pass speeds, weighting, power bar, assisted vs manual, and Pro Passing error

### Takeaway
No m/s or km/h value for any FIFA 10-12 pass type has been published by EA or measured by the community. Pass pace in FIFA 10-12 came from three things: the power bar, the passer's Short and Long Passing, and the Pass Speed slider (FIFA 12, ground passes only). FIFA 10-12 had no separate driven ground pass; FIFA 11 added swerve passes, driven lobs and backspin through balls. Pro Passing maps power to intended distance: under-power still reaches the receiver more slowly, over-power runs past or is hard to trap. Context error rises with skill deficit, weak foot, pressure, body angle, hurry and first-time play. FIFA 12 players found default ground passes slow.

### Cited findings
- [F11, official] Paterson: "Say the pass is 20 yards and you only power up enough for 15 yards – it's still going to go to the player, but it's going to be a little softer, which will potentially allow defenders in to intercept it, and will at least slow down the build-up" — [PlayStation LifeStyle, FIFA 11 Revealed](https://www.playstationlifestyle.net/2010/06/10/fifa-11-revealed-new-details)
- [F11, review] "if you were to pass around 30 yards to a team mate but the power bar only represented a total of 25 yards then, although the pass can get to the player, it opens up the opportunity to intercept the ball. Cleverly, a HUD element has been integrated where it will show the player how much power would have been necessary" — [PlayStation LifeStyle FIFA 11 review](https://www.playstationlifestyle.net/2010/09/29/ps3-review-fifa-11)
- [F11, official] Rutter: Pro Passing has "a more advanced error system for over/under hitting passes, spin context, consecutive bounces, etc."; "new types of passes like swerve passes and driven lobs and we've added backspin on lofted through balls" (partly in existing notes) — [GamingBolt FIFA 11 interview](https://gamingbolt.com/fifa-2011-an-exclusive-interview-with-the-team-at-ea). Press: "new passing techniques such as swerve passes, driven lobs, fancy flicks and through-balls with backspin" — [Gameranx, FIFA 11 first details](https://gameranx.com/updates/id/507/article/fifa-11-first-screenshot-and-details). EA press release: "Poor decisions or over/under striking the ball will mean error-prone outcomes. New types of passes such as swerve passes will enable players to make a safer and more effective play" — [EA FIFA 11 press release (Nintendo Everything copy)](https://nintendoeverything.com/eas-fifa-11-set-to-redefine-player-authenticity)
- [F11, official/review] Context error factors are already in existing notes: weak foot and heavy pressing (EA Backpage); "player skill ... direction of the kick, nearby defensive pressure, degree of the kick" (GameSpot); 180-degree passes "very hard" (Rutter); "a player's inherent skill, the speed they're moving at, whether they're off-balance" (Eurogamer). New: "players who approach games the same way as they did in FIFA 10 – by attempting unrealistic ping-pong passes ... I've lost count of the amount of times I've seen someone try to play a first-time 180 degree pass using a player completely unsuited to the task" — [EA Backpage, Playing FIFA 11 like FIFA 10](https://www.ea.com/en-gb/news/playing-fifa-11-like-its-fifa-10-is-not-a-good-idea)
- [F10, review] FIFA 10 ball physics: "passes and shots accelerating and slowing with believable zip and inertia ... cross-field passes are flatter and faster" — [Eurogamer FIFA 10 review](https://www.eurogamer.net/fifa-10-review). FIFA 10 "passing through a team was far too easy"; FIFA 11 "It's much more necessary to get your passes right and not to over hit them ... The game itself seems slower and with more emphasis on passing" — [Digiex FIFA 11 review](https://digiex.net/threads/fifa-11-review-xbox-360.7932). FIFA 10 (360): "Players put under pressure don't always pull out the perfect shot, pass or cross like they were wont to do in last year's rendition" — [HonestGamers FIFA 10](https://www.honestgamers.com/8666/xbox-360/fifa-soccer-10/review.html)
- [F12, official] Attribute effects on pass speed: "Long Pass ... This also determines how quickly the ball gets to them – the higher the score, the faster and more accurate the pass will be"; the hidden "Short Passing determines a player's accuracy and speed of passing over a short distance"; Vision: "the further the player will be able to see and so the better their passing will be" — [EA Backpage FIFA 12 Attributes Guide](https://www.ea.com/news/fifa-12-attributes-guide-01)
- [F12, official text] The Pass Error and Pass Speed sliders apply to ground passes only: "This does not affect other types of passes" — [Operation Sports, FIFA 12 Gameplay Sliders](http://forums.operationsports.com/forums/ea-sports-fifa-last-gen/508036-fifa-12-gameplay-sliders.html). A tester's complaint from the same thread: "Don't understand why the passing error slider doesn't affect lobs or crosses ... So many users spam the lobbed through balls because of thir pinpoint accuracy."
- [F12, community] "When you raise pass error, the ball slows down when the CPU passes -- that's how the programming works. Raising pass speed helps to offset that slowdown" — [Soccer Gaming, FIFA 12 sliders guide](https://soccergaming.com/forums/threads/a-guide-to-fifa-12-gameplay-sliders.168555)
- [F12, community/review] Default ground passes felt slow:
  - "Passing is extremely sloooow" — [GameFAQs FIFA 12](https://gamefaqs.gamespot.com/boards/631378-fifa-soccer-12/61153211);
  - "Increase pass speed to make your passes faster and so your attacking players won't have to wait for passes to reach them" — [GameFAQs FIFA 12 settings thread](https://gamefaqs.gamespot.com/boards/631377-fifa-soccer-12/61654945);
  - a reviewer's first matches: "my passes were inaccurate and under-hit" — [Destructoid FIFA 12 review](https://www.destructoid.com/reviews/review-fifa-12);
  - community FIFA 12 slider sets often raise Pass Speed: 54/54, 60/60, 75/85, 80/80 — [Soccer Gaming](https://soccergaming.com/forums/threads/a-guide-to-fifa-12-gameplay-sliders.168555), [Evo-Web p.19](https://evoweb.uk/threads/fifa-12-slider-settings-discussion.65048/page-19).
- [F12, official] McHardy on contextual error in passing: "Not everybody can play a perfect through ball every single time. You really need to be the best in the world. … For everybody else, you have to be aware of the context"; "We try to bring those real-world contexts in to give us enough variety in our mechanics so that you don't get the same outcome over and over and over again" — [AV Club, FIFA 12 vs the real world](https://www.avclub.com/fifa-12-feature)
- [F16, community] The driven ground pass input arrived later: "FUT 15 >> FUT 16 Added the following controls: Hard Stop Flair Pass Driven Ground Pass Quick Get Up Fake Tackle" — [FIFAUTeam FIFA 16 controls](https://fifauteam.com/fifa-16-controls). FIFA 13 and 14 list a Finesse Pass (RB + A) but no driven ground pass — [GameFAQs FIFA 13 guide](https://gamefaqs.gamespot.com/xbox360/664911-fifa-soccer-13/faqs/67215), [FIFAUTeam FIFA 14 controls](https://fifauteam.com/fifa-14-controls). FIFA 11's control list has ground, lobbed, through, bouncing lob and lobbed through passes only (existing note).
- [real-world] Eredivisie 2018/19, 258 matches, 13,094 attacks, TRACAB tracking. Velocity = pass length divided by time to reception.
  - Last pass of an attack: 15.55 m/s (successful) and 16.41 m/s (unsuccessful).
  - Earlier passes (2nd-4th last): 9.93-10.50 m/s.
  - Mean of the last four passes: 11.67 m/s.
  - Mean length 17.7-18.8 m, last pass 22.8-24.0 m.
  - Successful attacks: 7.14 passes over 40.4 s; unsuccessful: 5.26 passes over 29.2 s.
  - An earlier study found effective passes "between 19–30 (m) long and with a passing velocity of 10.7 (m/s)".
  — [Forcher et al., Entropy 2021, 23, 1607](https://pure.rug.nl/ws/portalfiles/portal/200246119/entropy_23_01607.pdf)

### Inferences
- [inference] A FIFA 10-12 ground pass works like this: the AI (or Assisted direction) picks a receiver point leading the receiver into space he owns (EA patent, existing note). Power sets the distance the pass is weighted for. The launch speed is solved so the ball arrives at that distance, and Short/Long Passing scales pace and error. Under-hit means the same target, later and slower arrival. Over-hit means faster arrival, possibly beyond the receiver, and harder to trap.
- [inference] With no driven type, the fastest FIFA 10-12 ground passes were full-power passes by high Long Passing players. The 18 m+ "driven" switch in the sim has no FIFA 10-12 counterpart; a continuous attribute-scaled pace does.
- [inference] Real build-up passes travel about 10-10.5 m/s on average. FIFA's tempo is faster than real football but FIFA 12 players still called default passing slow, so a FIFA-like ordinary pass is probably in the 10-14 m/s average band. This is an estimate, not a FIFA measurement.

### Gaps
- No FIFA 10-12 pass, through-ball or lob speed in any unit; no power-bar fill time; no input found for FIFA 11 swerve passes or driven lobs.
- Whether "Passing Power Assistance" Off makes the power bar control weight under Assisted direction is described only in a preview (existing note), not in EA's own text.

## Key question 3: CPU build-up at World Class and Legendary; recycling, long balls, tempo, completion; change by level

### Takeaway
CPU build-up in FIFA 10-12 is driven by each team's Custom Tactics values in EA's database. Possession sides have Build Up Speed and Passing in the 20s-30s; direct sides like Stoke sit at 75-80. The CPU keeps the ball until a clear chance appears, switches or goes long only when a runner is free, and recycles otherwise. Players describe World Class and Legendary CPU passing as near-perfect and robotic. FIFA 12's default CPU attack was also described as "too fast ... always looking to get the ball to a forward immediately", a sign that FIFA 12's slower Tactical Defending gave the attacker more time. No FIFA 10-12 pass counts or completion percentages per match were found.

### Cited findings
- [F12, official DB values via fan sites] Default CPU tactics, FIFA 12 launch database:
  - FC Barcelona: Build Up Speed "Slow 24", Passing "Short 25", Positioning Free form; Chance Creation Passing "Normal 40", Crossing "Little 24", Shooting "Normal 54"; Pressure 61, Aggression 63, Width 66, Cover — [SoFIFA FIFA 12 Barcelona](https://sofifa.com/team/241/fc-barcelona/120001?hl=en-US)
  - Manchester United: Speed "Balanced 46", Passing "Mixed 54", Organised; CC Passing 46, Crossing 60, Shooting 55 — [SoFIFA FIFA 12 Man Utd](https://sofifa.com/team/11/manchester-united/120001?hl=en-US)
  - Arsenal: Speed "Slow (25)", Passing "Short (32)", Organised; CC Passing "Normal (41)", Crossing 34, Shooting "Little (30)" — [UltraFIFA FIFA 12 Arsenal](https://en.ultrafifa.com/Team_Fifa12=1)
  - Real Madrid: Speed "Balanced (50)", Passing "Mixed (35)"; CC Passing "Risky (71)", Crossing 54, Shooting "Lots (73)" — [UltraFIFA FIFA 12 Real Madrid](https://en.ultrafifa.com/Team_Fifa12=243)
  - Stoke City: FIFA 12 Speed 75, Passing 75, Organised, CC Passing 40, Crossing 72, Shooting 55 — [FIFA Index Stoke FIFA 12](https://www.fifaindex.com/team/1806/stoke-city/fifa12/); FIFA 11 Speed 50, Passing 80, Crossing 70 — [FIFA Index Stoke FIFA 11](https://www.fifaindex.com/team/1806/stoke-city/fifa11/)
  - FIFA 10 Arsenal: Speed 66, Passing 30, CC Passing 30, Crossing 45, Shooting 35 — [FIFA Index Arsenal FIFA 10](https://www.fifaindex.com/team/1/arsenal/fifa10)
  - The labels imply bands of roughly 1-33 / 34-66 / 67-100 (24-32 = Slow/Short/Little, 34-66 = Balanced/Mixed/Normal, 71-73 = Risky/Lots) [inference from the values shown]
- [F12, community] "With Stoke's Build Up -Pass Distance setting to at least 80 or above, you'll see them lob balls in from the back up front, something other teams won't even try if they're setting is low." The same thread says the default "AI attack is a bit too fast and they're always looking to get the ball to a forward immediately" (already in the match-flow note) — [Operation Sports, Official FIFA 12 Custom Team Tactics Thread](https://forums.operationsports.com/forums/forum/soccer/ea-sports-fc-and-fifa/ea-sports-fifa-last-gen/449270-official-fifa-12-custom-team-tactics-thread). Modder's claim: "The Dribbling rating ... determines whether a player will run with the ball or pass it off" — [same thread, page 11](https://forums.operationsports.com/forums/forum/soccer/ea-sports-fc-and-fifa/ea-sports-fifa-last-gen/449270-official-fifa-12-custom-team-tactics-thread/page11)
- [F12, official] Rutter: CPU style follows personnel. "If it's Defoe, maybe they will look to play short and keep possession or play a low cross in"; "CPU teams now play to their personnel strengths" — [VGChartz Rutter interview](https://www.vgchartz.com/article/87683/interview-with-fifa-12-producer-david-rutter/)
- [F12, community] High levels: "high difficulties keep passing till they have a chance to score" — [TL.net FIFA 12 thread](https://tl.net/forum/games/311254-how-to-improve-at-fifa-12). On Professional and up, "the long balls go from never to whenever you leave yourself open for one" — [GameFAQs FIFA 12 difficulty gap](https://gamefaqs.gamespot.com/boards/631378-fifa-soccer-12/60648358). Legendary: Barcelona "never cross unless fully open"; "never play it back until your 100% sure itll get there" — [Operation Sports, How to beat legendary on FIFA 12](https://forums.operationsports.com/forums/forum/soccer/ea-sports-fc-and-fifa/ea-sports-fifa-last-gen/463190-how-to-beat-legendary-difficulty-on-fifa-12)
- [F12, review] "when applied to a computer controlled player, these high stats make them almost robotic in their processes. Mistakes are rare" — [WhatCulture FIFA 12 review](https://whatculture.com/gaming/xbox-360-review-fifa-12). CPU attack "a bit shy when it comes to the offensive and often fail to exploit the sides of the pitch"; the AI "is not afraid to thumb balls out of touch as soon as they pick them up" — [ConsoleGames.ro FIFA 12 review](https://www.consolegames.ro/forum/singlepost.php?p=705969&postcount=1). Facing the CPU, "More often than not you need to move away or pass back and rebuild the attack" — [Guardian FIFA 12 review](https://www.theguardian.com/technology/gamesblog/2011/sep/29/fifa-12-game-review-xbox). Image caption: "After 89 minutes of Arsenal passing it around in the centre circle, Chelsea finally decided to attempt a tackle" — [GameWatcher FIFA 12 review](https://www.gamewatcher.com/fifa-12/review)
- [F12, community] A CPU possession habit: one player "keep[s] the ball and run[s] all the way back to his own corner flag before booting it out for a throw"; raising Run Frequency "makes the other players in the CPUs team move more around to get a pass" — [GameFAQs FIFA 12 settings](https://gamefaqs.gamespot.com/boards/631377-fifa-soccer-12/61654945)
- [F10 PC, review, older engine] "the CPU-controlled players keep the ball on one side of the field far too often, delivering short passes to one another like they're in someone's backyard" (the review notes this version is less accurate than 360/PS3) — [IGN FIFA 10 review (PC)](https://www.ign.com/articles/2009/10/22/fifa-10-review-4)
- [F11, community, modded PC] On World Class ("international level") "CPU play too fat with lazer passing" — [Soccer Gaming, FIFA 11 Hybrid Gameplay thread p.119](https://soccergaming.com/forums/threads/fifa-11-ps3-gameplay-patch-for-fifa-11-pc-by-doctor-productions.163571/page-119)
- [F16, community] CPU pass-choice tuning: `CPUAI_ThroughPassSafety_Distance` (back-pass vs forward-pass safety, -15 to +15 m, already in the difficulty note). Also section `difficulty`, `visionMaxDifficultyToUseVisionMapForGroundPass = 0.8`, `visionMaxDifficultyToUseVisionMapForLobPass = 0`: "these two parameters control the capacity to 'see' teammates in a good position"; setting both to 1 gave "long air passes jumping the midfield ... The success rate of these attempts decreases a little bit" — [Soccer Gaming, attribdb CPU mods](https://soccergaming.com/forums/threads/effective-cpu-gameplay-mods-based-on-attribdb-files.6476638)
- Pass counts and completion: none found for FIFA 10-12. Later games' posted match facts include "Pass accuracy%"; no FIFA 10-12 match-facts sample with that figure was found, and whether FIFA 10-12 showed pass counts was not confirmed. Later anchors are already in existing notes: FIFA 17 CPU-v-CPU, one match per level, 86-93% (Legendary 91-87, World Class 92-88, Professional 93-86); a FIFA 17 CPU-v-CPU set tuned to 81% average over 20 games [F17, community].
- [real-world] Premier League completion 73.1% (2009-10) to 81.3% (2020-21) (existing match-flow note). Eredivisie attacks: 5.3-7.1 passes in 29-40 s (above).

### Inferences
- [inference] For a CPU-v-CPU sim, team style should be a per-team parameter set mirroring Build Up Speed and Passing:
  - Build Up Speed = how soon the team plays forward and how many players push up;
  - Build Up Passing = preferred pass length; high values unlock lobs from the back;
  - Chance Creation Passing = risk taken in the final third.
  Level should scale execution and defence (interception effort, marking, error), not style. A possession team at Legendary still recycles; a Stoke-like team at Amateur still goes long.
- [inference] The repeated "keeps passing until a chance" description, the rarity of long balls unless a runner is free, and FIFA 16's distance-based safety curve all point to the same rule. Forward passes are taken only when their safety clears a threshold; otherwise sideways and back passes win because they are rated safer. That is the sim's `pass_safety_weight` structure.
- [inference] Pass completion for a FIFA-like top level CPU in a symmetric match is plausibly 85-92% (FIFA 17 anchors; "100% passing" perceptions), above real football's 73-81%. The sim's 85-87% (11v11 Professional to Legendary) sits at the low end of that band.

### Gaps
- No FIFA 10-12 per-match pass count, completion percentage, passes per possession or possession duration.
- How EA's engine turns Build Up Speed and Passing numbers into decisions (thresholds, weights) is unpublished.

## Key question 4: How defenders intercept in FIFA 10-12

### Takeaway
No radius or reaction time is published. Interceptions in FIFA 10-12 depend on:
- positioning: the threat-analysis system in FIFA 10, Contain in FIFA 12 ("a good position to intercept potential passes");
- the Interceptions attribute (AI teammates "stick out legs");
- the pass itself: under-hit passes give time, passes near a defender's line are cut out.

The CPU side reacts to loose and slow balls more readily than the human's teammates. FIFA 12 had inconsistent effort on passes rolling past a defender, which EA fixed in FIFA 13. By level, defenders begin actively moving to intercept from Professional up.

### Cited findings
- [F12, official] McHardy: with Contain, "your player will automatically, now, position himself in a good spot and wait and be in a good position to intercept potential passes or pick up a ball that the dribbler's given a bad touch" — [GamingBolt FIFA 12 McHardy interview](https://gamingbolt.com/fifa-12-mega-interview-with-lead-gameplay-director-aaron-mchardy). Rutter: "Now you're waiting for your opponent to take a bad touch, or turn the wrong way, or maybe make an errant pass that you can position yourself to pick off" — [VGChartz](https://www.vgchartz.com/article/87683/interview-with-fifa-12-producer-david-rutter/). EA: Tactical Defending places "equal importance on positioning, intercepting passes and tackling" — [EA, Player Impact Engine press release](https://www.ea.com/en-gb/news/player-impact-engine-fifa-12-revolutionary-gameplay)
- [F12, official] "Interceptions This applies more to AI controlled team-mates rather than the player you've selected, as it determines the ability to read the game and intercept passes. If you've seen players stick out legs or do something unexpected to prevent a pass, it's likely they'll have a high score for Interceptions." — [EA Backpage FIFA 12 Attributes Guide](https://www.ea.com/news/fifa-12-attributes-guide-01)
- [F11, official/review] Under-hit passes invite interceptions (Paterson, above); the ball "is more likely to deflect or be intercepted than in FIFA 10" — [Eurogamer FIFA 11 review](https://www.eurogamer.net/fifa-11-review); the opposition is "constantly seeking to push you off the ball, intercept a pass or tackling you" — [TechSmart FIFA 11 review](http://www.techsmart.co.za/games/ps_3/FIFA_11_review.html)
- [F11, community] Against the CPU: "If you should try a through ball they should now always be through the air or any defender that comes anywhere near the line of the ball will always intercept it"; "Every forward pass I make into enemy territory is met with a defender stopping on a dime and coming back to cut the ball out" — [GameFAQs FIFA 11, "everything is working against me"](https://gamefaqs.gamespot.com/boards/988950-fifa-11-by-ea-sports/56564071)
- [F11, review] The human's AI teammates: "Too often players wouldn't make an attempt at a slow-rolling pass because it wasn't originally intended for them, despite the fact that it was clearly going to be intercepted by the other team if they let it go by" — [IGN FIFA 11 review](https://www.ign.com/articles/2010/09/27/fifa-11-review-6). The CPU-vs-user asymmetry quote from Metacritic is already in the off-ball note.
- [F12, community] The user's AI defenders "will not aggressively go after the ball when its CLEAR that they have the chance to intercept ... they will let the pass reach the opposition and then attempt to steal the ball away" — [GameFAQs FIFA 12, "A long time FIFA players thoughts"](https://gamefaqs.gamespot.com/boards/631378-fifa-soccer-12/60747210). A tackling guide recommends "move another player to wherever you think the ball will played. This is good way of making an interception" — [Esports News UK FIFA 12 tackling guide](https://esports-news.co.uk/2011/09/29/fifa-12-tackling-guide/)
- [F13, official, describing F12] Interviewer: "Sometimes in FIFA 12 players really seemed to want to get the ball and yet at other times they let balls roll passed them to the other team". McHardy: "This year we've made improvements to our interceptions code so that first and foremost players will always make a valiant effort at balls that pass by close to them, but secondly we've added more ability for them to do that. This year we've added sliding interceptions to give agile players a bit more coverage" — [Just Push Start FIFA 13 interview](https://www.justpushstart.com/blog/2012/07/12/fifa-13-interview/)
- [F10, official] Defensive "threat analysis system": "if there's a gap somewhere behind the defenders, then they won't switch out their positions" (Rutter) — [GameSpot FIFA 10 Impressions](https://www.gamespot.com/articles/fifa-10-impressions/1100-6211111)
- [F12, community] Level effect already in the difficulty note: Semi-Pro defenders "walking about"; Pro "starts to move players to intercept"; World Class "a small increase in CPU interceptions".
- [F16, community] `cl.ini` key `MENTAL_INTERCEPTIONS`: lowering it reportedly affects "how much AI takes the ball when you pass" — [Soccer Gaming FIFA 16 gameplay mod p.27](https://soccergaming.com/forums/threads/fifa-16-best-gameplay-mod-realism.6475009/page-27). [F20+] Pass Block Assistance and the FC 26 Intercept Error slider are already in existing notes.

### Inferences
- [inference] A FIFA 10-12-like interception model:
  1. Defenders' off-ball positions are chosen to cover passing lanes and goal-side space (contain or threat analysis).
  2. A defender reacts to a pass when the ball's path passes within his reach before the ball does, taking his reaction time into account.
  3. The Interceptions attribute and difficulty scale both the willingness to commit and the reach (the "stick out legs" animation).
  4. Slow passes widen every window.
  The FIFA 12 fault (some defenders ignoring balls rolling past) should not be copied. EA's own fix was to always attempt balls passing close.
- [inference] The CPU-vs-user asymmetry in FIFA 10-12 reviews is a reaction-threshold difference. In CPU-v-CPU both sides use CPU thresholds, so the sim's interception rate per level should be judged on the CPU curve only.

### Gaps
- No interception radius, reach, reaction time or block-probability value for FIFA 10-12.
- No measured interception counts per match by level.

## Key question 5: Developer statements and patch notes on passing, receiving and first touch (FIFA 10-12)

### Cited findings (new items; earlier quotes are referenced, not repeated)
- [F10] Rutter, EA blog, on trapping and passing (above), and on shooting: "we can tune the error on shots based on the situation" — [TheSixthAxis](https://www.thesixthaxis.com/2009/06/16/ea-talk-fifa-10/). The 30% innovation / 70% refinement split is in the same text.
- [F10] Rutter on trapping (GameSpot Impressions, above); reflex traps and ball avoidance (GameSpot Updated Hands-On, above).
- [F11] Paterson on power (PlayStation LifeStyle, above). "We want to use all of our player attributes more fully" — [same source](https://www.playstationlifestyle.net/2010/06/10/fifa-11-revealed-new-details)
- [F11] Rutter on Pro Passing error, swerve passes, driven lobs and backspin (GamingBolt, above). EA Backpage on first-time and 180-degree passes (above).
- [F12] McHardy on Contain, interceptions, and Precision Dribbling touch density: Diaby "made one, two, three, four, five touches, and he only moved about… maybe a yard. With five touches of the ball, you're probably gonna move half the pitch, because that's how far the touches go" (pre-FIFA 12) — [GamingBolt](https://gamingbolt.com/fifa-12-mega-interview-with-lead-gameplay-director-aaron-mchardy)
- [F12] McHardy on contextual error and through balls (AV Club, above).
- [F12 patch] Title Update 1.03 (Nov 2011) gameplay notes: a quick throw-in fix; "We have fixed an occasional problem where a user's crossing setting would default to Manual"; a leg-misalignment physics fix; Clubs AI dropped "from World Class to Professional". Nothing about passing, receiving or first touch — [GamePro.de, FIFA 12 patch 1.03](https://www.gamepro.de/artikel/fifa-12-patch-103-mit-vielen-aenderungen-veroeffentlicht-update,2561971.html); [FIFA Infinity](https://www.fifa-infinity.com/fifa-12/new-official-patch-for-fifa-12)
- [F13, about F10-12] McHardy (ESPN), Rutter (Extratime, entertainment.ie), GameSpot and Just Push Start on near-perfect first touch (above). Rutter: "players used to have this perfect control of the ball was kind of fun but ultimately didn't result in moments that would occur in a football match"; "I think it would be annoying if it was random, or if it was scripted ... its based on context" — [entertainment.ie Rutter interview](https://entertainment.ie/gaming/fifa-13-preview-executive-producer-david-rutter-interview-278302). Extratime: "Passing it out of defence in a Barcelona fashion is not as easy this year".

### Gaps
- No FIFA 10 or FIFA 11 patch notes that change passing, trapping or interceptions were found (searched FIFA 10, 11 and 12 title updates).
- Sebastian Enrique made no FIFA 10-12 passing or receiving statements that could be found; his found statements are FIFA 14 (existing note).

## Sources

EA and EA staff (official)
- TheSixthAxis, EA Talk FIFA 10 (Rutter blog text): https://www.thesixthaxis.com/2009/06/16/ea-talk-fifa-10/
- GameSpot, FIFA 10 Impressions (Rutter): https://www.gamespot.com/articles/fifa-10-impressions/1100-6211111
- GameSpot, FIFA 10 Updated Hands-On: https://www.gamespot.com/articles/fifa-10-updated-hands-on/1100-6213378
- GameSpy, FIFA Soccer 10 feature list: http://xbox360.gamespy.com/xbox-360/fifa-soccer-2010
- FIFA Infinity, FIFA 10 PC Core Gameplay Blog (PC build, older engine): https://www.fifa-infinity.com/fifa-10/fifa-10-pc-core-gameplay-blog
- Kotaku, Turning The Beautiful Game Into A Video Game (Paterson): https://kotaku.com/turning-the-beautiful-game-into-a-video-game-5413650
- PlayStation LifeStyle, FIFA 11 Revealed (Paterson): https://www.playstationlifestyle.net/2010/06/10/fifa-11-revealed-new-details
- GamingBolt, FIFA 11 interview (Rutter): https://gamingbolt.com/fifa-2011-an-exclusive-interview-with-the-team-at-ea
- EA Backpage, FIFA 11 Personality Goes A Long Way: https://www.ea.com/en-gb/news/fifa-11-personality-goes-a-long-way
- EA Backpage, Playing FIFA 11 Like It's FIFA 10: https://www.ea.com/en-gb/news/playing-fifa-11-like-its-fifa-10-is-not-a-good-idea
- MCV, FIFA 11 reinvents player authenticity (EA press): https://mcvuk.com/business-news/fifa-11-reinvents-player-authenticity
- EA FIFA 11 press release (copy): https://nintendoeverything.com/eas-fifa-11-set-to-redefine-player-authenticity
- GamingBolt, FIFA 12 McHardy mega interview: https://gamingbolt.com/fifa-12-mega-interview-with-lead-gameplay-director-aaron-mchardy
- VGChartz, Rutter FIFA 12 interview: https://www.vgchartz.com/article/87683/interview-with-fifa-12-producer-david-rutter/
- EA Backpage, FIFA 12 Attributes Guide: https://www.ea.com/news/fifa-12-attributes-guide-01
- EA, Player Impact Engine FIFA 12 press release: https://www.ea.com/en-gb/news/player-impact-engine-fifa-12-revolutionary-gameplay
- AV Club, FIFA 12 vs the real world (McHardy): https://www.avclub.com/fifa-12-feature
- GamePro.de, FIFA 12 patch 1.03 notes: https://www.gamepro.de/artikel/fifa-12-patch-103-mit-vielen-aenderungen-veroeffentlicht-update,2561971.html
- ESPN, FIFA 13 five things (McHardy): https://www.espn.com/blog/playbook/tech/post/_/id/570/fifa-13-five-things-you-need-to-know
- Extratime, FIFA 13 producers interview: https://www.extratime.com/articles/8893/fifa-13-the-producers-interview
- Just Push Start, FIFA 13 McHardy interview: https://www.justpushstart.com/blog/2012/07/12/fifa-13-interview/
- entertainment.ie, Rutter FIFA 13 interview: https://entertainment.ie/gaming/fifa-13-preview-executive-producer-david-rutter-interview-278302
- EA Accessibility, FIFA 22 PS4 Game Settings (First Touch Control Error): https://www.ea.com/able/resources/fifa/fifa-22/ps4/game-settings
- EA Accessibility, FIFA 20 PC Game Settings: https://www.ea.com/able/resources/fifa/fifa-20/pc/game-settings
- EA database team tactics via SoFIFA / UltraFIFA / FIFA Index: https://sofifa.com/team/241/fc-barcelona/120001?hl=en-US ; https://sofifa.com/team/11/manchester-united/120001?hl=en-US ; https://en.ultrafifa.com/Team_Fifa12=1 ; https://en.ultrafifa.com/Team_Fifa12=243 ; https://www.fifaindex.com/team/1806/stoke-city/fifa12/ ; https://www.fifaindex.com/team/1806/stoke-city/fifa11/ ; https://www.fifaindex.com/team/1/arsenal/fifa10

Reviews and previews
- Eurogamer FIFA 10 review: https://www.eurogamer.net/fifa-10-review
- GamesRadar E3 09 FIFA 10: https://www.gamesradar.com/e3-09-everything-you-need-to-know-about-fifa-10
- IGN FIFA 10 review (PC): https://www.ign.com/articles/2009/10/22/fifa-10-review-4
- HonestGamers FIFA 10 (360): https://www.honestgamers.com/8666/xbox-360/fifa-soccer-10/review.html
- GameSpot FIFA 11 hands-on: https://www.gamespot.com/articles/fifa-soccer-11-hands-on/1100-6265051
- GameSpot FIFA 11 review: https://www.gamespot.com/reviews/fifa-11-review/1900-6280381
- IGN FIFA 11 review: https://www.ign.com/articles/2010/09/27/fifa-11-review-6
- Eurogamer FIFA 11 review: https://www.eurogamer.net/fifa-11-review
- PlayStation LifeStyle FIFA 11 review: https://www.playstationlifestyle.net/2010/09/29/ps3-review-fifa-11
- Footy-Boots FIFA 11 review: http://www.footy-boots.com/fifa-11-review
- Digiex FIFA 11 review: https://digiex.net/threads/fifa-11-review-xbox-360.7932
- TechSmart FIFA 11 review: http://www.techsmart.co.za/games/ps_3/FIFA_11_review.html
- Gameranx FIFA 11 first details: https://gameranx.com/updates/id/507/article/fifa-11-first-screenshot-and-details
- Guardian FIFA 12 review: https://www.theguardian.com/technology/gamesblog/2011/sep/29/fifa-12-game-review-xbox
- Destructoid FIFA 12 review: https://www.destructoid.com/reviews/review-fifa-12
- WhatCulture FIFA 12 review: https://whatculture.com/gaming/xbox-360-review-fifa-12
- GameWatcher FIFA 12 review: https://www.gamewatcher.com/fifa-12/review
- ConsoleGames.ro FIFA 12 review: https://www.consolegames.ro/forum/singlepost.php?p=705969&postcount=1
- GameSpot, Five Fundamentals of FIFA 13: https://www.gamespot.com/articles/the-five-fundamentals-of-fifa-13/1100-6376559
- PC Gamer, FIFA 13 first look: https://www.pcgamer.com/fifa-13-first-look-player-error-close-control-and-cat-and-mouse-free-kicks/
- COGconnected, FIFA 13 first look: https://cogconnected.com/preview/fifa-13-first-look-preview

Community
- FIFA Encyclopedia FIFA 11 controls: http://www.fifaencyclopedia.com/11basiccontrols.php
- GameFAQs FIFA 13 guide (manual transcription): https://gamefaqs.gamespot.com/xbox360/664911-fifa-soccer-13/faqs/67215
- FIFAUTeam FIFA 16 controls: https://fifauteam.com/fifa-16-controls ; FIFA 14 controls: https://fifauteam.com/fifa-14-controls
- GameFAQs FIFA 11 tips: https://gamefaqs.gamespot.com/boards/610190-fifa-11-by-ea-sports/57742121
- GameFAQs FIFA 11 "everything is working against me": https://gamefaqs.gamespot.com/boards/988950-fifa-11-by-ea-sports/56564071
- GameFAQs FIFA 12 "WOW... this game is terrible": https://gamefaqs.gamespot.com/boards/631378-fifa-soccer-12/61153211
- GameFAQs FIFA 12 "A long time FIFA players thoughts": https://gamefaqs.gamespot.com/boards/631378-fifa-soccer-12/60747210
- GameFAQs FIFA 12 settings thread: https://gamefaqs.gamespot.com/boards/631377-fifa-soccer-12/61654945
- GameFAQs FIFA 12 difficulty gap: https://gamefaqs.gamespot.com/boards/631378-fifa-soccer-12/60648358
- Soccer Gaming, FIFA 12 sliders guide: https://soccergaming.com/forums/threads/a-guide-to-fifa-12-gameplay-sliders.168555
- Evo-Web, FIFA 12 sliders p.19: https://evoweb.uk/threads/fifa-12-slider-settings-discussion.65048/page-19
- Operation Sports, FIFA 12 Gameplay Sliders: http://forums.operationsports.com/forums/ea-sports-fifa-last-gen/508036-fifa-12-gameplay-sliders.html
- Operation Sports, FIFA 12 Custom Team Tactics: https://forums.operationsports.com/forums/forum/soccer/ea-sports-fc-and-fifa/ea-sports-fifa-last-gen/449270-official-fifa-12-custom-team-tactics-thread (and /page11)
- Operation Sports, How to beat legendary on FIFA 12: https://forums.operationsports.com/forums/forum/soccer/ea-sports-fc-and-fifa/ea-sports-fifa-last-gen/463190-how-to-beat-legendary-difficulty-on-fifa-12
- TL.net, How to improve at FIFA 12: https://tl.net/forum/games/311254-how-to-improve-at-fifa-12
- Esports News UK, FIFA 12 tackling guide: https://esports-news.co.uk/2011/09/29/fifa-12-tackling-guide/
- Soccer Gaming, FIFA 11 Hybrid Gameplay thread p.119: https://soccergaming.com/forums/threads/fifa-11-ps3-gameplay-patch-for-fifa-11-pc-by-doctor-productions.163571/page-119
- Soccer Gaming, attribdb CPU mods (FIFA 16): https://soccergaming.com/forums/threads/effective-cpu-gameplay-mods-based-on-attribdb-files.6476638
- Soccer Gaming, FIFA 16 gameplay mod p.27 (MENTAL_INTERCEPTIONS): https://soccergaming.com/forums/threads/fifa-16-best-gameplay-mod-realism.6475009/page-27

Real-world
- Forcher, Kempe, Altmann, Forcher, Woll, "The 'Hockey' Assist Makes the Difference", Entropy 2021, 23, 1607 (doi 10.3390/e23121607): https://pure.rug.nl/ws/portalfiles/portal/200246119/entropy_23_01607.pdf
