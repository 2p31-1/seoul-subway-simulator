import {tint} from '../geometry.ts'
import {along,crossBoard,ends,type Point,type Shed} from './arex-parts.ts'
import {bar,mass,type Spot} from './arex-hall-parts.ts'
import {terminalDome} from './maglev-dome.ts'
import {airportFront} from './maglev-airport.ts'

// Terminal 1 stop (101), inside the transportation centre. One white lined
// island between the guideways, which are 13 m apart (OSM). Each track has a
// green-tinted glass vault of its own on white ribs, with a green maintenance
// walk on the outer side. Photos 1005, 20494, 43822 and 52908, cab frames
// 8790 and 55733 to 55738. Heights are read from the photographs.
const white=0xe6e8e7,panel=0xc9ced1
/** Outer half width of the vault beside the platform. */
const reach=3.9

export function maglevTerminal(s:Shed){
  const {b,st,aprons,labels,a,z,f,gap}=s
  const {left,right}=aprons[0],m=(left+right)/2,head=f+3.05
  ends(s)
  terminalDome(s)
  airportFront(s)
  b.sweep('cement',a,z,[[-reach,-1.36],[-reach,-.42],[gap+reach,-.42],[gap+reach,-1.36]],0x8b8c88,2.2)
  const tube=(from:number,to:number,line:Point[],step:number)=>{
    for(let i=1;i<line.length;i++)b.sweep('glass',from,to,[line[i-1],line[i]],0x8fc4b0)
    const n=Math.round((to-from)/step)
    for(let i=0;i<=n;i++){
      const d=from+(to-from)*i/n
      for(let j=1;j<line.length;j++)b.rod('paint',b.coord(d,...line[j-1]),b.coord(d,...line[j]),.12,white,.24)
    }
    for(let j=1;j<line.length-1;j++){
      const [x,y]=line[j]
      b.sweep('paint',from,to,[[x-.04,y-.05],[x-.04,y+.05],[x+.04,y+.05],[x+.04,y-.05]],white,1,6.4)
    }
  }
  const [from,to]=[along(s,st.half),along(s,62)].sort((p,q)=>p-q)
  for(const [track,k] of [[left,-1],[right,1]]){
    // k points away from the platform. In the hall the vault rises from a low
    // wall beyond the track and lands on the heads of the screen doors.
    const axis=track+k*st.edge,foot=.25,land=Math.PI-Math.acos((st.edge+.1)/reach)
    const rise=(head-foot)/Math.sin(land)
    tube(a,z,Array.from({length:10},(_,i)=>{
      const t=land*i/9
      return [axis+k*reach*Math.cos(t),foot+rise*Math.sin(t)] as Point
    }),3.4)
    // Beyond the platform it is a full arch over the one track.
    const open:Point[]=Array.from({length:11},(_,i)=>{
      const t=Math.PI*i/10
      return [axis+k*(.65+3.25*Math.cos(t)),foot+5.6*Math.sin(t)]
    })
    tube(from,to,open,3.6)
    const [low,high]=[Math.min(a,from),Math.max(z,to)],wall=axis+k*reach
    b.sweep('cement',low,high,[[wall+k*.15,-1.2],[wall+k*.15,.35],[wall-k*.15,.35],[wall-k*.15,-.5]],tint(0xc3cfdf,1.4))
    b.sweep('base',low,high,[[wall-k*.15,-.06],[axis+k*1.75,-.06],[axis+k*1.75,-.7]],0x2f7a44)
    const inner=axis-k*2.6
    b.sweep('cement',from,to,[[inner-k*.15,-1.2],[inner-k*.15,.35],[inner+k*.15,.35],[inner+k*.15,-.7]],tint(0xc3cfdf,1.4))
    // White cowl above the doors, curving back towards the vault.
    const cowl:Point[]=[[track,head],[track-k*.42,f+3.1],[track-k*.36,f+3.6],[track-k*.05,f+4.05],[track+k*.5,f+4.3]]
    for(let i=1;i<cowl.length;i++)b.sweep('light',a,z,[cowl[i-1],cowl[i]],i===1?0x9aa1a4:i===2?panel:0xbfc4c6)
  }
  // Tube posts carry the boards. The hall above is open to the shell.
  const posts=[-10.5,10.5]
  for(const t of posts){
    const d=st.d+t
    for(const o of [-1,1])b.pole('paint',d,m+o*1.7,f+1.9,.13,3.8,0xeceeec)
    b.box('paint',d,m,f+3.74,3.5,.12,.12,0xeceeec)
    b.box('paint',d,m,f+.03,3.8,.06,.5,0xb7bdbf)
  }
  const roof=f+3.7
  crossBoard(b,labels.led,st.d-10.5,m,f+2.95,2.2,.48,roof)
  crossBoard(b,labels.platform,st.d+10.5,m,f+2.95,2.3,.46,roof)
  // Timber slabs on steel legs, photo 20494.
  for(const t of [-6,0,6])for(const o of [-1,1]){
    const d=st.d+t+o*.95
    b.box('paint',d,m,f+.43,.9,.07,1.8,0xb4562c)
    for(const e of [-.7,.7])b.box('steel',d+e,m,f+.2,.7,.4,.05,0x9da3a6)
  }
  // Photo wall between the tubes at the outer end: white base, blue frame.
  const end=along(s,st.half-.35),w=right-left-1.2
  b.box('paint',end,m,f+.55,w,1.1,.3,0xe4e6e6)
  b.box('paint',end,m,f+2,w,1.8,.24,0x2f6fb4)
  const face=along(s,st.half-.5)
  for(const [o,colour] of [[-1,0x7fa3bd],[0,0x15181b],[1,0x9fb4bf]])b.box('paint',face,m+o*w*.325,f+2,w*.3,1.45,.05,colour)
  // Blue ticket gates at the terminal end of the level concourse.
  b.box('paint',along(s,-st.half+4.4),m,f+3.1,4.9,.12,.12,0xeceeec)
  for(const o of [-1,1])b.pole('paint',along(s,-st.half+4.4),m+o*2.4,f+1.55,.09,3.1,0xeceeec)
  crossBoard(b,labels.exit,along(s,-st.half+4.4),m,f+2.6,1.6,.4,f+3.1)
  for(let i=0;i<5;i++){
    const x=m-2.4+i*1.2,d=along(s,-st.half+2.6)
    b.box('steel',d,x,f+.46,.2,.92,1.5,0xc3c8cb)
    b.box('paint',d,x,f+.95,.22,.08,1.55,0x2c57a8)
    for(const e of [-1,1])b.box('paint',d+e*.76,x,f+.5,.21,.98,.05,0x2c57a8)
  }
}

/** The white arch that carries the guideway where it bends before 104. */
export function paradiseArch(s:Shed){
  const {gap}=s,c=gap/2,t=-82,half=15.5,n=26,colour=tint(0xf4f6f7,1.15)
  const at=(e:number):Spot=>[t,c+half*Math.cos(e),-7.4+24*Math.sin(e)]
  for(let i=0;i<n;i++){
    const [,q,y]=at(Math.PI*i/n),[,u,v]=at(Math.PI*(i+1)/n)
    // The arch is symmetrical, so both courses share the same offsets.
    s.b.box('base',along(s,t),(q+u)/2,(y+v)/2,Math.hypot(u-q,v-y)+.25,1.25,1.5,colour,0,0,Math.atan((v-y)/(u-q)))
  }
  mass(s,'base',t,c,-2.5,2*half*.97,1.25,1.5,0xf0f2f2)
  for(const k of [-1,1])for(const x of [4.2,7.6,11]){
    const e=Math.acos(x/half)
    bar(s,[t,c+k*x,-1.9],[t,c+k*x,-7.4+24*Math.sin(e)-.6],.035,0xd9dcdd)
    bar(s,[t,c+k*x,-1.9],[t,c+k*x,-1.3],.09,0xe3e5e5)
  }
  for(const k of [-1,1])mass(s,'base',t,c+k*half,-6.6,3.4,.8,3.4,0x6e3f33)
}
