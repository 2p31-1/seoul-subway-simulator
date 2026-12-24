import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure,seoulNetwork} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import {hallFooting} from '../src/scene/stations/bridge-hall.ts'
import {Batch} from '../src/scene/geometry.ts'
import {buildHall,buried,hallCourse,trackD,mouthRun,stationHall,withinHall} from '../src/scene/concourse.ts'
import {deckReach} from '../src/scene/stations/bridge-hall.ts'
import {belowConcourse,platformExits} from '../src/scene/platform-access.ts'
import {vergeLand} from '../src/scene/verge.ts'

const net=seoulNetwork(db),kit={material:()=>({}),has:()=>true,ownSign(){},sign(){},tile:{tile:1.2}}
function* halls(){
  for(const route of ['Kc','KcS','Kf','Ki','K4','Kd'])if(net[route])for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,route,dir===1?0:net[route].stops.length-1,dir),c=new Course(plan.line,dir,tracks)
    for(const st of c.stations)if(deckReach(c,st))yield {c,st,name:route+' '+st.stop.name+' '+dir}
  }
}
function build(c,st){
  const m=new Station(c,kit,st,{},null,{}),b=m.batch,boxes=[],box=b.box.bind(b)
  b.box=(k,d,x,y,w,h,l,...rest)=>{if(!rest[1])boxes.push({k,d:d-st.d,x,y,w,h,l});box(k,d,x,y,w,h,l,...rest)}
  m.platform();m.furniture();m.canopy();b.registerExits(st,m.gap,m.aprons)
  return {m,boxes,hall:stationHall(st)}
}
const over=(b,d,x)=>Math.abs(b.d-d)<b.l/2-1e-6&&Math.abs(b.x-x)<b.w/2-1e-6

test('the stairs of the platforms come up through the floor of the hall over the tracks',()=>{
  let count=0
  for(const {c,st,name} of halls()){
    const {m,boxes,hall}=build(c,st);count++
    assert.ok(hall&&m.hall===hall,name);assert.equal(hall.flights.length,m.aprons.length,name)
    assert.ok(buried(c,hall,()=>-50),name)
    const [w0,w1]=hall.well.map(d=>d-st.d)
    for(const f of hall.flights){
      // Two metres and more over every tread, and a floor behind the last one.
      for(let t=0;t<=1;t+=.05){
        const d=-7.6+14*t,step=m.floor+(7.62-m.floor)*(d+7.8)/14.4
        for(const x of [f.x-.9,f.x,f.x+.9])for(const b of boxes)
          if(over(b,d,x)&&b.y-b.h/2>step+.4)assert.ok(b.y-b.h/2>step+2.05,name+' '+b.k+' '+d.toFixed(1)+' '+(b.y-b.h/2-step).toFixed(2))
      }
      for(const [d,open] of [[w0-.1,false],[w1+.1,false],[(w0+w1)/2,true]])
        assert.equal(boxes.some(b=>b.k==='cement'&&Math.abs(b.y+b.h/2-7.6)<.01&&over(b,d,f.x)),!open,name+' '+d)
    }
    const [from,to]=deckReach(c,st)
    assert.ok(from<hall.a-st.d-.3&&to>hall.z+mouthRun(hall)-st.d+.3,name)
    // Nothing solid of the old box stands in the hall.
    for(let d=hall.a-st.d+.3;d<hall.z-st.d;d+=.5)for(let x=hall.left+.3;x<hall.right;x+=.7)
      assert.ok(!boxes.some(b=>over(b,d,x)&&b.y-b.h/2<7.62+2&&b.y+b.h/2>7.7&&!hall.flights.some(f=>Math.abs(x-f.x)<1.4&&d<w1+.2)),name)
    const way=platformExits(c,st)[0]
    if(way)assert.ok(hall.flights.some(f=>Math.abs(f.d-way.d)<1)&&Math.abs(way.endY-hall.y)<.01,name)
    else assert.ok(['K323','S10'].includes(st.stop.code),name)
  }
  assert.ok(count>=40,String(count))
})
test('the hall over the tracks keeps clear of the wires and has windows and blue gates',()=>{
  for(const {c,st,name} of halls()){
    const {m,boxes,hall}=build(c,st)
    // Beams and floor lie above the loading gauge between the platforms.
    const [from,to]=deckReach(c,st)
    for(const b of boxes)if(b.d>from&&b.d<to&&Math.abs(b.x)<1.7&&b.y-b.h/2>1.5&&b.k!=='glass'&&b.w>2.5&&b.l<30)
      assert.ok(b.y-b.h/2>5.4,name+' '+b.k+' '+b.y)
    const b=new Batch(c,kit),glass=[],blue=[]
    const sweep=b.sweep.bind(b),box=b.box.bind(b)
    b.sweep=(k,u,v,...r)=>{if(k==='glass'&&v-u>4)glass.push([u,v]);sweep(k,u,v,...r)}
    b.box=(k,d,x,y,w,h,l,color,...r)=>{if(color===0x4a76b8)blue.push(d);box(k,d,x,y,w,h,l,color,...r)}
    buildHall(b,st,hall,m.dress(),m.labels)
    assert.equal(glass.length,2,name)
    assert.equal(blue.length>0,/^K[cf]/.test(c.line.code)&&st.stop.code!=='K328',name)
  }
})
test('the stairs outside the buildings of Line 1 end at doors into a hall, whichever way it lies',()=>{
  let count=0,turned=0
  for(const route of ['K1','K1S'])for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,route,dir===1?0:net[route].stops.length-1,dir),c=new Course(plan.line,dir,tracks)
    for(const st of c.stations){
      if(!st.outside||route==='K1S'&&!st.stop.code.startsWith('P'))continue
      const name=route+' '+st.stop.name+' '+dir,m=new Station(c,kit,st,{},null,{}),b=m.batch,walls=[],boxes=[]
      const quad=b.quad.bind(b),box=b.box.bind(b)
      b.quad=(k,p,q,r,s,...rest)=>{if(k==='front-panel')walls.push([p,q,r,s]);quad(k,p,q,r,s,...rest)}
      b.box=(k,d,x,y,w,h,l,...rest)=>{if(!rest[1])boxes.push({k,d,x,y,w,h,l});box(k,d,x,y,w,h,l,...rest)}
      m.platform();m.furniture();m.canopy();b.registerExits(st,m.gap,m.aprons)
      const hall=m.hall
      if(!hall?.doors||hall.under)continue
      count++;if(hall.turn!==undefined)turned++
      const own=hallCourse(c,hall),hb=new Batch(own,kit)
      assert.equal(hall.flights.length,m.aprons.length,name)
      const ways=platformExits(c,st)
      assert.ok(hall.flights.some(f=>ways.some(w=>Math.abs(trackD(hall,f.d)-w.d)<1&&Math.abs(w.endY-hall.y)<.01)),name)
      for(const f of hall.flights){
        // Through the wall at the top of the stairs, at eye height.
        const d=trackD(hall,hall.a),x=hall.turn===undefined?f.x:hall.left+hall.right-f.x,eye=hb.coord(hall.a,f.x,hall.y+1.6),same=b.coord(d,x,hall.y+1.6)
        assert.ok(eye.distanceTo(same)<.01,name)
        for(const w of walls){
          const [u,v]=[Math.min(...w.map(p=>p.y)),Math.max(...w.map(p=>p.y))]
          if(eye.y<u||eye.y>v)continue
          const a=w[0],e=w[1],lx=e.x-a.x,lz=e.z-a.z,n=lx*lx+lz*lz,t=((eye.x-a.x)*lx+(eye.z-a.z)*lz)/n
          const far=Math.hypot(a.x+lx*t-eye.x,a.z+lz*t-eye.z)
          assert.ok(far>1||t<0||t>1,name+' '+far.toFixed(2)+' '+t.toFixed(2))
        }
        for(const q of boxes)if(Math.abs(q.d-d)<q.l/2+.4&&Math.abs(q.x-x)<q.w/2+.8)
          assert.ok(q.y-q.h/2>hall.y+2.2||q.y+q.h/2<hall.y+.05,name+' '+q.k+' '+(q.y-hall.y).toFixed(2))
      }
      assert.ok(hall.gate>hall.a+5.5&&hall.z>hall.gate+8&&hall.right-hall.left>11,name)
    }
  }
  assert.ok(count>70&&turned>20,count+' '+turned)
})
test('the stairs under the platforms lead through doors into a hall that no ground crosses',()=>{
  const seen=[]
  for(const route of ['K1','K2','K3','K4','Kd','Kc','Kf','Kh','Kj'])for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,route,dir===1?0:net[route].stops.length-1,dir),c=new Course(plan.line,dir,tracks)
    for(const st of c.stations){
      if(!st.outside||!belowConcourse(st))continue
      const name=route+' '+st.stop.name+' '+dir,m=new Station(c,kit,st,{},null,{}),b=m.batch,boxes=[],box=b.box.bind(b)
      b.box=(k,d,x,y,w,h,l,...rest)=>{if(!rest[1])boxes.push({k,d,x,y,w,h,l});box(k,d,x,y,w,h,l,...rest)}
      m.platform();m.furniture();m.canopy();b.registerExits(st,m.gap,m.aprons)
      const {hall}=m
      if(!hall?.under)continue
      seen.push(name)
      assert.equal(hall.flights.length,m.aprons.length,name)
      assert.ok(platformExits(c,st).some(w=>hall.flights.some(f=>Math.abs(trackD(hall,f.d)-w.d)<1)&&Math.abs(w.endY-hall.y)<.01),name)
      assert.ok(hall.y+2.95< -1.4,name)
      const ends=[trackD(hall,hall.a+.05),trackD(hall,hall.z+1.7)].sort((p,q)=>p-q)
      for(const q of boxes)if(q.d+q.l/2>ends[0]&&q.d-q.l/2<ends[1]&&q.x+q.w/2>hall.left&&q.x-q.w/2<hall.right)
        assert.ok(q.y-q.h/2>hall.y+2.4||q.y+q.h/2<hall.y+.02,name+' '+q.k+' '+[q.d-st.d,q.x,q.y-hall.y,q.w,q.h,q.l].map(v=>v.toFixed(2)))
      for(const [level,fits] of [[-2,true],[1.2,false],[3.4,true]]){
        hall.climb=undefined
        assert.equal(buried(c,hall,(x,z)=>{
          let best=Infinity,y=0
          for(let d=hall.a-1;d<hall.z+3;d+=2){const p=c.place(d,(hall.left+hall.right)/2,hall.y),q=(p.x-x)**2+(p.z-z)**2;if(q<best){best=q;y=p.y}}
          return y+level
        }),fits,name+' '+level)
      }
    }
  }
  assert.ok(seen.length>126,String(seen.length))
  for(const name of ['뚝섬','성수','건대입구','구의','강변','잠실나루','신대방','구로디지털단지','대림'])for(const dir of [1,-1])assert.ok(seen.includes('K2 '+name+' '+dir),name+dir)
  for(const name of ['삼동','경기광주','곤지암','이천','부발','세종대왕릉','여주'])for(const dir of [1,-1])assert.ok(seen.includes('Kh '+name+' '+dir),name+dir)
})
test('a hall under the platforms stands on a footing where the street is lower',()=>{
  const {plan,tracks}=departure(db,'Kh',0,1),c=new Course(plan.line,1,tracks),st=c.stations.find(s=>s.stop.name==='부발')
  const m=new Station(c,kit,st,{},null,{});m.platform();m.furniture();m.canopy()
  for(const [drop,sides] of [[1.7,4],[0,0],[-3.4,0],[6,0]]){
    const b=new Batch(c,kit),boxes=[],p=c.place(m.hall.a,0,m.hall.y);b.box=(k,d,x,y,w,h,l)=>boxes.push({d,x,y,w,h,l})
    hallFooting(b,st,m.hall,()=>p.y-drop)
    assert.equal(boxes.length,sides,String(drop))
    for(const q of boxes){
      assert.ok(q.y+q.h/2<m.hall.y&&q.y-q.h/2<m.hall.y-drop-.2)
      assert.ok(q.d-q.l/2>m.hall.a-.5&&q.d+q.l/2<m.hall.z+1.75)
    }
  }
})

test('the building of a station on line 1 lies below the floor its ticket hall lays',()=>{
  let count=0
  for(const route of ['K1','K1S']){
    const {plan,tracks}=departure(db,route,0,1),c=new Course(plan.line,1,tracks)
    for(const st of c.stations){
      const m=new Station(c,kit,st,{},null,{}),b=m.batch,tops=[],sweep=b.sweep.bind(b)
      b.sweep=(k,a,z,points,...rest)=>{
        if(k==='cement'||k==='front-panel')for(const [i,p] of points.entries()){
          const q=points[i+1]
          if(q&&q[1]===p[1]&&Math.abs(q[0]-p[0])>11)tops.push({a,z,y:p[1]})
        }
        sweep(k,a,z,points,...rest)
      }
      m.platform();m.furniture();m.canopy()
      const hall=stationHall(st)
      if(!hall?.doors||hall.under)continue
      count++
      const mid=(trackD(hall,hall.a)+trackD(hall,hall.z))/2
      for(const t of tops)if(mid>t.a&&mid<t.z)assert.ok(Math.abs(t.y-hall.y)>.03,route+' '+st.stop.name+' '+t.y)
    }
  }
  assert.ok(count>40,String(count))
})
test('the halls under the elevated platforms of Line 4 lie within a storey on posts',()=>{
  let count=0
  for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,'K4',dir===1?0:net.K4.stops.length-1,dir),c=new Course(plan.line,dir,tracks)
    for(const st of c.stations.filter(s=>['409','410','411','431'].includes(s.stop.code))){
      // The ground of a real station, flat, with a carriageway below its right half.
      const land={ground:(x,z)=>c.frame(st.d).y+st.platformDepth,
        railPierClear:(x,z)=>st.stop.code!=='411'||![2,5,8,11].some(q=>Array.from({length:201},(_,i)=>i-100).some(t=>{const p=c.place(st.d+t,q*c.layoutSign(st.d+t));return Math.hypot(p.x-x,p.z-z)<1.9}))}
      vergeLand.set(c,land)
      const {boxes,hall}=build(c,st),name=st.stop.name+' '+dir;count++
      assert.ok(hall?.under&&hall.windows,name);assert.ok(buried(c,hall,()=>-50),name)
      const end=hall.z+mouthRun(hall)-st.d
      const caps=boxes.filter(b=>b.k==='cement'&&b.h>=.9&&b.w>8)
      assert.ok(caps.length>=8,name+' '+caps.length)
      // No beam crosses the hall or the stairs down to it.
      for(const b of caps)assert.ok(b.y+b.h/2<=hall.y-.7||b.d>end||b.d<-8,name+' '+b.d.toFixed(1)+' '+b.y)
      for(let d=hall.a-st.d+.3;d<hall.z-st.d;d+=.5)for(let x=hall.left+.3;x<hall.right;x+=.7)
        assert.ok(!boxes.some(b=>over(b,d,x)&&b.y-b.h/2<hall.y+2&&b.y+b.h/2>hall.y+.1),name+' '+d.toFixed(1)+' '+x.toFixed(1))
      // Posts keep out of the street.
      if(st.stop.code==='411')for(const b of boxes.filter(b=>b.k==='column'&&b.w===1.3))assert.ok(b.x<0||b.x>12,name+' '+b.x)
    }
  }
  assert.equal(count,8);
})
test('no elevated platform of Lines 3 and 4 hangs in the air',()=>{
  for(const route of ['K3','K4'])for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,route,dir===1?0:net[route].stops.length-1,dir),c=new Course(plan.line,dir,tracks)
    for(const st of c.stations.filter(s=>['319','412'].includes(s.stop.code))){
      vergeLand.set(c,{ground:()=>c.frame(st.d).y+st.platformDepth})
      const m=new Station(c,kit,st,{},null,{}),b=m.batch,feet=[],box=b.box.bind(b),pole=b.pole.bind(b)
      b.box=(k,d,x,y,w,h,...q)=>{if(k==='column'&&y-h/2<st.platformDepth)feet.push(d-st.d);box(k,d,x,y,w,h,...q)}
      b.pole=(k,d,x,y,r,h,...q)=>{if(k==='column'&&y-h/2<st.platformDepth)feet.push(d-st.d);pole(k,d,x,y,r,h,...q)}
      m.platform();m.furniture();m.canopy()
      feet.sort((p,q)=>p-q)
      assert.ok(feet.length>=8&&feet[0]< -st.half+15&&feet.at(-1)>st.half-15,st.stop.name+' '+feet.length)
      for(let i=1;i<feet.length;i++)assert.ok(feet[i]-feet[i-1]<30,st.stop.name)
    }
  }
})
test('the fixed flight of the Sangbong island ends in the hall and both feet have a floor',()=>{
  for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,'Kf',dir===1?0:net.Kf.stops.length-1,dir),c=new Course(plan.line,dir,tracks),st=c.stations.find(s=>s.stop.name==='상봉')
    const m=new Station(c,kit,st,{},null,{}),b=m.batch,boxes=[],box=b.box.bind(b)
    b.box=(k,d,x,y,w,h,l,...rest)=>{if(!rest[1])boxes.push({k,d,x,y,w,h,l});box(k,d,x,y,w,h,l,...rest)}
    m.platform();m.furniture();m.canopy();b.registerExits(st,m.gap,m.aprons)
    const {hall}=m,exits=platformExits(c,st),[flight]=hall.flights
    assert.ok(hall.under&&hall.doors);assert.equal(exits.length,2)
    assert.ok(exits.some(w=>Math.abs(trackD(hall,flight.d)-w.d)<1&&Math.abs(w.endY-hall.y)<.01),String(dir))
    for(const w of exits){
      const at=w.endD+Math.sign(w.endD-w.d)*.8
      assert.ok(boxes.some(q=>q.k==='granite'&&Math.abs(q.d-at)<q.l/2+.05&&Math.abs(q.x-w.endX)<q.w/2&&Math.abs(q.y+q.h/2-w.endY)<.05),dir+' '+w.d)
    }
    // Nothing of the platform stands in the hall.
    for(const q of boxes){
      const e=[trackD(hall,hall.a+.05),trackD(hall,hall.z+1.7)].sort((p,q)=>p-q)
      if(q.d+q.l/2>e[0]&&q.d-q.l/2<e[1]&&q.x+q.w/2>hall.left&&q.x-q.w/2<hall.right)
        assert.ok(q.y-q.h/2>hall.y+2.4||q.y+q.h/2<hall.y+.02,dir+' '+q.k+' '+[q.d-st.d,q.x,q.y-hall.y])
    }
  }
})
test('the buildings below the Suin line open where the hall passes through them',()=>{
  const names=['죽전','월곶','소래포구','인천논현','호구포','원인재'];let count=0
  for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,'Kd',dir===1?0:net.Kd.stops.length-1,dir),c=new Course(plan.line,dir,tracks)
    for(const st of c.stations.filter(s=>names.includes(s.stop.name))){
      const name=st.stop.name+' '+dir,m=new Station(c,kit,st,{},null,{}),b=m.batch,boxes=[],box=b.box.bind(b)
      vergeLand.set(c,{ground:()=>c.frame(st.d).y-8})
      b.box=(k,d,x,y,w,h,l,...rest)=>{if(!rest[1])boxes.push({k,d,x,y,w,h,l});box(k,d,x,y,w,h,l,...rest)}
      m.platform();m.furniture();m.canopy();b.registerExits(st,m.gap,m.aprons)
      const {hall}=m;assert.ok(hall?.under,name)
      // Only the stairs of the platform in use are registered.
      const feet=platformExits(c,st);assert.ok(feet.length,name)
      for(const w of feet)assert.ok(Math.abs(w.endY-hall.y)<.01&&hall.flights.some(f=>Math.abs(w.endX-f.x)<.1),name+' '+w.endX)
      for(const q of boxes)if(q.d+q.l/2>hall.a+.05&&q.d-q.l/2<hall.z+1.7&&q.x+q.w/2>hall.left&&q.x-q.w/2<hall.right)
        assert.ok(q.y-q.h/2>hall.y+2.4||q.y+q.h/2<hall.y+.02,name+' '+q.k+' '+[q.d-st.d,q.x,q.y-hall.y])
      // The end wall beside the opening is still there.
      const ends=boxes.filter(q=>q.k==='base'&&q.l===.12&&q.d>hall.a);assert.ok(ends.length>=2,name+' '+ends.length)
      count++
    }
  }
  assert.equal(count,12)
})
test('the halls of elevated Incheon Line 2 fit between the stairs and the end wall',()=>{
  const names=['검단오류','왕길','검암','검바위','인천대공원'];let count=0
  for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,'Kb',dir===1?0:net.Kb.stops.length-1,dir),c=new Course(plan.line,dir,tracks)
    for(const st of c.stations.filter(s=>names.includes(s.stop.name))){
      const name=st.stop.name+' '+dir,m=new Station(c,kit,st,{},null,{}),b=m.batch,boxes=[],floors=[],box=b.box.bind(b),sweep=b.sweep.bind(b)
      b.box=(k,d,x,y,w,h,l,...rest)=>{if(!rest[1])boxes.push({k,d,x,y,w,h,l});box(k,d,x,y,w,h,l,...rest)}
      b.sweep=(k,u,v,p,...rest)=>{if(k==='granite')floors.push([u,v,p[0][1]]);sweep(k,u,v,p,...rest)}
      m.platform();m.furniture();m.canopy();b.registerExits(st,m.gap,m.aprons)
      const {hall}=m,sign=c.layoutSign(st.d);assert.ok(hall?.under,name)
      assert.ok(hall.z-hall.gate>9&&hall.gate-hall.a>5,name)
      const feet=platformExits(c,st);assert.ok(feet.length,name)
      for(const w of feet)assert.ok(Math.abs(w.endY-hall.y)<.01&&hall.flights.some(f=>Math.abs(w.endX*sign-f.x)<.1),name+' '+w.endX)
      // The end wall closes the building behind the doors.
      const end=boxes.find(q=>q.k==='base'&&q.l===.16&&q.w>15&&q.d>st.d);assert.ok(end&&end.d-.08>hall.z+1.6,name)
      for(const q of boxes)if(q.d+q.l/2>hall.a+.05&&q.d-q.l/2<hall.z&&q.x+q.w/2>hall.left&&q.x-q.w/2<hall.right)
        assert.ok(q.y-q.h/2>hall.y+2.4||q.y+q.h/2<hall.y+.02,name+' '+q.k+' '+[q.d-st.d,q.x,q.y-hall.y])
      // Two floors at one level would flicker.
      for(const [u,v,y] of floors)if(Math.abs(y-hall.y)<.05)assert.ok(v<hall.a||u>hall.z,name)
      count++
    }
  }
  assert.equal(count,10)
})
test('the roof of Surisan stops at the building over the tracks',()=>{
  for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,'K4',dir===1?0:net.K4.stops.length-1,dir),c=new Course(plan.line,dir,tracks),st=c.stations.find(s=>s.stop.code==='445')
    const m=new Station(c,kit,st,{},null,{}),b=m.batch,roofs=[],posts=[],sweep=b.sweep.bind(b),box=b.box.bind(b)
    b.sweep=(k,u,v,p,...rest)=>{if(k==='base'&&p.length===2&&p.every(q=>q[1]>5)&&Math.abs(p[0][0]-p[1][0])>3)roofs.push([u,v]);sweep(k,u,v,p,...rest)}
    b.box=(k,d,x,y,w,h,l,...rest)=>{if(k==='paint'&&w>.2&&w<.4&&l>.2&&l<.4&&h>4)posts.push([d,y+h/2]);box(k,d,x,y,w,h,l,...rest)}
    m.platform();m.furniture();m.canopy()
    const {hall}=m;assert.ok(hall&&!hall.under,String(dir))
    assert.equal(roofs.length,8)
    for(const [u,v] of roofs)assert.ok(v<hall.a||u>hall.z,dir+' '+(u-st.d)+' '+(v-st.d))
    // Columns below the hall end at its floor.
    const low=posts.filter(([d])=>d>hall.a&&d<hall.z);assert.ok(low.length>2)
    for(const [,top] of low)assert.ok(top<=6.47,String(top))
    for(const f of hall.flights)assert.ok(f.x>hall.left+1&&f.x<hall.right-1)
  }
})
test('both flights of Gyeyang end at a door of the hall',()=>{
  for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,'Ka',dir===1?0:net.Ka.stops.length-1,dir),c=new Course(plan.line,dir,tracks),st=c.stations.find(s=>s.stop.code==='I110')
    const m=new Station(c,kit,st,{},null,{}),b=m.batch,boxes=[],box=b.box.bind(b)
    b.box=(k,d,x,y,w,h,l,...rest)=>{if(!rest[1])boxes.push({k,d,x,y,w,h,l});box(k,d,x,y,w,h,l,...rest)}
    m.platform();m.furniture();m.canopy();b.registerExits(st,m.gap,m.aprons)
    const {hall}=m,sign=c.layoutSign(st.d),[foot]=platformExits(c,st);assert.ok(hall?.under)
    // The steps lie beside the escalator, off the middle of the door.
    assert.ok(Math.abs(foot.endY-hall.y)<.01&&hall.flights.some(f=>Math.abs(foot.endX*sign-f.x)<f.width/2-.3))
    for(const q of boxes)if(q.d+q.l/2>hall.a-.2&&q.d-q.l/2<hall.z+1.7&&hall.flights.some(f=>Math.abs(q.x-f.x)<q.w/2+1))
      assert.ok(q.y-q.h/2>hall.y+2.3||q.y+q.h/2<hall.y+.03,dir+' '+q.k+' '+[q.d-st.d,q.x,q.y-hall.y])
  }
})
test('Yongdap has its hall at street level and nothing over the tracks',()=>{
  for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,'K2S',dir===1?0:net.K2S.stops.length-1,dir),c=new Course(plan.line,dir,tracks),st=c.stations.find(s=>s.stop.code==='211-1')
    const m=new Station(c,kit,st,{},null,{}),b=m.batch,boxes=[],box=b.box.bind(b)
    b.box=(k,d,x,y,w,h,l,...rest)=>{boxes.push({k,d,x,y,w,h,l});box(k,d,x,y,w,h,l,...rest)}
    m.platform();m.furniture();m.canopy();b.registerExits(st,m.gap,m.aprons)
    assert.ok(m.hall?.under&&m.hall.y<-4,String(dir))
    assert.ok(platformExits(c,st).every(w=>Math.abs(w.endY-m.hall.y)<.01))
    assert.ok(!boxes.some(q=>q.w>15&&q.l>10&&q.y>6),String(dir))
  }
})

// The end walls of the building at Doksan, on a trip of this route.
function doksan(route,dir,short){
  const {plan,tracks}=departure(db,route,dir===1?0:net[route].stops.length-1,dir)
  const own=short?{...tracks,[route]:tracks[route].map(t=>({...t,stops:t.stops.map(s=>({...s,platformLength:undefined}))}))}:tracks
  const c=new Course(plan.line,dir,own),st=c.stations.find(s=>s.stop.name==='독산')
  const m=new Station(c,kit,st,{},null,{}),b=m.batch,walls=[],quad=b.quad.bind(b)
  b.quad=(k,p,q,...rest)=>{if(k==='front-panel')walls.push([p,q]);quad(k,p,q,...rest)}
  m.platform();m.furniture();m.canopy()
  return {st,m,walls}
}
test('a building over the tracks whose stairs lead elsewhere keeps both end walls',()=>{
  // Platforms as short as the four-car train end before the stairs.
  for(const dir of [1,-1]){
    const {st,m,walls}=doksan('K1G',dir,true)
    assert.ok(st.half<60&&!m.hall?.flights?.length,String(dir))
    assert.equal(walls.length,2,String(dir))
    assert.ok(walls.every(([p,q])=>p.distanceTo(q)>8)&&walls[0][0].distanceTo(walls[1][0])>8,String(dir))
  }
})

test('walls and ceilings of a hall under the platforms shut out the sun, and tunnels need no such pass',()=>{
  for(const [route,name,open] of [['K1','양주',true],['Kf','가평',true],['K3','일원',false]]){
    const {plan,tracks}=departure(db,route,0,1),c=new Course(plan.line,1,tracks),st=c.stations.find(s=>s.stop.name===name)
    const m=new Station(c,kit,st,{},null,{});m.platform();m.furniture();m.canopy()
    m.hall??=stationHall(st);m.jobs=[]
    const under=m.hall.under
    assert.ok(m.visit(true,()=>under?c.frame(st.d).y+m.hall.y-.3:1e4),name)
    const faces=[];m.upstairs.group.traverse(o=>{if(o.isMesh&&!o.isInstancedMesh)faces.push(o.castShadow)})
    assert.ok(faces.length>3&&faces.every(v=>v===open),name)
  }
})

test('an eye inside a hall above the ground counts as indoors, and one beside it does not',()=>{
  let seen=0
  for(const {c,st,name} of halls()){
    const {hall}=build(c,st)
    if(!hall)continue
    seen++
    const eye=(d,x,y)=>{const q=trackD(hall,d);return c.place(q,x*c.layoutSign(q),y)},mid=(hall.left+hall.right)/2
    // The eye keeps the track coordinate of a place a little way off.
    const weigh=(d,x,y,off=0)=>withinHall(c,st,eye(d,x,y),trackD(hall,d)+off)
    assert.equal(weigh(hall.gate,mid,hall.y+1.6),1,name)
    assert.ok(weigh(hall.gate,hall.right-1.2,hall.y+1.6,2)>.95,name)
    assert.equal(weigh(hall.gate,hall.right+1.5,hall.y+1.6),0,name)
    assert.equal(weigh(hall.z+1,mid,hall.y+1.6),0,name)
    assert.equal(weigh(hall.gate,mid,hall.y-1.5),0,name)
    assert.equal(weigh(hall.gate,mid,hall.y+9),0,name)
  }
  assert.ok(seen>30)
})

test('the halls of Sari and Songdo fit within their own buildings over the tracks',()=>{
  for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,'Kd',dir===1?0:net.Kd.stops.length-1,dir),c=new Course(plan.line,dir,tracks)
    for(const [code,half] of [['K250',19],['K267',33]]){
      const st=c.stations.find(s=>s.stop.code===code),name=code+' '+dir
      const {m,boxes,hall}=build(c,st)
      assert.ok(hall&&m.hall===hall,name);assert.equal(hall.flights.length,2,name)
      assert.ok(hall.a-st.d>-half&&hall.z+mouthRun(hall)-st.d<half,name)
      assert.ok(hall.gate>hall.well[1]+2&&hall.z>hall.gate+6,name)
      const [w0,w1]=hall.well.map(d=>d-st.d)
      for(const f of hall.flights){
        for(let t=0;t<=1;t+=.05){
          const d=-7.6+14*t,step=m.floor+(7.62-m.floor)*(d+7.8)/14.4
          for(const x of [f.x-.9,f.x,f.x+.9])for(const b of boxes)
            if(over(b,d,x)&&b.y-b.h/2>step+.4)assert.ok(b.y-b.h/2>step+2.05,name+' '+b.k+' '+d.toFixed(1)+' '+(b.y-b.h/2-step).toFixed(2))
        }
        for(const [d,open] of [[w0-.1,false],[w1+.1,false],[(w0+w1)/2,true]])
          assert.equal(boxes.some(b=>b.k==='cement'&&Math.abs(b.y+b.h/2-7.6)<.01&&over(b,d,f.x)),!open,name+' '+d)
      }
      for(let d=hall.a-st.d+.3;d<hall.z-st.d;d+=.5)for(let x=hall.left+.3;x<hall.right;x+=.7)
        assert.ok(!boxes.some(b=>over(b,d,x)&&b.y-b.h/2<7.62+2&&b.y+b.h/2>7.7&&!hall.flights.some(f=>Math.abs(x-f.x)<1.4&&d<w1+.2)),name+' '+d.toFixed(1)+' '+x.toFixed(1))
      const way=platformExits(c,st)[0]
      assert.ok(hall.flights.some(f=>Math.abs(f.d-way.d)<1)&&Math.abs(way.endY-hall.y)<.01,name)
    }
  }
})

test('Doksan has the same building for the shuttle as for the expresses',()=>{
  for(const dir of [1,-1]){
    const size=route=>{const {m,walls}=doksan(route,dir);return [m.hall.flights.length,...walls.map(([p,q])=>+p.distanceTo(q).toFixed(2))]}
    assert.deepEqual(size('K1G'),size('K1S'),String(dir));assert.equal(size('K1G')[0],2)
  }
})
