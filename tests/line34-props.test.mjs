import assert from 'node:assert/strict'
import {test} from 'node:test'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import {platformForm} from '../src/scene/stations/platform-form.ts'

function drawn(route,id,dir){
  const {plan,tracks}=departure(db,route,dir===1?0:db[route].stops.length-1,dir),course=new Course(plan.line,dir,tracks)
  const st=course.stations.find(p=>p.stop.code===id)
  const kit=new Proxy({has:()=>true,material:()=>({}),ownSign(){},tile:{tile:1.2}},{})
  const station=new Station(course,kit,st,{},null,{}),b=station.batch,boxes=[]
  const none=()=>{}
  for(const part of [b,station.slideA,station.slideB,station.steps])part.add=none
  b.box=(key,d,x,y,w,h,l,color,...turn)=>boxes.push({key,d:d-st.d,x,y,w,h,l,color,turn})
  for(const name of ['sweep','pole','quad','rod','hoop','wrap','place','face','plate','pipe'])if(typeof b[name]==='function')b[name]=none
  station.platform()
  if(station.outdoor)station.canopy();else station.furniture()
  return {boxes,station,st}
}
test('two escalators of Garak Market and Byeollae-byeolgaram stand side by side, clear of the wall',()=>{
  for(const [route,id] of [['K3','350'],['K4','408']])for(const dir of [1,-1]){
    const {boxes,station}=drawn(route,id,dir),form=platformForm(route,id,dir)
    const treads=boxes.filter(p=>p.key==='rubber'&&p.color===0x2b2d30)
    const lanes=[...new Set(treads.map(p=>+p.x.toFixed(2)))].sort((a,b)=>a-b)
    assert.equal(lanes.length%2,0,id);assert.ok(lanes.length>=2,id)
    for(let i=0;i<lanes.length;i+=2)assert.ok(Math.abs(lanes[i+1]-lanes[i]-1.3)<.02,id+' '+lanes)
    assert.ok(Math.min(...lanes.map(x=>Math.abs(x-station.wall)))-.65>=form.flightGap-.06,id)
  }
})
test('single objects from photographs stand on the platforms they were seen on',()=>{
  for(const dir of [1,-1]){
    const has=(route,id,color)=>drawn(route,id,dir).boxes.filter(p=>p.color===color).length
    assert.ok(has('K4','412',0x1d55a5)>0,'Changdong locker')
    assert.ok(has('K3','335',0x1f7a4c)>0,'Oksu locker')
    assert.ok(has('K4','440',0x565a60)>0,'Indeogwon shop')
    assert.ok(has('K4','450',0xc7a988)>0,'Jungang bench')
    assert.ok(has('K4','431',0xcfcdc6)>0,'Dongjak lift')
  }
  // Both directions see an object at the same place on the ground.
  for(const [route,id,color] of [['K4','412',0x1d55a5],['K4','431',0xcfcdc6],['K4','440',0x565a60],['K3','335',0x1f7a4c]]){
    const [there,back]=[1,-1].map(dir=>drawn(route,id,dir).boxes.filter(p=>p.color===color).map(p=>dir*p.d).sort((a,b)=>a-b))
    assert.equal(there.length,back.length,id)
    there.forEach((d,i)=>assert.ok(Math.abs(d-back[i])<1.2,id+' '+d+' '+back[i]))
  }
})
