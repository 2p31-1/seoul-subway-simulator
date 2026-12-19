import * as T from 'three'
import {Batch} from '../../../../src/scene/geometry.ts'
import {mountainLining,mountainPortal,mountainSection} from '../../../../src/scene/mountain-tunnel.ts'
import {loadSeoulTrees} from '../../../../src/scene/seoul-facades.ts'
import {vergeLand} from '../../../../src/scene/verge.ts'
import {trip,surfaces} from '../../fixture.mjs'
// 갱구마다 땅이 없을 때와 있을 때를 본다. 땅은 도로와 기복이 섞인 식으로 대신한다.
const ground=(x,z)=>30+x*.0001+3*Math.sin(x*.031+z*.017)
const plantingClear=(x,z,w)=>Math.sin(x*.05)*Math.cos(z*.07)*20+20>w
const routes=[['K1',0,1,9],['Kc',0,1,5],['Kf',0,1,5],['Kf',-1,-1,7],['Kh',-1,-1,3],['K4',0,1,5]]
// 나무 재질은 도시를 불러올 때 생긴다. 여기서는 이름만 같은 재질을 둔다.
const open=async()=>{const kit=await surfaces();kit.set('Seoul foliage',new T.MeshStandardMaterial());return kit}
export default Object.fromEntries(routes.map(([route,from,dir,step])=>[route+(dir>0?'+':'-'),async()=>{
  const {course:c,input}=await trip(route,from,dir),kit=await surfaces();await loadSeoulTrees(kit)
  const at=[],portals=[],sections=[],z=c.track.zones
  const maseok=d=>{const p=c.frame(d);return Math.hypot(p.x-31167,p.z+10131)<10}
  const mouths=z.filter((q,i)=>i&&q[1]!==z[i-1][1]).map(q=>q[0]).filter((d,i)=>i%step===0||maseok(d))
  for(const d of mouths)for(const land of [false,true])for(const single of [false,true]){
    if(land)vergeLand.set(c,{ground,plantingClear});else vergeLand.delete(c)
    const b=new Batch(c,kit),gap=single?0:4.2;mountainPortal(b,d,gap,single);at.push([d,gap,+single,+land]);portals.push(b.finish().group)
  }
  for(let d=0;d<c.length;d+=c.length/700)sections.push(mountainSection(c,d))
  const b=new Batch(c,kit),a=mouths[0]+3;mountainLining(b,a,a+57,d=>4.2+.3*Math.sin(d*.01))
  return {input:{...input,at,a},output:{portals,sections,maseok:mouths.filter(maseok).length,lining:b.finish().group}}
}]))
