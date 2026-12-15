// Shinbundang D000. The proportions below are visual estimates, in metres.
// D109 and D112 (forward), D111 (tail lights and central rescue door)
// https://2427junction.com/koreaseouldxld1.html
// D103 at Gwanggyo and the two side bands with slanted DX LINE lettering
// https://ameblo.jp/h916-kibiexp31/entry-12489042954.html
// D005, D008 and D007 at the depot, showing the lower coupling pockets
// https://kojects.com/2016/04/27/construction-on-northern-sinbundang-line-extension-to-begin-in-august/
import {alloy,chrome,clamp,glyph,ink,led,light,mix,paint,pane,rubber,sideAt,sides,trim,
  type CoachMesh,type Finish,type Rect,type Surface,type V} from '../geometry.ts'
import type {TrainSpec} from '../fleet.ts'
import type {CarSpace} from '../shell.ts'
import {placard} from '../printing.ts'

const crimson=0xb91b35,silver=0xd7d8d6,mask=0x151b24,seal=0x0d1016

// Small strokes in the existing paint mesh; the wordmark moves with its panel.
function wordmark(m:CoachMesh,S:Surface){
  const stroke=(x:number,y:number,u:number,v:number,w:number)=>{
    const len=Math.hypot(u-x,v-y),a=(v-y)*w/(2*len),b=(x-u)*w/(2*len)
    m.quad(paint,0xfffaf0,S(x+a,y+b),S(u+a,v+b),S(u-a,v-b),S(x-a,y-b))
  }
  stroke(0,0,0,1,.2)
  for(const y of [0,1])stroke(-.14,y,.33,y,.133)
  stroke(.33,0,.55,.18,.158);stroke(.55,.18,.55,.82,.186);stroke(.55,.82,.33,1,.158)
  stroke(.762,0,1.422,1,.136);stroke(.744,1,1.402,0,.233)
  for(const x of [1.58,2.11,2.34,2.83,3.07])stroke(x,0,x,.77,.11)
  stroke(2.34,.77,2.83,0,.107)
  stroke(1.56,0,1.956,0,.111)
  for(const y of [0,.385,.77])stroke(3.06,y,3.502,y,.108)
}

export function stripe(m:CoachMesh,f:TrainSpec,x:number,z0:number,z1:number){
  const s=Math.sign(x),b=f.floor,wall=Math.abs(x)>f.width/2-.01
  const S=sideAt(x+s*.004)
  m.sheet(paint,crimson,S,z0,b+.271,z1,b+.633)
  m.sheet(paint,crimson,S,z0,b+.172,z1,b+.222)
  if(!wall)return
  // The stripe callback also runs for movable leaves. Keep the roof stripe
  // fixed on the shell above the pockets and the door openings.
  const eave=f.height-.251
  m.sheet(paint,crimson,S,z0,eave-.155,z1,eave-.021)
  if(f.doors.some(d=>Math.abs(z1+f.doorWidth/2-d)<.001)){
    m.sheet(paint,crimson,S,z1,eave-.155,z1+f.doorWidth,eave-.021)
  }
  if(z1>f.length/2-.25&&!m.distant){
    m.sticker(ink,placard.operator,sideAt(x+s*.008),z1-.759,b-.013,-s*1.176,.257)
  }
  if(m.distant||z1-z0<2.8)return
  const mid=(z0+z1)/2
  wordmark(m,(u,v)=>[x+s*.008,b+.324+.239*v,mid-s*((u-1.75)*.267+.052*v)])
}

function coupler(m:CoachMesh,z:number){
  const y=.801
  m.box(rubber,0x101518,[0,.634,z+.456],[.936,.815,.132])
  m.rod(trim,0x424347,[0,y,z+.457],[0,y,z+.019],.147,12)
  m.housing(trim,0x4c5052,[0,y,z-.019],[.431,.291,.232],.043)
  m.housing(alloy,0x888787,[0,y,z-.128],[.369,.277,.047],.044)
  m.housing(rubber,0x15191c,[0,y,z-.159],[.268,.208,.021],.033)
  m.rod(trim,0x686866,[-.066,y,z-.157],[.028,y-.034,z-.294],.074,10,.043)
  m.box(chrome,0xa2a3a0,[.078,y+.031,z-.177],[.071,.072,.06])
  m.box(trim,0x47484b,[0,.567,z+.029],[.214,.196,.153])
  m.housing(trim,0x383c44,[0,.481,z-.04],[.388,.156,.235],.027)
  for(const s of sides){
    m.box(paint,0xdbc152,[s*.135,.48,z-.161],[.039,.038,.011])
    if(m.distant)continue
    for(const k of sides)m.rod(chrome,0xc3c1b8,[s*.156,y+k*.103,z-.15],[s*.156,y+k*.103,z-.164],.012,6)
    m.tube(rubber,0x242428,[[s*.344,.942,z+.207],[s*.341,.553,z+.166],[s*.261,.361,z+.089],
      [s*.174,.336,z+.052],[s*.124,.461,z+.03]],.021)
  }
}

export function face(m:CoachMesh,f:TrainSpec,g:CarSpace,rear:boolean){
  const {half:h,eave,front}=g,z=-f.length/2
  const edge=(x:number)=>eave+(f.height-eave)*Math.max(0,1-(x/h)**2)**.29
  // Bowed lower cowl, swept upper glazing and a small-radius return into the
  // roof. The same surface maps the aperture edges, gaskets and paint lines.
  const shell=(depth=0):Surface=>(x,y)=>{
    const r=Math.abs(x/h)
    const round=.29*r*r+.71*(1-Math.sqrt(Math.max(0,1-r**8)))
    const rake=.115+.139*((y-1.49)/2)**2+.176*clamp((.91-y)/.694)**2
    const crown=clamp((y-3.364)/Math.max(.06,edge(x)-3.364))
    const taper=.155*clamp((.925-y)/.674)**2*r**4
    return [x-Math.sign(x)*taper,y,mix(mix(z+rake,front,round),front,crown*crown)-depth]
  }
  type Bound=number|((x:number)=>number)
  const strip=(mat:Finish,color:number,a:number,v:number,lo:Bound,hi:Bound,n:number,k:number,depth=0)=>{
    const S=shell(depth)
    m.patch(mat,color,(s,t)=>{
      const x=mix(a,v,s)
      return S(x,mix(typeof lo==='number'?lo:lo(x),typeof hi==='number'?hi:hi(x),t))
    },m.distant?Math.max(1,Math.ceil(n/2)):n,m.distant?Math.max(1,Math.ceil(k/2)):k)
  }
  const wave=(x:number)=>{
    const t=clamp((Math.abs(x)-.755)/.602)
    return 1.613+.105*x*x+.232*t*t*(3-2*t)
  }
  const cut=.421,width=1.311,door=.553
  const base=(x:number)=>1.337+.081*(x/h)**2-.096*clamp((Math.abs(x)-width)/(h-width))
  const F=shell(),S=shell(.012)
  coupler(m,z)
  strip(alloy,silver,-h,h,1.052,base,40,3)
  strip(paint,crimson,-width,width,base,x=>wave(x)-.186,36,2)
  strip(paint,0xf1eeea,-width,width,x=>wave(x)-.186,wave,36,2)
  for(const d of sides){
    // Lower skirt halves enclose the exposed drawbar without bridging the gap.
    strip(trim,0x85898c,d*cut,d*h,.251,.889,17,6)
    strip(alloy,silver,d*cut,d*h,.889,1.052,17,2)
    strip(rubber,seal,d*cut,d*h,.887,.898,17,1,.005)
    m.patch(trim,0x333739,(u,v)=>{
      const y=mix(.252,1.052,v),q=F(d*cut,y)
      return [q[0],y,mix(q[2],front,u)]
    },1,6)
    m.patch(trim,0x595b60,(u,v)=>{
      const x=d*mix(cut,h,u)
      const q=F(x,.251)
      return [q[0],q[1],mix(q[2],front,v)]
    },15,1)
    m.patch(trim,0x82868a,(u,v)=>{
      const y=mix(.251,.925,v),q=F(d*h,y)
      return [q[0],y,mix(front,front+.271+.663*v,u)]
    },1,7)
    strip(alloy,0xb4b5b1,d*.47,d*1.283,.249,.306,9,1,.012)
    strip(rubber,0x35393d,d*.614,d*1.36,.389,.434,10,1,.013)
    m.round(rubber,seal,S,d*.989,.761,.237,.299,.098,4)
    m.round(chrome,0x7e8287,shell(.022),d*.989,.731,.116,.116,.058,4)
    m.round(trim,0x39434a,shell(.031),d*.989,.731,.081,.081,.04,3)
    m.round(rubber,0x181f22,S,d*1.193,.991,.233,.146,.013,2)
    for(let j=0;j<3;j++)m.sheet(trim,0x606469,shell(.022),d*1.084,.936+j*.045,d*1.302,.953+j*.045)
    // Crimson cheek sweeping over the cab roof, separated by the ivory eyebrow.
    strip(paint,crimson,d*width,d*h,base,edge,13,12)
    strip(paint,0xe9e8e1,d*width,d*h,x=>base(x)+.05,x=>base(x)+.099,13,1,.006)
    strip(paint,mask,d*.491,d*.605,wave,edge,4,11)
    strip(paint,mask,d*.605,d*width,wave,2.026,13,3)
    strip(paint,mask,d*1.263,d*width,2.026,3.063,2,6)
    strip(pane,0x263948,d*.605,d*1.263,2.026,3.063,11,7)
    strip(paint,mask,d*.605,d*width,3.063,edge,12,6)
    // Cover the interior join where the warped crown meets the straight
    // edge of the pillar. The liner stops above the glass.
    for(const x of [.491,.605,width])strip(rubber,mask,d*(x-.021),d*(x+.021),3.088,edge,2,7,-.012)
    m.ring(rubber,seal,S,d*.934,2.544,.686,1.066,.024,.017)
    m.ring(trim,0x424953,S,d*.917,3.232,.637,.27,.024,.018)
  }
  strip(paint,mask,-.491,.491,wave,2.009,16,3)
  strip(pane,0x243644,-.491,.491,2.009,3.092,14,7)
  strip(paint,mask,-.491,.491,3.092,edge,14,7)
  m.ring(rubber,seal,S,0,2.55,1.016,1.126,.047,.021)
  for(const d of sides){
    strip(rubber,0x05080b,d*(door-.008),d*(door+.008),1.337,3.378,1,14,.013)
    m.tube(rubber,seal,[S(d*door,1.35),S(d*door,1.18),S(d*.613,1.18),S(d*.613,1.102),S(d*cut,1.102),S(d*cut,1.052)],.008,5)
    m.box(alloy,0x999a94,S(d*.553,1.26),[.052,.145,.047])
  }
  strip(rubber,seal,-door,door,3.371,3.39,16,1,.014)
  strip(trim,0x9ea3a4,-.519,.519,1.136,1.329,12,2,.009)
  strip(rubber,seal,-cut,cut,1.041,1.062,12,1,.008)
  const label=(rect:Rect,x:number,y:number,w:number,height:number,mat:Finish)=>{
    const [a,b,u,v]=rect,B=shell(.034)
    for(let i=0;i<8;i++){
      const l=x+w*(.5-i/8),r=l-w/8
      m.card(mat,[a+u*i/8,b,u/8,v],B(l,y+height/2),B(r,y+height/2),B(r,y-height/2),B(l,y-height/2))
    }
  }
  label(placard.destination,-.917,3.232,.597,.217,ink)
  label(placard.service,.917,3.232,.553,.218,ink)
  label(rear?placard.tailNumber:placard.number,0,1.235,.578,.151,glyph)
  m.round(paint,crimson,S,0,1.521,.169,.168,.007,2)
  label(placard.emblem,0,1.521,.143,.143,ink)
  // Single central lens in the rescue door, above the DX plate.
  m.round(rubber,seal,S,0,1.852,.237,.237,.118,5)
  m.round(chrome,0x70727b,shell(.026),0,1.852,.168,.168,.084,5)
  m.round(trim,0x192535,shell(.033),0,1.852,.147,.147,.073,5)
  m.round(chrome,0xc0c4c7,shell(.037),-.023,1.877,.043,.037,.018,3)
  for(const d of sides){
    const x=d*1.162,y=1.566
    m.round(trim,0x731327,S,x,y,.32,.32,.16,6)
    m.round(chrome,0x999b97,shell(.021),x,y,.282,.282,.141,6)
    m.round(rubber,seal,shell(.028),x,y,.259,.259,.129,6)
    for(let i=0;i<7;i++){
      const a=i*Math.PI/3,r=i===6?0:.068
      m.round(rear?trim:led,rear?0x596068:0xfffcf5,shell(.04),x+r*Math.cos(a),y+r*Math.sin(a),.058,.058,.029,3)
    }
    m.round(trim,0x81122a,S,d*.794,1.466,.224,.104,.024,3)
    m.round(rear?light:paint,rear?0xff1820:0x78232a,shell(.022),d*.794,1.466,.171,.064,.013,2)
    // Paired parallel arms and parked blades leave the centre pane clear.
    const pivot=shell(.033)(d*.861,1.973)
    m.rod(trim,0x212327,F(d*.861,1.973),pivot,.036,8)
    for(const k of [0,.041]){
      m.rod(rubber,seal,shell(.035)(d*(.861+k),1.973),shell(.042)(d*(1.174+k),2.602),.009,5)
    }
    const blade:V[]=[]
    for(let j=0;j<=6;j++)blade.push(shell(.041)(d*(1.123+.122*j/6),2.171+j*.118))
    m.tube(rubber,seal,blade,.013,5)
  }
}
