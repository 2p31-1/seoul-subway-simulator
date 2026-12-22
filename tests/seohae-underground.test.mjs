import test from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import {platformExits} from '../src/scene/platform-access.ts'
import {seohaeUnderground} from '../src/scene/stations/seohae-underground.ts'

function build(dir,island=false){
  const {plan,tracks}=departure(db,'Ki',dir===1?0:db.Ki.stops.length-1,dir)
  const c=new Course(plan.line,dir,tracks)
  return c.stations.filter(st=>seohaeUnderground(c,st)&&(st.stop.code==='S14')===island).map(st=>{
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
const posts=['S13','S15','S20','S22','S24']
for(const dir of [1,-1]){
  const all=build(dir)
  test('the underground side platforms of the Seohae Line share one fit-out, direction '+dir,()=>{
    assert.equal(all.length,14)
    for(const {st,model,boxes,poles,faces} of all){
      const id=st.stop.code
      assert.equal(poles.some(p=>p[4]>.5)||boxes.some(p=>p[4]===.92&&p[6]===.92),posts.includes(id),id)
      for(const [i,p] of model.aprons.entries()){
        const boards=faces.filter(([key,,x,,w])=>w===4.4&&x>p.left&&x<p.right)
        assert.equal(boards.length,4,id)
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
      for(const e of exits)assert.ok(Math.abs(Math.abs((e.d??e.start??e.bottom)-st.d)-25)<16,st.stop.code)
    }
  })
}

test('Wonjong has two islands without posts, each with its own name boards and clear edges',()=>{
  for(const dir of [1,-1]){
    const [{c,st,model,boxes,poles,faces}]=build(dir,true),f=model.floor
    assert.equal(model.aprons.length,2)
    assert.ok(!poles.some(p=>p[4]>.2))
    for(const [i,p] of model.aprons.entries()){
      const boards=faces.filter(([key,,x,,w])=>w===2.3&&x>p.left&&x<p.right)
      assert.equal(boards.length,8)
      // The arrow turns over between the two faces of an island.
      const mid=(p.left+p.right)/2
      assert.ok(boards.every(([key,,x])=>key===model.labels.nameFor(i===1,(x>mid)===(i===0))))
      for(const [key,d,x,y,w,h] of boxes){
        if(x<p.left||x>p.right||y+h/2<f+.03||y-h/2>f+2.1||w>p.right-p.left-.1)continue
        assert.ok(x-w/2>p.left+1.9&&x+w/2<p.right-1.9,key+' '+(d-st.d))
      }
    }
    const exits=platformExits(c,st)
    assert.ok(exits.length>=2)
  }
})
