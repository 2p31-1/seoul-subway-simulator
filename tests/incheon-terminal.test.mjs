import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {Batch} from '../src/scene/geometry.ts'
import {incheonStart,incheonTerminal} from '../src/scene/incheon-terminal.ts'
import {gapAt,trackSection} from '../src/scene/way.ts'

const kit={has:key=>key!=='Seoul foliage',material:key=>({name:key}),ownSign(){}}
const labels={korail:true,nameFor:()=>'name',operator:'korail',led:'led',pole:'pole',
  stop:'stop',exit:'exit',map:'map',header:'head',farHeader:'reverse'}
const byKey=(batch,key)=>batch.group.children.filter(m=>m.material?.name===key)
function instances(batch,key){
  const points=[]
  for(const mesh of byKey(batch,key)){
    const data=mesh.instanceMatrix.array
    for(let i=0;i<data.length;i+=16)points.push([data[i+12],data[i+14]])
  }
  return points
}

for(const dir of [1,-1]){
  const {plan,tracks}=departure(db,'K1',dir===1?63:64,dir)
  const c=new Course(plan.line,dir,tracks)
  const st=c.stations.find(s=>s.stop.code==='161')
  const gap=gapAt(c,st.d)
  const at=u=>st.d+dir*(u-(dir>0?0:64.3))
  const axis=q=>dir>0?q:gap-q
  const p=c.frame(at(80))
  const local=(x,z)=>[80+dir*((x-p.x)*p.dx+(z-p.z)*p.dz),axis((z-p.z)*p.dx-(x-p.x)*p.dz)]

  test('Incheon streamed track has three staggered buffers and no rails through the exit, dir '+dir,()=>{
    assert.equal(incheonStart(c),at(-197))
    const split=[at(-201),at(-130),at(118.2),at(149),at(182.5),at(214)].sort((a,b)=>a-b)
    const markers=[],ends=[0,0,0]
    for(let i=1;i<split.length;i++){
      const b=trackSection(c,kit,split[i-1],split[i])
      for(const point of instances(b,'buffer-marker'))markers.push(local(...point))
      for(const mesh of byKey(b,'chrome')){
        const pos=mesh.geometry.attributes.position
        for(let n=0;n<pos.count;n++){
          const [u,x]=local(pos.getX(n),pos.getZ(n))
          if(u<0)continue
          const road=x<gap/2?0:x<gap+2.16?1:2
          ends[road]=Math.max(ends[road],u)
        }
      }
    }
    assert.equal(markers.length,3)
    markers.sort((a,b)=>a[1]-b[1])
    for(const [i,x] of [0,gap,gap+4.32].entries()){
      const u=i?182.5:118.2
      assert.ok(Math.abs(markers[i][0]-u-.435)<.02)
      assert.ok(Math.abs(markers[i][1]-x)<.02)
      assert.ok(Math.abs(ends[i]-u-2.26)<.02)
    }
    assert.ok(Math.abs((markers[dir===1?0:1][0]-(dir===1?0:64.3))-c.halfTrain-18.635)<.02)
  })

  test('Incheon animates only the booked face of the shared island, dir '+dir,()=>{
    assert.equal(st.platform,dir>0?'1':'2')
    assert.ok(Math.abs(gap-st.edge*2-6.86)<.001)
    const batch=new Batch(c,kit),leaves=[new Batch(c,kit),new Batch(c,kit)],steps=new Batch(c,kit)
    incheonTerminal(batch,st,labels,c.line.train.floor-.026,gap,leaves,()=>{},steps)
    batch.finish()
    for(const i of [1,2,3])assert.equal(instances(batch,'incheon-plate-'+i).length,5)
    const train=c.line.train
    const doors=Array.from({length:train.count},(_,car)=>train.doors.map(dz=>
      st.d-c.halfTrain+train.length*(car+.5)-dz)).flat().sort((a,b)=>a-b)
    for(const [j,leaf] of leaves.entries()){
      leaf.finish()
      const panes=instances(leaf,'glass')
      assert.equal(panes.length,40)
      for(const [i,[x,z]] of panes.entries()){
        const frame=c.frame(doors[i])
        const along=(x-frame.x)*frame.dx+(z-frame.z)*frame.dz
        const lateral=(z-frame.z)*frame.dx-(x-frame.x)*frame.dz
        assert.ok(Math.abs(along-(j?1:-1)*.49)<.05)
        assert.ok(Math.abs(lateral-st.edge-.238)<.01)
      }
    }
    assert.ok(instances(steps.finish(),'steel').length>0)
  })
}
