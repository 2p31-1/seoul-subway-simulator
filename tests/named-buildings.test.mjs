import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import {gunzipSync} from 'node:zlib'
import {MeshBasicMaterial} from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {namedBlocks,namedBuilding,namedRow} from '../src/scene/stations/town.ts'

const rows=JSON.parse(gunzipSync(fs.readFileSync('public/data/seoul-buildings.bin'))).filter(r=>namedBlocks.includes(r[0]+','+r[1]))
const courses=['Kp','Ke'].map(k=>{const {plan,tracks}=departure(db,k,0,1);return new Course(plan.line,1,tracks)}),[course]=courses
const build=(row,mode='day')=>{
  const mats=new Map(),kit={has:()=>true,material:k=>mats.get(k)??mats.set(k,Object.assign(new MeshBasicMaterial(),{name:k})).get(k)}
  const b=new Batch(course,kit);assert.equal(namedBuilding(b,row,0,mode),true);b.finish()
  let triangles=0,box=[Infinity,-Infinity];const points=[]
  b.group.updateMatrixWorld(true)
  b.group.traverse(m=>{
    if(!m.isMesh)return
    const g=m.geometry,n=(g.index?.count??g.attributes.position.count)/3
    triangles+=n*(m.isInstancedMesh?m.count:1)
    if(m.isInstancedMesh)return
    const p=g.attributes.position
    for(let i=0;i<p.count;i++){
      const y=p.getY(i);box=[Math.min(box[0],y),Math.max(box[1],y)]
      if(y>8)points.push([p.getX(i),p.getZ(i)])
    }
  })
  return {triangles,box,points}
}

test('Every named building replaces one common footprint',()=>{
  assert.equal(rows.length,namedBlocks.length)
  assert.equal(new Set(rows.map(r=>r[0]+','+r[1])).size,rows.length)
  assert.equal(namedBuilding(undefined,[0,0,10,10,0,9],0,'day'),false)
  const other=[-45000,14000,10,10,0,9]
  assert.equal(namedRow(other),other)
})

test('Buildings stand on the ground, clear of the guideway, and stay light',()=>{
  const path=[]
  for(const c of courses)for(let d=0;d<c.length;d+=4){const p=c.frame(d);if(p.x<-26700)path.push(p)}
  let total=0
  for(const row of rows){
    const {triangles,box,points}=build(row),id=row[0]+','+row[1]
    total+=triangles
    if(!triangles)continue
    assert.ok(box[0]<=0&&box[1]>=namedRow(row)[5]-1&&box[1]<60,id+' '+box)
    let near=Infinity
    const beside=path.filter(f=>Math.hypot(f.x-row[0],f.z-row[1])<230)
    const corners=new Map(points.map(p=>[p.map(Math.round).join(),p]))
    for(const [x,z] of corners.values())for(const f of beside)near=Math.min(near,Math.hypot(f.x-x,f.z-z))
    assert.ok(near>7.5,id+' is '+near.toFixed(1)+' m from the track')
  }
  console.log('triangles',total)
  assert.ok(total<45000,'triangles '+total)
})

test('Windows light up after dark',()=>{
  const row=rows.find(r=>r[0]===-45780)
  assert.ok(build(row,'night').triangles>=build(row).triangles)
})

test('The landmarks of Lines 3 and 4 stand clear of the streets',()=>{
  const [roads]=JSON.parse(gunzipSync(fs.readFileSync('public/data/seoul-streets.bin')))
  const segments=Object.values(roads).flat()
  for(const id of ['2806,-569','2546,869','-1684,-664']){
    const row=rows.find(r=>r[0]+','+r[1]===id),near=segments.filter(s=>Math.hypot(s[0]-row[0],s[1]-row[1])<220)
    assert.ok(near.length>5,id)
    const corners=new Map()
    const b={quad(_k,...q){for(const p of q.slice(0,4))corners.set(Math.round(p.x)+','+Math.round(p.z),p)}}
    assert.equal(namedBuilding(b,row,0,'day'),true)
    for(const p of corners.values())for(const [a,c,u,v,w] of near){
      const l=(u-a)**2+(v-c)**2,t=l?Math.max(0,Math.min(1,((p.x-a)*(u-a)+(p.z-c)*(v-c))/l)):0
      assert.ok(Math.hypot(p.x-a-t*(u-a),p.z-c-t*(v-c))>w/2,id+' stands on a street '+[p.x,p.z])
    }
  }
})

test('Each landmark reaches the terrain below all of its corners',()=>{
  const dem=JSON.parse(gunzipSync(fs.readFileSync('public/data/seoul-dem.bin')))
  const sample=(i,j)=>{const a=Math.floor(i/64),b=Math.floor(j/64);return dem[a+','+b][(j-b*64)*65+i-a*64]}
  const ground=(x,z)=>{
    const i=Math.floor(x/64),j=Math.floor(z/64),a=x/64-i,b=z/64-j
    return sample(i,j)*(1-a)*(1-b)+sample(i+1,j)*a*(1-b)+sample(i,j+1)*(1-a)*b+sample(i+1,j+1)*a*b
  }
  for(const id of ['2806,-569','2546,869','-1684,-664']){
    const row=rows.find(r=>r[0]+','+r[1]===id),level=ground(row[0],row[1]),feet=[]
    const b={quad(_k,...q){for(const p of q.slice(0,4))if(p.y<level-1.9)feet.push(p.clone())}}
    namedBuilding(b,row,level,'day')
    // Foundations end below the terrain, wherever they stand.
    assert.ok(feet.length>8,id)
    for(const p of feet)assert.ok(p.y<ground(p.x,p.z)+.05||feet.some(o=>o.y<p.y-.5&&Math.hypot(o.x-p.x,o.z-p.z)<8),id+' floats '+(p.y-ground(p.x,p.z)).toFixed(1))
  }
})
