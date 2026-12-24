import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure,seoulNetwork} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {signs} from '../src/scene/signs.ts'
import {koreanSigns} from '../src/scene/koreanSigns.ts'
import photographed from '../native/metal/src/port/data/hub-boards.json' with {type:'json'}
import {hubBoard,paintHubBoard} from '../src/scene/stations/line34-boards.ts'
import {Batch} from '../src/scene/geometry.ts'
import {openStation} from '../src/scene/openStation.ts'
import {Station} from '../src/scene/station.ts'
import {gapAt} from '../src/scene/way.ts'
import {linePlaque,stripReach,windowStrip} from '../src/scene/stations/line-plaques.ts'

const net=seoulNetwork(db)
function mockGlobal(t,key,value){
  const old=Object.getOwnPropertyDescriptor(globalThis,key)
  t.after(()=>old?Object.defineProperty(globalThis,key,old):delete globalThis[key])
  globalThis[key]=value
}
function recorder(){
  const words=[],paths=[],scales=[]
  return new Proxy({words,paths,scales,createLinearGradient:()=>({addColorStop(){}}),
    fillText(value,x,y,width){words.push({value,x,width,font:this.font,hue:this.fillStyle})},
    fill(path){if(path)paths.push(path.d)},scale(x){scales.push(x)}
  },{get:(o,k)=>o[k]??(()=>{})})
}
const course=(route,dir)=>{
  const {plan,tracks}=departure(db,route,0,dir)
  return new Course(plan.line,dir,tracks)
}
const names=(line,code,dir)=>hubBoard(line,code,dir,'1')?.stops.map(s=>s.name)

test('Hub boards follow the photographed names and fall back to the hubs ahead',()=>{
  const {K3,K4}=net,style=(line,code,dir)=>hubBoard(line,code,dir,'1').style
  assert.deepEqual(names(K3,'317',1),['불광','종로3가','교대','수서','오금'])
  assert.deepEqual(names(K3,'319',1),['구파발','교대','오금'])
  assert.deepEqual(names(K3,'323',-1),['불광','연신내','구파발','대화'])
  assert.deepEqual(names(K3,'328',-1),['불광','구파발','대화'])
  assert.deepEqual(names(K4,'428',1),['이촌','사당','금정','안산','오이도'])
  assert.deepEqual(names(K4,'444',-1),['사당','서울역','불암산'])
  assert.equal(names(K4,'443',-1),undefined)
  assert.deepEqual(names(K4,'453',-1),['초지','왕십리','불암산'])
  assert.deepEqual(['318','319'].map(c=>style(K3,c,1)),['blue','lit'])
  assert.deepEqual(['408','409','434','435'].map(c=>style(K4,c,-1)),['dark','lit','lit','blue'])
  assert.equal(hubBoard(K4,'444',-1,'2').number,'3')
  assert.equal(hubBoard(K3,'317',1,'2').number,undefined)
  assert.equal(hubBoard(net.K2,'222',1,'1'),undefined)
  const seen=new Set()
  for(const line of [K3,K4])line.stops.forEach(({code},here)=>{for(const dir of [-1,1]){
    const board=hubBoard(line,code,dir,'1'),last=here===(dir>0?line.stops.length-1:0)
    assert.equal(!board,last||code==='443',code+dir)
    if(!board)continue
    // Every hub lies ahead, nearest first, and photographed rows lose none.
    const at=board.stops.map(s=>line.stops.findIndex(x=>x.name===s.name)).filter(i=>i>=0)
    // The board at Wondang starts with the terminus.
    if(!board.tracks)at.forEach((i,k)=>assert.ok((i-(k?at[k-1]:here))*dir>0,code+dir))
    for(const s of board.stops)assert.ok(s.en,code)
    const key=line.code.slice(0,2)+'/'+code+(dir>0?'+':'-'),row=photographed.names[key]
    if(row){seen.add(key);assert.deepEqual(board.stops.map(s=>s.name),row)}
  }})
  assert.deepEqual([...seen].sort(),Object.keys(photographed.names).sort())
})

test('Names on a hub board stay on the board and clear of the roundel',t=>{
  mockGlobal(t,'Path2D',class{constructor(d){this.d=d}})
  for(const line of [net.K3,net.K4])for(const {code} of line.stops)for(const dir of [-1,1])for(const to of [-1,1]){
    const board=hubBoard(line,code,dir,'1'),ctx=recorder()
    if(!board)continue
    paintHubBoard(ctx,board,to)
    const xs=board.stops.map(s=>ctx.words.find(w=>w.value===s.name))
    for(const w of xs){
      assert.ok(w.x-w.width/2>10&&w.x+w.width/2<1270,code+dir+to)
      assert.ok(to>0?w.x+w.width/2<1090:w.x-w.width/2>190,code+dir+to)
      const size=+/(\d+(?:\.\d+)?)px/.exec(w.font)[1]
      assert.ok(size>=40,code+' '+size);assert.ok(size*w.value.length*.92<=w.width+1,[code,dir,w.value,size,w.width].join(' '))
    }
    const order=[...xs].sort((a,b)=>a.x-b.x).map(w=>w.value),near=board.stops.map(s=>s.name)
    assert.deepEqual(order,(board.style!=='lit'||board.night)&&to>0?near.reverse():near)
  }
})

test('The arrow on both faces of a hub board points at the train',t=>{
  mockGlobal(t,'Path2D',class{constructor(d){this.d=d}})
  mockGlobal(t,'document',{documentElement:{lang:'ko'},createElement:()=>({getContext:()=>recorder()})})
  for(const [route,code] of [['K3','313'],['K3','324'],['K3','341'],['K4','414'],['K4','428'],['K4','436'],['K4','441']])for(const dir of [-1,1]){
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
  for(const [route,code] of [['K3','319'],['K4','411'],['K4','431'],['K4','446'],['K4','444'],['K4','448'],['K4','455']])for(const dir of [-1,1]){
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

test('capsules stand on posts before the windows of raised stations',()=>{
  for(const code of ['409','410','412','431'])for(const dir of [1,-1]){
    const c=course('K4',dir),st=c.stations.find(s=>s.stop.code===code),plaque=linePlaque(c.line,st)
    assert.equal(st.outside,true)
    assert.equal(plaque.width,4.16,code)
    const labels={korail:false,ads:[],plaque,nameFor:()=>'name'}
    const b=new Batch(c,{material:()=>({}),has:()=>true,ownSign(){},tile:{tile:1.2}}),strips=[],feet=[],{box}=b
    b.box=function(k,d,x,y,w,h,l,...rest){if(k==='strip'&&Math.abs(l-4.16-2*stripReach(code))<1e-9)strips.push({x,y,w});if(w===.06&&h===1.84)feet.push(x);return box.call(this,k,d,x,y,w,h,l,...rest)}
    const apron={a:st.d-st.half,z:st.d+st.half,left:-7,right:-st.edge,fence:-1}
    openStation(b,st,[apron],labels,c.line.train.floor-.026,gapAt(c,st.d),()=>{})
    assert.ok(strips.length>=6,code+' '+strips.length)
    assert.equal(feet.length,code==='431'?0:strips.length*4)
    for(const {x} of strips)assert.ok(x>apron.left&&x<apron.left+.6,code)
  }
  assert.equal(windowStrip('K4','411'),undefined)
})
