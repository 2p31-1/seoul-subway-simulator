// 실제 편성 둘을 조금씩 떼어 놓으며 닿기 시작하는 거리를 이분법으로 찾는다. 차체를 고르는 규칙과 크기가 모두 드러난다.
import {Scene} from 'three'
import {makeTrain} from '../../../../src/train/index.ts'
import {makeIntercity} from '../../../../src/train/intercity.ts'
import {trainContact} from '../../../../src/scene/train-contact.ts'
import {stop} from '../train/index.mjs'
import {sets} from '../train/fleet-list.mjs'
const stops=[stop('가','10'),stop('나','11'),stop('다','12')]
export function edges(player,others,touch){
  const out=[],ends=n=>[...new Set([0,Math.min(1,n-1),n-1])]
  // 다른 차량은 서로 닿지 않게 멀리 둔다.
  player.forEach((c,i)=>{c.position.set(i*1000,1,0);c.rotation.set(.01,.02,.03,'YXZ')})
  others.forEach((c,j)=>{c.position.set(j*1000,5000,0);c.rotation.set(-.01,.05,0,'YXZ')})
  for(const i of ends(player.length))for(const j of ends(others.length))for(const [x,y,z] of [[1,0,0],[-1,0,0],[0,1,0],[0,-1,0],[0,0,1],[0,0,-1]]){
    const p=player[i].position,q=others[j]
    let near=0,far=40
    for(let k=0;k<30;k++){
      const m=(near+far)/2
      q.position.set(p.x+x*m,p.y+y*m,z*m)
      const hit=touch()
      if(hit)near=m
      else far=m
    }
    q.position.set(p.x+x*near,p.y+y*near,z*near)
    const hit=touch()
    out.push([near,hit?.car??-1,hit?.side??0])
    q.position.set(j*1000,5000,0)
  }
  return out
}
const end=vehicle=>vehicle==='5001'?'가':'다'
const set=(code,vehicle,lowDetail)=>{
  const calls=vehicle==='5001'?[...stops].reverse():stops
  return makeTrain(code,end(vehicle),'1234',stops,{vehicle,calls,lowDetail})
}
const cases={}
for(const [code,vehicle] of sets)cases[code+(vehicle??'')]=()=>{
  const scene=new Scene(),player=set(code,vehicle,false),other=set(code,vehicle,true)
  scene.add(...player.cars,...other.cars)
  const touch=()=>trainContact(player,{cars:other.cars}),output=[]
  // 차내를 보이는 칸은 세밀한 차체로 바뀐다.
  for(const car of [0,player.cars.length-1]){player.setInteriorCar(car);output.push(edges(player.cars,other.cars,touch))}
  return {input:{code,vehicle:vehicle??null,destination:end(vehicle)},output}
}
for(const kind of ['ktx','sancheon','eum','cheongryong','mugunghwa','itx'])cases[kind]=()=>{
  const scene=new Scene(),player=set('K1','312025',false),guest=makeIntercity(kind)
  scene.add(...player.cars,...guest.cars)
  return {input:{kind,code:'K1',vehicle:'312025',destination:'다'},output:[edges(player.cars,guest.cars,()=>trainContact(player,undefined,{activeTrains:[guest]}))]}
}
export default cases
