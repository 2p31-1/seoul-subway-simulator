import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {gapAt} from '../src/scene/way.ts'
import {pungsan,stoneCut,stoneTop,stoneWalls} from '../src/scene/stations/pungsan.ts'

for(const key of ['Kc','KcS'])for(const dir of [1,-1])test(`Pungsan keeps its stone walls behind the platforms ${key} ${dir}`,()=>{
  const {plan,tracks}=departure(db,key,dir===1?0:db[key].stops.length-1,dir),c=new Course(plan.line,dir,tracks)
  const st=c.stations.find(s=>pungsan(c,s))
  // The rails lie below the ground that surrounds the station.
  assert.ok(st.ground-c.frame(st.d).y>4)
  assert.ok(stoneCut(c,st.d)&&!stoneCut(c,st.d+500))
  const gap=gapAt(c,st.d),lo=-10.2,hi=gap+10.2,b=new Batch(c,{})
  let seen=0
  const out=(d,x)=>{const g=gapAt(c,d);assert.ok(x<-10.2+.01||x>g+10.2-.01,`${x} at ${d-st.d}`);seen++}
  b.box=(m,d,x)=>out(d,x)
  b.rod=()=>{}
  b.sweep=(m,a,z,points,color,tile,step,shift)=>{
    for(const d of [a,st.d,z])for(const [x] of points)out(d,x+shift(d))
  }
  stoneWalls(b,st,lo,hi)
  assert.ok(seen>300)
  assert.ok(stoneTop(0)>6&&stoneTop(400)<1)
})
test('Level stations of the Gyeongui and Jungang Lines stand on the ground',()=>{
  const {plan,tracks}=departure(db,'Kc',0,1),c=new Course(plan.line,1,tracks)
  for(const code of ['K335','K330','K328','K324','K323','K320','K124','K126','K133','K135','K137']){
    const st=c.stations.find(s=>s.stop.code===code),rise=c.frame(st.d).y-st.ground
    assert.ok(rise>.5&&rise<6,`${st.stop.name} ${rise}`)
  }
})
