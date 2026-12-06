import csv,sys,statistics as st
# Per-band summary of the per-shot keeper rows. Usage: shots.py <file>...
bands=[(0,6,'0-6'),(6,11,'6-11'),(11,16.5,'11-16.5'),(16.5,25,'16.5-25'),(25,99,'25+')]
for path in sys.argv[1:]:
    rows=list(csv.DictReader(open(path)))
    print(f"\n{path.split('/')[-1]}  shots={len(rows)}")
    print(f"{'band':9s}{'state':10s}{'n':>5s}{'depth':>7s}{'p90':>6s}{'max':>6s}{'frac':>6s}{'offbis':>7s}{'mov>1':>7s}{'adv>1':>7s}{'ret>1':>7s}{'onT':>5s}{'save%':>7s}{'goal/sh':>8s}")
    for lo,hi,name in bands:
        for state in ['all','set','one_v_one','recover','race','other']:
            r=[x for x in rows if lo<=float(x['shot_dist_m'])<hi and (state=='all' or x['state']==state)]
            if len(r)<5: continue
            dep=sorted(float(x['depth_m']) for x in r)
            on=[x for x in r if x['on_target']=='1']
            sv=sum(1 for x in on if x['outcome']=='save'); gl=sum(1 for x in r if x['outcome']=='goal')
            glon=sum(1 for x in on if x['outcome']=='goal')
            mov=sum(1 for x in r if float(x['speed_mps'])>1)/len(r)
            adv=sum(1 for x in r if float(x['radial_mps'])>1)/len(r)
            ret=sum(1 for x in r if float(x['radial_mps'])<-1)/len(r)
            savepct=(len(on)-glon)/len(on)*100 if on else float('nan')
            print(f"{name:9s}{state:10s}{len(r):5d}{st.mean(dep):7.2f}{dep[int(len(dep)*0.9)]:6.2f}{dep[-1]:6.2f}{st.mean(float(x['frac_of_dist']) for x in r):6.2f}{st.mean(float(x['off_bisector_m']) for x in r):7.2f}{mov*100:6.0f}%{adv*100:6.0f}%{ret*100:6.0f}%{len(on):5d}{savepct:6.0f}%{gl/len(r):8.2f}")
    # set vs moving outcome on target inside 16.5
    on=[x for x in rows if x['on_target']=='1' and float(x['shot_dist_m'])<16.5]
    for lab,sel in [('still (<=1 m/s)',lambda x: float(x['speed_mps'])<=1),('moving (>1 m/s)',lambda x: float(x['speed_mps'])>1)]:
        r=[x for x in on if sel(x)]
        if r: print(f"  on target inside 16.5 m, keeper {lab}: n={len(r)}, not a goal {100*sum(1 for x in r if x['outcome']!='goal')/len(r):.0f}%")
    cue=[int(x['cue_lead_ticks']) for x in rows if int(x['cue_lead_ticks'])>=0]
    print(f"  shots with a spread cue on the keeper: {len(cue)} of {len(rows)}; cue lead ticks median {st.median(cue) if cue else 'n/a'}")
    if rows and 'windup_ticks' in rows[0]:
        # Shots struck after a wind-up the keeper could read (the tick before the strike).
        wu=[x for x in rows if int(x['windup_ticks'])>0 and float(x['shot_dist_m'])<31]
        print(f"  shots inside 31 m with a wind-up: {len(wu)} of {sum(1 for x in rows if float(x['shot_dist_m'])<31)}; wind-up ticks median {st.median(int(x['windup_ticks']) for x in wu) if wu else 'n/a'}")
        if wu:
            print(f"    keeper under 1 m/s at the strike: {100*sum(1 for x in wu if float(x['speed_mps'])<=1)/len(wu):.0f}%; still for 6 ticks or more: {100*sum(1 for x in wu if int(x['still_ticks'])>=6)/len(wu):.0f}%; mean speed {st.mean(float(x['speed_mps']) for x in wu):.2f} m/s")
        nw=[x for x in rows if int(x['windup_ticks'])==0 and float(x['shot_dist_m'])<31]
        if nw:
            print(f"  shots inside 31 m with no wind-up (first-time strikes, headers): {len(nw)}; keeper under 1 m/s: {100*sum(1 for x in nw if float(x['speed_mps'])<=1)/len(nw):.0f}%")
