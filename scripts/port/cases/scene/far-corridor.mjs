// 원경 도로·측선·본선 띠. 웹은 카메라가 칸을 넘을 때마다 세 버퍼를 다시 채우므로 노선을 따라가며 매번 통째로 비교한다.
import * as T from 'three'
import {FarCorridor,corridorAxes,openCuts} from '../../../../src/scene/far-corridor.ts'
import {RoadGrade} from '../../../../src/scene/road-grade.ts'
import {guroBounds} from '../../../../src/scene/guro-junction.ts'
import {Clearance} from '../../../../src/scene/clearance.ts'
import {trip} from '../../fixture.mjs'
import {streets,land as base} from './roads.mjs'
import {junction} from './seongsu-roads.mjs'
// Rust의 far_corridor 시험에 같은 식이 있다.
const land={...base,railPierClear:(x,z,r)=>Math.floor((x+r)/37)%4!==1,
  backgroundTracks:(i,j)=>(i+j)%3?[]:[0,1].map(n=>{
    const x=i*250+40+n*31,z=j*250+60
    return {x,z,u:x+9+n,v:z+14,y:base.ground(x,z)+n*.4,h:base.ground(x+9+n,z+14)+.2}
  })}
const layer=l=>{
  if(!l.mesh.visible)return null
  const g=l.mesh.geometry,n=g.drawRange.count
  const data=l.buffer.array.slice(0,n/6*28)
  return {data,index:Uint32Array.from(g.index.array.slice(0,n))}
}
// 60 m 조각이 구로 분기 전체와 모든 교량 경계를 지나도록 노선 끝까지 훑는다.
const run=(route,from=0,dir=1,step=2600,town=9000)=>async()=>{
  const {course:c,input}=await trip(route,from,dir),roads=await streets()
  const grade=new RoadGrade(c,land,new Clearance(c),roads)
  const far=new FarCorridor(new T.Scene(),c,land,roads,grade)
  const views=[],output=[]
  const look=(d,low,models,distance,extent)=>{
    const p=c.frame(d)
    views.push([p.x,p.z,+low,+models,distance??NaN,...extent??[NaN,NaN]])
    far.update(p.x,p.z,true,true,low,'day',extent,distance,models)
    output.push([layer(far.street),layer(far.yard),layer(far.track)])
  }
  const blank={upload(){},show(){},mesh:{visible:false}}
  const whole=[far.street,far.yard]
  let next=0,n=0
  for(let d=0;d<c.length;d+=step,n++){
    // 도로는 크므로 드문드문 본다.
    const town_=d>=next
    if(town_)next=d+town
    ;[far.street,far.yard]=town_?whole:[blank,blank]
    far.tile=''
    look(d,n%3===1,n%4!==2,n%5===4?undefined:d,[d-300+n%7*.37,d+480+n%7*.37])
  }
  const fork=guroBounds(c)
  ;[far.street,far.yard]=[blank,blank]
  if(fork)look((fork.a+fork.b)/2,false,true,fork.a-4000,[fork.a-500,fork.a-400])
  const axes=[],cuts=[]
  for(let d=0;d<c.length;d+=97)axes.push(corridorAxes(c,d))
  for(let d=0;d<c.length;d+=1300)cuts.push(...openCuts(c,d,d+1300).flat())
  return {input:{...input,views,roads:await junction(route)},output:{axes,cuts:Float64Array.from(cuts),views:output}}
}
export default {
  K1:run('K1'),'K1 reverse':run('K1',-1,-1),K2:run('K2'),K3:run('K3'),K4:run('K4'),'K4 reverse':run('K4',-1,-1),
  K7:run('K7'),K9:run('K9'),Kc:run('Kc'),'Kc reverse':run('Kc',-1,-1),Ke:run('Ke'),Kf:run('Kf')
}
