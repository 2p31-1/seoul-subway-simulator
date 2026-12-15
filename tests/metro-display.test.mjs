import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {tracePosition,trafficDisplay,runCard,metroSpeed,metroTgis} from '../src/train/metro-display.ts'
import {getTrainSpec} from '../src/train/fleet.ts'

function context(){
  const words=[],highlights=[]
  return new Proxy({words,highlights,fillText(s){words.push(s)},fillRect(x,y,w,h){
    if(this.fillStyle==='#ffcea9')highlights.push({x,y,w,h})
  }},{get(obj,key){return obj[key]??(()=>{})}})
}

test('location panel follows a continuous closed main loop or open route including branches',()=>{
  for(const key of ['K2','K2S','K2D','K3','K4','K5','K5M','K6','K7','K8']){
    const loop=key==='K2',n=db[key].stops.length-Number(loop)
    const p=t=>tracePosition(loop,n,t)
    const a=p(0),z=p(loop?n:n-1)
    assert.equal(a.x===z.x&&a.y===z.y,loop,key)
    for(let i=0;i<=1000;i++){
      const t=i/1000*(loop?n:n-1)
      const {x,y}=p(t)
      assert.ok(x>=75&&x<=821&&y>=162&&y<=441,key)
      const q=p(t-.0001)
      assert.ok(Math.hypot(x-q.x,y-q.y)<.1,key)
    }
  }
})

test('display clocks, directional stops and operating data derive from the selected service',()=>{
  const stations=db.K2.stops.slice(0,-1).map(x=>x[1])
  const data={stations,position:21,others:[{number:'S2843',dir:1,position:42.5}],number:'S2054',
    dir:-1,now:86403,ato:true,calls:[{name:'강남',arrival:86400,departure:86430}]}
  const p=context()
  trafficDisplay(p,'K2',data)
  for(const str of ['00:00:03','2호선  외선순환','S2054','시각표 기준  1개 열차',...stations])
    assert.ok(p.words.includes(str),str)
  metroSpeed(p,0,80,-3,true,data)
  metroTgis(p,getTrainSpec('K2'),'강남','S2054',0,-3,0,1,true,data)
  for(const str of ['자동','제동','열림','B3','출발 00:00:30'])assert.ok(p.words.includes(str),str)
})

test('only one occurrence is highlighted in a schedule with a repeated station',()=>{
  const p=context()
  const calls=[{name:'응암',arrival:0,departure:20},{name:'응암',arrival:880,departure:900}]
  runCard(p,{calls,now:877,number:'S6033'},'응암','K6')
  assert.deepEqual(p.highlights.map(h=>h.y),[147])
  const free=context()
  runCard(free,{stations:['응암','역촌'],dir:1,calls:[],number:'6001'},'응암','K6')
  assert.ok(free.words.includes('역촌'))
  assert.ok(!free.words.some(s=>s.includes(':')))
})
test('Eungam loop joins the trunk and both visits share one station label',async()=>{
  const {eungamPosition}=await import('../src/train/metro-display.ts')
  const stations=db.K6.stops.map(s=>s[1]),n=stations.length
  const a=eungamPosition(n,0),b=eungamPosition(n,6)
  assert.ok(Math.hypot(a.x-b.x,a.y-b.y)<1e-6)
  const p=context()
  trafficDisplay(p,'K6',{stations,position:6.5,others:[],number:'S6102',dir:-1,now:30000})
  assert.equal(p.words.filter(w=>w==='응암').length,1)
  const q=context()
  runCard(q,{number:'S6102',calls:[],itinerary:['응암','역촌','불광','독바위','연신내','구산','응암'],callIndex:6,dir:-1},'응암','K6')
  assert.equal(q.highlights[0].y,119+6*28)
})
