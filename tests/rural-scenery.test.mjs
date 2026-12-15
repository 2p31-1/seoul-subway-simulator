import {test} from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import {Vector3} from 'three'
import {farmLots,jeongokLots,soilShade} from '../src/scene/farmland.ts'
import {SeoulBlocks,tree} from '../src/scene/seoul-facades.ts'
import {coverAt,decodeCover} from '../src/seoul/cover.ts'

test('both intersecting crowns share the actual root in every tree atlas cell',()=>{
  let draws=0
  for(const [i,root] of [.263,.743,.315,.757].entries()){
    const b={kit:{has:()=>false},add(shape,material,matrix){
      draws++
      assert.equal(material,'Seoul foliage')
      for(const k of [1,10]){
        const p=new Vector3().fromBufferAttribute(shape.attributes.position,k).applyMatrix4(matrix)
        assert.equal(p.x,418)
        assert.equal(p.z,-22)
        assert.ok(p.y<12&&p.y>11)
        assert.ok(Math.abs(shape.attributes.uv.getX(k)-root)<1e-5)
      }
    }}
    tree(b,418,12,-22,9,()=>(i+.5)/4)
  }
  assert.equal(draws,4)
})

test('grove contact shadows follow both slopes near a terrain tile seam',()=>{
  const ground=(x,z)=>40+x*.02-z*.09
  let count=0
  const b={kit:{has:()=>true},add(shape,material,matrix){
    count++
    assert.equal(material,'Grove shade')
    for(let i=0;i<4;i++){
      const p=new Vector3().fromBufferAttribute(shape.attributes.position,i).applyMatrix4(matrix)
      assert.ok(Math.abs(p.y-ground(p.x,p.z)-.035)<1e-8)
    }
  }}
  soilShade(b,{ground},4095,ground(4095,-1),-1,11)
  assert.equal(count,1)
})

test('hoop houses have one streaming owner and avoid steep or occupied plots',()=>{
  const tiles={'0,0':new Uint8Array(65536).fill(3)}
  const lots=(h,clear)=>farmLots(tiles,3,4,h,clear)
  const rows=lots(()=>12,()=>true)
  assert.ok(rows.length>0)
  assert.deepEqual(rows,lots(()=>12,()=>true))
  for(const row of rows){
    assert.ok(row.x>=750&&row.x<1000&&row.z>=1000&&row.z<1250)
    assert.equal(row.pitch,0)
  }
  assert.deepEqual(lots(()=>12,()=>false),[])
  assert.deepEqual(lots((x,z)=>z,()=>true),[])
  tiles['0,0'].fill(1)
  assert.deepEqual(lots(()=>12,()=>true),[])
})

test('Jeongok infill stays out of cropland, other lots, existing warehouse and road corridors',()=>{
  const bin=gunzipSync(readFileSync(new URL('../public/data/seoul-cover.bin',import.meta.url)))
  const cover=decodeCover(bin.buffer.slice(bin.byteOffset,bin.byteOffset+bin.byteLength))
  const lots=jeongokLots(cover,{})
  assert.ok(lots.length>40)
  for(const [i,[x,z,w,d]] of lots.entries()){
    assert.equal(coverAt(cover,x,z),0)
    assert.ok(Math.hypot(x-7648,z+51480)>=65)
    for(const [a,b,u,v] of lots.slice(0,i))
      assert.ok(Math.hypot(x-a,z-b)>(Math.hypot(w,d)+Math.hypot(u,v))/2)
  }
  const [x,z]=lots[0]
  const key=Math.floor(x/250)+','+Math.floor(z/250)
  const blocked=jeongokLots(cover,{[key]:[[x-15,z,x+15,z,8]]})
  assert.equal(blocked.some(([a,b])=>a===x&&b===z),false)
})

test('Gyeonggang station halls do not get a second generic box',()=>{
  const kit={has(){assert.fail('station should be excluded before material lookup')}}
  const b=new SeoulBlocks({line:{code:'Kh'},stations:[]},kit,'Kh halls')
  for(const [x,z] of [[19917,17469],[24328,18555],[32552,23914],[37770,27806],
    [41055,33456],[45287,33973],[52394,30202],[57521,31471]])
    b.building([x,z,50,30,0,6],0,'day')
  assert.equal(b.group.children.length,0)
})
