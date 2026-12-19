// 실제 지형(도로 경사, 물, 측선, 건축 한계) 위에 세운 노선 주변의 전봇대와 송전탑.
import * as T from 'three'
import {Batch} from '../../../../src/scene/geometry.ts'
import {Clearance} from '../../../../src/scene/clearance.ts'
import {SeoulLand} from '../../../../src/scene/seoul-land.ts'
import {trip,surfaces} from '../../fixture.mjs'
import {junction} from './seongsu-roads.mjs'
const limit=40
let kit
const line=(route,from=0,dir=1)=>async()=>{
  const {course:c,input}=await trip(route,from,dir)
  kit??=await surfaces()
  const land=new SeoulLand(new T.Scene(),c,kit,new Clearance(c))
  await land.load()
  const power=land.power,{nodes,grids}=power.data
  // 앱에서는 선로가 먼저 놓여 공용 물체의 회전 순서가 YXZ로 남는다.
  new Batch(c,kit).box('base',0,0,0,1,1,1)
  // 열차가 노선을 지나는 동안 놓이는 칸에서 고르게 고른다.
  const pick=(grid,radius)=>{
    const near=new Set()
    for(let d=0;d<=c.length;d+=100){
      const p=c.frame(d),u=Math.floor(p.x/250),v=Math.floor(p.z/250)
      for(let i=u-radius;i<=u+radius;i++)for(let j=v-radius;j<=v+radius;j++)if(grid.has(i*8192+j))near.add(i*8192+j)
    }
    const all=[...near],n=Math.min(limit,all.length)
    return Array.from({length:n},(_,i)=>all[Math.floor(i*all.length/n)])
  }
  const street=pick(grids[0],1),towers=pick(grids[1],6)
  const build=(cells,high)=>cells.map(k=>power.build(nodes,grids[+high].get(k),high).group)
  const output={street:build(street,false),towers:build(towers,true)}
  const count=groups=>{let n=0;for(const g of groups)g.traverse(o=>{n+=o.count??0});return n}
  console.error(route,dir,'전봇대 칸',street.length,count(output.street),'송전탑 칸',towers.length,count(output.towers))
  return {input:{...input,roads:await junction(route),street:Float64Array.from(street),towers:Float64Array.from(towers)},output}
}
export default {
  K1:line('K1'),'K1 reverse':line('K1',-1,-1),K2:line('K2'),K3:line('K3'),K4:line('K4'),K5:line('K5'),K7:line('K7'),K9:line('K9'),
  Kb:line('Kb'),Kc:line('Kc'),Kd:line('Kd'),Ke:line('Ke'),Kf:line('Kf')
}
