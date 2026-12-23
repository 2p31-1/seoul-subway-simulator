import test from 'node:test'
import assert from 'node:assert/strict'
import {FrontSide} from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure,seoulNetwork} from '../src/seoul/network.ts'
import {signs} from '../src/scene/signs.ts'

const net=seoulNetwork(db)
function recorder(){
  const words=[],fills=[]
  return new Proxy({words,fills,createLinearGradient:()=>({addColorStop(){}}),
    fillRect(x,y,w,h){fills.push({x,y,w,h,color:this.fillStyle})},
    fillText(value,x,y){words.push({value,x,y,color:this.fillStyle})}
  },{get:(o,k)=>o[k]??(()=>{})})
}
function panels(t,key,dir,code){
  const {plan,tracks}=departure(db,key,1,dir)
  const c=new Course(plan.line,dir,tracks),st=c.stations.find(s=>+s.stop.code===code)
  const materials=new Map(),jobs=[]
  const kit={sign:(k,map)=>materials.set(k,{map}),material:k=>materials.get(k),
    remove:keys=>keys.forEach(k=>materials.delete(k))}
  const labels=signs(kit,c,st,net,jobs)
  for(const [key,value] of Object.entries({Path2D:class{},document:{documentElement:{lang:'ko'},createElement(){
    const ctx=recorder()
    return {getContext:()=>ctx}
  }}})){
    const old=Object.getOwnPropertyDescriptor(globalThis,key)
    t.after(()=>old?Object.defineProperty(globalThis,key,old):delete globalThis[key])
    globalThis[key]=value
  }
  for(const paint of jobs)paint()
  t.after(()=>{labels.dispose();assert.equal(materials.size,0)})
  const panel=kind=>{
    const m=kit.material(labels[kind])
    assert.equal(m.side,FrontSide)
    const canvas=m.map.image,ctx=canvas.getContext('2d')
    return {...ctx,aspect:canvas.width/canvas.height,words:ctx.words,find:word=>ctx.words.find(w=>w.value===word)}
  }
  return {panel,labels}
}

for(const dir of [-1,1])for(const key of ['K9','K9X']){
  test(`Gayang ${key} ${dir} identifies both local and express neighbours on each island`,t=>{
    const {labels,panel}=panels(t,key,dir,907)
    assert.equal(labels.header,key==='K9'?labels.nineLocalHeader:labels.nineExpressHeader)
    assert.equal(labels.platform,key==='K9'?labels.nineLocalPlatform:labels.nineExpressPlatform)
    for(const [type,west,east] of [['Local','양천향교','증미'],['Express','마곡나루','염창']]){
      for(const [other,sense] of [['',dir],['Far',-dir]]){
        const prefix='nine'+other+type
        const header=panel(prefix+'Header'),guide=panel(prefix+'Platform'),wall=panel(prefix+'Name')
        const next=sense===1?east:west
        assert.equal(wall.aspect,2)
        assert.ok(wall.find('(부민병원)'))
        assert.ok(header.find(west)&&header.find(east))
        assert.equal(Math.sign(header.find(next).x-480),type==='Local'?-1:1)
        assert.ok(guide.words.some(w=>w.value.includes(next)))
        assert.ok(guide.words.some(w=>w.value.includes(sense>0?'중앙보훈병원':type==='Local'?'개화':'김포공항')))
        assert.equal(Math.sign(wall.words.find(w=>w.value.startsWith(next)).x-512),type==='Local'?1:-1)
      }
    }
    assert.ok(panel('nineExpressBand').find('급행'))
    assert.ok(panel('nineLocalBand').find('일반'))
    const exit=panel('exit')
    assert.ok(exit.find('2')&&exit.find('9')&&exit.find('나가는 곳'))
  })
}

for(const [code,next,rapid] of [[905,'양천향교','가양'],[920,'구반포','고속터미널']]){
  test(`Both types of service are signed separately at station ${code}`,t=>{
    const {panel}=panels(t,'K9',1,code)
    assert.ok(panel('nineLocalHeader').find(next))
    assert.ok(panel('nineExpressHeader').find(rapid))
    assert.ok(!panel('nineExpressHeader').find(next))
    assert.ok(panel('nineFarLocalPlatform').words.some(w=>w.value.includes('개화')))
    assert.ok(panel('nineFarExpressPlatform').words.some(w=>w.value.includes('김포공항')))
  })
}

for(const [code,next,rapid] of [[915,'샛강','노량진'],[929,'종합운동장','종합운동장'],[933,'송파나루','올림픽공원']]){
  test(`Shared station ${code} retains adjacent wall names and adds an express door strip`,t=>{
    const {panel,labels}=panels(t,'K9X',1,code)
    const wall=panel('name'),header=panel('header')
    assert.equal(labels.nineLocalHeader,undefined)
    assert.ok(wall.find(next))
    assert.equal(wall.fills[0].color,code<=925?'#eeeae5':'#373735')
    assert.ok(header.words.some(w=>w.value===rapid&&w.y<51))
    assert.ok(header.words.some(w=>w.value===next&&w.y>51))
    assert.ok(panel('platform').words.some(w=>w.value.includes(rapid)))
    if(code===933){
      const exit=panel('exit')
      assert.ok(exit.find('갈아타는 곳')&&exit.find('1')&&exit.find('8'))
    }
  })
}

test('An express arrival at Gimpo retains Gaehwa on the local strip only',t=>{
  const {panel}=panels(t,'K9X',-1,902)
  const strip=panel('header')
  assert.ok(strip.find('개화').y>51)
  assert.ok(strip.find('마곡나루').y<51)
  assert.ok(panel('platform').find('내리는 곳'))
  assert.ok(panel('exit').find('4'))
  assert.ok(panel('name').find('개화').x<512)
})

test('Gimpo B3 points to Airport Market on the right',t=>{
  const {panel}=panels(t,'K9',1,902)
  assert.ok(panel('name').find('공항시장').x>512)
})

test('Gaehwa retains its outdoor station and unmodified door warnings',t=>{
  const {labels}=panels(t,'K9',1,901)
  assert.ok(labels.warning)
  assert.equal(labels.farPlatform,undefined)
})

for(const [code,rows] of [[920,'All Stop'],[938,'All Stop  一般']])test(`${code} column bands put the express on the named hand`,t=>{
  const {panel}=panels(t,'K9',1,code)
  for(const [kind,hand] of [['nineGradeLeft',-1],['nineGradeRight',1]]){
    const band=panel(kind),half=band.fills[0].w/2
    assert.equal(Math.sign(band.find('급행').x-half),hand)
    assert.equal(Math.sign(band.find('일반').x-half),-hand)
    assert.ok(band.find(rows))
    assert.equal(band.fills.at(-1).x,hand<0?0:half)
  }
})
