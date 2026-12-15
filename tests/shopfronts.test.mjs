import test from 'node:test'
import assert from 'node:assert/strict'
import * as T from 'three'
import {Batch} from '../src/scene/geometry.ts'
import {Shopfronts,shopLayout} from '../src/scene/shopfronts.ts'
import {indexStreets} from '../src/scene/street-finish.ts'

const row=[80,40,28,16,0,12,0,4]
const sites=[
  [80,40,2,-8,1,'마을식당','restaurant',2],
  [80,40,2,0,1,'약국','pharmacy',2],
  [80,40,2,8,1,'공인중개사','estate',2],
  [80,40,2,0,2,'이비인후과','clinic',2],
  [80,40,2,0,0,'미용실','beauty',2]
]
const land={ground:()=>20,onTrack:()=>false,water:()=>false}
const makeBatch=()=>{
  const materials=new Map()
  return new Batch({},{has:()=>true,material:key=>{
    if(!materials.has(key))materials.set(key,new T.MeshStandardMaterial({name:key}))
    return materials.get(key)
  }})
}

test('mapped businesses retain known levels and divide the available street frontage',()=>{
  const layout=shopLayout(row,sites,4)
  assert.equal(layout.length,5)
  for(const s of layout){
    assert.equal(s.z,48)
    assert.equal(s.x,80+s.offset)
    assert.ok(Math.abs(s.offset)+s.width/2<14)
    if(s.known)assert.equal(s.floor,sites.find(p=>p[5]===s.name)[4])
    else assert.equal(s.floor,3)
    for(const t of layout)if(s!==t&&s.floor===t.floor){
      assert.ok(Math.abs(t.x-s.x)>(t.width+s.width)/2)
    }
  }
  const corner=shopLayout(row,[[80,40,3,0,1,'제과점','bakery',1]],4)[0]
  assert.equal(corner.x,66)
  assert.equal(corner.z,40)
  assert.equal(corner.angle,Math.PI/2)
})

test('no upper overflow, invented tenants, apartments, warehouses or off-footprint signs',()=>{
  const extra=[[80,40,0,0,5,'의원','clinic',2],[80,40,0,14,1,'매장','retail',1],
    [80,40,0,0,-1,'가게','market',2],[88,40,0,0,1,'음식점','restaurant',1]]
  assert.deepEqual(shopLayout(row,extra,4),[])
  assert.deepEqual(shopLayout(row,[],4),[])
  for(const use of [1,3])assert.deepEqual(shopLayout([...row.slice(0,6),use],sites,4),[])
  const remote=sites.map(p=>[...p.slice(0,7),0])
  assert.equal(shopLayout(row,remote,4).filter(s=>!s.known).length,0)
})

test('veto road encroachment, rail clearance, water and steep ground before creating any meshes',()=>{
  for(const patch of [{onTrack:()=>true},{water:()=>true},{ground:x=>x*.4},{}]){
    const b=makeBatch(),shops=new Shopfronts()
    if(!Object.keys(patch).length)indexStreets(b.kit,[[60,49,100,49,6]])
    shops.add(b,shopLayout(row,sites.slice(0,3),4),20.68,2.83,{...land,...patch},'day')
    shops.finish(b);b.finish()
    assert.equal(b.group.children.length,0)
    shops.dispose();b.dispose()
  }
})

test('one sign atlas per tile, outward-facing blade signs, night illumination and tile disposal',t=>{
  const labels=[]
  const ctx=new Proxy({fillText:name=>labels.push(name)},{get:(target,k)=>target[k]??(()=>{})})
  const prior=globalThis.document
  globalThis.document={createElement:()=>({getContext:()=>ctx})}
  t.after(()=>{if(prior)globalThis.document=prior;else delete globalThis.document})
  let strength=0
  for(const mode of ['day','dusk','night']){
    const b=makeBatch(),shops=new Shopfronts()
    shops.add(b,shopLayout(row,sites,4),20.68,2.83,land,mode)
    shops.finish(b);b.finish()
    const signage=b.group.children.filter(m=>m.material.name==='Seoul shop signs')
    assert.equal(signage.length,1)
    assert.ok(b.group.children.length<=6)
    for(const site of sites)assert.ok(labels.includes(site[5]))
    assert.ok(labels.includes('2F')&&!labels.includes('3F'))
    const [{material,geometry}]=signage
    // Three full interiors and two upstairs signs fit in four atlas cells.
    assert.equal(material.map.image.width*material.map.image.height,4*288*116)
    assert.ok(material.emissiveIntensity>strength)
    strength=material.emissiveIntensity
    const {position,normal,uv}=geometry.attributes
    let side=0
    for(let i=0;i<position.count;i++){
      assert.ok(position.getY(i)>20&&position.getY(i)<32)
      assert.ok(uv.getX(i)>0&&uv.getY(i)>0&&uv.getX(i)<1&&uv.getY(i)<1)
      if(position.getZ(i)>48.5){
        const opposite=normal.getX(Math.floor(i/4)*4+(normal.getX(i)>0?-4:4))
        assert.equal(opposite,-normal.getX(i))
        side++
      }else assert.ok(normal.getZ(i)>.99)
    }
    assert.equal(side,sites.length*8)
    const signs=new Set()
    for(let i=0;i<uv.count;i+=4)signs.add(uv.getX(i)+','+uv.getY(i))
    // Only opposite faces of a projecting sign share the same artwork.
    assert.equal(signs.size,sites.length*2+3)
    let releases=0
    for(const asset of [material,material.map,geometry])asset.addEventListener('dispose',()=>releases++)
    shops.dispose();b.dispose()
    assert.equal(releases,3)
  }
})
