import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {MeshBasicMaterial} from 'three'
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {fitStation,fitting} from '../src/scene/stations/fitout.ts'
import {climb,slope} from '../src/scene/stations/seohyeon-wall.ts'
import {gapAt,proportions,sidingAt} from '../src/scene/way.ts'
import {Station} from '../src/scene/station.ts'

const labels={nameFor:()=>'name',exit:'exit',platform:'platform',led:'led',pole:'pole',farPole:'pole'}
// Vertices of every mesh in station coordinates: along, across and height.
function* corners(b,course,st){
  const o=course.frame(st.d)
  b.group.updateMatrixWorld(true)
  const meshes=[]
  b.group.traverse(m=>{if(m.isMesh)meshes.push(m)})
  for(const mesh of meshes){
    const e=mesh.geometry.attributes.position
    for(let i=0;i<(mesh.isInstancedMesh?mesh.count:1);i++){
      const m=mesh.isInstancedMesh?mesh.instanceMatrix.array.slice(i*16,i*16+16):mesh.matrixWorld.elements
      for(let j=0;j<e.count;j++){
        const x=e.getX(j),y=e.getY(j),z=e.getZ(j)
        const p=[0,1,2].map(k=>m[k]*x+m[k+4]*y+m[k+8]*z+m[k+12])
        const t=(p[0]-o.x)*o.dx+(p[2]-o.z)*o.dz,at=st.d+t
        if(at<0||at>course.length)continue
        const r=course.frame(at)
        yield [t,(r.dx*(p[2]-r.z)-r.dz*(p[0]-r.x))*course.layoutSign(at),p[1]-r.y]
      }
    }
  }
}
for(const [code,last,codes] of [
  ['Km',9,['G101','G102','G103','G104','G105','G106','G107','G108','G109']],
  ['Ke',13,['A01','A02','A03','A04','A042','A09','A10','A11']],
  ['Kg',15,['D04','D05','D06','D07','D08','D09','D10','D11','D12','D13','D14','D15','D16','D17','D18']],
  ['Ko',4,['X101','X102','X103','X105','X106']],['KoS',3,['X108','X109','X110','X111']],
  ['Kd',62,[...Array(22)].map((_,i)=>'K'+(211+i)).concat([...Array(14)].map((_,i)=>'K'+(234+i)),['K269','K270','K271','K272'])],
  ['Kh',11,['K409','K410','K411','K414']]
])for(const dir of [-1,1])test(code+' underground fit-out keeps the tracks and the aisles clear, direction '+dir,()=>{
  const {plan,tracks}=departure(db,code,dir>0?0:last,dir)
  const course=new Course(plan.line,dir,tracks),train=plan.line.train,f=train.floor-.026
  const found=course.stations.filter(st=>fitting(course,st))
  assert.deepEqual(found.map(st=>st.stop.code).sort(),codes)
  for(const st of found){
    const id=st.stop.code,gap=gapAt(course,st.d),w=st.width,e=st.edge
    const extra=st.siding==='inner'?sidingAt(course,st.d):0
    const aprons=extra?[{left:extra+e,right:-e,fence:0},{left:gap+e,right:gap-extra-e,fence:0}]:st.layout==='side'?[{left:-e-w,right:-e,fence:-1},{left:gap+e,right:gap+e+w,fence:1}]:
      gap>20?[{left:e,right:e+w,fence:0},{left:gap-e-w,right:gap-e,fence:0}]:[{left:e,right:gap-e,fence:0}]
    const wall=extra?extra-2.48:st.layout==='side'?-e-w:-2.48
    const mats=new Map(),kit={has:k=>mats.has(k),set:(k,m)=>mats.set(k,m),material:k=>{
      if(!mats.has(k))mats.set(k,new MeshBasicMaterial())
      return mats.get(k)
    }}
    const b=new Batch(course,kit),cased=[],pole=b.pole
    b.pole=(...p)=>{if(p[0]==='steel'&&p[5]===1.7)cased.push(p[2]);return pole.apply(b,p)}
    fitStation(b,st,fitting(course,st),aprons,labels,st.d-st.half,st.d+st.half,f,proportions(course).roof+.18,wall,gap-wall)
    b.finish()
    // Brushed casings only stand along the middle of the Terminal 1 island.
    assert.ok(id==='A10'?cased.length>4&&cased.every(x=>Math.abs(x-gap/2)<.1):!cased.length,id)
    const blocked=[]
    let count=0,past=0
    for(const [t,q,h] of corners(b,course,st)){
      count++
      past=Math.max(past,Math.abs(t)-st.half)
      assert.ok(Number.isFinite(q+h),id+' has a vertex without a position')
      for(const track of extra?[0,gap,extra,gap-extra]:[0,gap])if(Math.abs(q-track)<train.width/2&&h>.1&&h<3.8)blocked.push(['track',t.toFixed(1),q.toFixed(2),h.toFixed(2)])
      // Nothing stands in the first metre behind the screen doors.
      for(const {left,right,fence} of aprons)for(const [edge,s,open] of [[left,1,fence!==-1],[right,-1,fence!==1]]){
        const u=(q-edge)*s
        if(open&&u>.4&&u<1.3&&h>f+.12&&h<f+2.05&&Math.abs(t)<st.half-2)blocked.push(['aisle',t.toFixed(1),q.toFixed(2),h.toFixed(2)])
      }
    }
    assert.deepEqual(blocked.slice(0,3),[],id)
    // Closed walls run on past the platforms as far as the bored tunnel.
    if(code==='Kg')assert.ok(['D10','D12'].includes(id)?past>13.5&&past<14.5:past<2,id+' '+past)
    assert.ok(count>1000&&count<165000,id+' '+count)
  }
})

test('Nonhyeon on the Shinbundang line is one island between its two tracks',()=>{
  for(const dir of [-1,1]){
    const {plan,tracks}=departure(db,'Kg',dir>0?0:15,dir),course=new Course(plan.line,dir,tracks)
    const st=course.stations.find(s=>s.stop.code==='D05')
    assert.equal(st.layout,'island');assert.equal(st.side,1);assert.ok(gapAt(course,st.d)>11)
    assert.equal(course.stations.filter(s=>s.layout==='side').length,15)
  }
})

test('every fitted station is modelled as an enclosed platform, not as an open one',()=>{
  for(const code of ['Km','Ke']){
    const {plan,tracks}=departure(db,code,0,1),course=new Course(plan.line,1,tracks)
    for(const st of course.stations.filter(st=>fitting(course,st))){
      const m=new Station(course,{material:()=>({}),has:()=>true,ownSign(){},has:()=>true,tile:{tile:1.2}},st,{},null,{})
      assert.equal(m.outdoor,false,st.stop.code)
      // The fit-out lays its own ceiling from wall to wall.
      const ceilings=[]
      m.batch.sweep=(key,a,z,profile)=>{if(profile.every(([,y])=>y>m.floor+3))ceilings.push(key)}
      m.batch.finish=()=>{}
      for(const key of ['box','pole','rod','face','quad','wrap','pipe','block','add'])m.batch[key]=()=>{}
      m.platform()
      assert.ok(ceilings.length>0,st.stop.code+' has no ceiling')
    }
  }
})

test('Dongtan keeps the passing tracks between its platforms',()=>{
  const {plan,tracks}=departure(db,'KoS',0,1),c=new Course(plan.line,1,tracks)
  const st=c.stations.find(s=>s.stop.code==='X111')
  assert.equal(st.siding,'through')
  assert.ok(gapAt(c,st.d)>12)
})

test('columns between the tracks stay clear of all of them and carry plates on the older Bundang stations',()=>{
  for(const [code,start,id,plates,rows] of [['Kd',0,'K221',true,[2.15]],['Kd',0,'K245',false,[2.15]],['Kg',0,'D07',false,[1.93]],['KoS',0,'X111',false,[2.075,10.085]]]){
    const {plan,tracks}=departure(db,code,start,1),c=new Course(plan.line,1,tracks),st=c.stations.find(s=>s.stop.code===id)
    const boxes=[],faces=[],b=new Proxy({course:c},{get:(o,k)=>k in o?o[k]:(...p)=>{
      if(k==='box'||k==='pole')boxes.push([k,...p])
      if(k==='face')faces.push(p)
      return [0,0,0]
    }})
    const gap=gapAt(c,st.d),e=st.edge,w=st.width
    fitStation(b,st,fitting(c,st),[{left:-e-w,right:-e,fence:-1},{left:gap+e,right:gap+e+w,fence:1}],{...labels,disc:plates?['prev','next']:undefined},
      st.d-st.half,st.d+st.half,1.1,5,-e-w,gap+e+w)
    const shafts=boxes.filter(p=>p[1]==='cement'&&p[3]>-1&&p[3]<gap+1&&(p[0]==='pole'?p[6]>4:p[6]>4&&p[7]<2))
    assert.deepEqual([...new Set(shafts.map(p=>+p[3].toFixed(3)))].sort((a,b)=>a-b),rows,id)
    assert.ok(shafts.length>30*rows.length,id)
    const roads=st.siding==='through'?[0,4.15,gap-4.15,gap]:[0,gap]
    for(const p of shafts){
      const half=p[0]==='pole'?p[5]:p[5]/2
      for(const road of roads)assert.ok(Math.abs(p[3]-road)-half>=c.line.train.width/2+.2,id)
    }
    const signs=faces.filter(([k])=>k==='prev'||k==='next')
    assert.equal(signs.length>0,plates,id)
    // The reader stands across the track: the previous stop is on the left hand
    // of a platform to the right of the running direction.
    for(const [k,,x] of signs)assert.equal(k==='prev',(x>gap/2)===(c.layoutSign(st.d)>0),id)
  }
})
test('upright plates point the way the train on that side runs',()=>{
  const sheets={...labels,farPole:'farPole',column:{width:.86,height:1.16}}
  for(const dir of [-1,1]){
    const {plan,tracks}=departure(db,'Kd',dir>0?0:62,dir),c=new Course(plan.line,dir,tracks)
    for(const id of ['K217','K222','K232','K241','K246','K247','K269','K270','K271']){
      const st=c.stations.find(s=>s.stop.code===id),plates=[],ribs=[],placed=[]
      class Watch extends Batch{
        face(key,d,x,y,w,h,yaw,...rest){if(/ole$/.test(key)){plates.push([key,Math.sign(yaw)]);placed.push(d)}super.face(key,d,x,y,w,h,yaw,...rest)}
        sweep(key,a,z,points,color,...rest){if(color===0x9a9b99)ribs.push([a,z]);super.sweep(key,a,z,points,color,...rest)}
        wrap(key,d,x,y,r,h,yaw,...rest){if(/ole$/.test(key))plates.push([key,Math.sign(yaw)]);super.wrap(key,d,x,y,r,h,yaw,...rest)}
      }
      const mats=new Map(),kit={has:k=>mats.has(k),set:(k,m)=>mats.set(k,m),material:k=>mats.get(k)??mats.set(k,new MeshBasicMaterial()).get(k)}
      const b=new Watch(c,kit),gap=gapAt(c,st.d),w=st.width,e=st.edge,extra=st.siding==='inner'?sidingAt(c,st.d):0,f=c.line.train.floor-.026
      const aprons=extra?[{left:extra+e,right:-e,fence:0},{left:gap+e,right:gap-extra-e,fence:0}]:
        st.layout==='side'?[{left:-e-w,right:-e,fence:-1},{left:gap+e,right:gap+e+w,fence:1}]:[{left:e,right:gap-e,fence:0}]
      const wall=extra?extra-2.48:st.layout==='side'?-e-w:-2.48
      fitStation(b,st,fitting(c,st),aprons,sheets,st.d-st.half,st.d+st.half,f,proportions(c).roof+.18,wall,gap-wall)
      assert(plates.length,id)
      // Four stone ribs a side at Sungui and Sinpo, between the plates and short of the stairs.
      assert.equal(ribs.length,id==='K270'||id==='K271'?8:0,id)
      for(const [a,z] of ribs){
        assert(Math.max(Math.abs(a-st.d),Math.abs(z-st.d))<6,id)
        for(const d of placed)assert(d+.5<a||d-.5>z,id)
      }
      for(const [key,side] of plates)assert.equal(key,side===-st.side?'pole':'farPole',id+' '+dir)
    }
  }
})
test('wide Shinbundang platforms leave an aisle behind their columns, and Jeongja has columns only by the stairs',()=>{
  const wide=['D07','D08','D09','D10','D11','D14','D15','D16','D17']
  for(const dir of [-1,1]){
    const {plan,tracks}=departure(db,'Kg',dir>0?0:15,dir),c=new Course(plan.line,dir,tracks)
    for(const id of [...wide,'D12','D13']){
      const st=c.stations.find(s=>s.stop.code===id),fit=fitting(c,st),w=st.width,e=st.edge,gap=gapAt(c,st.d),shafts=[]
      assert.equal(w,wide.includes(id)?7.7:5.8,id)
      class Watch extends Batch{pole(key,d,x,y,r,h,...rest){if(r>.6&&h>2)shafts.push([d-st.d,x]);super.pole(key,d,x,y,r,h,...rest)}}
      const mats=new Map(),kit={has:k=>mats.has(k),set:(k,m)=>mats.set(k,m),material:k=>mats.get(k)??mats.set(k,new MeshBasicMaterial()).get(k)}
      fitStation(new Watch(c,kit),st,fit,[{left:-e-w,right:-e,fence:-1},{left:gap+e,right:gap+e+w,fence:1}],labels,
        st.d-st.half,st.d+st.half,c.line.train.floor-.026,proportions(c).roof+.18,-e-w,gap+e+w)
      assert.equal(shafts.length>0,id!=='D13',id)
      if(wide.includes(id))for(const [,x] of shafts)assert(Math.min(Math.abs(x+e+w),Math.abs(gap+e+w-x))-fit.columns.r>3,id)
      if(id==='D12')for(const [d] of shafts)assert(Math.abs(Math.abs(d)-19.6)<16,id+' '+d.toFixed(1))
    }
  }
})

test('every course of the stepped tiles of Seohyeon meets the one above it',()=>{
  for(const run of [climb,slope])for(let row=2;row<7;row++){
    const [low,high]=[row,row+1].map(k=>run.filter(r=>r[2]===k))
    assert.ok(low.some(p=>high.some(q=>Math.min(p[1],q[1])-Math.max(p[0],q[0])>.9)),'course '+row)
  }
})

test('screens and direction signs over the other track are those of the opposite direction',()=>{
  class Watch extends Batch{
    seen=[]
    face(key,d,x,...rest){this.seen.push([key,x]);return super.face(key,d,x,...rest)}
  }
  for(const [code,last,ids] of [['Kd',62,['K211','K218','K232','K269']],['Kg',15,['D07','D12','D13']],['Kh',11,['K409','K410','K411','K414']]])for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,code,dir>0?0:last,dir),c=new Course(plan.line,dir,tracks)
    for(const id of ids){
      const st=c.stations.find(s=>s.stop.code===id),fit=fitting(c,st)
      assert.ok(fit,id)
      const gap=gapAt(c,st.d),e=st.edge
      const kit={has:()=>true,set(){},material:()=>new MeshBasicMaterial()},b=new Watch(c,kit)
      const aprons=st.layout==='side'?[{left:-e-6,right:-e,fence:-1},{left:gap+e,right:gap+e+6,fence:1}]:[{left:e,right:gap-e,fence:0}]
      const wall=st.layout==='side'?-e-6:-2.6
      fitStation(b,st,fit,aprons,{...labels,farPlatform:'farPlatform',farLed:'farLed'},st.d-st.half,st.d+st.half,-.1,proportions(c).roof+.18,wall,gap-wall)
      const at=k=>b.seen.filter(q=>q[0]===k).map(q=>q[1])
      for(const k of ['led','platform'])assert.ok(at(k).every(x=>x<gap/2+.01),id+k+dir)
      for(const k of ['farLed','farPlatform'])assert.ok(at(k).every(x=>x>gap/2-.01),id+k+dir)
      assert.ok(at('led').length&&at('led').length===at('farLed').length,id+dir)
    }
  }
})
