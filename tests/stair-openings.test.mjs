import test from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import {gapAt,sidingAt} from '../src/scene/way.ts'
import {railViaduct} from '../src/scene/rail-ground.ts'
import {platformAccess} from '../src/scene/turnout.ts'

// 내려가는 계단 자리를 가로막는 판이 승강장, 밑판, 선로 바닥, 고가 상판에 없어야 한다.
function flights(route,name,dir){
  const {plan,tracks}=departure(db,route,dir===1?0:db[route].stops.length-1,dir)
  const c=new Course(plan.line,dir,tracks),st=c.stations.find(p=>p.stop.name===name)
  const model=new Station(c,{material:()=>({}),has:()=>true,ownSign(){},tile:{tile:1.2}},st,{},null,{})
  const {batch}=model,treads=[],plates=[]
  for(const b of [batch,model.slideA,model.slideB,model.steps])b.add=b.sweep=b.rod=b.quad=()=>{}
  const box=batch.box.bind(batch)
  batch.box=(...args)=>{
    const [key,d,x,y,w]=args
    if(key==='granite'&&Math.abs(w-2.12)<.001&&y<model.floor-1)treads.push({d,x})
    // The escalators of the maglev lie on one rubber bed.
    if(route==='Kp'&&key==='rubber'&&w===2.16)treads.push({d,x})
    box(...args)
  }
  batch.sweep=(key,a,z,points,color,tile,step,shift,lum,banked,stretch,_origin,height)=>{
    const at=points.map(([x,y])=>[x*(stretch?.(st.d)??1)+(shift?.(st.d)??0),height?height(st.d,x,y):y])
    for(let i=1;i<at.length;i++){
      const [[x,y],[u,v]]=[at[i-1],at[i]]
      if(Math.abs(u-x)>.4)plates.push({key,a,z,left:Math.min(x,u),right:Math.max(x,u),low:Math.min(y,v),high:Math.max(y,v)})
    }
  }
  model.platform();model.furniture();model.canopy()
  const left=d=>Math.min(0,sidingAt(c,d)),right=d=>gapAt(c,d)-left(d)
  if(route.startsWith('K2'))railViaduct(batch,st.d-st.half,st.d+st.half,left,right,false,st)
  return {treads,plates,d:platformAccess(c,st),floor:model.floor}
}

for(const [route,name,count] of [['K2','구의',2],['K2','신대방',2],['K2','성수',2],['K2S','성수',2],['K3','옥수',2],['Kd','중앙',2],['Kd','월곶',2],['Kh','이천',2],['Kh','여주',1],['K1','남영',1],['K1','석계',1],['K1','소사',2],['Ke','검암',2],['Kk','동백',2],['Kj','흥선',2],['Kp','용유',2]]){
  test(name+' '+route+' steps go down through an open well',()=>{
    for(const dir of [-1,1]){
      const {treads,plates,d,floor}=flights(route,name,dir)
      const wells=[...new Set(treads.map(t=>t.x.toFixed(2)))].map(Number)
      assert.equal(wells.length,count)
      for(const x of wells)for(const p of plates){
        if(p.high>floor+.05||p.low<-4.6||p.a>=d+6.9||p.z<=d-6.9)continue
        assert.ok(p.right<=x-1.07||p.left>=x+1.07,`${p.key} ${p.left.toFixed(2)}..${p.right.toFixed(2)} at ${p.low.toFixed(2)} covers the steps at ${x}`)
      }
    }
  })
}
