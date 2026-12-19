import {Batch} from '../../../../src/scene/geometry.ts'
import {yongsanFlyover} from '../../../../src/scene/yongsan-flyover.ts'
import {trip,surfaces} from '../../fixture.mjs'
// 60 m 칸마다, 역 구내로 휘는 곳(-310 m)의 앞뒤를 포함한다.
const routes=[['K1',0,1],['K1',-1,-1],['K1S',0,1],['Kc',0,1],['Kc',-1,-1]]
export default Object.fromEntries(routes.map(([route,from,dir])=>[route+(dir>0?'+':'-'),async()=>{
  const {course:c,input}=await trip(route,from,dir),kit=await surfaces(),y=c.stations.find(s=>s.stop.name==='용산').d
  const at=[],output=[]
  for(let k=-1980;k<1980;k+=60){const a=y+k+.5*dir,b=new Batch(c,kit);yongsanFlyover(b,a,a+60);at.push(a);output.push(b.finish().group)}
  return {input:{...input,at},output}
}]))
