// AREX set 223. Contours estimated from the official Yongyu arrival film
// (PnVALjQA0xU 00:58, 02:37) and the Jan 10 mainline trial (_XKAIfdnQ1o
// 05:02, 05:45). The 20 m car spacing stays fixed at the platform doors.
import {alloy,chrome,clamp,darkGlyph,desk,glyph,ink,led,light,mix,paint,pane,rubber,sideAt,sides,trim,
  type CoachMesh,type Finish,type Rect,type Surface} from './geometry.ts'
import type {TrainSpec} from './fleet.ts'
import type {CarSpace} from './shell.ts'

const mask=0x101824, silver=0xe0e5eb
type Decals=Record<string,Rect>

export function airportNose(m:CoachMesh,f:TrainSpec,g:CarSpace,rear:boolean,prints:Decals){
  const {front,half,eave}=g
  const edge=(x:number)=>eave+(f.height-eave)*Math.pow(Math.max(0,1-(x/half)**2),.29)
  // The taper at the eaves runs into the existing curved car roof. The
  // broad nose has a convex centre and much tighter radii at the shoulders.
  const face=(depth=0):Surface=>(x,y)=>{
    const q=Math.abs(x)/half
    const z=-10.39+.455*(y-2.05)-.35*Math.max(0,2.05-y)+.82*Math.max(0,1.03-y)
    const rake=mix(z,front,clamp((y-3.41)/Math.max(.01,edge(x)-3.41))**2)
    const s=q*q*.174+.826*(1-Math.sqrt(Math.max(0,1-q**6)))
    return [x,y,mix(rake,front,s)-depth]
  }
  const F=face()
  const sill=2.04,header=3.078
  const glass=(y:number)=>.961+(y-sill)*.175
  const brim=(y:number)=>.764+.301*(y-1.23)
  const strip=(material:Finish,color:number,lo:number,hi:number,left:(y:number)=>number,right:(y:number)=>number,n=10,depth=0)=>{
    const S=face(depth)
    m.patch(material,color,(u,v)=>{
      const y=mix(lo,hi,v)
      return S(mix(left(y),right(y),u),y)
    },n,Math.max(2,Math.ceil((hi-lo)*6)))
  }
  const span=(material:Finish,color:number,lo:number,hi:number,r:(y:number)=>number,depth=0)=>
    strip(material,color,lo,hi,y=>-r(y),r,28,depth)
  // Complete the dark skirt around the normally hidden automatic coupler.
  span(trim,0x555960,.239,.659,()=>half)
  span(alloy,0xcad0d8,.659,1.254,()=>half)
  m.patch(trim,0x3c424b,(u,v)=>{
    const x=(u-.5)*2*half,z=F(x,.239)[2]
    return [x,.239,mix(z,front,v)]
  },28,1)
  span(paint,mask,1.254,sill,brim)
  span(pane,0x2c4757,sill,header,glass)
  span(paint,mask,header,3.45,brim)
  for(const d of sides){
    strip(paint,mask,sill,header,y=>d*glass(y),y=>d*brim(y),3)
    strip(paint,silver,1.254,1.741,y=>d*brim(y),()=>d*half)
    // A tapered quarter light extends the cab window around each cheek.
    const post=(y:number)=>Math.min(half-.006,brim(y)+.298)
    strip(paint,silver,1.883,3.158,y=>d*brim(y),y=>d*post(y))
    strip(pane,0x1f3448,1.883,3.158,y=>d*post(y),()=>d*half)
    strip(rubber,0x18212c,1.883,3.158,y=>d*post(y),y=>d*Math.min(half,post(y)+.034),2,.006)
    strip(paint,silver,3.158,3.45,y=>d*brim(y),()=>d*half)
    strip(paint,f.band,1.94,3.45,y=>d*brim(y),y=>d*(brim(y)+.071*(y-1.94)),4,.009)
    strip(paint,f.band,3.389,3.45,y=>d*(brim(y)+.068*(y-1.94)),()=>d*half,5,.01)
    const tip=(y:number)=>d*mix(half,post(y),(y-1.741)/.142)
    strip(paint,silver,1.741,1.883,y=>d*brim(y),tip)
    strip(paint,f.band,1.741,1.883,tip,()=>d*half,6)
    strip(rubber,0x090f13,sill,header,y=>d*glass(y),y=>d*(glass(y)+.042),2,.009)
    // Flush smoked housings follow the front mould. Only the two outboard
    // red elements light at the trailing end.
    const lamp=(a:number,b:number,h:number,mat:Finish,color:number,lift:number)=>{
      const S=face(lift)
      m.patch(mat,color,(u,v)=>{
        const t=mix(a,b,u)
        return S(d*(.891+.497*t+.072*v),1.301+.217*t+h*v+.024*t*t)
      },8,2)
    }
    lamp(-.045,1,.165,chrome,0xcbd2d8,.014)
    lamp(0,.96,.151,rubber,0x10161f,.024)
    for(let j=0;j<5;j++){
      const t=.139+j*.165,x=d*(.932+.494*t),y=1.373+.241*t
      const on=rear?j>=3:j<3
      m.round(chrome,0x8f9398,face(.043),x,y,.077,.077,.038,3)
      m.round(on?rear?light:led:trim,on?rear?0xff2222:0xfdfaff:j<3?0x737d83:0x591d25,face(.051),x,y,.06,.06,.03,3)
    }
    // Pair of parked blades on the uninterrupted windscreen.
    const arm=face(.036)
    const point=arm(d*.14,1.995),joint=arm(d*.792,2.393)
    m.rod(trim,0x24272c,point,joint,.014)
    m.rod(trim,0x363c41,arm(d*.16,1.974),arm(d*.791,2.36),.007)
    m.rod(rubber,0x15191e,arm(d*.758,2.147),arm(d*.864,2.902),.012)
    m.rod(trim,0x464c53,face(.018)(d*.14,1.995),point,.047,10)
    // Join the lower front to the side of the cab without a floating sill.
    m.quad(trim,0x555960,[d*half,.239,front],[d*half,.239,-9.02],[d*half,.659,-8.59],[d*half,.659,front])
    m.sheet(alloy,0xcad0d8,sideAt(d*half),front,.659,-8.59,.925)
  }
  // Rounded header, blue accents and painted A-pillars converge at the roof.
  m.patch(paint,mask,(u,v)=>{
    const x=half*Math.sin((u-.5)*Math.PI)
    return F(x,mix(3.45,edge(x),v))
  },36,8)
  const lip=(x:number)=>1.343-.15*(x/.938)**2
  m.patch(paint,silver,(u,v)=>{
    const x=half*Math.sin((u-.5)*Math.PI)
    const bottom=.907+.334*(x/half)**4
    return face(.021)(x,mix(bottom,Math.max(lip(x),1.268+.067*(x/half)**6),v))
  },36,5)
  m.tube(trim,0x3c424b,Array.from({length:24},(_,i)=>{
    const y=.239+1.102*i/23
    return face(y<.88?.008:.03)(0,y)
  }),.007)
  m.tube(trim,0x555e6a,Array.from({length:21},(_,i)=>face(.03)((i-10)*.079,lip((i-10)*.079))),.007)
  for(const d of sides)for(const y of [1.41,1.81])m.round(chrome,0xbfc7cd,face(.011),d*.575,y,.032,.032,.016)
  for(const y of [sill,header])span(rubber,0x0b0d12,y-.021,y+.021,yy=>glass(yy)+.025,.009)
  // Divide the print into strips, otherwise the flat corners lift off the
  // compound curvature and the centre clips through the destination board.
  const label=(key:string,x:number,y:number,w:number,h:number,finish:Finish)=>{
    const [a,b,c,e]=prints[key],S=face(.025)
    for(let i=0;i<12;i++){
      const l=x+w*(.5-i/12),r=l-w/12
      m.card(finish,[a+i*c/12,b,c/12,e],S(l,y+h/2),S(r,y+h/2),S(r,y-h/2),S(l,y-h/2))
    }
  }
  label(rear?'service':'number',-.576,1.911,.332,.096,glyph)
  label('operator',0,1.631,.796,.209,glyph)
  span(trim,0x303844,3.144,3.45,()=>.772,.011)
  label('destination',0,3.296,1.472,.265,ink)
  // The windscreen overhangs the original cab. Close the resulting gap
  // with an anti-glare shelf stepped down at the right-hand console.
  for(const [a,b,y] of [[-1.36,.303,2.211],[.303,1.34,1.967]]){
    m.patch(desk,0x252831,(u,v)=>{
      const x=mix(a,b,u)
      return [x,mix(y,2.018,v),mix(front+.04,F(x,2.018)[2]+.01,v)]
    },14,2)
    m.sheet(desk,0x212731,(x,y)=>[x,y,front+.01],a,.934,b,y)
  }
  m.quad(desk,0x1f2630,[.303,2.211,front],[.303,1.967,front],F(.303,2.018),F(.303,2.018))
}

// All colour breaks on a leaf use the same moving local origin as its glass.
// Restrict the blue diagonal to solid areas below and beside the windows.
export function airportStripe(m:CoachMesh,f:TrainSpec,x:number,a:number,b:number,cab:boolean,door=false){
  const S=sideAt(x+Math.sign(x)*.005)
  const y0=door?f.floor+.013:f.floor-.225
  m.sheet(alloy,f.body,S,a,y0,b,1.818)
  if(!door)m.sheet(alloy,f.body,S,a,3.158,b,f.height-.251)
  const start=cab?Math.max(a,-5.32):a
  if(start<b)for(let i=0;i<3;i++){
    const y=1.166+i*.188
    m.sheet(paint,i===2?f.accent:f.band,sideAt(x+Math.sign(x)*.008),start,y,b,y+.082)
  }
  if(cab&&a<-4.46){
    const end=Math.min(-4.46,b)
    const patch=(color:number,lower:(z:number)=>number,upper:(z:number)=>number,offset:number)=>{
      const plane=sideAt(x+Math.sign(x)*offset)
      m.patch(paint,color,(u,v)=>{
        const z=mix(a,end,u)
        return plane(z,mix(lower(z),upper(z),v))
      },8,1)
    }
    const low=(z:number)=>Math.max(y0,Math.min(1.818,1.124+.421*(z+7.9)))
    const high=(z:number)=>Math.min(1.818,low(z)+.725)
    patch(silver,z=>Math.max(y0,low(z)-.243),low,.009)
    patch(f.band,z=>Math.max(y0,low(z)),high,.012)
    // The diagonal intersects the door jams on both sides of the glass.
    const rise=(z:number)=>Math.min(3.441,1.816+.44*(z+7.9))
    const mark=(a:number,b:number,h:number)=>{
      const S=sideAt(x+Math.sign(x)*.012)
      m.patch(paint,f.band,(u,v)=>{
        const z=mix(a,b,u)
        return S(z,mix(1.817,Math.min(h,rise(z)),v))
      },2,1)
    }
    if(door){
      mark(a,a+.064,2.96)
      mark(b-.064,b,2.96)
    }else if(end-a<.3)mark(a,end,2.96)
    else {
      mark(a,a+.685,3.03)
      m.fill(paint,f.band,sideAt(x+Math.sign(x)*.012),
        [[a+.685,2.895],[a+.685,rise(a+.685)],[-4.944,3.446],[-4.31,3.446]])
    }
  }
}

export function airportSide(m:CoachMesh,f:TrainSpec,g:CarSpace,side:number,a:number,b:number,j:number,cab:boolean,prints:Decals){
  const x=g.half*side,mid=(a+b)/2
  airportStripe(m,f,x,a,b,cab)
  if(j===1||j===3){
    const S=sideAt(x+side*.011)
    m.sheet(alloy,f.body,S,mid-.983,1.157,mid+.983,1.682)
    m.sticker(darkGlyph,prints.emblem,sideAt(x+side*.014),mid,1.404,-side*1.722,.483)
  }
  if(j===2){
    const S=sideAt(x+side*.007)
    m.round(rubber,0x11171c,S,mid,3.037,.816,.18,.026)
    m.sticker(ink,prints.destination,sideAt(x+side*.012),mid,3.04,-side*.739,.148)
  }
}
