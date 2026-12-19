// 노선 둘레의 건축 한계.
import {Clearance} from '../../../../src/scene/clearance.ts'
import {random} from '../../../../src/scene/geometry.ts'
import {trip,courseInput} from '../../fixture.mjs'
const run=(route,from,dir)=>async()=>{
  // 성수역 둘레는 네 선로의 자리를 함께 본다.
  const roads=[]
  if(route.startsWith('K2'))for(const key of ['K2','K2S'])for(const d of [1,-1])roads.push(courseInput((await trip(key,0,d)).course))
  const {course:c,input}=await trip(route,from,dir),e=new Clearance(c),r=random(417),at=[]
  for(let i=0;i<6000;i++){
    const p=c.place(r()*(c.length+400)-200,(r()-.5)*70)
    at.push([p.x,p.z,1+r()*40,1+r()*60,(r()-.5)*7])
  }
  return {input:{...input,roads,at},output:{floor:at.map(a=>e.floor(...a)),adjacent:at.map(([x,z])=>{const a=e.adjacent(x,z);return [a.distance,a.height]})}}
}
export default {'K1+':run('K1',0,1),'K1-':run('K1',-1,-1),'K2+':run('K2',0,1),'K2-':run('K2','신촌',-1),'K2S+':run('K2S',0,1),'K2S-':run('K2S',-1,-1),
  'Ke+':run('Ke',0,1),'Ke-':run('Ke',-1,-1),'K9+':run('K9',0,1),'K5+':run('K5',0,1),'Kc-':run('Kc',-1,-1),
  'K1S-':run('K1S',-1,-1),'K1G+':run('K1G',0,1),'K1G-':run('K1G',-1,-1),'K9-':run('K9',-1,-1),'K7+':run('K7',0,1)}
