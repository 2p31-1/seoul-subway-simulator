"""Convert the RailNetwork-Tools 'converted' directory to compact service-day files."""
from pathlib import Path
from collections import defaultdict,Counter
import gzip,json,sys

routes=json.load(open('native/assets/data/seoul.json'))
source=Path(sys.argv[1])
folder=Path('native/assets/data/service')
folder.mkdir(exist_ok=True)
alias={'서울':'서울역','지하서울역':'서울역','지하청량리':'청량리'}
lines=dict(zip('I1 I2 K SU A G KK S'.split(),'abcdefhi'))
labels={'express':'급행','semi_express':'경원 급행','local':'일반','non_stop':'직통',
        'local using express track':'일반·급행선','express using korail_limited_express track':'서울 급행'}

def seconds(value):
    if not value:return 0
    h,m,s=map(int,value.split(':'))
    return ((h+24 if h<3 else h)*60+m)*60+s

# Two weekday trains of Line 5 are booked to leave a station the moment they
# arrive. The new times are estimates, not published ones: the running and
# standing times of the trains before and after. S5153 has no time in hand, so
# its later stops move by a minute. S5694 is on time again at the next stop.
# Train, station: arrival and departure in the workbook, then those used here.
ESTIMATED={
    ('S5694','강동'):('24:05:10','24:05:10','24:05:10','24:05:30'),
    ('S5153','강일'):('19:26:50','19:26:50','19:26:50','19:27:20'),
    ('S5153','미사'):('19:28:40','19:28:40','19:29:10','19:29:40'),
    ('S5153','하남풍산'):('19:31:10','19:31:40','19:32:10','19:32:40'),
    ('S5153','하남시청'):('19:33:30','19:34:00','19:34:30','19:35:00'),
    ('S5153','하남검단산'):('19:36:30','','19:37:30',''),
}
def estimate(number,calls):
    rows=[(c,[*map(seconds,ESTIMATED[number,c[0]])]) for c in calls if (number,c[0]) in ESTIMATED]
    if not rows:return
    # A newer workbook may have other times under the same number.
    if any(c[1:]!=t[:2] for c,t in rows):
        print('Left as booked',number)
        return
    for c,t in rows:c[1:]=t[2:]

def match(stations,names,loop):
    if loop:stations=stations[:-1]*2
    for d in (1,-1):
        for start,s in enumerate(stations):
            if s!=names[0]:continue
            i=start
            ids=[start]
            for name in names[1:]:
                i+=d
                while 0<=i<len(stations) and stations[i]!=name:i+=d
                if i<0 or i>=len(stations):break
                ids.append(i)
            else:
                return d,[i%43 for i in ids] if loop else ids

total=0
for number in [*'123456789',*lines]:
    k='K'+lines.get(number,number)
    data=[[],[]]
    services={key:[s[1] for s in v['stops']] for key,v in routes.items() if key.startswith(k)}
    skipped=Counter()
    for file in sorted((source/number).glob('*.json')):
        sheet=json.load(open(file))
        day=int(sheet['weekend'])
        for t in sheet['trains'].values():
            calls=[]
            for s in t['timedata']:
                name=s['staName']
                if name in ('마전','시흥연결선') and k=='K1':continue
                calls.append([alias.get(name,name),seconds(s['arr']),seconds(s['dpt'])])
            if k=='K5' and not day:estimate(str(t['trainnum']),calls)
            names=[n for n,a,b in calls]
            kind=labels[t['express']]
            if kind=='급행' and k=='K1' and '동인천' in names and '동암' in names and not calls[names.index('동암')][1]:kind='특급'
            valid=False
            for route,stations in services.items():
                result=match(stations,names,route=='K2')
                if not result or len(calls)<2:continue
                d,ids=result
                times=[[i,a,b] for i,(_,a,b) in zip(ids,calls)]
                data[day].append([str(t['trainnum']),kind,route,d,times])
                valid=True
                if route=='K2':break
            if not valid:
                skipped[(names[0],names[-1])]+=1
            else:total+=1
    for day,runs in enumerate(data):
        passing=defaultdict(list)
        for num,kind,key,d,calls in runs:
            if kind.startswith('일반'):continue
            for i,a,b in calls[1:-1]:
                passing[key,d,i].append((a or b,b,num))
        overtakes=Counter()
        for num,kind,key,d,calls in runs:
            if not kind.startswith('일반'):continue
            for call in calls[1:-1]:
                i,a,b=call
                if not a or b-a<46:continue
                for t,end,other in passing[key,d,i]:
                    if a<t<=end<b:
                        call.extend([t,other,end])
                        overtakes[services[key][i]]+=1
                        break
        if overtakes:print(day,k,overtakes.most_common(10))
        payload=json.dumps(runs,ensure_ascii=False,separators=(',',':')).encode()
        (folder/f'{k}-{day}.bin').write_bytes(gzip.compress(payload,mtime=0))
    print(k,[len(r) for r in data],sum(skipped.values()),skipped.most_common(3))
print('Matched trips',total)
