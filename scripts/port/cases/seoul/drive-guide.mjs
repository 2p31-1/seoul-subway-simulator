// seoul/drive-guide.ts: 통과역의 시각을 정하는 세 가지 방법. 자정을 넘는 시각표, 시각이 빠진 시각표, 시각표 없는 운행을 넣는다.
// 실제 운행의 기록은 operations.mjs가 본다.
import {DriveGuide} from '../../../../src/seoul/drive-guide.ts'
import {trip} from '../../fixture.mjs'
const bases=['목표','추정','예상']
async function passes(){
  const {course,input}=await trip('K9',0,1),s=course.stations,rows=[],output=[]
  const times=[null,[86000,500],[86399,86400],[86399.5,.5],[500,86000],[300,300],[0,500],[500,0]]
  const sim={course,final:s.at(-1),terminalSignal:undefined,derailRisk:0,phase:'driving',derailLimitAt:()=>200}
  const guide=new DriveGuide(sim)
  for(const [from,to] of [[0,1],[0,2],[3,7],[10,16]])for(const time of times)for(const exact of [null,0,86395,130])
    for(const speed of [0,.3,4,21])for(const t of [0,.004,.4,.83,1]){
      const current=s[from],target=s[to],position=current.d+(target.d-current.d)*t,next=s[from+1]
      const service=time&&{times:{[current.i]:[current.i,0,time[0]],[target.i]:[target.i,time[1],0]},passTimes:exact===null?undefined:{[next.i]:exact}}
      Object.assign(sim,{current,target,position,speed,velocity:speed*3.6,plan:{service},departureTime:time?.[0],arrivalTime:time?.[1],lineSpeed:course.limit(position)})
      const now=86390,pass=guide.read(now).pass
      rows.push({current:from,target:to,position,speed,now,
        service:service&&{start:0,day:null,times:Object.entries(service.times),passTimes:service.passTimes?Object.entries(service.passTimes):null}})
      output.push(pass?[pass.name,pass.distance,pass.time,bases.indexOf(pass.basis)]:null)
    }
  const seen=new Set(output.map(o=>o?.[3]))
  if(seen.size!==4)throw Error('나오지 않은 방법이 있음 '+[...seen])
  return {input:{...input,rows},output}
}
export default {passes}
