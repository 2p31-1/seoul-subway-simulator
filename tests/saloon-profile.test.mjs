import {test} from 'node:test'
import assert from 'node:assert/strict'
import {getTrainSpec} from '../src/train/fleet.ts'
import {CoachMesh} from '../src/train/geometry.ts'
import {gangwayLed} from '../src/train/lcd.ts'
import {placard,screen} from '../src/train/printing.ts'
import {maternitySeat,mouldedSeat,saloonProfile,doorMonitor,hasLongBench,lightRailProfile,passengerSeat} from '../src/train/saloon-profile.ts'
import {seoulSaloon} from '../src/train/seoul-saloon.ts'

const plans=[
  ['K2','rotem',7],['K2S','rotem',7],['K2D','moulded',6],
  ['K3','moulded',6],['K4','moulded',6],['K6','stainless',7],
  ['K7','stainless',7],['K8','stainless',7],['K9','nine',7],
  ['Kc','regional',7],['Kd','legacy',7],['Kf','regional',7],['Kh','regional',7]
]

test('Seat pitch, dividers and two designated places stay clear of the four doorways',()=>{
  for(const [code,trim,count] of plans){
    const f=getTrainSpec(code),plan=saloonProfile(f)
    assert.equal(plan.trim,trim,code)
    assert.equal(plan.count,count,code)
    const locations=[]
    for(const s of [-1,1])for(let bay=1;bay<f.doors.length;bay++){
      const mid=(f.doors[bay]+f.doors[bay-1])/2
      assert.ok((f.doors[bay]-f.doors[bay-1]-f.doorWidth-count*plan.pitch)/2>.08,code)
      for(let j=0;j<count;j++)if(maternitySeat(plan,s,mid,j))locations.push([s,mid,j])
    }
    assert.equal(locations.length,2,code)
    assert.ok(locations.every(([,mid,j])=>mid===0&&(j===0||j===count-1)),code)
  }
})

test('Door and gangway displays are selected by the actual cab numbers on line two',()=>{
  for(const number of ['2017','2517','2058','2558','2045','2545']){
    const f={code:'K2',number}
    const newer=number.endsWith('45')
    assert.equal(doorMonitor(f),newer)
    assert.equal(gangwayLed(f.code,number),newer)
    assert.equal(saloonProfile(f).count,newer?6:7)
  }
  assert.equal(doorMonitor(getTrainSpec('K5')),true)
  assert.equal(saloonProfile(getTrainSpec('K5')),undefined,'Line five retains the Woojin interior')
  assert.equal(saloonProfile(getTrainSpec('G')),undefined)
})

test('Line 3 reserves two wider 510 mm shells without shifting the middle four seats',()=>{
  const f=getTrainSpec('K3')
  const seats=Array.from({length:6},(_,n)=>mouldedSeat(f,1,0,n))
  assert.deepEqual(seats.map(s=>Math.round(s.pitch*1000)),[510,480,480,480,480,510])
  for(let i=1;i<seats.length;i++){
    const a=seats[i-1],b=seats[i]
    assert.ok(Math.abs(b.z-a.z-(a.pitch+b.pitch)/2)<1e-5)
  }
  assert.equal(mouldedSeat(f,-1,0,0).pitch,.48)
})

test('Sitting in a reversed cab avoids the grab poles, standing ledges and transverse bays',()=>{
  for(const code of [...plans.map(p=>p[0]),'K1','Kb','Ka','Ko','Kj','Kk','Kl','Km','Kn','Kp']){
    const f=getTrainSpec(code),bench=saloonProfile(f)??lightRailProfile(code)
    for(const car of [0,f.count-1])for(const preferred of [-1,1]){
      const {side,z}=passengerSeat(f,car,preferred)
      const next=f.doors.findIndex(d=>d>z)
      assert.ok(next>0,code)
      const mid=(f.doors[next]+f.doors[next-1])/2
      const index=(z-mid)/bench.pitch+(bench.count-1)/2
      assert.ok(hasLongBench(f.code,side,mid,car===f.count-1),code)
      assert.ok(Math.abs(index-Math.round(index))<.001,code)
      assert.ok(f.doors.every(d=>Math.abs(d-z)>1),code)
    }
  }
})

test('Aisle screens have two separate faces or leave the sight line clear for door screens',()=>{
  for(const [code,trim] of plans){
    const f=getTrainSpec(code),mesh=new CoachMesh(true)
    const labels=[],sticker=mesh.sticker.bind(mesh)
    mesh.sticker=(finish,rect,surface,x,y,w,h)=>{
      assert.ok(rect,'undefined artwork in '+code)
      labels.push({rect,aspect:Math.abs(w/h)})
      sticker(finish,rect,surface,x,y,w,h)
    }
    seoulSaloon(mesh,f,{half:f.width/2,ceiling:f.floor+2.265,cabBack:-9.734,back:9.784},false)
    const matching=key=>labels.filter(x=>x.rect===key)
    const aisle=['rotem','regional','legacy'].includes(trim)
    assert.equal(doorMonitor(f),!aisle,code)
    assert.equal(matching(screen.doorLcd).length,aisle?4:0,code)
    assert.equal(matching(screen.doorAd).length,aisle?4:0,code)
    const target=trim==='rotem'?4/3:16/9
    for(const {aspect} of matching(screen.doorLcd))assert.ok(Math.abs(aspect-target)<.02,code)
    for(const key of [placard.maternity,placard.maternityFloor])assert.equal(matching(key).length,2,code)
    const group=mesh.build({},code)
    assert.ok(group.children.length<=4)
    for(const part of group.children){
      const p=part.geometry.attributes.position
      assert.ok(p.array.every(Number.isFinite),part.name)
      part.geometry.dispose()
    }
  }
})
