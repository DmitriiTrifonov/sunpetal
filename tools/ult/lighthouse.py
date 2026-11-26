"""The lighthouse's spiral turns (data/ult/lighthouse_turn.tsv, read by nativewalk::lighthouse_zones).
sunpetal-ee Y-62 (F-279, out/y62/turns.tsv): on PS2 the spiral is one room (R11 #5) with var 0x6002[0] = turn 1..13; on DS
it is map A82 with the real height, the turn by the hero's y with a hysteresis (up at ~75 % of a ramp, down at ~55 %).
Map A63 (the tower's bottom and grounds) is the state after #34, turn 0 here ('ground'). The top platform (#39/#40) is
left to data/ult/zone_trigger.tsv (event zones 3..5 the turn 13 turns on). Camera zones are kept in the table, the
runtime does not follow them yet.
lighthouse_turn.tsv rows: turn, up (DS y to go to turn+1), down (DS y to go to turn-1), kind, zone, on: the state of a turn
coming in (the state after going up to it). lighthouse_step.tsv rows: from, to, event, kind, zone, on: what the event of
a step writes (out/y62/predict.tsv, live 914/914): going down also turns the upper zones off, and turn 1 differs up and
down, so a step is that event's own writes, not the next turn's state. #33 is grounds->1 (0->1), #34 is 1->grounds."""
import csv,os
Y=os.path.expanduser('~/Developer/games/sunpetal-ee/out/y62/turns.tsv')
def rng(s):
    out=[]
    for p in s.split(','):
        if p in ('','-'): continue
        a,_,b=p.partition('-')
        out+=range(int(a),int(b or a)+1)
    return out
rows=[]
for r in csv.DictReader(open(Y),delimiter='\t'):
    if r['turn']=='top': continue
    t=0 if r['turn']=='ground' else int(r['turn'])
    up=r['switch_up_ds_y'] if r['switch_up_ds_y'] not in ('','-') else '-'
    dn=r['switch_down_ds_y'] if r['switch_down_ds_y'] not in ('','-') else '-'
    for kind in ('hit','height','event','camera'):
        for on in ('on','off'):
            for z in rng(r[f'{kind}_{on}']):
                rows.append((t,up,dn,kind,z,1 if on=='on' else 0))
open('data/ult/lighthouse_turn.tsv','w').write('turn\tup\tdown\tkind\tzone\ton\n'+''.join('\t'.join(map(str,x))+'\n' for x in rows))
print('rows',len(rows),'turns',len({x[0] for x in rows}))
P=os.path.expanduser('~/Developer/games/sunpetal-ee/out/y62/predict.tsv')
st=set()
for r in csv.DictReader(open(P),delimiter='\t'):
    e=int(r['event'])
    if e in (39,40): continue
    a,b={33:(0,1),34:(1,0)}.get(e,(int(r['before']),int(r['after'])))
    st.add((a,b,e,r['kind'],int(r['zone']),int(r['final'])))
st=sorted(st)
open('data/ult/lighthouse_step.tsv','w').write('from\tto\tevent\tkind\tzone\ton\n'+''.join('\t'.join(map(str,x))+'\n' for x in st))
print('steps',len({x[:2] for x in st}),'rows',len(st))
