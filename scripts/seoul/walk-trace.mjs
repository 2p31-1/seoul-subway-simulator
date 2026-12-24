// 웹의 실제 역 형상 위를 걷고 난 기록을 남긴다. 앱이 같은 조작으로 같은 자리에 닿는지 본다.
//   PORT_MATH_WASM=<seoul_math.wasm> node scripts/seoul/walk-trace.mjs K2 한양대,뚝섬 > walk.json
//   cargo run --release -p seoul-port --features oracle --example walk -- walk.json
import entrances from '../../native/metal/src/port/data/subway-entrances.json' with {type:'json'}
import db from '../../native/assets/data/seoul.json' with {type:'json'}
import {departure} from '../../src/seoul/network.ts'
import {run} from './walk-host.mjs'

const [route,only]=process.argv.slice(2)
const first=departure(db,route,0,1).plan.line.stops[0].name
const result=await run({route,station:first,view:'cab',id:'walk'},async({host,w,f,c,input})=>{
  w.city.distanceBlocks=()=>{}
  w.rivers.reflect=()=>{}
  const keys=['forward','back','left','right','up','down','fast','crouch'],{person,position:p}=f,out=[]
  const settle=async()=>{
    for(let i=0,quiet=0;i<900&&quiet<2;i++){
      await new Promise(r=>setTimeout(r,0));w.advance()
      quiet=w.surrounded()?quiet+1:0
    }
  }
  let seed=7
  const r=()=>{seed=Math.imul(seed^seed>>>15,2246822519)+0x9e3779b9|0;return (seed>>>0)/4294967296}
  for(const st of c.stations){
    if(!input.only.includes(st.stop.name))continue
    const steps=[]
    host.sim.position=Math.max(0,st.d);w.mode='free';w.core=-999
    f.reset('free',host.sim.position);await settle()
    // 한 걸음: 시선 둘, 누른 단추, 걸은 뒤의 자리와 상태.
    const step=async held=>{
      if(steps.length%10===0||!w.surrounded())await settle()
      const turn=[person.yaw,person.pitch],[x,z]=[p.x,p.z]
      w.moveFlight(1/60,k=>held.includes(k));f.update(w.mode,host.sim.position)
      steps.push([...turn,keys.reduce((n,k,i)=>n|(held.includes(k)?1<<i:0),0),p.x,person.feet,p.z,Number(person.flying),Number(person.grounded)])
      return Math.hypot(p.x-x,p.z-z)>2
    }
    const idle=async n=>{for(let i=0;i<n;i++)await step([])}
    const wander=async(n,air)=>{
      let held=[]
      for(let i=0;i<n;i++){
        if(i%24===0){
          held=keys.filter((k,j)=>r()<[.75,.12,.25,.25,air?.4:.1,.1,.3,.05][j])
          person.yaw+=(r()-.5)*2.4;person.pitch=(r()-.5)*.8
        }
        if(await step(held))await idle(20)
      }
    }
    const toward=async(x,z,seconds)=>{
      for(let i=0;i<seconds*60;i++){
        person.yaw=Math.atan2(p.x-x,p.z-z)
        if(await step(['forward']))return true
      }
    }
    const marks=[],mark=name=>marks.push([steps.length,name])
    /** 기록을 되풀이할 수 있도록 옮긴 자리를 함께 적는다. */
    const put=async to=>{marks.push([steps.length,'put',to]);f.arrive(to);w.mode='free';await settle();await idle(30)}
    await idle(45);await wander(360,false)
    const inside=w.passages.inside(st);await put(inside)
    if(inside.way){
      const [a,b]=inside.way,k=20/Math.hypot(b.x-a.x,b.z-a.z)
      mark(await toward(b.x+(b.x-a.x)*k,b.z+(b.z-a.z)*k,8)?'나감':'못 나감')
    }
    await idle(30);await wander(300,true)
    const e=w.passages.last
    if(e){
      await put(w.passages.street(e,st.d,w.city.land))
      const v=2.6-e.length/2
      mark(await toward(e.x+Math.sin(e.yaw)*v,e.z+Math.cos(e.yaw)*v,4)?'들어감':'못 들어감')
      await idle(45);await wander(120,true)
    }
    out.push({station:st.index,name:st.stop.name,position:host.sim.position,steps,marks})
  }
  return {first:c.stations[0].stop.name,stations:out}
},{only:only.split(',')})
console.log(JSON.stringify({route,...result}))
