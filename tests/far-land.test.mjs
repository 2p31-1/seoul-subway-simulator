import assert from 'node:assert/strict'
import {test} from 'node:test'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import {Scene} from 'three'
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {SeoulLand} from '../src/scene/seoul-land.ts'
import {FarLand,decodeHills} from '../src/scene/far-land.ts'
import {hanShore,riverCover,setHanWater,tidalShore} from '../src/scene/riverside.ts'
import {decodeCover} from '../src/seoul/cover.ts'
import db from '../public/data/seoul.json' with {type:'json'}

const file=name=>readFileSync(new URL('../public/data/seoul-'+name+'.bin',import.meta.url))
const bytes=name=>Uint8Array.from(gunzipSync(file(name))).buffer
const raster=JSON.parse(gunzipSync(file('dem'))),hills=decodeHills(bytes('hills'))
setHanWater(bytes('han-water'))
const cover=decodeCover(bytes('cover'))

async function load(t,code,near){
  const scene=new Scene()
  const {plan,tracks}=departure(db,code,0,1)
  const c=new Course(plan.line,1,tracks)
  const land=new SeoulLand(scene,c,null,null)
  t.mock.method(globalThis,'fetch',async path=>{
    assert.equal(path,'./data/seoul-hills.bin')
    return new Response(file('hills'))
  })
  const tiles=riverCover(c,cover)
  Object.assign(land,{raster,cover:tiles,roadSurface:{cut:(x,z,h)=>h}})
  const far=new FarLand(scene,c,land,raster,tiles,near)
  await far.load()
  return {scene,far}
}

test('the 128 m mountain grid covers every 12 km margin outside the active 64 m route DEM',()=>{
  assert.throws(()=>decodeHills(new ArrayBuffer(1)),/hills grid/)
  for(const key in raster){
    assert.ok(!hills.has(key),'duplicate '+key)
    const [x,z]=key.split(',').map(Number)
    for(let i=x-3;i<=x+3;i++)for(let j=z-3;j<=z+3;j++){
      const k=i+','+j
      assert.ok(raster[k]||hills.has(k),'missing '+k)
    }
  }
  for(const [key,values] of hills){
    const [i,j]=key.split(',').map(Number)
    const right=hills.get((i+1)+','+j),bottom=hills.get(i+','+(j+1))
    for(let n=0;n<=32;n++){
      if(right)assert.equal(values[33*n+32],right[33*n],key+' east')
      if(bottom)assert.equal(values[33*32+n],bottom[n],key+' south')
    }
    assert.ok(values.every(value=>(value>>13)<=4))
  }
})

test('far terrain shares every dry edge, remains below the Han and yields whole tiles to the detailed terrain',async t=>{
  const near=new Map([['-1,1',true],['-2,1',true],['-1,0',true],['-2,0',true]])
  const {scene,far}=await load(t,'K1',near)
  far.update(-2267,5107,'day',true)
  const heights=new Map()
  let shared=0,wet=0,triangles=0
  assert.ok(scene.children.length>25)
  assert.equal(new Set(scene.children.map(m=>m.material)).size,1)
  for(const mesh of scene.children){
    assert.ok(!near.has(mesh.name.slice('Far land '.length)))
    const p=mesh.geometry.attributes.position
    triangles+=mesh.geometry.index.count/3
    for(let i=0;i<p.count;i++){
      const x=mesh.position.x+p.getX(i),z=mesh.position.z+p.getZ(i),y=p.getY(i)
      const key=x*1000000+z
      if(heights.has(key)){
        assert.ok(Math.abs(heights.get(key)-y)<.01,'seam '+x+','+z)
        shared++
      }
      heights.set(key,y)
      assert.ok(Number.isFinite(y))
      if(hanShore(x,z)<-24){
        assert.ok(y<5.7,'submerged bed '+x+','+z)
        wet++
      }
    }
  }
  assert.ok(wet>3000&&shared>5000)
  assert.ok(triangles<155000,'unexpected cost '+triangles)
  const current=scene.children[0]
  far.update(-2267,5107,'night',true)
  assert.equal(scene.children[0],current)
  const next=scene.children.find(m=>m.name==='Far land 0,1')
  assert.ok(next)
  near.set('0,1',true)
  far.update(-1700,5107,'night',true)
  assert.equal(next.parent,null)
  const survivor=scene.children[0]
  far.update(-1700,5107,'night',false)
  assert.ok(scene.children.every(m=>!m.visible))
  far.update(-1700,5107,'day',true)
  assert.equal(scene.children[0],survivor)
  assert.ok(scene.children.every(m=>m.visible))
  far.dispose()
  assert.equal(scene.children.length,0)
})

test('Yeongjong tidal channel remains below sea level in the distant airport terrain',async t=>{
  const {scene,far}=await load(t,'Ke',new Map())
  far.update(-28900,2280,'day',true)
  const mesh=scene.children.find(m=>m.name==='Far land -9,0')
  assert.ok(mesh)
  const p=mesh.geometry.attributes.position
  let wet=0
  for(let i=0;i<p.count;i++){
    const x=mesh.position.x+p.getX(i),z=mesh.position.z+p.getZ(i)
    if(x< -35600||x> -33550||z<1440||z>3000||tidalShore(x,z)> -24)continue
    assert.ok(p.getY(i)<0,'tidal bed '+x+','+z)
    wet++
  }
  assert.ok(wet>200)
  far.dispose()
})
