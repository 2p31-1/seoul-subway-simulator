// Run the simulator's track builder at build time. Native rendering and
// simulation use a fixed-stride table and need no JS runtime afterwards.
import {writeFileSync,openSync,closeSync,writeSync,mkdirSync} from 'node:fs'
import {join} from 'node:path'
import db from '../../../public/data/seoul.json' with {type:'json'}
import {Course} from '../../../src/course.ts'
import {handleLayout} from '../../../src/train/handle-layout.ts'
import {nextNotch,notchKeys} from '../../../src/seoul/driving-keys.ts'
import {routes,departure} from '../../../src/seoul/network.ts'
import {gapAt,sidingAt,outerAxis} from '../../../src/scene/way.ts'
import {routeBarriers} from '../../../src/scene/verge.ts'
import {outerRail} from '../../../src/scene/gyeongui.ts'
import {sections,dangsan} from '../../../src/seoul/noise.ts'
import {guroAprons} from '../../../src/scene/guro-station.ts'
import {sindorimAprons} from '../../../src/scene/sindorim.ts'
import {gyeonginAprons,getGaebong} from '../../../src/scene/gyeongin-station.ts'
import {eastYard,seongsuRows} from '../../../src/seoul/seongsu.ts'
import {namtaeryeongTwist,twistDip,twistSlope,twistGap} from '../../../src/seoul/namtaeryeong-twist.ts'
const dirPath=process.argv[2]
mkdirSync(dirPath,{recursive:true})
writeFileSync(join(dirPath,'noise.json'),JSON.stringify(sections))
writeFileSync(join(dirPath,'dangsan.rs'),'['+dangsan.map(row=>'['+row.map(n=>n.toFixed(4))+']').join(',')+']')
// Convert from web layout x to cab x only once. Include the measured outer
// railway envelope (passing loops and diverging parallel services).
function noise(c){
  return routeBarriers(c).flatMap(({first,last,side,style})=>
    (side?[side]:[-1,1]).map(s=>{
      const n=Math.ceil((last-first)/5)
      const edge=Array.from({length:n+1},(_,i)=>{
        const d=first+(last-first)*i/n
        return Math.max(s*outerAxis(c,d,s),outerRail(c,d,s))
      })
      return [first,last,s*c.layoutSign((first+last)/2),style,edge]
    }))
}
// Compile the web controller's exact per-key transitions into Rust constants.
const keyCases=Object.entries(notchKeys).map(([key,action])=>{
  const table=['single','twin'].map(layout=>Array.from({length:15},(_,i)=>nextNotch(i-9,action,layout)))
  return '    KeyCode::'+key+' => '+JSON.stringify(table)+'[twin as usize][(notch+9) as usize],'
})
writeFileSync(join(dirPath,'controller.rs'),[
  'fn next_notch(code:KeyCode,twin:bool,notch:i32)->Option<i32>{',
  '  Some(match code {',...keyCases,'    _=>return None,','  })','}'
].join('\n'))
const fd=openSync(join(dirPath,'tracks.bin'),'w')
const catalog=[]
const map=[]
// Scenery only. Keep the native 1.61 m boarding edge (1.77 m PSD axis)
// while using the web yard's road order, intermediate tracks and fences.
function aprons(c,st){
  if(!/^K1[SDG]?$/.test(c.line.code))return
  const layout=st.stop.code==='140'?sindorimAprons:st.stop.code==='141'?guroAprons:null
  return layout?.(c,{...st,edge:1.61}).map(({left,right,fence})=>[left,right,fence])
}
// K1 Gyeongin twin islands (143-160). The native export carries only the
// two local roads; scenery adds the middle express pair at sidingAt and
// gap-sidingAt (web way.ts). Per stop: platform-axis siding and whether
// the express face is fenced (1) or screened (0), from gyeonginAprons.
const twinStop=(c,st)=>c.line.code==='K1'&&st.layout==='twin'
function twin(c,st){
  if(!twinStop(c,st))return
  const gap=gapAt(c,st.d),siding=sidingAt(c,st.d)
  return [siding,gyeonginAprons(st,gap,siding)[0].fence]
}
// Middle pair from the Guil approach to the Dongincheon convergence, every
// 5 m on multiples of 5 (the native segment grid). Zero means merged.
function gyeongin(c){
  if(c.line.code!=='K1')return
  const inside=d=>{
    const st=c.nearest(d)
    // All of Guil, so its platforms keep both through roads; Guro's
    // junction owns the approach beyond the Guil/Guro nearest boundary.
    return twinStop(c,st)||st.stop.code==='142'
  }
  let first,last
  for(let d=0;d<=c.length;d+=5)if(inside(d)){first??=d;last=d}
  if(first===undefined)return
  const rows=[]
  for(let d=first;d<=last;d+=5)rows.push(+(inside(d)?Math.max(0,sidingAt(c,d)):0).toFixed(4))
  // Gaebong crossovers (OSM 311725643/653): each link leaves the express
  // road at `start` and joins the local road at `end` (web links).
  const plan=getGaebong(c)
  return {start:first,rows,...plan&&{cross:[plan.start,plan.end]}}
}
let offset=0
for(const [key,[title,home]] of Object.entries(routes)){
  const base=db[key==='K9X'?'K9':key]
  for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,key,dir>0?0:base.stops.length-1,dir)
    const c=new Course(plan.line,dir,tracks),{line}=plan
    // K4 434-435: separate bores and a grade-separated crossing.
    const reverse=key==='K4'?departure(db,key,dir>0?base.stops.length-1:0,-dir):undefined
    const twist=reverse?namtaeryeongTwist(c,new Course(reverse.plan.line,-dir,reverse.tracks)):undefined
    // Keep the web map's centreline and original chainage separate from
    // the driving samples, which include track offsets and direction.
    map.push({path:line.path,stops:c.stations.map(({stop})=>({
      map:[stop.x,stop.y,stop.d],transfers:stop.transfers
    }))})
    const stops=c.stations.map(s=>({
      // English name from the same seoul.json label row as code and name.
      code:s.stop.code,name:s.stop.name,en:s.stop.en,d:s.d,side:c.doorSide(s),length:s.half*2,
      aprons:aprons(c,s),
      twin:twin(c,s),
      serve:!plan.stopIndices||plan.stopIndices.includes(s.i)
    }))
    const count=Math.ceil((c.length+480)/4)+1
    const seongsu=seongsuRows(c)
    const buffer=Buffer.alloc(count*48)
    for(let i=0;i<count;i++){
      const d=i*4-240,p=c.frame(d),tunnel=c.tunnel(d)
      // Native station construction indexes the outside pair first.
      const outer=key==='K2'&&c.nearest(d).stop.code==='211'?-2*sidingAt(c,d):0
      const gap=gapAt(c,d)+outer
      const y=twist?p.y+twistDip(twist,d):p.y
      const pitch=twist?Math.atan(Math.tan(p.pitch)+twistSlope(twist,d)):p.pitch
      const row=[p.x,y,p.z,p.dx,p.dz,pitch,p.roll,twist?twistGap(twist,d,gap):gap,c.limit(d),+tunnel,c.layoutSign(d),line.train.wire?(tunnel?line.train.wire:5.5):0]
      if(!row.every(Number.isFinite))throw Error(key+' '+dir+' '+d+' '+row.join(','))
      row.forEach((v,k)=>buffer.writeFloatLE(v,i*48+k*4))
    }
    catalog.push({key,title,dir,home,twin:handleLayout(key)==='twin',name:line.name,operator:line.operator,model:line.model,color:parseInt(line.color.slice(1),16),
      cars:line.train.count,car_length:line.train.length,accel:line.accel,brake:line.brake,
      length:c.length,offset,count,stops,gyeongin:gyeongin(c),seongsu,eastYard:eastYard(c),noise:noise(c),
      ...twist&&{twist:{...twist,changeAt:c.track.changeAt}}})
    writeSync(fd,buffer)
    offset+=buffer.length
  }
}
closeSync(fd)
writeFileSync(join(dirPath,'routes.json'),JSON.stringify(catalog))
writeFileSync(join(dirPath,'map.json'),JSON.stringify(map))
console.log(catalog.length+' directional routes, '+offset+' bytes')
