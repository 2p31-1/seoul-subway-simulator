import * as T from 'three'
import type {Course} from '../course.ts'
import type {Batch} from './geometry.ts'
import {waterLevel} from './riverside.ts'
import {gapAt,sidingAt} from './way.ts'

// OSM 272810686 (timber cycleway), 1086379961 (Yangsu railway
// bridge). The old alignment runs obliquely south of the new railway.
// Keep its end points independent of the direction the train is taking.
// Drone views z-pLJKqOJSA 01:08–01:56 show three long truss spans,
// shorter plate girders on each bank and the lower deck of the old line.
function yangsuCycleway(b:Batch,pool:number){
  const x0=29639.14,z0=1516.7,dx=30169.33-x0,dz=1765.62-z0
  const length=Math.hypot(dx,dz),yaw=Math.atan2(-dx,-dz)
  const ux=dx/length,uz=dz/length
  const point=(d:number,x:number,y:number)=>new T.Vector3(x0+d*ux-x*uz,pool+10.8+y,z0+d*uz+x*ux)
  const box=(key:string,d:number,x:number,y:number,w:number,h:number,l:number,col:number)=>{
    const p=point(d,x,y)
    b.block(key,p.x,p.y,p.z,w,h,l,col,yaw)
  }
  const chord=0x95624b,web=0xb8886a
  const beam=(a:number,x:number,y:number,z:number,u:number,v:number,r:number,color:number)=>
    b.rod('paint',point(a,x,y),point(z,u,v),r,color,r*2.2)
  const short=length/18
  for(let span=0;span<=15;span++){
    const through=span>=6&&span<9
    const a=short*(span+Math.min(3,Math.max(0,span-6)))
    const thick=span>=6&&span<=9
    const width=thick?5.9:4.6
    box('cement',a,0,-6.66,width,10.2,thick?3.05:2.02,0x97826d)
    box('cement',a,0,-2.06,width+.46,.59,thick?3.52:2.36,0xb1997d)
    box('column',a,0,-10.42,width+.32,1.58,thick?3.37:2.28,0x544c44)
    if(span===15)break
    const run=short*(through?2:1),mid=a+run/2
    box('base',mid,0,-.19,3.93,.32,run,0x87664f)
    box('paint',mid,.59,-.021,2.31,.026,run,0x8d5140)
    box('paint',mid,-.59,-.015,.058,.022,run,0xd8c6a1)
    for(const side of [-1,1]){
      const x=side*2.25
      box('paint',mid,x,-.9,.32,1.74,run-.08,chord)
      box('paint',mid,x,-1.71,.51,.17,run-.08,0x5c4036)
      box('steel',mid,side*1.86,.97,.069,.092,run,0x795648)
      for(let j=0;j<(through?20:10);j++){
        const d=a+j*short/10
        box('paint',d,x,-.83,.51,1.74,.095,0x765042)
        box('steel',d,side*1.86,.43,.064,1.12,.064,0x63463d)
      }
      if(!through)continue
      const pitch=(run-2)/12,top=7.41
      box('paint',mid,x,top,.39,.46,10*pitch+.22,web)
      for(let j=0;j<12;j++){
        const d=a+1+j*pitch
        beam(d,x,j%2?top:0,d+pitch,x,j%2?0:top,.157,j%2?chord:0xc09a79)
        if(j%2){
          box('paint',d,x,top,.48,.61,.67,0xc4a284)
          if(side===1)box('paint',d,0,top,4.55,.23,.26,web)
          if(j<11)beam(d,x,top,d+2*pitch,-x,top,.089,web)
        }
      }
    }
  }
  // Short embankments tie the timber deck into the riverbanks.
  for(const s of [-1,1]){
    const d=s<0?0:length
    box('cement',d+s*17,0,-6.27,5.25,12.38,34,0x85806e)
    box('base',d+s*17,0,-.076,3.7,.15,34,0x926754)
  }
}

// VmzRvikYsO0 01:58–02:14. Depth of the concrete box increases
// towards the piers. The deck, parapets and contact wire are in way.ts.
function girder(b:Batch,start:number,end:number,bays:number,pool:number,long:boolean){
  const c=b.course
  const rise=long?3.16:0
  const depth=(fraction:number)=>2.85+rise*(2*fraction-1)**2
  const step=(end-start)/bays
  for(let i=0;i<=bays;i++){
    const a=start+i*step,centre=gapAt(c,a)/2
    const water=pool-b.frame(a).y,top=-depth(0)
    if(i||long){
      b.box('cement',a,centre,top-.68,7.57,.98,3.83,0xc3c0b0)
      const bottom=water+.38,h=top-1.14-bottom
      b.box('column',a,centre,bottom+h*.5,6.08,h,3.12,0xada997)
      b.box('cement',a,centre,water-.12,8.3,1.69,5.08,0x958f82)
      b.box('cement',a,centre,water-.41,8.41,1.12,5.19,0x595951)
      for(const s of [-1,1])b.box('steel',a,centre+s*2.42,top-.094,1.04,.21,1.62,0x5c5b55)
    }
    if(i===bays)break
    const n=long?16:6
    for(let j=0;j<n;j++){
      const d=a+step*(j+.5)/n,x=gapAt(c,d)/2
      const len=Math.abs(step/n)+.12
      const y0=depth(j/n),y1=depth((j+1)/n),y=(y0+y1)*.5
      b.box('cement',d,x,-1.27,10.95,.58,len,0xcac6b8)
      b.box('cement',d,x,-(y+1.38)*.5,6.86,y-1.38,len,0xb8b6aa)
      const angle=Math.atan((y0-y1)*n/step)
      b.box('cement',d,x,-y+.03,7.05,.38,Math.hypot(len,y0-y1),0xa9a699,0,angle)
      for(const s of [-1,1]){
        b.box('cement',d,x+s*5.26,-.84,.44,.74,len,0xb4b1a3)
        b.box('cement',d,x+s*4.18,-1.63,1.83,.33,len,0xbab7ac,0,0,s*.26)
      }
    }
  }
}

export function jungangBridge(b:Batch,start:number,end:number){
  const c=b.course
  if(c.line.code!=='Kc')return false
  const station=c.stations.find(s=>s.stop.code==='K129')
  if(!station)return false
  const at=(metres:number)=>station.d+c.dir*metres
  const mid=((start+end)*.5-station.d)*c.dir
  const pool=waterLevel(c,start,end)
  if(mid>0&&mid<1800){
    // OSM 1068400373, 399017635 and 587566325 projected along
    // the modelled course. Span counts and depths are visual estimates.
    girder(b,at(310),at(1048),8,pool,true)
    girder(b,at(1048),at(1466),9,pool,false)
    yangsuCycleway(b,pool)
    return true
  }
  if(mid<0&&mid>-1600){
    // The western valley viaduct begins at the tunnel mouth. The
    // water rectangle continues west into the hillside behind it.
    const mouth=c.track.zones.find(([d,buried])=>c.dir*(d-station.d)<-900&&
      c.dir*(d-station.d)>-1350&&buried===(c.dir===1?0:1))
    if(!mouth)return false
    girder(b,mouth[0],at(-350),20,pool,false)
    return true
  }
  return false
}

// OpenStreetMap railway=rail, bridge=yes. Distances are projections
// onto the two game paths relative to the stop, positive towards Jipyeong.
// Short gaps between adjoining decks are closed. Spans are estimates from
// BR2al-OK2RI (00:55–01:30, 02:35–03:55, 07:25–07:55).
const approaches:[station:string,west:number,east:number,span:number][]=[
  ['K118',541,1035,29],     // 405047362 Hoegi
  ['K119',-711,-328,35],    // 1540099750 Hancheon
  ['K119',-185,400,27],     // 405047359, 404546104
  ['K123',-1034,-44,26],    // 404546067, 1414146923 Guri
  ['K123',376,641,33],      // 404228929 Wangsucheon
  ['K125',-1226,-1053,29],  // 404227939 Bongducheon
  ['K125',-122,188,27],     // 404084112 Sampae
  ['K127',-109,707,28],     // 403212908, 403212906 Dogok
  ['K128',-2044,-1786,29],  // 403212874
  ['K131',-981,-687,33],    // 398965987
  ['K133',521,944,30],      // 400290742
  ['K134',120,978,32],      // 400404647
  ['K135',1211,2077,31],    // 400419512
  ['K136',1182,1933,32],    // 400419537
  ['K137',-1131,-577,31],   // 400419554
  ['K137',1008,1353,31],    // 335212752
  ['K138',-711,-640,35],    // 403234816
]
type Deck={a:number;z:number;span:number}
const plans=new WeakMap<Course,Deck[]>()
function decks(c:Course){
  let plan=plans.get(c)
  if(plan)return plan
  plan=[]
  for(const [code,west,east,span] of approaches){
    const st=c.stations.find(s=>s.stop.code===code)
    if(!st)continue
    const x=st.d+c.dir*west,y=st.d+c.dir*east
    const a=Math.min(x,y),z=Math.max(x,y)
    plan.push({a,z,span:(z-a)/Math.round((z-a)/span)})
  }
  plans.set(c,plan)
  return plan
}
export function jungangViaduct(b:Batch,start:number,end:number){
  const c=b.course,mid=(start+end)/2
  if((c.line.code!=='Kc'&&c.line.code!=='Kf')||c.tunnel(mid))return false
  const deck=decks(c).find(q=>mid>=q.a&&mid<q.z)
  if(!deck){
    // The river bitmap starts east of the actual west abutment.
    const st=c.nearest(mid),offset=c.dir*(mid-st.d)
    return st.stop.code==='K129'&&offset>=310&&offset<=440
  }
  // The upper slabs under each track and the parapets come from way.ts.
  // Tie the slabs together across the full width of any passing loops.
  const width=(d:number)=>gapAt(c,d)+5.76-2*Math.min(0,sidingAt(c,d))
  const centre=(d:number)=>gapAt(c,d)/2
  b.sweep('cement',start,end,[[-.5,-1.56],[-.5,-1.19],[.5,-1.19],[.5,-1.56],[-.5,-1.56]],
    0xbfbeb6,2,3,centre,undefined,false,width)
  for(const side of [-1,1]){
    const edge=(d:number)=>centre(d)+side*(width(d)/2-.23)
    b.sweep('cement',start,end,[[-.18,-1.32],[-.18,-.42],[.18,-.42],[.18,-1.32]],0xaca99f,2,3,edge)
    b.sweep('steel',start,end,[[-.21,-.56],[-.21,-.46],[.21,-.46],[.21,-.56]],0x8b9292,1,3,edge)
  }
  const {a,z,span}=deck
  for(let i=Math.max(0,Math.ceil((start-a)/span));a+i*span<end;i++){
    const d=a+i*span
    if(d>z+.01)break
    const x=centre(d),w=width(d)
    const h=Math.max(4.1,b.frame(d).y-c.surfaceLevel(d)+1.5)
    b.box('cement',d,x,-2.1,w-.58,.94,2.14,0xbcb7a9)
    const count=Math.max(1,Math.round(w/8))
    for(let j=0;j<count;j++){
      const at=x+w*((j+.5)/count-.5)
      b.box('column',d,at,-2.56-h/2,2.25,h,1.84,0x9f9c91)
      b.box('cement',d,at,-2.76,3.72,.49,1.94,0xb3ae9f)
      for(const side of [-1,1])b.box('steel',d,at+side*1.19,-1.58,.74,.18,.95,0x565958)
    }
  }
  return true
}
