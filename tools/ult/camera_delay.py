"""The camera's ease (data/ult/camera_delay.tsv, read by nativewalk -> nativecam::set_delay).
sunpetal-ee Y-66 (F-284, out/y66/delay_rate.tsv): CameraMgr.SetDelayRate / SetDelayEnabled, all constants. The rate is one for the
game: 0.1 at the game task's start, then only SetDelayRate changes it (a room or a zone keeps it). Enabled is also set by entering a
camera zone (its save bit 1). Live R01 walk 0.0004/1, R03 0.1/0, no change unexplained.
Rows: when (room: the room's init event, key SCENE#ROOM; zone: an event zone, key SCENE#ROOM#EVENT; scene: a story event, key the DS
scene, high/medium only), kind (rate|enabled), value — the last write of the event (by pc)."""
import csv,os
Y=os.path.expanduser('~/Developer/games/sunpetal-ee/out/y66/delay_rate.tsv')
last={}
for r in csv.DictReader(open(Y),delimiter='\t'):
    t=r['event_type']
    if t=='room-init': when,key='room',f"{r['ps2_scene']}#{r['scene3d']}"
    elif t=='zone': when,key='zone',f"{r['ps2_scene']}#{r['scene3d']}#{r['event']}"
    elif t=='story':
        if not r['ds_scene'] or r['confidence'] not in ('high','medium'): continue
        when,key='scene',r['ds_scene']
    else: continue
    k=(when,key,r['kind'])
    # a story scene may hold several PS2 events: the later event, then the later pc, wins
    order=(int(r['event']),int(r['pc']))
    if k not in last or order>last[k][0]: last[k]=(order,r['value'])
rows=sorted((w,k,kind,v) for (w,k,kind),(o,v) in last.items())
open('data/ult/camera_delay.tsv','w').write('when\tkey\tkind\tvalue\n'+''.join('\t'.join(x)+'\n' for x in rows))
import collections
print('rows',len(rows),collections.Counter((x[0],x[2]) for x in rows))
