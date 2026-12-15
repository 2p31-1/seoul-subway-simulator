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
  const layers=[],labels=[[],[],[]],bars=[]
  let offset=0
  const ctx={
    save(){layers.push(offset)},restore(){offset=layers.pop()},
    translate(x){offset+=x},
    beginPath(){},rect(){},clip(){},moveTo(){},lineTo(){},arc(){},fill(){},stroke(){},
    fillText(str,x,y){
      const u=x+offset
      assert.ok(u>0&&u<1024&&y>0&&y<340)
      labels[u<340?0:u<684?1:2].push(str)
    },
    fillRect(x,y,w,h){
      assert.ok(x+offset>=0&&x+offset+w<=1024&&y+h>=0&&y+h<=340)
      if(h<0)bars.push(-h)
    }
  }
  airportDisplay(ctx,train,speed,110,notch,left,right,'영종',speed===0,brakes)
  assert.equal(layers.length,0)
  return {labels,bars}
}

test('AREX door side, speed, notch and per-car pressures follow the simulation',()=>{
  const brakes=new BrakeBlend(train)
  const idle=draw(0,0,0,1,brakes)
  assert.ok(idle.labels[1].includes('오른쪽 열림'))
  assert.ok(idle.labels[0].includes('차량 '+train.number))
  assert.equal(idle.bars.length,train.count)
  brakes.update(.1,.7,70,false,true)
  const braking=draw(70,-5,0,0,brakes)
  assert.equal(braking.bars.length,train.count+brakes.cars.filter(car=>car.bc>0).length)
  assert.ok(braking.labels[1].includes('닫힘'))
  for(const labels of braking.labels){
    assert.ok(labels.includes('70')&&labels.includes('B5'))
    assert.ok(!labels.includes('열림'))
  }
  for(const car of brakes.cars)for(const pressure of [car.mr,car.bc]){
    const value=String(Math.round(pressure))
    assert.ok(braking.labels[0].includes(value)&&braking.labels[2].includes(value))
  }
  assert.ok(draw(0,0,1,0).labels[1].includes('왼쪽 열림'))
  assert.ok(draw(111,-9,0,0).labels[1].includes('초과'))
})
