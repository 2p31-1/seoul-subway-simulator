import {test} from 'node:test'
import assert from 'node:assert/strict'
import {Euler,Texture,Vector3} from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure,seoulNetwork} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {crewWindow,koreanEye} from '../src/train/crew-window.ts'
import {signs} from '../src/scene/signs.ts'
import {fitStopGuide,stopGuideState,stopPlate} from '../src/scene/stop-guide.ts'

const network=seoulNetwork(db)
function run(code,dir){
  const {plan,tracks}=departure(db,code,dir===1?0:network[code].stops.length-1,dir)
  return new Course(plan.line,dir,tracks)
}

test('signed offset changes units and colour, then returns to green after door closure',()=>{
  const state=(m,open=0,elapsed=0)=>stopGuideState(m,open,elapsed,true)
  assert.equal(state(-20.01),undefined)
  assert.equal(stopGuideState(-180,0,0,false,205).distance,'')
  assert.equal(state(-20).word,'진입')
  assert.equal(state(-20).distance,'-20.0m')
  assert.equal(state(-3).distance,'-3.0m')
  assert.equal(state(-1).distance,'-1000')
  assert.equal(state(-.401).word,'미달')
  assert.equal(state(-.401,0,.6).dim,true)
  assert.equal(stopGuideState(-.6,0,.6,false).dim,false)
  assert.deepEqual(state(-.2),{word:'양호',distance:'-200',red:false,dim:false})
  assert.equal(state(-.4).word,'양호')
  assert.equal(state(.4).word,'양호')
  assert.equal(state(0,.2,.6).dim,true)
  assert.equal(state(0,.2).red,true)
  assert.equal(state(0).red,false)
  assert.deepEqual(state(.65),{word:'초과',distance:'+650',red:true,dim:false})
  assert.equal(state(1.251),undefined)
  assert.equal(state(Infinity),undefined)
})

test('Korail and city plates display the booked formation and distinct backgrounds',()=>{
  for(const [rail,count] of [[true,10],[false,8],[true,4],[false,6]]){
    const words=[],fills=[]
    const p={fillText(word){words.push(word)},fillRect(){fills.push(this.fillStyle)}}
    stopPlate(p,256,320,'구로',count,false,rail)
    assert.deepEqual(words,rail?['구로',String(count)]:[String(count)])
    assert.equal(fills[0],rail?'#008ecc':'#131618')
  }
})

for(const route of ['K1','K2','K5','K7','Kc','K1G','Ke'])for(const dir of [1,-1]){
  test(route+' '+dir+' places the plate on the ray through the leading side window',()=>{
    const c=run(route,dir),t=c.line.train
    const eye=koreanEye(t),glass=crewWindow(t)
    for(const st of c.stations){
      const side=c.doorSide(st),tip=st.d+c.halfTrain,body=c.coach(tip-t.length/2)
      const faces=[]
      fitStopGuide({course:c,box(){},pole(){},face(...args){faces.push(args)}},st,'plate','guide')
      const [,d,x,y,w,h,yaw]=faces[0]
      const disc=st.stop.code==='P144-1'
      assert.equal(Math.sign(x),st.side)
      assert.equal(yaw,-st.side*Math.PI/2)
      assert.ok(Math.abs(x)>st.edge)
      assert.ok(w<=.4&&h<=.5)
      const nearestDoor=tip-t.length/2-t.doors[0]+Math.max(1.96,t.doorWidth+.44)/2
      assert.ok(d-w/2>nearestDoor)
      const plate=c.place(d,x*c.layoutSign(d),y)
      const local=new Vector3(plate.x-body.x,plate.y-body.y,plate.z-body.z)
        .applyEuler(new Euler(-body.pitch,-body.yaw,-body.roll,'ZXY'))
      const k=(side*(t.width/2-.0575)-eye.x)/(local.x-eye.x)
      const point=eye.clone().lerp(local,k)
      assert.ok(Math.abs(point.z-glass.z)<.002,st.stop.name+' longitudinal')
      assert.ok(Math.abs(point.y-glass.y)<.002,st.stop.name+' vertical')
      if(disc){assert.equal(faces.length,1);continue}
      const [,at,lateral,,width,,angle]=faces[1]
      assert.ok(at>tip)
      assert.ok(Math.abs(lateral)-width*Math.cos(angle)/2>st.edge-.06)
      if(st.stop.code==='A05'||route==='K1G'&&st.stop.code==='140'){
        assert.ok(at>tip+4&&at<tip+6.6,'between unused screen doors')
      }
    }
  })
}

test('the Sillim board clears the leading passenger gate on both directions',()=>{
  for(const dir of [1,-1]){
    const c=run('Kn',dir),t=c.line.train
    for(const st of c.stations){
      const faces=[]
      fitStopGuide({course:c,box(){},face(...args){faces.push(args)}},st,'plate')
      const [,at,,,width]=faces[0]
      const door=st.d+c.halfTrain-t.length/2-t.doors[0]
      assert.ok(at-width/2>door+Math.max(1.96,t.doorWidth+.44)/2+.1)
    }
  }
})

test('display updates only at a change of text or flash phase and ignores through trains',()=>{
  const c=run('K7',1),st=c.stations.find(s=>s.stop.code==='728')
  const map=new Texture({width:320,height:248,getContext:()=>({fillRect(){},fillText(){}})})
  const kit={has:()=>true,material:()=>({map})}
  c.track.service={times:{[st.i]:{}}}
  const labels=signs(kit,c,st,network,[])
  labels.updateGuide(st.d,0,0)
  const count=map.version
  assert.ok(count>0)
  labels.updateGuide(st.d,0,.5)
  assert.equal(map.version,count)
  labels.updateGuide(st.d,1,.5)
  assert.equal(map.version,count+1)
  labels.updateGuide(Infinity,0,.5)
  assert.equal(map.version,count+2)
  delete c.track.service.times[st.i]
  labels.updateGuide(st.d,0,0)
  assert.equal(map.version,count+2)
})
