import {test} from 'node:test'
import assert from 'node:assert/strict'
import {CoachMesh,monitor} from '../src/train/geometry.ts'
import {airportDesk} from '../src/train/airport-desk.ts'
import {airportDisplay,airportScreens} from '../src/train/airport-display.ts'
import {getTrainSpec} from '../src/train/fleet.ts'
import {BrakeBlend} from '../src/seoul/brake-blend.ts'

const train=getTrainSpec('Ke')

test('AREX cab has three separately mapped displays with a swept right TCMS',()=>{
  const mesh=new CoachMesh()
  const cards=[]
  mesh.card=(material,uv,...corners)=>{
    if(material===monitor)cards.push({uv,corners})
  }
  const seat=-.316
  airportDesk(mesh,seat,train.floor,-train.length/2)
  assert.equal(cards.length,3)
  let prevU=0,prevX=-Infinity
  for(const [i,{uv,corners}] of cards.entries()){
    assert.equal(uv,airportScreens[i])
    const [u,v,w,h]=uv
    assert.ok(u>prevU&&u+w<1024/1152&&v>0&&v+h<340/628)
    prevU=u+w
    const [tl,tr,br,bl]=corners
    assert.ok(tl[0]>prevX&&tr[0]>tl[0])
    assert.ok(tl[1]>bl[1]&&bl[2]>tl[2]&&br[2]>tr[2])
    assert.ok(bl[1]>train.floor+.725&&tl[1]<train.floor+1.07)
    if(i===1)assert.ok(tl[0]<seat&&seat<tr[0])
    if(i===2)assert.ok(tr[2]>tl[2]+.1)
    prevX=tr[0]
  }
})

// Record the locations of actual labels and bars, including the two translated pages.
function draw(speed,notch,left,right,brakes){
  const layers=[],labels=[[],[],[]],bars=[],fills=[]
  let offset=0,scale=1
  const ctx={
    save(){layers.push([offset,scale])},restore(){[offset,scale]=layers.pop()},
    translate(x){offset+=x*scale},scale(x){scale*=x},
    beginPath(){},rect(){},clip(){},moveTo(){},lineTo(){},arc(){},fill(){},stroke(){},roundRect(){},closePath(){},
    fillText(str,x){
      const u=x*scale+offset
      assert.ok(u>=0&&u<=1024)
      labels[u<340?0:u<684?1:2].push(str)
    },
    fillRect(x,y,w,h){
      const u=x*scale+offset
      assert.ok(u>=0&&u+w*scale<=1024+1e-9)
      if(h<0)bars.push(-h)
      fills.push([u<340?0:u<684?1:2,this.fillStyle,w])
    }
  }
  airportDisplay(ctx,{train,speed,limit:110,notch,left,right,next:'영종',destination:'서울역',number:'A2075',stopped:speed===0,remaining:640,now:32591,brakes})
  assert.equal(layers.length,0)
  return {labels,bars,open:fills.filter(([panel,c])=>panel===0&&c==='#8fc93a').length}
}

test('AREX door side, speed, notch and per-car pressures follow the simulation',()=>{
  const brakes=new BrakeBlend(train)
  const shut=draw(0,0,0,0,brakes).open
  // Each door of a side fills its own cell on the consist.
  assert.equal(draw(0,0,0,1,brakes).open-shut,train.count*train.doors.length)
  assert.equal(draw(0,0,1,1,brakes).open-shut,2*train.count*train.doors.length)
  const idle=draw(0,0,0,0,brakes)
  assert.ok(idle.labels[0].includes(train.number)&&idle.labels[0].includes('정차역  영종'))
  assert.equal(idle.bars.length,train.count)
  brakes.update(.1,.7,70,false,true)
  const braking=draw(70,-5,0,0,brakes)
  assert.equal(braking.bars.length,train.count+brakes.cars.filter(car=>car.bc>0).length)
  assert.equal(braking.labels[1].filter(s=>s==='70').length,1)
  assert.ok(braking.labels[1].includes('B5'))
  for(const panel of [0,2])assert.ok(braking.labels[panel].includes('70 km/h')&&braking.labels[panel].includes('63 %')&&braking.labels[panel].includes('A2075'))
  assert.ok(braking.labels[0].includes('다음역  영종'))
  for(const car of brakes.cars){
    assert.ok(braking.labels[2].includes(String(Math.round(car.mr)))&&braking.labels[2].includes(String(Math.round(car.bc))))
    if(car.bc>=.5)assert.ok(braking.labels[0].includes(String(Math.round(car.bc))))
  }
})
