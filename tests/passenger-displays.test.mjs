import assert from 'node:assert/strict'
import {test} from 'node:test'
import db from '../public/data/seoul.json' with {type:'json'}
import data from '../native/metal/src/port/data/transfer-doors.json' with {type:'json'}
import {stock} from '../src/seoul/stock.ts'
import {passenger,passengerPage,korailLed,gangwayLed,gangwayBoard} from '../src/train/lcd.ts'
import {transferDoors} from '../src/train/passenger-transfer.ts'
import {seatDensity,occupiedSeats} from '../src/train/seated-load.ts'

function canvas(){
  const stack=[],text=[],colors=[]
  let x=0
  const ctx=new Proxy({
    save(){stack.push(x)},
    restore(){x=stack.pop()},
    translate(dx){x+=dx},
    fillText(s,cx,y,max){
      assert.ok(Number.isFinite(cx+y)&&max>0,String(s))
      text.push({s,x:x+cx,y,color:ctx.fillStyle})
    },
    fill(){colors.push(ctx.fillStyle)},
    createLinearGradient:()=>({addColorStop(){}})
  },{get:(obj,key)=>obj[key]??(()=>{})})
  return {ctx,text,colors,balanced:()=>assert.equal(stack.length,0)}
}
const network=Object.fromEntries(Object.entries(db).map(([line,route])=>[line,{
  stops:route.stops.map(([code,name,en])=>({code,name,en}))
}]))
function frame(code,station,page,{vehicle='',remaining=false,now=13*3600+8*60,transfers=[],side=-1,reverse=false,calls,type='',speed=0,distance=Infinity,car='',ad=1}={}){
  const {ctx,text,balanced}=canvas()
  const stops=(calls??network[code].stops).map(s=>s.name===station?{...s,transfers}:s)
  if(reverse)stops.reverse()
  const i=stops.findIndex(s=>s.name===station)
  assert.ok(i>=0,code+' '+station)
  passenger(ctx,code,stops,network,station,stops.at(-1).name,side,false,!remaining,page,i,now,ad,car,0,vehicle,type,speed,distance)
  balanced()
  return {left:text.filter(w=>w.x<640).map(w=>w.s),right:text.filter(w=>w.x>=640).map(w=>w.s),text}
}

test('older Line 1 LED uses independent station and door rows, including a dark unknown side',()=>{
  const c=canvas()
  korailLed(c.ctx,1024,172,'노량진','Noryangjin',true,-1,0,'인천')
  assert.equal(c.text.find(v=>v.s==='노량진').color,'#ff932c')
  assert.ok(c.text.find(w=>w.s==='내리실문').y>86)
  assert.ok(c.colors.includes('#ff3032'))
  const e=canvas()
  korailLed(e.ctx,1024,172,'노량진','Noryangjin',false,0,1,'인천')
  assert.deepEqual(e.text.map(w=>w.s),['NEXT','NORYANGJIN'])
  assert.ok(!e.colors.includes('#ff3032'))
})

test('Seohae and Incheon 1 repeat both screens with distinct clocks and station captions',()=>{
  const incheon=frame('Ka','신검단중앙',0),west=frame('Ki','시흥대야',1)
  assert.deepEqual(incheon.left,incheon.right)
  assert.deepEqual(west.left,west.right)
  assert.ok(incheon.left.includes('이번역 :')&&incheon.left.includes('신검단중앙'))
  assert.ok(!incheon.left.includes('오후 1:08'))
  assert.ok(west.left.includes('오후 1:08')&&west.left.includes(network.Ki.stops.find(s=>s.name==='시흥대야').en))
  assert.ok(frame('Ki','시흥대야',2,{side:1}).left.includes('오른쪽'))
})

test('Shinbundang has an independent door diagram, last stop animation and overhead caption',()=>{
  const map=frame('Kg','논현',0),move=frame('Kg','논현',1,{reverse:true}),door=frame('Kg','논현',2)
  for(const s of network.Kg.stops)assert.ok(map.left.includes(s.name),s.name)
  assert.ok(move.left.includes('신논현')&&move.left.includes('논현')&&!move.left.includes('강남'))
  assert.ok(door.left.includes('왼쪽')&&door.right.includes('13:08'))
  assert.ok(!frame('Kg','논현',2,{side:0}).left.includes('왼쪽'))
})

test('GTX has one continuous wide diagram, speed, simulated cars and a separately addressable LED',()=>{
  const frameAt=(page,remaining)=>frame('Ko','서울역',page,{speed:123.7,transfers:['K1','K4'],remaining})
  const map=frameAt(0,true),arrival=frameAt(0,false),cars=frameAt(1,true)
  assert.ok(map.left.includes('Speed 124 Km/h')&&map.right.includes('오후 1:08'))
  assert.ok(map.left.includes('운정중앙')&&map.right.includes('동탄'))
  assert.ok(arrival.right.includes('1호선')&&arrival.right.includes('4호선')&&arrival.right.includes('왼쪽'))
  assert.ok(arrival.text.some(t=>t.y>300&&t.s==='서울역'))
  assert.equal(cars.text.filter(t=>t.s.endsWith('호차')).length,8)
  assert.ok(!cars.text.some(t=>t.s.includes('역역')))
  assert.ok(frame('KoS','성남',0,{reverse:true}).right.includes('수서행'))
})

test('local light rail LCDs retain asymmetric media feeds and route diagrams on short workings',()=>{
  const incheon=frame('Kb','검암',0,{calls:network.Kb.stops.slice(5,12)})
  assert.ok(incheon.left.includes('검암')&&incheon.right.includes('운연')&&incheon.right.includes('검단오류'))
  const ui=frame('Kl','성신여대입구',0,{vehicle:'UL114',speed:48,transfers:['K4']})
  assert.ok(ui.left.includes('성신여대입구')&&ui.left.includes('환승'))
  assert.ok(ui.right.includes('48')&&ui.right.includes('km/h'))
  const gimpo=frame('Km','구래',0)
  assert.equal(gimpo.right.length,0)
  assert.ok(gimpo.left.includes('101')&&gimpo.left.includes('고촌'))
  const sillim=frame('Kn','신림',2,{transfers:['K2']})
  assert.ok(sillim.left.some(s=>s.includes('2호선')))
  assert.ok(sillim.right.includes('신림')&&sillim.right.includes('◀'))
  const ever=frame('Kk','동백',0,{remaining:true})
  assert.deepEqual(ever.text.map(t=>t.s),['다음 역은','동백역 입니다'])
  assert.equal(frame('Kj','탑석',2).text[0].s,'종착역입니다')
  assert.ok(frame('KjD','탑석',2).text[0].s.includes('탑석'))
  const calls=network.Kp.stops.map((s,i)=>({...s,d:i*500}))
  const maglev=frame('Kp','워터파크',0,{speed:59,calls,reverse:true,distance:200})
  assert.ok(maglev.left.includes('59 km/h')&&maglev.left.includes('용유')&&maglev.left.includes('워터파크'))
  assert.ok(!maglev.left.includes('파라다이스시티'))
})

test('every Seoul working can paint both directions at endpoints and between calls',()=>{
  for(const [code,line] of Object.entries(network)){
    const last=line.stops.length-1
    for(const reverse of [false,true])for(const i of [0,Math.floor(last/2),last]){
      for(const t of [0,5,9,13,17]){
        const page=passengerPage(code,t,t!==0)
        const v=frame(code,line.stops[i].name,page,{side:i?reverse?-1:1:0,remaining:t===0,reverse})
        assert.ok(v.text.length>0,code+' '+i)
        assert.ok(v.text.every(w=>typeof w.s==='string'),code+' '+i+' '+page)
      }
    }
  }
})

test('local campaigns use only landmarks on the selected service',()=>{
  const ad={ad:0}
  assert.ok(frame('K1','용산',2,ad).left.includes('차이나타운'))
  assert.ok(!frame('K1S','용산',2,ad).left.includes('차이나타운'))
  assert.ok(frame('K2','성수',0,{...ad,vehicle:'2017'}).left.includes('석촌호수'))
  assert.ok(!frame('K2S','성수',0,{...ad,vehicle:'2058'}).left.includes('석촌호수'))
  assert.ok(frame('K7','자양',0,ad).right.includes('뚝섬한강공원'))
  assert.ok(frame('Kd','구성',0,ad).right.includes('수인분당선 서울숲역'))
})

test('Korail panels change on approach and reverse the Yongsan / Guseong ad layout',()=>{
  const call=(t,remaining=false)=>frame('K1','용산',passengerPage('K1',t,!remaining),{remaining,vehicle:'312025',transfers:['Kc']})
  const heading=call(0,true),station=call(0),door=call(4),transfer=call(8),platform=call(14)
  assert.ok(heading.right.includes('인천행')&&!heading.right.includes('용산'))
  assert.ok(station.right.includes('Yongsan')&&!station.right.includes('왼쪽'))
  assert.ok(door.right.includes('왼쪽')&&!door.right.includes('경의중앙선'))
  assert.ok(transfer.right.includes('경의중앙선')&&!transfer.right.includes('왼쪽'))
  assert.ok(platform.right.includes('4-4'))
  for(const page of [door,transfer,platform])assert.deepEqual(station.left,page.left)
  const other=frame('Kd','구성',4,{vehicle:'351017',transfers:['Ko']})
  assert.ok(other.left.includes('구성')&&other.left.includes('GTX-A'))
  assert.ok(!other.right.includes('구성'))
})

test('Korail keeps limited, green and ordinary express distinct from a local running on express tracks',()=>{
  const caption=type=>frame('K1S','용산',0,{remaining:true,type}).text
  assert.equal(caption('경부 급행').find(t=>t.s==='(급행)').color,'#cd3727')
  assert.equal(caption('서울 급행').find(t=>t.s==='(급행)').color,'#238044')
  assert.ok(caption('경인 특급').some(t=>t.s==='(특급)'))
  assert.ok(!caption('일반·급행선').some(t=>t.s==='(급행)'))
  assert.ok(frame('K1','인천',7).right.includes('종착역'))
  assert.ok(!frame('K1','동인천',7).right.includes('종착역'))
})

test('the two aisle screens repeat a bilingual ticker on 217, 258 and regional trains',()=>{
  for(const vehicle of ['2017','2917','2058','2358']){
    const v=frame('K2','잠실새내',1,{vehicle})
    assert.deepEqual(v.left,v.right)
    assert.ok(v.left.includes('잠실새내(Jamsilsaenae)'))
    assert.equal(gangwayLed('K2',vehicle),false)
  }
  for(const vehicle of ['2045','2545']){
    assert.equal(gangwayLed('K2D',vehicle),true)
    const v=frame('K2D','까치산',2,{vehicle})
    assert.ok(v.left.includes('왼쪽')&&!v.right.includes('왼쪽'))
  }
  const show=page=>frame('Kc','옥수',page,{vehicle:'321017',transfers:['K3']})
  const stop=show(0),door=show(3),transfer=show(4)
  for(const v of [stop,door,transfer])assert.deepEqual(v.left,v.right)
  assert.ok(stop.left.includes('옥수')&&door.left.includes('LEFT')&&transfer.left.includes('3호선 4-4'))
})

test('Line 5 gangway aliases and approach card stay specific to the Woojin service',()=>{
  const train=canvas(),branch=canvas(),other=canvas()
  gangwayBoard(train.ctx,'K5','군자','Gunja',-1,true,false)
  gangwayBoard(branch.ctx,'K5M','군자','Gunja',-1,true,true)
  gangwayBoard(other.ctx,'K4','군자','Gunja',0,true,true)
  assert.equal(train.text[0].s,'군자(능동)')
  assert.equal(branch.text[0].s,'Gunja(Neung-dong)')
  assert.equal(other.text[0].s,'Gunja')
  assert.ok(train.colors.includes('#ffffff')&&!other.colors.includes('#ffffff'))
  const phase=passengerPage('K5',19,true)
  assert.ok(frame('K5','동대문역사문화공원',phase).left.includes('동대문역사문화공원(DDP)'))
  const card=frame('K5','방화',4,{car:'7',now:23*3600})
  assert.ok(card.left.includes('7호차')&&card.left.includes('Car 7'))
  assert.equal(card.left.filter(t=>t==='여유').length,8)
})

test('Metro bilingual pages use stored readings and the ring map includes both spurs',()=>{
  const labels=frame('K2','강남',4,{vehicle:'2045'}).left
  assert.ok(labels.includes('江南')&&labels.includes('カンナム'))
  const ring=frame('K2D','양천구청',5,{vehicle:'2045',remaining:true}).left
  assert.equal(ring.filter(s=>s==='시청').length,1)
  for(const name of ['까치산','신설동','성수','신도림'])assert.ok(ring.includes(name))
  assert.ok(frame('K7','자양',0).left.includes('자양(뚝섬한강공원)'))
  assert.ok(frame('K7','노원',4,{transfers:['K4']}).left.includes('8-4'))
  assert.ok(frame('K7','노원',4,{transfers:['K4'],reverse:true}).left.includes('1-1'))
})

test('every official alighting position is numeric and belongs to an actual direction and connecting line',()=>{
  const links=new Set()
  for(const [code,{stops}] of Object.entries(network)){
    for(let i=1;i<stops.length;i++){
      const a=stops[i-1].name,b=stops[i].name,l=code.slice(0,2)
      links.add([l,a,b].join(':'));links.add([l,b,a].join(':'))
    }
  }
  for(const [key,to] of Object.entries(data)){
    assert.ok(links.has(key),key)
    const [line,name]=key.split(':')
    for(const [id,position] of Object.entries(to)){
      assert.notEqual(id,line)
      assert.ok(Object.entries(network).some(([k,v])=>k.startsWith(id)&&v.stops.some(s=>s.name===name)),key+' '+id)
      const [car,door]=position.split('-').map(Number)
      assert.ok(car>=1&&car<=stock[line][1]&&door>=1&&door<=4,key)
    }
  }
  const stops=[{name:'용산',transfers:['Kc']},{name:'노량진'}]
  assert.deepEqual(transferDoors('K1',stops,0,'급행'),[])
  assert.deepEqual(transferDoors('K1',stops.slice(0,1),0,'일반'),[])
  assert.deepEqual(transferDoors('K1',[stops[0],{name:'신길'}],0,'일반'),[])
})

test('Line 9 uses service time, stops served, direction and per-car occupancy',()=>{
  const calls=network.K9.stops.filter(s=>['여의도','노량진','동작','고속터미널'].includes(s.name))
  const v=frame('K9X','노량진',0,{calls,reverse:true,now:24*3600+300})
  assert.ok(v.left.includes('오전')&&v.left.includes('12:05')&&v.left.includes('급 행'))
  assert.ok(!v.left.includes('노들')&&v.left.includes('동작'))
  assert.ok(v.text.find(w=>w.s==='노량진'&&w.y===313).x<v.text.find(w=>w.s==='동작'&&w.y===313).x)
  const local=frame('K9','동작',2,{transfers:['K4']})
  assert.ok(local.left.includes('일 반')&&local.left.includes('ALL STOP')&&local.left.includes('1-1'))
  const map=frame('K9X','노량진',passengerPage('K9',14,true),{calls,reverse:true})
  assert.ok(map.left.includes('개화')&&map.left.includes('중앙보훈병원')&&map.right.includes('노들'))
  assert.equal(map.text.filter(v=>v.s==='급행').length,16)
  assert.ok(!map.right.includes('도시의'))
  const cars=hour=>frame('K9','여의도',3,{now:hour*3600}).left
  assert.equal(cars(23).filter(s=>s==='여유').length,6)
  assert.ok(cars(8).includes('혼잡'))
  assert.ok(cars(8).indexOf('6칸')<cars(8).indexOf('1칸'))
  assert.ok(occupiedSeats(0,seatDensity(8),42)>occupiedSeats(0,seatDensity(23),42))
})

test('coach labels follow the seated riders, including minute, interchange and travel direction',()=>{
  for(const [line,name,connections,page,number,count,banks,cars] of [
    ['K9','여의도',['K5'],3,'9017',7,6,6],
    ['K7','노원',['K4'],4,'7062',7,6,8],
    ['K3','옥수',['Kc'],6,'3001',6,6,10],
    ['Ko','서울역',['K1','K4'],1,'A017',7,4,8]
  ]){
    for(const hour of [5.75,9.5,13.25,18,23.75]){
      const board=frame(line,name,page,{remaining:line==='Ko',now:hour*3600,transfers:connections,car:'2'})
      const labels=board.text.map(v=>v.s).filter(s=>['여유','보통','혼잡'].includes(s))
      const expected=Array.from({length:cars},(_,i)=>{
        const density=seatDensity(hour,name,connections.length)
        const spec={code:line,number},n=count*banks
        const riders=occupiedSeats(i,density,n,spec,count),total=occupiedSeats(i,1,n,spec,count)
        return riders>total*.75?'혼잡':riders>total*.5?'보통':'여유'
      })
      assert.deepEqual(labels,line==='K9'?expected.reverse():expected,line+' '+hour)
    }
  }
})
