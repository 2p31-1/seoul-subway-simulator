import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {test} from 'node:test'
import {gunzipSync} from 'node:zlib'
import {loadSeoulBuildings} from '../src/scene/infill.ts'
import {coverAt,decodeCover} from '../src/seoul/cover.ts'

const bytes=name=>readFileSync(new URL('../public/data/seoul-'+name+'.bin',import.meta.url))
const decode=name=>JSON.parse(gunzipSync(bytes(name)))
const extra=decode('infill')

test('the Seoul tile loader appends the audited footprints exactly once',async t=>{
  t.mock.method(globalThis,'fetch',async file=>{
    assert.ok(['./data/seoul-buildings.bin','./data/seoul-infill.bin'].includes(file))
    return new Response(bytes(file.endsWith('infill.bin')?'infill':'buildings'))
  })
  const all=await loadSeoulBuildings('./data/seoul-buildings.bin')
  assert.ok(extra.length>0)
  const before=all.length-extra.length
  assert.ok(before>0)
  for(const [i,row] of extra.entries())assert.deepEqual(all[before+i],row)
  const sites=new Set(extra.map(([x,z])=>x+','+z))
  assert.equal(sites.size,extra.length)
  for(let i=0;i<before;i++){
    const [x,z]=all[i]
    assert.ok(!sites.has(x+','+z),'duplicate at '+x+','+z)
  }
})

test('mapped and estimated footprints stay off fields, water and woodland',()=>{
  const tiles=decodeCover(Uint8Array.from(gunzipSync(bytes('cover'))).buffer)
  for(const row of extra){
    const [x,z,w,l,yaw,height,use,levels]=row
    assert.equal(row.length,8)
    assert.ok(row.every(Number.isInteger))
    assert.ok(w>=4&&l>=4&&Math.max(w,l)<=190&&Math.abs(yaw)<=3142)
    assert.ok(height>=0&&height<=400&&use>=0&&use<=3&&levels>=0&&levels<=100)
    const c=Math.cos(yaw*.001),s=Math.sin(yaw*.001)
    for(const [a,b] of [[0,0],[1,1],[1,-1],[-1,1],[-1,-1]]){
      const u=x+(c*a*w-s*b*l)*.5,v=z+(s*a*w+c*b*l)*.5
      assert.ok(tiles[Math.floor(u/4096)+','+Math.floor(v/4096)])
      assert.equal(coverAt(tiles,u,v),0,'land cover at '+u+','+v)
    }
  }
})

test('rounded additions do not overlap, including estimates from different sources',()=>{
  const tiles=new Map()
  const span=(b,[x,z])=>Math.abs(b.axis[0]*x+b.axis[1]*z)*b.w+
                        Math.abs(b.axis[0]*z-b.axis[1]*x)*b.l
  for(const [x,z,w,l,yaw] of extra){
    const c=Math.cos(yaw*.001),s=Math.sin(yaw*.001)
    const block={x,z,w,l,axis:[c,s],normal:[-s,c]}
    const radius=Math.hypot(w,l)/2
    for(let i=Math.floor((x-radius)/64);i<=Math.floor((x+radius)/64);i++){
      for(let j=Math.floor((z-radius)/64);j<=Math.floor((z+radius)/64);j++){
        const key=i+','+j
        if(!tiles.has(key))tiles.set(key,[])
        const others=tiles.get(key)
        for(const b of others){
          const separates=axis=>2*Math.abs((b.x-x)*axis[0]+(b.z-z)*axis[1])>span(block,axis)+span(b,axis)
          assert.ok([block.axis,block.normal,b.axis,b.normal].some(separates),'overlap at '+x+','+z)
        }
        others.push(block)
      }
    }
  }
})

test('roads and rail yards clear the additional blocks, including their corners',()=>{
  const [roads]=decode('streets'),yards=decode('yards')
  for(const [x,z,w,l,yaw] of extra){
    const c=Math.cos(yaw*.001),s=Math.sin(yaw*.001)
    const radius=Math.hypot(w,l)*.5
    // Roads and rails are indexed at segment midpoints in 250 m tiles.
    for(let i=Math.floor((x-radius-50)/250);i<=Math.floor((x+radius+50)/250);i++){
      for(let j=Math.floor((z-radius-50)/250);j<=Math.floor((z+radius+50)/250);j++){
        const key=i+','+j
        for(const data of [roads,yards]){
          for(const [a,b,u,v,width] of data[key]??[]){
            const clearance=data===roads?width*.5+1:5
            if(Math.abs((a+u)*.5-x)>radius+50||Math.abs((b+v)*.5-z)>radius+50)continue
            const count=Math.max(1,Math.ceil(Math.hypot(u-a,v-b)))
            for(let k=0;k<=count;k++){
              const dx=a+(u-a)*k/count-x,dz=b+(v-b)*k/count-z
              const across=Math.abs(dx*c+dz*s)-w*.5,along=Math.abs(dz*c-dx*s)-l*.5
              assert.ok(Math.hypot(Math.max(0,across),Math.max(0,along))>=clearance,'overlap at '+x+','+z)
            }
          }
        }
      }
    }
  }
})
