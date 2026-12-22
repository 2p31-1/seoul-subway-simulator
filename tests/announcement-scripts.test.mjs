import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure,routes} from '../src/seoul/network.ts'
import {departures} from '../src/seoul/service.ts'
import {Course} from '../src/course.ts'
import {Simulation} from '../src/simulation.ts'
import {bulletin} from '../src/seoul/announcement.ts'

function booked(code,from,id,dir=1){
  const runs=JSON.parse(gunzipSync(readFileSync('public/data/service/'+code+'-0.bin')))
  const start=db[code].stops.findIndex(s=>s[1]===from)
  const booking=departures(runs,code,start,dir,0).find(b=>id.test(b.run[0]))
  assert.ok(booking,code+' '+from+' '+id)
  const {plan,tracks}=departure(db,code,start,dir,booking)
  return new Simulation(new Course(plan.line,dir,tracks),plan,'ride')
}

function trip(code,name,changes={}){
  const {plan}=departure(db,code,0,1)
  const stop=plan.line.stops.find(s=>s.name===name)
  assert.ok(stop,code+' '+name)
  const current={},target={stop}
  return {plan,target,current,course:{dir:1,doorSide:()=>1,stations:[]},calls:[current,target],...changes}
}
function arrival(code,name,terminal=false){
  const sim=trip(code,name)
  if(terminal)sim.final=sim.target
  return bulletin('approach',sim)
}

for(const [key,from] of [['K1','남영'],['K3','도곡'],['K4','노원']]){
  test(key+' selects the operator of each real through service at '+from,()=>{
    const k=booked(key,from,/^K/),s=booked(key,from,/^S/)
    const rail=bulletin('approach',k),metro=bulletin('approach',s)
    assert.equal(rail.korail,true)
    assert.equal(metro.korail,false)
    assert.match(rail.en,/station number is/)
    assert.doesNotMatch(metro.en,/station number/)
    if(key==='K1'){
      assert.match(metro.ko,/용산역.*문산.*경의중앙선/)
      assert.doesNotMatch(metro.ko,/KTX/)
      assert.match(rail.ko,/경의중앙선.*KTX/)
    }
    if(key==='K4'){
      assert.match(metro.ko,/1호선.*창동역.*내리실 문/)
      assert.match(rail.ko,/창동역.*내리실 문.*1호선/)
    }
  })
}
test('local and express Line 9 use opposite service grades only at express stops',()=>{
  for(const prefix of [/^E/,/^C/]){
    const train=booked('K9','염창',prefix)
    const fast=prefix.test('E')
    const text=bulletin('approach',train)
    assert.match(bulletin('depart',train).ko,fast?/급행/:/일반/)
    if(fast){
      assert.match(text.ko,/당산역.*일반열차.*2호선/)
      assert.match(text.en,/Dangsan.*You may exit.*Line number 2.*all-stop/)
    }else assert.doesNotMatch(text.ko,/급행열차/)
  }
  assert.match(arrival('K9','당산').en,/Line number 2.*express train/)
  assert.match(arrival('K9X','김포공항',true).ko,/개화 방면.*일반열차/)
  assert.doesNotMatch(arrival('K9X','중앙보훈병원',true).ko,/일반열차/)
})
test('named branches and station-specific transfer positions',()=>{
  assert.match(arrival('K2','성수').ko,/성수.*무신사.*1호선.*우이신설선.*신설동행/)
  assert.match(arrival('K2','성수').en,/Sinseol-dong.*Line number 1.*Ui–Sinseol/)
  assert.match(arrival('K5','강동').ko,/강동성심병원.*마천행/)
  assert.match(arrival('K6','응암').ko,/역촌, 불광/)
  assert.match(arrival('K7','자양').ko,/한강버스.*자양역/)
  assert.match(arrival('K8','천호').ko,/5호선.*천호역.*내리실 문/)
  assert.match(arrival('K8','잠실').ko,/잠실역.*내리실 문.*2호선/)
})
test('terminal door and belongings guidance differs by fleet, with short captions preserved',()=>{
  const end=arrival('Kd','고색',true)
  assert.match(end.ko,/마지막 역인.*고색역.*인천/)
  assert.match(end.en,/K 2 4 6.*last station.*Incheon.*Thank/)
  assert.doesNotMatch(end.ko,/내리실 문|물건/)
  assert.match(arrival('K3','대화',true).ko,/종착역인.*대화역.*두고 내리는 물건.*안녕히 가십시오/)
  assert.match(arrival('K3','대화',true).en,/last station\. Please make sure you have all your belongings with you when you leave the train\. Thank you\.$/)
  assert.match(arrival('K5','하남검단산',true).ko,/마지막 역인.*내리실 문.*두고 내리는 물건/)
  assert.doesNotMatch(arrival('K8','모란',true).ko,/내리실 문/)
  assert.match(arrival('Kc','문산',true).ko,/임진강/)
})
test('regional numbers, alternate names and short railway scripts',()=>{
  assert.match(arrival('Kf','별내').en,/Byeollae.*Sahmyook University.*P 1 2 4.*Line number 8/)
  assert.doesNotMatch(arrival('K8','별내',true).ko,/삼육대/)
  assert.match(arrival('Ki','초지').en,/^This station number is S 2 6, Choji/)
  assert.match(arrival('Ki','김포공항').en,/Gimpo International Airport.*S 1 3/)
  assert.match(arrival('K1D','서동탄',true).en,/P 1 5 7 dash 1/)
  assert.match(arrival('Ke','계양').ko,/인천 지하철 1호선/)
  assert.match(arrival('Ka','부평').en,/exit doors/)
  assert.match(arrival('Kk','기흥',true).en,/^Now arriving at.*watch your step/)
  assert.equal(arrival('Kj','동오').ko,'이번 역은 동오역입니다.')
  assert.match(arrival('Kn','보라매').en,/Boramae\. The doors/)
})
test('KORAIL express calls out the next scheduled stop instead of a passing station',()=>{
  const sim=trip('K1','부천')
  sim.plan.train={number:'K101',type:'급행'}
  sim.final={stop:{name:'동인천',en:'Dongincheon'}}
  assert.match(bulletin('depart',sim).ko,/동인천 가는 급행 열차로, 다음 정차 역은 부천역/)
  assert.match(bulletin('depart',sim).en,/express.*Dongincheon.*next stop is Bucheon/)
  sim.target.index=10
  sim.calls.push({index:13,stop:{name:'송내',en:'Songnae'}})
  assert.match(bulletin('approach',sim).ko,/부천대역.*다음 정차역은 송내역/)
  sim.plan.train.type='일반·급행선'
  assert.doesNotMatch(bulletin('depart',sim).ko,/급행/)
  assert.doesNotMatch(bulletin('approach',sim).ko,/다음 정차역/)
})
test('door warnings and airport train types use the selected service',()=>{
  const airport=trip('Ke','인천공항1터미널')
  airport.final={stop:{name:'인천공항2터미널',en:'Incheon Airport Terminal 2'}}
  assert.match(bulletin('depart',airport).en,/all-stop.*Incheon International Airport Terminal 2/)
  airport.plan.train={type:'직통'}
  assert.match(bulletin('depart',airport).ko,/직통열차/)
  assert.match(bulletin('close',airport).en,/doors are closing/)
  assert.match(bulletin('close',trip('Kj','회룡')).ko,/안전문/)
  assert.match(bulletin('close',trip('K9','당산')).en,/doors are closing/)
  assert.equal(bulletin('close',trip('K9','당산'),4).en,'')
})
test('English destination and arrival names expand the abbreviations on route maps',()=>{
  const sim=trip('K2','교대')
  assert.match(bulletin('approach',sim).en,/Seoul National University of Education/)
  const line=trip('K3','경찰병원')
  line.final=line.target
  assert.match(bulletin('depart',line).en,/bound for National Police Hospital/)
})
test('every supported line produces bilingual normal and fast station messages',()=>{
  for(const code of Object.keys(routes)){
    const {plan}=departure(db,code,0,1)
    const calls=plan.line.stops.map(stop=>({stop}))
    const sim={plan,course:{dir:1,doorSide:()=>-1,stations:calls},calls,final:calls.at(-1)}
    for(const target of calls)for(const rate of [1,2,4]){
      const {ko,en}=bulletin('approach',{...sim,target},rate)
      assert.ok(ko.includes(target.stop.name)&&en,code+' '+ko)
      assert.doesNotMatch(ko+en,/undefined|역역|NaN/)
      const departure=bulletin('depart',{...sim,target,current:calls[0],final:target},rate)
      // Trains around Line 2 say nothing, and GTX-A only speaks Korean.
      if(!['K2','Ko','KoS'].includes(code))assert.match(departure.en,/[a-z]/i,code+' '+departure.ko)
      assert.doesNotMatch(en+' '+departure.en,/\p{Script=Hangul}|undefined|(?:Nat|Int)['’]l|\bUniv\./u)
    }
  }
})
test('operator wording of departures, transfers and terminals follows the 2023–2026 scripts',()=>{
  assert.match(bulletin('close',trip('Ke','계양')).ko,/^열차가 곧 출발합니다\. 출입문 닫습니다\.$/)
  assert.equal(bulletin('close',trip('Ke','계양')).en,'Train is ready to depart. The doors are closing.')
  assert.equal(bulletin('close',trip('Kk','기흥')).en,'The doors are closing. Please stand clear.')
  assert.match(bulletin('close',trip('Kn','보라매')).ko,/출입문 닫습니다\. 출입문 닫습니다\.$/)
  assert.match(arrival('K9','당산').ko,/계속해서 이번 역에서 9호선 급행열차를 이용하실 고객과 2호선으로 환승하실 고객께서는 열차를 갈아타시기 바랍니다/)
  assert.match(arrival('K9X','김포공항',true).en,/Thank you for using the metro 9\.$/)
  const rail=arrival('K1','영등포')
  assert.equal(rail.korail,true)
  {
    assert.match(rail.ko,/빠르고 편안한 KTX를 이용하실 고객께서는 이번 역에서 내리시기 바랍니다/)
    assert.match(rail.en,/You can transfer to the fast and convenient K T X\./)
  }
})
test('the first departure greets, names what lies on the way and lists the stops of an express',()=>{
  const at=(code,from,dir=1)=>{
    const {plan,tracks}=departure(db,code,db[code].stops.findIndex(s=>s[1]===from),dir)
    return bulletin('depart',new Simulation(new Course(plan.line,dir,tracks),plan,'ride'))
  }
  assert.match(at('K3','대화').ko,/^오늘도 서울교통공사를 이용해 주셔서 감사합니다\. 우리 열차는 오금, 오금행 열차입니다\.$/)
  assert.match(at('Kd','청량리').ko,/^고객 여러분, 안녕하십니까\? 우리 열차는 .* 가는 열차입니다\.$/)
  assert.equal(at('K2','강남').ko,'')
  assert.match(at('Ka','계양').ko+at('Ka','송도달빛축제공원',-1).ko,/경유하는/)
  assert.match(at('Km','양촌').ko+at('Km','김포공항',-1).ko,/김포한강신도시, 사우, 고촌을 경유하는 김포공항, 김포공항행|경유하는/)
  assert.match(at('Kk','기흥').ko,/^손잡이를 꼭 잡아주시기 바랍니다\. 다음 역은/)
  const north=at('Ko','운정중앙')
  assert.match(north.ko,/^오늘도 GTX-A를 이용해 주셔서 감사합니다\. 우리 열차는/)
  assert.equal(north.en,'')
  const fast=booked('K1','동인천',/^K/,-1)
  fast.plan.train={...fast.plan.train,type:'급행'}
  const all=bulletin('depart',fast)
  assert.match(all.ko,/급행 열차로, /)
})
