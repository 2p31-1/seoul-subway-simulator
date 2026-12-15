import assert from 'node:assert/strict'
import {test} from 'node:test'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import * as T from 'three'
import {roadFeatures,hump,loadRoadFeatures} from '../src/scene/road-features.ts'
import {fixtures,RoadCrossings,secondsLeft} from '../src/scene/road-crossing.ts'
import {cycle,walkStart,walkEnd} from '../src/scene/road-flow.ts'

const bytes=readFileSync(new URL('../public/data/seoul-road-features.bin',import.meta.url))

test('Road overlays use directed street edges and retain their OSM node provenance',async t=>{
  const rows=JSON.parse(gunzipSync(bytes))
  const ids=new Set()
  for(const [edge,kind,d,id] of rows){
    assert.ok(Number.isSafeInteger(id)&&id>0)
    assert.ok(d>=0&&d<=Math.hypot(edge[0]-edge[2],edge[1]-edge[3])+.51)
    if(['junction','signal','uncontrolled'].includes(kind))continue
    assert.ok(!ids.has(id),'duplicate surface feature '+id)
    ids.add(id)
  }
  t.mock.method(globalThis,'fetch',async url=>{
    assert.equal(url,'./data/seoul-road-features.bin')
    return new Response(bytes)
  })
  await Promise.all([loadRoadFeatures(),loadRoadFeatures()])
  assert.equal(fetch.mock.callCount(),1)
  const shapes=[]
  const batch={add:(shape,key,matrix)=>shapes.push({shape,key,matrix:matrix.clone()})}
  const at=row=>roadFeatures(batch,row,4,4.5)
  assert.equal(at([6983,-2517,6960,-2508,20,0,6,0,0]),'signal') // Mangu-ro
  assert.equal(at([-30615.7,10109.7,-30625.9,10096.7,10,0,3,0,0]),'uncontrolled')
  assert.equal(at([-8351.6,6702.5,-8336.6,6688.6,14,0,4,0,0]),'junction')
  assert.equal(at([6960,-2508,6983,-2517,20,0,6,0,0]),undefined)
  const ganeung=[5839,-20195,5830,-20229,5,0,1,1,0]
  at(ganeung)
  assert.equal(shapes.length,2)
  const p=new T.Vector3().setFromMatrixPosition(shapes[0].matrix)
  assert.ok(Math.hypot(p.x-5830.095,p.z+20228.641)<.01)
  assert.ok(p.y>4.49&&p.y<4.52)
  at([...ganeung.slice(0,5),1,1,1,0])
  assert.equal(shapes.length,2,'flyover must not inherit surface bumps')
  shapes.length=0
  at([7509,-3284,7496,-3262,5,0,1,1,0])
  assert.ok(shapes.length>=4&&shapes.every(s=>s.key==='Street markings'))
  shapes.length=0
  assert.equal(at([16418,-4737,16449,-4756,7,0,1,1,0]),'signal')
  assert.ok(shapes.some(s=>s.key==='base')&&shapes.some(s=>s.key==='Street markings'))
})

test('The two stripe meshes tile the entire 3.6 m round-top hump without projecting beyond the kerbs',()=>{
  const width=5.2
  const parts=hump(width)
  assert.equal(hump(width),parts)
  let area=0,peak=0
  for(const mesh of parts){
    const p=mesh.attributes.position
    for(let i=0;i<p.count;i+=3){
      const [a,b,c]=[i,i+1,i+2].map(j=>new T.Vector3().fromBufferAttribute(p,j))
      for(const v of [a,b,c]){
        assert.ok(Math.abs(v.x)<=width*.5+.00001&&Math.abs(v.z)<=1.80001)
        assert.ok(v.y>=0&&v.y<=.10001)
        peak=Math.max(peak,v.y)
      }
      area+=b.sub(a).cross(c.sub(a)).y*.5
    }
  }
  assert.ok(Math.abs(area-width*3.6)<.0001&&Math.abs(peak-.1)<.00001)
})

test('Only a marked pedestrian site gets walkers, with a countdown on wide signalled roads',()=>{
  const scene=new T.Scene(),signals=new RoadCrossings(scene)
  const site={x:0,y:0,z:0,dx:0,dz:1,grade:.05,axis:0,forward:3,back:3,width:20,visible:{visible:true}}
  const layers=name=>scene.getObjectByName(name)
  const vehicles=layers('Road signals'),leds=layers('Pedestrian signals'),walkers=layers('Crosswalk pedestrians')
  fixtures({block(){assert.fail('uncontrolled crossing with a mast')}},{...site,control:'uncontrolled'})
  const at=(control,t)=>{
    signals.index([[{crossing:{...site,control}}]])
    signals.update(0,0,t)
  }
  at('junction',walkStart+5)
  assert.equal(vehicles.count,2)
  assert.equal(leds.count+walkers.count,0)
  at('signal',walkStart+5)
  assert.ok(walkers.count>0&&leds.count>12)
  const col=new T.Color()
  leds.getColorAt(0,col)
  assert.ok(col.g>col.r)
  at('signal',walkEnd)
  leds.getColorAt(0,col)
  assert.ok(col.r>col.g)
  assert.equal(secondsLeft(walkStart-1),1)
  assert.equal(secondsLeft(walkStart),walkEnd-walkStart)
  assert.equal(secondsLeft(walkEnd),cycle-walkEnd+walkStart)
  assert.equal(secondsLeft(cycle),walkStart)
  signals.dispose()
  assert.equal(scene.children.length,0)
})
