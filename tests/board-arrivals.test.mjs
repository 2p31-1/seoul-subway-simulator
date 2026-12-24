import {test} from 'node:test'
import assert from 'node:assert/strict'
import {FarBoard,StationBoard} from '../src/scene/board.ts'
import {corridorRuns} from '../src/seoul/service.ts'

function display(code,names,dir=1,at=1){
  const stations=names.map((name,index)=>({
    stop:{name,en:'EN-'+name,code:String(index)},platform:'2',index,
    i:dir===1?index:names.length-1-index,d:index*1000
  }))
  const st=stations[at],current=stations[at-1],final=stations.at(-1)
  const stops=stations.map(s=>s.stop)
  const course={stations,dir,halfTrain:100,line:{code,color:'#009540',stops:dir===1?stops:stops.reverse()},
    before:d=>stations[Math.min(Math.floor(d/1000),stations.length-2)]}
  const sim={elapsed:0,environmentStart:0,position:current.d+150,current,target:st,final,calls:stations,
    stopped:false,phase:'driving',serviceTime:86400+40,plan:{train:{number:'player'}},destination:final.stop.name}
  const board=new StationBoard(course,st,false)
  const words=[],markers=[]
  const p=new Proxy({fillText:text=>words.push(text),createLinearGradient:()=>({addColorStop(){}}),
    roundRect(x,y,w,h){if(w===48&&h===35)markers.push(x+w/2)}
  },{get:(o,k)=>o[k]??(()=>{})})
  const map={image:{getContext:()=>p}},kit={has:()=>true,material:()=>({map})}
  function draw(update){
    words.length=markers.length=0
    Object.assign(sim,update)
    board.update(sim,kit,'lcd')
    return words
  }
  return {sim,st,draw,markers}
}

test('Line 2 fixes the strip at the platform and advances the train before arrival',()=>{
  const {draw,markers,st}=display('K2',['방배','서초','교대','강남','역삼','선릉','방배'],-1,3)
  const words=draw()
  assert.ok(words.includes('역삼 방면')&&words.includes('전역 출발')&&words.includes('09:00'))
  assert.ok(!words.includes('도착 예정')&&!words.includes('선릉'))
  const first=markers[0]
  assert.ok(draw({position:2800}).includes('열차가 들어오고 있습니다'))
  const approaching=markers[0]
  assert.ok(draw({position:3000,stopped:true,current:st,phase:'stopped'}).includes('열차가 도착했습니다'))
  assert.ok(first<approaching&&approaching<markers[0])
  assert.ok(draw({phase:'opening'}).includes('출입문 열립니다'))
  assert.ok(draw({phase:'open'}).includes('열차 정차 중'))
  assert.ok(draw({phase:'closing'}).includes('출입문 닫힙니다'))
  assert.ok(draw({phase:'closed'}).includes('출입문 닫힘'))
})

test('rotated outer loop uses the raw timetable, rolls past midnight and skips self, reverse and through trains',()=>{
  const {sim,st,draw}=display('K2',['교대','강남','역삼','선릉','교대'],-1)
  sim.calls=sim.calls.slice(0,-1)
  sim.final=sim.calls.at(-1)
  sim.destination=sim.final.stop.name
  sim.plan.service={times:{[st.i]:[21,86500,86530]},runs:[
    ['reverse','일반','K2',1,[[21,86540,86560],[22,86600,0]]],
    ['player','일반','K2',-1,[[19,0,81400],[21,86500,86530],[20,86600,86630],[19,86700,0]]],
    ['through','급행','K2',-1,[[21,0,86590],[19,86620,0]]],
    ['later','일반','K2',-1,[[21,86800,86830],[20,86920,0]]],
    ['next','일반','K2',-1,[[21,86600,86630],[19,86880,0]]]
  ]}
  const words=draw()
  assert.ok(words.includes('00:00')&&words.includes('00:03')&&words.includes('선릉행')&&words.includes('역삼 방면'))
  assert.ok(draw({elapsed:6}).includes('For EN-선릉'))
  assert.ok(!draw({position:900}).includes('Scheduled'))
  assert.ok(draw({elapsed:12,current:st,position:1000,stopped:true,phase:'open',serviceTime:86605}).includes('역삼행'))
  assert.ok(!draw({serviceTime:86810}).includes('도착 예정'))
})

test('Line 5 shared platform does not present a clipped branch as terminating at Gangdong',()=>{
  const {sim,draw}=display('K5',['광나루','천호','강동','길동'])
  const runs=corridorRuns([['branch','일반','K5M',1,[[37,86700,86730],[38,86820,86850],[39,86900,0]]]],'K5')
  sim.plan.service={times:{1:[37,86500,86530]},runs}
  const words=draw()
  assert.ok(words.includes('둔촌동 방면')&&!words.includes('강동행'))
})

test('missing the stop is not departure and an express stays non-stop until the rear passes',()=>{
  const {sim,draw}=display('K4',['혜화','동대문','동대문역사문화공원'])
  assert.ok(draw({position:1002,phase:'missed'}).includes('열차가 들어오고 있습니다'))
  sim.plan.train.type='급행'
  const words=draw({target:sim.final,phase:'driving',calls:[sim.current,sim.final],position:1050})
  assert.ok(words.includes('통과 열차입니다')&&words.includes('급행'))
  assert.ok(draw({position:1101}).includes('통과했습니다'))
})

test('the board over the other track shows only trains booked the other way',()=>{
  const stations=['왕십리','구룡','개포동','인천'].map((name,index)=>({stop:{name,en:'EN-'+name,code:String(index)},index,i:index,d:index*1000}))
  const course={stations,dir:1,line:{code:'Kd',color:'#fa0',stops:stations.map(s=>s.stop)}}
  const board=new FarBoard(course,stations[1],true),words=[]
  const p=new Proxy({fillText:t=>words.push(t),createLinearGradient:()=>({addColorStop(){}})},{get:(o,k)=>o[k]??(()=>{})})
  const kit={has:()=>true,material:()=>({map:{image:{getContext:()=>p}}})}
  const opposing=[[[3000,0,600],[2000,700,730],[1000,800,830],[0,900,0]]]
  const draw=(serviceTime,service={opposing})=>{words.length=0;board.update({elapsed:0,serviceTime,plan:{service}},kit,'led-back');return words}
  assert.ok(draw(650).includes('왕십리행')&&words.includes('3분 후 도착 예정'))
  assert.ok(draw(790).includes('열차가 들어오고 있습니다'))
  assert.ok(draw(810).includes('왕십리 역입니다'))
  assert.ok(draw(900).includes('왕십리행')&&!words.some(w=>/분 후|정차/.test(w)))
  assert.ok(draw(0,null)&&!words.some(w=>/인천|분 후/.test(w)))
})
