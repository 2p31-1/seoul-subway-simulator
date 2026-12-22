import {Batch} from '../../../../src/scene/geometry.ts'
import {tunnelCover} from '../../../../src/scene/tunnel-cover.ts'
import {vergeLand} from '../../../../src/scene/verge.ts'
import {trip,surfaces} from '../../fixture.mjs'
// 갱구 앞뒤의 구간마다 땅의 높이를 레일에서 lift만큼 옮겨, 둑과 옹벽과 교각이 모두 나오게 한다.
export default Object.fromEntries([['K1',0,1],['Kd',0,1],['K4',-1,-1]].map(([route,from,dir])=>[route+(dir>0?'+':'-'),async()=>{
  const {course:c,input}=await trip(route,from,dir),kit=await surfaces(),parts=[],models=[]
  const mouths=c.track.zones.filter((q,i,z)=>i&&q[1]!==z[i-1][1]).map(q=>q[0]).filter((_,i)=>i%4===0)
  for(const [i,d] of mouths.entries())for(const lift of [-9,-3,1,5,9]){
    const z=Math.floor(d/60)*60+60,narrow=(i+(lift>0))%2
    parts.push([d,z,narrow,narrow?3.86:4.2,lift],[z,z+60,narrow,narrow?3.86:4.2,lift])
  }
  for(const [a,z,narrow,gap,lift] of parts){
    const base=c.frame(a).y+lift
    vergeLand.set(c,{ground:(x,z)=>base+4*Math.sin(x*.031+z*.017),plantingClear:(x,z,w)=>Math.sin(x*.05)*Math.cos(z*.07)*20+14>w,railPierClear:(x,z,w)=>Math.sin(x*.02)*9+6>w})
    const b=new Batch(c,kit);tunnelCover(b,a,z,!!narrow,()=>0,d=>gap+.3*Math.sin(d*.01));models.push(b.finish().group)
  }
  vergeLand.delete(c)
  return {input:{...input,parts},output:{parts:models}}
}]))
