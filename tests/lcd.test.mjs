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

test('Line 5 door LCD alternates station, transfers, opening side and only the selected branch',()=>{
  const trunk=[{name:'천호',en:'Cheonho',code:'547',transfers:['K8']},{name:'강동',en:'Gangdong',code:'548'}]
  const cases=[['K5M','둔촌동','마천','길동'],['K5','길동','하남검단산','둔촌동']]
  for(const [key,branch,terminal,other] of cases){
    const calls=[...trunk,{name:branch,code:'549',en:branch},{name:terminal,code:'555',en:terminal}]
    const show=(page,near=true)=>{
      const p=canvas()
      passenger(p,key,calls,undefined,'천호',terminal,-1,false,near,page)
      assert.ok(p.words.includes(terminal+'행'))
      assert.ok(!p.words.includes(other))
      return p.words
    }
    assert.ok(show(0).includes('이번역'))
    assert.ok(show(1).includes('8호선'))
    assert.ok(show(2).includes('Doors are on your left'))
    assert.ok(show(3,false).includes(branch))
    assert.ok(show(3,true).includes('이번역'))
  }
})

test('Line 6 side strip distinguishes each Eungam visit and wraps the service clock at midnight',()=>{
  const calls=['새절','응암','역촌','불광','독바위','연신내','구산','응암'].map((name,i)=>({
    name,code:String(610+i),en:name==='응암'?'Eungam':name,transfers:name==='연신내'?['K3']:[]
  }))
  const show=(i,page,near=true)=>{
    const p=canvas()
    passenger(p,'K6',calls,undefined,calls[i].name,'응암',1,false,near,page,i,25*3600+41*60)
    assert.ok(p.words.includes('01:41'))
    return p.words
  }
  const first=show(1,0),second=show(7,0)
  assert.ok(first.includes('응암순환 행')&&first.includes('역촌')&&!first.includes('구산'))
  assert.ok(second.includes('구산')&&!second.includes('역촌'))
  assert.ok(show(5,1).includes('RIGHT'))
  assert.ok(show(5,2).includes('TRANSFER'))
  assert.ok(show(5,2).includes('3'))
  assert.ok(show(7,6,false).includes('휴대전화는 진동으로'))
  assert.ok(!show(7,6,true).includes('휴대전화는 진동으로'))
})
