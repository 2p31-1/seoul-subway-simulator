import {test} from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import * as T from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {coverAt,decodeCover} from '../src/seoul/cover.ts'
import {SeoulLand} from '../src/scene/seoul-land.ts'
import {Rivers} from '../src/scene/rivers.ts'
import {hanShore,hanWater,riverCover,riverSurface,setHanWater,shoreCover,streamLevel,tidalGrove,tidalShore} from '../src/scene/riverside.ts'

const bytes=gunzipSync(readFileSync(new URL('../public/data/seoul-han-water.bin',import.meta.url)))
setHanWater(bytes.buffer.slice(bytes.byteOffset,bytes.byteOffset+bytes.byteLength))
const course=(code,dir=1)=>{
  const {plan,tracks}=departure(db,code,dir===1?0:db[code].stops.length-1,dir)
  return new Course(plan.line,dir,tracks)
}
function surface(mesh,x,z){
  const ray=new T.Raycaster(new T.Vector3(x,100,z),new T.Vector3(0,-1,0))
  mesh.updateMatrixWorld()
  return ray.intersectObject(mesh)[0]?.point.y
}

// Provide a high datum and a clear road envelope. Sample the actual
// interpolated 32 m terrain triangles including the coastal transition.
function terrain(c){
  const land=new SeoulLand(null,c,null,null)
  land.roadBase=()=>42
  land.roadSurface={cut:(x,z,h)=>h}
  return land
}

test('the Han follows the lower reach past parallel lines, with holes for the islands',async()=>{
  const c=course('Kc'),scene=new T.Scene(),river=new Rivers(c,{},scene)
  await river.load()
  const han=scene.getObjectByName('Han River'),land=terrain(c)
  // Pier approaches from Magok to Jamsil.
  for(const [x,z] of [[-11845,-1006],[-7362,1266],[-3855,4120],[3402,4364],
    [3519,3010],[5583,3129],[7823,4128],[9441,5248]]){
    assert.ok(hanWater(x,z)&&hanShore(x,z)<0)
    assert.equal(riverSurface(x,z),5.7)
    assert.ok(Math.abs(surface(han,x,z)-5.7)<.001)
    assert.ok(land.ground(x,z)<5.7)
  }
  // Seonyudo, both halves of Bamseom, and Nodeulseom.
  for(const [x,z] of [[-6867,2507],[-4625,2895],[-4142,3117],[-1718,5376]]){
    assert.ok(!hanWater(x,z)&&hanShore(x,z)>0)
    assert.equal(riverSurface(x,z),-Infinity)
    assert.equal(surface(han,x,z),undefined)
    assert.ok(land.ground(x,z)>5.7)
  }
  assert.ok(scene.children.some(o=>o.position.y===28),'preserve the upper pools')
  river.dispose()
  assert.equal(scene.children.length,0)
})

test('Cheongdam and Jangam share the same ground and water on both approaches',async()=>{
  for(const dir of [1,-1]){
    const c=course('K7',dir),land=terrain(c)
    const scene=new T.Scene(),river=new Rivers(c,{},scene)
    await river.load()
    const han=scene.getObjectByName('Han River'),stream=scene.getObjectByName('Jungnangcheon')
    assert.equal(scene.children.filter(o=>o.isMesh).length,2,'duplicate crossing plane')
    // The old DEM split the reflective surface from the blue satellite ground.
    for(let x=7624;x<=7752;x+=8){
      const z=4954+(x-7651)*.75
      assert.ok(land.ground(x,z-18)<surface(han,x,z-18))
      assert.ok(land.ground(x,z+18)>5.7)
    }
    const station=c.stations.find(s=>s.stop.name==='자양')
    for(let d=112;d<=232;d+=8){
      const p=c.frame(station.d+d*dir)
      assert.ok(land.ground(p.x,p.z)>5.7,'Ttukseom park')
    }
    // OSM relation 16259781, upstream and downstream of the viaduct.
    for(const [x,z] of [[6229,-14848],[6242,-14440],[6254,-14312],[6274,-14208],[6295,-14056],[6370,-13800]]){
      const y=surface(stream,x,z)
      assert.ok(y>26&&y<33&&land.ground(x,z)<y)
      assert.ok(Math.abs(riverSurface(x,z)-y)<.001)
      assert.equal(surface(stream,x+80,z),undefined)
    }
    river.dispose()
  }
})

test('Jungnangcheon falls steadily to the Han and stays below the rails and banks that cross it',async()=>{
  for(let z=-16300;z<2400;z+=20)assert.ok(streamLevel(z+20)<=streamLevel(z)&&streamLevel(z)>=5.7)
  const crossings=[['K1',7786,-5368],['Kc',8103,-3059],['KfG',7790,-5370],['KfG',8229,-3736],['K4',6749,-9822]]
  for(const [code,x,z] of crossings){
    const c=course(code),land=terrain(c),scene=new T.Scene(),river=new Rivers(c,{},scene)
    await river.load()
    const stream=scene.getObjectByName('Jungnangcheon'),han=scene.getObjectByName('Han River')
    const y=surface(stream,x,z)
    assert.ok(Math.abs(y-streamLevel(z))<.6,code+' level')
    assert.equal(riverSurface(x,z),streamLevel(z))
    assert.ok(land.ground(x,z)<y,code+' bed')
    let d=0,best=Infinity
    for(let at=0;at<c.length;at+=8){
      const p=c.frame(at),r=Math.hypot(p.x-x,p.z-z)
      if(r<best){best=r;d=at}
    }
    assert.ok(c.frame(d).y>y+6,code+' clearance')
    // One sheet covers each point across the confluence, at one height.
    for(let u=6560;u<6900;u+=20)for(let v=1300;v<1900;v+=20){
      const hits=[surface(han,u,v),surface(stream,u,v)].filter(h=>h!==undefined)
      assert.ok(hits.length<=1,'overlap '+u+','+v)
      // The 32 m terrain mesh may still rise through the sheet by the shore.
      const open=[-48,0,48].every(o=>[-48,0,48].every(p=>riverSurface(u+p,v+o)>0))
      if(hits.length&&open&&u<6800)assert.ok(Math.abs(hits[0]-5.7)<.01&&land.ground(u,v)<hits[0],'seam '+u+','+v+' '+hits[0]+' '+land.ground(u,v))
    }
    river.dispose()
  }
})

test('the real water mesh has a dry shader background and a separate planting mask',()=>{
  const tiles={'1,-4':new Uint8Array(65536).fill(4),'1,1':new Uint8Array(65536).fill(2)}
  const c=course('K7'),wet=riverCover(c,tiles)
  for(const [x,z] of [[6254,-14312],[7670,4950]]){
    assert.notEqual(coverAt(tiles,x,z),1)
    assert.equal(coverAt(wet,x,z),1)
    assert.equal(coverAt(shoreCover(wet),x,z),0)
  }
  assert.equal(coverAt(wet,7550,5200),2)
  assert.equal(riverCover(c,tiles),wet)
})

test('park paths and Nodeulseom slopes retain adjacent trees, grass, water and fields',()=>{
  const bytes=gunzipSync(readFileSync(new URL('../public/data/seoul-cover.bin',import.meta.url)))
  const source=decodeCover(bytes.buffer.slice(bytes.byteOffset,bytes.byteOffset+bytes.byteLength))
  const cover=riverCover(course('K7'),source),shader=shoreCover(cover)
  for(const [x,z,raw,expected] of [
    [7176,3720,3,0],[7160,3720,2,2],[7176,3736,4,4],[8360,4056,3,3], // Ttukseom
    [4120,2456,3,0],[3848,3896,3,3],[3048,3816,2,2], // Oksu
    [-1976,5208,1,0],[-1896,5224,1,0],[-1752,5272,1,0] // Nodeulseom
  ]){
    assert.equal(coverAt(source,x,z),raw)
    assert.equal(coverAt(cover,x,z),expected)
    assert.equal(coverAt(shader,x,z),expected)
  }
  assert.equal(coverAt(cover,7823,4128),1)
  assert.equal(coverAt(cover,4392,2376),1)
  assert.equal(coverAt(cover,-1976,5192),1)
})

test('Yeongjong sea follows the coast and preserves both islands under and beside the viaduct',async()=>{
  for(const dir of [1,-1]){
    const c=course('Ke',dir),land=terrain(c)
    const scene=new T.Scene(),river=new Rivers(c,{},scene)
    await river.load()
    const sea=scene.children.find(o=>o.isMesh&&o.position.y===0)
    // Transects on the channel spanning the approaches. Keep a cell
    // between probes and the coastline to allow 32 m interpolation.
    for(const [x,z] of [[-33780,1860],[-34094,1980],[-34687,2220],[-34900,2307],
      [-35058,2371],[-35206,2431],[-35354,2491],[-35428,2521]]){
      for(const offset of [-16,0,16]){
        assert.ok(tidalShore(x,z+offset)<-32)
        assert.ok(Math.abs(surface(sea,x,z+offset))<.001)
        assert.equal(riverSurface(x,z+offset),0)
        assert.ok(land.ground(x,z+offset)<0)
        assert.ok(!tidalGrove(x,z+offset,6))
      }
    }
    for(const [x,z] of [[-34455,2096],[-35356,2145]]){
      assert.ok(tidalGrove(x,z,6))
      assert.ok(land.ground(x,z)>0)
      assert.equal(riverSurface(x,z),-Infinity)
    }
    for(const [x,z] of [[-33600,1950],[-35576,2582]]){
      assert.ok(tidalShore(x,z)>0&&land.ground(x,z)>0)
      assert.ok(!tidalGrove(x,z,6))
    }
    river.dispose()
  }
})

test('only the mapped islands accept a low-altitude grove, with water and rail clearance',()=>{
  const c=course('Ke'),land=new SeoulLand(null,c,null,{floor:()=>-Infinity})
  land.ground=()=>2
  // Simulate intertidal water pixels inside the dry island and a missed
  // water pixel beneath the road. The source tile must stay unchanged.
  const tile=new Uint8Array(65536).fill(1)
  const water=Math.floor((-34900+9*4096)/16)+Math.floor(2307/16)*256
  tile[water]=0
  land.cover=riverCover(c,{'-9,0':tile})
  assert.equal(tile[water],0)
  assert.equal(coverAt(land.cover,-34900,2307),1)
  assert.equal(land.root(-34900,2307,8),undefined)
  assert.equal(land.root(-35576,2582,8),undefined)
  for(const [x,z] of [[-34455,2096],[-35356,2145]]){
    assert.equal(coverAt(shoreCover(land.cover),x,z),0)
    assert.equal(land.root(x,z,8),2)
  }
  land.envelope.floor=()=>1
  assert.equal(land.root(-34455,2096,8),undefined)
})
