import test from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import {platformExits} from '../src/scene/platform-access.ts'
import {incheon2Underground} from '../src/scene/stations/incheon2-underground.ts'

function build(dir){
  const {plan,tracks}=departure(db,'Kb',dir===1?0:db.Kb.stops.length-1,dir)
  const c=new Course(plan.line,dir,tracks)
  return c.stations.filter(st=>incheon2Underground(c,st)).map(st=>{
    const kit={material:()=>({}),has:()=>true,ownSign(){},tile:{tile:1.2}}
    const model=new Station(c,kit,st,{},null,{}),b=model.batch
    const boxes=[],poles=[],faces=[],sweeps=[],quads=[]
    const box=b.box.bind(b);b.add=()=>{};b.rod=()=>{}
    b.box=(...a)=>{boxes.push(a);box(...a)}
    b.pole=(...a)=>poles.push(a)
    b.face=(...a)=>faces.push(a)
    b.sweep=(...a)=>sweeps.push(a)
    b.quad=(...a)=>quads.push(a)
    model.platform();model.furniture();model.canopy()
    b.registerExits(st,model.gap,model.aprons)
    return {c,st,model,boxes,poles,faces,sweeps,quads}
  })
}
for(const dir of [1,-1]){
  const all=build(dir)
  test('every underground stop of Incheon Line 2 has the common fit-out, direction '+dir,()=>{
    assert.equal(all.length,22)
    for(const {st,model,poles,faces} of all){
      const id=st.stop.code
      // Posts stand at two stations only, clear of the doors and the wall.
      const posts=poles.filter(p=>p[4]>.5)
      assert.equal(posts.length>0,['I211','I221'].includes(id),id)
      // No hanging board runs into one of them.
      for(const [,d,x,,r] of posts)for(const [key,at,mid,,w,h,yaw] of faces){
        if(Math.abs(Math.sin(yaw))>.5||w<1.9)continue
        assert.ok(Math.abs(d-at)>r||Math.abs(x-mid)>r+w/2,id+' '+key+' in a post')
      }
      for(const [,,x] of posts)assert.ok(model.aprons.some(p=>x-.6>p.left+.9&&x+.6<p.right||x+.6<p.right-.9&&x-.6>p.left),id)
      // Each platform shows its own direction on the name boards.
      for(const [i,p] of model.aprons.entries()){
        const boards=faces.filter(([key,,x,,w,h])=>w===1.74&&h===.98&&x>p.left&&x<p.right)
        assert.equal(boards.length,2,id)
        assert.ok(boards.every(([key])=>key===model.labels.nameFor(i===1)),id)
      }
    }
  })
  test('fittings leave the doors and the train clear, direction '+dir,()=>{
    for(const {st,model,boxes,poles,sweeps} of all){
      const [near,far]=model.aprons,f=model.floor,axis=model.gap/2
      const inside=(x,w)=>x+w/2<=near.right-.045||x-w/2>=far.left+.045
      for(const [key,d,x,y,w,h] of boxes){
        if(y+h/2<f+.03||y-h/2>f+4.4)continue
        // The wall between the tracks keeps away from both trains.
        if(Math.abs(x-axis)<.3){
          assert.ok(axis-Math.abs(x-axis)-w/2-model.t.width/2>.3,st.stop.code+' wall')
          continue
        }
        assert.ok(inside(x,w),st.stop.code+' '+key+' '+(d-st.d).toFixed(2)+' '+x.toFixed(2)+' '+y.toFixed(2))
        // A metre behind the doors stays free up to head height.
        if(y-h/2<f+2.1&&key!=='granite'&&key!=='bumps'&&key!=='rubber')
          assert.ok(x+w/2<near.right-1.3||x-w/2>far.left+1.3,st.stop.code+' aisle '+key+' '+(d-st.d).toFixed(2))
      }
      for(const s of sweeps)assert.ok(s[1]>=model.a-.01&&s[2]<=model.z+.01,st.stop.code)
      assert.ok(poles.every(([,d])=>d>model.a&&d<model.z))
    }
  })
  test('the middle stairs lead up from the platform, direction '+dir,()=>{
    for(const {c,st,model} of all){
      const out=platformExits(c,st)
      assert.ok(out.length>=1,st.stop.code)
      for(const e of out){
        assert.equal(Math.sign(e.x),c.doorSide(st))
        assert.ok(e.endY>model.floor+4,st.stop.code)
        assert.ok(Math.abs(e.d-st.d)<13)
      }
    }
  })
}
