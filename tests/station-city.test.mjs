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

test('Yanghwa park link joins the concourse at either direction and steps down onto the bank',()=>{
  const sample=dir=>{
    const b=new SeoulBlocks({dir,line:{code:'K2'},stations:[{stop:{code:'237'},d:0}],frame:()=>({y:22.52})},{has:()=>true})
    const blocks=[]
    b.add=(_,key,matrix,tone)=>{
      const m=matrix.elements
      assert.ok(m.every(Number.isFinite),key)
      if(tone===0x64473a&&Math.abs(m[9])>8)blocks.push({slope:m})
    }
    b.block=(key,x,y,z,w,h,l,tone,yaw)=>{
      assert.ok([x,y,z,w,h,l,yaw].every(Number.isFinite)&&w>0&&h>0&&l>0)
      blocks.push({key,x,y,z,w,h,l,tone,yaw})
    }
    b.dangsanStreet({ground:()=>7.14,plantingClear:()=>true})
    return blocks
  }
  const blocks=sample(1)
  assert.deepEqual(sample(-1),blocks)
  const deck=blocks.find(p=>p.l>78&&p.w===3.1)
  assert.ok(deck)
  const end=sign=>{
    const x=deck.x+6656+sign*deck.l/2*Math.sin(deck.yaw)
    const z=deck.z-3456+sign*deck.l/2*Math.cos(deck.yaw)
    return [x*.531-z*.847,x*.847+z*.531]
  }
  const m=blocks.find(p=>p.slope).slope
  const x=m[12]+6656+m[8]/2,z=m[14]-3456+m[10]/2
  const portal=x*.531-z*.847,east=x*.847+z*.531,[tower,river]=end(-1)
  assert.ok(Math.abs(m[13]+m[9]/2+m[5]/2-17.716)<.01)
  assert.ok(Math.abs(portal-78.56)<.2&&Math.abs(east-11.77)<.1)
  assert.ok(Math.abs(tower-268.8)<.2&&Math.abs(river-17.47)<.1)
  const y=deck.y+deck.h/2
  assert.ok(Math.abs(m[13]-m[9]/2+m[5]/2-y)<.01)
  assert.ok(y>25.5)
  const posts=blocks.filter(p=>p.w===.094&&p.h===1.18)
  assert.ok(posts.length>=90&&posts.every(p=>{
    const t=((p.x+6656)*.531-(p.z-3456)*.847)/(.531**2+.847**2)
    const floor=17.716+Math.min(1,(t-78.56)/111.44)*8.3
    return Math.abs(p.y-p.h/2-floor)<.01
  }))
  const steps=blocks.filter(p=>p.w===1.92&&p.tone===0x64473a)
  let level=y
  for(const p of steps){
    const next=p.y+p.h/2
    assert.ok(next<level&&level-next<=.171)
    level=next
  }
  assert.ok(Math.abs(level-7.25)<.001)
  assert.equal(blocks.filter(p=>p.l===13.32&&p.w===3.89).length,2)
})

test('Dong Seoul coach terminal has raised entrances only on the station side',()=>{
  const terminal=records('buildings').find(([x,z])=>x===10276&&z===3484)
  const b=new SeoulBlocks({line:{code:'K2'},track:{},stations:[]},{has:()=>true})
  const steps=[]
  b.add=()=>{}
  b.block=(_,x,y,z,w,h,l,tone)=>{
    if(tone===0x969591)steps.push([x,y,z])
  }
  b.building(fitBuilding(terminal,roads),8,'day',{ground:()=>8,onTrack:()=>false})
  assert.equal(steps.length,14)
  for(const [x,,z] of steps){
    assert.ok(x>terminal[0])
    assert.ok(!insideBuilding(terminal,x,z))
  }
})
