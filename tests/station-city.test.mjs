import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {test} from 'node:test'
import {gunzipSync} from 'node:zlib'
import {fitBuilding,insideBuilding} from '../src/scene/building-clearance.ts'
import {SeoulBlocks,dangsanInfill,seoulRoofHeight} from '../src/scene/seoul-facades.ts'

const records=key=>JSON.parse(gunzipSync(readFileSync(new URL('../public/data/seoul-'+key+'.bin',import.meta.url))))
const roads=records('streets')[0]
const local=([x,z,,,yaw],u,v)=>{
  const c=Math.cos(yaw*.001),s=Math.sin(yaw*.001)
  return [x+c*u-s*v,z+s*u+c*v]
}

test('Dangsan east-side infill keeps road clearance and the three lots stay separate',()=>{
  const blocks=records('infill').flatMap(row=>{
    const block=dangsanInfill(row)
    return block===row?[]:[block]
  })
  assert.equal(blocks.length,3)
  for(const row of blocks){
    assert.equal(fitBuilding(row,roads),row)
    for(const other of blocks){
      if(other===row)continue
      for(const u of [-row[2]/2,row[2]/2])for(const v of [-row[3]/2,row[3]/2]){
        assert.ok(!insideBuilding(other,...local(row,u,v)))
      }
    }
  }
})

test('the two Dangsan lift links meet opposite concourse edges from either direction',()=>{
  const sample=dir=>{
    const course={dir,line:{code:'K2'},stations:[{stop:{code:'237'},d:100}],frame:d=>{
      assert.equal(d,100-79*dir)
      return {y:22.52}
    }}
    const b=new SeoulBlocks(course,{has:()=>true}),links=[]
    b.add=()=>{}
    b.block=(_,x,y,z,w,h,l)=>{
      assert.ok([x,y,z,w,h,l].every(Number.isFinite)&&w>0&&h>0&&l>0)
      if(h===.3&&l===3.88)links.push({x,y,z,w})
    }
    b.dangsanStreet({ground:()=>12.35})
    return links
  }
  const links=sample(1)
  assert.deepEqual(sample(-1),links)
  assert.equal(links.length,2)
  for(const {x,y,z,w} of links){
    const side=(x+6656)*.847+(z-3456)*.531+2
    assert.ok(Math.abs(Math.abs(side)-w/2-9.18)<.02)
    assert.ok(Math.abs(y-17.62)<.01)
  }
})

test('Gangbyeon and Changdong towers sit on their podiums, with the lower roofs accessible',()=>{
  const towers=records('buildings').filter(([x,z])=>x===10410&&z===3366||x===6342&&z===-9826)
  assert.equal(towers.length,2)
  for(const row of towers){
    const [u,v,w,d,base]=row[0]===10410?[-30,-40,72,26,48]:[-36,0,44,67,39]
    const fitted=fitBuilding(row,roads)
    for(const a of [-1,1])for(const b of [-1,1]){
      assert.ok(insideBuilding(fitted,...local(row,u+a*w/2,v+b*d/2)))
    }
    assert.equal(seoulRoofHeight(row,...local(row,u,v)),row[5])
    const terrace=local(row,24,22)
    assert.ok(insideBuilding(fitted,...terrace))
    assert.equal(seoulRoofHeight(row,...terrace),base)
  }
})
