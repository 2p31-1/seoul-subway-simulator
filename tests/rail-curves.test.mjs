import {test} from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {getGaebong} from '../src/scene/gyeongin-station.ts'
import {fairRails,joinExpressLeg} from '../src/seoul/rail-curves.ts'

function pair(key,dir){
  const {plan,tracks}=departure(db,key,dir===1?0:db[key].stops.length-1,dir)
  return [false,true].map(smoothCurves=>new Course(plan.line,dir,tracks,{smoothCurves}))
}
// Metres of track where curvature changes faster than 1/8000 m^-2.
function sharp(c){
  let length=0
  for(let d=20;d<c.length-20;d+=2)if(Math.abs(c.curvature(d+10)-c.curvature(d-10))/20>1/8000)length+=2
  return length
}
// Straight chords through a road that is straight, bends and is straight again.
function polygon(radius,angle,chord){
  const points=[[-400,0]]
  let [x,z]=[0,0],yaw=0
  points.push([x,z])
  const n=Math.round(radius*angle/chord)
  for(let i=0;i<n;i++){
    const t=angle/n,l=2*radius*Math.sin(t/2)
    yaw+=t/2;x+=l*Math.cos(yaw);z+=l*Math.sin(yaw);yaw+=t/2
    points.push([x,z])
  }
  points.push([x+400*Math.cos(yaw),z+400*Math.sin(yaw)])
  const X=[],Z=[]
  let from=0
  for(let i=1,d=0;i<points.length;i++){
    const [a,b]=points[i-1],[u,v]=points[i],l=Math.hypot(u-a,v-b)
    for(;d<=from+l;d+=2){const f=(d-from)/l;X.push(a+(u-a)*f);Z.push(b+(v-b)*f)}
    from+=l
  }
  return [Float64Array.from(X),Float64Array.from(Z)]
}
const curvature=(x,z,i)=>{
  const at=j=>Math.atan2(z[j+3]-z[j-3],x[j+3]-x[j-3])
  return (at(i+4)-at(i-4))/16
}

test('a polygon of chords becomes one bend between two transition curves',()=>{
  for(const [radius,chord] of [[300,40],[400,60],[800,90]]){
    const [x,z]=polygon(radius,1,chord),a=x.slice(),b=z.slice(),n=x.length
    fairRails(x,z,new Float64Array(n).fill(.8))
    let peak=0,turning=0,previous=0
    for(let i=10;i<n-10;i++){
      const k=curvature(x,z,i)
      assert.ok(Math.hypot(x[i]-a[i],z[i]-b[i])<1.6,'offset at '+i)
      assert.ok(Math.abs(k-previous)/2<1/8000,'transition at '+i)
      assert.ok(k>-1/4500,'counter-curve at '+i)
      if(k>.8/radius)turning+=2
      peak=Math.max(peak,k);previous=k
    }
    assert.ok(peak*radius>.95&&peak*radius<1.2,radius+' m')
    assert.ok(turning>.55*radius,'the arc keeps its length')
  }
})

test('straight track stays straight and digitising noise makes no S-bend',()=>{
  const n=601,x=Float64Array.from({length:n},(_,i)=>i*2)
  const straight=new Float64Array(n),noisy=Float64Array.from(x,d=>.35*Math.sin(d/21)*Math.cos(d/57))
  const still=x.slice()
  fairRails(still,straight,new Float64Array(n).fill(.45))
  for(let i=0;i<n;i++)assert.ok(Math.abs(straight[i])<1e-9&&Math.abs(still[i]-x[i])<1e-9)
  fairRails(x,noisy,new Float64Array(n).fill(.45))
  for(let i=10;i<n-10;i++)assert.ok(Math.abs(curvature(x,noisy,i))<1/10000)
})

test('the shift does not depend on the distance from the map origin',()=>{
  const [x,z]=polygon(300,1,40),far=x.map(v=>v+40000),away=z.map(v=>v-60000)
  const tolerance=new Float64Array(x.length).fill(.45)
  fairRails(x,z,tolerance);fairRails(far,away,tolerance)
  for(let i=0;i<x.length;i++)assert.ok(Math.hypot(far[i]-x[i]-40000,away[i]-z[i]+60000)<1e-4)
})

for(const dir of [1,-1])test('every line bends gradually and keeps its stops '+dir,()=>{
  for(const [key,limit] of [['K1',.05],['K2',.1],['K3',.1],['K7',.15],['K9',.15],['Kc',.1],['Kd',.05]]){
    const [before,after]=pair(key,dir)
    assert.ok(sharp(after)<=Math.max(150,limit*sharp(before)),key+' '+sharp(before)+' → '+sharp(after))
    assert.equal(before.length,after.length)
    for(const [i,s] of before.stations.entries())assert.equal(s.d,after.stations[i].d)
    for(let d=0;d<before.length;d+=10){
      const p=before.frame(d),q=after.frame(d)
      assert.ok(Math.hypot(p.x-q.x,p.z-q.z)<(before.tunnel(d-60)||before.tunnel(d+60)?12:2.6),key+' '+d)
      assert.equal(p.y,q.y)
    }
  }
})

test('corrected survey points leave no corner behind',()=>{
  for(const [key,x,z] of [['Kc',54578,9270],['Kc',49740,10688],['K3',4150,3922]]){
    const [,c]=pair(key,1)
    let best=Infinity,at=0
    for(let d=0;d<c.length;d+=4){const p=c.frame(d),r=Math.hypot(p.x-x,p.z-z);if(r<best){best=r;at=d}}
    for(let d=at-150;d<at+150;d+=2)assert.ok(Math.abs(c.curvature(Math.min(c.length-20,d)))<1/280,key+' '+(d-at))
  }
})

test('a local stop pin cannot send an express backwards or sideways at departure',()=>{
  for(const [key,field,dir,station] of [
    ['K1','north',1,'동두천'],['K1','north',-1,'광운대'],
    ['Kd','fast',-1,'고색'],['K1','fast',1,'용산'],['K1','fast',-1,'동인천']
  ]){
    const route=db[key],base=dir===1?route.forward:route.back
    const [first,express]=route[field][dir===1?0:1]
    const src=[...base.slice(0,first),...express,...base.slice(first+express.length)]
    const original=structuredClone(src[first])
    const fitted=joinExpressLeg(src,first)
    assert.deepEqual(src[first],original)
    assert.notEqual(fitted[first],src[first])
    assert.equal(fitted[first][0],src[first][0])
    assert.equal(fitted[first].at(-1),src[first].at(-1))
    const [x,z]=src[first][0],[a,b]=src[first-1].at(-2)
    const runs=JSON.parse(gunzipSync(readFileSync(new URL('../public/data/service/'+key+'-0.bin',import.meta.url))))
    const run=runs.find(r=>r[2]===key&&r[3]===dir&&r[1]===(field==='north'?'경원 급행':'급행')&&
      r[4].some(([i])=>route.stops[i][1]===station))
    const {plan,tracks}=departure(db,key,run[4][0][0],dir,{run,at:0,day:0,runs:[]})
    const c=new Course(plan.line,dir,tracks)
    const at=c.track.path.find(p=>p[0]===x&&p[1]===z)[2]
    for(let d=at-10;d<=at+110;d+=2){
      const p=c.frame(d)
      assert.ok(p.dx*(x-a)+p.dz*(z-b)>.9*Math.hypot(x-a,z-b),station)
      assert.ok(Math.abs(c.frame(d+2).yaw-c.frame(d-2).yaw)<Math.PI/120,station)
    }
  }
})

test('the crossover at Gaebong does not bend the four fixed roads beside it',()=>{
  const runs=JSON.parse(gunzipSync(readFileSync(new URL('../public/data/service/K1-0.bin',import.meta.url))))
  for(const dir of [1,-1]){
    const run=runs.find(r=>r[2]==='K1'&&r[1]==='일반'&&r[3]===dir&&(dir===1?r[4][0]:r[4].at(-1))[0]===44)
    const {plan,tracks}=departure(db,'K1',run[4][0][0],dir,{run,at:0,day:0,runs:[]})
    const c=new Course(plan.line,dir,tracks),{start,end,left}=getGaebong(c),mid=(start+end)/2
    const at=d=>c.place(d,left(d)*c.layoutSign(d)),a=at(mid-70),b=at(mid+70),length=Math.hypot(b.x-a.x,b.z-a.z)
    const off=Array.from({length:71},(_,i)=>at(mid-70+2*i)).map(p=>((p.z-a.z)*(b.x-a.x)-(p.x-a.x)*(b.z-a.z))/length)
    assert.ok(Math.max(...off)-Math.min(...off)<.8,'dir '+dir)
  }
})
