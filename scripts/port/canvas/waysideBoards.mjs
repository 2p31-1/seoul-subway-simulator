import {identifier,lens,marker} from '../../../src/scene/waysideBoards.ts'
// 표지마다 한 장씩, 재질 이름으로 기록한다.
export default ({capture})=>{
  let keys
  const kit={has:key=>(keys.push(key),false),sign(){},material:()=>({})}
  const b={kit,course:{tunnel:()=>tunnel},ownSign(){},box(){},pole(){},rod(){},face(){},coord(){}}
  let tunnel=false
  const seen=new Set()
  const take=run=>{
    // 먼저 이름을 알아낸 뒤 그 이름으로 다시 그린다. 곡선 표지는 앞뒤 두 장이다.
    keys=[];run();const names=keys
    names.forEach((name,i)=>{
      if(seen.has(name))return
      seen.add(name);let n=0
      b.kit={...kit,has:()=>n++!==i}
      capture2(name,run)
      b.kit=kit
    })
  }
  const capture2=(name,run)=>{keys=[];capture(name,run)}
  take(()=>lens(b))
  for(const role of ['departure','home','route'])take(()=>identifier(b,{role,id:1,d:0},0,0))
  for(const id of [1,7,12,104])for(const role of ['block','circuit'])take(()=>identifier(b,{role,id,d:0},0,0))
  const mark=m=>take(()=>marker(b,{d:0,...m},0))
  for(const [gradient,length] of [[-3.5,210],[22,1043],[.5,60]])mark({kind:'grade',gradient,length})
  for(const hundreds of [1,10,57,100,1234])mark({kind:'metres',hundreds})
  for(const limit of [25,80,110])mark({kind:'speed',limit})
  mark({kind:'curve',radius:140,cant:0})
  tunnel=true;mark({kind:'curve',radius:1200,cant:87});tunnel=false
  for(const to of ['ats','atc'])mark({kind:'transition',to})
  for(const action of ['warning','coast','resume'])for(const to of ['AC','DC'])mark({kind:'power',action,to})
}
