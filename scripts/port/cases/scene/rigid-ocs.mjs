// 강체 전차선. 천장이 있는 터널형과 역 앞뒤의 개착 구간을 양방향으로 부른다.
import {Batch} from '../../../../src/scene/geometry.ts'
import {rigidOcs,rigidSection,tunnelOcs} from '../../../../src/scene/rigid-ocs.ts'
import {trip,surfaces} from '../../fixture.mjs'
const gap=d=>4.3+.002*(d%97)
const run=(route,from,dir)=>async()=>{
  const {course:c,input}=await trip(route,from,dir),kit=await surfaces()
  const build=f=>{const b=new Batch(c,kit);f(b);return b.finish().group}
  const tunnels=[],sections=[]
  for(let a=12.1;a<c.length;a+=1807.3)tunnels.push([a,a+60])
  for(const s of c.stations)for(let j=-14;j<14;j+=2){
    const a=s.d+j*60
    if(rigidSection(c,a+30)||j===0)sections.push([a,a+60])
  }
  const made=[]
  return {input:{...input,tunnels,sections},output:{
    tunnel:build(b=>{for(const [a,z] of tunnels)tunnelOcs(b,a,z,gap,5.86,(d,x)=>6+.01*x+.0001*(d%50))}),
    rigid:build(b=>{for(const [a,z] of sections){made.push(rigidOcs(b,a,z,()=>0,5.86));rigidOcs(b,a,z,gap,5.86)}}),made}}
}
export default Object.fromEntries(['Kd','Ke','Kg','K4','K1','K5','Kp'].flatMap(k=>[[k+'+',run(k,0,1)],[k+'-',run(k,-1,-1)]]))
