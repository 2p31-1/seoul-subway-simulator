import assert from 'node:assert/strict'
import {test} from 'node:test'
import {getTrainSpec} from '../src/train/fleet.ts'
import {adjacentTrains,trafficDisplay,runCard,changeoverStrip,changeoverAlert,changeoverKey} from '../src/train/metro-display.ts'
import {carDigits,carNumbers,monitorOf,trainMonitor} from '../src/train/tgis.ts'
import {dialOf,shownDistance,trainSpeed} from '../src/train/cab-speed.ts'
import {ChangeoverState} from '../src/seoul/changeover.ts'
import {BrakeBlend} from '../src/seoul/brake-blend.ts'
import {brakeKey,pressureGauge} from '../src/train/metro-display.ts'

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

const cab=(code,vehicle,more)=>({train:getTrainSpec(code,vehicle),next:'옥수',destination:'오금',number:'3021',speed:47.6,limit:65,notch:0,
  left:0,right:0,stopped:false,remaining:640,now:32591,ato:false,...more})
const read=(draw,s)=>{const p=panel();draw(p,s);return p.words}

test('the paper schedule stays on the delayed visit including after midnight',()=>{
  const calls=[{name:'응암',arrival:86395,departure:86415},{name:'응암',arrival:87200,departure:87220}]
  const d={number:'S6101',calls,callIndex:0,now:87230,dir:1,ato:false}
  const card=panel()
  runCard(card,d,'응암','K6')
  assert.deepEqual(card.marks,[{x:6,y:119,w:292,h:28}])
})

test('every train has its own generation of monitor',()=>{
  const kinds={K1:'korail-new',K2:'metro',K2S:'metro',K3:'metro',K4:'metro',K5:'metro',K6:'rapid',K7:'rapid',K8:'amber',K9:'nine',
    Ka:'incheon',Kb:'pair',Kc:'korail',Kd:'korail',Ke:'airport',KeX:'airport',Kf:'korail',Kg:'capsule',Kh:'korail',Ki:'korail-new',Ko:'express'}
  for(const [code,kind] of Object.entries(kinds))assert.equal(monitorOf(getTrainSpec(code)),kind,code)
  for(const [vehicle,kind] of [['312014','korail-new'],['311047','korail'],['5111','korail']])
    assert.equal(monitorOf(getTrainSpec('K1',vehicle)),kind)
})

test('the time, next stop, speed and train number are on the monitor of every train',()=>{
  for(const [code,vehicle] of [['K1'],['K1','311047'],['K2'],['K3'],['K4'],['K5'],['K6'],['K7'],['K8'],['K9'],['Ka'],['Kb'],['Kc'],['Kd'],['KeX'],['Kf'],['Kg'],['Kh'],['Ki'],['Kl'],['Ko'],['Kp']]){
    const words=read(trainMonitor,cab(code,vehicle)).join('\n')
    // The amber monitor and GTX-A leave the speed to the display beside it.
    for(const s of ['09:03:11','옥수','3021',...(['K8','Ko'].includes(code)?[]:['48'])])assert.ok(words.includes(s),code+' '+s)
  }
})

test('car numbers follow the consist as seen from the leading cab',()=>{
  assert.deepEqual(carNumbers(getTrainSpec('K3')).slice(0,3),['3016','3116','3216'])
  assert.deepEqual(carNumbers({...getTrainSpec('K2'),number:'2917'}).slice(0,3),['2917','2817','2717'])
  assert.deepEqual(carDigits(getTrainSpec('K6')),['0','7','6','5','4','3','2','1'])
  assert.deepEqual(carDigits(getTrainSpec('K8')),['0','7','6','4','2','1'])
  assert.deepEqual(carDigits(getTrainSpec('Ke')),['8','7','4','3','2','1'])
  assert.equal(carDigits(getTrainSpec('Kc')).at(-1),'9')
})

test('an emergency application opens the notice of the 312000 series',()=>{
  assert.ok(read(trainMonitor,cab('K1','312025',{notch:-9})).includes('비상제동 체결'))
  assert.ok(!read(trainMonitor,cab('K1','312025',{notch:-8})).includes('비상제동 체결'))
})

test('traction is off on the monitor in a dead section',()=>{
  const changeover={power:'AC',signal:'ATC',neutral:true,tractionBlocked:false,notice:'절연구간 · 타행',distance:0}
  const f=getTrainSpec('K4'),motors=new BrakeBlend(f).cars.filter(c=>c.motor).length
  const words=read(trainMonitor,cab('K4',undefined,{changeover}))
  assert.equal(words.filter(s=>s==='OFF').length,motors)
  assert.ok(words.includes('절연구간 · 타행'))
})

test('speed displays show the live speed and round the way ahead',()=>{
  for(const code of ['K2','K3','K4','K5','K6','K7','K8','K9','Kg','Kb','Ko']){
    const kind=dialOf(code),words=read((p,s)=>trainSpeed(p,kind,s),{...cab(code),squash:1}).join('\n')
    // Lines 6 to 9 and Shinbundang draw the figure as segments.
    if(!['arc','adu','adu-blue'].includes(kind))assert.ok(words.includes('48'),code)
  }
  assert.equal(dialOf('Kd'),undefined)
  assert.deepEqual([1840,643,42.4,-3,Infinity].map(shownDistance),[1850,640,42,0,Infinity])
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
  trainMonitor(p,cab(metro?'K4':'K1',undefined,{changeover:state}))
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

test('each car reports its own cylinder pressure and motor share while braking',()=>{
  for(const code of ['K2','K2S','K2D','K3','K4','K5','K6','K7','K8','K9']){
    const f=getTrainSpec(code),b=new BrakeBlend(f)
    assert.ok(!read(trainMonitor,cab(code,undefined,{brakes:b})).some(s=>/^\d+%$/.test(s)),code)
    b.update(.1,.625,54,false,true)
    const shown=words=>[words.filter(s=>/^\d+%$/.test(s)),words.filter(s=>/^\d{2,3}$/.test(s)&&s!=='25'&&s!=='48'&&s!=='65')]
    const [share,air]=shown(read(trainMonitor,cab(code,undefined,{notch:-5,brakes:b})))
    assert.deepEqual(share,b.cars.filter(c=>c.motor).map(c=>Math.round(c.regen*100)+'%'),code)
    assert.deepEqual(air,b.cars.filter(c=>c.bc>=.5).map(c=>String(Math.round(c.bc))),code)
    const before=brakeKey(b)
    b.cutOut=true
    b.update(.1,.625,54,false,true)
    assert.notEqual(brakeKey(b),before)
    const [none,all]=shown(read(trainMonitor,cab(code,undefined,{notch:-5,brakes:b})))
    assert.equal(none.length,0,code)
    assert.equal(all.filter(s=>s==='225').length,f.count,code)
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
