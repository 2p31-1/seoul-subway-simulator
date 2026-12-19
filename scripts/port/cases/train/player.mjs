// 플레이어가 타는 열차. world.ts의 buildTrain과 passengerChoice를 실제 노선 자료로 실행하고,
// 칸마다 보이는 물체의 자리·그림자·재질 종류, CCTV 화면, 노선 화면을 다시 그린 횟수, 안내 화면이 바뀐 때를 적는다.
import {Vector3} from 'three'
import {RailWorld} from '../../../../src/scene/world.ts'
import {random} from '../../../../src/scene/geometry.ts'
import {network,trip} from '../../fixture.mjs'
// 계통, 방향, 차량. 1호선 312편성과 2~8호선에는 CCTV가 있다.
const sets=[['K1',1,'312025'],['K1',-1,'5111'],['K2',1],['K2S',1],['K3',-1],['K4',1],['K5',1],['K5',-1],['K6',1],['K7',-1],['K8',1],
  ['K9',1],['Ke',1],['Ko',1],['Kj',1],['Kp',1]]
const plain='MeshBasicMaterial MeshLambertMaterial'.split(' ')
function look(w){
  const cars=w.train.cars.map(car=>{
    car.updateMatrixWorld(true)
    const list=[]
    car.traverse(o=>{
      if(!o.isMesh)return
      const own=plain.includes(o.material.type)
      list.push({id:o.id,at:[...o.matrixWorld.elements],points:o.geometry.attributes.position.count,cast:o.castShadow,receive:o.receiveShadow,
        kind:own?o.material.type:o.material.customProgramCacheKey(),front:own?o.material.side===0:null,toneMapped:o.material.toneMapped})
    })
    // 이어 붙인 차례가 아니라 내용으로 견준다. 그리는 순서는 train/index가 본다.
    return list.sort((a,b)=>a.kind<b.kind?-1:a.kind>b.kind?1:a.points-b.points||a.at[12]-b.at[12]||a.at[14]-b.at[14]||a.cast-b.cast)
      .map(({id,...rest})=>rest)
  })
  let route=0,screen
  w.train.cars.forEach(c=>c.traverse(o=>{if(o.isMesh&&o.material.type==='MeshLambertMaterial')route=o.material.map.version}))
  w.train.cars.forEach(c=>c.traverse(o=>{if(o.isMesh&&o.material.customProgramCacheKey()==='rail-v3-screen')screen=o.material.map.version}))
  return {screen,look:{cars,route}}
}
const cases={}
for(const [code,dir,vehicle] of sets)cases[[code,dir,vehicle??''].join(' ')]=async()=>{
  const net=await network(),{course,input}=await trip(code,dir>0?0:-1,dir,vehicle),rng=random(77)
  const calls=course.stations.slice(0,9),w=Object.create(RailWorld.prototype),added=[]
  const sim={plan:{train:rng()<.5?{number:'3021',type:'급행'}:undefined,service:undefined},destination:calls.at(-1).stop.name,
    calls,environmentStart:1.7e12,elapsed:0}
  Object.assign(w,{sim,course,net,mode:'cab',car:0,scene:{add:(...o)=>added.push(...o)}})
  w.buildTrain()
  const n=w.train.cars.length
  w.train.cars.forEach((car,i)=>car.position.copy(new Vector3(i*.25,1,i*20)))
  const first=look(w),out=[first.look],drawn=[],steps=[]
  let version=first.screen
  const step=s=>{
    steps.push(s)
    if(s.clock!==undefined)sim.elapsed=s.clock-sim.environmentStart/1000-9*3600
    if(s.car!==undefined)w.passengerChoice(s.car,false)
    else w.train.update(s.speed,s.notch,s.left,s.right,s.time,s.next,s.atStation,s.limit,s.side,s.remaining,s.display??undefined)
    const now=look(w)
    out.push(now.look);drawn.push(now.screen>version);version=now.screen
  }
  const names=course.line.stops.map(s=>s.name)
  const display=(now,number,others)=>({stations:names,position:1.5,dir,number,now,ato:false,calls:[],itinerary:names.slice(0,5),markerDir:dir,stopped:false,
    others:Array.from({length:others},(_,i)=>({number:String(3000+i),position:i+.5,dir,stopped:false}))})
  const start=sim.environmentStart/1000+9*3600
  const run=(time,next,d,clock=start)=>step({clock,speed:33.4,notch:2.4,left:0,right:0,time,next,atStation:false,limit:80.2,side:1,remaining:500,display:d})
  run(1,names[1],null)
  // 시각만 흐르면 시계가 있는 화면만 다시 그린다.
  run(1.01,names[1],null,start+20);run(1.02,names[1],null,start+80)
  run(1.1,names[1],display(40000,'3021',2))
  run(1.2,names[1],display(40000,'3021',2))
  run(1.3,names[1],display(40001,'3021',2))
  run(1.4,names[2],display(40001,'3021',2))
  run(1.5,names[2],display(40001,'3021',3))
  step({car:1});run(1.6,names[2],display(40009,'3021',3))
  step({car:n+4});step({car:0});run(1.7,names[2],display(40009,'3021',3))
  return {input:{...input,net:Object.values(net).map(l=>({...l,path:[]})),destination:sim.destination,number:sim.plan.train?.number??null,type:sim.plan.train?.type??null,calls:calls.map(c=>c.stop),steps},
    output:{looks:out,drawn,feed:!!w.saloonMonitor}}
}
export default cases
