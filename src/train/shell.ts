import {hasPhotoModel,photoStripe} from './photo/index.ts'
import {woojinSide} from './woojin'
import {airportSide,airportStripe} from './arex.ts'
import {automatedBay,openEnd,sillimBlue,sillimDoor} from './automated'
import type { TrainSpec } from './fleet'
import {
  CoachMesh, alloy, chrome, darkGlyph, desk, doorLamp, enamel, flatAt, gel, light, glassNote, glyph, ink, lining, mix, monitor, paint, rail, rearLamp,
  rubber, sideAt, sides, sticker, tint, trim, window, type Finish, type Surface, type V
} from './geometry'
import {placard,screen} from './printing'
import {gangwayLed as hasGangwayLed} from './lcd.ts'
import {doorMonitor,lightRailProfile,saloonProfile} from './saloon-profile.ts'
import {lightRailDoor,lightRailEnds} from './light-rail-interior.ts'
import {gtxDisplay,gtxVestibule} from './gtx-interior.ts'

export interface CarSpace {
  front:number
  back:number
  cabBack:number
  eave:number
  ceiling:number
  doorHeight:number
  half:number
}
export function carSpace(f:TrainSpec,cab:boolean):CarSpace{
  const front=-f.length/2+(cab?.48:.216)
  const back=f.code==='Kk'?-front:f.length/2-.216
  const cabLength=f.code==='K4'?1.91:2.21
  const cabBack=cab&&!openEnd(f.code)?Math.min(f.doors[0]-f.doorWidth/2-.135,-f.length/2+cabLength):front+.05
  const eave=f.height-(f.code==='E'?.218:.251)
  const ceiling=Math.min(f.height-.097,f.floor+2.265)
  const doorHeight=f.code==='E'?1.85:f.code==='G'?1.84:1.87
  return {front,back,cabBack,eave,ceiling,doorHeight,half:f.width/2}
}
export const painted=(f:TrainSpec)=>(openEnd(f.code)||'GMA'.includes(f.code)||(f.code==='K2'&&f.count===6)||/^K[345lmp]$/.test(f.code)||f.code==='KeX'||f.number==='312025')?paint:alloy
const bayWidth:Record<string,number>={K1:1.734,K3:1.84,K5:1.993,K9:2,Kc:1.734,Kd:1.734}
const steelDoors:Record<string,number>={K1:0xc8cfd4,K3:0xbab9b3,K4:0x969c9e,K5:0x969c9e}
const expressOrange=0xff8d0c
const blackFrame=0x17232e
const gasket=0x182027
const cream=0xe6e5df
function bandProfile(f:TrainSpec):[number,number,number][]{
  const a=f.band,b=f.accent
  switch(f.code){
    case 'G': return [[.473,.537,a],[.529,.568,b],[.565,.581,0x5c2221]]
    case 'M': return []
    case 'H': return [[.56,.65,0xf0f5f6],[.65,.70,b],[.70,.746,a]]
    case 'T': return [[.37,.474,b],[.474,.605,a],[.605,.628,0xe6f0f1]]
    case 'C': return [[.385,.523,a],[.523,.595,b],[.595,.632,a]]
    case 'Y':case 'F': return [[.406,.479,b],[.479,.612,a]]
    case 'Z': return [[.38,.521,b],[.521,.622,a]]
    case 'S': return [[.29,.385,b],[.385,.654,a],[.654,.714,b]]
    case 'N': return [[.286,.371,a],[.371,.407,0xffffff],[.407,.434,0x737578],[.434,.473,0xefefeb],[.473,.561,b]]
    case 'Kj':return [[.038,.109,0x17489f],[.21,.281,0x6cb449]]
    case 'Kn':return []
    case 'Kk':return [[.28,.332,0xa0c837],[.374,.477,0x51ad4b],[.477,.601,0x78bd57]]
    case 'K1':return []
    case 'K2':case 'K4':return [[.281,.573,a],[.598,.653,b]]
    case 'K5':return []
    case 'K3':case 'K8':return [[.355,.611,a],[.283,.314,b]]
    case 'K6':case 'K7':return [[.394,.632,a],[.31,.364,b]]
    case 'K9':return [[.253,.491,a],[.491,.661,b]]
    default:return f.code.startsWith('K')?[[.32,.57,a],[.59,.66,b]]:[]
  }
}
function stripe(m:CoachMesh,f:TrainSpec,x:number,z0:number,z1:number,cab=false){
  if(photoStripe(m,f,x,z0,z1,cab))return
  const {floor,code}=f
  const S=sideAt(x+Math.sign(x)*(openEnd(code)?.006:.003))
  for(const [lo,hi,c] of bandProfile(f)){
    if(code==='N') {
      const wave=(z:number)=>-.095*Math.cos(Math.PI*4*z/f.length)
      const count=Math.max(1,Math.ceil((z1-z0)/.28))
      for(let j=0;j<count;j++){
        const a=mix(z0,z1,j/count),b=mix(z0,z1,(j+1)/count)
        m.quad(paint,c,S(a,floor+lo+wave(a)),S(b,floor+lo+wave(b)),S(b,floor+hi+wave(b)),S(a,floor+hi+wave(a)))
      }
    }else m.sheet(paint,c,S,z0,floor+lo,z1,floor+hi)
  }
}
function roofBands(m:CoachMesh,f:TrainSpec,x:number,z0:number,z1:number,eave:number,cabBack?:number){
  if(hasPhotoModel(f.code))return
  const {code,band,accent}=f
  const S=sideAt(x+Math.sign(x)*.003)
  const b=(lo:number,hi:number,color:number)=>m.sheet(paint,color,S,z0,eave-lo,z1,eave-hi)
  if(code==='Ke'){
    const outside=sideAt(x+Math.sign(x)*.009)
    m.sheet(paint,accent,outside,z0,eave-.122,z1,eave-.017)
    if(cabBack!==undefined)m.sheet(paint,band,sideAt(x+Math.sign(x)*.012),z0,eave-.112,-4.72,eave-.017)
  }else if(code==='M'){
    b(.199,.027,0xe9e7e1)
    for(const sign of sides){
      for(let j=0;j<150;j++) {
        const a=mix(z0,z1,j/150),v=mix(z0,z1,(j+1)/150)
        const y=(z:number)=>eave-.113+sign*.034*Math.sin(z*7.7)
        m.quad(paint,0x6b2335,[(x+Math.sign(x)*.006),y(a)-.006,a],[(x+Math.sign(x)*.006),y(v)-.006,v],[(x+Math.sign(x)*.006),y(v)+.006,v],[(x+Math.sign(x)*.006),y(a)+.006,a])
      }
    }
    if(cabBack!==undefined)m.fill(paint,0xe9e7e1,S,[[cabBack-.067,eave-.066],[cabBack+.03,eave-.072],[cabBack+.13,f.floor-.11],[cabBack+.026,f.floor-.11]])
  }else if(code==='Kj'){
    b(.231,.011,0xe53940)
  }else if(code==='Kk'){
    b(.209,0,0x195ca6)
  }else if(code==='T'){
    b(.137,.028,band);b(.164,.137,0xf2f0eb);b(.188,.164,accent)
  }else if(code==='N'){
    b(.08,.02,band);b(.124,.08,0xf5f1f0);b(.164,.124,accent)
  }else if(code==='A'){
    b(.12,0,band)
  }else if('CHFZY'.includes(code)){
    b(.087,.008,band);b(.124,.087,accent)
  }
}
// Door etching stays on the inside skin and travels with the leaf. The
// fourth finish component selects the motif in the car material.
const etching:Record<string,Finish>={
  K7:[.34,.65,.58,16],
  Ki:[.34,.65,.58,16],
  K9:[.36,.65,.58,17]
}
interface Bay {
  interiorFinish?:Finish
  mouldedReveal?:boolean
  singlePane?:boolean
  darkFrame?:boolean
  windowZ?:number
  z0:number;z1:number;bottom:number;top:number
  wy:number;ww:number;wh:number;radius:number
  skin:Finish;color:number;inside:number;outer:number;inner:number
}
/** Wall bay with an actual window cutout, beveled gasket and an inward reveal. */
function panel(m:CoachMesh,p:Bay) {
  const {z0,z1,bottom,top,wy,ww,wh,radius,outer,inner}=p
  const center=p.windowZ??(z0+z1)/2,dir=Math.sign(outer)
  const a=center-ww/2,b=center+ww/2,l=wy-wh/2,h=wy+wh/2
  const outside=sideAt(outer),inside=sideAt(inner)
  const skin=(f:Finish,c:number,S:Surface)=>{
    if(ww<=.15){
      m.sheet(f,c,S,z0,bottom,z1,top)
      if(p.darkFrame&&S===outside)m.sheet(paint,blackFrame,sideAt(outer+dir*.002),z0,l,z1,h)
      return
    }
    m.sheet(f,c,S,z0,bottom,z1,l)
    m.sheet(f,c,S,z0,h,z1,top)
    const surround=p.darkFrame&&S===outside?blackFrame:c
    m.sheet(f,surround,S,z0,l,a,h)
    m.sheet(f,surround,S,b,l,z1,h)
  }
  skin(p.skin,p.color,outside)
  skin(p.interiorFinish??lining,p.inside,inside)
  if(ww<=.15)return
  if(m.distant){
    m.ring(rubber,gasket,outside,center,wy,ww,wh,.002,.029,inside,.028,1)
    m.round(window,0x263747,inside,center,wy,ww-.057,wh-.057,.029,1)
    if(ww>1.43&&!p.singlePane)m.box(trim,0x495258,[outer,wy,center],[.016,wh-.028,.034])
    return
  }
  const lip=sideAt(outer+dir*.004)
  const glass=sideAt(outer-dir*.014)
  const seal=sideAt(inner+dir*.012)
  const k=m.detailed?7:2
  m.ring(p.skin,p.darkFrame?blackFrame:p.color,outside,center,wy,ww,wh,.001,.007,lip,radius,k)
  m.ring(p.darkFrame?rubber:chrome,p.darkFrame?blackFrame:0xd7dadb,lip,center,wy,ww-.014,wh-.014,radius,.011,lip,radius-.011,k)
  m.ring(rubber,gasket,lip,center,wy,ww-.036,wh-.036,radius-.011,.018,glass,radius-.029,k)
  m.ring(p.interiorFinish??lining,p.inside,inside,center,wy,ww,wh,.001,.009,inside,radius,k)
  if(p.mouldedReveal){
    const trim=sideAt(inner-dir*.012)
    m.ring(lining,0xd5d7d3,inside,center,wy,ww+.014,wh+.014,radius,.012,trim,radius,k)
    m.ring(lining,0xe7e9e7,trim,center,wy,ww-.010,wh-.010,radius,.017,seal,radius-.009,k)
    m.ring(lining,0xf1f1ec,seal,center,wy,ww-.044,wh-.044,radius-.009,.007,glass,radius-.018,k)
  }else{
    m.ring(rail,0xbac3c5,inside,center,wy,ww-.018,wh-.018,radius,.006,seal,radius-.004,k)
    m.ring(rail,0xabb2b5,seal,center,wy,ww-.030,wh-.030,radius-.004,.014,glass,radius-.018,k)
  }
  m.ring(rubber,0x1e2224,glass,center,wy,ww-.058,wh-.058,radius-.018,.007,glass,radius-.029,k)
  m.round(window,0x243e49,glass,center,wy,ww-.0715,wh-.0715,radius-.029,k)
  if(ww>1.43&&!p.singlePane){
    const a=(outer+inner)*.5
    m.box(trim,0x5f6768,[a,wy,center],[Math.abs(outer-inner)+.004,wh-.032,.042])
    m.box(chrome,0xe2e6e4,[inner,wy-.007,center],[.012,wh-.065,.026])
    m.box(rubber,0x263635,[inner-dir*.012,wy+.155,center],[.019,.09,.046])
  }
}
function carDoor(m:CoachMesh,f:TrainSpec,g:CarSpace,side:number,z:number,index:number,reverse:boolean,cab:boolean){
  const {half,doorHeight:dh,eave}=g
  const D=f.doorWidth,o=side*half,i=side*(half-.115),b=f.floor,top=b+dh
  const S=sideAt(o)
  const airport=f.code==='Ke'
  const express=f.code==='KeX',orange=express&&cab&&index===0
  const plan=saloonProfile(f)
  const steel=steelDoors[f.code]
  const korail=f.code==='K1',legacy=korail&&(f.number==='5111'||f.number==='311047')
  const upperPaint=legacy?(f.number==='5111'?0xcf4943:0xda645b):0x23488a
  const doorColor=steel??(airport?0x171e26:orange?expressOrange:
    f.code==='Kh'?0x224ca0:f.code==='Kn'?sillimBlue:f.code==='A'?f.band:f.body)
  const liningColor=airport?0x929bb1:f.code==='K5'?0xa5aaac:plan?0xb1b3b3:'GHM'.includes(f.code)?0xe8e4dd:0xe1e1dc
  const header=orange||f.code==='Kh'?doorColor:f.body
  m.sheet(painted(f),header,S,z-D/2,top,z+D/2,eave)
  if(legacy){
    m.sheet(paint,upperPaint,sideAt(o+side*.003),z-D/2+.028,top,z+D/2-.028,eave-.052)
    m.sheet(paint,0x1e3974,sideAt(o+side*.003),z-D/2+.028,b-.186,z+D/2-.028,b)
  }
  if(f.code==='Kn'){
    const outside=sideAt(o+side*.006)
    m.sheet(paint,sillimBlue,outside,z-D/2,top,z+D/2,2.948)
    const arch=(u:number)=>2.948+.235*Math.sqrt(1-(2*u-1)**2)
    m.patch(paint,sillimBlue,(u,v)=>outside(z+(u-.5)*D,2.948+(arch(u)-2.948)*v),20,1)
    m.patch(paint,0x4c78aa,(u,v)=>sideAt(o+side*.01)(z+(u-.5)*D,arch(u)-.067+.051*v),20,1)
  }
  if(f.code==='Kf')m.sheet(paint,0x1755a2,sideAt(o+side*.003),z-D/2,eave-.16,z+D/2,eave-.035)
  if(airport)m.sheet(paint,doorColor,sideAt(o+side*.004),z-D/2,top,z+D/2,3.158)
  m.sheet(lining,cream,sideAt(i),z-D/2,top,z+D/2,eave)
  m.sheet(painted(f),orange?expressOrange:f.body,S,z-D/2,b-.225,z+D/2,b)
  if(express)stripe(m,f,o,z-D/2,z+D/2,cab)
  m.box(trim,0x687376,[side*(half-.057),top+.006,z],[.119,.02,D+.061])
  m.box(chrome,0x9ea8a7,[side*(half-.063),b+.002,z],[.149,.018,D+.05])
  for(const d of sides){
    const jamb=z+d*D/2
    if(f.code==='Kb')m.box(rubber,blackFrame,[o+side*.002,b+dh/2,jamb+d*.026],[.015,dh,.055])
    // A narrow air gap between the two skins receives the sliding door.
    m.box(rubber,gasket,[o-side*.006,b+dh/2,jamb],[.015,dh,.03])
    m.box(trim,0xb6b9b7,[i+side*.015,b+dh/2,jamb],[.035,dh,.047])
    if(m.detailed){
      const x=i-side*.016,zc=jamb+d*.097
      m.tube(rail,0xd9dddb,[[x+side*.02,b+.36,zc],[x-side*.042,b+.42,zc],[x-side*.042,b+1.53,zc],[x+side*.02,b+1.59,zc]],.011,8)
      m.sticker(sticker,placard.caution,sideAt(i-side*.009),jamb+d*.029,b+1.21,side*.034,.34)
    }
    if(f.code==='Ko'){
      // One wide plug leaf. Its signed unit travel fits in the packed
      // Int16 motion channel. The shader clears the skin before sliding.
      if(d===1){
        const travel=z>0?-1:1
        m.slide=(reverse?-side:side)<0?[travel,0]:[0,travel]
        const outer=o-side*.003,inner=o-side*.048
        panel(m,{z0:z-D/2+.004,z1:z+D/2-.004,bottom:b+.012,top:top-.006,
          wy:b+1.247,ww:.799,wh:.856,radius:.142,outer,inner,
          skin:paint,color:0xececee,inside:0xe4e2db})
        for(const x of [outer+side*.002,inner-side*.002])
          m.sheet(paint,0xce3087,sideAt(x),z-D/2+.004,top-.125,z+D/2-.004,top-.012)
        for(const u of sides)m.box(rubber,0x242429,[o-side*.025,b+dh/2,z+u*(D/2-.009)],[.045,dh-.024,.016])
        m.box(rail,0xbdc2c6,[inner-side*.001,b+.053,z],[.004,.08,D-.025])
        m.slide=[0,0]
      }
      continue
    }
    const w=D/2-.008
    const a=z+d*.005,h=z+d*(D/2-.003)
    const center=z+d*D/4
    const lo=Math.min(a,h),hi=Math.max(a,h)
    m.slide=(reverse?-side:side)<0?[d*w,0]:[0,d*w]
    const outer=f.code==='Kb'?o+side*.059:o-side*.029
    const inner=f.code==='Kb'?o+side*.027:i+side*.042
    const frameTop=b+dh-.004
    const metro=f.code==='K4'||f.code==='K5',nine=f.code==='K9'
    const ww=Math.min(f.code==='Kn'?.37:f.code==='Kj'?.358:express?.395:nine?.32:metro?.417:.565,w-.142)
    const wy=b+(f.code==='Kn'?1.287:express?1.195:nine?1.245:1.25),wh=f.code==='Kn'?.859:f.code==='Kj'?1.185:express?.75:nine?.73:f.code==='M'?1.071:.946
    panel(m,{z0:lo,z1:hi,bottom:b+.013,top:frameTop,wy,ww,wh,radius:express?.032:metro?.105:.086,
      outer,inner,interiorFinish:m.detailed?etching[f.code]:undefined,skin:korail?paint:steel!==undefined?alloy:painted(f),color:korail?upperPaint:doorColor,inside:liningColor})
    if(korail){
      // See the four dated photographs in korail.ts. Carry the colours with
      // the sliding leaf and leave the glass opening clear above the belt.
      const S=sideAt(outer+side*.003)
      if(legacy)m.sheet(paint,0x1e3974,S,lo,b+.013,hi,b+.658)
      else{
        m.sheet(alloy,0xadb3b7,S,lo,b+.013,hi,b+.612)
        m.sheet(paint,0xd4574c,S,lo,b+.612,hi,b+.692)
      }
    }
    const centre=(outer+inner)/2
    m.box(rubber,0x161d1b,[centre,b+dh/2,a],[.047,dh-.007,.012])
    m.box(trim,0xb2b9bf,[centre,b+dh/2,h],[.044,dh-.007,.012])
    if(f.code!=='K5')m.box(enamel,0xf6b700,[inner-side*.002,b+dh/2,a+d*.012],[.006,dh-.016,.015])
    m.box(rail,0xa4a9aa,[inner-side*.002,b+.04,center],[.005,.056,w-.013])
    if(m.detailed) {
      // Both print faces sit on the window itself, not on the inner/outer
      // door skins. The hidden print face is culled in the label shader.
      const glass=outer-side*.014
      if(f.code==='K5'){
        const face=sideAt(inner-side*.002)
        m.sticker(sticker,placard.ad7,face,center,b+.378,side*d*.597,.624)
        m.sticker(sticker,placard.doornote,face,z+d*.061,b+1.762,side*.087,.087)
      }else if(plan){
        // Warning discs and the hotline/coach plate move with the leaves.
        const inside=sideAt(inner-side*.002)
        const left=side*d<0
        m.sticker(sticker,left?placard.doornote:placard.lean,inside,z+d*(nine?.095:.061),b+(nine?.72:1.762),side*.077,.077)
        if(nine&&!left){
          // 도시철도 시스템 일반 5-20, fig. 5-11. Number doors from the
          // car's own front, so a trailing cab also starts at its cab.
          // https://www.srail.or.kr/editor/2022/09/27/file2.pdf#page=81
          const n=2*index+(side>0?1:2)
          m.sticker(sticker,placard['door9_'+n],inside,center,b+1.721,side*.337,.112)
        }else if(!nine&&left&&doorMonitor(f))m.sticker(monitor,screen.hotline,inside,center,b+1.793,side*.298,.079)
      }else{
      m.sticker(glassNote,placard.doornote,sideAt(glass-side*.0007),center,wy+.125,side*.118,.151)
      m.sticker(glassNote,placard.doornote,sideAt(glass+side*.0007),center,wy+.125,-side*.118,.151)
      }
    }
    if(f.code==='Kn')sillimDoor(m,f,outer,z,d)
    else if(airport)airportStripe(m,f,outer,lo+.003,hi-.003,cab,true)
    else if(!'IAE'.includes(f.code))stripe(m,f,outer,lo+.003,hi-.003,cab)
    m.slide=[0,0]
  }
  const ledY=b+dh+.116
  const boardW=Math.min(D-.07,f.code.startsWith('K')?.676:1.14)
  if(lightRailProfile(f.code))lightRailDoor(m,f,side,z)
  else if(f.code==='Ko'){
    gtxDisplay(m,f,side,z,true)
    gtxVestibule(m,f,side,z,index)
  }else if(f.code==='Kg'&&index%2===0){
    const x=i-side*.042,y=top+.195
    m.box(lining,0xeaeae6,[i-side*.016,y,z],[.032,.372,D+.014])
    m.box(rubber,0x38393b,[x+side*.003,y,z],[.015,.263,.447])
    if(!m.distant)m.sticker(monitor,screen.doorLcd,sideAt(x-side*.005),z,y,side*.413,.232)
  }else if(f.code==='K9'){
    // Full width, flush mounted replacement in the 9000 series, e.g. 923.
    // https://youtu.be/YK4iWpAFJ-Y?t=115 shows the diagram across the seam.
    const x=i-side*.061,y=top+.176
    m.box(lining,0xe1e0dd,[i-side*.028,y,z],[.056,.323,D+.018])
    m.box(rail,0xbfc2c4,[x+side*.002,y,z],[.012,.26,.882])
    if(!m.distant)m.sticker(monitor,screen.travel,sideAt(x-side*.005),z,y,side*.864,.243)
    m.box(rail,0xa8acac,[x,top+.022,z],[.014,.011,D+.016])
    if(m.detailed)for(const q of sides){
      const screw=z+q*.55
      m.rod(rail,0x666869,[x,top+.041,screw],[x-side*.009,top+.041,screw],.01,8)
    }
  }else if(doorMonitor(f)&&f.code!=='Kg'&&!(f.code==='Kb'&&index===1)&&
           !(f.code==='Ki'&&index%2===(side>0?1:0))){
    const endSign=hasGangwayLed(f.code,f.number)
    const metro=/^K[678]$/.test(f.code)
    const width=metro?.381:.457,height=metro?.234:.257
    const y=top+.197,x=i-side*.061
    m.box(trim,0x515458,[i-side*.019,y,z],[.048,.367,D+.026])
    m.box(lining,metro?0xeae6de:0xe2e3df,[i-side*.028,y,z],[.056,.357,D+.018])
    for(const q of sides){
      const v=z+q*side*(metro?.315:.299)
      m.box(rubber,0x181c21,[x+side*.003,y,v],[.007,height+.009,width+.009])
      const uv=q<0?screen.doorLcd:endSign?screen.doorAd5:screen.doorAd
      if(!m.distant)m.sticker(monitor,uv,sideAt(x-side*.0009),v,y,side*width,height)
      if(m.detailed)m.rod(rail,0x828384,[x,y-.157,v+q*.247],[x+side*.008,y-.157,v+q*.247],.007,8)
    }
    m.box(rail,0xb7b9b7,[i-side*.035,top+.021,z],[.049,.013,D+.016])
  }else if(plan){
    // The ceiling displays show the next stop. Leave a route strip above
    // each doorway, alternating local and network maps on KORAIL stock.
    const y=top+.198
    m.box(lining,0xe3e4df,[i-side*.024,y,z],[.056,.364,D+.05])
    m.box(rail,0xb8bcb7,[i-side*.052,y,z],[.004,.243,1.208])
    const diagram=index%2&&/^K[1cdfhg]$/.test(f.code)?placard.metroStrip:placard.strip
    if(!m.distant)m.sticker(sticker,diagram,sideAt(i-side*.055),z,y,side*1.196,.231)
    m.box(trim,0x6c706e,[i-side*.044,top+.021,z],[.018,.011,D+.014])
  }else if(!airport){
    m.box(enamel,0x1c2225,[i-side*.024,ledY,z],[.049,.214,boardW+.029])
    if(!m.distant)m.sticker(monitor,screen.travel,sideAt(i-side*.05),z,ledY,side*boardW,.186)
  }
  if(!airport)m.box(reverse?rearLamp:doorLamp,0xff7724,[i-side*.056,top+.006,z],[.012,.012,.28])
  if(m.detailed) {
    const metal=sideAt(i-side*.014)
    const exterior=sideAt(o+side*.017)
    const yellow=0xe2b62d
    // Rubber door seals, brushed guide channels and two staggered sill steps.
    m.box(rubber,0x1c2426,[i-side*.008,top-.012,z],[.016,.017,D+.046])
    m.box(rail,0xc5cdce,[i-side*.017,top-.032,z],[.012,.014,D+.064])
    m.box(rail,0xa1a6a3,[o+side*.008,b-.012,z],[.091,.025,D+.046])
    m.box(rubber,0x191d21,[o+side*.023,b-.072,z],[.036,.081,D+.057])
    m.box(alloy,0xbcc0c2,[o+side*.042,b-.109,z],[.044,.022,D+.103])
    for(let j=0;j<6;j++)m.box(rail,j%2?0x4b5152:0xb3b7bc,
      [o-side*(.007+j*.019),b+.012,z],[.007,.004,D-.012])
    for(const k of sides) {
      const edge=z+k*D/2
      m.box(rail,0xbfc3c2,[i-side*.014,b+dh/2,edge+k*.011],[.013,dh+.014,.016])
      m.box(rubber,0x262925,[i-side*.007,b+dh/2,edge-k*.001],[.007,dh,.009])
      m.box(rail,0xd1d8d8,[o+side*.008,b+dh/2,edge+k*.015],[.014,dh+.012,.013])
      m.box(enamel,yellow,[i-side*.017,b+.182,edge+k*.033],[.012,.171,.037])
      m.box(rail,0xd1d8d8,[i-side*.014,b+1.816,edge+k*.021],[.047,.069,.059])
      m.box(rail,0xbac2c3,[i-side*.013,b+.123,edge+k*.028],[.041,.22,.071])
      for(const h of [.183,.474,1.689,1.827]) {
        m.rod(trim,0x656762,[i-side*.021,b+h,edge+k*.047],[i-side*.024,b+h,edge+k*.047],.0051,6)
        m.rod(chrome,0xa8b2b3,[o+side*.011,b+h,edge+k*.021],[o+side*.017,b+h,edge+k*.021],.0041,6)
      }
      if(f.code!=='K9'&&f.code!=='Ko'&&f.code!=='Ki'&&f.code!=='Kc'){
        m.box(rail,0x9da6a7,[i-side*.012,top+.125,edge+k*.074],[.022,.137,.126])
        for(let j=0;j<6;j++)m.box(trim,0x424849,[i-side*.027,top+.083+j*.016,edge+k*.074],[.007,.006,.093])
        m.box(rail,0xa7a8a4,[i-side*.008,top+.18,edge+k*.236],[.011,.043,.031])
      }
      m.box(lining,0xbfc0bc,[i+side*.0001,b+1.296,edge+k*.44],[.003,.886,.008])
      m.box(rail,0xbabcbf,[o+side*.01,top+.017,edge-k*.053],[.024,.029,.146])
    }
    if(!plan||index===0||index===f.doors.length-1){
      m.sticker(sticker,placard.doorLabel,metal,z+D/2+.201,b+1.612,side*.174,.113)
      m.ring(rail,0xaeb4b1,metal,z+D/2+.201,b+1.612,.185,.125,.003,.005)
    }
    m.box(rail,0xc2c7c5,[o+side*.014,top+.091,z],[.034,.029,D+.108])
    m.box(trim,0x444d52,[o+side*.016,top+.073,z],[.027,.01,D+.106])
    if(f.code!=='K5'&&!airport&&!express&&!openEnd(f.code)&&index===0)m.sticker(ink,placard.line,exterior,z+D/2+.234,b+1.459,-side*.176,.099)
  }
  if(m.detailed){
    if(!plan||index===(side>0?f.doors.length-1:0)){
      m.sticker(sticker,placard.call,sideAt(i-side*.008),z-D/2-.19,b+1.57,side*.089,.14)
      const call=z-D/2-.19
      m.housing(trim,0x85898b,[i-side*.007,b+1.435,call],[.015,.144,.096],.007,'x')
      m.housing(gel,0xe6e1ce,[i-side*.02,b+1.435,call],[.024,.136,.09],.007,'x')
      m.rod(rail,0x8e8b84,[i-side*.032,b+1.46,call],[i-side*.037,b+1.46,call],.025,16)
      m.rod(rubber,0x232829,[i-side*.036,b+1.46,call],[i-side*.038,b+1.46,call],.02,16)
      m.rod(gel,0xb42521,[i-side*.038,b+1.46,call],[i-side*.047,b+1.46,call],.017,16,.014)
      for(let j=0;j<5;j++)m.box(rubber,0x282927,[i-side*.033,b+1.387+j*.007,call],[.002,.003,.032])
      for(const u of sides)for(const v of sides)m.rod(trim,0x686866,[i-side*.032,b+1.435+v*.05,call+u*.032],[i-side*.033,b+1.435+v*.05,call+u*.032],.003,6)
    }
    if(f.code!=='K5'&&!airport&&!express&&!openEnd(f.code))m.sticker(monitor,screen.car,sideAt(o+side*.006),z-D/2-.216,b+1.706,-side*.127,.127)
    if(index===0&&f.code!=='Ko'&&!express&&!openEnd(f.code))m.sticker(ink,placard.access,sideAt(o+side*.006),z+D/2+.236,b+1.662,-side*.212,.114)
  }
}
function crewSide(m:CoachMesh,f:TrainSpec,g:CarSpace,side:number){
  const {front,cabBack,eave,half}=g
  const b=f.floor, z0=front,z1=cabBack, o=side*half,i=side*(half-.115)
  if(/^K[blmp]$/.test(f.code)){
    const darkFrame=f.code==='Kb'
    panel(m,{z0,z1,bottom:b-.225,top:eave,wy:b+1.277,ww:z1-z0-.66,wh:.916,
      radius:.085,outer:o,inner:i,skin:painted(f),color:f.body,inside:cream,singlePane:true,darkFrame})
    if(darkFrame)m.sheet(paint,blackFrame,sideAt(o+side*.002),z0,b+1.735,z1,b+g.doorHeight)
    stripe(m,f,o,z0,z1,true)
    return
  }
  const express=f.code==='KeX',body=express?expressOrange:f.body
  // On Line 1 the crew door sits directly behind the solid cab corner.
  // Leave room behind its window for the fully open first passenger door.
  const korail=f.code==='K1'
  const size=korail?.646:Math.min(.704,(z1-z0)*.55),dc=korail?front+.84:z1-size/2-.09
  panel(m,{z0,z1:dc-size/2,bottom:b-.225,top:eave,wy:b+1.302,ww:express||korail?0:Math.max(.07,dc-size/2-z0-.08),wh:.906,
    radius:.055,outer:o,inner:i,skin:painted(f),color:f.code==='K5'||f.code==='Ke'?0x171b1f:body,inside:0xa7a491})
  if(f.code==='K5'){
    const face=sideAt(o+side*.006)
    m.sheet(paint,f.body,face,z0,b-.225,dc-size/2,b+.325)
    m.sheet(paint,f.body,face,z0,b+2.086,dc-size/2,eave)
  }
  // Keep the leading passenger door's pocket opaque even when it extends
  // under the aft edge of the crew door. Leave the door stations fixed.
  const glazing=express?.39:size-.187
  const left=dc-glazing/2,right=hasPhotoModel(f.code)?Math.min(dc+glazing/2,f.doors[0]-f.doorWidth+.08):dc+glazing/2
  panel(m,{z0:dc-size/2,z1:dc+size/2,bottom:b-.038,top:b+1.85,wy:b+1.238,windowZ:(left+right)/2,ww:right-left,wh:express?.734:.915,
    radius:express?.029:.048,outer:o-side*.013,inner:i,skin:painted(f),color:f.code==='Ke'?0x171b1f:f.code==='A'?0xcccac1:body,inside:0xcac5b6})
  m.sheet(painted(f),body,sideAt(o),korail?dc+size/2-.001:z1-.091,b-.225,z1,eave)
  m.sheet(painted(f),body,sideAt(o),dc-size/2,b-.225,dc+size/2,b-.038)
  m.sheet(painted(f),body,sideAt(o),dc-size/2,b+1.85,dc+size/2,eave)
  m.sheet(desk,0xb4ae9d,sideAt(i),dc-size/2,b+1.85,z1,eave)
  m.sheet(desk,0xb4ae9d,sideAt(i),dc+size/2,b,z1,b+1.85)
  m.ring(trim,0x515658,sideAt(o+side*.006),dc,b+.904,size+.022,1.904,.019,.013,sideAt(o-side*.014))
  m.box(chrome,0xd7dbe0,[o+side*.019,b+.713,dc-.11],[.036,.033,.178])
  m.box(rubber,0x22272d,[o,b+.043,dc],[.009,.088,.36])
  m.box(chrome,0xbfc6c8,[o+side*.011,b-.014,dc],[.061,.02,.418])
  for(const d of sides){
    const z=dc+d*(size/2+.04)
    m.tube(chrome,0xe2e6e7,[[o,b+.289,z],[o+side*.032,b+.32,z],[o+side*.032,b+1.13,z],[o,b+1.158,z]],.011)
  }
  if(korail){
    // Crew-door corner posts, running board and stacked side indicators.
    m.box(rail,0xb4b7b5,[o+side*.008,b-.067,dc],[.036,.035,size+.081])
    const lamp=dc+size/2+.25
    m.box(trim,0x272d31,[o+side*.014,b+1.978,lamp],[.037,.187,.089])
    for(let j=0;j<3;j++)
      m.box(enamel,[0xa83337,0xe9b02f,0xb1cd8c][j],[o+side*.037,b+1.932+j*.052,lamp],[.017,.028,.048])
    korailRibs(m,f,o,dc+size/2+.022,z1)
  }
  if(f.code==='Ke'){
    const face=sideAt(o+side*.005)
    m.sheet(alloy,f.body,face,z0,3.158,z1,eave)
    m.sheet(paint,0x171e26,face,dc-size/2,b+1.85,z1,3.158)
    m.sheet(alloy,f.body,face,z0,b-.225,z1,1.818)
    m.fill(paint,0xdde3ea,sideAt(o+side*.009),[[z0,1.751],[z1,1.147],[z1,.939],[z0,1.59]])
    m.fill(paint,f.band,sideAt(o+side*.013),[[z0,1.741],[z1,1.146],[z1,1.863],[z0,1.883]])
    m.ring(trim,0x272f37,sideAt(o+side*.015),dc,b+.904,size+.022,1.904,.019,.018)
  }else if(!'IAE'.includes(f.code))stripe(m,f,o,front,cabBack,true)
}

function korailRibs(m:CoachMesh,f:TrainSpec,o:number,start:number,end:number){
  if(f.number==='312025')return
  const side=Math.sign(o),mid=(start+end)/2
  for(const h of [.025,.211,.397,.762]){
    m.box(alloy,0xbfc1bf,[o+side*.006,f.floor+h,mid],[.017,.022,end-start])
  }
}

// The text faces the reader. The arrows point to the same physical door
// when looking towards either gangway, including in the reversed rear coach.
function gangwayLed(m:CoachMesh,f:TrainSpec,g:CarSpace,reverse:boolean){
  const [u,v,w,h]=screen.endLed5,sign=reverse?-1:1
  for(const side of sides){
    const z=side>0?g.cabBack:g.back-.027
    const y=f.floor+2.094,face=flatAt(z+side*.071)
    m.box(lining,0xd5d7d4,[0,y,z+side*.033],[1.16,.29,.066])
    m.box(rubber,0x293438,[0,y+.028,z+side*.066],[.94,.119,.007])
    m.sticker(monitor,[u+w/8,v,w*.75,h],face,0,y+.028,side*.696,.111)
    m.sticker(monitor,screen.carLabel,face,0,y-.089,side*.197,.083)
    for(const q of sides){
      m.sticker(monitor,[u+(q>0?w*.875:0),v,w/8,h],face,q*sign*.406,y+.028,sign*.116,.111)
      m.box(light,0xfff9ed,[q*.304,y-.146,z+side*.037],[.049,.004,.041])
    }
  }
}
export function sidesAndDoors(m:CoachMesh,f:TrainSpec,g:CarSpace,cab:boolean,reverse:boolean){
  const {front,back,cabBack,eave,half}=g
  const airport=f.code==='Ke',express=f.code==='KeX'
  const singlePane=f.code.startsWith('K')&&!['K6','Ka','Kd','Ko'].includes(f.code)
  const genericSigns=!airport&&!express&&!/^K[45io]$/.test(f.code)&&!openEnd(f.code)&&!(f.code==='K1'&&f.number.startsWith('312'))
  const D=f.doorWidth,b=f.floor,finish=painted(f)
  if(hasGangwayLed(f.code,f.number)&&m.detailed)gangwayLed(m,f,g,reverse)
  if(lightRailProfile(f.code))lightRailEnds(m,f,g,reverse)
  if(f.code==='K1'&&m.detailed){
    // The selected coach can change without rebuilding its geometry.
    for(const s of sides){
      if(cab&&s>0)continue
      const z=s>0?g.cabBack+.017:g.back-.048
      m.sticker(monitor,screen.carLabel,flatAt(z),0,b+2.116,s*.306,.102)
    }
  }
  const cabin=saloonProfile(f)
  if(cabin&&m.detailed&&!doorMonitor(f)&&!(f.code==='K1'&&cabin.trim==='legacy')&&f.code!=='Kc'){
    // Physical arrows flank both monitors and follow the door on the
    // viewer's side of the coach, including the reversed trailing cab.
    for(const z of [-4.6,4.6])for(const face of sides)for(const q of sides){
      const at=flatAt(z+face*.065)
      const y=g.ceiling-.227
      const edge=cabin.trim==='rotem'||cabin.trim==='incheon'?.436:.506
      m.fill(reverse?rearLamp:doorLamp,cabin.trim==='incheon'?0xf02823:0xff792a,at,[[q*edge,y-.056],[q*(edge+.04),y],[q*edge,y+.056]])
    }
  }
  for(const side of sides){
    const o=side*half,i=side*(half-.115)
    if(cab&&!openEnd(f.code))crewSide(m,f,g,side)
    for(let j=0;j<=f.doors.length;j++){
      const a=j===0?(cab&&!openEnd(f.code)?cabBack:front):f.doors[j-1]+D/2
      const v=j===f.doors.length?back:f.doors[j]-D/2
      const len=v-a,mid=(a+v)/2,end=j===f.doors.length||j===0
      // Reserve a full door-leaf pocket on both sides so the panel never
      // slides across a clear saloon window, including the Tozai wide doors.
      const width=Math.max(0,Math.min(len-D-.106,end?1.19:bayWidth[f.code]??2.34))
      const blueWindow=f.code==='Kn'
      const wy=b+1.277
      const porthole=f.code==='M'&&end&&width>.74
      const radius=porthole?.359:f.code==='K5'||airport?.112:/^K[34]$/.test(f.code)?.105:.054
      const bay:Bay={z0:a,z1:v,bottom:b-.225,top:eave,singlePane,wy,ww:porthole?.73:width,wh:porthole?.73:.916,radius,
        outer:o,inner:i,skin:finish,color:airport?0x171e26:blueWindow?sillimBlue:express&&cab&&j===0?expressOrange:f.body,
        inside:['G','M'].includes(f.code)?0xf0e6df:0xe7e9e6}
      if(f.code==='K1'&&f.number==='5111')bay.singlePane=false
      if(f.code==='Ki'||f.code==='Kc'||f.code==='K3'){
        bay.mouldedReveal=true
        bay.radius=.103
      }
      if(f.code==='Ko'){
        if(end)panel(m,{...bay,ww:width,radius:.105})
        else{
          // Two independent fixed lights over each seven-place seat bank.
          const ww=1.65
          for(const s of sides)panel(m,{...bay,z0:s<0?a:mid,z1:s<0?mid:v,
            windowZ:mid+s*(ww/2+.165),ww,wh:.914,radius:.132,singlePane:true})
        }
      }else if(f.code==='Kk'&&!end){
        // Three fixed lights between the two doorway pockets on ART 105.
        const pitch=(len-D-.16)/3
        for(const n of [-1,0,1]){
          const center=mid+n*pitch
          panel(m,{...bay,z0:n===-1?a:center-pitch/2,z1:n===1?v:center+pitch/2,
            windowZ:center,ww:pitch-.295,wh:1.057,wy:b+1.3,radius:.114})
        }
      }else if(express&&!end){
        // The airport express has a continuous black surround, six real
        // openings and an opaque pocket for each sliding door leaf.
        const pocket=D/2+.053,step=(len-2*pocket)/6
        for(let k=0;k<6;k++){
          const z0=a+pocket+k*step
          panel(m,{...bay,z0,z1:z0+step,ww:step-.042,radius:.038,darkFrame:true})
        }
        for(const z0 of [a,v-pocket])panel(m,{...bay,z0,z1:z0+pocket,ww:0,darkFrame:true})
      }else{
        if(f.code==='Kj'){
          bay.wh=1.253;bay.wy=b+1.214
          if(end){
            bay.ww=.435
            bay.windowZ=j===0?a+.547:v-.472
          }
        }
        if(f.code==='Kk'){bay.wh=1.057;bay.wy=b+1.3;bay.radius=.114}
        if(blueWindow){
          bay.radius=.092
          if(end&&(!cab||j>0)){
            bay.ww=.415
            bay.windowZ=j===0?a+.365:v-.365
          }
        }
        panel(m,{...bay,darkFrame:f.code==='Kb'})
        if(f.code==='Kb')m.sheet(paint,blackFrame,sideAt(o+side*.002),a,b+1.735,v,b+g.doorHeight)
        if(f.code==='K4'&&width>1.43&&!m.distant)m.box(trim,0x304043,[o-side*.013,wy,mid],[.004,.849,.009])
      }
      if(openEnd(f.code))automatedBay(m,f,o,a,v,j,reverse)
      if(f.code==='K5')woojinSide(m,f,side,a,v,j,width)
      else if(airport)airportSide(m,f,g,side,a,v,j,cab,placard)
      else if(f.code==='Kj')m.sheet(paint,0x17489f,sideAt(o+side*.006),a,1.018,v,1.089)
      else if(!(f.code==='Kk'&&end))stripe(m,f,o,a,v,cab)
      if(f.code==='K1'){
        // 312014 retains pressed stainless panels. The Cube has smooth white sides.
        korailRibs(m,f,o,a,v)
        if(len>2&&(j===1||j===3))m.sticker(darkGlyph,placard.ad7,sideAt(o+side*.018),mid,b+.574,-side*.84,.244)
        if(cab&&!reverse&&len>1.9&&j===2)m.sticker(darkGlyph,placard.cabNumber,
          sideAt(o+side*.021),mid+len*.28,b+.126,-side*.338,.106)
      }
      if(f.code==='I'||f.code==='E'||f.code==='A'){
        const S=sideAt(o+side*.004)
        const color=f.code==='A'?0x85817f:f.band
        for(const d of sides){
          const start=d>0?mid+width/2:v-len,stop=d>0?v:mid-width/2
          m.sheet(paint,color,S,start,wy-.455,stop,wy+.455)
          if(f.code==='A'&&stop-start>.22)for(let h=0;h<4;h++){
            const line=sideAt(o+side*.006)
            const t=d>0?stop:start,y=wy+.346-h*.115
            m.sheet(paint,f.accent,line,t,y,t-d*(stop-start)*(.96-.159*h),y+.068)
          }
        }
      }
      if(len>.42) {
        m.box(rail,0xb9bfc0,[i-side*.002,b+.054,mid],[.014,.108,len])
        m.box(rubber,0x635f5d,[i-side*.012,b+.011,mid],[.012,.018,len])
      }
      if(width>.4&&f.code!=='Ko'){
        m.box(rail,0xd5dbdb,[i-side*.008,wy-.482,mid],[.039,.025,width+.057])
        if(m.detailed){
          if(!end&&!cabin&&f.code!=='K5')m.sticker(sticker,placard['ad'+((j+(side<0?1:3))%8)],sideAt(i-side*.004),v-.275,wy-.089,side*.258,.128)
          if(j===1&&cabin){
            const y=wy-.027
            m.ring(rail,0xb6bbbd,sideAt(i-side*.008),v-.44,y,.493,.331,.009,.008)
            m.sticker(sticker,placard.map,sideAt(i-side*.006),v-.44,y,side*.478,.315)
          }else if(j===1&&f.code!=='K5')m.sticker(sticker,placard.map,sideAt(i-side*.004),a+.24,wy+.11,side*.32,.219)
          // Line 3's rear-left bay has either seats or a wheelchair space.
          // Its notice is attached to the removable fittings.
          if(end&&!(f.code==='K3'&&j===f.doors.length&&side<0)){
            const label=cabin?placard.accessBar:placard.access
            m.sticker(sticker,label,sideAt(i-side*.006),mid,wy+.08,side*(cabin?.476:.327),cabin?.105:.171)
          }
        }
      }
      if(genericSigns&&(j===1||(!cab&&j===2))){
        const y=eave-.232
        m.box(rubber,0x172329,[o+side*.007,y,mid],[.015,.185,.738])
        m.sticker(ink,placard.destination,sideAt(o+side*.017),mid,y,-side*.651,.159)
      }
      if(genericSigns&&!/^K[cfh]$/.test(f.code)&&j===1){
        // Small vitreous-enamel ownership plate alongside the destination LED.
        const z=mid+.642,y=eave-.26
        m.box(trim,0x60686b,[o+side*.006,y,z],[.013,.129,.378])
        m.sticker(ink,placard.operator,sideAt(o+side*.014),z,y,-side*.359,.117)
      }
      if(genericSigns&&f.code!=='K1'&&f.code!=='Kc'&&f.code!=='Kd'&&j===1&&m.detailed){
        m.sticker(f.code==='G'?glyph:ink,placard.number,sideAt(o+side*.005),mid,b+.195,-side*.415,.14)
      }
      if(j<f.doors.length)carDoor(m,f,g,side,f.doors[j],j,reverse,cab)
    }
    roofBands(m,f,o,front,back,eave,cab?cabBack:undefined)
    if(f.code==='K1'&&f.number!=='312025'){
      const start=cab?front+.528:front
      for(const y of [eave-.344,eave-.082]){
        m.box(alloy,0xbfc1bf,[o+side*.005,y,(start+back)/2],[.014,.021,back-start])
      }
    }
    m.box(trim,0x737c82,[o-side*.008,b-.222,(front+back)/2],[.024,.023,back-front])
    m.box(chrome,0xcad2d4,[o+side*.005,eave-.013,(front+back)/2],[.013,.024,back-front])
    for(const z of f.doors){
      m.box(trim,0x55595c,[o+side*.009,eave-.191,z+.915],[.019,.133,.077])
      m.box(reverse?rearLamp:doorLamp,0x8c2424,[o+side*.025,eave-.167,z+.915],[.021,.059,.042])
    }
  }
}

export function roof(m:CoachMesh,f:TrainSpec,g:CarSpace){
  const {eave,half,front,back,ceiling}=g
  const color=f.code==='G'?0xa52c29:f.code==='M'?0xd41424:'E'.includes(f.code)?0xa09a94:tint(f.body,.76)
  const crown=f.height-eave
  const soffit=ceiling-(f.code==='K5'||f.code==='K6'?.019:.087)
  const cap=(a:number,z:number):V=>[half*Math.sin(a),eave+crown*Math.pow(Math.max(0,Math.cos(a)),.58),z]
  m.patch(painted(f),color,(u,v)=>cap((u-.5)*Math.PI,mix(front,back,v)),m.detailed?32:14,1)
  m.box(lining,0xe7e6e0,[0,ceiling+.016,(front+back)/2],[(half-.24)*2,.038,back-front])
  for(const sign of sides) {
    const p:V[]=[[sign*(half-.116),eave-.006,front],[sign*(half-.193),soffit,front],[sign*(half-.366),ceiling,front]]
    m.loft(lining,0xd5d5d1,p,p.map(([x,y])=>[x,y,back]))
    if(m.detailed) {
      for(let z=front+1.21;z<back-.62;z+=1.62){
        m.box(trim,0x69686a,[sign*Math.min(.69,half-.423),f.height-.014,z],[.771,.017,.032])
      }
    }
  }
}
