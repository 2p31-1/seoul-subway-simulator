import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {MeshBasicMaterial,Vector3} from 'three'
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {arexMappedSiding} from '../src/scene/stations/arex-halls.ts'
import {arexStation} from '../src/scene/stations/arex.ts'
import {doorways} from '../src/scene/stations/arex-parts.ts'
import {gapAt,sidingAt} from '../src/scene/way.ts'

const labels={name:'name',nameFor:()=>'name',exit:'exit',platform:'platform',led:'led',pole:'pole',exterior:'exterior'}
const triangles=group=>{
  let n=0
  group.traverse(m=>{if(m.isMesh)n+=(m.geometry.index?.count??m.geometry.attributes.position.count)/3*(m.count??1)})
  return n
}
for(const dir of [-1,1])test('AREX surface stations keep the tracks and doors clear, direction '+dir,()=>{
  const {plan,tracks}=departure(db,'Ke',dir>0?0:13,dir)
  const course=new Course(plan.line,dir,tracks),train=plan.line.train
  for(const code of ['A06','A07','A071','A072','A08']){
    const st=course.stations.find(s=>s.stop.code===code),gap=gapAt(course,st.d)
    const materials=new Map(),plain=new MeshBasicMaterial()
    const kit={has:k=>materials.has(k),set:(k,m)=>materials.set(k,m),material:k=>materials.get(k)??plain}
    const b=new Batch(course,kit),f=train.floor-.026,panes=[],sweep=b.sweep
    b.sweep=(key,...rest)=>{if(key==='glass')panes.push(rest[2]);sweep.call(b,key,...rest)}
    const w=st.width
    const aprons=st.layout==='side'
      ?[{left:-st.edge-w,right:-st.edge,fence:-1},{left:gap+st.edge,right:gap+st.edge+w,fence:1}]
      :gap>20?[{left:st.edge,right:sidingAt(course,st.d)-st.edge,fence:0},{left:gap-sidingAt(course,st.d)+st.edge,right:gap-st.edge,fence:0}]
        :[{left:st.edge,right:gap-st.edge,fence:0}]
    // Station passes the first loop track as the gap where there are sidings.
    arexStation({b,st,aprons,labels,a:st.d-65,z:st.d+65,f,gap:st.siding?sidingAt(course,st.d):gap},()=>{})
    b.finish()
    // No building part may enter the body of a train on either played track.
    const p=new Vector3(),hits=[]
    b.group.updateMatrixWorld(true)
    b.group.traverse(mesh=>{
      if(!mesh.isMesh)return
      const e=mesh.geometry.attributes.position
      for(let i=0;i<(mesh.isInstancedMesh?mesh.count:1);i++){
        const m=mesh.isInstancedMesh?mesh.instanceMatrix.array.slice(i*16,i*16+16):mesh.matrixWorld.elements
        for(let j=0;j<e.count;j++){
          p.fromBufferAttribute(e,j)
          const x=m[0]*p.x+m[4]*p.y+m[8]*p.z+m[12],y=m[1]*p.x+m[5]*p.y+m[9]*p.z+m[13],z=m[2]*p.x+m[6]*p.y+m[10]*p.z+m[14]
          const q=course.frame(st.d),t=(x-q.x)*q.dx+(z-q.z)*q.dz
          if(Math.abs(t)>66)continue
          const r=course.frame(st.d+t),side=(r.dx*(z-r.z)-r.dz*(x-r.x))*course.layoutSign(st.d+t),h=y-r.y
          for(const track of st.siding?[0,sidingAt(course,st.d),gap-sidingAt(course,st.d),gap]:[0,gap])if(Math.abs(side-track)<train.width/2&&h>.7&&h<4.6)hits.push([mesh.name,t.toFixed(1),side.toFixed(2),h.toFixed(2)])
        }
      }
    })
    assert.deepEqual(hits.slice(0,3),[],code)
    // Gyeyang has ribbon windows only on the outer walls of its platforms.
    if(code==='A06')for(const x of [aprons[0].left,aprons[1].right])
      assert.equal(panes.filter(p=>p.every(([q])=>q===x)).length,1)
    assert.equal(doorways(course,st).length,train.count*train.doors.length)
    assert.ok(materials.has('arex-skylight')===['A06','A07'].includes(code))
    assert.ok(triangles(b.group)<260000,code+' '+triangles(b.group))
  }
})

test('mapped sidings repeated beside Geomam and Yeongjong are left out',()=>{
  const {plan,tracks}=departure(db,'Ke',0,1),course=new Course(plan.line,1,tracks)
  for(const s of course.stations){
    const p=course.frame(s.d),at=q=>arexMappedSiding(course,p.x-p.dz*q,p.z+p.dx*q)
    assert.equal(at(-10),['A07','A072'].includes(s.stop.code),s.stop.name)
    assert.equal(at(0),false)
  }
})
