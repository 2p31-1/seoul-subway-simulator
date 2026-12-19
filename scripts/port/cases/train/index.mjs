// makeTrain이 세운 편성: 칸마다 보이는 묶음의 자리와 내용, 그리고 몇 걸음 움직인 뒤의 재질 값과 제어기 자리.
import {FrontSide,ShaderLib,Vector3} from 'three'
import {getTrainSpec} from '../../../../src/train/fleet.ts'
import {makeTrain} from '../../../../src/train/index.ts'
import {digest} from './body.mjs'
import {sets} from './fleet-list.mjs'
const stop=(name,code)=>({name,code,en:name,d:0,x:0,y:0})
const steps=[[0,0,0,0,50000],[12,5,0,0,50000.2],[31.5,3,0,0,50001.4],[40,-4,0,0,50001.5],[8,-9,0,0,50002],[0,-9,.35,0,50002.1],[0,0,1,1,50002.6]]
const digests=new WeakMap()
function once(g){let d=digests.get(g);if(!d)digests.set(g,d=digest(g));return d}
const matrix=m=>[...m.elements]
function look(train){
  const views=[]
  const cars=train.cars.map(car=>{
    car.updateMatrixWorld(true)
    const out=[]
    car.traverse(o=>{
      if(!o.isMesh)return
      const a=o.geometry.attributes,m=o.material
      if(!a.railFinish){
        views.push({at:matrix(o.matrixWorld),shadow:[o.castShadow,o.receiveShadow],position:a.position.array,normal:a.normal.array,uv:a.uv.array,color:m.color.toArray(),
          emissive:m.emissive?.toArray()??[0,0,0],toneMapped:m.toneMapped,front:m.side===FrontSide})
        return
      }
      out.push({saloon:/saloon|controller/.test(o.parent.name),at:matrix(o.matrixWorld),shadow:[o.castShadow,o.receiveShadow],
        kind:o.material.customProgramCacheKey(),mesh:once(o.geometry),id:o.id})
    })
    // 같은 거리의 물체는 만든 순서(id)로 그려진다.
    return out.sort((a,b)=>b.saloon-a.saloon||a.id-b.id).map(({id,...rest})=>rest)
  })
  let body
  train.cars[0].traverse(o=>{if(o.isMesh&&o.name.endsWith(' / body'))body??=o.material})
  const shader={uniforms:{},vertexShader:ShaderLib.standard.vertexShader,fragmentShader:ShaderLib.standard.fragmentShader}
  body.onBeforeCompile(shader)
  const u=shader.uniforms
  return {cars,views,moving:[u.railDoors,u.railHeadlamps,u.railBays,u.railMotion].map(v=>v.value.toArray())}
}
const cases={}
for(const [code,vehicle] of sets)cases[code+(vehicle??'')]=()=>{
  // 5호선은 부르는 순서로 편성의 방향이 정해진다.
  const stops=[stop('가','10'),stop('나','11'),stop('다','12')],destination=vehicle==='5001'?'가':'다'
  const calls=vehicle==='5001'?[...stops].reverse():stops
  const train=makeTrain(code,destination,'1234',stops,{vehicle,calls})
  train.cars.forEach((car,i)=>car.position.copy(new Vector3(i*.25,1,i*20)))
  const last=train.cars.length-1
  const start=look(train)
  train.setLamps(false,true)
  for(const [speed,notch,left,right,time] of steps)train.update(speed,notch,left,right,time,'나')
  const moved=look(train)
  train.setInteriorCar(last);train.setInteriorCar(1.7)
  return {input:{code,vehicle:vehicle??null,destination,steps,ride:null},output:{length:train.length,doors:train.doors,
    eyes:[train.cab.toArray(),train.passenger.toArray()],start,moved,switched:look(train)}}
}
// 세계는 승객이 탄 편성의 부품마다 그림자를 켠다(world.ts의 buildTrain, passengerChoice).
const light=car=>car.traverse(o=>{if(o.isMesh){o.castShadow=!o.material.transparent;o.receiveShadow=true}})
for(const [code,first,next] of [['K2',0,3],['K3',0,9],['K3',4,0],['K7',2,7],['Kl',0,1],['Kb',0,2]])cases[`${code} ride ${first} ${next}`]=()=>{
  const train=makeTrain(code,'다','1234',[stop('가','10'),stop('다','12')],{})
  train.setInteriorCar(first)
  train.cars.forEach(light)
  const start=look(train).cars
  train.setInteriorCar(next)
  light(train.cars[next])
  return {input:{code,vehicle:null,ride:[first,next]},output:{start,next:look(train).cars}}
}
export default cases
