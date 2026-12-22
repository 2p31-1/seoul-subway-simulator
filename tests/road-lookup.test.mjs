import assert from 'node:assert/strict'
import test from 'node:test'
import {SeoulLand} from '../src/scene/seoul-land.ts'
import {random} from '../src/scene/geometry.ts'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'

const read=name=>JSON.parse(gunzipSync(readFileSync(new URL('../public/data/seoul-'+name+'.bin',import.meta.url))))

// railPierClear는 16 m 칸마다 가까운 도로와 측선만 추려 두고 본다. 전부 훑은 것과 답이 같아야 한다.
test('the short lists of roads near a point agree with a search of the whole tile',()=>{
  const roads=read('streets')[0],yards=read('yards'),land=Object.create(SeoulLand.prototype)
  Object.assign(land,{roads,yards})
  const all=(x,z,radius)=>{
    const range=q=>{const out=[];for(let i=Math.floor((q-radius-50)/250);i<=Math.floor((q+radius+50)/250);i++)out.push(i);return out}
    return range(x).every(i=>range(z).every(j=>[roads,yards].every(map=>(map[i+','+j]??[]).every(([a,b,u,v,w=4])=>{
      const dx=u-a,dz=v-b,t=Math.max(0,Math.min(1,((x-a)*dx+(z-b)*dz)/(dx*dx+dz*dz||1)))
      return (x-a-dx*t)**2+(z-b-dz*t)**2>=(w*.5+radius)**2
    }))))
  }
  const rng=random(41),keys=[...Object.keys(yards).filter((_,i)=>i%40===0),...Object.keys(roads).filter((_,i)=>i%600===0)]
  let hit=0,free=0
  for(const key of keys){
    const [i,j]=key.split(',').map(Number)
    for(let n=0;n<80;n++){
      // Every fourth point lies exactly on the edge of a list.
      const x=n%4?(i+rng())*250:Math.round((i+rng())*250/16)*16,z=(j+rng())*250,radius=[.4,1.03,2.2,4.18,6,9][n%6]
      const clear=all(x,z,radius)
      assert.equal(land.railPierClear(x,z,radius),clear,`${x},${z} within ${radius}`)
      if(clear)free++;else hit++
    }
  }
  assert.ok(hit>500&&free>500,`${hit} ${free}`)
})
