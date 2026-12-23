// yongsan-traffic.ts: 공개 시각표에서 고른 KTX-이음과, 용산 고가를 지나는 편성의 대차 위치.
import rows from '../../../../native/metal/src/port/data/intercity-data.json' with {type:'json'}
import {yongsanCars,yongsanTraffic} from '../../../../src/scene/yongsan-traffic.ts'
import {course} from './west.mjs'
const lengths=[23.5,24.8,24.8,24.8,24.8,23.5]
// 요일은 순서 없는 집합이다.
const days=text=>[...text].reduce((mask,d)=>mask|1<<Number(d),0)
const point=p=>[p.s,p.x,p.y,p.z,p.dx,p.dz,p.yaw,p.pitch]
const list={}
for(const [key,type] of [['K1','급행'],['Kc'],['K3']])for(const dir of [1,-1])list[key+dir]=()=>{
  const {c,input}=course(key,dir,type),traffic=yongsanTraffic(c,rows),places=[]
  if(traffic)for(let at=traffic.rail.start-40;at<traffic.rail.end+40;at+=11.3)places.push(at)
  const cars=path=>places.map(at=>yongsanCars(traffic.rail,path,at,lengths)?.map(car=>[point(car.p),point(car.q)])??null)
  const one=forward=>traffic.paths.find(p=>p.forward===forward)
  return {input:{...input,lengths,places},output:traffic?{rail:[traffic.rail.start,traffic.rail.end,traffic.rail.yongsan,traffic.rail.from,traffic.rail.to],
    paths:traffic.paths.map(p=>[p.number,days(p.days),p.forward,p.calls.map(q=>[q.at,q.time])]),
    cars:[cars(one(1)),cars(one(-1))]}:null}
}
export default list
