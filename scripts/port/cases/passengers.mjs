// passengers.ts·boarding.ts: 승객 모델, 승하차 순서, 객실과 승강장 배치를 기록한다.
import fs from 'node:fs'
import {gunzipSync} from 'node:zlib'
import * as T from 'three'
import {Course} from '../../../src/course.ts'
import {departure} from '../../../src/seoul/network.ts'
import {corridorRuns,departures} from '../../../src/seoul/service.ts'
import {Boarding,exitWalk,platformLane,terminalQueue} from '../../../src/scene/boarding.ts'
import {Passengers,commuter} from '../../../src/scene/passengers.ts'
import {PlatformBatch,platformExits,underpassSteps} from '../../../src/scene/platform-access.ts'
import {random} from '../../../src/scene/geometry.ts'

const services=new URL('../../../public/data/service/',import.meta.url)
const db=JSON.parse(fs.readFileSync(new URL('../../../public/data/seoul.json',import.meta.url)))

/** 서 있는 모델 열 개와 앉은 모델 열 개. */
export function models(){
  const rows=[]
  for(const sitting of [false,true])for(let id=0;id<10;id++){
    const g=commuter(id,sitting),of=a=>Array.from(a.array)
    g.computeBoundingSphere()
    const {center,radius}=g.boundingSphere
    rows.push({id,sitting,position:of(g.attributes.position),normal:of(g.attributes.normal),color:of(g.attributes.color),
      index:of(g.index),morph:(g.morphAttributes.position??[]).map(of),sphere:[...center.toArray(),radius]})
  }
  return rows
}

const pick=e=>[e.d,e.x,e.y,e.endD,e.endX,e.endY,e.width,e.steps]
/** 계단 폭과 방향, 층계참이 다른 출구로 걸어가는 자세. */
export function exits(){
  const r=random(4417),rows=[]
  for(let n=0;n<600;n++){
    const list=Array.from({length:n%4},()=>{
      const dir=r()<.5?-1:1,d=(r()-.5)*120,x=(r()<.5?-1:1)*(2.4+r()*5),steps=[0,38,42,24][Math.floor(r()*4)]
      const endY=r()<.2?1.1+r()*4:1.1-r()*7
      return {d,x,y:1.1,endD:d+dir*(steps===38?13.3:4+r()*15),endX:x+(r()-.5)*(n%3),endY:steps?endY:1.1,width:.6+r()*2,steps}
    })
    const d=(r()-.5)*130,edge=1.55+r()*.4,id=Math.floor(r()*10)
    const x=(n%2?-1:1)*platformLane(list,edge,id)
    const poses=Array.from({length:24},(_,k)=>{
      const p=exitWalk(list,d,x,id,k*k*.21-.1)
      return p?[p.d,p.x,p.y,p.yaw,p.stride,p.lift]:null
    })
    rows.push({list:list.map(pick),d,edge,id,x,poses})
  }
  return rows
}
export function queues(){
  const r=random(93),rows=[]
  for(let n=0;n<200;n++){
    const doors=[[-7.08,-2.36,2.36,7.08],[-6.2,0,6.2],[-6.72,6.72]][n%3]
    const seats=Array.from({length:Math.floor(r()*54)},()=>({id:Math.floor(r()*10),height:.9+r()*.1,side:r()<.5?-1:1,z:Math.round((r()-.5)*40)*.45}))
    rows.push({doors,seats:seats.map(s=>[s.id,s.height,s.side,s.z]),queue:terminalQueue(seats,doors).map(q=>
      [q.rider.id,q.rider.z,q.door,q.rise,q.aisle,q.walk,q.atDoor,q.start,q.pace])})
  }
  return rows
}

const person=r=>r?[r.id,r.height]:null
function track(c){
  const {opposite,changeAt,sections,han,path,stops,zones,profile}=c.track
  const {code,max,stops:names,train}=c.line
  return {code,max,dir:c.dir,names:names.map(s=>({name:s.name,code:s.code,transfers:s.transfers??null,d:s.d})),
    train:{code:train.code,number:train.number,count:train.count,length:train.length,width:train.width,floor:train.floor,
      gauge:train.gauge,doors:train.doors,doorWidth:train.doorWidth},
    opposite:opposite??null,changeAt:changeAt??null,sections:sections??null,road:han?.road??null,path,zones,profile,
    stops:stops.map(s=>({d:s.d,i:s.i,side:s.side,span:s.span??null,platformLength:s.platformLength??null}))}
}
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
function mainline(key,dir){
  const n=db[key].stops.length
  for(const day of [0,1]){
    const runs=corridorRuns(JSON.parse(gunzipSync(fs.readFileSync(new URL(key.slice(0,2)+'-'+day+'.bin',services)))),key)
    for(let index=dir===1?0:n-1;index>=0&&index<n;index+=dir)for(const booking of departures(runs,key,index,dir,day)){
      let trip
      try{trip=departure(db,key,index,dir,booking)}catch{continue}
      const {plan,tracks}=trip,track=tracks[key][dir===1?0:1]
      if(track.han?.road==='main'&&plan.line.stops.some(s=>s.code==='141'))return trip
    }
  }
  throw Error('구로를 본선으로 지나는 열차가 없다: '+key+' '+dir)
}
/** 접근, 개문, 폐문, 출발을 이어 돌리며 매 순간의 배치를 기록한다. */
export function stops(){
  return trips.map(([key,dir,at,car,withExits,vehicle])=>{
    if(!db[key])throw Error('없는 계통: '+key)
    const n=db[key].stops.length,main=typeof at==='string'
    const {plan,tracks}=main?mainline(key,dir):departure(db,key,dir===1?0:n-1,dir,undefined,vehicle)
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
    const frames=[],hour=(key.charCodeAt(1)*7+index+40)%19+5.3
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
      for(const [id,m] of people.people)if(m.visible)groups.push({id,matrix:Array.from(m.instanceMatrix.array.slice(0,m.count*16)),
        weights:m.morphTexture?Array.from({length:m.count},(_,i)=>Array.from(m.morphTexture.image.data.slice(i*5+1,i*5+5))).flat():[]})
      groups.sort((a,b)=>a.id-b.id)
      frames.push({position:s.position,speed:s.speed,phase:s.phase,doors:s.doors,stage:s.stage,elapsed:s.elapsed,clock:s.serviceTime,
        current:s.current.index,target:s.target.index,unloading,enabled,eye:eye.toArray(),worlds,groups})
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
    const result={key,course:track(c),station:index,car:rider,exits:platformExits(c,st).map(pick),frames}
    people.dispose()
    return result
  })
}
/** 빠르게 건너뛴 경고음과 재개문, 같은 열차의 다음 역까지 문마다의 교대 상태. */
export function doors(){
  const rows=[]
  for(let n=0;n<40;n++){
    const r=random(n*71+5),list=[0,1,2].map(k=>({i:n*3+k,index:k,d:k*900,edge:1.7,half:99,stop:{transfers:r()<.5?['x']:undefined}}))
    const flow=new Boarding(),s={phase:'open',stage:0,doors:1,speed:0,position:0,elapsed:0,current:list[0],final:list[2]},steps=[]
    for(let k=0,at=0;k<60;k++){
      if(k&&k%20===0)at++
      const st=list[at],q=r()
      s.elapsed+=r()*1.4;s.stage=q<.25?0:s.stage+r()*.8
      s.phase=q<.45?(at===2?'end':'open'):q<.6?'closing':q<.7?'closed':q<.8?'driving':q<.9?'stopped':'open'
      s.doors=r()<.85?1:.4;s.speed=s.phase==='driving'?3:0;s.position=st.d+r()*.5;s.current=r()<.9?st:list[0]
      const count=n%5===4&&k===10?12:8,density=r(),end=s.phase==='end'?k%20*.5:0
      const revision=flow.update(s,st,count,density,end)
      steps.push({at,phase:s.phase,stage:s.stage,elapsed:s.elapsed,doors:s.doors,speed:s.speed,position:s.position,current:s.current.index,
        count,density,end,revision,state:flow.doors.map(d=>[person(d.aboard),d.leaving,person(d.entering),person(d.waiting),d.lane,d.delay,d.out,d.into]),
        walkers:flow.walkers.map(w=>[w.rider.id,w.rider.height,w.station.index,w.offset,w.door,w.start])})
    }
    rows.push({stations:list.map(p=>[p.i,p.d,!!p.stop.transfers]),steps})
  }
  return rows
}
