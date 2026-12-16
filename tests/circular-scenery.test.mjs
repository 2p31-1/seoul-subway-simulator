import {test} from 'node:test'
import assert from 'node:assert/strict'
import * as T from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {trackSection} from '../src/scene/way.ts'
import {campusOffset,hanyangRoads,hanyangSeoul,hillLevel,refineHanyang} from '../src/scene/hanyang-seoul.ts'
import {Batch} from '../src/scene/geometry.ts'

const kit={has:()=>true,ownSign(){},dropSign(){},material:name=>Object.assign(new T.MeshStandardMaterial(),{name})}
for(const dir of [1,-1])test('The exposed portal belongs to exactly one scenery cell and faces outdoors '+dir,()=>{
  const {plan,tracks}=departure(db,'K2',8,dir)
  const c=new Course(plan.line,dir,tracks)
  const [d,inside]=c.track.zones.find(([d])=>c.nearest(d).stop.name==='잠실')
  const p=c.frame(d)
  const markers=(a,z)=>{
    const batch=trackSection(c,kit,a,z)
    const result=[]
    for(const mesh of batch.group.children){
      if(!mesh.isInstancedMesh||mesh.material.name!=='paint')continue
      for(let i=0;i<mesh.count;i++){
        const color=new T.Color()
        mesh.getColorAt(i,color)
        if(color.getHex()!==0xe5af43)continue
        const mat=new T.Matrix4()
        mesh.getMatrixAt(i,mat)
        const {x,z}=new T.Vector3().setFromMatrixPosition(mat)
        result.push((inside?-1:1)*((x-p.x)*p.dx+(z-p.z)*p.dz))
      }
    }
    batch.dispose()
    return result
  }
  assert.deepEqual(markers(d-10,d),[])
  const offsets=markers(d,d+10)
  assert.equal(offsets.length,4)
  assert.ok(offsets.every(x=>x>.5&&x<.7))
})

test('Wangsimni-ro retains its median and leaves room for the sidewalk outside the station',()=>{
  const north=[5805.3,1255.6,5799.6,1208.5,17,0,5,0,0,3601,3327,0,1,0]
  const south=[5782.3,1215.4,5786.7,1246.4,17,0,5,0,0,242,17130,0,-3,3]
  const next=[5811.2,1301.6,5805.3,1255.6,17,0,5,0,0,3601,2863,0,0,1]
  const rows=hanyangRoads({'23,4':[north,south],'23,5':[next]})
  const [a,b]=rows['23,4']
  const [lead]=rows['23,5']
  assert.equal(a[0],lead[2])
  assert.equal(a[12],lead[13])
  assert.ok(Math.abs((a[10]-lead[10])/10-Math.hypot(lead[2]-lead[0],lead[3]-lead[1]))<.15)
  assert.ok(Math.abs(a[2]-b[0]-(a[4]+b[4])/2-(north[2]-south[0]-17))<1e-6)
  assert.ok(-campusOffset(a[2],a[3])>9.7+a[4]/2+2.66)
  assert.equal(north[0],5805.3)
})

test('the campus rises over the tunnel, away from Wangsimni-ro and the south viaduct',()=>{
  assert.ok(hillLevel(5788,995,19.6)>31)
  assert.ok(hillLevel(5820,1140,20)>30)
  assert.equal(hillLevel(5791,1140,20),20)
  assert.equal(hillLevel(5820,1250,20),20)
  const g=new T.PlaneGeometry(4096,4096,128,128).rotateX(-Math.PI/2)
  refineHanyang(g)
  const {position:p,uv}=g.attributes
  let area=0
  for(let i=0;i<g.index.count;i+=3){
    const [a,b,c]=g.index.array.subarray(i,i+3)
    const tri=(p.getZ(b)-p.getZ(a))*(p.getX(c)-p.getX(a))-(p.getX(b)-p.getX(a))*(p.getZ(c)-p.getZ(a))
    assert.ok(tri>0)
    area+=tri/2
    assert.equal(uv.getY(a),.5-p.getZ(a)/4096)
  }
  assert.equal(area,4096**2)
  g.dispose()
})

for(const dir of [1,-1])test('Hanyang has west windows, a solid east wall and a covered north throat '+dir,()=>{
  const {plan,tracks}=departure(db,'K2',8,dir)
  const c=new Course(plan.line,dir,tracks)
  const b=new Batch(c,kit)
  hanyangSeoul(b,c.stations[0],-7.45,11.31,1.1)
  b.finish()
  const bounds=name=>new T.Box3().setFromObject(b.group.children.find(m=>m.material.name===name&&!m.isInstancedMesh))
  assert.ok(bounds('glass').getCenter(new T.Vector3()).x<5797)
  const d=dir===1?c.length-118:105
  const throat=trackSection(c,kit,d,d+13)
  assert.ok(throat.group.children.some(m=>m.material?.name==='cement'&&!m.isInstancedMesh&&
    new T.Box3().setFromObject(m).max.y>28))
  throat.dispose()
  b.dispose()
})

for(const dir of [1,-1])test('The Wangsimni tunnel wraps around a Hanyang departure '+dir,()=>{
  const {plan,tracks}=departure(db,'K2',8,dir)
  const c=new Course(plan.line,dir,tracks)
  assert.ok(c.closedCircuit)
  const start=dir===1?-200:c.length+200
  const actual=start+dir*c.length
  assert.ok(c.tunnel(actual))
  const geometry=d=>{
    const b=trackSection(c,kit,d,d+14)
    const summary=b.group.children.map(m=>[m.material.name,m.count,m.geometry.attributes.position.count])
    b.dispose()
    return summary
  }
  const behind=geometry(start)
  assert.ok(behind.some(([name])=>name==='lamp'))
  assert.deepEqual(behind,geometry(actual))
})
