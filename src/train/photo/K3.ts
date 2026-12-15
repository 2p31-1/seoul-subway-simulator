import type {TrainSpec} from '../fleet.ts'
import type {CarSpace} from '../shell.ts'
import {placard} from '../printing.ts'
import {
  type CoachMesh,type Finish,type Rect,type Surface,type UV,type V,
  alloy,chrome,clamp,flatAt,gel,glyph,ink,led,mix,paint,pane,rubber,sideAt,sides,trim
} from '../geometry.ts'

// Seoul Metro 316, Dawonsys second batch, 3016 / 3916.
// https://www.korea.net/NewsFocus/Korea_in_photos/view?articleId=210686 (3016)
// https://www.wikitree.co.kr/articles/731655 (3916, red lower markers)
// https://traffic.gwangtori.com/5 (343, side treatment and equipment)
// Heights and contours estimated by scaling the three views to the bodyshell.
const black=0x10151a,graphite=0x2d3239,steel=0xa5acaf
const fascia:Finish=[.165,.24,.075,1]
const stainless:Finish=[.26,.43,.16,2]
type Project=(depth?:number)=>Surface

// Clip a printed rectangle into narrow vertical strips to follow the glass.
// Looking at the front from the track, positive local X is on the left.
function decal(m:CoachMesh,mat:Finish,rect:Rect,S:Surface,x:number,y:number,w:number,h:number){
  const [u,v,r,t]=rect,n=w>.6?12:4
  for(let i=0;i<n;i++){
    const a=x+w*(.5-i/n),b=a-w/n
    m.card(mat,[u+r*i/n,v,r/n,t],S(a,y+h/2),S(b,y+h/2),S(b,y-h/2),S(a,y-h/2))
  }
}

function badge(m:CoachMesh,P:Project){
  const y=1.741,S=P(.039),center=S(0,y)
  m.rod(chrome,steel,P()(0,y),P(.031)(0,y),.099,22)
  m.rod(trim,graphite,P(.03)(0,y),P(.037)(0,y),.092,22)
  const [u,v,w,h]=placard.emblem
  const uv=(a:number,b:number):UV=>[u+(.5-a/2)*w,1-v-(.5-b/2)*h]
  const edge=(t:number)=>S(.09*Math.cos(t),y+.09*Math.sin(t))
  const tex=(t:number)=>uv(Math.cos(t),Math.sin(t))
  for(let i=0;i<22;i++){
    const a=Math.PI*i/11,b=Math.PI*(i+1)/11
    m.quad(glyph,0xffffff,edge(a),edge(b),center,center,[tex(a),tex(b),uv(0,0),uv(0,0)])
  }
}

function lights(m:CoachMesh,P:Project,s:number,rear:boolean){
  // The plated crossbar enters each lamp between two banks of LEDs.
  const strip=(mat:Finish,c:number,d:number,a:number,b:number,
    x0:number,x1:number,x2=x0,x3=x1)=>{
    m.patch(mat,c,(u,v)=>P(d)(s*mix(mix(x0,x1,u),mix(x2,x3,u),v),mix(a,b,v)),8,1)
  }
  strip(rubber,0x06090d,.009,1.415,1.55,1.001,1.472,.813,1.504)
  strip(rubber,0x06090d,.009,1.55,1.696,.813,1.504,.94,1.473)
  strip(stainless,0xb3bdc3,.016,1.429,1.55,1.012,1.456,.833,1.484)
  strip(stainless,0xb3bdc3,.016,1.55,1.681,.833,1.484,.953,1.454)
  strip(fascia,black,.02,1.44,1.55,1.021,1.442,.85,1.473)
  strip(fascia,black,.02,1.55,1.67,.85,1.473,.961,1.442)
  strip(stainless,0xd4dcde,.025,1.498,1.60,.993,1.401,.85,1.401)
  strip(stainless,0xe4e9ea,.017,1.49,1.608,0,1.018,0,.842)
  for(const upper of [true,false]){
    const a=upper?.966:1.104,b=1.426
    const y=upper?1.634:1.46,lit=upper!==rear
    const color=lit?(rear?0xff1023:0xfffaeb):0x687078
    strip(trim,0x48515a,.026,y-.032,y+.032,a-.023,b+.01)
    strip(lit?gel:alloy,lit?(rear?0xf02931:0xcfd9e0):0x636b71,.028,y-.025,y+.025,a,b)
    const n=m.distant?3:upper?11:8
    for(let i=0;i<n;i++){
      const left=mix(a,b,(i+.061)/n),right=mix(a,b,(i+.94)/n)
      m.sheet(lit?led:chrome,color,P(.031),s*left,y-.019,s*right,y+.019)
    }
    if(lit){
      for(const t of [.25,.75])m.sticker(pane,[rear?4:2,0,1,1],P(.066),s*mix(a,b,t),y,.51,.234)
    }
  }
}

function runningGear(m:CoachMesh,f:TrainSpec,g:CarSpace){
  const front=-f.length/2,y=f.floor-.324
  const at=(x:number,h:number,z:number):V=>[x,h,front+z]
  m.box(rubber,0x14171a,at(0,y-.073,.55),[2.55,.57,.17])
  m.box(trim,0x464b4e,at(0,y,.254),[.55,.285,.624])
  m.housing(trim,0x5a6065,at(0,y,-.082),[.383,.357,.213],.045)
  const plate=flatAt(front-.19)
  m.round(rubber,0x151b21,plate,.063,y,.188,.239,.009)
  m.rod(alloy,0x777c7e,at(-.11,y,-.17),at(-.038,y,-.298),.083,9,.046)
  m.rod(rubber,0x171b1d,at(-.038,y,-.297),at(-.038,y,-.3),.026,8)
  m.box(rubber,0x1c2027,at(0,.561,-.05),[.442,.217,.199])
  m.housing(trim,0x4b525c,at(0,.58,-.151),[.384,.132,.058],.017)
  for(const s of sides){
    m.fill(paint,0xffc322,flatAt(front-.181),[[s*.089,.49],[s*.138,.49],[s*.113,.537]])
    const x=s*.922
    m.housing(trim,0x272c31,at(x,.842,.212),[.316,.303,.317],.053)
    for(let i=0;i<4;i++)m.box(alloy,0x464b50,at(x,.702+i*.075,.048),[.283,.022,.066])
    m.box(trim,graphite,at(s*1.15,.698,.241),[.111,.178,.156])
    m.box(alloy,steel,at(s*1.15,.732,.157),[.055,.044,.031])
    // The white valances finish outside the absorber housings.
    m.sheet(paint,f.body,sideAt(s*g.half),g.front,.688,front+1.114,f.floor-.225)
    if(!m.distant){
      for(const dy of [-.102,.102])m.rod(chrome,steel,at(s*.149,y+dy,-.184),at(s*.149,y+dy,-.197),.014,6)
      m.tube(rubber,0x181d21,[at(s*.206,.709,.018),at(s*.227,.579,.015),
        at(s*.32,.513,.063),at(s*.418,.542,.124),at(s*.49,.646,.178),at(s*.536,.882,.229)],.021,6)
    }
  }
}

export function face(m:CoachMesh,f:TrainSpec,g:CarSpace,rear:boolean){
  const h=g.half,base=-f.length/2+.099,roof=f.height,white=f.body
  const P:Project=(depth=0)=>(x,y)=>{
    const q=Math.abs(x)/h
    const rake=.157*clamp((y-1.49)/2.24)**1.46+.037*clamp((1.21-y)/.52)
    // Keep the skirt square enough to wrap the two longitudinal beams.
    const turn=q**(12+26*clamp((1.274-y)/.355))
    return [x,y,base+mix(rake+.108*q*q,g.front-base,turn)-depth]
  }
  const S=P(),n=m.distant?16:32
  // At waist height the black lacquer flares out over the lamp pockets,
  // then turns inboard leaving two pale cheeks alongside the windscreen.
  const width=(y:number)=>1.368-.041*clamp((y-1.86)/1.54)+.153*(1-clamp((y-1.685)/.174))**2
  const under=(x:number)=>1.052-.364*clamp((Math.abs(x)-1.055)/.204)**1.32
  const foot=(x:number)=>1.136+.191*clamp((Math.abs(x)-1.17)/.351)**1.18
  const cap=(x:number)=>g.eave+(roof-g.eave)*Math.max(0,1-(x/h)**2)**.29
  const lo=2.018,hi=3.108,shoulder=3.443
  const aperture=(y:number)=>1.294-.041*(y-lo)-.14*clamp((lo+.133-y)/.133)**2
    -.053*clamp((y-hi+.058)/.058)**2
  const crown=(x:number)=>3.711-.066*(x/1.327)**2-.131*clamp((Math.abs(x)-1.16)/.167)**1.35
  for(const s of sides){
    const patch=(mat:Finish,color:number,x0:number,x1:number,below:(x:number)=>number,above:(x:number)=>number)=>{
      m.patch(mat,color,(u,v)=>{
        const x=s*mix(x0,x1,u)
        return S(x,mix(below(x),above(x),v))
      },Math.max(2,Math.ceil((x1-x0)*n/2)),2)
    }
    for(const [a,b] of [[0,1.055],[1.055,1.259],[1.259,1.45],[1.45,1.521]]){
      patch(paint,white,a,b,under,foot)
      patch(fascia,black,a,b,foot,()=>1.685)
    }
    patch(paint,white,1.521,h,under,()=>1.685)
    // One compound-curved pane, with a real opening through the cab shell.
    for(const [a,b,steps] of [[1.685,1.86,6],[1.86,lo,2],[lo,hi,14],[hi,shoulder,3]]){
      const clear=a===lo
      m.patch(fascia,black,(u,v)=>{
        const y=mix(a,b,v)
        return S(s*mix(clear?aperture(y):0,width(y),u),y)
      },clear?3:n/2,steps)
      m.patch(paint,white,(u,v)=>{
        const y=mix(a,b,v)
        return S(s*mix(width(y),h,u),y)
      },6,steps)
    }
    patch(fascia,black,0,1.327,()=>shoulder,crown)
    patch(paint,white,0,1.327,crown,cap)
    patch(paint,white,1.327,1.53,()=>shoulder,cap)
    patch(paint,white,1.53,h,()=>shoulder,cap)
    lights(m,P,s,rear)
  }
  m.patch(pane,0x23343f,(u,v)=>{
    const y=mix(lo,hi,v)
    return S(aperture(y)*(2*u-1),y)
  },n,14)
  m.patch(paint,white,(u,v)=>{
    const x=h*Math.sin((u-.5)*Math.PI)
    return [x,cap(x),mix(S(x,cap(x))[2],g.front,v)]
  },n,1)
  m.patch(trim,0x24292b,(u,v)=>{
    const x=mix(-h,h,u)
    return [x,under(x),mix(S(x,under(x))[2],g.front,v)]
  },n,1)
  decal(m,ink,placard.destination,P(.014),0,3.389,1.21,.199)
  // The tail-number cell is shallower. Crop the extra side margins so
  // 3916 has the same character proportions as 3016.
  const [u,v,w,hNumber]=rear?placard.tailNumber:placard.number
  const crop=placard.number[2]*hNumber/placard.number[3]
  decal(m,glyph,[u+(w-crop)/2,v,crop,hNumber],P(.011),0,1.232,.394,.112)
  badge(m,P)
  const p=P(.055)
  m.rod(trim,0x25292e,S(.111,1.849),p(.111,1.849),.039,10)
  m.rod(chrome,steel,p(.111,1.849),P(.065)(.111,1.849),.016,8)
  for(const dx of [0,.024])m.rod(trim,0x1c2023,p(.111+dx,1.849),p(-.658+dx,2.312),.01,7)
  m.tube(rubber,0x14161b,[p(-.446,2.193),p(-.662,2.294),p(-.866,2.396),p(-1.024,2.463)],.015,7)
  runningGear(m,f,g)
}

export function stripe(m:CoachMesh,f:TrainSpec,x:number,z0:number,z1:number){
  const side=Math.sign(x),S=sideAt(x+side*.004),b=f.floor
  const door=Math.abs(x)<f.width/2-.015
  m.sheet(paint,f.band,S,z0,b+.279,z1,b+.423)
  if(door)return
  // The sill under the previous door and header over the next stay fixed.
  const afterDoor=f.doors.some(z=>Math.abs(z+f.doorWidth/2-z0)<.001)
  m.sheet(paint,0xbcc2c7,S,afterDoor?z0-f.doorWidth:z0,b-.158,z1,b-.004)
  if(z0===-f.length/2+.48){
    const inner=sideAt(x+side*.007)
    m.sticker(ink,placard.operator,inner,z1-.356,b+.596,-side*.455,.156)
    m.box(chrome,0xc8cdd0,[x+side*.013,b+.16,z1-.431],[.022,.041,.671])
    return
  }
  // The narrow panel between the crew and passenger doors carries the
  // slanted start of the grey band. Intermediate cars have no bevel.
  const start=z1-z0<.56?z1:z0,end=z1<f.doors[f.doors.length-1]?z1+f.doorWidth:z1
  const bevel=start===z1?.36:0
  m.fill(paint,0xb9c0c6,S,[[start,b+1.885],[end,b+1.885],[end,f.height-.428],[start+bevel,f.height-.428]])
}
