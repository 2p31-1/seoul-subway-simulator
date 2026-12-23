import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure,seoulNetwork} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import {Batch} from '../src/scene/geometry.ts'
import {buildHall,buried,mouthRun,stationHall} from '../src/scene/concourse.ts'
import {deckReach} from '../src/scene/stations/bridge-hall.ts'
import {platformExits} from '../src/scene/platform-access.ts'

const net=seoulNetwork(db),kit={material:()=>({}),has:()=>true,ownSign(){},sign(){},tile:{tile:1.2}}
function* halls(){
  for(const route of ['Kc','KcS','Kf'])if(net[route])for(const dir of [1,-1]){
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
    else assert.equal(st.stop.code,'K323',name)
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
    assert.equal(blue.length>0,st.stop.code!=='K328',name)
  }
})
