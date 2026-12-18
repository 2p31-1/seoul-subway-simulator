// 절연구간과 신호 전환. 자동·수동으로 노선을 지나며 상태가 바뀔 때마다 적는다.
import {changeoverSections,ChangeoverState} from '../../../../src/seoul/changeover.ts'
import {trip} from '../../fixture.mjs'
const run=(route,dir)=>async()=>{
  const {course:c,input}=await trip(route,dir>0?0:-1,dir),from=c.length*.1,step=7,output=[]
  for(const automatic of [false,true]){
    const steps=[],state=new ChangeoverState(c,from,c.length,automatic)
    for(let i=0;from+i*step<c.length;i++){
      state.update(from+i*step,automatic)
      // 손으로 늦게 바꾸는 경우도 지난다.
      if(i%97===96){state.power=state.requiredPower;state.signal=state.requiredSignal}
      const now=[state.power,state.signal,state.neutral,state.tractionBlocked,state.distance,state.location,state.notice,state.canSwitchPower,state.canSwitchSignal]
      if(String(now)!==String(steps.at(-1)?.slice(1)))steps.push([i,...now])
    }
    output.push(steps)
  }
  return {input:{...input,from,step},output:[changeoverSections(c).map(s=>[s.start,s.end,s.location,s.power,s.signal]),...output]}
}
export default Object.fromEntries(['K1','K1S','K1D','K4','K2'].flatMap(r=>[1,-1].map(d=>[r+(d>0?'+':'-'),run(r,d)])))
