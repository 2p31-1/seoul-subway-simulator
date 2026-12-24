import {test} from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import * as T from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {coverAt,decodeCover} from '../src/seoul/cover.ts'
import {SeoulLand} from '../src/scene/seoul-land.ts'
import {gyeongan,gyeonganWater} from '../src/scene/gyeongan.ts'
import {riverCover,riverSurface,shoreCover} from '../src/scene/riverside.ts'

const read=name=>gunzipSync(readFileSync(new URL('../public/data/seoul-'+name+'.bin',import.meta.url)))
const course=(code,dir=1)=>{
  const {plan,tracks}=departure(db,code,dir===1?0:db[code].stops.length-1,dir)
  return new Course(plan.line,dir,tracks)
}
const c=course('Kk'),raster=JSON.parse(read('dem'))
const land=new SeoulLand(null,c,null,null)
land.raster=raster;land.roadSurface={cut:(x,z,h)=>h}
const water=gyeonganWater(new T.MeshBasicMaterial()),ray=new T.Raycaster()
const level=(x,z)=>{
  ray.set(new T.Vector3(x,200,z),new T.Vector3(0,-1,0))
  return ray.intersectObject(water)[0]?.point.y
}

test('the Gyeongancheon lies open below the EverLine viaduct',()=>{
  let beside=0,dry=0,wet=0
  for(let d=11800;d<17000;d+=40){
    const p=c.frame(d)
    // Travel is towards Jeondae. The photographed river is on the left.
    for(let r=10;r<130;r+=4){
      const x=p.x+p.dz*r,z=p.z-p.dx*r,q=gyeongan(x,z)
      if(!q)continue
      const y=level(x,z)
      if(q.away<14){
        assert.ok(y!==undefined,`${d} ${r}`)
        assert.ok(p.y-y>4,`rail clearance ${d}`)
        beside++
        if(land.ground(x,z)<y)wet++
      }else if(q.away>40&&y!==undefined&&land.ground(x,z)<y)dry++
    }
  }
  assert.ok(beside>200,String(beside))
  assert.ok(wet/beside>.97,`${wet}/${beside}`)
  assert.equal(dry,0)
})

test('the water never runs uphill and no edge floats over a bank',()=>{
  const p=water.geometry.attributes.position
  for(let i=2;i<p.count;i++)assert.ok(p.getY(i)<=p.getY(i-2)+1e-4)
  let open=0
  for(let i=0;i<p.count;i++)if(land.ground(p.getX(i),p.getZ(i))<p.getY(i)-.02)open++
  assert.equal(open,0)
})

test('the channel replaces riverside trees on this line only',()=>{
  const source=read('cover')
  const tiles=decodeCover(source.buffer.slice(source.byteOffset,source.byteOffset+source.byteLength))
  const before=structuredClone(tiles['5,8'])
  const out=riverCover(c,tiles),shore=shoreCover(out)
  assert.equal(coverAt(out,20912,35294),1)
  assert.equal(coverAt(shore,20912,35294),4)
  assert.equal(riverCover(c,tiles),out)
  assert.deepEqual(tiles['5,8'],before)
  assert.equal(riverCover(course('Kh'),tiles),tiles)
  assert.ok(Math.abs(riverSurface(20912,35294)-78.9)<1)
})
