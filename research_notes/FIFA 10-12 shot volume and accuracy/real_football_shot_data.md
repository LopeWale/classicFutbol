# Real association football shot data by distance, pressure and shot type (for calibrating shot frequency and shot accuracy)

Reading notes for every section:

- "Own analysis" means numbers I computed directly from the StatsBomb open event data (primary data, free licence). They are not published tables; the scripts are described in the first section. All such numbers are cited to the data repository.
- Samples used in the own analysis:
  - **SB-A (modern full leagues, 2015/16):** Premier League 380 matches, La Liga 380, Serie A 380, Ligue 1 377, Bundesliga 34 (only 34 are in the open set). 1,551 matches, 38,271 shots, 37,861 non-penalty shots. Men, professional.
  - **SB-B (recent internationals):** World Cup 2018, World Cup 2022, Euro 2020, Euro 2024, Copa America 2024. 262 matches, 6,363 shots. Men, senior internationals.
  - **SB-C (2003-2012 era, club-biased):** La Liga 2008/09 to 2011/12, Barcelona matches only (31+35+33+37 matches) plus Premier League 2003/04, Arsenal matches only (38). 174 matches, 4,091 shots. Both teams' shots are counted, but one very strong team is in every match, so this is NOT a league average.
- Distance = straight-line distance from the shot location to the centre of the goal line, in metres. Bands: 0-6, 6-11, 11-16.5, 16.5-25, >25 m.
- Outcome classes in StatsBomb data: on target = Goal + Saved + Saved to Post; blocked = "Blocked" (any outfield block); off target = Off T + Post + Wayward + Saved Off Target. Percentages are of all shots in the row unless stated.
- "est." marks a value I derived from cited numbers (an estimate, not a published figure).

## 1. Distribution of shots by distance (2005-2012 era and present)

### Takeaway
In full modern league data about 4% of non-penalty shots come from inside 6 m, 20% from 6-11 m, 23% from 11-16.5 m, 34% from 16.5-25 m and 20% from beyond 25 m (mean 17.9 m, median 17.5 m); by zone that is 7% six-yard box, 51% rest of the penalty area, 42% outside the box. The outside-box share was 45-50% in the Premier League of 2003-2009 and has fallen to 32% in 2024-25, so a 2009-2012 target of roughly 42-45% outside the box is supported by Opta figures.

### Cited Findings

Own analysis, distance bands (non-penalty shots):

| Sample | n | 0-6 m | 6-11 m | 11-16.5 m | 16.5-25 m | >25 m | mean / median distance |
|---|---|---|---|---|---|---|---|
| SB-A big-5 2015/16 | 37,861 | 3.9% | 19.6% | 22.7% | 33.9% | 19.9% | 17.85 / 17.48 m |
| SB-B internationals 2018-24 | 6,272 | 4.5% | 20.8% | 24.4% | 33.8% | 16.6% | 17.18 / 16.62 m |
| SB-C era sample (club-biased) | 4,042 | 4.1% | 18.1% | 25.2% | 31.7% | 20.9% | 18.01 / 17.26 m |

- Table above — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Band shares by competition (0-6 / 6-11 / 11-16.5 / 16.5-25 / >25 m, non-penalty): Premier League 2015/16 (n=9,726) 4.3 / 19.9 / 22.5 / 35.7 / 17.5%; La Liga 2015/16 (8,957) 4.1 / 20.7 / 24.2 / 33.5 / 17.5%; Ligue 1 2015/16 (8,595) 3.7 / 20.4 / 22.7 / 31.2 / 22.0%; Serie A 2015/16 (9,756) 3.3 / 17.4 / 20.9 / 35.2 / 23.1%; Bundesliga 2015/16 (34 matches, 827) 3.7 / 20.3 / 28.3 / 31.9 / 15.7% — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Internationals: World Cup 2018 (1,625) 4.8 / 19.8 / 23.4 / 32.7 / 19.4%; World Cup 2022 (1,415) 4.7 / 21.1 / 25.7 / 33.5 / 15.1%; Euro 2020 (1,221) 4.8 / 21.6 / 23.6 / 36.4 / 13.7%; Euro 2024 (1,280) 3.8 / 21.9 / 24.0 / 32.9 / 17.4%; Copa America 2024 (731) 4.0 / 19.3 / 26.0 / 34.2 / 16.6% — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Era, club-biased: Premier League 2003/04 Arsenal matches (903 shots) 3.2 / 15.1 / 21.5 / 33.3 / 26.9%; La Liga 2008/09-2011/12 Barcelona matches (3,139 shots) 4.4 / 19.0 / 26.3 / 31.3 / 19.1% (by season 2008/09 5.2/18.4/25.6/31.3/19.5; 2009/10 4.3/19.2/24.6/31.5/20.3; 2010/11 4.2/18.1/25.9/33.3/18.5; 2011/12 3.8/20.1/28.6/29.3/18.2) — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Era sample split by side: opponents of Barcelona/Arsenal only (1,343 shots, closer to "ordinary" teams of that era) 3.6 / 17.0 / 22.9 / 32.5 / 24.1%; Barcelona/Arsenal only (2,699 shots) 4.3 / 18.7 / 26.3 / 31.4 / 19.3% — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Zones (non-penalty): SB-A six-yard box 6.9%, rest of penalty area 51.2%, outside box 41.9%; SB-B 8.3 / 53.0 / 38.7%; SB-C 7.3 / 51.8 / 40.8% — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Outside-box share by competition: Premier League 2003/04 (Arsenal matches) 49.8%; La Liga Barcelona matches 2008/09 39.3%, 2009/10 40.3%, 2010/11 36.8%, 2011/12 36.5%; 2015/16: Premier League 41.1%, La Liga 38.8%, Ligue 1 41.5%, Serie A 46.5%, Bundesliga (34 matches) 35.1%; World Cup 2018 39.8%, World Cup 2022 37.6%, Euro 2020 37.2%, Euro 2024 39.7%, Copa America 2024 39.4% — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Finer distance bins, SB-A share of non-penalty shots (n): 0-3 m 102; 3-6 m 1,357; 6-9 m 4,108; 9-11 m 3,306; 11-13 m 3,226; 13-16.5 m 5,362; 16.5-20 m 5,273; 20-25 m 7,577; 25-30 m 5,353; 30-35 m 1,723; 35 m+ 474 — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Premier League 2024-25 (Opta, includes penalties and direct free kicks): 31.7% of shots from outside the box, the lowest since 2003-04; it was 48.2% in 2005-06; 8.3 outside-box shots per game; team average shot distance from 13.6 m (Brentford) to 16.07 m (Wolves) — [Opta Analyst](https://theanalyst.com/articles/premier-league-2024-25-shot-data)
- Premier League: the first six seasons from 2003/04 (i.e. to 2008/09) are the only ones with more than 45% of shots from outside the area; each season from 2022/23 is 35% or lower — [premierleague.com](https://www.premierleague.com/en/news/4744229/are-brighton-leading-the-return-of-long-shots-in-the-premier-league)
- Premier League non-penalty outside-box share: 43.0% (2014/15), 41.7%, 41.2%, 40.0%, 38.2%, 35.4% (2019/20), 36.7%, 36.1%, 33.5%, 33.1% (2023/24); average shot distance fell from 19.3 yards (17.6 m) in 2006/07 to 16.2 yards (14.8 m) in 2023/24 — [premierleague.com](https://www.premierleague.com/en/news/4121353)
- Premier League: outside-box shots averaged 11.3 per game (both teams) over 2003-04 to 2022-23 against 9.0 in 2023-24; inside-box shots 15.3 against 18.4; 2005-06 had 5,152 inside-box shots in 380 games; average shot distance 14.9 m in 2023-24 — [Opta Analyst](https://theanalyst.com/articles/numbers-behind-premier-league-goal-explosion)
- Premier League 2008/09-2012/13 (about 55,000 shots, Opta): outside-box shots fell from about 4,600 in 2008/09 to about 4,050 in 2012/13; inside-box share rose from 55.6% to 59.1%; at the start of 2011/12 "45% of all shots are from outside the box for just 15% of the goals"; 42% of shots and 14% of goals when direct free kicks and penalties are excluded — [StatsBomb blog archive (Kennett)](https://blogarchive.statsbomb.com/articles/soccer/premier-league-shot-benchmarks/)
- Big-5 leagues 2013/14-2016/17 (170,688 shots, 7,304 matches): mean shot distance 18.60 m (SD 7.43), mean angle 22.95 degrees; 93.8% open play, 5.0% free kicks, 1.2% penalties; 15.7% headers — [Brechot & Flepp 2020, Journal of Sports Economics](https://journals.sagepub.com/doi/full/10.1177/1527002519897962)
- Big-5 leagues 2012/13: more than 54% of footed shots (headers excluded) were from outside the area; about 95% of headers came from the central box zones against 25% of footed shots — [StatsBomb blog archive (Trainor)](https://blogarchive.statsbomb.com/articles/soccer/how-do-headers-compare-to-shots/)
- Opta zone counts from a 2013 public analysis (leagues and seasons not captured in my notes; treat as indicative): six-yard-box centre 1,908 shots; six-yard-box wide 1,684; central penalty area 15,444; wide penalty area 7,638; central outside box 22,365 (the largest single zone, about 44% of the roughly 50,750 shots listed) — [Cartilage Free Captain, Shot Matrix I](https://cartilagefreecaptain.sbnation.com/2013/11/13/5098186/shot-matrix-i-shot-location-and-expected-goals)

Method note for own analysis: events for 1,987 matches were downloaded from the repository; distance uses the 120 x 80 yard StatsBomb pitch at 0.9144 m per unit with the goal centre at (120, 40); penalties are excluded unless stated; direct free kicks are included unless stated.

### Inferences
- est. Premier League 2005-06: 5,152 inside-box shots at a 51.8% inside share implies about 9,950 shots, 26.2 per game, of which about 12.6 per game from outside the box (derived from the two Opta figures above).
- est. Premier League 2008/09: about 4,600 outside-box shots is 12.1 per game; 2012/13 about 4,050 is 10.7 per game (derived from Kennett's totals over 380 games).
- For a 2009-2012 target, the best-supported zone split is about 43-45% outside the box including direct free kicks (about 42% excluding them), 55-57% inside. A band split consistent with that and with the 2015/16 shape is roughly 4% / 18% / 22% / 33% / 23% (0-6 / 6-11 / 11-16.5 / 16.5-25 / >25 m). This is my interpolation: the era-opponent sample (3.6 / 17.0 / 22.9 / 32.5 / 24.1%) and Serie A 2015/16 (46.5% outside: 3.3 / 17.4 / 20.9 / 35.2 / 23.1%) both have about that shape.
- For the present (Premier League 2024-25, 31.7% outside), no band table was found; scaling the 2015/16 shape to a 32% outside share gives roughly 5% / 25% / 27-28% / 28% / 14-15% (est., not measured).
- The 16.5 m band boundary is not the penalty-area line: shots from wide positions inside the area can be more than 16.5 m from goal centre, so "beyond 16.5 m" (53.8% in SB-A) is larger than "outside the box" (41.9%).

### Gaps
- No full-league shot-location data for 2005-2012 could be obtained. The only event-level data from that era in the open set is restricted to Barcelona and Arsenal matches; league-wide figures for the era are limited to Opta's inside/outside box shares and Kennett's 2008-13 totals.
- The Wyscout public dataset (2017/18 big-5 leagues, World Cup 2018, Euro 2016) could not be downloaded (host blocked by the network proxy), so the distance table was not replicated on a second provider.
- No present-day (2023-2026) full-league distance-band table was found; only outside-box share and average distance from Opta, plus Euro 2024 / Copa America 2024 from open data.

## 2. Outcome split by distance: on target, off target, blocked, goals per shot, save rate, overall figures

### Takeaway
On-target share falls from about 54% inside 6 m to 25% beyond 25 m, the blocked share peaks at 33% in the 16.5-25 m band, goals per shot fall from 40% to 2%, and the keeper's save rate on on-target shots rises from about 25% inside 6 m to 56%, 70%, 84% and 92% in successive bands. Overall, modern leagues show about 12.3 shots per team per match, 33-34% on target, 25% blocked, 41% off target, 10% goals per shot and a 70% save rate, which confirms the already-known StatPair figures.

### Cited Findings

Overall figures (all shots including penalties):

| Metric | SB-A big-5 2015/16 | SB-B internationals | SB-C era (club-biased) |
|---|---|---|---|
| Shots per team per match | 12.34 | 12.14 | 11.76 |
| Non-penalty shots per team per match | 12.21 | 11.97 | 11.61 |
| On target per team per match | 4.15 | 3.89 | 4.72 |
| On target % | 33.7 | 32.0 | 40.1 |
| Blocked % | 25.1 | 27.5 | 21.5 |
| Off target % | 41.3 | 40.4 | 38.3 |
| Goals per shot % | 10.19 | 9.78 | 13.52 |
| Save % (1 - goals / on target) | 69.7 | 69.5 | 66.3 |

- Table above — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- SB-A non-penalty only: on target 33.0%, off 41.6%, blocked 25.4%, goals 9.5%, on target as a share of unblocked shots 44.2%, goals per on-target shot 28.7% (save rate 71.3%) — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- SB-A per team-match distribution of non-penalty shots: mean 12.21, SD 4.98, 5th/25th/50th/75th/95th percentile 5 / 9 / 12 / 15 / 21; on target mean 4.03, SD 2.30; penalties 0.132 per team per match; direct free-kick shots are 4.76% of non-penalty shots — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Penalties: SB-A 410 taken, 75.1% scored; SB-B 91, 69.2%; SB-C 49, 85.7%. Direct free kicks: SB-A 1,801 shots, 6.4% scored; SB-B 244, 4.1%; SB-C 315, 7.6% — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)

Non-penalty shots by distance band, SB-A (big-5 2015/16):

| Band | n | share | on % | off % | blocked % | goal % | on % of unblocked | goal per on-target % | save % | mean StatsBomb xG |
|---|---|---|---|---|---|---|---|---|---|---|
| 0-6 m | 1,459 | 3.9 | 53.8 | 39.1 | 7.1 | 40.1 | 57.9 | 74.5 | 25.5 | 0.398 |
| 6-11 m | 7,414 | 19.6 | 38.5 | 46.7 | 14.8 | 17.0 | 45.2 | 44.3 | 55.7 | 0.157 |
| 11-16.5 m | 8,588 | 22.7 | 38.8 | 36.6 | 24.6 | 11.7 | 51.5 | 30.3 | 69.7 | 0.113 |
| 16.5-25 m | 12,850 | 33.9 | 28.6 | 38.1 | 33.3 | 4.6 | 42.9 | 15.9 | 84.1 | 0.048 |
| >25 m | 7,550 | 19.9 | 24.5 | 48.9 | 26.6 | 1.9 | 33.4 | 7.9 | 92.1 | 0.019 |

- Table above — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)

Same bands, footed shots only, excluding penalties and direct free kicks, SB-A (removes the header effect that depresses the 6-11 m row):

| Band | n | on % | off % | blocked % | goal % | goal per on-target % |
|---|---|---|---|---|---|---|
| 0-6 m | 686 | 66.9 | 24.6 | 8.5 | 52.3 | 78.2 |
| 6-11 m | 3,324 | 47.8 | 33.1 | 19.1 | 25.4 | 53.2 |
| 11-16.5 m | 7,158 | 40.5 | 32.3 | 27.2 | 13.4 | 33.0 |
| 16.5-25 m | 12,137 | 28.6 | 38.2 | 33.2 | 4.3 | 15.2 |
| >25 m | 6,405 | 23.1 | 50.4 | 26.5 | 1.4 | 6.0 |

- Table above — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)

Fine distance bins, non-penalty, SB-A:

| Bin | n | on % | off % | blocked % | goal % | goal per on-target % |
|---|---|---|---|---|---|---|
| 0-3 m | 102 | 82.4 | 14.7 | 2.9 | 76.5 | 92.9 |
| 3-6 m | 1,357 | 51.7 | 40.9 | 7.4 | 37.4 | 72.3 |
| 6-9 m | 4,108 | 39.5 | 47.6 | 12.9 | 19.7 | 49.9 |
| 9-11 m | 3,306 | 37.1 | 45.6 | 17.3 | 13.7 | 37.0 |
| 11-13 m | 3,226 | 38.9 | 40.3 | 20.8 | 13.0 | 33.4 |
| 13-16.5 m | 5,362 | 38.7 | 34.4 | 26.8 | 11.0 | 28.4 |
| 16.5-20 m | 5,273 | 31.3 | 36.4 | 32.3 | 5.9 | 18.8 |
| 20-25 m | 7,577 | 26.7 | 39.3 | 34.0 | 3.6 | 13.6 |
| 25-30 m | 5,353 | 25.7 | 45.6 | 28.7 | 2.1 | 8.1 |
| 30-35 m | 1,723 | 21.1 | 55.5 | 23.4 | 1.3 | 6.3 |
| 35 m+ | 474 | 24.1 | 61.4 | 14.6 | 2.7 | 11.4 |

- Table above — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Other samples by band (0-6 / 6-11 / 11-16.5 / 16.5-25 / >25 m). SB-B internationals: on target 50.0 / 35.9 / 33.8 / 26.5 / 26.0%; blocked 9.6 / 16.9 / 27.8 / 36.4 / 29.6%; goals 37.9 / 14.5 / 9.9 / 4.2 / 2.2%. SB-C era (club-biased): on target 57.8 / 46.6 / 46.8 / 35.4 / 26.9%; blocked 3.0 / 10.9 / 20.5 / 27.8 / 27.3%; goals 48.2 / 23.2 / 15.0 / 6.4 / 3.1% — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Era sample, opponents of Barcelona/Arsenal only (n = 49 / 228 / 307 / 436 / 323): on target 42.9 / 36.8 / 39.7 / 33.5 / 23.5%; off 55.1 / 50.4 / 38.1 / 39.0 / 48.3%; blocked 2.0 / 12.7 / 22.1 / 27.5 / 28.2%; goals 32.7 / 13.6 / 9.8 / 4.8 / 0.9%; goals per on-target 76.2 / 36.9 / 24.6 / 14.4 / 3.9%. Barcelona/Arsenal only (n = 117 / 504 / 711 / 847 / 520): on target 64.1 / 51.0 / 49.8 / 36.4 / 29.0%; goals 54.7 / 27.6 / 17.3 / 7.2 / 4.4% — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Premier League 2003/04 Arsenal matches by band (n = 29 / 136 / 194 / 301 / 243): on target 44.8 / 36.0 / 50.0 / 32.2 / 23.9%; blocked 3.4 / 14.0 / 16.5 / 25.6 / 28.0%; goals 41.4 / 20.6 / 13.9 / 3.7 / 2.1%. La Liga 2008/09-2011/12 Barcelona matches (n = 137 / 596 / 824 / 982 / 600): on target 60.6 / 49.0 / 46.0 / 36.4 / 28.2%; blocked 2.9 / 10.2 / 21.5 / 28.5 / 27.0%; goals 49.6 / 23.8 / 15.3 / 7.2 / 3.5% — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- By zone, SB-A non-penalty: six-yard box on target 48.4%, blocked 10.5%, goals 30.2%, goals per on-target 62.5%; rest of penalty area 37.0%, 22.8%, 11.7%, 31.7%; outside box 25.7%, 30.8%, 3.4%, 13.1% — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Blocked share by competition: Premier League 2015/16 29.4%, La Liga 23.1%, Ligue 1 22.9%, Serie A 25.8%; Premier League 2003/04 (Arsenal matches) 21.8% — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)

Goals per shot by angle, footed non-penalty non-free-kick shots, SB-A. "Angle off centre" is the angle between the shooter-to-goal-centre line and the line straight out from goal (0 degrees = dead centre):

| Band | 0-15 deg | 15-30 deg | 30-45 deg | 45-60 deg | 60+ deg |
|---|---|---|---|---|---|
| 6-11 m | 28.6 | 31.7 | 24.8 | 20.9 | 15.3 |
| 11-16.5 m | 16.1 | 14.4 | 15.1 | 12.2 | 4.6 |
| 16.5-25 m | 5.3 | 4.5 | 4.2 | 2.8 | 3.5 |
| >25 m | 1.1 | 1.7 | 1.0 | 1.6 | not enough shots |

- Table above — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- By goal-mouth opening angle (angle subtended by the two posts at the shot location), footed non-free-kick shots, SB-A, goal % (on-target %): under 10 degrees 2.7 (37.1); 10-15 degrees 1.9 (26.5); 15-20 degrees 4.7 (28.9); 20-30 degrees 12.0 (36.6); 30-45 degrees 22.3 (43.5); 45-60 degrees 35.5 (54.2); 60 degrees and over 54.9 (69.3) — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Placement of on-target footed shots (3,276 shots with an end location at the goal line, SB-A): 48% finish within one yard of a post, 30% in the next yard; 42% are below 0.5 yards (0.46 m) high and 32% between 0.5 and 1.33 yards — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Premier League 2024-25: 14.7% of shots inside the box were scored against 4.2% outside (includes penalties and direct free kicks); Brentford led with 42% of shots on target — [Opta Analyst](https://theanalyst.com/articles/premier-league-2024-25-shot-data)
- Premier League conversion (goals / shots) was below 10% in every season but one from 1997-98 to 2011-12 and reached 11.9% in 2023-24 — [Opta Analyst](https://theanalyst.com/articles/numbers-behind-premier-league-goal-explosion)
- Premier League 2008/09-2012/13: about 500 penalties, 75.6% scored; about 2,300 direct free kicks, 6.6% scored (8.5% in 2009/10, 5.2% in 2011/12); excluding penalties and direct free kicks, inside-box conversion 13.1% (12.4-13.5% by season); open-play outside-box conversion 1 in 50 in 2008/09, about 1 in 30 in the last two seasons, 1 in 37 over the five seasons — [StatsBomb blog archive (Kennett)](https://blogarchive.statsbomb.com/articles/soccer/premier-league-shot-benchmarks/)
- Premier League 2023/24: 11 direct free-kick goals from 283 attempts (3.9%); about 150 outside-box goals per season since 1992 — [premierleague.com](https://www.premierleague.com/en/news/4121353)
- Opta zone table from a 2013 public analysis (leagues/seasons not captured; note Opta counts last-line blocks as on target), shots / on target % / goal % / goals per on-target %: six-yard centre 1,908 / 57 / 43 / 75; six-yard wide 1,684 / 37 / 17 / 45; central penalty area 15,444 / 34 / 13 / 38; wide penalty area 7,638 / 37 / 6 / 18; byline area in box 874 / 42 / 8 / 19; central outside box 22,365 / 25 / 3 / 13; wide outside 622 / 24 / 2 / 10; deep 219 / 32 / 4 / 11 — [Cartilage Free Captain, Shot Matrix I](https://cartilagefreecaptain.sbnation.com/2013/11/13/5098186/shot-matrix-i-shot-location-and-expected-goals)
- Big-5 leagues 2013/14-2016/17: 23.4 shots and 2.7 goals per match (both teams), 11.3% of shots scored (170,688 shots; this dataset includes penalties) — [Brechot & Flepp 2020](https://journals.sagepub.com/doi/full/10.1177/1527002519897962)
- Prozone tracking sample (one 20-team league season, 353 games, 9,732 shots): 9.6% scored; open play 6,467 shots 8.26%; counter-attack 1,116 shots 14.87%; corners 1,115 shots 8.97%; penalties 94 shots 71.3%; direct free kicks 539 shots 4.82%; other set pieces 388 shots 10.05% — [Lucey et al. 2015, MIT Sloan Sports Analytics Conference](https://www.iainm.com/assets/pdf/Lucey-2015.pdf)
- Bundesliga and 2. Bundesliga 2013/14-2019/20: 105,627 shots (81,462 open-play leg shots, 18,748 headers, 5,417 direct free kicks); penalties assigned 0.766 (historic Bundesliga conversion); shots tagged "chance" convert at 6.3%, shots tagged "sitter" at 54.8%; first 54 matches of 2020/21 had 1,357 shots and 150 goals (25.1 shots per match, 11.1%) — [Anzer & Bauer 2021, Frontiers in Sports and Active Living](https://pmc.ncbi.nlm.nih.gov/articles/PMC8056301/)
- World Cup 1998 (Kirkendall et al. 2002, as summarised in a secondary review): goal ratio 1 in 7 from the goal area, 1 in 9 from the rest of the penalty box, 1 in 33 from outside — [secondary review PDF](http://www.observesport.com/desktop/images/docu/sfu1gseh.pdf)
- Premier League 2025/26 first 50 matches (small sample, blog): 1,126 shots; 37.5% off target, 30.0% blocked, 20.5% saved, 10.6% goals, about 1.3% woodwork; outside 18 yards 397 shots: 3.78% goals, 36% off, 41.3% blocked, 17.6% saved — [fivda blog](https://fivda.com/premier-league-2025-26-shot-analysis-goals-xg)

Published and own distance/angle goal-probability formulas (p = 1 / (1 + exp(-logit))):

- Brechot & Flepp, big-5 2013/14-2016/17, 170,688 shots: logit = -0.696 - 0.1307 x distance(m) + 0.029 x angle(degrees) + 1.049 x free kick + 2.193 x penalty - 1.054 x header; standard errors 0.065, 0.003, 0.001, 0.050, 0.052, 0.023; pseudo R-squared 0.191; worked examples 30 m / 11 degrees about 1%, 5 m / 70 degrees 66% — [Brechot & Flepp 2020](https://journals.sagepub.com/doi/full/10.1177/1527002519897962)
- Soccermatics course fit, Wyscout, 8,451 non-penalty shots from one league in 2017/18: Goal ~ angle: intercept -3.5248, angle(rad) +2.8436; Goal ~ distance: intercept 0.1555, distance(m) -0.1496; Goal ~ distance + distance squared: intercept 0.8705, distance -0.2591, distance squared +0.0034 — [Soccermatics documentation](https://soccermatics.readthedocs.io/en/latest/gallery/lesson2/plot_xGModelFit.html)
- American Soccer Analysis, MLS: logit = 4.172 - 2.353 x ln(distance in yards) + 0.069 x goal mouth available (yards) - 0.026 x (available, quadratic term) - 0.648 x headed - 0.380 x cross + 0.909 x through ball - 0.622 x corner + 0.539 x free kick - 0.192 x indirect free kick + 0.680 x fastbreak + 2.735 x penalty — [American Soccer Analysis, xG explanation](https://www.americansocceranalysis.com/explanation)
- American Soccer Analysis 2017 refit (MLS 2011-2017): intercept 3.526; ln(distance) -2.384; fastbreak 1.344; free kick 1.238; penalty 3.297; regular 0.631; set piece 0.445; available 0.085; available quadratic -0.025; headed -0.699; through ball 0.900; off cross -0.351 — [American Soccer Analysis 2017](https://www.americansocceranalysis.com/home/2017/8/28/introducing-interactive-data-at-asa)
- Preprint (sample league not captured; 3,957 shots, 482 goals, 12.18%): non-headed shots logit = 1.506 - 1.688 x ln(distance, yards) + 1.259 x cos(angle); headers logit = 0.349 - 1.139 x ln(distance) + 0.625 x cos(angle) — [arXiv 1702.05662](https://arxiv.org/html/1702.05662v4)
- Preprint, not peer reviewed (StatsBomb La Liga 2015/16 + World Cup 2018, 10,709 non-penalty shots): baseline intercept -0.07, distance -0.13, angle -0.02; extended intercept 0.71, distance -0.17, angle -0.05, header -1.16, World Cup -0.25 — [Research Square preprint](https://www.researchsquare.com/article/rs-9175702/v1)
- Own fit, SB-A footed non-penalty non-free-kick shots (n = 29,710, mean 0.0935, McFadden R-squared 0.170): logit = -0.8326 - 0.1273 x distance(m) + 1.3458 x opening angle(rad) — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Own fit, SB-A all non-penalty shots including direct free kicks (n = 37,861, R-squared 0.149): logit = -1.1584 - 0.1100 x distance(m) + 1.5552 x opening angle(rad) - 1.3164 x header — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Own fit with quadratic distance, footed: logit = -2.0417 - 0.0069 x d - 0.0033 x d squared + 1.8707 x opening angle(rad) — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)

### Inferences
- The known StatPair figures (25.3 shots and 8.5 on target per match, 33.7% on target, 9.5 shots per goal, 69% saves) are confirmed by independent data: SB-A gives 24.7 shots and 8.3 on target per match, 33.7% on target, 9.8 shots per goal and a 69.7% save rate. Opta-based Premier League totals are slightly higher (about 26-27 shots per match).
- The 6-11 m band looks worse than the 11-16.5 m band on on-target share (38.5% vs 38.8%) only because 55% of shots in that band are headers; for footed shots on-target share falls monotonically with distance (66.9 / 47.8 / 40.5 / 28.6 / 23.1%).
- A three-stage model reproduces the data cleanly: P(blocked) by band, then P(on target given not blocked) of 57.9 / 45.2 / 51.5 / 42.9 / 33.4%, then P(goal given on target) of 74.5 / 44.3 / 30.3 / 15.9 / 7.9%.
- The 2003-2012 era sample has higher on-target shares and lower blocked shares than 2015/16 even for the opponents of the elite team (blocked 21.5% vs 25.1% overall). Part of this may be collection differences in older matches, so I would not treat the era's lower blocked share as established.
- The 35 m+ bin shows a higher goal rate than 30-35 m (2.7% vs 1.3%, n = 474); this is plausibly empty-net and keeper-off-line situations, not a property of long shots.

### Gaps
- No published table of on-target / off-target / blocked shares by metric distance band was found from Opta or any league; the band tables above are my own computation from one provider.
- No league-wide outcome-by-distance data for 2005-2012 was found (only the club-biased sample and Kennett's inside/outside conversions).
- StatsBomb does not mark "last-line" blocks, so Opta-definition on-target shares (which include those) cannot be reproduced exactly.

## 3. Blocked shots: share, variation with distance and defenders, and the Opta on-target definition

### Takeaway
About a quarter of all shots are blocked by an outfield player (25% in big-5 2015/16; 22-29% by league), rising from 7% inside 6 m to 33% at 16.5-25 m, and the block rate is driven by the number of defenders inside the shooter-to-posts triangle: 13% with none, 41% with one, 47% with two, about 50% with three or more. Opta's "shots on target" exclude ordinary blocked shots but include goals, saves and last-line blocks; blocked shots are a separate third class, and Opta's "shooting accuracy" divides by shots excluding blocked.

### Cited Findings
- Opta definitions: a shot on target is any goal attempt that goes into the net, would have gone in but for a save by the goalkeeper, or is stopped by a player who is the last man; a blocked shot is an attempt blocked by an outfield player where other defenders or a goalkeeper are behind the blocker (this includes blocks by the shooter's own team-mates) and it counts neither as on target nor as off target; a shot hitting the frame is off target unless it goes in; shooting accuracy = shots on target / all shots excluding blocked shots — [Opta Analyst definitions](https://theanalyst.com/2024/07/opta-football-stats-definitions)
- Stats Perform event definitions repeat the same rules and define chance conversion as goals / shots excluding blocked shots — [Stats Perform Opta event definitions](https://www.statsperform.com/opta-event-definitions/)
- Betting settlement guides that quote Opta state that a "block" is only awarded when the shot was going on target — [Sky Bet Opta definitions](https://support.skybet.com/s/article/Opta-Definitions); the official Opta wording above does not say this explicitly — [Opta Analyst definitions](https://theanalyst.com/2024/07/opta-football-stats-definitions)
- Blocked share of all shots: SB-A 25.1%, SB-B 27.5%, SB-C 21.5%; by band (SB-A non-penalty) 7.1 / 14.8 / 24.6 / 33.3 / 26.6%; fine bins peak at 34.0% for 20-25 m and fall to 14.6% beyond 35 m — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)

Defenders inside the shot cone (triangle shooter - two posts; outfield opponents only, from StatsBomb freeze frames), footed non-penalty non-free-kick shots, SB-A:

| Defenders in cone | n | share | on target % | blocked % | goal % |
|---|---|---|---|---|---|
| 0 | 14,630 | 49.2 | 46.5 | 13.0 | 13.7 |
| 1 | 10,846 | 36.5 | 23.1 | 41.0 | 5.5 |
| 2 | 3,069 | 10.3 | 15.1 | 46.7 | 4.3 |
| 3 | 821 | 2.8 | 12.4 | 50.1 | 4.0 |
| 4 | 249 | 0.8 | 8.0 | 50.2 | 2.8 |
| 5+ | 95 | 0.3 | 10.5 | 53.7 | 3.2 |

- Table above — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)

Blocked % by distance band and defenders in cone (same sample):

| Band | 0 defenders | 1 | 2 | 3 | mean defenders in cone |
|---|---|---|---|---|---|
| 0-6 m | 1.8 | 19.2 | 48.5 | too few | 0.34 |
| 6-11 m | 6.7 | 39.4 | 40.5 | 48.6 | 0.51 |
| 11-16.5 m | 11.4 | 48.4 | 52.4 | 58.6 | 0.56 |
| 16.5-25 m | 17.4 | 44.3 | 49.1 | 49.4 | 0.79 |
| >25 m | 13.8 | 31.3 | 40.9 | 45.3 | 0.85 |

- Table above — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Block rate by distance of the nearest defender who is inside the cone: under 1 m 50.8%; 1-2 m 66.2%; 2-3 m 55.7%; 3-5 m 44.5%; over 5 m 31.5%; no defender in cone 13.0% — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Own logistic model for BLOCKED (footed non-penalty non-free-kick shots, SB-A, n = 29,136, mean 0.282, McFadden R-squared 0.122): intercept 0.0829; distance(m) -0.0537; opening angle(rad) -1.7736; defenders in cone +0.8375 each; goalkeeper in cone +0.2470; nearest defender under 1 m +0.3317; nearest defender 1-2 m +0.4957; under-pressure flag -0.0344; first-time -0.5155; volley/half-volley/overhead -0.4544; weak foot -0.0196; from through ball -1.1770; from cross +0.0552; from cutback +0.2674; one-on-one -2.9982; open goal -2.7614; counter-attack -0.1062; set-piece phase -0.0539 — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Headers are blocked far less: 10.7% of headers against 27.7% of right-foot and 28.9% of left-foot shots (SB-A, non-penalty non-free-kick) — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Big-5 2012/13 (Opta): footed shots are blocked about three times as often as headers — [StatsBomb blog archive (Trainor)](https://blogarchive.statsbomb.com/articles/soccer/how-do-headers-compare-to-shots/)
- Direct free kicks: 37.3% blocked from 16.5-25 m (n = 656) and 27.1% from beyond 25 m (n = 1,145), i.e. the wall (SB-A) — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- First-time footed shots are blocked 23.8% of the time against 31.1% for shots taken after a touch (SB-A) — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Prozone tracking: in open play only 23.18% of shots had no defender goal-side inside the shooter-goal triangle (40.32% on counter-attacks); those "open" shots scored 11.59% against 7.49% (open play) and 18.44% against 12.46% (counter-attacks) — [Lucey et al. 2015](https://www.iainm.com/assets/pdf/Lucey-2015.pdf)
- Bundesliga tracking model: the effect of defenders in the line of shot on predicted goal probability falls almost linearly from zero to four defenders and is roughly constant beyond four — [Anzer & Bauer 2021](https://pmc.ncbi.nlm.nih.gov/articles/PMC8056301/)
- Premier League 2025/26 first 50 matches (small sample): shots that were blocked were taken from 18.5 yards on average, against 16.4 yards for saved/off-target shots and 11.9 yards for goals; 41.3% of shots from outside 18 yards were blocked — [fivda blog](https://fivda.com/premier-league-2025-26-shot-analysis-goals-xg)

### Inferences
- The StatsBomb "0 defenders in cone" share (49%) is much larger than Lucey's "open" share (23%) because Lucey counts any defender goal-side of the shooter within the wider triangle region from tracking data, while my cone count uses only the freeze-frame positions strictly inside the shooter-posts triangle. They are different measures and should not be mixed.
- A simple, well-supported rule for a simulation: base block probability about 13% with a clear cone (2% inside 6 m, 7% at 6-11 m, 11-17% beyond), about 40-48% once one defender is in the cone, and about 50% with two or more; a defender 1-3 m away in the cone is the most effective blocker (56-66%), while one closer than 1 m is slightly less effective (51%), probably because the ball has already passed him or he is side-on.
- Because Opta divides shooting accuracy by unblocked shots, an "Opta-style accuracy" target is about 44% for all non-penalty shots (SB-A on target as a share of unblocked), not 33%.

### Gaps
- No published count of how many blocked shots are "last-line" blocks (which Opta counts as on target) was found.
- No source was found that states what share of blocked shots would have been on target; only the settlement-guide statement that Opta records a block when the shot was heading on target.
- Block rates by number of defenders could only be computed from freeze frames at the moment of the shot (one provider); no tracking-based published table by distance band was found.

## 4. Effect of context on on-target and scoring probability (pressure, defenders, shot type, running speed, angle, assist type) and published xG coefficients

### Takeaway
Holding distance fixed, the largest contextual effects are defenders in the shot cone (each one cuts the odds of a goal by about a third and roughly halves on-target share), a through-ball assist (about 2.4 times the odds of a goal), volleys and half-volleys (odds of on-target given unblocked about halved), weak foot (about 0.72 times the odds), first-time versus controlled (on target 37% vs 44% at 11-16.5 m) and a defender within 1 m (about 0.52 times the odds). Exact coefficients of Pollard & Reep 1997 and Pollard, Ensum & Taylor 2004 could not be obtained (paywalled); only their qualitative effects (about 15% lower odds per extra yard, about 2% per degree of angle lost, probability doubled with more than 1 m of space) are available.

### Cited Findings

Published models and effects:

- Pollard, Ensum & Taylor 2004 (1,096 shots, 1986 and 2002 World Cups), as summarised in secondary sources: each additional yard from goal reduces the odds of scoring by about 15%; each degree of angle lost reduces them by about 2%; the probability of scoring doubles when the shooter has more than 1 m of space from the nearest defender — [Wikipedia, Expected goals](https://en.wikipedia.org/wiki/Expected_goals); [ResearchGate record](https://www.researchgate.net/publication/240641737)
- Ensum, Pollard & Taylor (37 matches of the 2002 World Cup, 930 shots, 93 goals): five significant factors for kicked shots were distance, angle, at least 1 m of space from the nearest defender, whether the shot followed a cross, and the number of outfield players between the shot and the goal — [secondary review PDF](http://www.observesport.com/desktop/images/docu/sfu1gseh.pdf)
- Pollard & Reep 1997: logistic regression on 489 shot-ending possessions with 47 goals (1986 World Cup); location (distance and angle) and type of play were significant; distance from the nearest defender was significant for kicks but not for headers — [Koren, Technion thesis (literature review)](https://aviman.technion.ac.il/files/References/Thesis_final_Abir_Koren.pdf); original paper [Pollard & Reep 1997](https://academic.oup.com/jrsssd/article-abstract/46/4/541/7123169)
- Wright et al. 2011 (as summarised): 86% of goals were scored with two or fewer defenders between ball and goal — [secondary review PDF](http://www.observesport.com/desktop/images/docu/sfu1gseh.pdf)
- A thesis model with defensive terms ("separated-factors model"): intercept 1.3308; transformed path term X2 +0.6363; distance -0.0861; angle -0.8599; number of defenders in the scoring pyramid -0.1544; goalkeeper present in the pyramid -1.1082; shot type -0.6204 (units, coding and sample were not captured in my extract, so do not use without checking the thesis) — [Koren, Technion thesis](https://aviman.technion.ac.il/files/References/Thesis_final_Abir_Koren.pdf)
- Lucey et al. 2015 (Prozone tracking, 9,732 shots): conversion by context open play 8.26%, counter-attack 14.87%, corner 8.97%, free kick 4.82%, set piece 10.05%, penalty 71.3%; no goal-side defender in the triangle 11.59% vs 7.49% in open play; prediction error improves 0.1745 (mean rate) to 0.1662 (context) to 0.1554 (plus location) to 0.1545 (plus defender positions) to 0.1439 (plus attacking features); no coefficients are published — [Lucey et al. 2015](https://www.iainm.com/assets/pdf/Lucey-2015.pdf)
- Anzer & Bauer 2021 (105,627 Bundesliga and 2. Bundesliga shots, 2013/14-2019/20, tracking + events): features are location, shooter speed (km/h), defenders in the line of shot, goalkeeper position, pressure on the shooter, body part, and ball control type (direct, volley, two touches, dribbling under/over 10 m, set piece); the most important features by SHAP value are goal distance and angle, then goalkeeper distance to goal, then "maximum individual pressure difference" (pressure relative to the average at that location); the event-only model scores RPS 0.118 against 0.197 for the full tracking model; it is a gradient-boosting model, so no coefficients exist — [Anzer & Bauer 2021](https://pmc.ncbi.nlm.nih.gov/articles/PMC8056301/)
- Brechot & Flepp 2020 logit (big-5, 170,688 shots): header -1.054; free kick +1.049; penalty +2.193; distance -0.1307 per metre; angle +0.029 per degree — [Brechot & Flepp 2020](https://journals.sagepub.com/doi/full/10.1177/1527002519897962)
- American Soccer Analysis MLS model: headed -0.648 (2017 refit -0.699); from cross -0.380 (-0.351); through ball +0.909 (+0.900); fastbreak +0.680 (+1.344) — [American Soccer Analysis](https://www.americansocceranalysis.com/explanation); [2017 refit](https://www.americansocceranalysis.com/home/2017/8/28/introducing-interactive-data-at-asa)
- Open-data xG repository (58,576 StatsBomb shots): header 0.44 times the odds, through ball 1.64 times, cross 0.81 times; 671 penalties 76.0% scored; SHAP importance angle 0.47, distance 0.24, defenders in lane 0.18, goalkeeper distance 0.16 — [GitHub xG model repository](https://github.com/anthony07-max/football-xg-model)
- Opta zone data: in the central penalty area, cross-headers 5,333 shots 27% on target 8% goals; other headers 858, 43%, 8%; footed shots from crosses 1,649, 29%, 11%; other footed shots 6,781, 37%, 16%. In the six-yard box: cross-headers 681, 39%, 27%; other headers 253, 58%, 43%; footed from crosses 248, 62%, 47%; other footed 714, 72%, 56% (leagues/seasons not captured) — [Cartilage Free Captain, Shot Matrix II](https://cartilagefreecaptain.sbnation.com/2013/11/15/5107438/shot-matrix-ii-pass-type-and-shot-type-or-heading-is-super-hard)

Own logistic models (SB-A, footed non-penalty non-free-kick shots; distance in metres from goal centre; angle = goal-mouth opening angle in radians; all other terms are 0/1 except defenders in cone, which is a count):

| Term | GOAL (n=29,136, mean 0.094, R2 0.219) | BLOCKED (mean 0.282) | ON TARGET given not blocked (n=20,920, mean 0.464) | GOAL given on target (n=9,709, mean 0.281) | ON TARGET, all shots (mean 0.333) |
|---|---|---|---|---|---|
| Intercept | -0.1692 | 0.0829 | 1.1101 | 0.7574 | 0.0507 |
| Distance (m) | -0.1132 | -0.0537 | -0.0594 | -0.0922 | -0.0331 |
| Opening angle (rad) | 1.8422 | -1.7736 | 1.1379 | 1.7928 | 1.5216 |
| Defenders in cone (each) | -0.3994 | 0.8375 | -0.3115 | 0.2031 | -0.7022 |
| Goalkeeper in cone | -0.6422 | 0.2470 | 0.0588 | -1.2071 | not fitted |
| Nearest defender under 1 m | -0.6518 | 0.3317 | -0.2539 | -0.4154 | -0.3632 |
| Nearest defender 1-2 m | -0.3737 | 0.4957 | -0.0529 | -0.1770 | -0.2738 |
| Under-pressure flag | 0.1842 | -0.0344 | -0.1032 | 0.2822 | -0.0588 |
| First-time shot | 0.0053 | -0.5155 | -0.3195 | 0.0433 | -0.0578 |
| Volley / half-volley / overhead | -0.4110 | -0.4544 | -0.7075 | -0.0851 | -0.4712 |
| Weak foot | -0.3287 | -0.0196 | -0.1864 | -0.2526 | -0.1550 |
| From through ball | 0.8948 | -1.1770 | 0.4672 | 0.7294 | 0.6196 |
| From cross | -0.2200 | 0.0552 | -0.4163 | not fitted | -0.3760 |
| From cutback | -0.0279 | 0.2674 | -0.0860 | not fitted | -0.1593 |
| One-on-one flag | 0.2653 | -2.9982 | 0.2558 | not fitted | 0.7974 |
| Open-goal flag | 0.5194 | -2.7614 | not fitted | 2.3842 | not fitted |
| Counter-attack | 0.2226 | -0.1062 | 0.0274 | 0.1593 | not fitted |
| Set-piece phase | -0.0884 | -0.0539 | -0.0340 | not fitted | not fitted |

- Table above — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Own header models (SB-A, n = 6,261). GOAL: intercept -0.2799; distance -0.1735; angle 1.1801; defenders in cone -0.3990; goalkeeper in cone -0.8338; nearest defender under 1 m -0.0550; under pressure -0.5903; from cross 0.0428; set-piece phase -0.1216. ON TARGET: intercept -1.7710; distance +0.0666; angle 1.2246; defenders in cone -0.3423; under pressure -0.3487; from cross -0.2018 — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)

Raw splits from the own analysis (SB-A, footed non-penalty non-free-kick shots unless stated):

- Nearest outfield defender, overall (n; on target / blocked / goal %): under 1 m 2,051: 37.5 / 24.7 / 12.1; 1-2 m 9,865: 33.7 / 32.7 / 9.8; 2-3 m 7,550: 33.7 / 29.3 / 9.2; 3-5 m 7,353: 32.5 / 24.8 / 8.2; over 5 m 2,891: 30.2 / 20.8 / 9.1 (confounded: close defenders occur near goal). Median nearest-defender distance by band 1.81 / 1.74 / 1.95 / 2.38 / 3.19 m — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Nearest defender within band (under 1 m / 1-2 m / 2-3 m / 3-5 m / over 5 m). 6-11 m: goal 14.8 / 22.3 / 30.9 / 32.4 / 38.2%; on target 36.4 / 44.3 / 52.2 / 58.5 / 60.3%; blocked 20.8 / 26.2 / 14.3 / 10.2 / 5.9%. 11-16.5 m: goal 14.0 / 11.1 / 13.8 / 15.0 / 20.5%; blocked 23.3 / 33.0 / 28.4 / 19.5 / 12.7%. 16.5-25 m: goal 3.1 / 4.3 / 4.3 / 4.3 / 5.5%; blocked 31.5 / 37.5 / 34.5 / 29.3 / 24.4% — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- StatsBomb under-pressure flag (21.7% of footed shots): on target 33.0% vs 33.4% without, blocked 29.5% vs 27.8%, goal 10.0% vs 9.2% overall; within 6-11 m: on target 40.7% vs 50.2%, blocked 25.5% vs 17.0%, goal 21.6% vs 26.7% — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Goalkeeper not inside the shot cone (4.1% of shots): 38.4% scored. One-on-one flag (5.2% of shots): on target 61.9%, blocked 1.2%, goal 24.7%. Open-goal flag (1.1%): 72.1% scored — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Body part (non-penalty, non-free-kick): head 17.4% of shots (on target 32.0%, off 57.3%, blocked 10.7%, goal 10.7%, goal per on-target 33.3%); right foot 51.1% (34.0 / 38.3 / 27.7 / 9.6); left foot 31.2% (32.3 / 38.8 / 28.9 / 8.9) — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- First-time shots are 40.7% of footed shots (85.7 / 73.4 / 50.2 / 34.3 / 20.2% by band): on target 33.2% vs 33.4% controlled, off 43.0% vs 35.4%, blocked 23.8% vs 31.1%, goal 12.8% vs 7.0%, on target of unblocked 43.6% vs 48.5%. Within band, on target first-time vs controlled: 6-11 m 43.9 vs 58.6%; 11-16.5 m 37.1 vs 43.9%; 16.5-25 m 23.9 vs 31.1%; over 25 m 17.0 vs 24.7% — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Technique (footed): normal 69.8% of shots (on target 35.2, off 34.4, blocked 30.4, goal 8.7%); half-volley 19.0% (28.3 / 46.4 / 25.4 / 9.8); volley 8.8% (28.6 / 50.8 / 20.6 / 12.2); lob 1.1% (46.2 / 49.4 / 4.5 / 20.5); overhead 0.8% (27.1 / 61.0 / 11.9 / 8.9); backheel 0.5%. Within 11-16.5 m: normal on target 45.8%, goal 15.3%; half-volley 30.8%, 9.2%; volley 30.4%, 10.3%. Within 16.5-25 m: normal 31.3%, 4.5%; half-volley 19.7%, 3.4%; volley 17.0%, 3.5% — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Weak foot (foot preference inferred from each player's passes: at least 50 footed passes and at least 60% with one foot): 22.1% of footed shots are with the weak foot (27-28% inside 16.5 m, 22.6% at 16.5-25 m, 11.6% beyond 25 m). Within band, weak vs strong: 6-11 m on target 43.2 vs 49.9%, goal 21.9 vs 27.0%; 11-16.5 m on target 36.7 vs 41.9%, goal 10.4 vs 14.6%; 16.5-25 m goal 3.4 vs 4.6%; over 25 m goal 0.7 vs 1.5% — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Assist type (footed; n, share, on target / blocked / goal %): through ball 1,232, 4.1%, 66.5 / 5.5 / 30.7; cross 2,412, 8.1%, 34.9 / 23.1 / 16.5; cutback 677, 2.3%, 31.0 / 35.3 / 14.3; other pass 17,291, 58.2%, 33.3 / 29.1 / 6.7; unassisted 8,086, 27.2%, 28.0 / 30.6 / 9.1. Within 11-16.5 m (on target / goal %): through ball 68.2 / 31.2; cross 27.0 / 8.4; cutback 27.3 / 9.9; other pass 43.3 / 12.6; unassisted 33.6 / 11.2 — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Shot after the shooter beat a man (a completed take-on by the shooter in the run-up; 11.1% of non-first-time footed shots): on target 40.4% vs 32.5%, blocked 28.5% vs 31.5%, goal 10.7% vs 6.5%. Within 11-16.5 m: on target 49.6% vs 42.8%, blocked 25.9% vs 31.6%, goal 16.9% vs 13.7%; within 16.5-25 m: on target 34.9% vs 30.6%, goal 4.7% vs 4.2% — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Shooter running speed, event-data proxy (average speed of the shooter's last carry before a non-first-time footed shot; n = 17,004; quantiles 10/25/50/75/90% = 1.76 / 2.89 / 4.35 / 5.96 / 7.50 m/s). By speed (under 1.5 / 1.5-3 / 3-4.5 / 4.5-6 / over 6 m/s): on target 28.7 / 30.3 / 31.8 / 34.3 / 37.2%; blocked 37.0 / 35.3 / 32.4 / 30.1 / 26.5%; goal 6.6 / 5.8 / 5.6 / 7.3 / 8.0%; on target of unblocked 45.6 / 46.8 / 47.1 / 49.1 / 50.6%. Within 11-16.5 m: on target 31.8 / 34.8 / 39.3 / 48.6 / 54.9%; blocked 43.6 / 40.9 / 34.1 / 25.4 / 20.5%; goal 9.3 / 10.5 / 11.9 / 16.7 / 18.4%. Within 16.5-25 m: on target 27.7 / 28.3 / 31.4 / 30.9 / 34.9%; goal 4.3 / 3.6 / 4.0 / 4.5 / 5.0% — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Phase of play (non-penalty, non-free-kick, share of shots and goal %): regular play 35.1% (9.8%); from throw-in 18.7% (8.7%); from free kick 17.2% (9.9%); from corner 17.1% (on target 25.2%, goal 8.5%); counter-attack 4.8% (on target 46.5%, blocked 20.3%, goal 15.6%); from goal kick 4.0%; from keeper 1.8%; from kick-off 1.2% — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Shooter control time (footed): first-time 40.7%; under 1 s 12.5%; 1-2 s 22.2%; 2-4 s 16.5%; 4 s or more 7.8%; goal rate 12.8 / 9.5 / 6.7 / 5.6 / 5.4% — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)

### Inferences
- Converted to odds ratios from the own GOAL model: each defender in the cone 0.67; goalkeeper in cone 0.53; nearest defender under 1 m 0.52, 1-2 m 0.69; volley/half-volley 0.66; weak foot 0.72; through ball 2.45; cross 0.80; counter-attack 1.25; each extra metre 0.893 (about 10% lower odds per yard, against the roughly 15% per yard reported for Pollard et al.'s World Cup samples).
- The StatsBomb under-pressure flag has a positive coefficient for goals once defender distance and cone count are included, so it should not be used as the pressure variable; the geometric measures (nearest defender distance, defenders in cone) carry the effect.
- Event data show no accuracy penalty for shooting while moving fast: on-target share of unblocked shots rises slightly with carry speed (45.6% to 50.6%). This is almost certainly selection (fast carries happen in open space and on counter-attacks), not evidence that running improves accuracy; it does mean a large running-speed penalty is not supported by match data.
- First-time shots trade a lower block rate (about 7 points lower) for a lower on-target rate once unblocked (about 5 points lower overall and 7-15 points lower within a distance band); their higher goal rate overall (12.8% vs 7.0%) is a location effect (they are taken much closer to goal).
- The secondary-source statement that scoring probability doubles with more than 1 m of space is consistent in direction with the own model (odds ratio 0.52 for a defender within 1 m), but the within-band tables show the effect is strong only inside about 11 m.

### Gaps
- Exact logistic coefficients of Pollard & Reep 1997, Pollard, Ensum & Taylor 2004 and Ensum et al. 2005 were not found in any open source (papers are paywalled or out of print); only odds-ratio style summaries from secondary sources.
- Fairchild et al. 2018 coefficients were not retrieved; the only detail found is that the study used 1,115 non-penalty shots from 99 MLS matches (via Anzer & Bauer's literature review).
- Anzer & Bauer publish no numeric effect size for shooter speed or pressure (only SHAP plots); Lucey et al. publish no coefficients.
- True shooter speed at the moment of the shot (tracking data) is not available in open data; the carry-speed figures above are a coarse proxy and only exist for shots preceded by a carry.
- StatsBomb's own freeze-frame xG model coefficients are not public.

## 5. Shot rate relative to possession: per possession, per final-third entry, per penalty-area entry, timing

### Takeaway
A team has roughly 85-100 possessions per match; about 54% reach the final third, 16-19% reach the penalty area and 11.5-13% contain a shot, with about 1.3% ending in a goal. About 48% of possessions that reach the box produce a shot, there are about 0.85 shots per successful box entry (0.35 per attempted entry) and 0.25 per successful final-third entry, and the shot usually comes fast: median 5.2 s after first entering the final third and 0.7 s after entering the box, with about 30% of shots being the first action inside shooting range.

### Cited Findings

Own analysis using StatsBomb possession sequences (a possession ends when the other team gains control or play restarts):

| Metric (per team) | SB-A big-5 2015/16 | SB-B internationals | SB-C era (club-biased) |
|---|---|---|---|
| Possessions per match | 97.5 | 83.9 | 99.7 |
| Possessions with 3 or more on-ball events | 85.6 | 74.3 | 87.1 |
| Share reaching final third | 54.4% | 55.5% | 53.1% |
| Share reaching within 25 m of goal | 22.5% | 25.5% | 22.1% |
| Share reaching penalty area | 16.5% | 19.2% | 16.0% |
| Share containing a non-penalty shot | 11.55% | 12.96% | 10.84% |
| Share ending in a goal | 1.29% | 1.41% | 1.59% |
| Box possessions that contain a shot | 48.0% | 49.2% | 46.4% |
| Successful final-third entries (pass or carry) per match | 48.0 | 48.5 | 54.4 |
| Attempted final-third entries per match | 74.7 | 69.1 | 79.9 |
| Successful box entries (pass or carry) per match | 14.4 | 14.7 | 14.9 |
| Attempted box entries per match | 34.9 | 32.5 | 33.9 |
| Non-penalty shots per successful box entry | 0.848 | 0.813 | 0.777 |
| Non-penalty shots per attempted box entry | 0.350 | 0.369 | 0.342 |
| Non-penalty shots per successful final-third entry | 0.254 | 0.247 | 0.214 |
| Non-penalty shots per attempted final-third entry | 0.163 | 0.173 | 0.145 |

- Table above — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- SB-A detail: of possessions reaching the final third, 21.2% contain a shot and 30.3% reach the box; of possessions reaching within 25 m, 43.6% contain a shot; successful box entries are 9.6 by pass and 4.8 by carry per team per match; open-play only: 27.2 attempted and 12.0 successful box entries per team per match; 487.7 passes and 12.5 crosses per team per match; 1.084 shots per possession that has at least one shot — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Share of possessions containing a shot by how the possession started (SB-A): corner 34.9%; counter-attack 28.7%; free kick 15.5%; regular play 10.1%; throw-in 8.7%; goal kick 5.2% — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Timing of the first shot in a possession (SB-A, possessions not starting from a set piece), 10/25/50/75/90th percentile: from first entering the final third 0.9 / 2.6 / 5.2 / 11.1 / 24.0 s (mean 9.6 s); from first entering a 25 m radius of goal 0 / 0 / 1.1 / 2.8 / 7.7 s (29.0% of shots are the first event in that zone); from entering the box 0 / 0 / 0.7 / 2.0 / 5.6 s (31.7% first event); passes in the possession before the shot 1 / 2 / 4 / 8 / 13; possession duration before the shot 6.8 / 11.0 / 18.1 / 30.3 / 46.4 s — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Shooter's own time on the ball before shooting (footed shots, SB-A): 40.7% first-time; for the rest, 10/25/50/75/90th percentile 0.78 / 1.07 / 1.67 / 2.9 / 4.47 s; carry distance before the shot median 7.0 m (interquartile range 3.7-13.0 m) — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Premier League early 2024-25 (Opta): Tottenham had the most penalty-area entries by pass or carry, 49.5 per game, and the league's lowest 0.32 shots per entry, 0.028 xG per entry and 0.018 xG per final-third entry — [Opta Analyst](https://theanalyst.com/articles/tottenham-problems-chances-created)
- Copa do Brasil 2019: 3,327 final-third entries in 30 matches; about 11.7% of the 1,480 analysed entries ended in a shot — [Retos journal](https://www.revistaretos.org/index.php/retos/article/download/88750/65775/306865)
- Premier League and La Liga 2017/18: 4,971 possessions in 20 matches (about 124 per team per match under that study's definition); 14.6% of ball recoveries led to a shot in the Premier League — [Science and Medicine in Football 2020](https://www.tandfonline.com/doi/abs/10.1080/24733938.2020.1722319)
- Roughly 1% of attacking plays and 10% of shots end in a goal (statement in the introduction, citing Pollard & Reep 1997, Tenga et al. 2010 and Lucey et al. 2014) — [Anzer & Bauer 2021](https://pmc.ncbi.nlm.nih.gov/articles/PMC8056301/)

### Inferences
- The Opta "0.32 shots per penalty-area entry" for one team is on the scale of my "per attempted entry" figure (0.35), not the "per successful entry" figure (0.85); Opta's 49.5 entries per game for a single team is far above my 14.4 successful entries per team, so Opta's entry count evidently uses a wider definition (probably every pass or carry into the area, including unsuccessful ones and touches already near the area). Use one definition consistently.
- Possession counts depend heavily on definition (84-100 per team in StatsBomb sequences, about 124 in the 2017/18 study); the more robust targets are the conditional ones: about half of box possessions produce a shot, and about one in five final-third possessions do.
- A simulation in which attackers routinely hold the ball for several seconds inside shooting range before shooting would not match real behaviour: half of shots come within about 1 s of the ball first entering a 25 m radius and within 0.7 s of entering the box.

### Gaps
- Touches taken inside the box or inside shooting range before a shot could not be measured (the data records events, not touches); the control-time and first-time figures are the nearest substitute.
- No published league-wide figure was found for the share of penalty-area entries that end in a shot; the only published value is the single-team Opta figure.
- No possession-level data for 2005-2012 was found beyond the club-biased sample.

## 6. Physical dispersion of shots: kicking accuracy studies and angular error

### Takeaway
Laboratory kicking studies put the mean miss distance of experienced players at about 29-46 cm from 6 m when aiming for accuracy and 41-60 cm at maximal speed (about 2.8-5.7 degrees of mean radial error, or roughly 2.2-4.5 degrees per axis as my conversion), with side-foot kicks about 30-40% more accurate than full-instep kicks and accuracy-oriented kicks struck at 82-86% of maximum speed. Match shots are far more dispersed: unblocked footed shots from beyond 11 m have a horizontal standard deviation of about 10-13 degrees around the goal-centre direction, and only 71%, 59% and 47% of them fall between the posts in the 11-16.5, 16.5-25 and over-25 m bands.

### Cited Findings

Laboratory studies:

- Sterzing et al. 2009: 19 experienced male players, stationary ball, 6 m from the target, 36 kicks each. Mean distance from the bull's-eye (cm), maximum-velocity task / maximum-accuracy task: full instep 59.51 (SD 14.04) / 45.93 (SD 9.90); inner instep 50.85 / 39.65; side foot 40.53 / 28.83. Ball speed (km/h), max task / accuracy task: full instep 103.16 / 87.76; inner instep 100.75 / 82.99; side foot 89.79 / 77.38. Accuracy-task speed was 85% (full instep), 82% (inner instep) and 86% (side foot) of maximum. Within-player variability across six kicks was low for speed (coefficient of variation 0.03-0.05) and high for accuracy (0.55-0.63) — [Sterzing et al. 2009, ISBS proceedings](https://ojs.ub.uni-konstanz.de/cpa/article/download/3241/3043/0)
- Hunter et al. 2018: 20 experienced (semi-professional) players, 8,466 kicks at a high and a low target, side-foot and instep, at 40-100% of maximum speed; variance of both horizontal and vertical error increases as a power function of ball speed; side-foot kicks are more accurate than instep kicks; kicks at a low target are more precise than at a high target; the centre of the dispersion shifts with speed; right-footed kickers tend to miss low-left or high-right (errors are correlated along a diagonal) — [Hunter et al. 2018, Journal of Biomechanics](https://www.sciencedirect.com/science/article/abs/pii/S0021929018301556)
- U19 players (n = 20): best instep kick 108.8 +/- 7.5 km/h; mean distance from target centre 62.6 +/- 28.3 cm in the best trials; best-to-worst spread 6.1% for speed but 56.8% for accuracy; the most accurate kicks were at 90-102 km/h, about 80-90% of maximum speed (youth population; target distance not captured) — [Journal of Physical Education and Sport 2016](https://efsupit.ro/index.php/jpes/article/view/3803)
- Andersen & Dorge 2011: maximum ball speed 28.60-34.48 m/s; when accuracy is required players kick at about 85% of maximum speed — [Scandinavian Journal of Medicine & Science in Sports](https://onlinelibrary.wiley.com/doi/full/10.1111/j.1600-0838.2009.01024.x)
- Women, Swedish first league: instep ball speed falls to 73-96% of maximum when accuracy is prioritised (female population) — [Carlsson et al. 2018, JSSM](http://jssm.org/volume17/iss1/cap/jssm-17-74.pdf)
- Fatigue, 24 semi-professional men, 11 m, 1 x 1 m target: fatigue reduced ball velocity after the first circuit but did not change accuracy (mean radial error, p = 0.76) — [Ferraz et al., PMC6834994](https://pmc.ncbi.nlm.nih.gov/articles/PMC6834994/)
- Fatigue meta-analysis (35 studies, 733 players, 31 meta-analysed): fatigue lowers ball velocity (Hedges g = -0.589, 95% CI -0.789 to -0.388) and lowers accuracy by a smaller amount (g = -0.265, 95% CI -0.449 to -0.081), both rated low certainty; the accuracy loss is largest after exhaustive general exercise (g = -0.752) and absent after soccer-specific exercise protocols (g = +0.113, not significant); the velocity loss is larger under "maximum speed" instructions (g = -0.887) than under combined speed-and-accuracy instructions (g = -0.405) — [meta-analysis, PMC13364601](https://pmc.ncbi.nlm.nih.gov/articles/PMC13364601/)
- Fatigue in female players: velocity fell significantly, the accuracy drop was not significant (female population) — [PLOS One 2020](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0227214)
- Youth players (n = 13): lower kicking speed gives lower mean radial error (youth population) — [Facta Universitatis](https://casopisi.junis.ni.ac.rs/index.php/FUPhysEdSport/article/view/4588)

Match-data dispersion, own analysis (SB-A; unblocked, non-deflected footed shots, penalties and direct free kicks excluded). Horizontal deviation is the angle between the actual shot direction (start to recorded end point) and the direction to the centre of the goal:

| Band | n | mean distance | goal half-angle | SD of horizontal deviation | median abs deviation | 90th pct abs deviation | within posts % | under bar % | both % |
|---|---|---|---|---|---|---|---|---|---|
| 0-6 m | 586 | 4.7 m | 37.9 deg | 33.3 deg | 22.2 deg | 56.4 deg | 85.8 | 88.6 | 76.8 |
| 6-11 m | 2,460 | 8.9 m | 19.1 deg | 21.0 deg | 11.6 deg | 34.8 deg | 75.0 | 83.0 | 63.8 |
| 11-16.5 m | 4,749 | 13.9 m | 11.8 deg | 12.9 deg | 7.8 deg | 20.7 deg | 70.7 | 81.5 | 60.5 |
| 16.5-25 m | 7,339 | 20.7 m | 8.6 deg | 10.9 deg | 7.0 deg | 17.3 deg | 58.7 | 70.1 | 45.5 |
| >25 m | 4,308 | 29.1 m | 6.6 deg | 10.4 deg | 7.2 deg | 16.8 deg | 47.3 | 62.2 | 32.2 |

- Table above — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Miss type among the same shots, wide only / high only / both wide and high (%): 0-6 m 11.8 / 9.0 / 2.4; 6-11 m 19.2 / 11.2 / 5.8; 11-16.5 m 21.0 / 10.3 / 8.2; 16.5-25 m 24.7 / 13.2 / 16.7; over 25 m 29.9 / 15.1 / 22.7 — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Elevation angle of the same shots, median / 90th percentile: 11.9 / 38.9 deg; 7.3 / 26.5 deg; 3.8 / 18.1 deg; 3.3 / 13.6 deg; 2.9 / 10.7 deg. Angle to the crossbar from the mean distance in each band: 27.6, 15.3, 9.9, 6.7, 4.8 deg — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Lateral position where the shot line crosses the goal line, absolute offset from goal centre in metres (posts are at 3.66 m), 25th / 50th / 75th / 90th percentile: 0-6 m 1.01 / 2.01 / 2.83 / 4.39; 6-11 m 1.19 / 2.29 / 3.66 / 5.50; 11-16.5 m 1.19 / 2.50 / 4.21 / 6.13; 16.5-25 m 1.43 / 2.95 / 5.30 / 7.96; over 25 m 1.83 / 4.21 / 6.77 / 9.60. Recorded end height (m; bar at 2.44 m), 50th / 75th / 90th percentile: 0.73 / 1.46 / 2.56; 0.82 / 1.74 / 3.93; 0.73 / 1.83 / 4.21; 1.10 / 3.47 / 5.12; 1.46 / 4.21 / 5.49; 21-33% of shots in each band end below 0.3 m — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Same measure by context, within-posts % by band (0-6 / 6-11 / 11-16.5 / 16.5-25 / >25 m): controlled and unpressured 84.8 / 85.3 / 75.8 / 62.2 / 48.8; first-time 85.8 / 71.8 / 67.8 / 54.3 / 40.8. Under-bar %: controlled and unpressured 92.4 / 92.5 / 87.3 / 73.7 / 63.1; first-time 88.0 / 79.8 / 76.3 / 63.8 / 56.4 — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Direct free kicks (unblocked): 16.5-25 m within posts 78.1%, under bar 54.2%; over 25 m within posts 71.4%, under bar 60.3%. Headers (unblocked): within posts 72.9 / 62.1 / 53.0% and under bar 66.9 / 67.8 / 74.2% for 0-6 / 6-11 / 11-16.5 m — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)

### Inferences
- est. Converting Sterzing's mean radial errors at 6 m to angles (arctan of error / 6 m): full instep 5.7 deg at maximum speed and 4.4 deg in the accuracy task; inner instep 4.8 and 3.8 deg; side foot 3.9 and 2.8 deg. If errors are roughly circular and unbiased, the per-axis standard deviation is the mean radial error divided by 1.25: about 4.5 / 3.5 deg (full instep), 3.9 / 3.0 deg (inner instep), 3.1 / 2.2 deg (side foot). These are my conversions, for stationary-ball kicks by experienced but not elite players.
- est. "Equivalent" angular standard deviations for match shots, assuming the shooter aims at the centre of the goal and errors are normal (sigma = goal half-angle / inverse-normal of (1 + p)/2, where p is the within-posts share). Horizontal, all unblocked footed shots by band: 25.8 / 16.6 / 11.2 / 10.5 / 10.4 deg; vertical (against the bar angle): 22.9 / 16.0 / 11.1 / 12.7 / 15.4 deg. Controlled and unpressured: horizontal 27.8 / 11.8 / 9.4 / 9.5 / 9.9 deg; vertical 19.7 / 10.3 / 8.6 / 10.5 / 14.3 deg. First-time: horizontal 25.6 / 18.4 / 12.6 / 12.1 / 12.7 deg; vertical 23.4 / 18.5 / 14.1 / 19.4 / 29.8 deg. Under-pressure flag: horizontal 25.2 / 18.0 / 12.3 / 11.6 / 10.5 deg. Direct free kicks: horizontal 6.6 deg (16.5-25 m) and 5.9 deg (over 25 m). Headers: horizontal 33.0 / 24.4 / 19.9 deg. These are estimates from my own data under a stated assumption; because real shooters aim towards the corners (48% of on-target shots finish within a yard of a post), they overstate pure execution error and should be read as "aim spread plus execution error".
- The match-shot spread beyond 11 m (about 9.5-10.5 deg even when controlled and unpressured) is 2-3 times the laboratory execution error (about 3.5-4.5 deg per axis for an instep kick). The direct free-kick figure (about 6-6.6 deg, dead ball, no pressure, aiming near a post or over a wall) sits between the two and is the best available match-based estimate of execution error for a set ball.
- First-time shots add roughly 3 deg of horizontal spread and 4-9 deg of vertical spread relative to controlled, unpressured shots at the same distance; the vertical component degrades much more than the horizontal one.
- Inside 11 m the equivalent-sigma method breaks down (shooters deliberately aim away from the keeper and the goal half-angle is very large), so the within-posts and under-bar percentages are the safer targets there.
- A speed-accuracy rule consistent with the literature: accuracy-oriented shots are struck at about 82-86% of maximum speed; error grows faster than linearly with speed (power function of speed per Hunter et al.); side-foot placement error is about two thirds of full-instep error at matched intent (Sterzing: 28.8 vs 45.9 cm).
- Fatigue should mainly reduce shot power, with only a small accuracy penalty (meta-analytic effect on accuracy less than half the effect on velocity, and not detectable after soccer-specific fatigue protocols).

### Gaps
- The numeric power-function parameters and the standard deviations in centimetres from Hunter et al. 2018 (the best source for a speed-dependent two-dimensional error model) could not be obtained; only the abstract and introduction are open.
- No study was found that measures kicking accuracy in degrees or centimetres for a moving ball struck while the kicker is running at match speed, or under defensive pressure; the only evidence is the match-data proxy above.
- No accuracy study at typical long-shot distances (20-30 m) with professional players was found; laboratory distances were 6 m and 11 m.
- StatsBomb end locations for saved shots are recorded where the keeper met the ball, so the direction is reliable but end heights are understated for shots saved before the goal line.

## 7. Headers at goal: share of shots, on-target share, conversion, typical distance

### Takeaway
Headers are about 16-18% of non-penalty shots (about 4 per match for both teams in the Premier League), taken from a mean of about 9 m (80% between 5.8 and 12.7 m), with about 32% on target, 57% off target, only 11% blocked and about 10-11% scored. Their conversion collapses with distance much faster than for footed shots: 28% inside 6 m, 10% at 6-11 m and 3% at 11-16.5 m, and a header on target is scored 70%, 33% and 11% of the time in those bands against 78%, 53% and 33% for footed shots.

### Cited Findings
- SB-A (big-5 2015/16): 6,261 headers = 16.5% of non-penalty shots; mean distance 9.1 m, median 8.9 m, 10th-90th percentile 5.8-12.7 m; on target 32.0%, off target 57.3%, blocked 10.7%, goal 10.7%, goal per on-target header 33.3%; headers are 18.6% of goals; 43.4% of headers come directly from crosses and 65.8% occur in corner or free-kick phases — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- SB-B internationals: headers 18.4% of non-penalty shots, mean distance 8.99 m, on target 29.2%, blocked 14.0%, goal 10.2%. SB-C era sample: 13.6%, on target 33.2%, goal 11.4% — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)

Headers by distance band, SB-A:

| Band | n | share of headers | on % | off % | blocked % | goal % | goal per on-target % |
|---|---|---|---|---|---|---|---|
| 0-6 m | 735 | 11.7 | 40.7 | 53.1 | 6.3 | 28.3 | 69.6 |
| 6-11 m | 4,051 | 64.7 | 30.8 | 57.8 | 11.4 | 10.1 | 32.9 |
| 11-16.5 m | 1,420 | 22.7 | 30.3 | 58.5 | 11.3 | 3.4 | 11.2 |
| 16.5-25 m | 55 | 0.9 | too few | too few | too few | too few | too few |

- Table above — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Headers directly from crosses (43.2-43.4% of headers): on target 31.9%, goal 11.6% (SB-A) — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Unblocked headers: within the posts 72.9 / 62.1 / 53.0% and under the bar 66.9 / 67.8 / 74.2% in the 0-6 / 6-11 / 11-16.5 m bands (footed shots at the same distances: within posts 85.8 / 75.0 / 70.7%, under bar 88.6 / 83.0 / 81.5%) — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Own header goal model (SB-A, n = 6,261): logit = -0.2799 - 0.1735 x distance(m) + 1.1801 x opening angle(rad) - 0.3990 x defenders in cone - 0.8338 x goalkeeper in cone - 0.0550 x defender within 1 m - 0.5903 x under pressure + 0.0428 x from cross - 0.1216 x set-piece phase — [StatsBomb open data, own analysis](https://github.com/statsbomb/open-data)
- Premier League headed goals / headed shots / headed shots on target: 2019/20 138 / 1,391 / 497; 2020/21 170 / 1,428 / 546; 2021/22 164 / 1,390 / 525; 2022/23 166 / 1,482 / 563; 2023/24 203 / 1,507 / 582; conversion 9.90%, 11.90%, 11.79%, 11.20%, 13.47%; headers were 16.3% of goals in 2023/24 — [premierleague.com](https://www.premierleague.com/en/news/4029745)
- Premier League: 4.0 headed attempts per game on average since 2003-04 — [Opta Analyst](https://theanalyst.com/articles/numbers-behind-premier-league-goal-explosion); 4.0 headed shots and 1.6 on target per game in 2023-24 — [Opta Analyst](https://theanalyst.com/2024/10/premier-league-fewer-headed-goals-2024-25)
- Premier League 2022-23: footed shots converted at 11.1%, headers at 9.6% — [Opta Analyst](https://theanalyst.com/articles/chances-created-headers-more-valuable-than-you-think)
- Big-5 leagues 2012/13 (Opta): 34% of headers and 33% of footed shots were on target; headers were scored 12% of the time against 9% for footed shots overall, but location explains this: inside the six-yard box footed shots converted about 40% against under 25% for headers (fewer than 40% of those headers on target); in the central box beyond six yards 20% against 10%; about 95% of headers came from the central box zones — [StatsBomb blog archive (Trainor)](https://blogarchive.statsbomb.com/articles/soccer/how-do-headers-compare-to-shots/)
- Big-5 leagues 2013/14-2016/17: headers are 15.7% of shots; header coefficient -1.054 in the goal logit (odds ratio 0.35 at equal distance and angle) — [Brechot & Flepp 2020](https://journals.sagepub.com/doi/full/10.1177/1527002519897962)
- Bundesliga and 2. Bundesliga 2013/14-2019/20: 18,748 headers among 105,627 shots (17.7%) — [Anzer & Bauer 2021](https://pmc.ncbi.nlm.nih.gov/articles/PMC8056301/)
- Preprint sample (league not captured): headers were 24.3% of 3,957 attempts (961; 11.0% scored); header mean distance 11.3 yards (10.3 m; median 11.2 yards, SD 3.92) against 22.0 yards (20.1 m; median 20.8, SD 8.77) for other shots — [arXiv 1702.05662](https://arxiv.org/html/1702.05662v4)
- Opta zone data: cross-headers in the central penalty area 5,333 shots, 27% on target, 8% goals; in the six-yard box 681 shots, 39% on target, 27% goals (leagues/seasons not captured) — [Cartilage Free Captain, Shot Matrix II](https://cartilagefreecaptain.sbnation.com/2013/11/15/5107438/shot-matrix-ii-pass-type-and-shot-type-or-heading-is-super-hard)

### Inferences
- est. Premier League 2019/20-2023/24 on-target share of headers from the counts above: 35.7%, 38.2%, 37.8%, 38.0%, 38.6%; these are Opta-definition figures and run a few points above the StatsBomb 32%, in line with Opta including last-line blocks and possibly classifying some efforts differently.
- est. Headed shots per match from the same counts: 3.66, 3.76, 3.66, 3.90, 3.97 for both teams, i.e. about 14-15% of roughly 26-27 Opta shots per match.
- Headers should be modelled with a low block rate (6-11%), a high off-target rate (53-58% at every distance), on-target share nearly flat with distance (41% inside 6 m, about 30% beyond) and a goal-per-on-target rate that falls steeply (70 / 33 / 11%), because headed attempts lose speed quickly with distance.
- Opposition pressure matters more for headers than for footed shots in the own models (under-pressure coefficient -0.59 for header goals against +0.18 for footed goals).

### Gaps
- No league-wide header data for 2005-2012 was found beyond Opta's "4.0 headed attempts per game on average since 2003-04"; the era sample (13.6% headers) is biased by one team whose style produced few headers.
- No published table of header outcomes by metric distance was found; the band table is my own computation.
- Ball speed of headed attempts in matches (needed to model the keeper's reaction) was not found.
