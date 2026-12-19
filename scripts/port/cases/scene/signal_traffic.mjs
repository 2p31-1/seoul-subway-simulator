// 앞뒤 열차와 자기 열차의 위치를 바꾸며 모든 신호기의 현시를 적는다.
import {aspectFor,gyeonginRoad} from '../../../../src/scene/signal-traffic.ts'
import {waysidePlan} from '../../../../src/scene/waysidePlan.ts'
import {routes} from '../../../../src/seoul/network.ts'
import {Simulation} from '../../../../src/simulation.ts'
import {trip} from '../../fixture.mjs'
const run=(route,dir)=>async()=>{
  const {plan,course:c,input}=await trip(route,dir>0?0:-1,dir),sim=new Simulation(c,plan,'drive')
  const heads=waysidePlan(c).filter(s=>s.kind==='signal').map(s=>s.signal),states=[],output=[heads.map(h=>[gyeonginRoad(c,h.d),gyeonginRoad(c,h.d,true)])]
  for(let k=0;k<24;k++){
    // 셋에 한 번은 역에 서 있고, 다른 열차는 신호기 사이에 걸치게 둔다.
    const st=c.stations[k%c.stations.length],h=heads[(k*37)%heads.length]
    sim.position=k%3?c.length*(k+.37)/24:st.d;sim.current=st
    sim.phase=k%3?'driving':k%2?'closed':'open'
    const o=(h?.d??0)+(k%5-2)*31,up=[[o+900,0,90],[o-900,130,130]],down=[[o-900,0,90],[o+900,130,130]]
    const start=100+k,departure=k%4?{[st.i]:[st.i,0,k%8<4?start+50:start-50]}:{}
    const signal=k%2?[{calls:up,reverse:true,express:k%4===1},{calls:down,reverse:false,express:k%4===3}]:null
    plan.service={start,times:departure,opposing:[up],...signal&&{signalTrains:signal}}
    states.push({position:sim.position,current:st.index,last:sim.final.index,stopped:sim.stopped,closed:sim.phase==='closed',time:sim.serviceTime,departure:sim.departureTime??null,up,down,signal:signal&&[k%4===1,k%4===3]})
    output.push(heads.map(h=>aspectFor(h,sim)+' '+aspectFor(h,sim,true)))
  }
  return {input:{...input,states},output}
}
export default Object.fromEntries(Object.keys(routes).flatMap(r=>[1,-1].map(d=>[r+(d>0?'+':'-'),run(r,d)])))
