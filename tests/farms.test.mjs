import {test} from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import {Vector3} from 'three'
import {coverAt,decodeCover} from '../src/seoul/cover.ts'
import {fieldCos as c,fieldSin as s,cropIndex,embankments,landMask} from '../src/scene/fields.ts'
import {daegokLots,farmLots,jeongokLots,plantBeds} from '../src/scene/farmland.ts'

const cropland={'0,-1':new Uint8Array(65536).fill(3)}

test('snow retention samples the same shoreline on either side of a distant tile seam',()=>{
  const cover={'31,-23':new Uint8Array(65536).fill(3),'32,-23':new Uint8Array(65536).fill(1)}
  const west=landMask(cover,31,-23),east=landMask(cover,32,-23)
  // 131072 m east of origin. Both filters span a cropland cell and a
  // water cell at the seam, including the one-cell padding of each tile.
  for(const [mask,x] of [[west,256],[east,0]]){
    const offset=4*(128*mask.image.width+x)
    assert.deepEqual([...mask.image.data.slice(offset,offset+8)],[0,0,255,0,255,0,0,0])
    mask.dispose()
  }
})

test('embankments stay clear of both wheel tracks, including at negative parcel indices',()=>{
  let count=0
  for(let i=3;i<=4;i++)for(let j=-6;j<=-4;j++){
    embankments(cropland,i,j,()=>12,(x,y,z)=>{
      count++
      const d=x*s+z*c
      assert.ok(Math.abs(d-276*Math.round(d/276))>=4)
      assert.equal(y,12)
    })
  }
  assert.ok(count>100)
})

test('no earth bund bridges a sharp fold in the rendered terrain',()=>{
  const sample=[]
  embankments(cropland,3,-5,()=>12,(x,y,z)=>sample.push([x,z]))
  const [x0,z0]=sample[0]
  embankments(cropland,3,-5,(x,z)=>Math.hypot(x-x0,z-z0)<1?11:12,(x,y,z)=>{
    assert.ok(Math.hypot(x-x0,z-z0)>1)
  })
})

test('vegetable ridges meet the terrain and share the shader row phase across tile boundaries',()=>{
  const ground=(x,z)=>22+.026*x+.019*z
  const seen=new Set()
  const batch={add(geometry,key,matrix){
    const {x,z}=new Vector3().setFromMatrixPosition(matrix)
    const v=Math.floor((x*s+z*c)/92),u=Math.floor((x*c-z*s+13*v)/39)
    assert.ok(cropIndex(u,v)<7)
    const id=Math.round(x)+','+Math.round(z)
    assert.ok(!seen.has(id))
    seen.add(id)
    const vertices=geometry.attributes.position
    for(let k=0;k<vertices.count;k++){
      const p=new Vector3().fromBufferAttribute(vertices,k).applyMatrix4(matrix)
      const height=p.y-ground(p.x,p.z)
      if(Math.abs(vertices.getZ(k))===6)assert.ok(height<-.1,'exposed row ends must return to soil')
      if(vertices.getY(k)<0)assert.ok(height<0)
      else {
        assert.ok(height>.14&&height<.26)
        const phase=(c*p.x-s*p.z+13*v)/1.5
        assert.ok(Math.abs(phase-Math.floor(phase)-.5)<1e-7)
      }
    }
  }}
  for(let i=3;i<=4;i++)for(let j=-6;j<=-4;j++){
    plantBeds(batch,cropland,i,j,ground,()=>true)
    for(const {x,z} of farmLots(cropland,i,j,ground,()=>true)){
      const v=Math.floor((x*s+z*c)/92),u=Math.floor((x*c-z*s+13*v)/39)
      assert.ok(cropIndex(u,v)>=7)
    }
  }
  assert.ok(seen.size>24)
  const blocked={add(){assert.fail('occupied or steep land')}}
  plantBeds(blocked,cropland,3,-5,ground,()=>false)
  plantBeds(blocked,cropland,3,-5,(x,z)=>z,()=>true)
})

test('compact Jeongok infill keeps every corner off fields, woods and water',()=>{
  const bin=gunzipSync(readFileSync(new URL('../public/data/seoul-cover.bin',import.meta.url)))
  const cover=decodeCover(bin.buffer.slice(bin.byteOffset,bin.byteOffset+bin.byteLength))
  const lots=jeongokLots(cover,{})
  assert.ok(lots.filter(([x,z,w,l,yaw,h])=>x<8100&&h<=5).length>65)
  for(const [x,z,w,l,yaw] of lots){
    const cos=Math.cos(yaw*.001),sin=Math.sin(yaw*.001)
    for(const a of [-w/2,w/2])for(const b of [-l/2,l/2])
      assert.equal(coverAt(cover,x+a*cos-b*sin,z+a*sin+b*cos),0)
  }
})

test('vinyl houses fill the fields north of the bank past Daegok and keep off the woods and each other',()=>{
  const open={'-4,-2':new Uint8Array(65536).fill(3)},lots=[],flat=()=>7
  for(let i=-60;i<=-53;i++)for(let j=-33;j<=-27;j++)lots.push(...daegokLots(open,i,j,flat,()=>true))
  assert.ok(lots.length>25&&lots.length<60,String(lots.length))
  for(const [n,a] of lots.entries())for(const e of lots.slice(n+1)){
    const x=e.x-a.x,z=e.z-a.z
    assert.ok(Math.abs(x*c-z*s)>27||Math.abs(x*s+z*c)>58)
  }
  const wood={'-4,-2':new Uint8Array(65536).fill(2)}
  for(let i=-60;i<=-53;i++)for(let j=-33;j<=-27;j++)assert.equal(daegokLots(wood,i,j,flat,()=>true).length,0)
  assert.equal(daegokLots(open,-57,-30,(x,z)=>7+x*.2,()=>true).length,0)
})
