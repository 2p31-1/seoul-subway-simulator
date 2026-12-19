// yard-supplies.ts: 노량진 강변 쪽 선로 사이의 침목·레일 더미, 잡목, 구장 옆 철강 자재.
import {yardSupplies} from '../../../../src/scene/yard-supplies.ts'
import {Batch} from '../../../../src/scene/geometry.ts'
import {trip,surfaces} from '../../fixture.mjs'

const run=(route,from,dir,foliage,step)=>async()=>{
  const {course,input}=await trip(route,from,dir),kit=await surfaces(),n=course.track.han.noryangjin
  if(foliage)kit.set('Seoul foliage',kit.material('base').clone())
  const b=new Batch(course,kit),sections=[]
  for(let d=n-650;d<n+650;d+=step)sections.push([d,d+step])
  for(const [a,z] of sections)yardSupplies(b,a,z)
  return {input:{...input,foliage,sections},output:b.finish().group}
}
export default {down:run('K1',0,1,true,60),up:run('K1',-1,-1,true,60),limited:run('K1S',0,1,false,47)}
