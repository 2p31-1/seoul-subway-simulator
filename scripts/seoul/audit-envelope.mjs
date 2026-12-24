// node scripts/seoul/audit-envelope.mjs [--services] [--stations] [--yards] [--jobs N] [--near 역번호,…] [--between STATION STATION] [K1 K2 …]
// --near looks only at those stations and 900 m either side, without the gap check.
// Build the track (and with --stations the platforms) of every section as the
// scene does (with --yards also the mapped sidings that join it) and measure the emitted geometry itself:
//   hit     something other than the track stands inside the space a train
//           sweeps on any of the drawn roads (depth in metres)
//   gap     the rails of the player's road or of the road beside it stop and
//           start again (length in metres)
//   step    two pieces of one rail do not meet (offset in metres)
//   close   centres of two roads stay under 3.5 m apart for 90 m or more
//   jump    a loop starts or ends without a turnout (offset in metres)
//   bare    nothing under the rails
// --between measures only the part between two stations, given by code or name,
// in the same sections as the whole route.
// One JSON line per problem, joined over neighbouring samples. Totals on
// stderr. This checks the model, not an engineering loading gauge.
import {Worker,isMainThread,parentPort,workerData} from 'node:worker_threads'
import {availableParallelism} from 'node:os'
import {MeshBasicMaterial,Vector3,BufferGeometry} from 'three'
import db from '../../native/assets/data/seoul.json' with {type:'json'}
import {Course} from '../../src/course.ts'
import {departure} from '../../src/seoul/network.ts'
import {Batch} from '../../src/scene/geometry.ts'
import {Station} from '../../src/scene/station.ts'
import {gapAt,sidingAt,trackSection} from '../../src/scene/way.ts'
import {onHan} from '../../src/scene/han.ts'
import {seongsuCell,yardCell} from '../../src/seoul/seongsu.ts'
import {guilLimits} from '../../src/scene/guil.ts'
import {getGaebong} from '../../src/scene/gyeongin-station.ts'
import {guroBounds} from '../../src/scene/guro-junction.ts'
import {sharedRoute} from '../../src/seoul/track-spacing.ts'
import {vergeLand} from '../../src/scene/verge.ts'
import {scenery} from './audit-sidetracks.mjs'
import {journeys} from './journeys.mjs'

// Boards are painted on canvases that nobody looks at here.
const pen=new Proxy(function(){},{get:(_,k)=>k===Symbol.toPrimitive?()=>0:k==='width'?10:k==='data'?new Uint8ClampedArray(4):pen,apply:()=>pen,set:()=>true})
globalThis.document??={documentElement:{lang:'ko'},createElement:()=>({width:1,height:1,style:{},getContext:()=>pen,addEventListener(){}})}
globalThis.Path2D??=class{moveTo(){}lineTo(){}arc(){}closePath(){}rect(){}addPath(){}bezierCurveTo(){}quadraticCurveTo(){}ellipse(){}roundRect(){}}
globalThis.Image??=class{}

const section=60
const material=new MeshBasicMaterial()
const kit={tile:new Proxy({},{get:()=>1}),has:key=>key!=='Seoul foliage',material:()=>material,ownSign(){},dropSign(){},sign(){},keep:x=>x,set(){},remove(){},add(){}}
let sink
const proto=Batch.prototype
proto.sweep=function(key,a,z,points,color=0xffffff,tile=1,step=3.2,shift,lum,banked=false,stretch,origin=0,height){
  if(z>a+.0001)sink.sweeps.push({key,a,z,points,color,step,shift,banked,stretch,height})
}
proto.add=function(shape,key,matrix,color){sink.solids.push({shape,key,e:matrix.elements.slice(),color})}
proto.quad=function(key,...q){sink.quads.push({key,p:q.slice(0,4),color:q[4]})}
proto.finish=function(){return this}
const hex=c=>typeof c==='number'?'0x'+c.toString(16).padStart(6,'0'):c?.isColor?'0x'+c.getHexString():String(c)

// Does the segment p-q touch the rectangle?
function crosses(p,q,l,r,b,t){
  let lo=0,hi=1
  const dx=q[0]-p[0],dy=q[1]-p[1]
  for(const [d,s] of [[-dx,p[0]-l],[dx,r-p[0]],[-dy,p[1]-b],[dy,t-p[1]]]){
    if(!d){if(s<0)return false;continue}
    const u=s/d
    if(d<0)lo=Math.max(lo,u);else hi=Math.min(hi,u)
    if(lo>hi)return false
  }
  return true
}

function inspect({key,dir,start,booking},stations,near){
  const {plan,tracks}=departure(db,key,start,dir,booking)
  const land=workerData.yards?scenery(key,dir,booking):undefined
  const c=land?.c??new Course(plan.line,dir,tracks)
  // The sidings of the map run into the formation once the land is there.
  if(land)vergeLand.set(c,{plantingClear:()=>true,ground:(x,z)=>land.ground(x,z),joins:(i,j,near)=>land.joins(i,j,near)})
  const train=c.line.train,issues=[]
  let from=0,to=c.length
  if(workerData.between){
    const ends=workerData.between.map(q=>c.stations.find(s=>s.stop.code===q||s.stop.name===q))
    if(ends.includes(undefined))return
    from=Math.max(0,Math.floor(Math.min(...ends.map(s=>s.d-s.half-30))/section)*section)
    to=Math.min(c.length,Math.ceil(Math.max(...ends.map(s=>s.d+s.half+30))/section)*section)
  }
  const special=['Kj','Kn','Kp'].includes(train.code)
  const place=d=>{const s=c.before(d),t=c.stations[s.index+1];return s.stop.name+(t?'→'+t.stop.name+' ':' ')+Math.round(d-s.d)}
  const note=(kind,d,size,what,x=0)=>{
    const last=issues.findLast(o=>o.kind===kind&&o.what===what&&Math.abs(o.x-x)<1.2)
    if(last&&d-last.to<12){last.to=Math.max(d,last.to);if(size>last.size){last.size=size;last.at=d}return}
    issues.push({kind,from:d,to:d,at:d,size,what,x})
  }
  // Space swept by the rigid coach, wider on a bend.
  const pivot=c.lengthOfCar*.348,sweep=Math.max(pivot**2,(c.lengthOfCar/2)**2-pivot**2)/2
  const half=d=>train.width/2+.02+sweep*Math.abs(c.curvature(d))
  const low=.42,high=3.9
  const own=[],opposite=[]
  const close=[]
  let previous=[]
  // Junctions modelled in world coordinates draw every rail themselves.
  const cells=[seongsuCell(c,0,c.length),yardCell(c,0,c.length),guilLimits(c),guroBounds(c)].filter(Boolean).map(o=>[o.start??o.a,o.end??o.b].sort((p,q)=>p-q))
  const fork=getGaebong(c)
  if(fork)cells.push([fork.a,fork.z])
  const at=code=>c.stations.find(s=>s.stop.code===code)?.d
  // Between Guro and Gaebong, and through Yeongdeungpo and Guro on the
  // shuttle, the return road keeps to its own mapped line.
  if(key.startsWith('K1')&&at('141')!==undefined&&at('143')!==undefined)cells.push([at('141'),at('143')].sort((p,q)=>p-q))
  const junction=d=>cells.some(([a,b])=>d>=a-1&&d<=b+1)||key.startsWith('K1')&&Math.abs(d-at('139'))<480||key.startsWith('K1')&&at('141')!==undefined&&Math.abs(d-at('141'))<1500
  // The road being driven is whole through the crossover past Gaebong.
  const crossing=d=>fork&&d>=fork.a&&d<=fork.z
  const measure=(a,z)=>{
    const {sweeps,solids,quads}=sink
    const heads=sweeps.filter(s=>s.key==='chrome'&&Math.max(...s.points.map(p=>p[1]))<.02&&Math.max(...s.points.map(p=>p[1]))>-.005&&
      Math.max(...s.points.map(p=>p[0]))-Math.min(...s.points.map(p=>p[0]))<.12).map(s=>{
      const x=s.points.reduce((t,p)=>t+p[0],0)/s.points.length
      return {a:s.a,z:s.z,at:d=>x+(s.shift?s.shift(d):0),y:s.height?d=>s.height(d,x,0):()=>0}
    })
    const roads=[]
    const used=new Set(),gauge=train.gauge+.067
    for(const [i,l] of heads.entries())if(!used.has(i))for(const [j,r] of heads.entries()){
      if(j===i||used.has(j)||Math.abs(l.a-r.a)>1e-6||Math.abs(l.z-r.z)>1e-6)continue
      const m=(l.a+l.z)/2
      if(Math.abs(r.at(m)-l.at(m)-gauge)>.05)continue
      used.add(i);used.add(j)
      roads.push({a:l.a,z:l.z,at:d=>(l.at(d)+r.at(d))/2,y:l.y})
      break
    }
    if(special)roads.push({a,z,at:()=>0,y:()=>0},{a,z,at:d=>gapAt(c,d),y:()=>0})
    for(const h of heads){
      for(const [list,x] of [[own,d=>0],[opposite,d=>gapAt(c,d)]]){
        // A rail joins or leaves this road anywhere along a turnout.
        const n=Math.max(1,Math.ceil((h.z-h.a)/.5)),on=d=>{const o=h.at(d)-x(d);return Math.abs(Math.abs(o)-gauge/2)<.06?o<0?0:1:-1}
        for(let i=0,from=h.a,side=on(h.a);i<n;i++){
          const d=h.a+(h.z-h.a)*(i+1)/n,next=on(d)
          if(next===side&&i<n-1)continue
          if(side>=0)list.push([side,from,next===side?d:h.a+(h.z-h.a)*i/n])
          from=d;side=next
        }
      }
    }
    // Rails which end at a section boundary have to meet the next piece.
    for(const h of heads){
      const end=previous.filter(p=>Math.abs(p.z-h.a)<.02)
      if(!end.length)continue
      const x=h.at(h.a),off=Math.min(...end.map(p=>Math.abs(p.at(h.a)-x)))
      // A road that forks here starts beside a rail which itself runs on.
      const from=end.find(p=>Math.abs(p.at(h.a)-x)===off).at(h.a)
      if(heads.some(o=>o!==h&&Math.abs(o.a-h.a)<.02&&Math.abs(o.at(o.a)-from)<.015))continue
      if(off>.015&&off<.5)note('step',h.a,off,'rail',x)
    }
    previous=heads
    if(stations!=='only')for(let d=Math.ceil(a/10)*10;d<z;d+=10){
      const xs=roads.filter(r=>r.a<=d&&d<=r.z).map(r=>r.at(d)).sort((p,q)=>p-q)
      for(let i=1;i<xs.length;i++){
        const g=xs[i]-xs[i-1]
        if(g<=.03||g>=3.5)continue
        // A turnout keeps changing its distance.
        const run=close.find(o=>Math.abs(o.to-d+10)<1&&Math.abs(o.x-xs[i])<1&&Math.abs(o.g-g)<.12)
        if(run){run.to=d;run.x=xs[i];run.g=g;run.least=Math.min(run.least,g)}
        else close.push({from:d,to:d,x:xs[i],g,least:g})
      }
    }
    for(const r of roads){
      const meets=(d,x)=>roads.some(o=>o!==r&&o.a<=d+.02&&o.z>=d-.02&&Math.abs(o.at(d)-x)<1.6)
      if(r.a>a+.02&&!meets(r.a,r.at(r.a)))r.first=3
      if(r.z<z-.02&&!meets(r.z,r.at(r.z)))r.last=3
    }
    const inside=(d,x0,x1,y0,y1)=>{
      const w=half(d)
      for(const r of roads){
        // Buffers and tunnel fronts stand at the very end of a road.
        // A cable bracket on the last ring of a bore reaches 3 cm further.
        if(d<r.a+(r.first??.05)||d>r.z-(r.last??.05))continue
        const x=r.at(d),y=r.y(d)
        if(y1>=y+low&&y0<=y+high&&x1>x-w&&x0<x+w)return {x,w,y}
      }
    }
    let bed=[]
    const deep=heads.some(h=>h.y((h.a+h.z)/2)<-.5)
    for(const s of sweeps){
      const lift=s.height?undefined:s.points.map(p=>p[1])
      const flat=lift&&Math.max(...lift)<low&&!deep
      if(lift&&Math.max(...lift)<low&&Math.min(...lift)>-1.8&&Math.max(...lift)>-.75&&s.key!=='chrome'&&s.key!=='rail-web')bed.push(s)
      if(flat)continue
      if(lift&&Math.min(...lift)>high)continue
      const n=Math.ceil((s.z-s.a)/s.step)
      for(let i=0;i<=n;i++){
        const d=s.a+(s.z-s.a)*i/n,off=s.shift?s.shift(d):0,w=s.stretch?s.stretch(d):1
        const line=s.points.map(([x,y])=>[x*w+off,s.height?s.height(d,x,y):y])
        const x0=Math.min(...line.map(p=>p[0])),x1=Math.max(...line.map(p=>p[0])),y0=Math.min(...line.map(p=>p[1])),y1=Math.max(...line.map(p=>p[1]))
        const hit=inside(d,x0,x1,y0,y1)
        if(!hit)continue
        let depth=0
        for(let j=1;j<line.length;j++)if(crosses(line[j-1],line[j],hit.x-hit.w,hit.x+hit.w,hit.y+low,hit.y+high)){
          const near=Math.min(...[line[j-1],line[j]].map(p=>Math.abs(p[0]-hit.x)),Math.sign(line[j-1][0]-hit.x)!==Math.sign(line[j][0]-hit.x)?0:9)
          depth=Math.max(depth,hit.w-near,.001)
        }
        if(depth>.02)note('hit',d,depth,s.key+' '+hex(s.color),hit.x)
      }
    }
    const mid=(a+z)/2
    const local=(x,y,q)=>{
      let d=mid
      for(let i=0;i<4;i++){const p=c.frame(d);d+=(x-p.x)*p.dx+(q-p.z)*p.dz}
      const p=c.frame(d)
      return [d,((q-p.z)*p.dx-(x-p.x)*p.dz)*c.layoutSign(d),y-p.y]
    }
    const probe=(points,what,own=false)=>{
      for(const [d,x,y] of points){
        const hit=inside(d,x,x,y,y)
        if(hit&&own&&Math.abs(hit.x)>1)continue
        // Up to 6 cm is within the accuracy of the swept width on a bend.
        if(hit&&hit.w-Math.abs(x-hit.x)>.06)note('hit',d,hit.w-Math.abs(x-hit.x),what,hit.x)
      }
    }
    const reach=Math.max(...roads.flatMap(r=>[Math.abs(r.at(r.a)),Math.abs(r.at(r.z))]),0)+3
    for(const {shape,key,e,color} of solids){
      // The ring round a shield bore. Its cap spans the opening below the rails.
      if(color===0x89897f&&shape.type==='ExtrudeGeometry')continue
      // The dark mouth of a neighbouring bore, where that road goes out of sight.
      if(color===0x090b0d)continue
      const centre=local(e[12],e[13],e[14])
      const size=[0,4,8].map(i=>Math.hypot(e[i],e[i+1],e[i+2]))
      shape.boundingBox??(shape.computeBoundingBox(),0)
      const box=shape.boundingBox,ext=['x','y','z'].map((k,i)=>size[i]*Math.max(Math.abs(box.min[k]),Math.abs(box.max[k])))
      const r=Math.hypot(...ext)
      if(Math.abs(centre[1])>reach+r||centre[2]-r>high||centre[2]+r<low&&!deep)continue
      const vertices=shape.attributes.position
      // The wall between a vault and two round bores is drawn at full size. Its
      // second mouth is painted on, where that road goes out of sight.
      const fork=color===0x8f8c84&&shape.type==='ExtrudeGeometry'
      if(shape.type==='ExtrudeGeometry'&&vertices.count>24&&(Math.max(...size)>1.5||fork)){
        // An extruded front has an opening: follow its faces instead.
        const v=i=>[vertices.getX(i),vertices.getY(i),vertices.getZ(i)],index=shape.index,count=index?.count??vertices.count,points=[]
        for(let i=0;i<count;i+=3){
          const t=[0,1,2].map(j=>v(index?index.getX(i+j):i+j))
          for(const w of [[1,0,0],[0,1,0],[0,0,1],[.5,.5,0],[0,.5,.5],[.5,0,.5],[1/3,1/3,1/3]]){
            const f=[0,1,2].map(k=>t.reduce((q,o,j)=>q+w[j]*o[k],0))
            points.push(local(e[0]*f[0]+e[4]*f[1]+e[8]*f[2]+e[12],e[1]*f[0]+e[5]*f[1]+e[9]*f[2]+e[13],e[2]*f[0]+e[6]*f[1]+e[10]*f[2]+e[14]))
          }
        }
        probe(points,key+' '+hex(color),fork)
        continue
      }
      const n=['x','y','z'].map((k,i)=>Math.min(24,Math.max(1,Math.ceil(size[i]*(box.max[k]-box.min[k])/.35))))
      const points=[]
      for(let i=0;i<=n[0];i++)for(let j=0;j<=n[1];j++)for(let k=0;k<=n[2];k++){
        const f=[[i,0,'x'],[j,1,'y'],[k,2,'z']].map(([v,m,q])=>box.min[q]+(box.max[q]-box.min[q])*v/n[m])
        points.push(local(e[0]*f[0]+e[4]*f[1]+e[8]*f[2]+e[12],e[1]*f[0]+e[5]*f[1]+e[9]*f[2]+e[13],e[2]*f[0]+e[6]*f[1]+e[10]*f[2]+e[14]))
      }
      probe(points,key+' '+hex(color))
    }
    for(const {key,p,color} of quads){
      const m=p.map(v=>local(v.x,v.y,v.z))
      if(m.every(q=>q[2]<low)&&!deep||m.every(q=>q[2]>high)||m.every(q=>Math.abs(q[1])>reach))continue
      const n=Math.min(24,Math.max(1,Math.ceil(p[0].distanceTo(p[1])/.35))),k=Math.min(24,Math.max(1,Math.ceil(p[0].distanceTo(p[3])/.35)))
      const points=[]
      for(let i=0;i<=n;i++)for(let j=0;j<=k;j++){
        const u=i/n,v=j/k,w=[(1-u)*(1-v),u*(1-v),u*v,(1-u)*v]
        points.push(local(...['x','y','z'].map(q=>p.reduce((t,o,i)=>t+w[i]*o[q],0))))
      }
      probe(points,key+' '+hex(color))
    }
    // The rails need a slab, ballast or girder right under them.
    if(stations!=='only')for(let d=a+1.5;d<z;d+=6){
      const under=bed.some(s=>s.a<=d&&d<=s.z&&(()=>{
        const off=s.shift?s.shift(d):0,w=s.stretch?s.stretch(d):1,x=s.points.map(p=>p[0]*w+off)
        return Math.min(...x)<=.05-gauge/2&&Math.max(...x)>=gauge/2-.8
      })())
      if(!under&&!onHan(c,d)&&!junction(d))note('bare',d,6,'bed')
    }
  }
  const fresh=()=>{sink={sweeps:[],solids:[],quads:[]}}
  const chosen=c.stations.filter(s=>near?.includes(s.stop.code))
  for(let a=from;a<to;a+=section){
    if(near&&!chosen.some(s=>a<s.d+900&&a+section>s.d-900)){previous=[];continue}
    fresh()
    const z=Math.min(to,a+section)
    trackSection(c,kit,a,z)
    measure(a,z)
  }
  if(stations)for(const s of (near?chosen:c.stations).filter(s=>s.d>=from&&s.d<=to)){
    fresh()
    const a=Math.max(0,s.d-s.half-30),z=Math.min(c.length,s.d+s.half+30)
    try{new Station(c,kit,s,{},{add(){}})}catch(e){if(process.env.TRACE)console.error(e.stack);issues.push({kind:'error',from:s.d,to:s.d,at:s.d,size:0,what:e.message.slice(0,80),x:0});continue}
    const parts=sink;fresh();trackSection(c,kit,a,z)
    const track=sink
    sink={sweeps:[...track.sweeps.filter(q=>q.key==='chrome'),...parts.sweeps],solids:parts.solids,quads:parts.quads}
    const keep=[own.length,opposite.length];previous=[]
    // Long solids of a platform are found from its middle.
    measureStation(a,z)
    own.length=keep[0];opposite.length=keep[1]
  }
  function measureStation(a,z){
    const all=sink
    for(let p=a;p<z;p+=section){
      const q=Math.min(z,p+section),near=o=>{const f=c.frame((p+q)/2);return Math.hypot(o.e[12]-f.x,o.e[14]-f.z)<section*.75}
      sink={sweeps:all.sweeps.filter(s=>s.a<q&&s.z>p),solids:all.solids.filter(near),quads:p===a?all.quads:[]}
      const only=stations;stations='only';measure(p,q);stations=only
    }
  }
  if(!special&&!near)for(const [name,list] of [['own',own],['beside',opposite]])for(const side of [0,1]){
    let end=from
    const drawn=list.filter(r=>r[0]===side).sort((p,q)=>p[1]-q[1])
    for(const [,a,z] of [...drawn,[0,to,to]]){
      if(a-end>.02){
        // The road beside is left out where it has its own bore or level.
        let hidden=0,count=0
        for(let d=end+.5;d<a;d+=1,count++){
          const s=c.nearest(d)
          if(junction(d)&&!(name==='own'&&crossing(d))||name==='beside'&&(c.tunnel(d)||sharedRoute(c,d,1)||s.layout==='stacked'||gapAt(c,d)<1.6))hidden++
        }
        if(hidden<Math.min(count||1,a-end)*.9)note('gap',end,a-end,name)
      }
      end=Math.max(end,z)
    }
  }
  for(const o of close)if(o.to-o.from>=90)issues.push({kind:'close',from:o.from,to:o.to,at:(o.from+o.to)/2,size:3.5-o.least,what:'road',x:o.x})
  // Loops have to open and close at turnouts. The depot at Seongsu and the
  // junction at Guro draw their own roads up to the change.
  for(let d=from+1,x=sidingAt(c,from);d<to;d++){
    const next=sidingAt(c,d)
    if(Math.abs(next-x)>1&&!junction(d)&&!junction(d-1)&&!onHan(c,d)&&c.nearest(d).stop.code!=='211')note('jump',d,Math.abs(next-x),'siding',next)
    x=next
  }
  const type=booking?.run[1]??'free'
  return issues.map(o=>({key,dir,type,kind:o.kind,km:+(o.at/1000).toFixed(3),length:Math.round(o.to-o.from),size:+o.size.toFixed(2),what:o.what,road:+o.x.toFixed(1),
    where:place(o.at),tunnel:c.tunnel(o.at),platform:c.stations.some(s=>Math.abs(s.d-o.at)<=s.half)}))
}

if(isMainThread){
  const options=process.argv.slice(2)
  const m=options.indexOf('--near'),near=m<0?undefined:options.splice(m,2)[1].split(',')
  const n=options.indexOf('--jobs')
  const b=options.indexOf('--between')
  const jobs=n<0?Math.max(1,Math.floor(availableParallelism()*.6)):Number(options.splice(n,2)[1])
  const between=b<0?undefined:options.splice(options.indexOf('--between'),3).slice(1)
  const keys=options.filter(k=>!k.startsWith('--')),list=[...journeys(keys,options.includes('--services'))]
  const totals={journeys:list.length,measured:0,hit:0,gap:0,step:0,close:0,jump:0,bare:0,error:0}
  let next=0
  await Promise.all(Array.from({length:Math.min(jobs,list.length)},()=>new Promise((done,fail)=>{
    const w=new Worker(new URL(import.meta.url),{workerData:{stations:options.includes('--stations'),yards:options.includes('--yards'),near,between}})
    const feed=()=>next<list.length?w.postMessage(list[next++]):w.terminate().then(done)
    w.on('message',rows=>{if(rows)totals.measured++;for(const r of rows??[]){totals[r.kind]++;console.log(JSON.stringify(r))}feed()})
    w.on('error',fail);feed()
  })))
  console.error(JSON.stringify(totals))
  // A misspelt station must not look like a clean result.
  if(between&&!totals.measured)throw new Error('no journey passes '+between.join(' and '))
  if(totals.hit+totals.gap+totals.step+totals.close+totals.jump+totals.bare+totals.error)process.exitCode=1
}else parentPort.on('message',item=>parentPort.postMessage(inspect(item,workerData.stations,workerData.near)))
