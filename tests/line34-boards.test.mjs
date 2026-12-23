import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure,seoulNetwork} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {signs} from '../src/scene/signs.ts'
import {koreanSigns} from '../src/scene/koreanSigns.ts'
import {hubBoard} from '../src/scene/stations/line34-boards.ts'
import {Batch} from '../src/scene/geometry.ts'
import {openStation} from '../src/scene/openStation.ts'
import {Station} from '../src/scene/station.ts'
import {gapAt} from '../src/scene/way.ts'

const net=seoulNetwork(db)
function mockGlobal(t,key,value){
  const old=Object.getOwnPropertyDescriptor(globalThis,key)
  t.after(()=>old?Object.defineProperty(globalThis,key,old):delete globalThis[key])
  globalThis[key]=value
}
function recorder(){
  const words=[],paths=[],scales=[]
  return new Proxy({words,paths,scales,createLinearGradient:()=>({addColorStop(){}}),
    fillText(value,x){words.push({value,x,hue:this.fillStyle})},
    fill(path){if(path)paths.push(path.d)},scale(x){scales.push(x)}
  },{get:(o,k)=>o[k]??(()=>{})})
}
const course=(route,dir)=>{
  const {plan,tracks}=departure(db,route,0,dir)
  return new Course(plan.line,dir,tracks)
}
const names=(line,code,dir)=>hubBoard(line,code,dir,'1')?.stops.map(s=>s.name)

test('Hub boards follow the photographed names and leave the metro section alone',()=>{
  const {K3,K4}=net
  assert.deepEqual(names(K3,'317',1),['불광','종로3가','교대','수서','오금'])
  assert.deepEqual(names(K3,'319',1),['구파발','교대','오금'])
  assert.deepEqual(names(K4,'444',-1),['사당','서울역','불암산'])
  assert.equal(names(K4,'443',-1),undefined)
  assert.deepEqual(names(K4,'453',-1),['초지','왕십리','불암산'])
  assert.deepEqual(names(K4,'456',-1),['정왕','왕십리','불암산'])
  assert.equal(hubBoard(K4,'444',-1,'2').number,'3')
  assert.equal(hubBoard(K3,'317',1,'2').number,undefined)
  assert.equal(names(K3,'320',1),undefined);assert.equal(names(K4,'434',-1),undefined)
  for(const line of [K3,K4])for(const {code} of line.stops)for(const dir of [-1,1])
    for(const s of hubBoard(line,code,dir,'1')?.stops??[])assert.ok(s.en&&s.code!==code,code)
})

test('The arrow on both faces of a hub board points at the train',t=>{
  mockGlobal(t,'Path2D',class{constructor(d){this.d=d}})
  mockGlobal(t,'document',{documentElement:{lang:'ko'},createElement:()=>({getContext:()=>recorder()})})
  for(const [route,code] of [['K3','313'],['K4','436'],['K4','441']])for(const dir of [-1,1]){
    const c=course(route,dir),st=c.stations.find(s=>s.stop.code===code),kit={sign(){},material:()=>({})}
    const labels=signs(kit,c,st,net,[])
    const plates=[]
    const batch=new Proxy({plate:(key,d,x,_y,_w,_h,yaw)=>plates.push({key,d,x,yaw})},{get:(o,k)=>o[k]??(()=>{})})
    Station.prototype.canopy.call({batch,st,labels,c,side:st.side,edge:st.edge,
      a:st.d-st.half,z:st.d+st.half,gap:gapAt(c,st.d),wall:-7.4,farWall:11.6,
      floor:1.1,y:4.9,palette:[0,0,0,0]})
    const list=plates.filter(p=>p.key.includes('hub-'))
    assert.ok(list.length>8,code+' '+list.length)
    assert.equal(list.length,plates.filter(p=>p.key.includes('hub-')||p.key===labels.platform).length)
    for(const {key,d,x,yaw} of list){
      const f=c.frame(d),near=labels.hubs.near.includes(key),axis=near?0:gapAt(c,d)
      const right=(near?labels.hubs.near:labels.hubs.far).indexOf(key)
      // Right of the reader is the local x axis of the plate.
      const turn=f.yaw+yaw*c.layoutSign(d),rx=Math.cos(turn),rz=-Math.sin(turn)
      const towards=(axis-x)*c.layoutSign(d)
      const dot=(-f.dz*rx+f.dx*rz)*towards
      assert.ok(Math.abs(axis-x)<4,code+' '+x)
      assert.equal(dot>0,right===1,[code,dir,key,x,yaw].join(' '))
    }
  }
})

test('Surface boards point at the train as well',t=>{
  mockGlobal(t,'Path2D',class{constructor(d){this.d=d}})
  mockGlobal(t,'document',{documentElement:{lang:'ko'},createElement:()=>({getContext:()=>recorder()})})
  for(const [route,code] of [['K3','319'],['K4','446'],['K4','444'],['K4','448'],['K4','455']])for(const dir of [-1,1]){
    const c=course(route,dir),st=c.stations.find(s=>s.stop.code===code),s=st.side
    const labels=signs({sign(){},material:()=>({})},c,st,net,[]),faces=[]
    assert.equal(labels.hubs.far,undefined)
    const b=new Batch(c,new Proxy({material:()=>({}),has:()=>false},{get:(o,k)=>o[k]??(()=>{})}))
    b.face=(...args)=>faces.push(args)
    const apron=s>0?{left:st.edge,right:st.edge+6,fence:s}:{left:-st.edge-6,right:-st.edge,fence:s}
    openStation(b,st,[apron],labels,c.line.train.floor-.026,gapAt(c,st.d),()=>{})
    const list=faces.filter(([key])=>key.includes('hub-'))
    assert.ok(list.length>4,code+' '+list.length)
    assert.ok(!faces.some(([key])=>key===labels.platform))
    for(const [key,d,x,,,,yaw] of list){
      const f=c.frame(d),turn=f.yaw+yaw*c.layoutSign(d)
      const dot=(-f.dz*Math.cos(turn)-f.dx*Math.sin(turn))*-x*c.layoutSign(d)
      assert.equal(dot>0,labels.hubs.near.indexOf(key)===1,[code,dir,key,x,yaw].join(' '))
    }
  }
})

test('The Korail name board has one hooked blade and a faded previous stop',t=>{
  mockGlobal(t,'Path2D',class{constructor(d){this.d=d}})
  const line=net.K4,i=line.stops.findIndex(s=>s.code==='448')
  const paint=(side,prev,next)=>{
    const ctx=recorder()
    koreanSigns(line,{stop:line.stops[i],outside:true},[]).board(ctx,side,prev,next)
    return ctx
  }
  for(const side of [-1,1]){
    const ctx=paint(side,line.stops[i-1],line.stops[i+1]),at=v=>ctx.words.find(w=>w.value===v)
    assert.deepEqual(ctx.scales,[side]);assert.equal(ctx.paths.length,1);assert.match(ctx.paths[0],/L672 270/)
    assert.equal(Math.sign(at(line.stops[i+1].name).x-768),side)
    assert.notEqual(at(line.stops[i-1].name).hue,at(line.stops[i+1].name).hue)
  }
  // Nothing to point at beyond the last stop.
  assert.doesNotMatch(paint(1,line.stops[i-1],undefined).paths[0],/270/)
})
