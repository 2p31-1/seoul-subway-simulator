// 노선 하나의 도로 높이를 가짜 지형 위에서 풀어 모든 도로와 지형 절토를 비교한다.
import {RoadGrade,corrected,hanOverpass} from '../../../../src/scene/road-grade.ts'
import {trip} from '../../fixture.mjs'
import {streets,land,clearance} from './roads.mjs'
const run=(route,from=0,dir=1)=>async()=>{
  const {course:c,input}=await trip(route,from,dir),roads=await streets()
  const g=new RoadGrade(c,land,clearance,roads),levels=[],cuts=[],cells=[],seen=new Set()
  for(let d=0;d<=c.length;d+=400){
    const p=c.frame(d),i=Math.floor(p.x/250),j=Math.floor(p.z/250)
    if(c.tunnel(d)||seen.has(i+','+j))continue
    seen.add(i+','+j);cells.push([i,j])
    for(let u=i*8-20;u<i*8+20;u++)for(let v=j*8-20;v<j*8+20;v++)cuts.push(g.cut(u*32,v*32,land.ground(u*32,v*32)+4))
    for(let a=i-2;a<=i+2;a++)for(let b=j-2;b<=j+2;b++)for(const row of corrected(roads[a+','+b]??[])){
      const q=g.profile(row)
      levels.push(q.a,q.b,+q.upper,+q.overpass,q.roof,g.knownHeight(row[0],row[1])??NaN)
    }
  }
  return {input:{...input,cells},output:{levels:Float64Array.from(levels),cuts:Float64Array.from(cuts)}}
}
export default {k1:run('K1'),'k1 back':run('K1',-1,-1),k2:run('K2'),k4:run('K4'),kf:run('Kf'),ke:run('Ke'),
  overpass:async()=>{
    const {course:c,input}=await trip('K1'),points=[]
    for(const [x,z] of [[-6500,5700],[-6170,5630],[-1700,4600],[-1830,4530],[-2900,5700],[-3010,5610],[0,0]])for(const lift of [0,19,38])points.push([x,z,lift])
    return {input:{...input,points},output:points.map(p=>hanOverpass(c,...p)??null)}
  }}
