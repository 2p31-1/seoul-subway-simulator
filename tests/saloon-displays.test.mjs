import {test} from 'node:test'
import assert from 'node:assert/strict'
import {registerHooks} from 'node:module'
import {getTrainSpec} from '../src/train/fleet.ts'
import {CoachMesh,loop,monitor} from '../src/train/geometry.ts'
import {placard,screen} from '../src/train/printing.ts'
import {lightRailProfile,saloonProfile} from '../src/train/saloon-profile.ts'
import {individualEndBay} from '../src/train/seoul-saloon.ts'

// The shell still imports a few modules by extensionless Vite paths.
const hooks=registerHooks({resolve(specifier,context,next){
  const local=context.parentURL?.endsWith('.ts')&&/^\.\.?\/[^.]+$/.test(specifier)
  return next(local?specifier+'.ts':specifier,context)
}})
const {carSpace,sidesAndDoors}=await import('../src/train/shell.ts')
const {passengerSpace}=await import('../src/train/interior.ts')
hooks.deregister()

function capture(code,cab=false,reverse=false,car){
  const spec=getTrainSpec(code),mesh=new CoachMesh(true,false,reverse)
  const space=carSpace(spec,cab)
  const labels=[],straps=[]
  const sticker=mesh.sticker.bind(mesh),tube=mesh.tube.bind(mesh)
  mesh.sticker=(mat,rect,surface,x,y,width,height)=>{
    assert.ok(rect,code+' undefined artwork')
    const [l,h,z]=surface(x,y)
    labels.push({mat,rect,l,h,z,width,height})
    sticker(mat,rect,surface,x,y,width,height)
  }
  mesh.tube=(mat,colour,vertices,...rest)=>{
    if(mat===loop)straps.push(vertices[0])
    tube(mat,colour,vertices,...rest)
  }
  sidesAndDoors(mesh,spec,space,cab,reverse)
  passengerSpace(mesh,spec,space,cab)
  if(car!==undefined)individualEndBay(mesh,spec,space,car)
  const group=mesh.build({},code)
  assert.ok(group.children.length<=4,code)
  for(const part of group.children){
    for(const key of ['position','normal','uv'])assert.ok(part.geometry.attributes[key].array.every(Number.isFinite),code+' '+key)
    part.geometry.dispose()
  }
  return {spec,labels,straps,count:key=>labels.filter(x=>x.rect===key).length}
}

test('GTX-A has ten wide displays and a separate LED strip at each gangway',()=>{
  const {labels,spec,count}=capture('Ko')
  assert.ok(Math.abs(saloonProfile(spec).pitch*7-3.784)<1e-6)
  const lcd=labels.filter(x=>x.mat===monitor&&Math.abs(x.width)>.85&&x.height>.2)
  const led=labels.filter(x=>x.mat===monitor&&Math.abs(x.width)>.85&&x.height<.15)
  assert.equal(lcd.length,10)
  assert.equal(led.length,2)
  assert.equal(lcd.filter(x=>spec.doors.includes(x.z)).length,6)
  assert.ok(lcd.every(x=>Math.abs(Math.abs(x.width/x.height)-3)<.02))
  assert.equal(count(placard.maternityFloor),2)
})

test('GTX-A end bays complement 28 regular seats per coach for 296 places in total',()=>{
  let seats=0
  for(let car=0;car<8;car++){
    const {spec,labels}=capture('Ko',car===0||car===7,car===7,car)
    const inside=labels.filter(x=>Math.abs(Math.abs(x.l)-spec.width/2+.125)<.01)
    const banks=inside.filter(x=>x.rect===placard.accessBar).length
    assert.equal(banks,[1,3,4,4,4,4,3,1][car])
    assert.equal(inside.filter(x=>x.rect===placard.access).length,banks===4?0:1)
    seats+=4*saloonProfile(spec).count+3*banks
  }
  assert.equal(seats,296)
})

test('Only cars 1, 4, 7 and 10 of line 3 have a charging bank by the wheelchair position',()=>{
  const spec=getTrainSpec('K3'),cars=[]
  for(let i=0;i<spec.count;i++){
    const bay=new CoachMesh(true)
    const sockets=[]
    bay.rod=(mat,col,a)=>{if(col===0x4db69d)sockets.push(a)}
    individualEndBay(bay,spec,carSpace(spec,i===0||i===9),i)
    if(sockets.length)cars.push(i+1)
    assert.equal(sockets.length,i%3===0?4:0)
    assert.ok(sockets.every(([x,y,z])=>x<0&&y>spec.floor&&z>spec.doors.at(-1)))
  }
  assert.deepEqual(cars,[1,4,7,10])
})

test('Line 9 panoramic maps span the refurbished doorway without a centre mullion',()=>{
  const {labels,spec,count}=capture('K9')
  const panels=labels.filter(x=>x.rect===screen.travel)
  assert.equal(panels.length,8)
  assert.equal(count(screen.doorLcd),0)
  assert.equal(count(screen.doorAd),0)
  assert.ok(panels.every(x=>spec.doors.includes(x.z)&&Math.abs(Math.abs(x.width/x.height)-32/9)<.001))
  for(const car of [labels,capture('K9',true,true).labels]){
    for(let n=1;n<=8;n++){
      const [plate]=car.filter(x=>x.rect===placard['door9_'+n])
      const side=n%2?1:-1
      assert.equal(Math.sign(plate.l),side)
      assert.ok(Math.abs(plate.z-spec.doors[Math.floor((n-1)/2)]-side*.325)<.01)
    }
  }
})

test('Incheon 2 has 32 straps, a shorter reach at eight positions, and four pairs of screens',()=>{
  const {spec,straps,count}=capture('Kb',true)
  assert.equal(spec.length*spec.count,34.4)
  assert.equal(spec.doors.length,3)
  assert.equal(straps.length,32)
  assert.equal(straps.filter(p=>p[1]<spec.floor+1.69).length,8)
  assert.equal(count(screen.doorLcd),4)
  assert.equal(count(screen.doorAd),4)
  assert.equal(count(placard.strip),2)
})

test('KORAIL maps, Seohae and Shinbundang doorway LCDs alternate by doorway',()=>{
  const main=capture('Kc')
  assert.equal(main.count(placard.strip),4)
  assert.equal(main.count(placard.metroStrip),4)
  for(const code of ['Ki','Kg']){
    const {count}=capture(code,true,true)
    assert.equal(count(screen.doorLcd),4,code)
    assert.equal(count(screen.doorAd),code==='Ki'?4:1,code)
    assert.equal(count(placard.strip)+count(placard.metroStrip),4,code)
  }
})

test('Light rail uses the correct end display instead of suspended aisle screens',()=>{
  for(const [code,rect,overDoors] of [
    ['Kj',screen.travel,0],['Kk',screen.travel,0],['Kl',screen.doorAd,4],
    ['Km',screen.doorLcd,4],['Kn',screen.doorAd,4],['Kp',screen.doorLcd,0]
  ]){
    const {labels,spec}=capture(code,true)
    const plan=lightRailProfile(code)
    assert.ok(plan.pitch*plan.count<spec.doors[1]-spec.doors[0]-spec.doorWidth,code)
    const ends=labels.filter(x=>x.rect===rect&&Math.abs(x.l)<.001)
    assert.equal(ends.length,2,code)
    assert.ok(ends.every(x=>Math.abs(x.z)>spec.length/2-2.5),code)
    assert.equal(labels.filter(x=>x.rect===screen.doorLcd&&Math.abs(x.l)>.5).length,overDoors,code)
  }
})
