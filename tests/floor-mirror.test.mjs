import {test} from 'node:test'
import assert from 'node:assert/strict'
import * as T from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure,seoulNetwork} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import {Batch} from '../src/scene/geometry.ts'
import {mirrorLamp,mirrorLamps,mirrorFittings,floorMirror} from '../src/scene/floor-mirror.ts'
import {airy} from '../src/scene/shells.ts'

const net=seoulNetwork(db),kit={material:k=>({name:k}),has:()=>true,ownSign(){},sign(){},tile:{tile:1.2}}
const course=(yaw=0,side=1)=>({layoutSign:()=>side,frame:d=>({x:Math.sin(-yaw)*d,y:0,z:-Math.cos(yaw)*d,dx:-Math.sin(yaw),dz:-Math.cos(yaw),yaw}),line:{code:'K5'}})
const plates=b=>{
  const found=[]
  for(const m of b.finish().group.children){
    if(!m.isInstancedMesh||m.material.name!==floorMirror)continue
    for(let i=0;i<m.count;i++){
      const at=new T.Matrix4(),c=new T.Color();m.getMatrixAt(i,at);m.getColorAt(i,c);const e=at.elements
      found.push({at,strength:Math.floor(c.r/10),height:c.r%10,low:c.g,high:c.b,wide:Math.hypot(e[0],e[1],e[2]),long:Math.hypot(e[4],e[5],e[6]),ahead:Math.floor(Math.hypot(e[8],e[9],e[10]))/10,back:Math.hypot(e[8],e[9],e[10])%1*100,along:new T.Vector3(e[4],e[5],e[6]).normalize(),
        across:new T.Vector3(e[0],e[1],e[2]).normalize(),centre:new T.Vector3(e[12],e[13],e[14])})
    }
  }
  return found
}
test('a plate carries the outline, height and floor of its lamp, whichever way the line runs',()=>{
  for(const yaw of [0,.7,-2])for(const side of [1,-1]){
    const c=course(yaw,side),b=new Batch(c,kit)
    mirrorLamp(b,20,3,1.1,.6,1.2,2.8,1.7,7,2,4,9)
    const right=b.coord(20,7,1.1),left=b.coord(20,1.7,1.1),[p]=plates(b)
    assert.ok(Math.abs(p.height-2.8)<1e-5&&p.strength===2);assert.ok(Math.abs(p.wide-.6)<1e-6&&Math.abs(p.long-1.2)<1e-6&&Math.abs(p.ahead-9)<1e-5&&Math.abs(p.back-4)<.02)
    // Ahead is where the distance grows.
    assert.ok(b.coord(24,3,1.1).sub(p.centre).setY(0).normalize().dot(p.along)>.99,yaw+' '+side)
    // The two limits count from the lamp along the plate's own axis.
    for(const q of [left,right]){
      const s=q.clone().sub(p.centre).setY(0).dot(p.across)
      assert.ok(Math.abs(s>0?s-p.high:-s-p.low)<1e-5,yaw+' '+side)
    }
    assert.ok(Math.abs(p.across.y)<1e-6)
  }
})
test('the image lies where a ray from the eye bounces off the floor to the lamp',()=>{
  // The same folding as in the vertex shader.
  for(const [ex,ey,ez,lx,lz,h] of [[0,1.6,0,2,-9,2.8],[4,1.2,3,-1,-30,3.4],[0,3,0,.5,-2,2.5]]){
    const fold=ey/(ey+h),x=ex+(lx-ex)*fold,z=ez+(lz-ez)*fold
    const down=new T.Vector3(x-ex,-ey,z-ez),up=down.clone().setY(ey),t=h/ey
    assert.ok(Math.hypot(x+up.x*t-lx,z+up.z*t-lz)<1e-9)
  }
})
test('twin tubes share a plate, long rows are cut and holes stay free',()=>{
  const b=new Batch(course(),kit),lamp=(d,x,w,l,y=4)=>({d,x,y,w,l}),floor=[{left:1,right:8}]
  mirrorLamps(b,[lamp(0,3,.07,1.2),lamp(0,3.14,.07,1.2),lamp(0,6,.2,100),lamp(5,12,.2,1.2),lamp(9,3,.2,1.2,2)],floor,1,3)
  const found=plates(b)
  assert.equal(found.length,1+12)
  assert.ok(found.some(p=>Math.abs(p.wide-.21)<1e-6))
  assert.ok(Math.abs(found.filter(p=>p.long>2).reduce((n,p)=>n+p.long,0)-100)<1e-3)
  const c=new Batch(course(),kit)
  mirrorLamps(c,[lamp(0,3,.2,1),lamp(4,3,.2,1),lamp(4,7,.2,1)],floor,1,3,[{from:-1,to:1,left:2,right:4}])
  assert.deepEqual(plates(c).map(p=>Math.round(p.back)).sort(),[3,60])
  // The walls at both ends of a hall hide the images beyond them.
  const h=new Batch(course(),kit)
  mirrorLamps(h,[lamp(4,3,.2,1)],[{left:1,right:8,a:2.5,z:11}],1,3)
  const [q]=plates(h)
  assert.ok(Math.abs(q.back-1.5)<.02&&Math.abs(q.ahead-7)<1e-5)
})
test('underground platforms mirror the lamps of their own ceilings, and nobody stands on them',()=>{
  assert.ok(airy.includes(floorMirror))
  for(const [route,names] of [['Ka',['검단호수공원']],['Kg',['양재시민의숲']],['K5',['여의나루']],['K7',['굴포천']],['K9',['사평','가양']],['Kd',['서울숲']],['K1',['종각']],['Ki',['시흥시청']]]){
    const {plan,tracks}=departure(db,route,0,1),c=new Course(plan.line,1,tracks)
    for(const st of c.stations.filter(s=>names.includes(s.stop.name))){
      const m=new Station(c,kit,st,{},null,{})
      m.platform();m.furniture();m.canopy();m.mirrorFloor();m.batch.finish()
      const batch=m.batch,found=[]
      for(const mesh of batch.group.children)if(mesh.isInstancedMesh&&mesh.material.name===floorMirror)found.push(mesh.count)
      assert.ok(found[0]>=40&&found[0]<900,st.stop.name+' '+found)
      assert.ok(!batch.group.children.some(q=>['reflection','glint'].includes(q.material.name)),st.stop.name)
    }
  }
})
test('no lamp is mirrored over stairs that lead down through the floor',()=>{
  let count=0
  for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,'K8',dir>0?0:net.K8.stops.length-1,dir),c=new Course(plan.line,dir,tracks),st=c.stations.find(s=>s.stop.code==='820')
    if(!st)continue
    const m=new Station(c,kit,st,{},null,{})
    m.platform();m.furniture();m.canopy();m.mirrorFloor();m.batch.finish()
    assert.ok(m.pits.length);count++
    for(const mesh of m.batch.group.children)if(mesh.isInstancedMesh&&mesh.material.name===floorMirror)for(let i=0;i<mesh.count;i++){
      const at=new T.Matrix4();mesh.getMatrixAt(i,at)
      const [x,,z]=at.elements.slice(12,15)
      for(const p of m.pits)for(let d=p.from;d<=p.to;d+=.25){const q=m.batch.coord(d,p.x,m.floor);assert.ok(Math.hypot(q.x-x,q.z-z)>.25,String(d))}
    }
  }
  assert.ok(count)
})
test('a lamp and its ring, and tubes set close together, make one image',()=>{
  const lamp=(d,x,w,l,y=3)=>({d,x,y,w,l}),count=(...p)=>mirrorFittings(p).length
  assert.equal(count(lamp(0,3,.21,.21),lamp(0,3,.14,.14,3.01)),1)
  assert.equal(count(lamp(0,3,1.31,.04),lamp(.2,3,1.31,.04)),1)
  assert.equal(count(lamp(1.95,3,1.31,.04),lamp(2.15,3,1.31,.04)),1)
  assert.equal(count(lamp(0,3,.04,1.2),lamp(0,3.15,.04,1.2)),1)
  const [q]=mirrorFittings([lamp(0,3,1.31,.04),lamp(.2,3,1.31,.04)])
  assert.ok(Math.abs(q.d-.1)<1e-9&&Math.abs(q.l-.24)<1e-9)
  // Spotlights half a metre apart, two rows, and lamps at two heights stay apart.
  assert.equal(count(lamp(0,3,.15,.15),lamp(.45,3,.15,.15)),2)
  assert.equal(count(lamp(0,3,.1,1.2),lamp(0,4,.1,1.2)),2)
  assert.equal(count(lamp(0,3,.2,.2),lamp(0,3,.1,.1,3.5)),2)
})
