import {test} from 'node:test'
import assert from 'node:assert/strict'
import {passenger} from '../src/train/lcd.ts'
import {StationBoard} from '../src/scene/board.ts'

function canvas(){
  const words=[]
  return new Proxy({words,fillText(s){words.push(s)},createLinearGradient:()=>({addColorStop(){}})},{
    get(obj,key){return obj[key]??(()=>{})}
  })
}
const stops=[
  {code:'135',name:'용산',en:'Yongsan',transfers:['Kc']},
  {code:'136',name:'노량진',en:'Noryangjin',transfers:['K9']},
  {code:'137',name:'대방',en:'Daebang'}
]
test('onboard LCD follows the doors, service calls and interchange table',()=>{
  const p=canvas()
  passenger(p,'K1',stops.slice(0,2),undefined,'용산','노량진',1,true,true,0)
  assert.ok(p.words.includes('노량진행'))
  assert.ok(p.words.includes('경의중앙선'))
  assert.ok(p.words.includes('내리실 문은 오른쪽입니다'))
  assert.ok(!p.words.includes('대방'))
  passenger(p,'K1',stops,undefined,'노량진','대방',-1,false,true,1)
  assert.ok(p.words.includes('Doors open on the left'))
  assert.ok(p.words.includes('Line 9'))
})

test('platform board uploads on state change only and never invents a countdown',()=>{
  const stations=stops.map((stop,index)=>({stop,index,d:1000*index,i:index}))
  const [current,target,final]=stations
  const course={stations,halfTrain:100,before:()=>current,line:{code:'K1'}}
  const board=new StationBoard(course,target,true)
  const p=canvas(),map={image:{getContext:()=>p}},kit={has:()=>true,material:()=>({map})}
  const sim={elapsed:0,position:100,current,target,final,calls:stations,stopped:false,serviceTime:0,plan:{},destination:'대방'}
  board.update(sim,kit,'lcd')
  assert.ok(p.words.includes('용산 출발'))
  map.needsUpdate=false
  board.update(sim,kit,'lcd')
  assert.equal(map.needsUpdate,false)
  sim.plan.service={times:{1:[1,115,145]}}
  board.update(sim,kit,'lcd')
  assert.ok(p.words.includes('2분 후 도착 예정'))
  sim.position=800
  board.update(sim,kit,'lcd')
  assert.ok(p.words.includes('열차가 들어오고 있습니다'))
  sim.calls=[current,final]
  board.update(sim,kit,'lcd')
  assert.ok(p.words.includes('통과 열차입니다'))
})
