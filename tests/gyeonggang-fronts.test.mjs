import {test} from 'node:test'
import assert from 'node:assert/strict'
import * as T from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {Batch} from '../src/scene/geometry.ts'
import {gwangjuHall,jar,samdongHall,streetHall,streetHalls} from '../src/scene/stations/gyeonggang-fronts.ts'

const box=(code,dir,s)=>{
  const {plan,tracks}=departure(db,'Kh',dir===1?0:db.Kh.stops.length-1,dir)
  const c=new Course(plan.line,dir,tracks),st=c.stations.find(s=>s.stop.code===code)
  const b=new Batch(c,{tile:{},has:()=>true,material:()=>new T.MeshBasicMaterial(),keep:x=>x,set(){}}),faces=[],jars=[]
  const place=b.place.bind(b),face=b.face.bind(b)
  b.place=(shape,...q)=>{if(shape===jar)jars.push(q);return place(shape,...q)}
  b.face=(key,d,x,...q)=>{faces.push([key,d,x,q[3]]);return face(key,d,x,...q)}
  const front=s*42,length=90
  streetHall(b,code,{d:st.d,front,s,ground:-6.53,length},{exterior:'exterior',entrance:'entrance',pylon:'pylon'})
  b.finish()
  const bounds=new T.Box3().setFromObject(b.group),size=bounds.getSize(new T.Vector3())
  return {c,st,b,faces,jars,bounds,size,front}
}

for(const code of streetHalls)test(code+' keeps its hall on the street side of the railway in both directions',()=>{
  const seen=[]
  for(const dir of [1,-1]){
    const s=dir,{c,st,b,size,front}=box(code,dir,s),p=c.frame(st.d)
    let near=Infinity,vertices=0
    const v=new T.Vector3(),m=new T.Matrix4()
    b.group.traverse(o=>{
      const q=o.geometry?.getAttribute('position')
      if(!q)return
      for(let k=0;k<(o.isInstancedMesh?o.count:1);k++)for(let i=0;i<q.count;i++){
        v.fromBufferAttribute(q,i)
        if(o.isInstancedMesh){o.getMatrixAt(k,m);v.applyMatrix4(m)}
        near=Math.min(near,((v.z-p.z)*p.dx-(v.x-p.x)*p.dz)*c.layoutSign(st.d)*s);vertices++
      }
    })
    assert.ok(near>18&&near<Math.abs(front),near.toFixed(2))
    assert.ok(size.y>9&&size.y<19,size.y.toFixed(2))
    seen.push([vertices,size.x,size.z])
  }
  assert.equal(seen[0][0],seen[1][0])
})
test('the name on every hall reads from the street and its board hangs over the doors',()=>{
  for(const code of streetHalls)for(const s of [1,-1]){
    const {faces,front}=box(code,1,s),out=f=>s*(f[2]-front)
    assert.ok(faces.some(f=>f[0]==='exterior'&&f[3]===s*Math.PI/2),code)
    const boards=faces.filter(f=>f[0]==='entrance')
    assert.equal(boards.length,code==='K420'?2:1)
    for(const f of boards)assert.ok(out(f)>.1&&out(f)<5&&f[3]===s*Math.PI/2)
  }
})
test('the jar of Icheon stands to the right of the name for someone facing the hall',()=>{
  for(const s of [1,-1]){
    const {faces,jars}=box('K417',1,s)
    assert.equal(jars.length,1)
    const name=faces.find(f=>f[0]==='exterior'&&f[3]===s*Math.PI/2)
    assert.ok(s*(jars[0][1]-name[1])>40)
  }
})
test('Samdong and Gyeonggi Gwangju keep their halls below the platforms and outside the deck',()=>{
  for(const [code,hall,r] of [['K412',samdongHall,10],['K413',gwangjuHall,12]])for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,'Kh',dir===1?0:db.Kh.stops.length-1,dir)
    const c=new Course(plan.line,dir,tracks),st=c.stations.find(s=>s.stop.code===code),mid=2,p=c.frame(st.d)
    const b=new Batch(c,{tile:{},has:()=>true,material:()=>new T.MeshBasicMaterial(),keep:x=>x,set(){}}),names=[]
    const face=b.face.bind(b)
    b.face=(key,...q)=>{if(key==='exterior')names.push([q[1],q[5]]);return face(key,...q)}
    hall(b,st,mid,r,{exterior:'exterior',entrance:'entrance',pylon:'pylon'},()=>{})
    b.finish()
    const v=new T.Vector3(),m=new T.Matrix4()
    b.group.traverse(o=>{
      const q=o.geometry?.getAttribute('position')
      if(!q)return
      for(let k=0;k<(o.isInstancedMesh?o.count:1);k++)for(let i=0;i<q.count;i++){
        v.fromBufferAttribute(q,i)
        if(o.isInstancedMesh){o.getMatrixAt(k,m);v.applyMatrix4(m)}
        const along=(v.x-p.x)*p.dx+(v.z-p.z)*p.dz,x=((v.z-p.z)*p.dx-(v.x-p.x)*p.dz)*c.layoutSign(st.d)
        // Nothing above the deck reaches in over the platforms.
        if(Math.abs(along)<20&&v.y-p.y>-.3)assert.ok(Math.abs(x-mid)>r-.75,`${code} ${x.toFixed(2)} ${(v.y-p.y).toFixed(2)}`)
      }
    })
    assert.equal(names.length,code==='K412'?2:1)
    for(const [x,yaw] of names)assert.equal(Math.sign(x-mid),Math.sign(yaw))
  }
})
