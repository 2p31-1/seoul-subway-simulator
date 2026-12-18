// passengers.ts: 승객 모델과, 열차가 역을 드나드는 동안 객실과 승강장의 배치를 기록한다.
import fs from 'node:fs'
import {gunzipSync} from 'node:zlib'
import * as T from 'three'
import {Course} from '../../../../src/course.ts'
import {departure} from '../../../../src/seoul/network.ts'
import {corridorRuns,departures} from '../../../../src/seoul/service.ts'
import {Passengers,commuter} from '../../../../src/scene/passengers.ts'
import {PlatformBatch,platformExits,underpassSteps} from '../../../../src/scene/platform-access.ts'
import {courseInput,data,trip} from '../../fixture.mjs'

const services=new URL('../../../../public/data/service/',import.meta.url)
const pick=e=>[e.d,e.x,e.y,e.endD,e.endX,e.endY,e.width,e.steps]
/** Instance처럼 행렬의 네 열에서 위 세 행. */
const columns=m=>Float32Array.from({length:m.count*12},(_,i)=>m.instanceMatrix.array[Math.floor(i/12)*16+Math.floor(i%12/3)*4+i%3])

// 계통, 방향, 정차역 번호(음수는 종점에서부터)나 역 번호, 승객이 있는 차량, 출구 유무, K1 차종
const trips=[['K1',1,12,3,true],['K1',-1,22,0,true,'5111'],['K1D',1,4,9,false,'312014'],['K1',1,30,6,false,'311047'],
  ['K2',1,4,0,true],['K2',-1,9,9,false],['K3',1,7,4,true],['K4',-1,15,2,false],
  ['K5',1,20,1,true],['K6',1,6,7,false],['K7',-1,30,5,true],['K8',1,5,0,false],['K9',1,11,5,true],['Ka',1,8,3,false],
  ['Kb',1,9,1,true],['Kc',-1,14,6,false],['Kd',1,20,5,true],['Ke',1,5,2,true],['Kf',-1,9,7,false],['Kg',1,3,4,true],
  ['Kh',1,5,3,true],['Ki',1,8,3,false],['Kj',1,4,1,false],['Kk',1,4,1,false],['Kl',1,4,1,false],['Km',-1,5,0,false],
  ['Kn',1,4,1,false],['Ko',1,1,7,false],['Kp',1,2,1,false],['Kp',-1,2,0,true],
  ['K5',1,-1,3,true],['K2S',1,-1,0,false],['K7',1,-1,7,true],['Kg',-1,-1,5,false],['Kp',1,-1,1,false],['Kd',-1,-1,5,true],
  ['K1S',1,'141',4,true],['K1S',-1,'141',9,true]]
/** 구로를 본선으로 통과하는 급행처럼, 시각표의 열차에서만 나오는 선로를 고른다. */
async function mainline(key,dir){
  const db=await data(),n=db[key].stops.length
  for(const day of [0,1]){
    const runs=corridorRuns(JSON.parse(gunzipSync(fs.readFileSync(new URL(key.slice(0,2)+'-'+day+'.bin',services)))),key)
    // 노선을 만드는 일이 오래 걸리므로 역마다 열차 종류별로 한 편만 본다.
    for(let index=dir===1?0:n-1;index>=0&&index<n;index+=dir)for(const booking of new Map(departures(runs,key,index,dir,day).map(b=>[b.run[1],b])).values()){
      let trip
      try{trip=departure(db,key,index,dir,booking)}catch{continue}
      const {plan,tracks}=trip,track=tracks[key][dir===1?0:1]
      if(track.han?.road==='main'&&plan.line.stops.some(s=>s.code==='141'))return trip
    }
  }
  throw Error('구로를 본선으로 지나는 열차가 없다: '+key+' '+dir)
}
/** 접근, 개문, 폐문, 출발을 이어 돌리며 매 순간의 배치를 기록한다. */
async function ride([key,dir,at,car,withExits,vehicle]){
  const main=typeof at==='string'
  const {plan,tracks}=main?await mainline(key,dir):await trip(key,dir===1?0:-1,dir,vehicle)
  const c=new Course(plan.line,dir,tracks),last=at<0,spec=c.line.train
  const index=main?c.stations.findIndex(p=>p.stop.code===at):last?c.stations.length-1:Math.min(at,c.stations.length-2),st=c.stations[index]
  if(withExits){
    const b=new PlatformBatch(c,{material:()=>new T.MeshBasicMaterial()})
    for(const k of [-1,1])underpassSteps(b,st.d+k*41,st.side*(st.edge+3.1),spec.floor-.026)
    b.registerExits(st,12,[{left:0,right:0},{left:0,right:0}])
  }
  const scene=new T.Scene(),people=new Passengers(scene)
  const cars=Array.from({length:spec.count},()=>new T.Group())
  scene.add(...cars)
  const train={...spec,cars},rider=Math.min(car,spec.count-1)
  const s={course:c,current:c.stations[Math.max(0,index-1)],target:st,final:c.stations.at(-1),plan:{service:{}},
    position:0,speed:0,phase:'driving',doors:0,stage:0,elapsed:0,serviceTime:0}
  const inputs=[],frames=[],hour=(key.charCodeAt(1)*7+index+40)%19+5.3
  function step(dt,offset,changes,unloading=0,view='seat',enabled=true){
    Object.assign(s,changes)
    s.elapsed+=dt;s.serviceTime=hour*3600+s.elapsed;s.position=st.d+offset
    const worlds=cars.map((g,i)=>{
      const p=c.coach(s.position+c.halfTrain-spec.length*(i+.5))
      g.position.set(p.x,p.y,p.z);g.rotation.set(p.pitch,p.yaw,p.roll,'YXZ')
      g.updateWorldMatrix(false,false)
      return [...g.matrixWorld.elements,g.rotation.y]
    })
    const eye=new T.Vector3(...view==='seat'?[spec.width/2-.6,spec.floor+1.2,.3]:view==='door'?[.1,spec.floor+1.5,spec.doors[0]+.5]:[0,9,0])
    cars[rider].localToWorld(eye)
    people.update(train,s,rider,eye,enabled,unloading)
    const groups=[]
    for(const [id,m] of people.people)if(m.visible)groups.push([id,columns(m),
      Float32Array.from({length:m.morphTexture?m.count*4:0},(_,i)=>m.morphTexture.image.data[(i>>2)*5+1+i%4])])
    groups.sort((a,b)=>a[0]-b[0])
    frames.push(groups)
    inputs.push({position:s.position,speed:s.speed,phase:s.phase,doors:s.doors,stage:s.stage,elapsed:s.elapsed,clock:s.serviceTime,
      current:s.current.index,target:s.target.index,unloading,enabled,eye:eye.toArray(),worlds})
  }
  step(0,-420,{speed:14})
  step(6,-70,{speed:7.5})
  const open=last?'end':'open'
  step(9,.31,{speed:0,phase:'stopped',current:st})
  step(1,.31,{phase:'opening',doors:.6,stage:.5})
  if(last)for(const t of [0,.4,1.1,1.9,2.6,3.3,4.2,5.5,7,9.3,12,16,21,30,44])step(0,.31,{phase:open,doors:1},t,t===4.2?'door':'seat')
  else{
    let before=0
    for(const t of [0,.3,.9,1.6,2.1,2.9,3.6,4.4,6,9]){step(t-before,.31,{phase:open,doors:1,stage:t},0,t===1.6?'door':t===2.9?'out':'seat');before=t}
    step(.5,.31,{phase:'closing',doors:1,stage:.5})
    step(1.2,.31,{phase:'closing',doors:.3,stage:1.7})
    step(1,.31,{phase:'closed',doors:0,stage:1})
    step(2,3.2,{phase:'driving',speed:2.1,target:c.stations[index+1]})
    step(1,3.2,{},0,'seat',false)
    step(8,60,{speed:11})
    step(9,240,{speed:15})
    step(11,c.stations[index+1].d-st.d-30,{speed:6})
  }
  const exits=platformExits(c,st).map(pick)
  people.dispose()
  const {service,...track}=c.track
  return {input:{...courseInput(c),track,station:index,car:rider,exits,frames:inputs},output:frames}
}
export default {
  models:()=>{
    const list=[false,true].flatMap(sitting=>Array.from({length:10},(_,id)=>commuter(id,sitting)))
    return {input:null,output:list.map(g=>{g.computeBoundingSphere();return [g,g.boundingSphere]})}
  },
  material:()=>({input:null,output:new Passengers(new T.Scene()).material}),
  ...Object.fromEntries(trips.map(t=>[t.slice(0,3).join(' '),()=>ride(t)]))
}
