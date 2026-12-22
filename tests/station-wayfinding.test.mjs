import {test} from 'node:test'
import assert from 'node:assert/strict'
import {FrontSide} from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure,seoulNetwork} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {isKorail,koreanSigns,stationFont} from '../src/scene/koreanSigns.ts'
import {readings} from '../src/scene/signReadings.ts'
import {signs} from '../src/scene/signs.ts'
import {Station} from '../src/scene/station.ts'
import {gapAt} from '../src/scene/way.ts'

const net=seoulNetwork(db)
function mockGlobal(t,key,value){
  const old=Object.getOwnPropertyDescriptor(globalThis,key)
  t.after(()=>old?Object.defineProperty(globalThis,key,old):delete globalThis[key])
  globalThis[key]=value
}
function recorder(){
  const words=[],scales=[]
  return new Proxy({words,scales,createLinearGradient:()=>({addColorStop(){}}),
    fillText(value,x){words.push({value,x,font:this.font})},
    scale(x){scales.push(x)}
  },{get:(o,k)=>o[k]??(()=>{})})
}

test('surface Seoul Station and underground Line 1 use different sign families',()=>{
  assert.equal(isKorail(net.K1S,'133',true),true)
  assert.equal(isKorail(net.K1S,'133',false),false)
  assert.match(stationFont(true,'서울역'),/^"Korail"/)
  assert.match(stationFont(false,'서울역'),/^"Seoul"/)
  for(const rail of [true,false]){
    assert.match(stationFont(rail,'서울역'),/Malgun Gothic.*Noto Sans KR.*sans-serif$/)
    assert.match(stationFont(rail,'江南   カンナム'),/Noto Sans JP Variable/)
  }
  assert.equal(readings['삼성'].split(' ')[0],'三成')
  assert.equal(readings['가락시장'].split(' ')[0],'可樂市場')
})

test('Guro board follows the chosen branch, including the P142 station code',t=>{
  mockGlobal(t,'Path2D',class{})
  for(const [route,code,other] of [['K1','142','P142'],['K1S','P142','142']]){
    const line=net[route],i=line.stops.findIndex(s=>s.code==='141')
    const signs=koreanSigns(line,{stop:line.stops[i],outside:true},[])
    for(const side of [1,-1]){
      const ctx=recorder()
      signs.board(ctx,side,line.stops[i-1],line.stops[i+1])
      const at=value=>ctx.words.find(w=>w.value===value)?.x
      assert.equal(Math.sign(at(code)-at('Guro')),side)
      assert.equal(Math.sign(at('140')-at('Guro')),-side)
      assert.equal(at(other),undefined)
      assert.deepEqual(ctx.scales,[side])
    }
  }
})

test('both screen-door faces order neighbouring stations for passengers',t=>{
  mockGlobal(t,'Path2D',class{})
  for(const [route,name] of [['K2','강남'],['K1','광운대']]){
    const line=net[route],i=line.stops.findIndex(s=>s.name===name)
    const labels=koreanSigns(line,{stop:line.stops[i],outside:route==='K1'},[])
    assert.ok(labels.directional)
    for(const dir of [-1,1]){
      const ctx=recorder(),next=line.stops[i+dir],prev=line.stops[i-dir]
      labels.header(ctx,dir,prev,next)
      const at=value=>ctx.words.find(w=>w.value===value)?.x
      assert.equal(Math.sign(at(next.name)-at(prev.name)),dir)
      assert.equal(at('나가는 곳'),undefined)
      assert.deepEqual(ctx.scales,[dir])
      if(route==='K1'){
        assert.ok(at('Kwangwoon Univ.'))
        assert.ok(at('光云大学   クァンウンデ'))
      }
    }
  }
})

test('Gangnam separates the stair exit and the approach guide in either direction',t=>{
  mockGlobal(t,'Path2D',class{})
  mockGlobal(t,'document',{documentElement:{lang:'ko'},createElement:()=>{
    const ctx=recorder()
    return {getContext:()=>ctx}
  }})
  for(const dir of [-1,1]){
    const {plan,tracks}=departure(db,'K2',0,dir),c=new Course(plan.line,dir,tracks)
    const st=c.stations.find(s=>s.stop.code==='222')
    const materials=new Map()
    const kit={sign:(key,map)=>materials.set(key,{map}),material:key=>materials.get(key)}
    const jobs=[],labels=signs(kit,c,st,net,jobs)
    assert.notEqual(labels.header,labels.farHeader)
    for(const paint of jobs)paint()
    const context=key=>kit.material(key).map.image.getContext('2d')
    for(const [key,step] of [[labels.header,1],[labels.farHeader,-1]]){
      const ctx=context(key)
      assert.equal(kit.material(key).side,FrontSide)
      const next=c.stations[st.index+step].stop.name
      const x=ctx.words.find(w=>w.value===next).x
      assert.equal(Math.sign(x-384),c.doorSide(st))
    }
    const faces=[]
    const batch=new Proxy({face:(...args)=>faces.push(args),plate:(...args)=>faces.push(args)},{get:(o,k)=>o[k]??(()=>{})})
    Station.prototype.canopy.call({batch,st,labels,c,side:st.side,edge:st.edge,
      a:st.d-st.half,z:st.d+st.half,gap:gapAt(c,st.d),wall:-7.4,farWall:11.6,
      floor:1.1,y:4.9,palette:[0,0,0,0],gangnam:true})
    const guides=faces.filter(([key])=>key===labels.gangnamGuide)
    assert.equal(guides.length,1)
    const [,d,x,,w,,yaw]=guides[0]
    assert.ok(d<st.d-9.5)
    assert.equal(yaw,0)
    assert.ok(Math.abs(x)-w/2>st.edge+.31)
    const guide=context(labels.gangnamGuide),stairs=context(labels.exit)
    assert.deepEqual(stairs.words.map(w=>w.value),['나가는 곳','Exit','出口'])
    for(const text of ['갈아타는 곳','신분당','나가는 곳','1','12'])assert.ok(guide.words.some(w=>w.value===text))
    assert.deepEqual(guide.scales,[c.doorSide(st)])
    assert.equal(kit.material(labels.gangnamGuide).side,FrontSide)
  }
})
