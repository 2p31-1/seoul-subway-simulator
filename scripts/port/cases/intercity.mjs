// scene/intercity.ts: 노선마다 지나는 일반열차의 시각표 경로와, 주행하는 동안 보이는 차량의 자세를 기록한다.
import fs from 'node:fs'
import {Scene,Vector3} from 'three'
import {Course} from '../../../src/course.ts'
import {departure} from '../../../src/seoul/network.ts'
import {IntercityTraffic,intercityClock,intercityPosition} from '../../../src/scene/intercity.ts'
import {gapAt} from '../../../src/scene/way.ts'
import {line} from './operations.mjs'

const db=JSON.parse(fs.readFileSync(new URL('../../../public/data/seoul.json',import.meta.url)))
export function clocks(){
  const rows=[]
  for(const [start,day] of [[0,undefined],[0,0],[0,1]])for(let elapsed=-4000;elapsed<900000;elapsed+=7919.25){
    const service=day===undefined?undefined:{day,start}
    const sim={plan:{service},environmentStart:Date.UTC(2026,11,18,20,0,0),elapsed,serviceTime:start+elapsed}
    const {day:d,time}=intercityClock(sim)
    rows.push([day??null,elapsed,sim.environmentStart,d,time])
  }
  return rows
}
export async function* intercity(){
  for(const key of ['K1','K1S','K1D','K1G','Kc','Kf','Kh','K3'])for(const dir of [1,-1]){
    const n=db[key].stops.length
    const {plan,tracks}=departure(db,key,dir===1?0:n-1,dir)
    const c=new Course(plan.line,dir,tracks),scene=new Scene(),traffic=new IntercityTraffic(scene,c)
    await traffic.open()
    const paths=traffic.paths.map(p=>[p.number,p.kind,p.days,p.forward,p.viaGm,p.stopGm,p.calls.map(q=>[q.at,q.time,!!q.pass])])
    const positions=traffic.paths.slice(0,60).map(p=>{
      const a=p.calls[0].time-90,b=p.calls.at(-1).time+90
      return Array.from({length:60},(_,i)=>{
        const t=a+(b-a)*i/59
        return [t,intercityPosition(p,t)??null]
      })
    })
    const runs=[]
    // 열차가 노선 위를 지나는 시각과 자리를 골라, 그 둘레에서 앞지르거나 마주치게 한다.
    const meets=[]
    const rail=traffic.crossing?.rail
    const jungnang=c.stations.find(s=>s.stop.code==='K119')?.d
    for(let r=0;r<24;r++){
      const day=r%4===3?1:0,weekday=String(day?7:1)
      const flyover=r%8===7&&rail,paths=(flyover?traffic.crossing.paths:traffic.paths).filter(p=>p.days.includes(weekday))
      if(!paths.length)break
      const path=paths[(r*37+11)%paths.length],a=path.calls[0].time,z=path.calls.at(-1).time
      const near=d=>flyover?d>rail.start+90&&d<rail.end-90:r%2&&jungnang!==undefined?Math.abs(d-jungnang)<250:d>0&&d<c.length
      const times=Array.from({length:4000},(_,i)=>a+(z-a)*(i+.5)/4000).filter(t=>near(intercityPosition(path,t)))
      if(!times.length)continue
      const t=times[Math.floor(times.length*((r*.29+.31)%1))],d=intercityPosition(path,t)
      meets.push({r,day,start:t-120,from:(flyover?rail.yongsan+dir*d:d)-(r%3?19.4*120:0)+(r%5-2)*90})
    }
    if(!meets.length)meets.push({r:0,day:0,start:30000,from:500})
    for(const {r,day,start,from} of meets){
      const speed=r%3?19.4:0
      const service={start,day,times:{},opposing:[]}
      // 일부 운행은 역마다 급행을 먼저 보내는 시각표를 갖는다.
      if(r%6===4)for(const s of c.stations)service.times[s.i]=[s.i,start,start+900,start+80,'급행',start+200]
      c.track.service=service
      plan.service=service
      const ticks=[]
      for(let k=0;k<70;k++){
        const elapsed=k*4.25,position=Math.max(0,Math.min(c.length-1,from+speed*elapsed))
        const sim={plan,course:c,environmentStart:0,elapsed,serviceTime:start+elapsed,position}
        const other=[]
        if(r%2)for(let i=0;i<8;i++){
          const at=position+400-k*9-i*20
          const p=c.place(at,gapAt(c,at))
          other.push({visible:i%5!==4,position:new Vector3(p.x,p.y,p.z)})
        }
        traffic.update(sim,other)
        const trains=[...traffic.models].map(([path,m])=>{
          const road=traffic.paths.indexOf(path)
          return [road<0?'flyover':'road',road<0?traffic.crossing.paths.indexOf(path):road,path.kind,
            m.cars.flatMap((car,i)=>car.visible?[[i,car.position.x,car.position.y,car.position.z,car.rotation.x,car.rotation.y,car.rotation.z]]:[])]
        })
        ticks.push([elapsed,position,other.filter(o=>o.visible).map(o=>[o.position.x,o.position.z]),trains])
      }
      runs.push({service:{start,day,times:Object.entries(service.times)},ticks})
    }
    const {service:_,...track}=c.track
    yield {key,dir,line:line(plan.line),track,paths,positions,runs}
    traffic.dispose()
  }
}
