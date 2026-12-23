import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure,seoulNetwork} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import {Batch} from '../src/scene/geometry.ts'
import {buildHall,buried,hallCourse,trackD,mouthRun,stationHall} from '../src/scene/concourse.ts'
import {deckReach} from '../src/scene/stations/bridge-hall.ts'
import {belowConcourse,platformExits} from '../src/scene/platform-access.ts'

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
  for(const route of ['K1','K3','K4','Kd','Kc','Kf'])for(const dir of [1,-1]){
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
  assert.ok(seen.length>100,String(seen.length))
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
test('Doksan has the same building for the shuttle as for the expresses',()=>{
  for(const dir of [1,-1]){
    const size=route=>{const {m,walls}=doksan(route,dir);return [m.hall.flights.length,...walls.map(([p,q])=>+p.distanceTo(q).toFixed(2))]}
    assert.deepEqual(size('K1G'),size('K1S'),String(dir));assert.equal(size('K1G')[0],2)
  }
})
