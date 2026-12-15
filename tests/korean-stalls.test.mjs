import {test} from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import {Batch} from '../src/scene/geometry.ts'
import {SeoulLand} from '../src/scene/seoul-land.ts'
import {koreanStalls} from '../src/scene/korean-stalls.ts'

const read=name=>JSON.parse(gunzipSync(readFileSync(new URL('../public/data/seoul-'+name+'.bin',import.meta.url))))
const land=new SeoulLand({},{},{},{})
land.roads=read('streets')[0]
land.yards=read('yards')
land.raster=read('dem')
const blocks=read('buildings')
const sites=[
  ['Noryangjin',-2860,5829,11],
  ['Seokgye',7720,-5485,3],
  ['Dongincheon',-30530,10007,3],
  ['Songhyeon',-30427,9907,3]
]
function draw(i,j,ground=land){
  const parts=[]
  const b=new Batch({},{has:()=>true,ownSign(){}})
  b.add=(g,key,m,color)=>parts.push({key,m:m.elements.slice(),color})
  koreanStalls(b,ground,i,j)
  return parts
}

for(const [site,x,z,count] of sites){
  test(site+' kiosks stay on the mapped frontage and off the carriageway',()=>{
    const i=Math.floor(x/250),j=Math.floor(z/250)
    const parts=draw(i,j)
    const plinths=parts.filter(p=>p.color===0x928b7f)
    assert.equal(plinths.length,count)
    assert.equal(parts.filter(p=>p.key.startsWith('시장 진열대')).length,count)
    assert.equal(parts.filter(p=>p.key.startsWith('시장 ')).length,2*count)
    assert.equal(parts.filter(p=>p.key==='lamp').length,2*count)
    const paving=parts.filter(p=>p.key.startsWith('Market paving '))
    assert.equal(paving.length,site==='Noryangjin'?2:1)
    assert.ok(parts.filter(p=>p.key==='Market counter glow').length>=count)
    if(site==='Songhyeon'){
      assert.equal(parts.filter(p=>p.key==='base'&&p.color===0xb5afa3).length,26)
      assert.ok(parts.filter(p=>p.key==='rubber'&&Math.hypot(...p.m.slice(0,3))<.17).length>200)
    }
    const nearby=blocks.filter(([a,b])=>Math.hypot(x-a,z-b)<150)
    for(const {m} of plinths){
      assert.ok(m.every(Number.isFinite))
      assert.equal(Math.floor(m[12]/250),i)
      assert.equal(Math.floor(m[14]/250),j)
      assert.ok(Math.hypot(m[12]-x,m[14]-z)<30)
      // Both the display and the first step in front must be paved.
      for(const step of [0,Math.hypot(m[8],m[10])/2+.44]){
        const angle=Math.atan2(m[2],m[0])
        assert.ok(paving.some(({m:p})=>{
          const tx=m[12]-step*Math.sin(angle)-p[12],tz=m[14]+step*Math.cos(angle)-p[14]
          return Math.abs(tx*p[0]+tz*p[2])<=(p[0]**2+p[2]**2)/2&&
            Math.abs(tx*p[4]+tz*p[6])<=(p[4]**2+p[6]**2)/2
        }))
      }
      // Check the whole oriented footprint against the packed road and
      // siding data and the nearest buildings, including neighbouring tiles.
      const edge=site==='Noryangjin'?1.1:.5 // include the walkway behind the kiosks
      for(let u=-.5;u<=.5;u+=.1)for(let v=-.5;v<=edge;v+=.1){
        const px=m[12]+u*m[0]+v*m[8],pz=m[14]+u*m[2]+v*m[10]
        assert.ok(land.plantingClear(px,pz,0))
        for(const [a,b,w,l,yaw] of nearby){
          const cs=Math.cos(yaw*.001),sn=Math.sin(yaw*.001)
          assert.ok(Math.abs((px-a)*cs+(pz-b)*sn)>=w/2||Math.abs((pz-b)*cs-(px-a)*sn)>=l/2)
        }
      }
    }
  })
}

test('unmapped tiles and blocked frontages receive no substitute stalls',()=>{
  assert.deepEqual(draw(0,0),[])
  for(const [,x,z] of sites){
    const i=Math.floor(x/250),j=Math.floor(z/250)
    assert.deepEqual(draw(i,j,{ground:()=>12,plantingClear:()=>false}),[])
    assert.deepEqual(draw(i,j,{ground:x=>x,plantingClear:()=>true}),[])
  }
})
