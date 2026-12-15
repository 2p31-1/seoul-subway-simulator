import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import {loadShopMap,shopsAt} from '../src/scene/shop-map.ts'
import {shops} from '../src/scene/storefronts.ts'

const bytes=name=>readFileSync(new URL('../public/data/seoul-'+name+'.bin',import.meta.url))
const compressed=bytes('shops')
const rows=JSON.parse(gunzipSync(compressed))
const byBlock=Map.groupBy(rows,([x,z])=>x+','+z)

test('shop data retries after a failed download and shares the relative request between routes',async t=>{
  let requests=0
  t.mock.method(globalThis,'fetch',async file=>{
    assert.equal(file,'./data/seoul-shops.bin')
    return ++requests===1?new Response(null,{status:404}):new Response(compressed)
  })
  await assert.rejects(loadShopMap())
  assert.deepEqual(shopsAt(...rows[0]),[])
  const first=loadShopMap()
  assert.equal(loadShopMap(),first)
  await first
  await loadShopMap()
  assert.equal(requests,2)
  for(const block of byBlock.values())assert.deepEqual(shopsAt(...block[0]),block)
  assert.deepEqual(shopsAt(0,0),[])
})

test('every mapped shop has a single eligible host, enough frontage and a free floor',()=>{
  const hosts=new Map()
  for(const row of JSON.parse(gunzipSync(bytes('buildings')))){
    const key=row[0]+','+row[1]
    if(!byBlock.has(key))continue
    assert.ok(!hosts.has(key))
    hosts.set(key,row)
  }
  assert.equal(hosts.size,byBlock.size)
  for(const [x,z] of shops)assert.ok(!byBlock.has(x+','+z))
  for(const [key,group] of byBlock){
    const [,,w,l,,,use,levels,,ring]=hosts.get(key)
    assert.ok(!ring&&use!==1&&use!==3)
    assert.equal(new Set(group.map(r=>r[5])).size,group.length)
    assert.equal(new Set(group.map(r=>r[7])).size,1)
    for(const [,,edge,offset,floor,name,,density] of group){
      assert.ok([0,1,2,3].includes(edge)&&[0,1,2,3].includes(floor))
      assert.ok([0,1,2].includes(density))
      assert.ok(name.trim()&&!/업소명없음|출장|\d{3,}[-.]?\d{4}/.test(name))
      assert.ok(Math.abs(offset)+4<=(edge%2?l:w)/2)
      assert.ok(!levels||floor<=levels)
      const bay=group.filter(r=>r[2]===edge&&Math.abs(r[3]-offset)<8)
      assert.ok(bay.length<=Math.min(3,levels||3))
      if(floor)assert.equal(bay.filter(r=>r[4]===floor).length,1)
    }
  }
})

test('the small external file covers regional lines, local shops and multilevel station retail',()=>{
  assert.ok(compressed.length<350*1024)
  assert.ok(byBlock.size>6000)
  for(const region of [(x,z)=>z>65000,(x,z)=>x>40000,(x,z)=>x< -20000,(x,z)=>z< -18000]){
    assert.ok(rows.filter(([x,z])=>region(x,z)).length>100)
  }
  assert.equal(new Set(rows.map(r=>r[6])).size,15)
  assert.equal(new Set(rows.map(r=>r[7])).size,3)
  const cafes=rows.filter(r=>['cafe','bakery'].includes(r[6]))
  for(const brand of ['스타벅스','이디야','메가MGC커피','컴포즈커피','투썸플레이스','빽다방','파리바게뜨','뚜레쥬르']){
    assert.ok(cafes.some(r=>r[5]===brand))
  }
  assert.ok(new Set(cafes.map(r=>r[5])).size>1000)
  assert.ok(byBlock.get('8181,2846').some(r=>r[4]===2&&r[7]===2))
  for(const [key,name] of [['7370,2453','세디치'],['6934,2300','위풍당'],['6971,2303','조조칼국수']]){
    const names=byBlock.get(key).map(r=>r[5].replace(/[^가-힣0-9]/g,''))
    assert.equal(names.filter(value=>value===name||value===name+'성수점').length,1)
  }
})
