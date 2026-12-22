import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import {gunzipSync} from 'node:zlib'
import {MeshBasicMaterial} from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {maglevBlocks,maglevRow,maglevTown} from '../src/scene/stations/maglev-town.ts'

const rows=JSON.parse(gunzipSync(fs.readFileSync('public/data/seoul-buildings.bin'))).filter(r=>maglevBlocks.includes(r[0]+','+r[1]))
const {plan,tracks}=departure(db,'Kp',0,1),course=new Course(plan.line,1,tracks)
const build=(row,mode='day')=>{
  const mats=new Map(),kit={has:()=>true,material:k=>mats.get(k)??mats.set(k,Object.assign(new MeshBasicMaterial(),{name:k})).get(k)}
  const b=new Batch(course,kit);assert.equal(maglevTown(b,row,0,mode),true);b.finish()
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
  assert.equal(rows.length,maglevBlocks.length)
  assert.equal(new Set(rows.map(r=>r[0]+','+r[1])).size,rows.length)
  assert.equal(maglevTown(undefined,[0,0,10,10,0,9],0,'day'),false)
  const other=[-45000,14000,10,10,0,9]
  assert.equal(maglevRow(other),other)
})

test('Buildings stand on the ground, clear of the guideway, and stay light',()=>{
  const path=[]
  for(let d=0;d<course.length;d+=4)path.push(course.frame(d))
  let total=0
  for(const row of rows){
    const {triangles,box,points}=build(row),id=row[0]+','+row[1]
    total+=triangles
    if(!triangles)continue
    assert.ok(box[0]<=0&&box[1]>=maglevRow(row)[5]-1&&box[1]<60,id+' '+box)
    let near=Infinity
    for(const [x,z] of points)for(const f of path)near=Math.min(near,Math.hypot(f.x-x,f.z-z))
    assert.ok(near>7.5,id+' is '+near.toFixed(1)+' m from the track')
  }
  console.log('triangles',total)
  assert.ok(total<45000,'triangles '+total)
})

test('Windows light up after dark',()=>{
  const row=rows.find(r=>r[0]===-45780)
  assert.ok(build(row,'night').triangles>=build(row).triangles)
})
