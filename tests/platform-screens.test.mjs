import {test} from 'node:test'
import assert from 'node:assert/strict'
import {StationBoard} from '../src/scene/board.ts'
import {boardStyle,singleBoard} from '../src/scene/platform-screens.ts'

// Exercise the same live canvas update path as Station.labels.updateBoard.
// A fixture can use rotated timetable indices unrelated to the game stations.
function screen(code,names,at,station,korail=false,dir=1){
  const stations=names.map((name,index)=>({
    stop:{name,en:'EN-'+name,code:index===at?station:String(index)},index,i:index,d:index*1000
  }))
  const st=stations[at],current=stations[at-1],final=stations.at(-1)
  const train=code==='K1'?{code,number:'311047',count:10,doors:[-7,-2,2,7]}:{count:code.startsWith('K9')?6:8}
  const line={code,color:'#2a6ec1',stops:stations.map(s=>s.stop),train}
  const course={line,stations,dir,halfTrain:80,before:d=>stations[Math.min(Math.floor(d/1000),stations.length-2)]}
  const service={times:{[at]:[at,60100,60130]},runs:[]}
  const sim={elapsed:0,position:current.d+105,current,target:st,final,calls:stations,
    phase:'driving',stopped:false,serviceTime:60000,plan:{train:{number:'S4302',type:'일반'},service},
    environmentStart:Date.UTC(2026,0,19,15),destination:final.stop.name}
  const board=new StationBoard(course,st,korail)
  const text=[],markers=[]
  const p=new Proxy({
    fillText(t,x,y,w){assert.ok(Number.isFinite(x+y+w));text.push(t)},
    createLinearGradient:()=>({addColorStop(){}}),
    roundRect(x,y,w,h){if(w===48&&h===35)markers.push(x+24)}
  },{get:(o,k)=>o[k]??(()=>{})})
  const map={image:{getContext:()=>p}}
  const kit={has:()=>true,material:()=>({map})}
  const draw=(state={})=>{
    Object.assign(sim,state)
    text.length=markers.length=0
    board.update(sim,kit,'screen')
    return [...text]
  }
  return {sim,service,st,draw,markers}
}

test('equipment follows the station operator and the photographed Bokjeong exception',()=>{
  assert.equal(boardStyle('K1S','132',false),'cityHall')
  assert.equal(boardStyle('K1S','135',true),'rail')
  assert.equal(boardStyle('KcS','K322',true),'gyeongui')
  assert.equal(boardStyle('Kd','K222',true),'bokjeong')
  assert.equal(boardStyle('K4','435',true),'rail')
  assert.equal(boardStyle('K4','434',false),'metro')
  assert.equal(boardStyle('K5M','P550',false),'smrt')
  assert.equal(boardStyle('K9X','913',false),'nine')
  assert.equal(boardStyle('Ka','I110',false),'incheon')
})

test('single-panel sites keep the information screen without an advertising half',()=>{
  for(const [line,code,rail] of [['K5','556',false],['K7','757',false],['Kd','K222',true]]){
    assert.ok(singleBoard(line,code))
    const {draw}=screen(line,['A','B','C'],1,code,rail)
    assert.ok(!draw().includes('알림'))
    assert.ok(!draw({elapsed:6}).includes('Notice'))
  }
  assert.ok(!singleBoard('K8','820'))
  assert.ok(!singleBoard('K7','728'))
  assert.ok(!singleBoard('K5','547'))
})

test('Korail LED labels local trains on express tracks correctly and uses the next real call',()=>{
  const {sim,st,draw}=screen('K1',['용산','노량진','대방','신길','영등포'],1,'136',true)
  sim.plan.train.type='일반·급행선'
  const normal=draw()
  assert.ok(normal.includes('영등포행')&&!normal.includes('급행'))
  sim.plan.train.type='특급'
  const calls=[sim.current,st,sim.final]
  const express=draw({calls,current:st,position:st.d,stopped:true,phase:'open'})
  assert.ok(express.includes('특급')&&express.includes('영등포 역입니다'))
  assert.ok(!express.includes('대방 역입니다'))
  assert.ok(!express.includes('알림'))
  const english=draw({elapsed:6})
  assert.ok(english.includes('Rapid')&&english.includes('Next stop'))
  const two=screen('Kc',['문산','대곡','용산'],1,'K322',true)
  assert.ok(two.draw().includes('8량'))
})

test('the Seoul Metro core shows a single car occupancy row in the photographed order',()=>{
  const {draw}=screen('K1',['종각','시청','서울역'],1,'132')
  const list=draw()
  assert.ok(list.includes('혼잡도')&&list.includes('좌석 이용 현황 기준'))
  assert.deepEqual(list.filter(item=>/^\d+$/.test(item)),['10','9','8','7','6','5','4','3','2','1'])
  assert.ok(draw({elapsed:6}).includes('Estimated from occupied seats'))
})

test('the City Hall board recognises a Gyeongwon express on the local rail pair',()=>{
  const {service,draw}=screen('K1',['서울역','시청','종각','연천'],1,'132')
  service.signalTrains=[
    {reverse:false,express:false,calls:[[0,0,60050],[1000,60310,60340],[2000,0,60400],[3000,60650,0]]}
  ]
  assert.ok(draw().includes('급행'))
})

test('Sinseol-dong has a separate clock column next to its car diagram',()=>{
  const {draw}=screen('K1',['제기동','신설동','동묘앞'],1,'126')
  const text=draw()
  assert.ok(text.includes('16:40')&&text.includes('1.20')&&text.includes('혼잡도'))
})

test('the Bokjeong Bundang screen gives the previous departure until the train approaches',()=>{
  const {draw}=screen('Kd',['수서','복정','가천대'],1,'K222',true)
  const text=draw()
  assert.ok(text.includes('전 역을')&&text.includes('출발하였습니다'))
  const entry=draw({position:900})
  assert.ok(entry.includes('열차가 들어오고 있습니다')&&!entry.includes('전 역을'))
})

test('Line 2 shows a second location and train when timetable calls cover the interval across City Hall',()=>{
  const {service,draw,markers}=screen('K2',['아현','충정로','시청','을지로입구','을지로3가','아현'],3,'202')
  service.times[3]=[1,60100,60130]
  service.runs=[
    ['S4302','일반','K2',1,[[3,0,59500],[4,59600,59620],[0,59820,59960],[1,60100,60130],[2,60250,60290],[3,60500,0]]],
    ['S4304','일반','K2',1,[[3,0,59800],[4,59990,60020],[0,60190,60210],[1,60340,60360],[2,60540,60560],[3,60700,0]]]
  ]
  const first=draw()
  assert.ok(first.includes('2026년 01월 20일(화요일)'))
  assert.ok(first.includes('을지로3가역')&&first.includes('방향'))
  assert.ok(first.includes('충정로역')&&first.includes('도착'))
  assert.equal(markers.length,2)
  const position=markers[0]
  assert.ok(draw({serviceTime:60090}).includes('출발'))
  assert.ok(position<markers[0]&&markers[0]<markers[1])
  const arriving=draw({position:2850})
  assert.ok(arriving.includes('열차 접근 중')&&!arriving.includes('충정로역'))
  assert.equal(markers.length,1)
})

test('a long English station name wraps at a word boundary on the station strip',()=>{
  const {sim,draw}=screen('K2',['교대','서초','방배','사당','낙성대','교대'],3,'226')
  const name="Seoul Nat'l Univ. of Education"
  sim.calls[0].stop.en=name
  const texts=draw({elapsed:6})
  const at=texts.findIndex(s=>s.startsWith('Seoul'))
  assert.ok(at>=0&&texts[at].length<name.length)
  assert.equal(texts[at]+' '+texts[at+1],name)
})

test('Line 7 first and last services omit pass and terminating calls, and cross midnight',()=>{
  const {service,draw}=screen('K7',['상동','삼산체육관','굴포천','부평구청','석남'],1,'757')
  service.runs=[
    ['starts','일반','K7',1,[[1,0,20280],[2,20660,20680],[3,20980,0]]],
    ['pass','일반','K7',1,[[0,0,16000],[1,0,16500],[2,17000,0]]],
    ['late','일반','K7',1,[[0,0,89400],[1,89610,89640],[4,90000,0]]],
    ['ends','일반','K7',1,[[0,0,89930],[1,90050,0]]]
  ]
  const next=draw()
  assert.ok(next.includes('인천교통공사')&&next.includes('다음열차'))
  const firstLast=draw({elapsed:12})
  for(const t of ['첫차','막차','05:38','00:54','부평구청행','석남행'])assert.ok(firstLast.includes(t),t)
  assert.ok(!firstLast.includes('굴포천행')&&!firstLast.includes('삼산체육관행'))
  assert.ok(draw({elapsed:24}).includes('지금시각'))
  assert.ok(draw({elapsed:36}).includes('전역을 출발하였습니다'))
  assert.ok(!draw({elapsed:12,position:880}).includes('첫차'))
})

test('Line 9 separates a real following express from opposing and passing trains',()=>{
  const {service,draw}=screen('K9',['선유도','당산','국회의사당','여의도'],1,'913')
  service.signalTrains=[
    {reverse:true,express:true,calls:[[1000,60140,60170],[0,60330,0]]},
    {reverse:false,express:false,calls:[[1000,0,60200],[2000,60320,0]]},
    {reverse:false,express:true,calls:[[1000,60310,60340],[3000,60650,0]]}
  ]
  const first=draw()
  assert.ok(first.includes('이번열차')&&first.includes('일반'))
  assert.ok(first.includes('다음열차')&&first.includes('급행'))
  assert.ok(!first.includes('선유도행')&&!first.includes('국회의사당행'))
  const entry=draw({position:900})
  assert.ok(!entry.includes('다음열차')&&entry.includes('6량 일반열차 (S4302)'))
})

test('Line 9 does not advertise a truncated local destination or hide a non-stop warning',()=>{
  const {sim,service,draw}=screen('K9X',['마곡나루','공항시장','김포공항'],1,'903',false,-1)
  service.signalTrains=[
    {reverse:false,express:false,calls:[[1000,60310,60340],[2000,60650,60680]]},
    {reverse:false,express:true,calls:[[1000,60410,60440],[2000,60750,0]]}
  ]
  assert.ok(!draw().includes('일반'))
  const pass=draw({calls:[sim.current,sim.final],position:900,target:sim.final})
  assert.ok(pass.includes('통과 열차입니다')&&!pass.includes('다음열차'))
})

test('Line 5 last departures preserve the service-day hour while the header rolls over',()=>{
  const {service,draw}=screen('K5',['하남시청','하남풍산','미사','방화'],1,'556')
  service.runs=[
    ['early','일반','K5',1,[[0,0,19600],[1,19650,19680],[3,21200,0]]],
    ['late','일반','K5',1,[[0,0,89500],[1,89850,89880],[3,91000,0]]]
  ]
  const page=draw({elapsed:12,serviceTime:86500})
  assert.ok(page.includes('05:28')&&page.includes('24:58')&&page.includes('00:01'))
})

test('AREX opposing service is based on a timed stop and disappears after departure',()=>{
  const {service,draw}=screen('Ke',['공항','검암','김포공항','서울역'],1,'A07',false,-1)
  service.opposing=[[[3000,0,59800],[1000,0,60020],[0,60330,0]],
    [[3000,0,59600],[1000,60064,60093],[0,60300,0]]]
  const first=draw()
  assert.ok(first.includes('공항행')&&first.includes('2분 후 도착예정'))
  const at=draw({serviceTime:60065})
  assert.ok(at.includes('정차 중'))
  const gone=draw({serviceTime:60094})
  assert.ok(!gone.includes('공항행')&&gone.includes('—'))
})
