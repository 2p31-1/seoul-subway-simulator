import assert from 'node:assert/strict'
import test from 'node:test'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {proportions} from '../src/scene/way.ts'
import {gyeongwonOverpass} from '../src/scene/gyeongwon-road.ts'

// 분당선은 왕십리에서 중앙선과 나란히 서고, 왕십리로 밑을 지나 중랑천 바닥 아래로 들어간다.
const open=(key,dir)=>{
  const {plan,tracks}=departure(db,key,dir>0?0:db[key].stops.length-1,dir)
  const c=new Course(plan.line,dir,tracks)
  return {c,st:c.stations.find(s=>s.stop.name==='왕십리')}
}
for(const dir of [1,-1])test('the Bundang line dives from Wangsimni to under the Jungnangcheon, direction '+dir,()=>{
  const {c,st}=open('Kd',dir),kc=open('Kc',dir)
  assert.ok(Math.abs(c.frame(st.d).y-kc.c.frame(kc.st.d).y)<.1,'level with the Jungang line')
  const at=q=>c.frame(st.d+q*dir)
  // The bed lies at 3.3 m and above in the model.
  for(let q=1020;q<=1130;q+=10)assert.ok(at(q).y+proportions(c).roof<3.3,`roof at ${q} m`)
  let steep=0
  for(let q=0;q<1500;q+=5)steep=Math.max(steep,Math.abs(at(q+5).y-at(q).y)/5)
  assert.ok(steep<.0301,String(steep))
  const road=[5431.4,876.1,5394.7,859.6,17,1]
  assert.equal(gyeongwonOverpass(c,road),true)
  assert.equal(gyeongwonOverpass(kc.c,road),true)
  assert.equal(gyeongwonOverpass(c,[5060,1600,5080,1620,17,1]),false)
})
