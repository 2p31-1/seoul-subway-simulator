// seoul/announcement-scripts.ts: 모든 노선과 방향의 모든 정차역에서 나오는 방송 문안.
// input.asked는 [사건, 배속, 정차역 목록, 현재 역, 다음 역, 종착역, 종별, 열차 번호]의 목록이다.
import {bulletin} from '../../../../src/seoul/announcement-scripts.ts'
import {routes} from '../../../../src/seoul/network.ts'
import {network,trip} from '../../fixture.mjs'

const services=[null,['일반','K1234'],['급행','S1234'],['특급','K77'],['일반급행','s9'],['직통','']]
async function route(key,dir,vehicle){
  const all=await network(),{course,input}=await trip(key,dir>0?0:-1,dir,vehicle)
  if(dir&&vehicle&&key==='K9')course.line.train={...course.line.train,number:vehicle}
  const {stations}=course,asked=[],output=[]
  const ask=(name,rate,step,at,last,service)=>{
    const calls=stations.filter(s=>s.index<=last&&(s.index%step===0||s.index===last))
    const i=Math.min(at,calls.length-2)
    const sim={plan:{line:course.line,train:service&&{type:service[0],number:service[1]}},course,calls,
      current:calls[i],target:calls[i+1],final:calls.at(-1)}
    const said=bulletin(name,sim,rate)
    asked.push([name,rate,calls.map(s=>s.index),sim.current.index,sim.target.index,last,...service??[null,null]])
    output.push([said.ko,said.en,said.transfer,said.korail])
  }
  const last=stations.length-1
  for(const [k,service] of services.entries()){
    for(let at=0;at<last;at++)for(const rate of k<2?[1,2,4]:[1])ask('approach',rate,1,at,last,service)
    for(const rate of [1,2])for(const at of [0,1]){ask('close',rate,1,at,last,service);ask('depart',rate,1,at,last,service)}
    // 건너뛰는 정차역과 도중 종착
    for(let at=0;at<last/3;at++)ask('approach',1,3,at,last,service)
    for(let end=1+k;end<last;end+=services.length)for(const rate of [1,2]){ask('approach',rate,1,end-1,end,service);ask('depart',rate,1,0,end,service)}
  }
  return {input:{...input,asked},output}
}
const cases={}
for(const key of Object.keys(routes))for(const dir of [1,-1])cases[key+' '+dir]=()=>route(key,dir)
for(const number of ['311047','5111','1001'])cases['K1 1 '+number]=()=>route('K1',1,number)
// 9036편까지의 방송
for(const number of ['9036','9037','9523'])cases['K9 1 '+number]=()=>route('K9',1,number)
export default cases
