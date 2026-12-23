import {HALF,tint} from '../geometry.ts'
import {across,along,type Shed} from './arex-parts.ts'
import {bar,ground,mass,panel,type Spot} from './arex-hall-parts.ts'
import type {Form} from './maglev.ts'
import {maglevExit} from './maglev-exit.ts'
import {maglevRamp} from './maglev-ramp.ts'
import {waterLantern} from './maglev-lantern.ts'
import {parkingRing,ringDeck} from './maglev-ring.ts'

// The concourse hangs below the platforms on a few broad piers. Both sides
// are built alike, so the plan needs no mirroring for the return course.
const panelWhite=0xe6e8e7,blue=0x3f86bd
// Only the brown light from the ground reaches the soffit, as in arex-parts.
const lining=tint(0xb9ccdc,2.6),soffit=tint(0x8d8478,1.7),grey=tint(0x9da39f,1.7)

export function maglevBody(s:Shed,form:Form){
  const {b,gap,st,labels,f}=s,c=gap/2,code=st.stop.code
  const dir=b.course.dir,w=Math.max(...s.aprons.map(p=>p.right))-c
  // Lateral offsets here are symmetrical, so q is measured from the middle.
  const q=(k:number,x:number)=>dir>0?c+k*x:s.gap-(c+k*x)
  const {from,to}=form,mid=(from+to)/2,length=to-from
  const edge=(t:number)=>f+form.base+form.rise*(1-Math.min(1,Math.abs(form.half(t)/12))**2)

  // The concourse floor lies just below the foot of the platform stairs. At
  // Long Term Parking it is level with the gallery round the end.
  const under=code==='102'?ringDeck:-5.25
  if(code==='102'){disc(s,form);parkingRing(s,from,to,w)}
  else{
    // Weather skin, soffit and the rounded rim between them.
    const rows=code==='104'?2:22,over=code==='106'?3.6:3.8
    const a=from-over,z=to+over,cols=10
    const height=(t:number,u:number)=>{
      const x=form.half(t)*u
      return f+form.base+form.rise*(1-Math.min(1,Math.abs(x/12))**2)
    }
    const at=(i:number,j:number,y:number):Spot=>{
      const t=a+(z-a)*i/rows,u=-1+2*j/cols
      return [t,q(1,form.half(t)*u),height(t,u)+y]
    }
    // The deck over the platforms is darker than the eaves outside.
    const deck=(i:number,j:number)=>{
      const t=a+(z-a)*(i+.5)/rows,x=form.half(t)*Math.abs(-1+(2*j+1)/cols)
      return t>from&&t<to&&x<w?code==='105'?grey:code==='104'?lining:soffit:lining
    }
    // Rows 6 to 13 of the middle columns make room for the lantern.
    const open=(i:number,j:number)=>code==='105'&&i>5&&i<14&&j>2&&j<7
    for(let i=0;i<rows;i++){
      for(let j=0;j<cols;j++){
        if(open(i,j))continue
        panel(s,'base',at(i,j,form.rim-.02),at(i,j+1,form.rim-.02),at(i+1,j+1,form.rim-.02),at(i+1,j,form.rim-.02),code==='105'?0xd7dad9:0xb9c0c5)
        panel(s,'paint',at(i,j,0),at(i+1,j,0),at(i+1,j+1,0),at(i,j+1,0),deck(i,j))
      }
      for(const j of [0,cols])panel(s,'paint',at(i,j,-.02),at(i+1,j,-.02),at(i+1,j,form.rim),at(i,j,form.rim),0xdfe2e2)
    }
    for(const i of [0,rows])for(let j=0;j<cols;j++)
      panel(s,'paint',at(i,j,-.02),at(i,j+1,-.02),at(i,j+1,form.rim),at(i,j,form.rim),0xdfe2e2)
    // Glazed oval ridge of Paradise City seen from outside.
    if(code==='105'){
      const y=(x:number)=>f+form.base+form.rise*(1-Math.min(1,Math.abs(x/12))**2),row=(z-a)/rows
      waterLantern(s,x=>q(1,x),{from:a+row*6,to:a+row*14,x:13*.4},y,x=>y(x)+form.rim-.02)
    }else if(form.dome){
      const r=3.8,l=12,m=16
      for(let i=0;i<m;i++){
        const u=i/m*Math.PI*2,v=(i+1)/m*Math.PI*2
        const rim=(e:number,k:number):Spot=>[l*k*Math.cos(e),q(1,r*k*Math.sin(e)),f+form.base+form.rise+(k<1?1.05:.2)]
        panel(s,'glass',rim(u,1),rim(v,1),rim(v,.72),rim(u,.72),0x67a9d6)
        bar(s,rim(u,1),rim(u,.72),.05,0xdfe3e4)
        panel(s,'glass',rim(u,.72),rim(v,.72),[0,q(1,0),f+form.base+form.rise+1.3],[0,q(1,0),f+form.base+form.rise+1.3],0x67a9d6)
      }
    }
  }

  for(const k of [-1,1]){
    const x=(o:number)=>q(k,w+.03+o)
    // White cladding with its joints, and the glazed flight behind it.
    panel(s,'base',[from,x(.04),under],[to,x(.04),under],[to,x(.04),-.4],[from,x(.04),-.4],panelWhite)
    if(code==='105')diamonds(s,x(.07),from,to,under)
    else{
      for(let t=from+2.4;t<to;t+=2.4)mass(s,'steel',t,x(.05),(under-.4)/2,.015,-.4-under,.03,0xa9afb1)
      for(let y=-1.35;y>under+.3;y-=.95)mass(s,'steel',mid,x(.05),y,.015,.03,length,0xa9afb1)
    }
    const p=from+length*.32,r=p+7.2
    if(code==='106')waves(s,x,from,to,under)
    else{
      const band:Spot[]=[[p-5,x(.09),under+.35],[p,x(.09),under+.35],[r,x(.09),.6],[r,x(.09),f+.3],[r-3.4,x(.09),f+.3],[p-5,x(.09),-1.3]]
      panel(s,'base',band[0],band[1],band[4],band[5],blue)
      panel(s,'base',band[1],band[2],band[3],band[4],blue)
      band.forEach((v,i)=>bar(s,v,band[(i+1)%band.length],.05,0xf0f2f2))
      for(const e of [.33,.66])bar(s,[p-5+(5+7.2)*e*.4,x(.1),under+.4],[r-3.4*(1-e)-1,x(.1),f+.28],.03,0xf0f2f2)
    }
    // Bright and royal blue panes under the name at Government Complex: photo 44078.
    if(code==='103')for(let i=0;i<4;i++)for(let j=0;j<3;j++)
      mass(s,'paint',r+3.4+i*2.4,x(.06),under+(j+.5)*(-.4-under)/3,.03,(-.4-under)/3-.05,2.34,(i+j*2)%4===1?0x2a3da6:0x5aa5d3)
    // Blue panes scattered over the cladding, with the name above them.
    if(code==='104')for(let i=0;i<9;i++)
      mass(s,'paint',r+2.4+(i*7%5)*2.4,x(.06),under+.43+(i*5%5)*.95,.03,.86,2.2,i%2?0x9cc6df:0xb9cbd8)
    b.face(labels.exterior,along(s,code==='106'?to-9:r+7),c+k*(w+.14),-1.25,6.4,1.28,k*HALF)
    // Giant V braces run from the piers to the eaves at Water Park.
    if(code==='105')for(const e of [-1,1])for(const o of [0,.42])
      bar(s,[mid+e*1.2,x(.6+o*.2),under-1.2],[mid+e*13,x(1.9+o*.2),edge(mid+e*13)-.05],.36,0xdadddd,'base')
    if(code==='106'&&k*dir>0)maglevRamp(s,x,p-6.5,under,labels.entrance)
    else maglevExit(s,x,p-6.5,under,labels.entrance,k*dir<0&&(code==='104'||code==='106'),
      // The road passes under the left wall of Government Complex (OSM).
      code==='103'&&k*dir>0?6.2:undefined)
  }
  // White end walls close the concourse under the girders: photo 43805.
  if(code!=='102')for(const t of [from,to]){
    panel(s,'base',[t,q(-1,w),under],[t,q(1,w),under],[t,q(1,w),-2.12],[t,q(-1,w),-2.12],panelWhite)
    for(let o=-3.6;o<=3.6;o+=1.8)mass(s,'steel',t+(t<0?-.02:.02),c+o,(under-2.12)/2,.025,-2.12-under,.02,0xa9afb1)
  }
  // End walls of the glazed stair rooms, clear of the running lines.
  for(const [t,e] of [[from,-1],[to,1]] as const)for(const k of [-1,1]){
    const o=q(k,w),i=q(k,c+2.35),n=4
    panel(s,'base',[t,o,under],[t,i,under],[t,i,f+.3],[t,o,f+.3],panelWhite)
    panel(s,'glass',[t,o,f+.3],[t,i,f+.3],[t,i,f+form.base],[t,o,f+form.base],0x4f93c4)
    // The panes are a deep blue: photos 55573 and 8822. More sheets of the
    // same thin glass, as one of them hardly tints what lies behind.
    for(const l of [.02,.04,.06,.08,.1])panel(s,'glass',[t-e*l,o,f+.3],[t-e*l,i,f+.3],[t-e*l,i,f+form.base],[t-e*l,o,f+form.base],0x154a8c)
    for(let j=0;j<=n;j++)mass(s,'paint',t+e*.03,o+(i-o)*j/n,(f+.3+f+form.base)/2,.09,form.base-.3,.1,0xe4e6e4)
    for(const y of [f+.3,f+1.8,f+3.3])mass(s,'paint',t+e*.03,(o+i)/2,y,Math.abs(i-o),.08,.1,0xe4e6e4)
    // Joints of the tiles below the glass: photo 8822.
    for(let y=under+.9;y<f;y+=.9)mass(s,'steel',t+e*.02,(o+i)/2,y,Math.abs(i-o),.025,.02,0xa9afb1)
    for(let j=1;j<6;j++)mass(s,'steel',t+e*.02,o+(i-o)*j/6,(under+f+.3)/2,.025,f+.3-under,.02,0xa9afb1)
    // Room floor between the platform end and this wall.
    const end=e<0?-18.6:18.6
    mass(s,'cement',(t+end)/2,(o+i)/2,f-.2,Math.abs(o-i),.36,Math.abs(t-end),0xa7a9a7)
  }
  panel(s,'cement',[from,q(-1,w),under],[from,q(1,w),under],[to,q(1,w),under],[to,q(-1,w),under],0x9b9d9a)
  for(let t=from+5;t<to-2;t+=(length-10)/3)for(const k of [-1,1]){
    const low=ground(s,t,q(k,w-2.4))-1
    b.pole('base',along(s,t),c+k*(w-2.4),(low+under)/2,.62,under-low,0xb3b4b0)
  }
}

/** Cladding laid in diamonds at Water Park: photos 43239 and 43240. */
function diamonds(s:Shed,q:number,from:number,to:number,under:number){
  const top=-.4,h=top-under,w=.03
  for(let t=from;t<to-h;t+=1.7)for(const k of [0,1])
    panel(s,'steel',[t+k*h,q,under],[t+k*h+w,q,under],[t+(1-k)*h+w,q,top],[t+(1-k)*h,q,top],0xa9afb1)
}
/** The glazing of Yongyu climbs and falls twice below a pale fret, with a
 * strip of windows near the ground: photo 44046. */
function waves(s:Shed,x:(o:number)=>number,from:number,to:number,under:number){
  // Heights were read as shares of the white wall between the sill and its foot.
  const wall=-.4-under,high=(e:number)=>-.4-wall*e,l=wall*.17
  const line:[t:number,y:number][]=([[from+1,.46],[-12.5,.46],[-8.6,.13],[-7,.13],[-3.6,.42],[-.4,.13],[1.2,.13],[7.2,.68]] as const).map(([t,e])=>[t,high(e)])
  for(let i=1;i<line.length;i++){
    const [a,y]=line[i-1],[c,v]=line[i]
    panel(s,'base',[a,x(.09),y-l],[c,x(.09),v-l],[c,x(.09),v+l],[a,x(.09),y+l],blue)
    for(const e of [-l,0,l])bar(s,[a,x(.1),y+e],[c,x(.1),v+e],e?.06:.03,0xf0f2f2)
    const n=Math.max(1,Math.round((c-a)/1.6))
    for(let j=i>1?1:0;j<=n;j++){
      const t=a+(c-a)*j/n,m=y+(v-y)*j/n
      bar(s,[t,x(.1),m-l],[t,x(.1),m+l],.03,0xf0f2f2)
    }
  }
  const sill=high(.86),head=high(.5)
  mass(s,'base',to-9,x(.09),(sill+head)/2,.04,head-sill,10,blue)
  for(let i=0;i<=6;i++)mass(s,'paint',to-14+i*10/6,x(.11),(sill+head)/2,.04,head-sill,.06,0xf0f2f2)
  for(const y of [sill,(sill+head)/2,head])mass(s,'paint',to-9,x(.11),y,.04,.07,10.1,0xf0f2f2)
  // One turn of the fret takes a metre.
  const f=s.f,low=f-.62,tone=0xb4bdc3
  for(let t=from+.4;t<-10;t+=1){
    for(const [a,c,y] of [[0,1,0],[.12,.8,.7],[.34,.6,.24],[.34,.8,.47]] as const)mass(s,'paint',t+(a+c)/2,x(.1),low+y,.02,.07,c-a,tone)
    for(const [a,y,v] of [[.12,0,.7],[.8,.47,.7],[.34,.24,.47]] as const)mass(s,'paint',t+a,x(.1),low+(y+v)/2,.02,v-y,.07,tone)
  }
}

/** The roof at the car park: a flat oval disc with a thick rounded rim and a
 * band of blue glass rising from it to the flat top. Photos 55573 and 19373. */
function disc(s:Shed,form:Form){
  const c=s.gap/2,dir=s.b.course.dir,low=s.f+form.base,long=29,m=44
  const at=(i:number,out:number,y:number):Spot=>{
    const e=i/m*Math.PI*2,x=(form.half(0)+out)*Math.sin(e)
    return [(long+out)*Math.cos(e),dir>0?c+x:s.gap-(c+x),low+y]
  }
  // The deck fills the walls below, as far as the disc reaches over them.
  const inner=(i:number):Spot=>{
    const e=i/m*Math.PI*2,u=long*Math.cos(e),v=form.half(0)*Math.sin(e)
    const k=Math.min(.97,25/Math.max(.01,Math.abs(u)),9.4/Math.max(.01,Math.abs(v)))
    return [u*k,across(s,c+v*k),low]
  }
  const rim:[out:number,y:number,color:number][]=[[-.2,0,0xb4b8b9],[.55,.3,0xcfd3d4],[.85,.85,0xdfe2e2],[.55,1.35,0xe4e7e7],[-.5,1.7,0xd2d7d9],[-2.4,1.9,0]]
  for(let i=0;i<m;i++){
    for(let j=1;j<rim.length;j++){
      const [u,y,color]=rim[j-1],[v,h]=rim[j]
      panel(s,'base',at(i,u,y),at(i+1,u,y),at(i+1,v,h),at(i,v,h),color)
    }
    panel(s,'base',at(i,-2.4,1.9),at(i+1,-2.4,1.9),at(i+1,-4.6,3.1),at(i,-4.6,3.1),0x2b72b4)
    bar(s,at(i,-2.4,1.93),at(i,-4.6,3.13),.05,0xe6eaeb)
    panel(s,'base',at(i,-4.6,3.1),at(i+1,-4.6,3.1),[0,across(s,c),low+3.25],[0,across(s,c),low+3.25],0xc3c9cc)
    // Pale eaves, and the brown deck between the skylights over the platforms.
    panel(s,'paint',at(i,-.2,0),at(i+1,-.2,0),inner(i+1),inner(i),lining)
    panel(s,'paint',inner(i),inner(i+1),[0,across(s,c),low],[0,across(s,c),low],soffit)
  }
  // The glazed rooms at the four corners stand out from under the disc.
  const w=Math.max(...s.aprons.map(p=>p.right))-c
  for(const t of [form.from+4,form.to-4])for(const k of [-1,1])
    mass(s,'base',t,across(s,c+k*(w-2.6)),low+.09,5.4,.16,8.2,0xc9cdce)
}
