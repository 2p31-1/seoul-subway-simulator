import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure,seoulNetwork} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import {gapAt} from '../src/scene/way.ts'
import {crossSection} from '../src/scene/wayside.ts'
import {platformExits} from '../src/scene/platform-access.ts'
import {entrances} from '../src/scene/subway-entrances.ts'
import {groundGate,terminalGate} from '../src/scene/stations/ground-houses.ts'

const net=seoulNetwork(db),kit={material:()=>({}),has:()=>true,ownSign(){},sign(){},tile:{tile:1.2}}
function* stops(){
  for(const route of ['KcN','KcD'])for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,route,dir===1?0:net[route].stops.length-1,dir),c=new Course(plan.line,dir,tracks)
    for(const st of c.stations)if(groundGate(c,st))yield {c,st,name:route+' '+st.stop.name+' '+dir}
  }
}

test('Uncheon, Imjingang and Dorasan are left on the level, with nothing over the rails',()=>{
  let count=0
  for(const {c,st,name} of stops()){
    count++
    const m=new Station(c,kit,st,{},null,{}),b=m.batch,boxes=[],box=b.box.bind(b)
    b.box=(k,d,x,y,w,h,l,...rest)=>{if(!rest[1])boxes.push({k,d,x,y,w,h,l});box(k,d,x,y,w,h,l,...rest)}
    m.platform();m.furniture();m.canopy();b.registerExits(st,m.gap,m.aprons)
    const [way,...more]=platformExits(c,st)
    assert.ok(way&&!more.length,name)
    assert.equal(way.steps,0,name);assert.equal(way.endY,way.y,name)
    assert.ok(Math.abs(way.d-st.d)<st.half-3,name)
    // Out over the edge of the platform.
    const s=c.layoutSign(way.d),edge=Math.max(...m.aprons.map(p=>st.side*(st.side>0?p.right:p.left)))
    assert.ok(st.side*way.x*s<edge&&st.side*way.endX*s>edge+2,name)
    // Head room and no wall on the way. Fare gates stand beside the line.
    for(let t=0;t<=1;t+=.05){
      const x=s*(way.x+(way.endX-way.x)*t)
      for(const o of [-.3,.3])for(const q of boxes)
        assert.ok(Math.abs(q.d-way.d-o)>q.l/2||Math.abs(q.x-x)>q.w/2||q.y-q.h/2>way.y+2.2||q.y+q.h/2<way.y+.1,name+' '+q.k+' '+t.toFixed(2))
      assert.ok(boxes.some(q=>Math.abs(q.d-way.d)<q.l/2&&Math.abs(q.x-x)<q.w/2+.01&&Math.abs(q.y+q.h/2-way.y)<.12)||t<.3,name+' floor '+t.toFixed(2))
    }
    for(const q of boxes)assert.ok(!(q.w>6&&q.l>4&&q.y>5&&Math.abs(q.x-gapAt(c,st.d)/2)<q.w/2-1),name+' '+q.k+' over the rails')
  }
  assert.equal(count,8)
})
test('the way in from the street lies in front of the house, on the side of the town',()=>{
  for(const {c,st,name} of stops()){
    const e=entrances.find(e=>e.station===st.stop.name),{d,q}=crossSection(c,e.x,e.z,st.d),gate=groundGate(c,st)
    assert.equal(Math.sign(q),gate.town,name)
    assert.ok(Math.abs(d-gate.d)<3,name)
    const past=gate.town>0?q-gapAt(c,d):-q
    assert.ok(past>28&&past<60,name+' '+past.toFixed(1))
  }
})
test('Seoul Station of the Gyeongui line is left through gates at the end of the island',()=>{
  for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,'KcS',dir===1?0:net.KcS.stops.length-1,dir),c=new Course(plan.line,dir,tracks)
    const st=c.stations.find(s=>s.stop.code==='P313'),gate=terminalGate(c,st),name='P313 '+dir
    const m=new Station(c,kit,st,{},null,{}),b=m.batch,boxes=[],box=b.box.bind(b)
    b.box=(k,d,x,y,w,h,l,...rest)=>{if(!rest[1])boxes.push({k,d,x,y,w,h,l});box(k,d,x,y,w,h,l,...rest)}
    m.platform();m.furniture();m.canopy();b.registerExits(st,m.gap,m.aprons)
    const [way,...more]=platformExits(c,st)
    assert.ok(way&&!more.length&&way.steps===0,name)
    assert.ok(gate.out*(way.endD-gate.d)>4&&gate.out*(way.d-gate.d)<0,name)
    for(let t=0;t<=1;t+=.04){
      const d=way.d+(way.endD-way.d)*t,x=way.x*c.layoutSign(d)
      for(const o of [-.25,.25])for(const q of boxes)
        assert.ok(Math.abs(q.d-d)>q.l/2||Math.abs(q.x-x-o)>q.w/2||q.y-q.h/2>way.y+2.1||q.y+q.h/2<way.y+.1,name+' '+q.k+' '+t.toFixed(2)+' '+o)
    }
    for(const q of boxes)assert.ok(!(q.w>6&&q.l>4&&q.y-q.h/2>5),name+' '+q.k+' over the rails')
  }
})
test('Sindap has its gates beside the platform to Sinseol-dong and a footbridge from the other',()=>{
  for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,'K2S',dir===1?0:net.K2S.stops.length-1,dir),c=new Course(plan.line,dir,tracks)
    const st=c.stations.find(s=>s.stop.code==='211-2'),gate=groundGate(c,st),name='211-2 '+dir
    const m=new Station(c,kit,st,{},null,{}),b=m.batch,boxes=[],box=b.box.bind(b)
    b.box=(k,d,x,y,w,h,l,...rest)=>{if(!rest[1])boxes.push({k,d,x,y,w,h,l});box(k,d,x,y,w,h,l,...rest)}
    m.platform();m.furniture();m.canopy();b.registerExits(st,m.gap,m.aprons)
    const [way,...more]=platformExits(c,st),level=st.side===gate.town
    assert.equal(level,dir===1,name);assert.ok(way&&!more.length,name)
    assert.equal(way.steps===0,level,name)
    const at=(d,x)=>boxes.filter(q=>Math.abs(q.d-d)<q.l/2&&Math.abs(q.x-x)<q.w/2)
    const free=(d,x,y)=>assert.ok(!at(d,x).some(q=>q.y-q.h/2<y+2.05&&q.y+q.h/2>y+.12),name+' '+(d-st.d).toFixed(1)+' '+x.toFixed(1)+' '+JSON.stringify(at(d,x)[0]))
    if(level)for(let t=0;t<=1;t+=.04)free(way.d,(way.x+(way.endX-way.x)*t)*c.layoutSign(way.d),way.y)
    // Across the bridge from one flight to the other.
    const d=st.d+8.4,[p,q]=m.aprons.map(a=>(a.left+a.right)/2)
    for(let x=p;x<=q;x+=.25){
      free(d,x,7.62)
      assert.ok(at(d,x).some(o=>Math.abs(o.y+o.h/2-7.62)<.02),name+' floor')
    }
    for(const x of [p,q])for(let o=5.2;o<8.4;o+=.2)free(st.d+o,x,7.62)
    // Clear of the wires, and no box over the rails.
    for(const o of at(d,m.gap/2))assert.ok(o.y-o.h/2>5.6||o.y+o.h/2<1.3,name+' '+o.k+' '+o.y)
    for(const o of boxes)assert.ok(!(o.w>8&&o.l>8&&o.y-o.h/2>5&&Math.abs(o.x-m.gap/2)<o.w/2),name+' '+o.k+' over the rails')
  }
})
