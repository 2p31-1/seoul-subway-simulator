import test from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import {platformExits} from '../src/scene/platform-access.ts'
import {gapAt,sideRoads,sidingAt} from '../src/scene/way.ts'
import {incheon1Underground} from '../src/scene/stations/incheon1-underground.ts'

function build(dir){
  const {plan,tracks}=departure(db,'Ka',dir===1?0:db.Ka.stops.length-1,dir)
  const c=new Course(plan.line,dir,tracks)
  return c.stations.filter(st=>incheon1Underground(c,st)).map(st=>{
    const kit={material:()=>({}),has:()=>true,ownSign(){},tile:{tile:1.2}}
    const model=new Station(c,kit,st,{},null,{}),b=model.batch
    const boxes=[],poles=[],faces=[],quads=[]
    const box=b.box.bind(b);b.add=()=>{};b.rod=()=>{};b.sweep=()=>{}
    b.box=(...a)=>{boxes.push(a);box(...a)}
    b.pole=(...a)=>poles.push(a)
    b.face=(...a)=>faces.push(a)
    b.quad=(...a)=>quads.push(a)
    model.platform();model.furniture();model.canopy()
    b.registerExits(st,model.gap,model.aprons)
    return {c,st,model,boxes,poles,faces,quads}
  })
}
const isles=['I112','I116','I129','I132','I138']
const bare=['I107','I108','I109','I113','I114','I115','I117','I119','I120','I121','I122','I123','I128','I131','I139']
for(const dir of [1,-1]){
  const every=build(dir),all=every.filter(p=>p.st.layout==='side'),middle=every.filter(p=>p.st.layout==='island')
  test('all underground stops of Incheon Line 1 have their own fit-out, direction '+dir,()=>{
    assert.equal(all.length,26)
    assert.deepEqual(middle.map(p=>p.st.stop.code).sort(),isles)
    for(const {st,model,boxes,poles,faces,quads} of all){
      const id=st.stop.code
      const columns=poles.some(p=>p[4]>.5)||quads.some(q=>q[0]==='square-tile'||q[0]==='mosaic-tile')||boxes.some(p=>p[4]===p[6]&&p[4]>.9&&p[4]<=1&&p[5]>3)
      assert.equal(columns,!bare.includes(id),id)
      const plaque=model.labels.plaque
      assert.equal(plaque.height>plaque.width,Number(id.slice(1))>=112&&Number(id.slice(1))<=132,id)
      for(const [i,p] of model.aprons.entries()){
        const boards=faces.filter(([key,,x,,w,h])=>w===plaque.width&&h===plaque.height&&x>p.left&&x<p.right)
        assert.equal(boards.length,5,id)
        assert.ok(boards.every(([key])=>key===model.labels.nameFor(i===1)),id)
      }
    }
  })
  test('fittings keep the doors, the aisle and both trains clear, direction '+dir,()=>{
    for(const {st,model,boxes,poles} of all){
      const [near,far]=model.aprons,f=model.floor,axis=model.gap/2
      for(const [key,d,x,y,w,h] of boxes){
        if(y+h/2<f+.03||y-h/2>f+4.4)continue
        const name=st.stop.code+' '+key+' '+(d-st.d).toFixed(2)+' '+x.toFixed(2)+' '+y.toFixed(2)
        if(Math.abs(x-axis)<.3){
          assert.ok(axis-Math.abs(x-axis)-w/2-model.t.width/2>.3,name)
          continue
        }
        assert.ok(x+w/2<=near.right-.045||x-w/2>=far.left+.045,name)
        if(y-h/2<f+2.1&&!['granite','bumps','rubber'].includes(key))
          assert.ok(x+w/2<near.right-1.3||x-w/2>far.left+1.3,name)
      }
      for(const [,d,x,,r] of poles)if(r>.5)
        assert.ok(x+r<near.right-2.6&&x-r>near.left+.5||x-r>far.left+2.6&&x+r<far.right-.5,st.stop.code)
    }
  })
  test('each platform has two banks of steps that passengers use, direction '+dir,()=>{
    for(const {c,st} of every){
      const exits=platformExits(c,st)
      assert.ok(exits.length>=2,st.stop.code+' '+exits.length)
      for(const e of exits)assert.ok(Math.abs(Math.abs((e.d??e.start??e.bottom)-st.d)-36)<16,st.stop.code)
    }
  })
  test('islands keep posts, stairs and boards along the middle, direction '+dir,()=>{
    for(const {c,st,model,boxes,poles,faces} of middle){
      const id=st.stop.code,f=model.floor,paired=st.siding==='middle'
      assert.equal(paired,id==='I112'||id==='I138',id)
      assert.equal(model.aprons.length,paired?2:1,id)
      const roads=paired?[0,sidingAt(c,st.d),gapAt(c,st.d)]:[0,gapAt(c,st.d)]
      for(const [i,p] of model.aprons.entries()){
        const mid=(p.left+p.right)/2
        assert.ok(p.right-p.left>7&&p.right-p.left<11,id+' '+(p.right-p.left))
        // Both edges lie at the same distance from a road.
        assert.ok(Math.abs(p.left-st.edge-roads[i])<.02&&Math.abs(p.right+st.edge-roads[i+1])<.02,id)
        for(const [,,x,,r] of poles)if(r>.5&&x>p.left&&x<p.right)assert.ok(Math.abs(x-mid)<.01,id)
        for(const [key,d,x,y,w,h] of boxes){
          if(x<p.left||x>p.right||y+h/2<f+.03||y-h/2>f+2.1||w>p.right-p.left-.1)continue
          assert.ok(x-w/2>p.left+1.8&&x+w/2<p.right-1.8,id+' '+key+' '+(d-st.d))
        }
        const boards=faces.filter(([,,x,y,,h])=>h===(id==='I138'?.882:1.9)&&x>p.left&&x<p.right)
        assert.equal(boards.length,8,id)
        // The arrow to the next stop points along the way the train leaves.
        const keys=x=>new Set(boards.filter(q=>(q[2]>mid)===x).map(q=>q[0]))
        assert.deepEqual([...keys(false)],[paired?model.labels.nameFor(!!i,i===1):model.labels.nameFor(false)],id)
        assert.deepEqual([...keys(true)],[paired?model.labels.nameFor(!!i,i===0):model.labels.nameFor(true)],id)
      }
      // The eastern platform of Dongmak is out of use: posts, no doors.
      const beyond=poles.filter(([,,x,,r])=>r>.5&&(x<-5||x>gapAt(c,st.d)+5))
      assert.equal(beyond.length>0,id==='I132',id)
      assert.ok(beyond.every(p=>(p[2]>0)===(dir>0)),id)
      if(paired)for(const s of [-1,1]){
        const d=st.d+s*(st.half+190),[u,v]=sideRoads(c,d)
        assert.ok(Math.abs(u)<.05&&Math.abs(v-gapAt(c,d))<.05,id)
      }
    }
  })
}
