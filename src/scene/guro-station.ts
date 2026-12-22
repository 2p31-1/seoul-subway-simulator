import {platformDetails,type PlatformDetails} from './platform-details.ts'
import type {Course,Platform} from '../course.ts'
import type {Apron} from './openStation.ts'
import type {signs} from './signs.ts'
import {stationSurvey,type Survey} from './station-survey.ts'
import {type Batch,HALF,PI} from './geometry.ts'
import {guroLayout,guroStation} from './guro-yard.ts'

// OSM 311747051, 311747054, 311747052, 311747057, 311747055.
// Face 1 is on the north side. Each of the other four islands serves
// a pair of tracks. Keep the ordering independent of the driver's view.
export function guroAprons(c:Course,st:Platform):Apron[]{
  const p=guroLayout(c,guroStation(c)!)!.positions
  const s=c.dir,e=st.edge
  const span=(a:number,b:number,fence=0)=>({left:Math.min(a,b),right:Math.max(a,b),fence})
  return [
    span(p[0]+s*e,p[0]+s*9.16,s),
    ...[1,3,5,7].map(i=>span(p[i]-s*e,p[i+1]+s*e))
  ]
}

type Signs=ReturnType<typeof signs>
type Bench=(d:number,x:number,s:number)=>void
const ivory=0xe0e0d9,frame=0x9ea8a6,pane=0x39494f,green=0x53776f
const transfer=-21.6,deck=7.46
type Distance=(t:number)=>number

function flight(b:Batch,at:Distance,q:number,start:number,end:number,w:number,f:number){
  const a=at(start),z=at(end),rise=deck-f,run=z-a,mid=(a+z)/2
  const length=Math.hypot(rise,run),pitch=Math.atan(rise/run)
  const steps=Math.ceil(rise/.17)
  for(let i=0;i<steps;i++){
    const d=a+run*(i+.5)/steps,h=f+rise*(i+1)/steps
    b.box('cement',d,q,h-.133,w,.267,Math.abs(run)/steps+.015,0xb8bab6)
  }
  b.box('base',mid,q,(f+deck)/2-.36,w+.24,.41,length+.25,ivory,0,pitch)
  b.box('base',mid,q,(f+deck)/2+3.17,w+.56,.18,length+.27,frame,0,pitch)
  for(const side of [-1,1]){
    const u=q+side*(w/2+.06),h=(f+deck)/2
    b.box('base',mid,u,h+.56,.159,1.44,length,ivory,0,pitch)
    b.box('steel',mid,u,h+2.14,.076,1.67,length,pane,0,pitch)
    b.box('base',mid,u,h+3.01,.23,.4,length,ivory,0,pitch)
    b.rod('steel',b.coord(a,u-side*.139,f+.92),b.coord(z,u-side*.139,deck+.92),.04,frame)
    for(let j=0;j<=9;j++){
      const d=a+run*j/9,y=f+rise*j/9
      b.box('paint',d,u,y+2.1,.124,2.07,.099,ivory)
    }
  }
  for(let i=1;i<=3;i++)b.box('lamp',a+run*i/4,q,f+rise*i/4+3,.11,.055,1.49,0xe2f0f4,0,pitch)
}

function canopy(b:Batch,at:Distance,apron:Apron,q:number,front:number,end:number,f:number,
  active:boolean,labels:Signs,bench:Bench,survey:Survey,detail:PlatformDetails){
  const plinth=detail.baseHeight??.58
  const framePaint=survey.beam??green
  const w=apron.right-apron.left
  const ridge=5.23,h=4.77,navy=0x356a9f
  // Leave the centre clear above the glazed stairs, preserving the
  // narrow covered strips at each platform edge for changing trains.
  for(const side of [-1,1]){
    const edge=q+side*(w/2+.32),inner=q+side*1.58
    const slope=(x:number)=>ridge-(ridge-h)*Math.abs(x-q)/(w/2+.32)
    for(const [a,z,left] of [[-101.5,front-13.5,q],[front-13.5,front+14.4,inner],[front+14.4,end,q]]){
      const start=Math.min(at(a),at(z)),last=Math.max(at(a),at(z))
      const top=slope(left)
      // Blue weather skin above the olive-grey underside.
      b.sweep('paint',start,last,[[left,top],[edge,h],[edge,h-.14]],0x5285ac)
      b.sweep('roof-deck',start,last,[[edge,h-.14],[left,top-.14]],detail.ceiling??0x5285ac,.8,3.2,undefined,()=>2.6)
    }
    const a=Math.min(at(-101.5),at(end)),z=Math.max(at(-101.5),at(end))
    b.sweep('base',a,z,[[edge,h-.284],[edge,h+.041],[edge-side*.06,h+.041]],navy)
    const strip=edge-side*1.05
    b.sweep('steel',a,z,[[strip-.1,h-.23],[strip-.1,h-.08],[strip+.1,h-.08],[strip+.1,h-.23]],framePaint)
    for(let t=-99.8;t<end-1.6;t+=3.3)b.box('lamp',at(t),strip,h-.257,.142,.058,3.07,0xd9e7ed)
  }
  for(let i=0;i<29;i++){
    const t=-98.2+i*7.13,d=at(t)
    if(Math.abs(t-front)<15.25)continue
    b.box('paint',d,q,(h+f)/2,.34,h-f,.34,survey.postColor??green)
    b.box('steel',d,q,f+plinth/2,.42,plinth,.42,survey.base??0x85898a)
    b.box('base',d,q,h-.102,w+.56,.18,.159,framePaint)
    for(const side of [-1,1]){
      b.rod('paint',b.coord(d,q,h-1.27),b.coord(d,q+side*1.58,h-.18),.088,framePaint,.127)
      b.face(labels.pole,d,q+side*.176,f+1.6,.311,.51,side*HALF)
    }
    const pos=at(t+3.58)
    if(Math.abs(t+3.58-front)<16.41||t>94)continue
    if(i%3===0){
      b.box('base',pos,q,h-.85,.12,.733,3.71,0x384b57)
      for(const k of [-1,1]){
        b.box('steel',pos+k*1.26,q,h-.38,.047,.73,.063,frame)
        b.face(labels.nameFor(k>0),pos,q+k*.067,h-.85,3.59,.701,k*HALF)
      }
    }else if(i%3===1)bench(pos,q,q>0?1:-1)
    else if(active){
      b.box('rubber',pos,q,h-.94,2.46,.71,.16,0x1a2528)
      for(const k of [-1,1]){
        b.face(i%2?labels.platform:labels.led,pos+k*.09,q,h-.94,2.4,.64,k===1?PI:0)
        b.box('steel',pos,q+k*.89,h-.44,.047,.78,.051,frame)
      }
    }
  }
  const start=at(end)
  b.box('base',start,q,f+2.53,2.42,.614,.153,0x172336)
  const s=b.course.dir
  b.face(labels.exit,start-s*.089,q,f+2.53,2.31,.55,s>0?0:PI)
}

// Relative to the shared platform centre. Positive t points towards
// Guil / Gasan; u is positive towards Gyeongin-ro (platform 1).
export function buildGuro(b:Batch,st:Platform,aprons:Apron[],labels:Signs,f:number,bench:Bench){
  const detail=platformDetails(b.course.line.code,st.stop.code,0)
  const survey=stationSurvey(b.course.line.code,st.stop.code)
  const c=b.course,s=c.dir,d=guroStation(c)!
  const at=(t:number)=>d+t*s
  const {positions:p,player}=guroLayout(c,d)!
  const x=(u:number)=>p[2]+s*(u-.3)
  const grade=(t:number)=>c.surfaceLevel(at(t))-c.frame(at(t)).y-.24
  const centres=aprons.map(a=>(a.left+a.right)/2)
  const beam=(t:number,q:number,y:number,w:number,h:number,l:number,color=ivory)=>
    b.box('base',at(t),q,y,w,h,l,color)
  const ground=(t:number,q:number,w:number,l:number,top:number)=>{
    const bottom=grade(t)
    b.box('cement',at(t),q,(bottom+top)/2,w,top-bottom,l,0xb9b9b1)
  }
  // The ticket hall (OSM 252928033) spans the tracks beyond the last
  // doors. Roof breaks and stair enclosures follow the KORAIL cab views
  // vVKWyFbRGKY 48:16 / S9hQu2RW5nw 31:20. Heights are estimated.
  const wing=(a:number,z:number,l:number,r:number,color:number)=>{
    const t=(a+z)/2,q=x((l+r)/2),w=r-l,len=z-a
    beam(t,q,6.99,w,.96,len,0xbebdb5)
    beam(t,q,9.36,w,3.82,len,ivory)
    beam(t,q,11.34,w+.53,.34,len+.58,0xc5c8c3)
    b.box('paint',at(t),q,11.58,w+.23,.18,len+.28,color)
    for(const u of [l,r])beam(t,x(u),11.75,.21,.41,len+.62,frame)
    for(let i=l+1.22;i<r-.5;i+=1.22)beam(t,x(i),11.684,.037,.04,len+.1,0x9ea5a6)
    for(let i=a+.3;i<z;i+=1.64)beam(i,q,6.36,w,.30,.21,0x676b69)
    for(const v of [a,z]){
      beam(v,q,11.18,w+.48,.18,.68,0xb2b5b2)
      beam(v,q,11.51,w+.52,.49,.45)
    }
  }
  wing(124.1,143.9,2,21.4,0x55798a)
  wing(129.6,143.9,-30.1,2,0x4482a0)
  wing(128.7,143.9,-58.6,-30.1,0x74645a)
  for(const [a,z,l,r] of [[124.7,168.9,21.4,35.7],[127.4,160.1,-77.4,-58.6],[83.5,127.4,-72.5,-58.6]]){
    wing(a,z,l,r,0x818888)
    const t=(a+z)/2,q=x((l+r)/2)
    ground(t,q,r-l,z-a,6.53)
    for(const side of [-1,1]){
      const u=x(side<0?l-.06:r+.06)
      beam(t,u,3.43,.09,6.17,z-a,ivory)
      b.box('steel',at(t),u,9.32,.14,1.85,z-a-2.2,pane)
      for(let i=a+1.2;i<z-1;i+=1.42)beam(i,u,9.32,.2,1.87,.07,frame)
      for(let i=a+2.4;i<z-2;i+=5.2){
        b.box('steel',at(i),u,4.66,.15,.64,2.46,pane)
        beam(i,u,4.66,.21,.65,.08)
        if(r<0&&side>0){
          beam(i,u+s*.23,3.69,.45,.79,1.3,0xb9c2bc)
          for(let j=-2;j<=2;j++)beam(i,u+s*.47,3.69+j*.106,.043,.035,1.08,0x606867)
        }
      }
      const v=side>0?z:a
      b.box('steel',at(v+side*.081),q,9.43,r-l-2.1,1.74,.142,pane)
      for(let i=l+1.16;i<r-1;i+=1.5)beam(v+side*.15,x(i),9.43,.114,1.78,.095,frame)
      if(side>0){
        b.box('steel',at(v+.086),q,2.24,r-l-2.1,4.56,.21,pane)
        beam(v+1.49,q,4.61,r-l,.22,3.09,0xabb4b7)
        for(let i=l+1.23;i<r-1;i+=1.68)beam(v+.2,x(i),2.29,.122,4.63,.091,frame)
      }
    }
  }
  // A single short dark window over each pair of tracks, with deeper
  // haunches at the piers. The rear face is visible from the branch.
  for(const [i,j,t] of [[0,1,124.1],[2,3,129.6],[4,5,129.6],[6,7,128.7],[8,10,128.7]]){
    const q=(p[i]+p[j])/2
    for(const side of [-1,1]){
      const end=side<0?t:143.9
      b.box('light',at(end+side*.068),q,9.51,3.56,1.48,.156,0x3f5059)
      b.box('light',at(end+side*.147),q,10.05,1.54,.054,.022,0x91a3ab)
      for(const k of [-1,1]){
        beam(end+side*.16,q+k*.88,9.51,.079,1.53,.055,frame)
        beam(end+side*.13,q,9.51+k*.78,3.83,.108,.21,frame)
        const edge=(k===s?p[i]:p[j])+k*3.72
        b.rod('base',b.coord(at(end),edge,6.09),b.coord(at(end),edge-k*3.08,6.54),.23,ivory,.43)
      }
    }
  }
  // OSM 842067227 is a separate, much narrower enclosed transfer
  // bridge; its ten stairways (842067228–37) run in opposing pairs.
  const outer=centres[0]+s*2.08,inner=centres[4]-s*2.08
  const w=Math.abs(outer-inner),mid=(outer+inner)/2
  beam(transfer,mid,6.97,w,.99,6.24,0xb4b2a9)
  beam(transfer,mid,9.07,w,3.27,6.21)
  beam(transfer,mid,10.79,w+.59,.23,6.86,frame)
  for(const side of [-1,1]){
    const t=transfer+side*3.16
    beam(t,mid,6.39,w,.34,.28,0x777d7b)
    b.box('steel',at(t),mid,9.56,w-.49,1.51,.155,pane)
    beam(t,mid,8.79,w,.105,.33,frame)
    const n=Math.ceil(w/1.53)
    for(let j=0;j<n;j++){
      const u=mid+(j+.5-n/2)*(w-.46)/n
      beam(t,u-w/(2*n),9.56,.113,1.53,.24)
      if(j%2===0)b.box('light',at(t+side*.083),u,9.56,w/n-.23,1.34,.05,0x82908e)
    }
  }
  for(const [i,apron] of aprons.entries()){
    const q=centres[i],width=apron.right-apron.left
    const end=i<2?124.2:129.4
    const front=transfer+(2-i)*.12
    for(const side of [-1,1]){
      const t=front+side*3.05
      flight(b,at,q,t+side*(side>0?12.14:11.23),t,2.52,f)
      beam(t,q,4.18,2.94,6.56,.39)
    }
    // The final stair rises beyond the last screen door, not within
    // the ordinary waiting area. Keep service rooms over each island.
    const ext=end-105.0
    ground(105+ext/2,q,width-.06,ext+.1,f-.11)
    beam(105+ext/2,q,f-.061,width,.13,ext+.1,0xb0ada5)
    flight(b,at,q,end-16.7,end,3.41,f)
    ground(end-3.25,q,3.78,6.63,4.53)
    ground((end+144)/2,q,4.18,144.4-end,6.53)
    // Service rooms fill the triangular spaces under the stair flights.
    // Narrow grilles face the tracks, below the inclined window ribbon.
    for(let j=0;j<10;j++){
      const h=f+j*.63
      beam(end-15.6+j*1.7,q,(h+f)/2,3.48,h-f+.24,1.76)
    }
    beam(144.15,q,3.16,4.29,6.51,.29)
    beam(144.39,q,1.44,1.49,2.85,.22,0x818481)
    beam(144.44,q,3.06,2.45,.16,1.09,0xb7aea5)
    for(const side of [-1,1]){
      const u=q+side*2.1
      beam((end+144)/2,u,3.4,.094,6.2,144.4-end)
      for(let j=0;j<3;j++){
        const t=end+2.1+4.26*j
        b.box('steel',at(t),u+side*.057,2.81,.083,.91,2.17,pane)
        beam(t,u+side*.102,2.81,.047,.94,.068,frame)
        beam(t,u+side*.119,2.32,.12,.092,2.28,frame)
      }
      for(let j=0;j<3;j++)b.box('steel',at(end-1.13-j*2.37),q+side*1.9,2.09,.072,.76,1.25,pane)
      for(const t of [end+.52,143.49])beam(t,u,3.29,.6,6.67,.81)
      beam(143.58,u+side*.26,3.21,.118,6.51,.19,frame)
    }
    if(i===0){
      const u=q+s*3.56
      // Short lengths, since the platform curves.
      for(const y of [.38,.73,1.09])for(let t=-105;t<105;t+=6)b.pipe('steel',at(t),at(t+6),u,f+y,.042,frame)
      for(let t=-105;t<=105;t+=2)beam(t,u,f+.59,.061,1.18,.061,frame)
    }
    const active=player<9&&Math.abs(q)<width/2+st.edge+.01
    canopy(b,at,apron,q,front,end-16.7,f,active,labels,bench,survey,detail)
  }
}
