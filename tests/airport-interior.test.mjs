import {test} from 'node:test'
import assert from 'node:assert/strict'
import * as T from 'three'
import {airportBench,airportInterior} from '../src/train/airport-interior.ts'
import {CoachMesh,monitor} from '../src/train/geometry.ts'
import {getTrainSpec} from '../src/train/fleet.ts'
import {passenger} from '../src/train/lcd.ts'
import {Passengers} from '../src/scene/passengers.ts'

const spec=getTrainSpec('Ke')
const calls=[
  {name:'서울역',en:'Seoul Station',code:'A01',transfers:['K1','K4']},
  {name:'공덕',en:'Gongdeok',code:'A02',transfers:['K5','K6']},
  {name:'홍대입구',en:'Hongik Univ.',code:'A03',transfers:['K2']},
  {name:'김포공항',en:'Gimpo Int’l Airport',code:'A05',transfers:['K5','K9']},
  {name:'검암',en:'Geomam',code:'A07',transfers:['Kb']},
  {name:'영종',en:'Yeongjong',code:'A072'},
  {name:'인천공항2터미널',en:'Incheon Airport Terminal 2',code:'A11'}
]
function render(page,{code='Ke',stops=calls,arriving=false,side=1,open=0}={}){
  const words=[],green=[]
  const p=new Proxy({fillText(word,x,y){words.push({word,x,y})},
    fillRect(x,y){if(this.fillStyle==='#16ff85')green.push(x)},
    createLinearGradient:()=>({addColorStop(){}})},
    {get:(target,key)=>target[key]??(()=>{})})
  passenger(p,code,stops,undefined,'공덕',stops.at(-1).name,side,arriving,arriving,page,
    stops.findIndex(s=>s.name==='공덕'),undefined,0,'2423',open)
  return {words:words.map(t=>t.word),position:word=>words.find(t=>t.word===word)?.x,green}
}

test('AREX LCD preserves airport-left orientation on both trips, clips to the service and switches languages',()=>{
  for(const stops of [calls,calls.toReversed()]){
    const map=render(0,{stops})
    assert.ok(map.words.includes('2423'))
    assert.ok(map.words.includes(stops.at(-1).name+'행'))
    assert.ok(map.position('홍대입구')<map.position('공덕'))
    assert.ok(map.words.includes('5호선'))
    assert.ok(map.words.includes('✈'))
  }
  assert.ok(render(1).words.includes('Gongdeok'))
  assert.ok(render(2).words.includes('孔徳'))
  assert.ok(render(3).words.includes('孔德'))
  assert.ok(!render(4).words.includes('영종'))
  const short=render(0,{stops:calls.slice(0,5)})
  assert.ok(short.words.includes('검암행')&&!short.words.includes('영종'))
  assert.ok(!render(0,{code:'KeX'}).words.includes('A’REX'))
})

test('Arrival text follows the platform. The two lamp swatches follow the actual door states',()=>{
  assert.ok(render(0,{arriving:true,side:-1}).words.includes('내리실 문은 왼쪽입니다'))
  assert.ok(render(1,{arriving:true}).words.includes('Doors open on the right'))
  assert.deepEqual(render(0,{arriving:true}).green,[])
  assert.deepEqual(render(0,{open:-1}).green,[0])
  assert.deepEqual(render(0,{open:1}).green,[1220])
})

test('AREX has eight door LCD panels, clear gangways, 480 mm seat pans and a lighter distant interior',()=>{
  const space={cabBack:-9.734,back:9.784,ceiling:3.415,half:1.56}
  for(const detailed of [true,false]){
    const m=new CoachMesh(detailed)
    const pads=[],panels=[]
    const pad=m.upholsteredPad.bind(m),card=m.card.bind(m)
    m.upholsteredPad=(...args)=>{pads.push(args.slice(-2));pad(...args)}
    m.card=(finish,uv,...points)=>{
      if(finish===monitor&&uv[3]>.3)panels.push(points[0])
      card(finish,uv,...points)
    }
    airportInterior(m,spec,space,false)
    const material=new T.MeshBasicMaterial()
    const group=m.build({body:material,glass:material,atlas:material,screen:material},'AREX')
    assert.equal(panels.length,detailed?8:0)
    assert.equal(pads.length,detailed?2*2*(3*6+3):0)
    assert.ok(pads.every(([a,b])=>Math.abs(b-a-.48)<1e-6))
    for(const {geometry:g} of group.children){
      assert.ok(g.index.count/3<(detailed?50000:2000))
      const p=g.getAttribute('position')
      for(let i=0;i<p.count;i++){
        if(Math.abs(p.getZ(i))>9.6&&Math.abs(p.getX(i))<.48)
          assert.ok(p.getY(i)<spec.floor+.06||p.getY(i)>spec.floor+1.95)
      }
      g.dispose()
    }
    material.dispose()
  }
})

test('AREX passengers sit at the centres of the six individual cushions',()=>{
  const scene=new T.Scene(),car=new T.Group()
  scene.add(car)
  const people=new Passengers(scene)
  const st={i:1,index:1,d:0,edge:1.7,half:99,stop:calls[1]}
  const sim={current:st,phase:'closed',doors:0,position:0,plan:{service:{}},serviceTime:8*3600,
    course:{line:{train:spec},halfTrain:10,nearest:()=>st,doorSide:()=>1,place:(d,x,y)=>({x,y,z:-d,yaw:0})}}
  const mids=spec.doors.slice(1).map((z,i)=>(z+spec.doors[i])/2)
  const expected=mids.flatMap(mid=>Array.from({length:6},(_,i)=>mid+(i-2.5)*airportBench.pitch))
  people.update({...spec,cars:[car]},sim,0,new T.Vector3(0,2.5,1),true)
  const riders=car.children.filter(m=>m.name==='객실 승객')
  assert.ok(riders.length>0)
  for(const m of riders)for(let i=0;i<m.count;i++){
    const p=new T.Matrix4()
    m.getMatrixAt(i,p)
    assert.ok(expected.some(z=>Math.abs(z-p.elements[14])<1e-5))
  }
  people.dispose()
})
