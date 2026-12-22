import {PI,tint} from '../geometry.ts'
import {along,crossBoard,ends,type Point,type Shed} from './arex-parts.ts'
import {bar,mass,type Spot} from './arex-hall-parts.ts'
import {terminalDome} from './maglev-dome.ts'

// Terminal 1 stop (101), inside the transportation centre. White lined
// platforms with a level concourse, and a green-tinted glass vault on
// white ribs over the tracks. Photos 1005, 20090, 20494 and 8790 to 8854.
const white=0xe6e8e7,panel=0xc9ced1

export function maglevTerminal(s:Shed){
  const {b,st,aprons,labels,a,z,f,gap}=s,c=gap/2
  const lo=Math.min(...aprons.map(p=>p.left)),hi=Math.max(...aprons.map(p=>p.right))
  ends(s)
  terminalDome(s)
  b.sweep('cement',a,z,[[lo,-1.36],[lo,-.42],[hi,-.42],[hi,-1.36]],0x8b8c88,2.2)
  // The vault stands on the door heads beside the platforms.
  const vault=(half:number,foot:number,rise:number,n:number):Point[]=>Array.from({length:n+1},(_,i)=>{
    const t=PI*(1-i/n)
    return [c+half*Math.cos(t),foot+rise*Math.sin(t)]
  })
  const tube=(from:number,to:number,line:Point[],step:number)=>{
    for(let i=1;i<line.length;i++)b.sweep('glass',from,to,[line[i-1],line[i]],0x8fc4b0)
    const n=Math.round((to-from)/step)
    for(let i=0;i<=n;i++){
      const d=from+(to-from)*i/n
      for(let j=1;j<line.length;j++)b.rod('paint',b.coord(d,...line[j-1]),b.coord(d,...line[j]),.13,white)
    }
    for(let j=1;j<line.length-1;j++){
      const [x,y]=line[j]
      b.sweep('paint',from,to,[[x-.04,y-.05],[x-.04,y+.05],[x+.04,y+.05],[x+.04,y-.05]],white)
    }
  }
  tube(a,z,vault(c+st.edge+.1,f+3.05,3.1,10),3.1)
  // Outside the hall the vault comes down to low walls with a green floor.
  const [from,to]=[along(s,19),along(s,62)].sort((p,q)=>p-q)
  tube(from,to,vault(c+4.4,.25,6.3,12),3.3)
  for(const k of [-1,1]){
    const x=c+k*(c+4.4)
    b.sweep('cement',from,to,[[x+k*.15,-1.2],[x+k*.15,.35],[x-k*.15,.35],[x-k*.15,-.5]],tint(0xc3cfdf,1.4))
    b.sweep('base',from,to,[[x-k*.15,-.4],[c+k*(c+1.75),-.4]],0x2f7a44)
  }
  for(const {left,right,fence} of aprons){
    const k=fence||1,wall=k<0?left:right,track=k<0?right:left
    const curve:Point[]=[[track,f+3.05],[track+k*.5,f+3.5],[track+k*1.5,f+4.15],[track+k*3,f+4.7],[wall-k*.7,f+4.9],[wall,f+4.75]]
    // White cowl above the doors, then the truss glazing of the great hall.
    for(let i=1;i<curve.length;i++)b.sweep(i<3?'light':'glass',a,z,[curve[i-1],curve[i]],i<3?panel:0xa6cfc3)
    b.sweep('base',a,z,[curve[2],[track-k*.1,f+3.2]],0xb9c0c5)
    for(const j of [2,3,4]){
      const [x,y]=curve[j]
      b.sweep('paint',a,z,[[x-.05,y-.12],[x-.05,y+.02],[x+.05,y+.02],[x+.05,y-.12],[x-.05,y-.12]],white)
    }
    b.sweep('glass',a,z,[[wall,f+.15],[wall,f+4.75]],0xa6cfc3)
    for(const y of [.15,1.6,3.1])b.sweep('paint',a,z,[[wall-k*.06,f+y-.04],[wall-k*.06,f+y+.04],[wall+k*.06,f+y+.04],[wall+k*.06,f+y-.04]],white)
    // Curved ribs lean in from the glazing.
    const bays=Math.round((z-a)/3.1)
    for(let i=0;i<=bays;i++){
      const d=a+(z-a)*i/bays
      for(let j=3;j<curve.length;j++)b.rod('paint',b.coord(d,curve[j-1][0],curve[j-1][1]-.06),b.coord(d,curve[j][0],curve[j][1]-.06),.07,white,.14)
      const line:Point[]=[[wall-k*.2,f],[wall-k*.24,f+1.8],[wall-k*.5,f+3.3],[wall-k*1.2,f+4.4],[wall-k*2.2,f+4.72]]
      for(let j=1;j<line.length;j++)b.rod('paint',b.coord(d,...line[j-1]),b.coord(d,...line[j]),.12,white,.2)
    }
    for(const y of [.62,1.02])b.sweep('steel',a,z,[[wall-k*.42,f+y],[wall-k*.42,f+y+.05],[wall-k*.47,f+y+.05],[wall-k*.47,f+y]],0xb7bdbf)
    const m=(left+right)/2
    for(let d=a+1.5;d<z;d+=2.9)for(const o of [-1,1])b.pole('lamp',d,m+o*.9,f+4.68,.11,.03,0xfff8ea)
    // Timber slabs on steel legs, photo 20494.
    for(const t of [-10,-2,10])for(const o of [-1,1]){
      const d=st.d+t+o*.95
      b.box('paint',d,wall-k*1.05,f+.43,.46,.07,1.8,0xb4562c)
      for(const e of [-.7,.7])b.box('steel',d+e,wall-k*1.05,f+.2,.36,.4,.05,0x9da3a6)
    }
    crossBoard(b,labels.led,st.d+5,m,f+2.8,2,.44,f+4.7)
    crossBoard(b,labels.platform,st.d-5,m,f+2.8,2.3,.46,f+4.7)
    crossBoard(b,labels.exit,along(s,-12),m,f+2.85,1.6,.4,f+4.7)
    // Blue ticket gates at the terminal end of the level concourse.
    for(let i=0;i<4;i++){
      const x=m-1.8+i*1.2,d=along(s,-15.6)
      b.box('steel',d,x,f+.46,.2,.92,1.5,0xc3c8cb)
      b.box('paint',d,x,f+.95,.22,.08,1.55,0x2c57a8)
      for(const e of [-1,1])b.box('paint',d+e*.76,x,f+.5,.21,.98,.05,0x2c57a8)
    }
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
