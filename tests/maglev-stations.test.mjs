import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {MeshBasicMaterial,Vector3} from 'three'
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {maglevStation,maglevSteps,maglevStop} from '../src/scene/stations/maglev.ts'
import {PlatformBatch,platformExits,underpassDrop} from '../src/scene/platform-access.ts'
import {gapAt} from '../src/scene/way.ts'

const labels={name:'name',nameFor:()=>'name',exit:'exit',platform:'own-right',farPlatform:'own-left',backPlatform:'other-right',farBackPlatform:'other-left',led:'led',pole:'pole',exterior:'exterior',entrance:'entrance'}
for(const dir of [-1,1])test('airport maglev stations keep both guideways clear, direction '+dir,()=>{
  const {plan,tracks}=departure(db,'Kp',dir>0?0:5,dir)
  const course=new Course(plan.line,dir,tracks),train=plan.line.train
  assert.equal(course.stations.length,6)
  for(const st of course.stations){
    const code=st.stop.code,gap=gapAt(course,st.d),w=st.width,seen=new Set(),plain=new MeshBasicMaterial(),mats=new Map()
    assert.ok(maglevStop(course,st))
    const kit={has:k=>mats.has(k),set:(k,m)=>mats.set(k,m),material:k=>{seen.add(k);return mats.get(k)??plain}}
    const b=new Batch(course,kit),wells=[]
    // Terminal 1 has a single island between the two guideways.
    assert.equal(st.layout,code==='101'?'island':'side')
    if(code==='101')assert.ok(Math.abs(gap-13)<.2,gap)
    // The arrow on either face of the blue boards points to the nearer track.
    const face=b.face.bind(b),boards=[]
    b.face=(k,d,x,y,w,h,yaw=0)=>{
      if(/^o.*-/.test(k)){
        const middle=b.coord(d,x,0),near=code==='101'||Math.abs(x)<Math.abs(x-gap)
        const ahead=middle.clone().sub(b.coord(d-(yaw?-3:3),x,0)),track=b.coord(d,near?0:gap,0).sub(middle)
        assert.equal(k.endsWith('right'),ahead.x*track.z-ahead.z*track.x>0,code+' '+k)
        assert.equal(k.startsWith('own'),near,code+' '+k)
        boards.push(k)
      }
      face(k,d,x,y,w,h,yaw)
    }
    maglevStation({b,st,labels,gap,a:st.d-st.half,z:st.d+st.half,f:train.floor-.026,
      aprons:code==='101'?[{left:st.edge,right:gap-st.edge,fence:0}]:[{left:-st.edge-w,right:-st.edge,fence:-1},{left:gap+st.edge,right:gap+st.edge+w,fence:1}]},x=>wells.push(x))
    b.finish()
    assert.equal(new Set(boards).size,code==='101'?2:4,code)
    // 101 is level with its concourse. The others go down to theirs.
    assert.equal(wells.length,code==='101'?0:2)
    assert.equal(seen.has('entrance'),code!=='101')
    // The one-sided panes of the two lanterns are seen from below.
    if(code==='104'||code==='105'){
      let down=0,up=0
      b.group.updateMatrixWorld(true)
      b.group.traverse(mesh=>{
        if(!mesh.isMesh||mesh.material!==mats.get('arex-skylight'))return
        const e=mesh.geometry.attributes.position,index=mesh.geometry.index
        for(let i=0;i<(index?.count??e.count);i+=3){
          const [u,v,w]=[0,1,2].map(k=>new Vector3().fromBufferAttribute(e,index?index.getX(i+k):i+k).applyMatrix4(mesh.matrixWorld))
          const n=v.sub(u).cross(w.sub(u)).y
          if(n<-1e-5)down++
          else if(n>1e-5)up++
        }
      })
      assert.ok(down>100,down+' down, '+up+' up')
      assert.equal(up,0)
    }
    let count=0
    const p=new Vector3(),hits=[]
    b.group.updateMatrixWorld(true)
    b.group.traverse(mesh=>{
      if(!mesh.isMesh)return
      const e=mesh.geometry.attributes.position,n=mesh.isInstancedMesh?mesh.count:1
      count+=(mesh.geometry.index?.count??e.count)/3*n
      for(let i=0;i<n;i++){
        const m=mesh.isInstancedMesh?mesh.instanceMatrix.array.slice(i*16,i*16+16):mesh.matrixWorld.elements
        for(let j=0;j<e.count;j++){
          p.fromBufferAttribute(e,j)
          const x=m[0]*p.x+m[4]*p.y+m[8]*p.z+m[12],y=m[1]*p.x+m[5]*p.y+m[9]*p.z+m[13],z=m[2]*p.x+m[6]*p.y+m[10]*p.z+m[14]
          const o=course.frame(st.d),t=(x-o.x)*o.dx+(z-o.z)*o.dz
          if(Math.abs(t)>84||st.d+t<0||st.d+t>course.length)continue
          const r=course.frame(st.d+t),side=(r.dx*(z-r.z)-r.dz*(x-r.x))*course.layoutSign(st.d+t),h=y-r.y
          for(const track of [0,gapAt(course,st.d+t)])if(Math.abs(side-track)<train.width/2&&h>.1&&h<3.8)hits.push([t.toFixed(1),side.toFixed(2),h.toFixed(2)])
        }
      }
    })
    assert.deepEqual(hits.slice(0,3),[],code)
    assert.ok(count<60000,code+' '+count)
  }
})

test('the ways down from 102 to 106 are pairs of escalators that passengers can take',()=>{
  const {plan,tracks}=departure(db,'Kp',0,1)
  const course=new Course(plan.line,1,tracks),f=plan.line.train.floor-.026
  for(const st of course.stations.slice(1)){
    const gap=gapAt(course,st.d)
    const b=new PlatformBatch(course,{has:()=>true,set(){},material:()=>new MeshBasicMaterial()})
    const near=st.side>0?st.edge+st.width/2:-st.edge-st.width/2
    maglevSteps(b,st.d,near,f)
    b.registerExits(st,gap,[])
    const exits=platformExits(course,st)
    assert.equal(exits.length,2,st.stop.code)
    for(const e of exits){
      assert.equal(e.steps,38)
      assert.ok(Math.abs(e.endY-(f-underpassDrop))<.01,String(e.endY))
      assert.ok(Math.abs(e.d-(st.d-7))<.01&&Math.abs(e.endD-(st.d+6.3))<.01)
    }
  }
})
