// 신분당선·GTX-A 굴의 구간표, 구간 끝, 벽의 등과 케이블 받침, 둥근 굴 두 개로 갈라지는 벽.
// Rust 쪽은 scene/bores.rs의 시험이다.
import {boreEnds,lowFittings,ringWall,slabTrack,surveyedBores,wallFittings} from '../../../../src/scene/bores.ts'
import {Batch} from '../../../../src/scene/geometry.ts'
import {surfaces,trip} from '../../fixture.mjs'
const gaps=[3.6,4.31,5.2,9.4],cases={}
for(const [route,from] of [['Kg',0],['Ko',0],['KoS',0],['Kb',0]])for(const dir of [1,-1])cases[route+' '+dir]=async()=>{
  const {course:c,input}=await trip(route,dir>0?from:-1,dir),b=new Batch(c,await surfaces()),mid=c.length/2
  for(const sign of [-1,1]){
    const fit=lowFittings(c,mid)
    if(fit)wallFittings(b,mid,mid+42.5,sign,d=>sign*(4+d*.001),.1,fit)
  }
  gaps.forEach((gap,i)=>ringWall(b,mid+60+i*5,i%2?1:-1,gap,2.55,2.72,2.1))
  b.finish()
  return {input:{...input,gaps},output:{bores:surveyedBores(c).map(p=>[p.a,p.z,p.form]),ends:boreEnds(c),slab:slabTrack(c),model:b.group}}
}
export default cases
