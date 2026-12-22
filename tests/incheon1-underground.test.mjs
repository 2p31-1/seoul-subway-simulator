import test from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import {platformExits} from '../src/scene/platform-access.ts'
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
const bare=['I107','I108','I109','I113','I114','I115','I117','I119','I120','I121','I122','I123','I128','I131','I139']
for(const dir of [1,-1]){
  const all=build(dir)
  test('all underground stops of Incheon Line 1 have their own fit-out, direction '+dir,()=>{
    assert.equal(all.length,31)
    for(const {st,model,boxes,poles,faces,quads} of all){
      const id=st.stop.code
      const columns=poles.some(p=>p[4]>.5)||quads.some(q=>q[0]==='square-tile')||boxes.some(p=>p[4]===1&&p[6]===1)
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
    for(const {c,st} of all){
      const exits=platformExits(c,st)
      assert.ok(exits.length>=2,st.stop.code+' '+exits.length)
      for(const e of exits)assert.ok(Math.abs(Math.abs((e.d??e.start??e.bottom)-st.d)-36)<16,st.stop.code)
    }
  })
}
