// scene/intercity.ts: 주행하는 동안 보이는 일반열차와 차량의 자세.
import {Scene,Vector3} from 'three'
import {IntercityTraffic,intercityPosition} from '../../../../src/scene/intercity.ts'
import {gapAt} from '../../../../src/scene/way.ts'
import {lines} from '../seoul/intercity-schedule.mjs'
import {trip} from '../../fixture.mjs'

async function ride(key,dir){
  const {plan,course:c,input}=await trip(key,dir===1?0:-1,dir)
  const traffic=new IntercityTraffic(new Scene(),c)
  await traffic.open()
  const runs=[],output=[]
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
    const ticks=[],seen=[]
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
      ticks.push([elapsed,position,other.filter(o=>o.visible).map(o=>[o.position.x,o.position.z])]);seen.push(trains)
    }
    runs.push({service:{start,day,times:Object.entries(service.times)},ticks});output.push(seen)
  }
  const {service:_,...track}=c.track
  return {input:{...input,track,runs},output}
}
export default Object.fromEntries(lines.map(([key,dir])=>[key+' '+dir,()=>ride(key,dir)]))
