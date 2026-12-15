import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import * as T from 'three'
import {shops,storefrontSite,Storefronts} from '../src/scene/storefronts.ts'
import {SeoulBlocks} from '../src/scene/seoul-facades.ts'
import {indexStreets} from '../src/scene/street-finish.ts'
import {Batch} from '../src/scene/geometry.ts'

const load=name=>JSON.parse(gunzipSync(readFileSync(new URL('../public/data/seoul-'+name+'.bin',import.meta.url))))
const lookup=new Map(shops.map(([x,z])=>[x+','+z,[]]))
for(const row of load('buildings'))lookup.get(row[0]+','+row[1])?.push(row)
const land={ground:()=>20,onTrack:()=>false,water:()=>false}
const kit=()=>{
  const materials=new Map()
  return {has:()=>true,material:key=>{
    if(!materials.has(key))materials.set(key,Object.assign(new T.MeshStandardMaterial(),{name:key}))
    return materials.get(key)
  }}
}

test('mapped convenience stores have one eligible footprint and one ground-level frontage each',()=>{
  assert.equal(lookup.size,shops.length)
  assert.equal(new Set(shops.map(s=>s[5])).size,shops.length)
  assert.equal(new Set(shops.map(s=>s[2])).size,4)
  for(const [i,[x,z,brand]] of shops.entries()){
    const rows=lookup.get(x+','+z)
    assert.equal(rows.length,1)
    const row=rows[0]
    const site=storefrontSite(row,row[5]||12)
    assert.equal(site.brand,brand)
    const nx=-Math.sin(site.angle),nz=Math.cos(site.angle)
    assert.ok(nx*(site.x-x)+nz*(site.z-z)>2.9)
    for(const [a,b] of shops.slice(0,i))assert.ok(Math.hypot(a-x,b-z)>=48)
    for(const kind of [1,3])assert.equal(storefrontSite([...row.slice(0,6),kind],12),undefined)
    assert.equal(storefrontSite(row,34),undefined)
  }
  assert.equal(storefrontSite([200,200,24,18,0,12],12),undefined)
})

test('a grade change, road, water or yard vetoes the whole shop before geometry is emitted',()=>{
  const batch=new Batch({},kit()),fronts=new Storefronts()
  const site={x:4,z:0,width:10,angle:0,brand:0}
  for(const patch of [{ground:x=>20+x*.3},{water:()=>true},{onTrack:()=>true}]){
    assert.equal(fronts.add(batch,site,24,{...land,...patch},'day'),false)
  }
  assert.equal(fronts.add(batch,site,22,land,'day'),false)
  indexStreets(batch.kit,[[-8,2,17,2,6]])
  assert.equal(fronts.add(batch,site,24,land,'day'),false)
  fronts.finish(batch)
  batch.finish()
  assert.equal(batch.group.children.length,0)
})

test('four brands share one UV mesh per tile and its projection signs read outwards on both sides',()=>{
  for(const mode of ['day','dusk','night']){
    const batch=new Batch({},kit()),fronts=new Storefronts()
    for(let brand=0;brand<4;brand++){
      assert.equal(fronts.add(batch,{x:brand*50,z:0,width:10,angle:0,brand},23.6,land,mode),true)
    }
    fronts.finish(batch);batch.finish()
    const surfaces=batch.group.children.filter(m=>m.material.name==='Convenience stores '+mode)
    assert.equal(surfaces.length,1)
    assert.ok(batch.group.children.length<=8)
    const mesh=surfaces[0],{position,normal,uv}=mesh.geometry.attributes
    const signs=[0,0,0,0]
    for(let i=0;i<position.count;i++){
      assert.ok(position.getY(i)>=20&&position.getY(i)<23.61)
      assert.ok(uv.getX(i)>0&&uv.getX(i)<1&&uv.getY(i)>0&&uv.getY(i)<1)
      if(uv.getX(i)<.89||position.getZ(i)<1.1)continue
      const x=position.getX(i),brand=Math.round(x/50)
      const origin=brand*50-5+.55
      assert.ok((x-origin)*normal.getX(i)>0)
      signs[brand]++
    }
    assert.deepEqual(signs,[8,8,8,8])
    assert.equal(batch.group.children.some(m=>m.material.name==='Shop entrance '+mode),mode!=='day')
    let drops=0
    mesh.geometry.addEventListener('dispose',()=>drops++)
    fronts.dispose();batch.dispose()
    assert.equal(drops,1)
  }
})

test('the selected Seongsu building loses generic fascia and distant tiles omit detail',()=>{
  const row=lookup.get('7951,2761')[0]
  for(const near of [true,false]){
    const batch=new SeoulBlocks({stations:[],line:{code:'K2'},track:{}},kit())
    batch.building(row,20,'day',near?land:undefined)
    batch.finish()
    const panels=batch.group.children.filter(m=>m.material.name==='Convenience stores day')
    assert.equal(panels.length,Number(near))
    const wall=batch.group.children.find(m=>m.geometry.attributes.sheet)
    assert.ok(!wall.geometry.attributes.sheet.array.includes(7))
    batch.dispose()
  }
})
