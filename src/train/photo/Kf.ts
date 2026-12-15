// Gyeongchun set 04, cab 361904 and the door sweep on set 01.
// https://commons.wikimedia.org/wiki/File:Korail_Class_361000.JPG
// https://commons.wikimedia.org/wiki/File:Korail_361901_front.jpg
// https://commons.wikimedia.org/wiki/File:Korail_361908.JPG
import type {TrainSpec} from '../fleet.ts'
import type {CarSpace} from '../shell.ts'
import {
  type CoachMesh,type Surface,type V,type Finish,type Rect,alloy,chrome,clamp,
  darkGlyph,gel,glyph,ink,led,mix,paint,pane,rubber,sideAt,sides,trim
} from '../geometry.ts'
import {placard} from '../printing.ts'

const seal=0x101722,blue=0x1755a2
type Edge=number|((x:number)=>number)
const at=(y:Edge,x:number)=>typeof y==='number'?y:y(x)
type Skin=(depth?:number)=>Surface

// Two separate reflectors in the slanted oval pocket. The small upper
// marker and lower projector exchange illumination at the other end.
function cluster(m:CoachMesh,S:Skin,d:number,rear:boolean){
  const housing:Surface=(u,v)=>S(.022)(d*(.978+u*.81+v*.586),1.713-u*.586+v*.81)
  m.round(trim,0x273547,housing,0,0,.303,.524,.147,6)
  for(const marker of [false,true]){
    const x=d*(marker?1.055:.901),y=marker?1.81:1.609
    const r=marker?.095:.127,lit=marker===rear,n=m.detailed?24:14
    const p=(h:number)=>S(h)(x,y)
    m.rod(rubber,0x0c111a,p(.026),p(.047),r+.012,n,r)
    m.rod(chrome,0xc2c9ce,p(.047),p(.067),r,n,r*.87)
    m.rod(trim,0x303641,p(.068),p(.073),r*.84,n)
    const color=marker?0xff2025:0xfff4d7
    m.rod(lit?led:gel,lit?color:marker?0x661e28:0x8d9498,p(.073),p(.089),r*.724,n,r*.57)
    if(lit)m.sticker(pane,[marker?4:2,0,1,1],S(.115),x,y,marker?.4:.55,marker?.4:.55)
    if(m.detailed){
      for(let i=-2;i<=2;i++){
        const h=r*i*.16,w=r*Math.sqrt(.34-(h/r)**2)
        m.rod(chrome,0xc6c6b9,S(.09)(x-w,y+h),S(.09)(x+w,y+h),.0019,4)
      }
    }
  }
}

function plough(m:CoachMesh,f:TrainSpec,g:CarSpace,S:Skin,metal:boolean){
  const base=f.floor-.225,z=-f.length/2,coat=metal?alloy:paint
  const color=metal?0xb5babe:0xd7dcdd
  // The rounded cutout descends around the exposed draw head.
  const profile=(x:number,v:number):V=>{
    const a=Math.abs(x)/g.half
    return [x*(1-.107*v*v),mix(base,.204+.045*a**4,v),S()(x,base)[2]+.114*v*v]
  }
  // Roll the lower corners into the sill, leaving a shallow U-shaped
  // opening. The inner lip and the closing panel use the same contour.
  const edge=(v:number)=>.497-.08*v-.159*clamp((v-.49)/.25)**2
  for(const d of sides){
    m.patch(coat,color,(u,v)=>profile(d*mix(edge(v*.74),g.half,u),v*.74),18,7)
    m.patch(coat,color,(u,v)=>profile(d*mix(edge(.74),g.half,u),mix(.74,1,v)),18,3)
    m.patch(coat,color,(u,v)=>{
      const p=profile(d*g.half,v)
      return [p[0],p[1],mix(p[2],g.front+.64,u)]
    },1,6)
    m.patch(trim,0x414b51,(u,v)=>{
      const p=profile(d*edge(v*.74),v*.74)
      return [p[0],p[1],p[2]+u*.165]
    },1,7)
    const p=S(.022)(d*.788,base+.03)
    m.housing(trim,0x868d91,p,[.325,.244,.12],.052,'z',3)
    for(let j=-2;j<=2;j++)m.box(alloy,0x656f72,[p[0],p[1]+j*.037,p[2]-.06],[.278,.017,.025])
    m.round(rubber,0x18202a,S(.014),d*1.126,.811,.128,.22,.052)
    m.rod(chrome,0xb6b8b1,S(.02)(d*1.126,.806),S(.041)(d*1.126,.806),.043,10)
    m.rod(trim,0x40474a,S(.02)(d*.561,.715),S(.109)(d*.561,.715),.07,10)
  }
  m.patch(coat,color,(u,v)=>profile((u*2-1)*edge(.74),mix(.74,1,v)),10,3)
  m.box(rubber,0x11161c,[0,.691,z+.38],[1.04,.676,.15])
  m.box(trim,0x292f32,[0,.76,z+.172],[.52,.216,.461])
  m.housing(trim,0x525454,[0,.779,z-.026],[.445,.263,.203],.032)
  m.housing(rubber,0x1d2124,[0,.784,z-.134],[.355,.194,.027],.023)
  m.rod(trim,0x878784,[-.075,.785,z-.143],[-.01,.785,z-.256],.073,10,.038)
  m.box(chrome,0x9f9e91,[.098,.799,z-.171],[.075,.08,.057])
  m.box(trim,0x373c40,[0,.557,z-.008],[.425,.122,.232])
  m.tube(rubber,0x1a2023,[[-.557,.717,z-.02],[-.475,.502,z-.044],[-.334,.417,z-.061],[-.12,.433,z-.074],[.025,.514,z-.088]],.032,7)
  if(!m.detailed)return
  for(const d of sides)for(const v of sides)
    m.rod(chrome,0xc2bcae,[d*.19,.779+.09*v,z-.12],[d*.19,.779+.09*v,z-.143],.012,6)
  m.tube(rubber,0x1b2023,[[.561,.708,z+.038],[.622,.423,z+.016],[.752,.326,z+.021],[.934,.355,z+.067],[1.044,.524,z+.088],[1.105,.789,z+.134]],.019,7)
  for(let i=0;i<7;i++)m.box(alloy,0x939594,[(i-3)*.048,.561,z-.126],[.025,.041,.012])
}

// Shared Rotem front moulding. The crown blends into the coach roof at
// the joint, while the lower corners sweep into the cab sides.
export function rotemFace(m:CoachMesh,f:TrainSpec,g:CarSpace,rear:boolean,metal:boolean){
  const h=g.half,w=1.202,base=f.floor-.225,skin=metal?alloy:paint
  const livery=metal?0x224ca0:0x173f92
  const roof=(x:number)=>g.eave+(f.height-g.eave)*Math.max(0,1-(x/h)**2)**.29
  const cap=(x:number)=>roof(x)-.132*(x/h)**8
  const S:Skin=(depth=0)=>(x,y)=>{
    const t=Math.abs(x)/h,a=clamp((t-.72)/.28),r=clamp((y-1.45)/2.3)
    const roll=.16*t*t+.225*(1-Math.sqrt(1-a*a))
    const inset=.092*t**2*clamp((y-2.19)/1.29)**3
    return [x*(1-inset),y,-f.length/2+.068+roll+(.295*r**2+.049*r**10)*(1-t**4)-depth]
  }
  function panel(finish:Finish,c:number,left:number,right:number,lo:Edge,hi:Edge,depth=0){
    const surface=S(depth)
    m.patch(finish,c,(u,v)=>{
      const x=mix(right,left,u)
      return surface(x,mix(at(lo,x),at(hi,x),v))
    },Math.max(3,Math.ceil(Math.abs(right-left)*(m.detailed?18:10))),m.distant?3:6)
  }
  const q=(x:number)=>Math.abs(x)/w
  const low=(x:number)=>2.036+.042*q(x)**2+.279*q(x)**9
  const top=(x:number)=>2.948-.044*q(x)**2-.037*q(x)**8
  const chin=(x:number)=>1.613+.217*q(x)**2+.474*q(x)**5
  const rim=(x:number)=>1.192+.095*q(x)**2+.369*q(x)**5
  const white=(x:number)=>rim(x)+.215+.175*q(x)**2
  // Build the opening from its edges. There is no opaque shell under glass.
  panel(skin,f.body,-w,w,base,rim)
  panel(paint,livery,-w,w,rim,metal?chin:white)
  if(!metal)panel(paint,0xf1f3f2,-w,w,white,chin)
  panel(paint,seal,-w,w,chin,low)
  panel(pane,0x132a39,-w,w,low,top)
  panel(paint,seal,-w,w,top,cap)
  panel(rubber,0x090d10,-w,w,x=>low(x)-.035,low,.006)
  panel(rubber,0x090d10,-w,w,top,x=>top(x)+.032,.006)
  for(const sign of sides){
    const a=sign*w,k=sign*h,outer=sign*1.554
    const upsweep=(x:number)=>rim(w)+1.663*clamp((Math.abs(x)-w)/.352)**1.68
    panel(skin,f.body,a,outer,base,upsweep)
    panel(paint,livery,a,outer,upsweep,cap)
    panel(skin,f.body,outer,k,base,cap)
    // A narrow black reveal meets the blue shoulder at the top of the glass.
    panel(paint,seal,a,a+sign*.041,x=>chin(w)-.04+.313*clamp((Math.abs(x)-w)/.041)**.57,cap,.004)
    m.patch(skin,f.body,(u,v)=>{
      const p=S()(k,mix(base,cap(k),v))
      return [mix(p[0],k,u),mix(p[1],mix(base,g.eave,v),u),mix(p[2],g.front,u)]
    },1,16)
    cluster(m,S,sign,rear)
  }
  m.patch(skin,f.body,(u,v)=>{
    const x=h*Math.sin((u-.5)*Math.PI),p=S()(x,cap(x))
    return [mix(p[0],x,v),mix(p[1],roof(x),v),mix(p[2],g.front,v)]
  },40,2)
  const mark=(rect:Rect,finish:Finish,x:number,y:number,width:number,height:number)=>{
    const [u,v,du,dv]=rect,P=S(.029)
    for(let j=0;j<10;j++){
      const a=x+width*(.5-j/10),b=a-width/10,hi=y+height/2,lo=y-height/2
      m.card(finish,[u+du*j/10,v,du/10,dv],P(a,hi),P(b,hi),P(b,lo),P(a,lo))
    }
  }
  panel(trim,0x1d252f,-.754,.754,3.027,x=>3.358-.12*(x/.754)**6,.012)
  mark(placard.service,ink,.378,3.17,.468,.172)
  mark(placard.destination,ink,-.286,3.17,.657,.181)
  mark(metal?placard.emblem:placard.operator,metal?glyph:darkGlyph,0,1.521,.787,.18)
  mark(rear?placard.tailNumber:placard.number,glyph,0,1.307,.724,.153)
  // The narrow rescue leaf is on the observer's left.
  const seam=(ax:number,ay:number,bx:number,by:number)=>{
    const P=S(.015),steps=m.distant?4:13
    m.tube(rubber,0x23282b,Array.from({length:steps+1},(_,i)=>P(mix(ax,bx,i/steps),mix(ay,by,i/steps))),.0065,5)
  }
  seam(.653,1.097,.653,2.997)
  seam(.653,2.997,1.227,2.997)
  seam(1.227,2.997,1.227,1.097)
  seam(1.227,1.097,.653,1.097)
  const arm=(d:number)=>{
    const P=S(.049)
    m.rod(trim,0x333a40,S(.015)(d*.318,1.884),P(d*.318,1.884),.035,10)
    m.tube(rubber,0x161b20,[P(d*.318,1.884),P(d*.421,2.052),P(d*.723,2.364)],.014,6)
    m.tube(rubber,0x111518,[P(d*.424,2.075),P(d*.726,2.365),P(d*.997,2.686)],.012,6)
    if(m.detailed)m.rod(trim,0x434849,P(d*.374,1.933),P(d*.714,2.373),.007,6)
  }
  arm(-1)
  if(metal)arm(1)
  plough(m,f,g,S,metal)
}

export function face(m:CoachMesh,f:TrainSpec,g:CarSpace,rear:boolean){
  rotemFace(m,f,g,rear,false)
}

export function stripe(m:CoachMesh,f:TrainSpec,x:number,z0:number,z1:number,cab=false){
  const sign=Math.sign(x),p=sideAt(x+sign*.003),b=f.floor
  const door=Math.abs(x)<f.width/2-.015,crew=Math.abs(z0+f.length/2-.48)<.001
  if(!door)m.sheet(paint,blue,p,z0,f.height-.411,z1,f.height-.286)
  if(crew)return
  const start=cab?-5.66:-f.length/2
  if(z1>start)m.sheet(paint,blue,p,Math.max(z0,start),b+.588,z1,b+.681)
  if(!cab||z0>-4.85)return
  if(!door&&z1-z0>3)m.sticker(darkGlyph,placard.operator,sideAt(x+sign*.008),-4.72,b+.43,-sign*1.04,.238)
  // Three tapered ribbons cross the first door. Clip each row against
  // the separate window openings and let the door skin carry its own UVs.
  const limit=(lo:number,hi:number,edge:number,at:number)=>{
    const a=Math.max(lo,edge),v=Math.min(hi,at)
    return a<v?[a,v]:undefined
  }
  const centre=(z0+z1)/2,half=door?.253:Math.max(0,Math.min(z1-z0-1.406,2.34)/2)
  const ranges=[[0,.278,.214],[.64,.223,.277],[1.194,.169,.421]]
  for(const [offset,width,root] of ranges){
    const path=(t:number)=>-7.74+offset+1.796*(t*t*(3-2*t))
    const span=(t:number)=>width*Math.sin(Math.PI*t)**.68
    const strips=door?[[.04,.766,z0,z1],[.766,1.734,z0,centre-half],[.766,1.734,centre+half,z1],[1.734,1.86,z0,z1]]:
      [[.01,.808,z0,z1],[.808,1.745,z0,centre-half],[.808,1.745,centre+half,z1],[1.745,2.174,z0,z1]]
    for(const [min,max,l,r] of strips){
      if(l>=r)continue
      const a=clamp((min-root)/(2.137-root)),v=clamp((max-root)/(2.137-root))
      const count=Math.ceil((v-a)*24)
      for(let j=0;j<count;j++){
        const t=mix(a,v,j/count),u=mix(a,v,(j+1)/count)
        const pair=(s:number)=>limit(path(s)-span(s),path(s)+span(s),l,r)
        const left=pair(t),right=pair(u)
        if(!left||!right)continue
        const low=b+mix(root,2.137,t),high=b+mix(root,2.137,u)
        m.quad(paint,blue,p(left[0],low),p(left[1],low),p(right[1],high),p(right[0],high))
      }
    }
  }
}
