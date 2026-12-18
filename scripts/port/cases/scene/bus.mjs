// bus-routes.ts·bus-shelter.ts: 정류장 검색, 노선 배정, 정류장 자리와 시설.
import {Vector3} from 'three'
import {busTerminals,getBusRoute,nearbyBusStops} from '../../../../src/scene/bus-routes.ts'
import {busBerth,drawStop,shelter} from '../../../../src/scene/bus-shelter.ts'
import {random} from '../../../../src/scene/geometry.ts'
import {batch,ops} from './city-kit.mjs'
import {canvasMap} from '../../../../src/scene/materials.ts'

const rng=random(330),places=[[NaN,0,100,1],[0,0,-1,1]]
for(let i=0;i<500;i++)places.push([(rng()-.4)*30000,(rng()-.5)*30000,i%50?rng()*900:2500,(rng()-.5)*1000])
const stops=nearbyBusStops(0,4000,2500)
const berths=stops.filter((s,i)=>i%9===0).map((stop,i)=>{
  const rows=[0,1,2].map(k=>{
    const a=rng()*7,q=(rng()-.5)*14,l=8+rng()*40,t=rng()*l,dx=Math.sin(a),dz=Math.cos(a)
    const x=stop.x-dx*t+dz*q,z=stop.z-dz*t-dx*q
    const row=Array(25).fill(0);row.splice(0,9,x,z,x+dx*l,z+dz*l,[6,7,11,14,20,5][Math.floor(rng()*6)],+(rng()<.06),rng()<.8?2:0,rng()<.8?2:0,+(rng()<.06))
    if(rng()<.3){row[11]=1;row[18]=Math.floor(rng()*l*10)}
    if(rng()<.3){row[16]=12;row[17]=8}
    row[24]=+(rng()<.1)
    return row
  })
  return {at:[stop.x,stop.z],id:stop.id,rows,yaw:rng()*6}
})
const find=({at,id})=>nearbyBusStops(...at,.5).find(s=>s.id===id)
const chosen=berths.map(b=>[b,busBerth(find(b),b.rows)])
const standing=chosen.filter(([,m])=>m).slice(0,120)
export default {
  stops:()=>({input:places,output:places.map(([x,z,r,seed])=>[nearbyBusStops(x,z,r).map(s=>s.id),getBusRoute(x,z,'blue',seed),getBusRoute(x,z,'green',seed)])}),
  terminals:()=>({input:null,output:Object.entries(busTerminals)}),
  berths:()=>({input:berths,output:chosen.map(([b,m])=>m?[m.stop.id,b.rows.indexOf(m.row),m.sign,m.t,m.span]:null)}),
  shelters:()=>({input:standing.map(([b])=>b),output:standing.map(([b,m])=>{
    const street=batch(),signs=[]
    const sin=Math.sin(b.yaw),cos=Math.cos(b.yaw)
    const at=(t,q,y)=>new Vector3(m.row[0]+t*sin+q*cos,30+.02*t+y,m.row[1]+t*cos-q*sin)
    shelter(street,{post:(_,key,p,yaw,w,h)=>signs.push([key,p,yaw,w,h])},m,at,b.yaw)
    return {signs,draws:street.finish().group}
  })}),
  signs:()=>{
    const keys=['stop|용산전자상가10동|03134|505,400|5012,0017','stop|서울역버스환승센터|02005|100,150,151,162|','stop|가|1||1']
    return {input:keys.map(key=>[key,ops(canvasMap(256,64,c=>drawStop(c,key)))]),output:keys.map(()=>'same')}
  }
}
