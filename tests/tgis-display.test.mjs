import assert from 'node:assert/strict'
import {test} from 'node:test'
import {getTrainSpec} from '../src/train/fleet.ts'
import {adjacentTrains,metroTgis,trafficDisplay,runCard,changeoverStrip,changeoverAlert,changeoverKey} from '../src/train/metro-display.ts'
import {ChangeoverState} from '../src/seoul/changeover.ts'
import {BrakeBlend} from '../src/seoul/brake-blend.ts'
import {brakeKey,brakeMatrix,pressureGauge} from '../src/train/metro-display.ts'

function panel(){
  const words=[],marks=[]
  return new Proxy({
    words,marks,
    fillText(text){words.push(text)},
    fillRect(x,y,w,h){if(this.fillStyle==='#ffcea9')marks.push({x,y,w,h})}
  },{get:(obj,key)=>obj[key]??(()=>{})})
}

test('location tablet orders same-direction trains across the City Hall seam in either direction',()=>{
  const d={stations:Array(43),position:42.7,dir:1,others:[
    {number:'forward',position:.25,dir:1},{number:'far',position:3,dir:1},
    {number:'back',position:41,dir:1},{number:'opposite',position:42.75,dir:-1}]}
  const pair=adjacentTrains('K2',d)
  assert.equal(pair.ahead.number,'forward')
  assert.equal(pair.behind.number,'back')
  d.dir=-1
  const reverse=adjacentTrains('K2',d)
  assert.equal(reverse.ahead,undefined)
  assert.equal(reverse.behind.number,'opposite')
  assert.equal(adjacentTrains('K2D',d).ahead,undefined)
})

test('loop marker direction overrides inbound direction and distinguishes timetable stops from running trains',()=>{
  const d={dir:-1,markerDir:1,position:2.1,stations:['응암','역촌','불광','독바위','연신내','구산','응암','새절','증산'],
    stopped:false,delaySeconds:74,now:86405,number:'S6101',others:[
      {number:'S6102',dir:1,position:1,stopped:true},
      {number:'S6103',dir:1,position:4.25,stopped:false},
      {number:'S6104',dir:-1,position:7,stopped:true}]}
  const p=panel()
  trafficDisplay(p,'K6',d)
  for(const s of ['00:00:05','지연 1분 14초','독바위 방면','역촌 정차','구산 방면','S6102','S6103'])
    assert.ok(p.words.includes(s),s)
  assert.ok(!p.words.includes('S6104'))
})

test('TGIS and the paper schedule stay on the delayed visit including after midnight',()=>{
  const calls=[{name:'응암',arrival:86395,departure:86415},{name:'응암',arrival:87200,departure:87220}]
  const d={number:'S6101',calls,callIndex:0,now:87230,dir:1,ato:false}
  const screen=panel()
  metroTgis(screen,getTrainSpec('K6'),'응암','',0,-9,0,1,true,d)
  for(const s of ['도착 23:59:55','출발 00:00:15','오른쪽 열림','비상제동'])assert.ok(screen.words.includes(s),s)
  assert.ok(!screen.words.includes('출발 00:13:40'))
  const card=panel()
  runCard(card,d,'응암','K6')
  assert.deepEqual(card.marks,[{x:6,y:119,w:292,h:28}])
})

test('free-driving card uses actual itinerary numbers and leaves out schedule columns',()=>{
  const itinerary=Array.from({length:22},(_,i)=>'역'+i)
  const p=panel()
  runCard(p,{number:'2017',calls:[],itinerary,callIndex:21,dir:-1},'역21','K2')
  assert.equal(p.marks[0].y,119+15*28)
  for(const s of ['순번','22','역21'])assert.ok(p.words.includes(s),s)
  for(const s of ['도  착','출  발','—','역5'])assert.ok(!p.words.includes(s),s)
})

function selectorDisplay(state,metro){
  const p=panel()
  changeoverStrip(p,state)
  changeoverAlert(p,state,metro)
  return p.words
}

test('cab power selection and neutral-section progress repaint even at constant speed',()=>{
  const stations=['회기','청량리'].map((name,index)=>({index,d:index*1600,stop:{name}}))
  const state=new ChangeoverState({line:{code:'K1'},dir:1,stations},0,1600,false)
  const first=changeoverKey(state)
  state.update(420,false)
  assert.notEqual(changeoverKey(state),first)
  const approach=changeoverKey(state)
  const words=selectorDisplay(state,false)
  for(const label of ['AC','DC','ATS','ATC','절환 예고','350 m',state.notice])
    assert.ok(words.includes(label),label)
  state.update(421,false)
  assert.equal(changeoverKey(state),approach)
  state.update(423,false)
  assert.notEqual(changeoverKey(state),approach)
  state.update(780,false)
  assert.ok(selectorDisplay(state,false).includes('절연구간'))
  state.update(840,false)
  assert.ok(selectorDisplay(state,false).includes('역행 차단'))
  state.power=state.requiredPower
  state.update(840,false)
  assert.ok(!selectorDisplay(state,false).includes('역행 차단'))
  assert.notEqual(changeoverKey(state),first)
})

test('Line 4 alert shows the requested signal and clears when automatic transfer finishes',()=>{
  const station={stop:{name:'금정'},index:0,d:1000}
  const state=new ChangeoverState({line:{code:'K4'},dir:1,stations:[station]},0,2000,true)
  state.update(800,true)
  const words=selectorDisplay(state,true)
  assert.ok(words.includes('200 m'))
  assert.ok(words.some(s=>s.includes('ATS 자동')))
  state.update(1001,true)
  assert.equal(state.signal,'ATS')
  assert.ok(!selectorDisplay(state,true).some(s=>s.includes('자동')))
})

test('each TGIS brake column reports its own pressures and motor effort, including Line 2 branches',()=>{
  for(const code of ['K1','K2','K2S','K2D','K3','K4','K5','K6','K7','K8','K9']){
    const f=getTrainSpec(code)
    const b=new BrakeBlend(f)
    b.update(.1,.625,54,false,true)
    const rows=[[],[],[]]
    const p=panel()
    const metro=!['K1','K9'].includes(code)
    p.fillText=(word,x,y)=>{
      p.words.push(word)
      const i=Math.floor((y-(metro?149:137))/(metro?24:28))
      if(x>70&&rows[i])rows[i].push(word)
    }
    if(metro)metroTgis(p,f,'역','',54,-5,0,0,false,undefined,b)
    else brakeMatrix(p,b,false,-5,'닫힘')
    assert.equal(rows[0].length,f.count,code)
    assert.deepEqual(rows[0],b.cars.map(c=>String(Math.round(c.bc))),code)
    assert.deepEqual(rows[1],b.cars.map(c=>String(Math.round(c.mr))),code)
    assert.deepEqual(rows[2],b.cars.map(c=>c.motor?Math.round(c.regen*100)+'%':'—'),code)
    assert.ok(p.words.includes('회생 '+Math.round(b.regen*100)+'%'))
    const before=brakeKey(b)
    b.cutOut=true
    b.update(.1,.625,54,false,true)
    assert.notEqual(brakeKey(b),before)
    const q=panel()
    brakeMatrix(q,b,metro,-5,'닫힘')
    assert.ok(q.words.includes('회생제동 개방'))
    assert.equal(q.words.filter(s=>s==='225').length,f.count)
    const cut=brakeKey(b)
    b.cars.at(-1).mr-=1
    assert.notEqual(brakeKey(b),cut)
  }
})

test('pressure needles agree with the lead BC, lead MR and powered car BC readouts',()=>{
  const b=new BrakeBlend(getTrainSpec('K1'))
  b.update(.1,.625,54,false,true)
  for(const [i,name,value,scale] of [[0,'BC 1',b.cars[0].bc,600],[1,'MR 1',b.cars[0].mr,1200],[2,'BC 2',b.cars[1].bc,600]]){
    const p=panel()
    let tip
    p.lineTo=(x,y)=>{tip=[x,y]}
    pressureGauge(p,i,b)
    assert.ok(p.words.includes(name))
    assert.ok(p.words.includes('kPa'))
    assert.equal(p.words.at(-1),String(Math.round(value)))
    const angle=Math.PI*(.75+value/scale*1.5)
    assert.ok(Math.hypot(tip[0]-59-42*Math.cos(angle),tip[1]-59-42*Math.sin(angle))<1e-6)
  }
})
