// street-walkers.ts: 보도마다 생기는 사람과 걷는 자세를 기록한다.
import * as T from 'three'
import {streetWalkers,updateStreetWalkers,disposeStreetWalkers,walkingDensity} from '../../../../src/scene/street-walkers.ts'
import {random} from '../../../../src/scene/geometry.ts'

function density(){
  return Array.from({length:400},(_,k)=>[k*317.7-9000,walkingDensity(k*317.7-9000)])
}
function streets(){
  const r=random(60611),rows=[]
  for(let n=0;n<24;n++){
    const scene=new T.Scene(),kit={material:()=>new T.MeshStandardMaterial()}
    const groups=[0,1].map(()=>new T.Group())
    scene.add(...groups)
    const sides=Array.from({length:70},(_,k)=>{
      // 시험의 두 언어가 같은 식으로 다시 만들 수 있는 값만 쓴다.
      const row=[(r()-.5)*(k%5?400:60000),(r()-.5)*400,(r()-.5)*300],sign=r()<.5?-1:1,footpath=r()<.2
      const p={row,named:r()<.4,tile:k%2,sign,footpath,edge:3+r()*5,side:1.2+r()*2.4,from:r()*4,to:8+r()*60,width:4+r()*12,yaw:(r()-.5)*6,
        lampAt:r()<.5?r()*50:1e9,crossingAt:r()<.4?r()*50:1e9,block:r()<.4?r()*50:-1e9,slope:(r()-.5)*(k%9?.1:.5),wet:r()<.1?r()*40:1e9}
      const at=(t,q,y)=>new T.Vector3(row[0]*.01-q*Math.cos(p.yaw)+t*Math.sin(p.yaw),y+t*p.slope,row[1]*.2+q*Math.sin(p.yaw)+t*Math.cos(p.yaw))
      const land={water:(x,z)=>Math.abs(x-p.wet)<3,ground:(x,z)=>z>90?2:0}
      streetWalkers({kit,course:{line:{code:'K2'}},group:groups[p.tile]},land,[...row,0,0,0,0,0,0,...Array(13).fill(0),p.named?'길':0],
        {at,edge:p.edge,sign,side:p.side,from:p.from,to:p.to,width:p.width,yaw:p.yaw,lampAt:p.lampAt,crossingAt:p.crossingAt,footpath,
          blocked:(t,q)=>Math.abs(t-p.block)<1+q,clear:(v,gap)=>v.z<130-gap})
      return p
    })
    const views=Array.from({length:8},(_,k)=>{
      const eye=[(r()-.5)*(k<6?60:250),1+r()*20,(r()-.5)*120],time=r()*900,clock=r()*90000,low=k%3===2,hidden=k===5
      groups[1].visible=!hidden
      updateStreetWalkers(kit,scene,new T.Vector3(...eye),time,clock,true,low)
      const m=scene.getObjectByName('Seoul sidewalk walkers'),count=m?.visible?m.count:0
      // Instance와 같은 15개 수: 행렬의 네 열에서 위 세 행, 그리고 색.
      const pieces=Float32Array.from({length:count*15},(_,i)=>{
        const j=i%15,n=Math.floor(i/15)
        return j<12?m.instanceMatrix.array[n*16+Math.floor(j/3)*4+j%3]:m.instanceColor.array[n*3+j-12]
      })
      return [{eye,time,clock,low,hidden},pieces]
    })
    disposeStreetWalkers(kit)
    rows.push([{sides,views:views.map(v=>v[0])},views.map(v=>v[1])])
  }
  return rows
}

const pair=make=>()=>{const rows=make();return {input:rows.map(r=>r[0]),output:rows.map(r=>r[1])}}
export default {density:pair(density),streets:pair(streets)}
