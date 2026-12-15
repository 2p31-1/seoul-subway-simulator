import {test} from 'node:test'
import assert from 'node:assert/strict'
import * as T from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {trackSection} from '../src/scene/way.ts'
import {trackBed} from '../src/scene/ballast.ts'
import {Batch} from '../src/scene/geometry.ts'

const kit={has:()=>true,material:name=>Object.assign(new T.MeshStandardMaterial(),{name})}
const close=(a,b)=>assert.ok(Math.abs(a-b)<1e-6,`${a} should be ${b}`)
const frame=(d,roll)=>({x:0,y:0,z:-d,dx:0,dz:-1,yaw:0,roll,pitch:0})

test('Line 1 rail meshes measure 1435 mm inside at 14 mm depth in either direction',()=>{
  for(const dir of [-1,1]){
    const {plan,tracks}=departure(db,'K1',0,dir)
    const c=new Course(plan.line,dir,tracks)
    const d=Math.ceil(c.stations.find(s=>s.stop.name==='전곡').d/.625)*.625
    // Use the actual station layout. Move the test section to the origin
    // to avoid float32 rounding at 55 km and apply a known cant.
    const roll=.08*dir
    c.frame=at=>frame(at-d,roll)
    const b=trackSection(c,kit,d,d+.5)
    const mesh=name=>b.group.children.find(m=>m.material?.name===name)
    const local=p=>p.applyAxisAngle(new T.Vector3(0,0,1),-roll)
    const web=mesh('rail-web').geometry.attributes
    const profile=web.position
    assert.ok(web.color.getX(1)>web.color.getY(1)&&web.color.getY(1)>web.color.getZ(1))
    assert.ok(mesh('chrome').geometry.attributes.color.getY(2)>web.color.getY(1))
    const cuts=[]
    for(let i=1;i<profile.count;i++){
      const a=local(new T.Vector3().fromBufferAttribute(profile,i-1))
      const z=local(new T.Vector3().fromBufferAttribute(profile,i))
      if(a.z||z.z||(a.y+.014)*(z.y+.014)>=0)continue
      cuts.push(a.x+(-.014-a.y)*(z.x-a.x)/(z.y-a.y))
    }
    close(Math.min(...cuts.filter(x=>x>0)),.7175)
    close(Math.max(...cuts.filter(x=>x<0)),-.7175)
    const pads=mesh('rubber'),matrix=new T.Matrix4()
    for(let i=0;i<2;i++){
      pads.getMatrixAt(i,matrix)
      const p=local(new T.Vector3().setFromMatrixPosition(matrix))
      close(Math.abs(p.x),.751)
      close(p.y,-.155)
    }
    const tie=mesh('sleeper').geometry.attributes.position
    const waist=[],seats=[]
    for(let i=0;i<tie.count;i++)(tie.getX(i)===0?waist:seats).push(tie.getY(i))
    assert.ok(Math.max(...waist)<Math.max(...seats))
    b.dispose()
  }
})

test('loose ballast stays clear of sleepers and rail feet across streamed section boundaries',()=>{
  const roll=.073
  const course={line:{train:{code:'K1',gauge:1.435}},layoutSign:()=>-1,frame:d=>frame(d,roll)}
  function section(a,z){
    const b=new Batch(course,kit)
    trackBed(b,a,z,()=>0,true,1)
    b.finish()
    const lod=b.group.children.find(o=>o.isLOD),chips=lod.levels[0].object
    const clips=chips.children[0],matrix=new T.Matrix4(),positions=[]
    assert.equal(clips.count,4*(Math.ceil(z/.625)-Math.ceil(a/.625)))
    for(let i=0;i<chips.count;i++){
      chips.getMatrixAt(i,matrix)
      const p=new T.Vector3().setFromMatrixPosition(matrix).add(lod.position)
      p.applyAxisAngle(new T.Vector3(0,0,1),-roll)
      const x=Math.abs(p.x),d=-p.z
      const diameter=2*new T.Vector3().setFromMatrixScale(matrix).x
      assert.ok(d>=a&&d<z&&diameter>=.0224&&diameter<=.063)
      assert.ok(Math.abs(x-.751)>.1)
      if(x<1.27)assert.ok(Math.abs(d-Math.round(d/.625)*.625)>.16)
      positions.push([p.x,p.y,d])
    }
    const seats=clips.children[0]
    assert.equal(seats.count,clips.count)
    assert.equal(seats.instanceMatrix,clips.instanceMatrix)
    let released=false,seatsReleased=false
    clips.addEventListener('dispose',()=>{released=true})
    seats.addEventListener('dispose',()=>{seatsReleased=true})
    b.dispose()
    assert.ok(released&&seatsReleased)
    return positions
  }
  const all=section(-1.25,11.25),split=[...section(-1.25,3.233),...section(3.233,11.25)]
  assert.ok(all.length>300)
  assert.equal(all.length,split.length)
  // Splitting within one crib changes the draw order of its stones.
  const along=(a,b)=>a[2]-b[2]
  all.sort(along)
  split.sort(along)
  all.forEach((p,i)=>p.forEach((n,j)=>close(n,split[i][j])))
})

test('opposite Line 1 road has four clips per tie with the cast shoulders and insulators in one near mesh',()=>{
  const c={line:{train:{code:'K1',gauge:1.435}},layoutSign:()=>1,frame:d=>frame(d,0)}
  const b=new Batch(c,kit)
  trackBed(b,0,1.25,()=>4.3,false,1)
  b.finish()
  const lod=b.group.children.find(m=>m.isLOD)
  const clips=lod.levels[0].object.children[0]
  const seats=clips.children[0]
  assert.equal(clips.count,8)
  const rgb=seats.geometry.attributes.color
  assert.ok(rgb.getY(rgb.count-1)>rgb.getY(0))
  const m=new T.Matrix4()
  for(let i=0;i<clips.count;i++){
    clips.getMatrixAt(i,m)
    const heel=new T.Vector3(.102,-.136,0).applyMatrix4(m)
    const toe=new T.Vector3(.058,-.124,0).applyMatrix4(m)
    close(Math.abs(m.elements[12]),.751)
    close(Math.abs(heel.x-m.elements[12]),.102)
    close(Math.abs(toe.x-m.elements[12]),.058)
  }
  const camera=new T.PerspectiveCamera()
  camera.position.z=120
  camera.updateMatrixWorld()
  lod.update(camera)
  assert.equal(lod.levels[0].object.visible,false)
  b.dispose()
})

test('parallel Korean ballasted roads share a muted aggregate colour, UV scale and rail seats',()=>{
  for(const code of ['K1','K7','Ke']){
    const c={line:{train:{code,gauge:1.435}},layoutSign:()=>1,frame:d=>frame(d,0)}
    function road(x){
      const b=new Batch(c,kit)
      trackBed(b,0,2.5,()=>x,x===0,1)
      b.finish()
      const bed=b.group.children.find(m=>m.material?.name==='track-ballast')
      const {color,uv}=bed.geometry.attributes
      const stones=b.group.children.find(m=>m.isLOD).levels[0].object
      assert.ok(stones.count>0)
      const clips=stones.children[0]
      assert.equal(clips.count,16)
      const shoulder=new T.Color().fromBufferAttribute(color,3)
      assert.ok(shoulder.r>shoulder.g&&shoulder.g>shoulder.b)
      assert.ok(shoulder.r<.50)
      b.dispose()
      return [color.array,uv.array,clips.instanceColor.array]
    }
    const primary=road(0)
    for(const offset of [-4.3,4.3,8.6])assert.deepEqual(road(offset),primary)
  }
})

test('ballast texture, weathering and tie shadows remain aligned across UV resets after 100 km',()=>{
  const course={layoutSign:()=>1,frame:d=>frame(d,0)}
  const seam=1000*103.75+.47
  function section(a,z){
    const b=new Batch(course,kit)
    trackBed(b,a,z,()=>0,false,1)
    b.finish()
    const uv=b.group.children[0].geometry.attributes.uv
    const result=[uv.getY(0),uv.getY(uv.count-1)]
    b.dispose()
    return result
  }
  const [,end]=section(seam-60,seam),[start]=section(seam,seam+60)
  assert.ok(Math.max(Math.abs(end),Math.abs(start))<32)
  close(end-start,25)
  assert.ok(Math.abs((end-start)*4.15/.625-166)<1e-5)
})

test('pale shoulders follow the Jeongok section on either road and in either direction',()=>{
  for(const dir of [1,-1]){
    const stations=[{stop:{code:'100-3'},d:0},{stop:{code:'100-2'},d:8500},{stop:{code:'100-1'},d:14000}]
    if(dir<0)stations.reverse()
    const c={dir,stations,line:{train:{code:'K1',gauge:1.435}},layoutSign:()=>dir,frame:d=>frame(d,.06)}
    function tones(south,road){
      const a=8500+dir*south
      const b=new Batch(c,kit)
      trackBed(b,a,a+1,()=>road,false,1)
      b.finish()
      const color=b.group.children.find(m=>m.material?.name==='track-ballast').geometry.attributes.color
      const shoulder=color.getY(3),centre=color.getY(9)
      close(shoulder,color.getY(15))
      b.dispose()
      return [shoulder,centre]
    }
    const north=tones(-4000,0),transition=tones(900,0),south=tones(3000,0)
    assert.deepEqual(north,tones(-4000,4.5))
    assert.ok(north[0]>transition[0]&&transition[0]>south[0])
    assert.ok(north[0]/north[1]>south[0]/south[1])
  }
})
