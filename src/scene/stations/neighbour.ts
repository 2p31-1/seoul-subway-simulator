import type {Course,Platform} from '../../course.ts'
import {smoothstep} from '../../lines.ts'
import type {Batch,ProfilePoint} from '../geometry.ts'
import {gapAt} from '../way.ts'
import {platformEnd} from '../turnout.ts'

// Platforms of another line beside the ones the player uses. Offsets are
// measured to the right of the outbound track, from the mapped centre lines.
type Island={left:number,right:number,doors:boolean,post:number,deck:number,beam:number,rows:number,eave:number,rise:number,
  // Reach along the line and the shift of the axis, both from the stop towards Yongmun.
  bend?:[number,number][]}
const groups:Record<string,Island[]>={
  // Hoegi: Line 1 runs 4.7 and 18.5 m to the left (photographs 20181 and 5209).
  K118:[{left:-17.05,right:-6.25,doors:true,post:0xe0ded3,deck:0x8f9b80,beam:0x398164,rows:2.6,eave:5.1,rise:1.2}],
  // Neunggok: platforms 3 to 6, Seohae Line in the middle (27939, 27940).
  K321:[
    {left:5.86,right:14.85,doors:false,post:0xa8adb0,deck:0xb4b2a6,beam:0x818184,rows:0,eave:5.75,rise:-.5},
    {left:22.05,right:29.14,doors:false,post:0xa8adb0,deck:0xb4b2a6,beam:0x818184,rows:0,eave:5.75,rise:-.5}
  ],
  // Korea Aerospace University and Digital Media City: tracks 1 and 2 lie 11 to
  // 16 m left of the pair for Yongsan, with platform 1 outside them (26582).
  // The Seoul Station branch uses that pair and sees platform 4 instead.
  K318:[{left:-23.2,right:-17.55,doors:false,post:0xd7d5cc,deck:0x746e65,beam:0x90877e,rows:0,eave:5.04,rise:.72}],
  K316:[{left:-23.2,right:-17.65,doors:false,post:0xb4aca3,deck:0x706e71,beam:0x77757a,rows:0,eave:5.2,rise:.42}],
  'KcS K318':[{left:21.9,right:29.6,doors:false,post:0xd7d5cc,deck:0x746e65,beam:0x90877e,rows:0,eave:5.04,rise:.72}],
  'KcS K316':[{left:21.2,right:28.9,doors:false,post:0xb4aca3,deck:0x706e71,beam:0x77757a,rows:0,eave:5.2,rise:.42}],
  // Sangbong: the Gyeongchun island, platforms 4 and 5, beyond the refuge track.
  'Kc K120':[{left:-27.4,right:-17.4,doors:true,post:0xd9d5cb,deck:0x777573,beam:0xb5afa3,rows:2.6,eave:5.35,rise:1.25,
    bend:[[-8,.3],[40,-1.1],[80,-1.9],[120,-4],[160,-6]]}],
  // Jipyeong: the other island stands beyond two tracks (29779).
  K138:[{left:-23.4,right:-15.8,doors:false,post:0xdad7c9,deck:0x868170,beam:0xccbc9d,rows:0,eave:5.02,rise:.9}]
}
// Tracks along those platforms that lie too close to the player's own for the
// mapped background. Distance from the stop towards Yongmun, then the offset
// as metres (Hoegi) or as a share of the spacing between the mains (Neunggok).
const roads:Record<string,{share?:boolean,points:[number,number][]}[]>={
  K118:[{points:[[-640,-4.6],[110,-4.6],[175,-9.2]]}],
  // Sangbong: refuge track No. 3.
  'Kc K120':[{points:[[-200,-3.6],[-160,-8.4],[-120,-11.8],[-80,-12.6],[0,-12.3],[80,-12.2],[120,-13.2],[200,-15.8]]}],
  K321:[
    {share:true,points:[[-250,.466],[-120,.12],[120,.12],[250,.466]]},
    {share:true,points:[[-250,.588],[-120,.88],[120,.88],[250,.588]]}
  ]
}
const roadsOf=(c:Course,st:Platform)=>/^K[cf]/.test(c.line.code)?roads[c.line.code+' '+st.stop.code]??roads[st.stop.code]:undefined
/** Centre lines of the neighbouring tracks between `a` and `z`. */
export function neighbourRoads(c:Course,a:number,z:number){
  const st=c.nearest((a+z)/2),rows=roadsOf(c,st)
  return (rows??[]).flatMap(({share,points})=>{
    const ends=[points[0][0],points.at(-1)![0]].map(t=>st.d+t*c.dir).sort((p,q)=>p-q)
    const from=Math.max(a,ends[0]),to=Math.min(z,ends[1])
    if(to-from<.1)return []
    const axis=(d:number)=>{
      const t=(d-st.d)*c.dir,gap=gapAt(c,d)
      let j=1
      while(j<points.length-1&&points[j][0]<t)j++
      const [u,p]=points[j-1],[v,q]=points[j]
      const x=(p+(q-p)*smoothstep(u,v,t))*(share?gap:1)
      return c.dir>0?x:gap-x
    }
    return [{a:from,z:to,axis}]
  })
}
/** Axis of a neighbouring track whose trains would brush a mast at `x`. */
export const roadBeside=(c:Course,d:number,x:number)=>neighbourRoads(c,d-.1,d+.1).map(r=>r.axis(d)).find(r=>Math.abs(r-x)<1.98)
/** Stretches of a trackside fence that stay clear of the neighbouring tracks. */
export function besideNeighbours(c:Course,a:number,z:number,x:(d:number)=>number):[number,number][]{
  const roads=neighbourRoads(c,a,z)
  if(!roads.length)return [[a,z]]
  const n=Math.ceil((z-a)/2),out:[number,number][]=[]
  for(let i=0;i<n;i++){
    const u=a+(z-a)*i/n,v=a+(z-a)*(i+1)/n
    if(roads.some(r=>u<r.z&&v>r.a&&[u,v].some(d=>Math.abs(r.axis(d)-x(d))<2.4)))continue
    const last=out.at(-1)
    if(last&&u-last[1]<.01)last[1]=v
    else out.push([u,v])
  }
  return out
}
/** The overbridge at Hoegi also crosses the nearer Line 1 track. Its outer pier
 *  stands on the platform between the two. */
export function bridgeSpan(c:Course,st:Platform,lo:number,hi:number):[number,number]{
  if(st.stop.code!=='K118'||!/^K[cf]/.test(c.line.code))return [lo,hi]
  const gap=gapAt(c,st.d)
  return c.dir>0?[-10.9,hi]:[lo,gap+10.9]
}
// The mapped rows beside those tracks would lie across them.
const lines=new WeakMap<Course,[number,number][]>()
export function neighbourMapped(c:Course,x:number,z:number){
  if(!/^K[cf]/.test(c.line.code))return false
  let line=lines.get(c)
  if(!line){
    line=[]
    for(const st of c.stations??[])if(roadsOf(c,st))for(let d=st.d-650;d<st.d+650;d+=4){
      if(c.nearest(d)!==st)continue
      for(const {axis} of neighbourRoads(c,d,d+4)){const p=c.place(d+2,axis(d+2));line.push([p.x,p.z])}
    }
    lines.set(c,line)
  }
  return line.some(([u,v])=>(u-x)**2+(v-z)**2<9)
}
const list=(c:Course,st:Platform)=>/^K[cf]/.test(c.line.code)?groups[c.line.code+' '+st.stop.code]??groups[st.stop.code]:undefined

export function neighbours(b:Batch,st:Platform,f:number){
  const c=b.course,rows=list(c,st)
  if(!rows)return
  const from=platformEnd(c,st,-1),to=platformEnd(c,st,1),gap=gapAt(c,st.d)
  if(st.stop.code==='K138')rail(b,from,to,gap-st.edge-.32,f)
  for(const row of rows){
    const ends=row.bend?[row.bend[0][0],row.bend.at(-1)![0]].map(t=>st.d+t*c.dir).sort((p,q)=>p-q):[from,to]
    const [a,z]=ends,shift=(d:number)=>{
      if(!row.bend)return 0
      // Rounding may carry the last frame past the end of the table.
      const t=Math.min((d-st.d)*c.dir,row.bend.at(-1)![0]),j=Math.max(1,row.bend.findIndex(p=>p[0]>=t)),[u,p]=row.bend[j-1],[v,q]=row.bend[j]
      return c.dir*(p+(q-p)*Math.min(1,Math.max(0,(t-u)/(v-u))))
    }
    const [l,r]=c.dir>0?[row.left,row.right]:[gap-row.right,gap-row.left]
    const mid=(l+r)/2,half=(r-l)/2
    b.sweep('cement',a,z,[[l,-1.36,.17],[l,.37,.38],[l+.135,f-.15,.54],[r-.135,f-.15,.54],[r,.37,.38],[r,-1.36,.17]],0xa4a39d,2,3.2,shift)
    b.sweep('paving-open',a,z,[[l,f-.16,.55],[l,f],[r,f],[r,f-.16,.38]],0x949290,2.12,3.2,shift)
    for(const end of [a,z])b.box('cement',end,mid+shift(end),(f-1.36)/2,2*half,f+1.36,.16,0x777875)
    for(const s of [-1,1]){
      const x=mid+s*half
      const mark=x-s*.72
      b.sweep('bumps',a,z,[[mark-.152,f+.014],[mark+.152,f+.014]],0xffffff,.304,2,shift)
      if(row.doors)screens(b,a,z,x-s*.2,s,f,shift)
      else rail(b,a,z,x-s*.32,f)
    }
    roof(b,a,z,mid,half,f,row,shift)
  }
}

type Shift=(d:number)=>number
function screens(b:Batch,a:number,z:number,x:number,s:number,f:number,shift:Shift){
  const face=(y:number,h:number,material:string,color:number,out=0)=>{
    const line:ProfilePoint[]=[[x+out,y],[x+out,y+h]]
    b.sweep(material,a,z,line,color,1,3.2,shift);b.sweep(material,a,z,[line[1],line[0]],color,1,3.2,shift)
  }
  face(f,.34,'paint',0x9ba3ab)
  face(f+.34,1.74,'glass',0x8ebed6)
  b.sweep('paint',a,z,[[x-.13,f+2.08],[x-.13,f+2.74],[x+.13,f+2.74],[x+.13,f+2.08],[x-.13,f+2.08]],0xc4c9ca,1,3.2,shift)
  face(f+2.36,.07,'paint',0x6fc3b1,s*.14)
  face(f+2.36,.07,'paint',0x6fc3b1,-s*.14)
  const n=Math.round((z-a)/2.5)
  for(let i=0;i<=n;i++)b.box('steel',a+(z-a)*i/n,x+shift(a+(z-a)*i/n),f+1.06,.12,2.1,.17,0x9da5a9)
}

function rail(b:Batch,a:number,z:number,x:number,f:number){
  const bays=Math.round((z-a)/3.4),pitch=(z-a)/bays
  for(let i=0;i<bays;i++){
    const u=a+i*pitch+.35,v=a+(i+1)*pitch-.35
    for(const h of [.18,1.12])b.box('steel',(u+v)/2,x,f+h,.05,.05,v-u,0xb4b9bb)
    for(const d of [u,v])b.box('steel',d,x,f+.56,.05,1.12,.05,0xb4b9bb)
    for(let j=1;j<6;j++){
      const d=u+(v-u)*j/6
      for(const s of [-1,1])b.quad('steel',b.coord(d-s*.012,x,f+.2),b.coord(d+s*.012,x,f+.2),b.coord(d+s*.012,x,f+1.1),b.coord(d-s*.012,x,f+1.1),0xb4b9bb)
    }
  }
}

function roof(b:Batch,a:number,z:number,mid:number,half:number,f:number,row:Island,shift:Shift){
  const w=half+.35,at=(q:number)=>row.eave+row.rise*(1-(q/w)**2)
  const top:ProfilePoint[]=Array.from({length:7},(_,i)=>[-w+2*w*i/6,at(-w+2*w*i/6)] as ProfilePoint)
  const centre=(d:number)=>mid+shift(d)
  b.sweep('base',a,z,top.map(([q,y])=>[q,y+.08] as ProfilePoint),0x9aa19f,2,3.2,centre)
  b.sweep('roof-deck',a,z,[...top].reverse(),row.deck,.8,3.2,centre,()=>1.5)
  for(const s of [-1,1])
    b.sweep('paint',a,z,[[s*w-.05,at(w)+.1],[s*w-.05,at(w)-.2],[s*w+.05,at(w)-.2],[s*w+.05,at(w)+.1]],row.beam,1,3.2,centre)
  const n=Math.round((z-a)/7.3),pitch=(z-a)/n
  for(let i=0;i<n;i++){
    const d=a+(i+.5)*pitch,mid=centre(d)
    for(let j=1;j<top.length;j++){
      const [p,y]=top[j-1],[q,h]=top[j]
      b.rod('paint',b.coord(d,mid+p,y-.12),b.coord(d,mid+q,h-.12),.14,row.beam,.22)
    }
    for(const q of row.rows?[-row.rows,row.rows]:[0])b.pole('paint',d,mid+q,(f+at(q)-.2)/2,.2,at(q)-.2-f,row.post)
  }
  for(const s of [-1,1])b.sweep('lamp',a+2,z-2,[[s*half*.62-.07,at(half*.62)-.34],[s*half*.62+.07,at(half*.62)-.34]],0xfff4de,1,3.2,centre)
}
