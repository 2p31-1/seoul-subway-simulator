import type {TrainSpec} from './fleet'
import type {CarSpace} from './shell'
import {CoachMesh,alloy,chrome,clamp,darkGlyph,flatAt,gel,glyph,ink,led,mix,paint,pane,rubber,sideAt,sides,trim,
  type Finish,type Rect,type Surface,type V} from './geometry.ts'
import {placard} from './printing.ts'

// Approximate the outline from the straight-on photo of 5101 (HKBS 665116)
// and the two views of the cab ends in Seoul Media Hub 2003699 and 2009264.
export function woojinFace(m:CoachMesh,f:TrainSpec,g:CarSpace,rear:boolean){
  const h=g.half,b=f.floor,mask=0x10141a,base=b-.225,front=-f.length/2+.102
  const ledge=b+.349,lo=b+1.028,hi=b+1.987
  // Leave a narrow return at the corners so the patch still has normals
  // where the bevel meets the bottom of the black mask.
  const chine=(x:number)=>b-.058+.406*clamp((Math.abs(x)-1.104)/.3)**2
  const S=(d=0):Surface=>(x,y)=>{
    const a=Math.abs(x)/h
    const lip=chine(x)
    const z=front+.153*clamp((y-b)/2.59)+.063*a*a+.143*a**12+.059*clamp((lip-y)/(lip-base))
    return [x,y,z-d]
  }
  const cap=(x:number)=>g.eave+(f.height-g.eave)*Math.max(0,1-(x/h)**2)**.29
  const aperture=(y:number)=>1.329+.018*(y-lo)
  const edge=(y:number)=>1.391+.028*(y-lo)
  // One uninterrupted transparent aperture, bordered by a tapered ceramic band.
  const n=m.detailed?40:20
  function band(mat:Finish,col:number,x0:number,x1:number,
    a:number|((x:number)=>number),v:number|((x:number)=>number),d=0,count=n){
    const p=S(d)
    m.patch(mat,col,(u,t)=>{
      const x=mix(x0,x1,u)
      return p(x,mix(typeof a==='number'?a:a(x),typeof v==='number'?v:v(x),t))
    },count,2)
  }
  band(paint,f.body,-h,h,base,chine)
  band(paint,0xfafaf7,-h,h,chine,ledge)
  band(paint,mask,-h,h,ledge,lo)
  band(rubber,0x080e14,-aperture(lo),aperture(lo),lo-.016,lo+.002,.006)
  m.patch(pane,0x162332,(u,v)=>{
    const y=mix(lo,hi,v)
    return S()(aperture(y)*(u*2-1),y)
  },n,4)
  const brow=(x:number)=>cap(x)-.032-.161*clamp((Math.abs(x)-1.213)/.228)**3
  band(paint,mask,-1.441,1.441,hi,brow)
  band(rubber,0x060d10,-aperture(hi),aperture(hi),hi-.003,hi+.019,.006)
  band(paint,f.body,-1.441,1.441,brow,cap)
  for(const s of sides){
    const strip=(mat:Finish,col:number,from:number,to:number,l:(y:number)=>number,
        r:(y:number)=>number,depth=0)=>{
      const p=S(depth)
      m.patch(mat,col,(u,v)=>{
        const y=mix(from,to,v)
        return p(s*mix(l(y),r(y),u),y)
      },7,4)
    }
    strip(rubber,0x14191d,lo,hi,aperture,edge)
    strip(paint,mask,lo,hi,edge,()=>h)
    strip(paint,f.body,ledge+.11,hi,edge,y=>edge(y)+.044,.009)
    strip(paint,f.body,hi,g.eave,edge,()=>1.461,.009)
    band(paint,f.body,1.441*s,h*s,hi,cap,0,8)
    // The corner wraps into a black side-window surround just ahead of the
    // crew door. Seal the end profile to the straight section of the car.
    for(const [a,v,color] of [[base,ledge,f.body],[ledge,hi,mask],[hi,g.eave,f.body]]){
      m.patch(paint,color,(u,t)=>{
        const y=mix(a,v,t)
        return [s*h,y,mix(S()(s*h,y)[2],g.front,u)]
      },1,2)
    }
    const cx=s*1.045,cy=ledge+.109
    m.round(rubber,0x080b0f,S(.015),cx,cy,.6,.132,.014)
    for(const q of sides){
      const x=cx+q*.151
      m.round(trim,0x495156,S(.022),x,cy,.272,.103,.012)
      const lit=rear?q===s:q!==s
      m.round(gel,lit?(rear?0xaf181b:0xb9bbad):0x232932,S(.025),x,cy,.258,.088,.012)
      if(lit)m.sticker(pane,[rear?4:2,0,1,1],S(.051),x,cy,.684,.357)
      for(let i=0;i<5;i++)for(const row of sides){
        const px=x+.043*(i-2)+row*.006,py=cy+row*.019
        m.rod(lit?led:chrome,lit?(rear?0xff1827:0xfffbe9):0x868b88,S(.026)(px,py),S(.033)(px,py),.014,7)
      }
    }
  }
  m.patch(paint,f.body,(u,v)=>{
    const x=h*Math.sin((u-.5)*Math.PI),y=cap(x)
    return [x,y,mix(S()(x,y)[2],g.front,v)]
  },n,1)
  m.patch(trim,0x414746,(u,v)=>{
    const x=mix(-h,h,u)
    return [x,base,mix(S()(x,base)[2],g.front,v)]
  },n,1)
  const sign=(rect:Rect,x:number,y:number,w:number,height:number,mat:Finish)=>{
    const [u,v,uw,vh]=rect,p=S(.013)
    for(let i=0;i<10;i++){
      const a=x+w*(.5-i/10),z=a-w/10
      m.card(mat,[u+uw*i/10,v,uw/10,vh],p(a,y+height/2),p(z,y+height/2),p(z,y-height/2),p(a,y-height/2))
    }
  }
  sign(placard.destination,0,hi+.277,1.384,.272,ink)
  sign(rear?placard.service:placard.number,1.039,lo-.123,.374,.128,glyph)
  band(rubber,0x050608,-1.375,1.375,lo-.254,lo-.245,.006)
  band(rubber,0x050608,-1.375,1.375,ledge+.235,ledge+.242,.006)
  band(rubber,0x050608,.394,.402,ledge,lo,.007,1)
  band(rubber,0x050608,.394,.402,hi,brow,.007,1)
  // One pantograph wiper, parked horizontally across the right-hand pane.
  const p=S(.046)
  m.rod(trim,0x242a2f,S(.003)(0,lo-.289),p(0,lo-.289),.047,14)
  for(const dx of [0,.037])m.rod(trim,0x191c20,p(dx,lo-.289),p(dx-.813,lo+.158),.011,7)
  m.tube(rubber,0x0b0f12,[p(-1.196,lo+.147),p(-.954,lo+.157),p(-.712,lo+.16),p(-.478,lo+.15)],.015,8)
  m.box(trim,0x323638,[-.006,hi-.043,S()(0,hi)[2]+.06],[.092,.122,.09])
  m.rod(chrome,0xced3d2,S()(0,hi-.041),S(.013)(0,hi-.041),.034,12)
  m.rod(rubber,0x0b161a,S(.014)(0,hi-.041),S(.017)(0,hi-.041),.022,12)
  m.rod(chrome,0xdde0df,S(.008)(0,ledge+.105),S(.018)(0,ledge+.105),.088,24)
  m.rod(trim,0x32373c,S(.018)(0,ledge+.105),S(.022)(0,ledge+.105),.077,24)
  m.sticker(glyph,placard.emblem,S(.023),0,ledge+.105,-.13,.13)
  cabTrim(m,f,g,ledge)
}

function cabTrim(m:CoachMesh,f:TrainSpec,g:CarSpace,ledge:number){
  const {half,front,cabBack,eave}=g,b=f.floor
  const end=cabBack-.09,start=end-.704,door=(start+end)/2
  // The black joint follows the roof across the cab and terminates in the
  // quarter lights. The white pillar separates the small pane and crew door.
  m.patch(rubber,0x161821,(u,v)=>{
    const a=(u-.5)*Math.PI
    return [(half+.003)*Math.sin(a),eave+(f.height-eave+.004)*Math.cos(a)**.58,front-.047+v*.053]
  },32,1)
  for(const s of sides){
    const side=sideAt(s*(half+.009)),pillar=front+.509
    m.sheet(rubber,0x161821,side,front-.047,b+1.987,front+.006,eave)
    m.sheet(paint,f.body,side,front,b+1.987,start,eave)
    m.sheet(paint,f.body,side,front-.038,b-.225,start,ledge)
    m.sheet(paint,f.body,side,pillar,ledge,start,b+1.987)
    m.sheet(paint,0x171b1f,side,front+.44,b+.783,pillar,b+1.799)
    for(const q of sides){
      const y=q>0?b+1.987:ledge
      m.patch(paint,f.body,(u,v)=>[s*(half+.011),y-q*.076*v,pillar-.076*u*(1-Math.sqrt(1-(1-v)**2))],1,8)
    }
    m.ring(rubber,0x0f171c,sideAt(s*(half+.012)),front+.238,b+1.302,.438,.964,.064,.034)
    m.ring(trim,0x24292c,side,door,b+.904,.716,1.918,.048,.034)
    m.box(rubber,0x191d21,[s*(half+.004),b-.076,door],[.036,.087,.633])
    m.box(alloy,0xcacac3,[s*(half+.022),b-.037,door],[.083,.022,.637])
    m.tube(alloy,0xc6c8c6,[[s*(half+.018),b+1.853,start-.034],[s*(half+.018),b+1.91,start+.015],
      [s*(half+.018),b+1.91,end-.015],[s*(half+.018),b+1.853,end+.034]],.014,7)
  }
}

export function woojinGear(m:CoachMesh,f:TrainSpec,front:number,y:number){
  for(const s of sides){
    const top:V[]=[[s*1.136,y+.091,front+.184],[s*1.396,y+.091,front+.241],
      [s*1.544,y+.091,front+.437],[s*1.544,y+.091,front+1.119]]
    const low=top.map(([x,h,z],i):V=>[x*(i===0?1.127:.976),h-.214,z+.057])
    m.loft(paint,f.body,top,low)
    m.loft(rubber,0x13171b,top,top.map(([x,h,z])=>[x,h+.02,z]))
    const px=s*.996
    m.box(trim,0x373c40,[px,y-.048,front+.263],[.321,.163,.338])
    m.rod(trim,0x505658,[px,y-.059,front+.147],[px,y-.059,front-.084],.091,10)
    for(let i=0;i<3;i++)m.box(paint,0xcbd0cf,[px,y-.117+i*.056,front-.101],[.341,.048,.054])
    m.rod(alloy,0x797e7e,[s*1.236,y-.038,front+.263],[s*1.236,y-.038,front+.013],.081,10)
    m.ring(alloy,0xb0b3b0,flatAt(front+.009),s*1.236,y-.038,.131,.129,.046,.022)
    m.tube(rubber,0x1b2022,[[s*1.236,y-.087,front+.053],[s*1.19,y-.24,front+.119],[s*1.07,.397,front+.215],
      [s*.957,.34,front+.258],[s*.813,.329,front+.321],[s*.679,.377,front+.364],[s*.531,y-.158,front+.371]],.019,8)
    m.box(trim,0x686e71,[s*.187,.57,front-.048],[.069,.177,.143])
    m.fill(paint,0xffcc27,flatAt(front-.175),[[s*.126,.552],[s*.156,.496],[s*.096,.496]])
  }
  m.housing(paint,0xcccfc9,[0,.517,front-.062],[.428,.178,.222],.033)
}

// The violet belt meets the lower part of the windows and stops at each
// stainless door. It curves around the small end windows at the gangway.
export function woojinSide(m:CoachMesh,f:TrainSpec,side:number,a:number,v:number,j:number,ww:number){
  const x=side*(f.width/2+.002),b=f.floor,z=(a+v)/2
  const S:Surface=(u,y)=>[x,b+y,u]
  const end=j===0||j===4
  if(!end){
    const curve=(u:number)=>{const t=clamp(u);return t*t*(3-2*t)}
    for(const q of sides){
      m.patch(paint,f.band,(u,t)=>{
        const d=u*(v-a)/2
        const rise=curve((d-ww/2-.004)/.26)
        return S(z+q*d,mix(.679+.282*rise,.788+.447*rise,t))
      },m.detailed?32:18,1)
    }
    if(j===1||j===3)m.sticker(darkGlyph,placard.operator,S,j===1?a+.341:v-.341,.466,-side*.482,.129)
    return
  }
  if(ww<=.15){
    m.round(paint,f.band,S,v-.087,1.092,.174,.275,.08)
    return
  }
  const q=j===0?1:-1,r=(v-a)/2,w=ww/2+.022
  const T:Surface=(u,y)=>S(z+q*(u-r),y)
  // Half of the diagonal design on each side of the bellows. Keep paint
  // out of the actual glass, even on the narrower end-saloon windows.
  m.sheet(paint,f.band,T,0,.953,r-w,1.231)
  m.sheet(paint,f.band,T,r+w,.953,2*r,1.231)
  if(q*side>0){
    m.fill(paint,f.band,T,[[0,-.171],[r*1.93,-.171],[r*1.73,.253],[0,.253]])
    m.patch(paint,f.band,(u,t)=>T(r*1.64*u,1.764+t*.53*Math.sqrt(1-u*u)),20,1)
    m.patch(paint,f.band,(u,t)=>T(mix(0,r-w,u),mix(1.764-.485*Math.sqrt(u),1.765,t)),12,1)
    m.patch(paint,f.band,(u,t)=>T(mix(r+w,r*1.64,u),mix(1.273+.49*u*u,1.765,t)),12,1)
  }else{
    m.fill(paint,f.band,T,[[0,1.876],[r*1.68,1.876],[r*1.86,2.29],[0,2.29]])
    m.patch(paint,f.band,(u,t)=>T(r*1.64*u,mix(.791-.973*Math.sqrt(1-u*u),.791,t)),20,1)
    m.patch(paint,f.band,(u,t)=>T(mix(0,r-w,u),mix(.786,.79+.128*u,t)),10,1)
    m.patch(paint,f.band,(u,t)=>T(mix(r+w,r*1.64,u),mix(.786,.914-.128*u,t)),10,1)
  }
}

/** Small permanent lettering is separate from the instanced centre-car
 * shell so every car keeps its number when the player changes interior. */
export function woojinNumbers(m:CoachMesh,f:TrainSpec,index:number){
  for(const s of sides){
    const S=sideAt(s*(f.width/2+.005))
    for(const q of sides){
      const edge=f.doors[q<0?1:2]+q*f.doorWidth/2
      m.sticker(darkGlyph,placard['woojin'+index],S,edge+q*.341,f.floor+.478,-s*.308,.101)
    }
  }
}
