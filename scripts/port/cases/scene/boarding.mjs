// boarding.ts: 출구까지 걷는 자세, 종점 하차 순서, 문마다의 교대를 기록한다.
import {Boarding,exitWalk,platformLane,terminalQueue} from '../../../../src/scene/boarding.ts'
import {random} from '../../../../src/scene/geometry.ts'

const pick=e=>[e.d,e.x,e.y,e.endD,e.endX,e.endY,e.width,e.steps]
/** 계단 폭과 방향, 층계참이 다른 출구로 걸어가는 자세. */
function exits(){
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
    rows.push([{list:list.map(pick),d,edge,id},{x,poses}])
  }
  return rows
}
function queues(){
  const r=random(93),rows=[]
  for(let n=0;n<200;n++){
    const doors=[[-7.08,-2.36,2.36,7.08],[-6.2,0,6.2],[-6.72,6.72]][n%3]
    const seats=Array.from({length:Math.floor(r()*54)},()=>({id:Math.floor(r()*10),height:.9+r()*.1,side:r()<.5?-1:1,z:Math.round((r()-.5)*40)*.45}))
    rows.push([{doors,seats:seats.map(s=>[s.id,s.height,s.side,s.z])},terminalQueue(seats,doors).map(q=>
      [q.rider.id,q.rider.z,q.door,q.rise,q.aisle,q.walk,q.atDoor,q.start,q.pace])])
  }
  return rows
}

const person=r=>r?[r.id,r.height]:null
/** 빠르게 건너뛴 경고음과 재개문, 같은 열차의 다음 역까지 문마다의 교대 상태. */
function doors(){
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
      steps.push([{at,phase:s.phase,stage:s.stage,elapsed:s.elapsed,doors:s.doors,speed:s.speed,position:s.position,current:s.current.index,
        count,density,end},
        {revision,state:flow.doors.map(d=>[person(d.aboard),d.leaving,person(d.entering),person(d.waiting),d.lane,d.delay,d.out,d.into]),
        walkers:flow.walkers.map(w=>[w.rider.id,w.rider.height,w.station.index,w.offset,w.door,w.start])}])
    }
    rows.push([{stations:list.map(p=>[p.i,p.d,!!p.stop.transfers]),steps:steps.map(s=>s[0])},steps.map(s=>s[1])])
  }
  return rows
}

const pair=make=>()=>{const rows=make();return {input:rows.map(r=>r[0]),output:rows.map(r=>r[1])}}
export default {exits:pair(exits),queues:pair(queues),doors:pair(doors)}
