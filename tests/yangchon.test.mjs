import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {MeshBasicMaterial,Vector3,Matrix4} from 'three'
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {gapAt} from '../src/scene/way.ts'
import {yangchonStation} from '../src/scene/stations/yangchon.ts'

const labels={nameFor:()=>'name',exit:'exit',platform:'platform',led:'led',exterior:'exterior'}
for(const dir of [-1,1])test('Yangchon keeps the open tracks, the doors and the fare gates clear, direction '+dir,()=>{
  const {plan,tracks}=departure(db,'Km',dir>0?0:9,dir)
  const c=new Course(plan.line,dir,tracks),st=c.stations.find(s=>s.stop.code==='G100')
  const gap=gapAt(c,st.d),e=st.edge,w=st.width,f=plan.line.train.floor-.026,plain=new MeshBasicMaterial()
  const b=new Batch(c,{has:()=>false,set(){},material:()=>plain})
  yangchonStation({b,st,labels,gap,a:st.d-st.half,z:st.d+st.half,f,
    aprons:[{left:-e-w,right:-e,fence:-1},{left:gap+e,right:gap+e+w,fence:1}]})
  b.finish();b.group.updateMatrixWorld(true)
  const p=new Vector3(),m=new Matrix4(),o=c.frame(st.d),hits=[]
  let count=0
  b.group.traverse(mesh=>{
    if(!mesh.isMesh)return
    const v=mesh.geometry.attributes.position,n=mesh.isInstancedMesh?mesh.count:1
    count+=(mesh.geometry.index?.count??v.count)/3*n
    for(let i=0;i<n;i++){
      if(mesh.isInstancedMesh)mesh.getMatrixAt(i,m);else m.copy(mesh.matrixWorld)
      for(let j=0;j<v.count;j++){
        p.fromBufferAttribute(v,j).applyMatrix4(m)
        const t=(p.x-o.x)*o.dx+(p.z-o.z)*o.dz,at=st.d+t
        if(at<0||at>c.length)continue
        const r=c.frame(at),q=(r.dx*(p.z-r.z)-r.dz*(p.x-r.x))*c.layoutSign(at),h=p.y-r.y
        assert.ok(Number.isFinite(q+h))
        // Open to the sky between the two houses.
        if(q>-e+.12&&q<gap+e-.12&&h>.1)hits.push(['track',t.toFixed(1),q.toFixed(2),h.toFixed(2)])
        for(const u of [-e-q,q-gap-e])if(u>.45&&u<1.3&&h>f+.1&&h<f+2.1&&Math.abs(t)<st.half-.3)hits.push(['door',t.toFixed(1),u.toFixed(2),h.toFixed(2)])
      }
    }
  })
  assert.deepEqual(hits.slice(0,3),[])
  assert.ok(count<30000,String(count))
})
