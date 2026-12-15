import test from 'node:test'
import assert from 'node:assert/strict'
import {Box3,DoubleSide,Line3,MeshStandardMaterial,Raycaster,Vector3} from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {Batch} from '../src/scene/geometry.ts'
import {openStation,stationDoors} from '../src/scene/openStation.ts'
import {gapAt} from '../src/scene/way.ts'
import {vergeLand} from '../src/scene/verge.ts'
import {jayangRampRows,ttukseomRoadLevel} from '../src/scene/ttukseom.ts'

const signs={
  exterior:'Jayang',pole:'near pole',farPole:'far pole',platform:'near destination',farPlatform:'far destination',
  header:'near PSD',farHeader:'far PSD',led:'departures',map:'network',exit:'neighbourhood 1/4',farExit:'riverside 2/3',operator:'operator'
}

function model(dir){
  const {plan,tracks}=departure(db,'K7',dir===1?0:db.K7.stops.length-1,dir)
  const c=new Course(plan.line,dir,tracks),st=c.stations.find(s=>s.stop.code==='728')
  const gap=gapAt(c,st.d),f=c.line.train.floor-.026
  const material=new MeshStandardMaterial({side:DoubleSide})
  const ownedSigns=new Set()
  const b=new Batch(c,{
    material:()=>material,has:()=>true,
    ownSign:key=>ownedSigns.add(key),dropSign:key=>ownedSigns.delete(key)
  })
  const faces=[],poles=[],slabs=[],quads=[],placed=[]
  vergeLand.set(c,{ground:(x,z)=>z>3870?10:14})
  for(const [key,samples] of [['face',faces],['pole',poles],['box',slabs],['quad',quads],['place',placed]]){
    const draw=b[key].bind(b)
    b[key]=(...args)=>{samples.push(args);draw(...args)}
  }
  openStation(b,st,[],signs,f,gap,()=>{})
  return {b,st,c,gap,f,faces,poles,slabs,quads,placed,material,ownedSigns}
}

for(const dir of [1,-1]){
  test('Jayang '+dir+' serves two separate exit groups and faces both platforms',()=>{
    const {b,st,c,f,gap,faces,poles,slabs,quads,placed,material,ownedSigns}=model(dir)
    const labels=name=>faces.filter(s=>s[0]===name)
    for(const name of [signs.platform,signs.farPlatform,signs.exit,signs.farExit]){
      assert.ok(labels(name).length,name)
    }
    for(const [,d,x,y] of labels(signs.exit))assert.ok((d-st.d)*dir<0&&y>f+2&&Math.abs(x-gap/2)>4)
    for(const [,d,x,y] of labels(signs.farExit))assert.ok((d-st.d)*dir>0&&y>f+2&&Math.abs(x-gap/2)>4)
    for(const name of [signs.pole,signs.farPole]){
      const plates=placed.filter(p=>p[1]===name)
      assert.ok(plates.length>=8)
      for(const [mesh,,d,x,y,,,,,yaw] of plates){
        assert.ok(name===signs.pole?x<0&&yaw>0:x>gap&&yaw<0)
        assert.ok(Math.abs(d-st.d)<st.half&&y>f+1&&y<f+2.4)
        const p=mesh.attributes.position
        for(let i=0;i<p.count;i++)assert.ok(Math.abs(Math.hypot(p.getX(i),p.getZ(i))-.606)<1e-6)
      }
    }
    assert.equal(labels(signs.exterior).length,4)
    for(const n of [1,2,3,4]){
      const key='Jayang entrance '+n
      assert.equal(labels(key).length,4)
      assert.ok(ownedSigns.has(key))
      for(const [,d,x,y] of labels(key)){
        const p=b.coord(d,x,y)
        assert.equal((d-st.d)*dir>0,n===2||n===3)
        assert.ok(Math.abs(p.y-vergeLand.get(c).ground(p.x,p.z)-3.99)<.05)
      }
    }
    assert.ok(poles.filter(([key,,,,r,h])=>key==='paint'&&r>.52&&h>4).length>=30)
    const drive=[[7793.65,3846.44],[7805.05,3850.42],[7827.6,3858.61],[7834.76,3861.14],[7852.42,3874.44]]
      .map(([x,z])=>new Vector3(x,0,z))
    for(const [key,d,x,y,r,h] of poles){
      if(key!=='column'||b.frame(d).y+y-h/2>=21.95)continue
      const p=b.coord(d,x,y-h/2)
      assert.ok(p.y<vergeLand.get(c).ground(p.x,p.z)+.01)
      assert.ok(Math.abs(d-st.d)>18,'leave Gangbyeonbuk-ro clear')
      p.y=0
      for(let i=1;i<drive.length;i++){
        const line=new Line3(drive[i-1],drive[i])
        assert.ok(line.closestPointToPoint(p,true,new Vector3()).distanceTo(p)>3.15+r,'pier in park driveway')
      }
    }
    for(const [key,d,x,y,w,h] of slabs){
      if(Math.abs(d-st.d)>st.half||y-h/2>=c.line.train.wire||y+h/2<0)continue
      for(const axis of [0,gap])assert.ok(Math.abs(x-axis)-w/2>1.50,key+' crosses running gauge '+[d-st.d,x,y,w,h])
    }
    // Exit 3 is tucked under the west platform. Neither a transfer beam
    // nor the hall floor may run through the stairs as they climb into it.
    const exit3=slabs.filter(([key,d,x,y,w,h])=>key==='base'&&(d-st.d)*dir>55&&
      Math.abs((x-gap/2)*dir+11.2)<.01&&w>4&&h>.3&&y<0)
    assert.ok(exit3.length>40)
    for(const [,d,x,y,,h] of exit3){
      const tread=y+h/2
      for(const [key,s,u,z,w,v,l] of slabs){
        if(Math.abs(s-d)>=l/2||Math.abs(u-x)>w/2+1.25||z+v/2<tread+.05)continue
        assert.ok(z-v/2>tread+2,key+' obstructs exit 3 at '+(d-st.d))
      }
      for(const [key,s,u,z,r,v] of poles){
        if(z+v/2<tread+.05||z-v/2>tread+2)continue
        const clearance=Math.hypot(s-d,Math.max(0,Math.abs(u-x)-1.25))
        assert.ok(clearance>r,key+' obstructs exit 3 at '+(d-st.d))
      }
    }
    const link=quads.filter(([key,...pts])=>key==='base'&&pts.slice(0,4).some(p=>p.distanceTo(new Vector3(7797.6,22.03,3849.9))<2.2))
    assert.ok(link.length>=3,'gallery deck and both stringers must reach the J-Bug cap')
    b.finish()
    const bounds=new Box3().setFromObject(b.group)
    assert.ok(bounds.min.y<10&&bounds.max.y>49&&bounds.max.y<52,'ramp lights stand about 7 m above the deck')
    // At the curved southeast corner a straight wall used to disappear
    // behind the slab. The curtain wall should be the first surface hit.
    const at=st.d+dir*81
    const eye=b.coord(at,gap/2+dir*18,-.15)
    const inward=b.coord(at,gap/2,-.15).sub(eye).normalize()
    const [hit]=new Raycaster(eye,inward,0,8).intersectObject(b.group)
    assert.ok(hit&&Math.abs(hit.distance-7.016)<.04,'exposed deck at the southeast corner')
    assert.ok(b.group.children.length<55)
    let triangles=0
    b.group.traverse(mesh=>{
      if(mesh.geometry)triangles+=mesh.geometry.index.count*(mesh.count??1)/3
    })
    assert.ok(triangles<110000,'station detail budget')
    b.dispose()
    assert.equal(ownedSigns.size,0)
    material.dispose()
  })

  test('Jayang '+dir+' has white PSD trim with a platform-side station header',()=>{
    const {b,st,f,faces,material}=model(dir)
    const sweeps=[]
    b.sweep=(...args)=>sweeps.push(args)
    stationDoors(b,signs,[st.d],-st.edge,-1,f,1.5,0x747f00,st.d-3,st.d+3)
    assert.ok(sweeps.some(s=>s[4]===0xf3f4f3))
    assert.ok(sweeps.some(s=>s[4]===0x717d27))
    const header=faces.filter(p=>p[0]===signs.header)
    assert.equal(header.length,1)
    assert.ok(header[0][2]<-st.edge-.2)
    b.dispose()
    material.dispose()
  })
}

test('Jayang north turnaround stays above the trains and matches the elevated loop endpoint',()=>{
  const rows=jayangRampRows(),c={line:{code:'K7'}}
  assert.ok(rows.length>50)
  const level=(row,j)=>ttukseomRoadLevel(c,row,row[j],row[j+1])
  for(let i=0;i<rows.length;i++){
    const r=rows[i],length=Math.hypot(r[2]-r[0],r[3]-r[1])
    assert.ok(length>1&&length<2.8)
    assert.ok(Math.min(level(r,0),level(r,2))>36)
    assert.ok(Math.abs(level(r,2)-level(r,0))<length*.055)
    if(i){
      assert.deepEqual(r.slice(0,2),rows[i-1].slice(2,4))
      assert.equal(level(r,0),level(rows[i-1],2))
    }
  }
  const last=rows.at(-1)
  assert.deepEqual(last.slice(2,4),[7806.68,3909.62])
  assert.ok(Math.abs(level(last,2)-44.1)<1e-6)
})
