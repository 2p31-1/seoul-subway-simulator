import type { TrainSpec } from '../fleet.ts'
import {
  type CoachMesh, chrome, clamp, glyph, led, light, mix, paint, pane, rubber,
  sideAt, sides, trim,
} from '../geometry.ts'
import type { CarSpace } from '../shell.ts'
import { incheon } from './Ka.ts'

// Incheon line 2, first batch. 2016 at the depot, 2110 on the viaduct,
// 2002 with tail lamps lit. Dimensions are estimated from the elevations.
// https://ojsfile.ohmynews.com/PHT_IMG_FILE/2016/0803/IE001999994_PHT.jpg
// https://commons.wikimedia.org/wiki/File:ITC-train-2110.jpg
// https://cdn.electimes.com/news/photo/202501/349253_554610_349.jpg
const orange=0xf08c26, silver=0xb5b9bf, mask=0x171b22, seam=0x0b0e12

export function face(m:CoachMesh,f:TrainSpec,g:CarSpace,rear:boolean){
  const h=g.half,w=1.049,jamb=.475,base=-.225
  const {S,cap,panel,close,label,badge}=incheon(m,f,g,(x,y)=>{
    const q=x/h,rise=Math.max(0,y-.84)
    return .069+.062*q*q+.224*q**10+(.124*rise+.061*rise**3)*(1-.86*q**6)
  })
  // One-piece silver corner posts. The black fascia curves back at the
  // cant rail and is interrupted only by the two cab panes and the exit.
  close(silver,base)
  for(const d of sides){
    panel(paint,silver,d*w,d*h,base,cap,0,9,14)
    panel(trim,0x454950,d*.42,d*h,x=>-.523+.207*(x/h)**4,base,0,9,2)
    m.patch(trim,0x32373e,(u,v)=>{
      const x=d*mix(.42,h,u)
      const [px,py,pz]=S()(x,-.523+.207*(x/h)**4)
      return [px,mix(py,f.floor+base,v),mix(pz,g.front,v)]
    },9,1)
  }
  panel(paint,mask,-w,w,base,.763,0,24,3)
  panel(paint,mask,-w,w,1.698,cap,0,32,9)
  const glazing=(a:number,b:number,low:number,high:number)=>{
    // Quarter-circle corners in the metal cutout continue into the seal.
    const r=.06,n=14
    const corner=(x:number)=>r-Math.sqrt(Math.max(0,r*r-Math.max(0,r-Math.min(x-a,b-x))**2))
    const lo=(x:number)=>low+corner(x), hi=(x:number)=>high-corner(x)
    panel(paint,mask,a,b,.763,lo,0,n,2)
    panel(paint,mask,a,b,hi,1.698,0,n,2)
    panel(pane,0x152938,a,b,lo,hi,0,n,6)
    panel(rubber,seam,a,b,x=>lo(x)-.017,lo,.006,n)
    panel(rubber,seam,a,b,hi,x=>hi(x)+.017,.006,n)
    for(const x of [a,b])panel(rubber,seam,x-.009,x+.009,low+.043,high-.043,.007,1,7)
  }
  glazing(-.422,.422,.894,1.637)
  for(const d of sides){
    const x=d*.763
    panel(paint,mask,d*.422,d*.538,.763,1.698,0,4,7)
    glazing(x-.225,x+.225,.796,1.582)
    panel(paint,mask,d*.988,d*w,.763,1.698,0,3,7)
    const l=x-.257,r=x+.257
    panel(trim,0x34373c,l,r,1.67,1.997,.007,9,5)
    panel(trim,seam,l+.009,r-.009,1.681,1.986,.013,9,4)
    label(d<0?'destination':'service',x,1.831,.476,.179,undefined,.026)
    // Two parallel links on each pantograph wiper, anchored to the grille.
    for(const span of [-.032,.032]){
      const pivot=d*(.709+span),tip=d*(.955+span)
      m.rod(trim,0x24252b,S(.011)(pivot,.531),S(.075)(pivot,.531),.033)
      m.rod(chrome,0x999ea5,S(.075)(pivot,.531),S(.086)(pivot,.531),.014)
      m.rod(rubber,seam,S(.067)(pivot,.531),S(.054)(tip,1.143),.012)
    }
    m.rod(trim,mask,S(.054)(d*.923,1.143),S(.054)(d*.998,1.143),.016)
    m.tube(rubber,seam,[.789,.977,1.143,1.33,1.508].map(y=>S(.046)(d*(.984+.073*(y-1.143)),y)),.013)
  }
  // Alternating dark louvers, brushed lips and orange inserts on the door.
  const lo=.178,hi=.437
  panel(paint,orange,-jamb,jamb,lo,hi,.012,12)
  for(let i=0;i<19;i++){
    const y=base+.047+i*.052
    if(y>lo-.01&&y<hi)continue
    panel(trim,0x41464e,-w,w,y,y+.017,.007,22)
    panel(trim,0x937056,-jamb,jamb,y+.004,y+.014,.01,10)
    if(m.detailed)panel(trim,0x05070b,-w,w,y-.008,y,.009,22)
  }
  for(const d of sides){
    const x=d*.763
    panel(paint,0xd6d8d6,d*jamb,d*w,lo,hi,.012,10)
    for(const s of sides){
      for(let j=0;j<4;j++){
        const y=.213+j*.055
        panel(trim,0x797d82,x+s*.146,x+s*.253,y,y+.012,.019,3)
      }
    }
    m.ring(chrome,0xcaced3,S(.03),x,.306,.28,.246,.017,.019,S(.046))
    m.round(trim,0xb3b7bb,S(.041),x,.306,.249,.212,.011)
    m.ring(chrome,0x9ea5a8,S(.046),x,.306,.192,.192,.096,.023,S(.064))
    m.round(rear?trim:light,rear?0x535965:0xffffef,S(.067),x,.306,.15,.15,.075)
    m.round(trim,0x070a0e,S(.024),x,.076,.302,.13,.024)
    m.round(rear?led:trim,rear?0xf81612:0x57161b,S(.034),x,.076,.186,.057,.009)
    panel(rubber,seam,d*jamb-.009,d*jamb+.009,base,1.81,.018,1,18)
  }
  panel(rubber,seam,-jamb,jamb,1.797,1.812,.018,14)
  panel(trim,0x525760,-jamb,jamb,1.815,1.822,.018,14)
  badge(.307,.212,.021)
  label(rear?'tailNumber':'number',-.764,-.118,.546,.145,glyph,.024)
}

// The orange and white stripes roll down to the bottom of the front post.
// Both edges are swept independently so the stripe keeps its width on the bend.
export function stripe(m:CoachMesh,f:TrainSpec,x:number,z0:number,z1:number){
  const p=sideAt(x+Math.sign(x)*.005),b=f.floor
  const atFront=Math.abs(z0+f.length/2-.48)<.001
  const end=atFront?Math.min(z1,z0+.93):z0
  const top=.757,sill=Math.abs(x)<f.width/2-.01?.776:.819
  for(const [c,a,t] of [[0xffffff,.506,.572],[orange,.572,top],[mask,top,sill]]){
    const height=(z:number,y:number)=>{
      const u=clamp((z-z0-.139*(top-y)/(top-.506))/.72)
      return b+mix(-.225,y,1-(1-u)**3)
    }
    if(atFront)m.patch(paint,c,(u,v)=>{
      const z=mix(z0,end,u)
      return p(z,mix(height(z,a),c===mask?b+t:height(z,t),v))
    },24,1)
    if(end<z1)m.sheet(paint,c,p,end,b+a,z1,b+t)
  }
}
