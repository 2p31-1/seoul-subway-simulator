import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {guroBounds,guroJunction,guroRightOfWay,guroTraffic} from '../src/scene/guro-junction.ts'

import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'

const runs=JSON.parse(gunzipSync(readFileSync(new URL('../public/data/service/K1-0.bin',import.meta.url))))
function course(key,dir,type){
  const run=type&&runs.find(r=>r[2]===key&&r[1]===type&&r[3]===dir&&(type==='서울 급행'||r[4].some(([i])=>db[key].stops[i][0]==='141')))
  const booking=run?{run,at:0,runs:[],day:0}:undefined
  if(type)assert.ok(booking,type)
  const {plan,tracks}=departure(db,key,run?run[4][0][0]:dir===1?0:db[key].stops.length-1,dir,booking)
  return new Course(plan.line,dir,tracks)
}
// Project each rendered box onto the nearby train's longitudinal, lateral
// and vertical axes. The broad phase keeps this cheap across all eleven roads.
function inspect(c){
  const j=guroBounds(c),b=new Batch(c,{})
  const frames=new Map()
  const cell=(x,z)=>Math.floor(x/8)*65536+Math.floor(z/8)
  for(let i=145;i<=1100;i++){
    const f=c.frame(j.start+c.dir*i),k=cell(f.x,f.z)
    if(!frames.has(k))frames.set(k,[])
    frames.get(k).push({...f,i})
  }
  let over=0,under=0,piers=0
  const blocked=[]
  b.add=(_,key,matrix)=>{
    const m=matrix.elements
    assert.ok(m.every(Number.isFinite)&&matrix.determinant()>0)
    const x=m[12],y=m[13],z=m[14]
    if(key==='column')piers++
    const here=cell(x,z)
    const height=(Math.abs(m[1])+Math.abs(m[5])+Math.abs(m[9]))/2
    for(const di of [-65536,0,65536])for(let k=-1;k<=1;k++){
      const near=frames.get(here+di+k)
      if(!near)continue
      for(const f of near){
        const along=(x-f.x)*f.dx+(z-f.z)*f.dz
        const depth=(Math.abs(m[0]*f.dx+m[2]*f.dz)+Math.abs(m[4]*f.dx+m[6]*f.dz)+Math.abs(m[8]*f.dx+m[10]*f.dz))/2
        if(Math.abs(along)>depth+.25)continue
        const q=-(x-f.x)*f.dz+(z-f.z)*f.dx
        if(key==='chrome'&&Math.abs(q)<2&&f.i>330&&f.i<530){
          if(y-f.y>7)over++
          if(f.y-y>7)under++
        }
        if(y-height>=f.y+4.22||y+height<=f.y+.3)continue
        const width=(Math.abs(m[0]*f.dz-m[2]*f.dx)+Math.abs(m[4]*f.dz-m[6]*f.dx)+Math.abs(m[8]*f.dz-m[10]*f.dx))/2
        if(Math.abs(q)<width+1.57&&blocked.length<12)blocked.push([f.i,key,+q.toFixed(2),+(y-f.y).toFixed(2),+width.toFixed(2)])
      }
    }
  }
  guroJunction(b,j.a,j.b,j)
  return {over,under,piers,blocked}
}

for(const dir of [1,-1]){
  test('Gyeongbu crosses over both Gyeongin pairs and every route clears the structures '+dir,()=>{
    for(const [key,type] of [['K1'],['K1','급행'],['K1S'],['K1S','서울 급행'],['K1G'],['K1D']]){
      const c=course(key,dir,type)
      const {over,under,piers,blocked}=inspect(c)
      const label=key+' '+(type??'일반')
      assert.deepEqual(blocked,[],label)
      assert.ok(piers>0)
      if(key==='K1')assert.ok(over>0&&under===0,label)
      if((key==='K1S'||key==='K1D')&&!type)assert.ok(under>0&&over===0,label)
    }
  })
  test('Guro approaches join Guil at separate levels, with the correct opposing road '+dir,()=>{
    const c=course('K1',dir)
    const j=guroBounds(c)
    const at=t=>j.start+dir*t
    assert.ok(guroRightOfWay(c,-8460.7,6938.5))
    assert.ok(guroRightOfWay(c,-8751.8,7262.3))
    assert.ok(!guroRightOfWay(c,-8400,7500))
    assert.equal(guroTraffic(c,at(144),false),undefined)
    assert.equal(guroTraffic(c,at(1101),false),undefined)
    for(const [t,local,express] of [[145,15.1,dir>0?-15.5:45.1],[1100,9.4,dir>0?-2.5:16.9]]){
      const d=at(t),f=c.frame(d)
      for(const [inner,offset] of [[false,local],[true,express]]){
        const p=guroTraffic(c,d,inner)
        assert.ok(Math.abs(-(p.x-f.x)*f.dz+(p.z-f.z)*f.dx-offset)<.01)
        const y=t===145?f.y:inner||dir>0?17.5:26.3
        assert.ok(Math.abs(p.y-y)<.01)
      }
    }
  })
}
